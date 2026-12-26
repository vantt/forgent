//! The `send`, read-only `inbox` and `inbox --claim` verbs (spec §6.1)
//! and the read-only listing of the record's heads
//! over the record: what a caller is answered comes from the frame
//! contract through the core's renderers. An entry wires the caller's
//! identity, the clock and the output; nothing here prints, and only
//! `inbox --claim` writes, to the stdout it is handed.
use crate::adapters::version::{recipient_version, VersionSources};
use crate::adapters::TestedClis;
use crate::head::stored_liveness;
use crate::hook::shell::{claimed_sizes, emit_and_finish, Emit, WriteGate};
use crate::hook::{claim_inbox_with_roles, HandleOf, InboxClaim};
use crate::nudge::Nudge;
use crate::record::{Record, Reported, Wait};
use fgos_mailbox_core::{
    delivery_report, nudge_sentence, record_error_text, refusal_text, Limits, NudgeReport,
    RefusalReason, RemoteSend, RemoteWake, SendOutcome, SendRequest, Timestamp, VersionClause,
    WriterKey,
};
use fgos_mailbox_core::{inbox_text, Cli, Liveness, MailId, ShortName};
use std::collections::BTreeMap;
use std::io::Write;

/// The answer to one `send`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendAnswer {
    pub text: String,
    /// Whether the mail was recorded.
    pub recorded: bool,
    /// Actual delivery path of a recorded send; absent on refusal.
    pub path: Option<&'static str>,
}

/// Records a mail, or answers why not: the delivery report of a
/// recorded send (with the recipient's CLI version read from `versions`
/// after the hold, outside the lock), the refusal text of a refused one,
/// and the record-error text when the hold failed.
pub fn send(
    record: &Record,
    req: SendRequest<'_>,
    wait: Wait,
    now: Timestamp,
    limits: &Limits,
    versions: &VersionSources,
    nudge: &dyn Nudge,
) -> SendAnswer {
    send_with(
        record,
        req,
        wait,
        now,
        limits,
        versions,
        nudge,
        TestedClis::embedded(),
    )
}

/// [`send`] judging the recipient's version and nudge channels by `tested` rather than the embedded contract.
#[allow(clippy::too_many_arguments)]
pub fn send_with(
    record: &Record,
    req: SendRequest<'_>,
    wait: Wait,
    now: Timestamp,
    limits: &Limits,
    versions: &VersionSources,
    nudge: &dyn Nudge,
    tested: &TestedClis,
) -> SendAnswer {
    match record.send(req, wait, now, limits) {
        Ok(held) => match held.value {
            Ok(outcome) => {
                let mut text = delivery_report(
                    &outcome,
                    &version_clause(&outcome, versions, tested),
                    limits,
                );
                let report = nudge_report(&outcome, versions, nudge, tested);
                let path = report
                    .as_ref()
                    .map_or("local-next-tool-call", NudgeReport::path);
                if let Some(report) = report {
                    text.push('\n');
                    text.push_str(&nudge_sentence(&report, limits));
                }
                SendAnswer {
                    text,
                    recorded: true,
                    path: Some(path),
                }
            }
            Err(refusal) => SendAnswer {
                text: refusal_text(&refusal, limits),
                recorded: false,
                path: None,
            },
        },
        Err(error) => SendAnswer {
            text: record_error_text(error.code()),
            recorded: false,
            path: None,
        },
    }
}

/// Admits a mail bound for another machine in one hold, so the attempt
/// is counted (and saved) before the caller writes the event: the new
/// mail id, or the text that says why not (a refusal, or the record
/// error). Nothing is recorded for the mail itself.
pub fn admit_remote(
    record: &Record,
    req: &RemoteSend<'_>,
    wait: Wait,
    now: Timestamp,
    limits: &Limits,
) -> Result<MailId, String> {
    let held = record
        .hold(wait, now, limits, |state, ids| {
            Reported::changing(state.admit_remote(req, now, limits, ids))
        })
        .map_err(|error| record_error_text(error.code()))?;
    held.value
        .value
        .map_err(|refusal| refusal_text(&refusal, limits))
}

/// The pending mail of `key`, read in one hold that changes nothing, so it
/// never writes the snapshot; `Err` carries the record-error text.
pub fn inbox(
    record: &Record,
    key: &WriterKey,
    wait: Wait,
    now: Timestamp,
    limits: &Limits,
) -> Result<String, String> {
    let held = record
        .hold(wait, now, limits, |state, _| {
            Reported::unchanged((state.binding(key).is_some(), state.inbox(key)))
        })
        .map_err(|error| record_error_text(error.code()))?;
    let (bound, items) = held.value.value;
    Ok(inbox_text(bound.then_some(items.as_slice()), limits))
}

/// How long `key` has had mail it has not drained, in whole seconds, read in one hold that changes nothing; `None`
/// when nothing is pending for its current generation. `Err` carries the record-error text.
pub fn pending_age_secs(
    record: &Record,
    key: &WriterKey,
    wait: Wait,
    now: Timestamp,
    limits: &Limits,
) -> Result<Option<u64>, String> {
    let held = record
        .hold(wait, now, limits, |state, _| {
            Reported::unchanged(state.oldest_pending_since(key))
        })
        .map_err(|error| record_error_text(error.code()))?;
    Ok(held
        .value
        .value
        .map(|since| now.as_millis().saturating_sub(since.as_millis()) / 1000))
}

/// Nudges the head of `key` again for the mail it has not drained: the send that recorded the mail nudged once, and
/// that nudge is never repeated while the mail is pending, so a nudge that did not reach the pane would otherwise
/// stay lost. `None` when nothing is pending or the key is not bound; otherwise what the nudge came to, through the
/// same version gate and channels as a send. The caller decides when a retry is due and how often.
pub fn renudge(
    record: &Record,
    key: &WriterKey,
    wait: Wait,
    now: Timestamp,
    limits: &Limits,
    versions: &VersionSources,
    nudge: &dyn Nudge,
) -> Result<Option<NudgeReport>, String> {
    renudge_with(
        record,
        key,
        wait,
        now,
        limits,
        versions,
        nudge,
        TestedClis::embedded(),
    )
}

/// [`renudge`] judging the head's CLI by `tested` rather than the embedded contract.
#[allow(clippy::too_many_arguments)]
pub fn renudge_with(
    record: &Record,
    key: &WriterKey,
    wait: Wait,
    now: Timestamp,
    limits: &Limits,
    versions: &VersionSources,
    nudge: &dyn Nudge,
    tested: &TestedClis,
) -> Result<Option<NudgeReport>, String> {
    let held = record
        .hold(wait, now, limits, |state, _| {
            let target = state
                .oldest_pending_since(key)
                .and_then(|_| state.binding(key))
                .map(|binding| (binding.cli.clone(), binding.head.clone()));
            Reported::unchanged(target)
        })
        .map_err(|error| record_error_text(error.code()))?;
    let Some((cli, head)) = held.value.value else {
        return Ok(None);
    };
    Ok(nudge_target(
        &NudgeTarget {
            effective_wake: true,
            to_nudge: tested.nudge_clis().contains(&cli),
            outstanding: false,
            cli: &cli,
            key,
            head: &head,
        },
        versions,
        nudge,
        tested,
    ))
}

/// One head of the record, as a caller that addresses heads sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadView {
    pub key: WriterKey,
    pub name: ShortName,
    pub cli: Cli,
    /// The store's judgement of the head's process; never `Dead` here.
    pub liveness: Liveness,
    /// The head process the binding stores, from which Identity labels a
    /// shared session variable's CLI.
    pub head: fgos_process::facts::Record,
}

/// Every head of the record whose process the store does not judge dead,
/// ordered by key, read without the lock and creating nothing
/// ([`Record::read_existing`]); empty when there is no record yet. A
/// runner attempt's key is never listed (it is never registered either).
/// `Err` carries the record-error text.
pub fn heads(fgos_dir: &std::path::Path, limits: &Limits) -> Result<Vec<HeadView>, String> {
    let existing =
        Record::read_existing(fgos_dir, limits).map_err(|error| record_error_text(error.code()))?;
    Ok(existing.map_or_else(Vec::new, |existing| live_heads(&existing.state)))
}

/// The one rule of which bindings count as heads, shared by `list` and
/// `status`: not a runner attempt's key, not judged dead.
fn live_heads(state: &fgos_mailbox_core::MailboxState) -> Vec<HeadView> {
    state.bindings().filter_map(head_view).collect()
}

/// A binding is a head only when it is not an attempt and is not judged dead.
/// Also accepts a just-registered binding under a record hold.
pub fn head_view(binding: &fgos_mailbox_core::Binding) -> Option<HeadView> {
    if fgos_identity::is_attempt_writer_id(binding.key.as_str()) {
        return None;
    }
    let liveness = stored_liveness(binding);
    (liveness != Liveness::Dead).then(|| HeadView {
        key: binding.key.clone(),
        name: binding.name.clone(),
        cli: binding.cli.clone(),
        liveness,
        head: crate::head::record_of_head_text(&binding.head),
    })
}

/// The nudge a recorded send came to, or `None` when it asked for none that
/// took effect. Runs after the record's hold is released.
fn nudge_report(
    outcome: &SendOutcome,
    versions: &VersionSources,
    nudge: &dyn Nudge,
    tested: &TestedClis,
) -> Option<NudgeReport> {
    nudge_target(
        &NudgeTarget {
            effective_wake: outcome.effective_wake,
            to_nudge: outcome.to_nudge,
            outstanding: outcome.nudge_outstanding,
            cli: &outcome.to_cli,
            key: &outcome.to_key,
            head: &outcome.to_head,
        },
        versions,
        nudge,
        tested,
    )
}

/// The nudge a mail taken from another machine came to, or `None` when
/// its wake did not take effect or its recipient cannot be nudged. Runs after
/// the record's hold is released, in the sync child.
pub fn nudge_remote(
    wake: &RemoteWake,
    versions: &VersionSources,
    nudge: &dyn Nudge,
) -> Option<NudgeReport> {
    nudge_remote_with(wake, versions, nudge, TestedClis::embedded())
}

/// [`nudge_remote`] judging the recipient's CLI by `tested` rather than the embedded contract.
pub fn nudge_remote_with(
    wake: &RemoteWake,
    versions: &VersionSources,
    nudge: &dyn Nudge,
    tested: &TestedClis,
) -> Option<NudgeReport> {
    nudge_target(
        &NudgeTarget {
            effective_wake: wake.effective,
            to_nudge: wake.to_nudge,
            outstanding: wake.outstanding,
            cli: &wake.to_cli,
            key: &wake.to_key,
            head: &wake.to_head,
        },
        versions,
        nudge,
        tested,
    )
}

/// The head a nudge is for, and whether one is due.
struct NudgeTarget<'a> {
    effective_wake: bool,
    to_nudge: bool,
    outstanding: bool,
    cli: &'a Cli,
    key: &'a WriterKey,
    head: &'a str,
}

fn nudge_target(
    target: &NudgeTarget<'_>,
    versions: &VersionSources,
    nudge: &dyn Nudge,
    tested: &TestedClis,
) -> Option<NudgeReport> {
    if !(target.effective_wake && target.to_nudge) {
        return None;
    }
    if target.outstanding {
        return Some(NudgeReport::Pending);
    }
    let version = recipient_version(target.cli, target.head, versions);
    let channels = tested.nudge_channels_for(target.cli.as_str(), version.as_deref());
    let head = crate::head::record_of_head_text(target.head);
    let mut refused = match version {
        Some(_) => "version-not-tested",
        None => "version-unreadable",
    }
    .to_string();
    for channel in channels {
        match nudge.nudge(channel, target.key, &head) {
            Ok(()) => {
                return Some(if channel == crate::adapters::NudgeChannel::Typed {
                    NudgeReport::Typed
                } else {
                    NudgeReport::Sent
                })
            }
            // The line is in the pane already: not a refusal, and no other channel is tried.
            Err(why) if why == crate::nudge::TYPED_UNCONFIRMED => {
                return Some(NudgeReport::Unconfirmed)
            }
            Err(why) => refused = why,
        }
    }
    Some(NudgeReport::Refused(refused))
}

/// What the delivery report says of the recipient's CLI version.
fn version_clause(
    outcome: &SendOutcome,
    versions: &VersionSources,
    tested: &TestedClis,
) -> VersionClause {
    match recipient_version(&outcome.to_cli, &outcome.to_head, versions) {
        Some(v) if tested.lists_version(outcome.to_cli.as_str(), &v) => VersionClause::Tested,
        Some(v) => VersionClause::Untested(v),
        None => VersionClause::Unknown,
    }
}

/// What one `inbox --claim` did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InboxClaimed {
    /// The ids of the claimed items, in frame order.
    pub claimed: Vec<MailId>,
    /// Whether the frames, or the empty or no-address line, were written.
    pub written: bool,
    /// Whether the claim was finished: only after a successful write.
    pub finished: bool,
}

/// `inbox --claim`: claims every pending item of `key`, writes the frames
/// joined by one blank line as plain text to `stdout`, and finishes only
/// after a successful write, in the hook's order. A caller with no
/// address, or a runner attempt's writer (never registered), gets the
/// no-address line; an empty inbox its line. `Err` carries the
/// record-error text, with nothing claimed.
pub fn inbox_claim(
    record: &Record,
    key: &WriterKey,
    wait: Wait,
    clock: &dyn Fn() -> Timestamp,
    limits: &Limits,
    handle_of: &HandleOf<'_>,
    stdout: &mut dyn Write,
) -> Result<InboxClaimed, String> {
    inbox_claim_with_roles(
        record,
        key,
        wait,
        clock,
        limits,
        handle_of,
        &|_, _| false,
        stdout,
    )
}

/// The explicit inbox uses the same current-role-holder fact as the hook.
/// Callers without role facts use `inbox_claim` for fixed-binding claims.
#[allow(clippy::too_many_arguments)]
pub fn inbox_claim_with_roles(
    record: &Record,
    key: &WriterKey,
    wait: Wait,
    clock: &dyn Fn() -> Timestamp,
    limits: &Limits,
    handle_of: &HandleOf<'_>,
    holds_role: &dyn Fn(&fgos_mailbox_core::Binding, &str) -> bool,
    stdout: &mut dyn Write,
) -> Result<InboxClaimed, String> {
    let line = |stdout: &mut dyn Write, text: String| InboxClaimed {
        written: writeln!(stdout, "{text}")
            .and_then(|()| stdout.flush())
            .is_ok(),
        ..InboxClaimed::default()
    };
    if fgos_identity::is_attempt_writer_id(key.as_str()) {
        return Ok(line(stdout, inbox_text(None, limits)));
    }
    let now = clock();
    let held = record
        .hold(wait, now, limits, |state, ids| {
            let (claim, changed) = claim_inbox_with_roles(state, key, now, limits, ids, holds_role);
            let sizes = match &claim {
                InboxClaim::Claimed(claimed) => claimed_sizes(state, claimed),
                InboxClaim::NoAddress | InboxClaim::Empty => BTreeMap::new(),
            };
            Reported {
                value: (claim, sizes),
                changed,
            }
        })
        .map_err(|error| record_error_text(error.code()))?;
    let (claim, sizes) = held.value.value;
    let claimed = match claim {
        InboxClaim::NoAddress => return Ok(line(stdout, inbox_text(None, limits))),
        InboxClaim::Empty => return Ok(line(stdout, inbox_text(Some(&[]), limits))),
        InboxClaim::Claimed(claimed) => claimed,
    };
    let gate = WriteGate::new();
    let emitted = emit_and_finish(
        &Emit {
            record,
            wait,
            limits,
            clock,
            gate: &gate,
            handle_of,
        },
        &claimed,
        &sizes,
        stdout,
    );
    Ok(InboxClaimed {
        claimed: claimed.items.iter().map(|item| item.id.clone()).collect(),
        written: emitted.stdout_written,
        finished: emitted.finished,
    })
}

/// What `status` answers (spec §9, report-only): the record's verdict, the
/// signals the snapshot and the hook-outcome file give, as JSON and as text.
/// No signal has a threshold yet, so none fails the answer.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusAnswer {
    pub json: serde_json::Value,
    pub text: String,
    /// `false` only when the record could not be read (its code is in
    /// `json.record`); a missing record is `true`, "none".
    pub record_ok: bool,
}

/// `status`: reads the record without the lock and creates nothing
/// ([`Record::read_existing`]); the latest hook outcome is read only from a
/// trusted `runtime/mailbox/`.
pub fn status(fgos_dir: &std::path::Path, now: Timestamp, limits: &Limits) -> StatusAnswer {
    let existing = match Record::read_existing(fgos_dir, limits) {
        Ok(existing) => existing,
        Err(error) => {
            let json = serde_json::json!({ "record": error.code() });
            return StatusAnswer {
                text: format!("record: {}", error.code()),
                json,
                record_ok: false,
            };
        }
    };
    let Some(existing) = existing else {
        return StatusAnswer {
            json: serde_json::json!({ "record": "none" }),
            text: "record: none (no hook has run in this project yet)".to_string(),
            record_ok: true,
        };
    };
    let outcome = hook_outcome(fgos_dir);
    let lock_busy = crate::hook::outcome_log::lock_busy_skips(&crate::record::Paths::new(fgos_dir));
    let signals = signals(&existing.state, now);
    let mut json = serde_json::json!({
        "record": "ok",
        "recordBytes": existing.snapshot_bytes,
        "heads": live_heads(&existing.state).len(),
        "signals": signals,
        "hookOutcome": outcome,
    });
    if let Some(skips) = lock_busy {
        json["hookLockBusy"] =
            serde_json::json!({ "count": skips.count, "lastAtMs": skips.last_at_ms });
    }
    StatusAnswer {
        text: status_text(&json),
        json,
        record_ok: true,
    }
}

/// The latest hook outcome line, when one was written.
fn hook_outcome(fgos_dir: &std::path::Path) -> serde_json::Value {
    let paths = crate::record::Paths::new(fgos_dir);
    crate::record::trusted_mailbox_dir(&paths)
        .and_then(|_| crate::record::read_regular_capped(&paths.hook_outcome(), 4096).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(serde_json::Value::Null)
}

/// Nearest-rank percentile of sorted `values`.
fn rank(sorted: &[u64], percent: usize) -> u64 {
    let index = (percent * sorted.len())
        .div_ceil(100)
        .clamp(1, sorted.len())
        - 1;
    sorted[index]
}

/// The routes of `byRoute`, in the order the text lists them.
const ROUTES: [&str; 4] = ["inbound", "woken", "wakeDropped", "notWoken"];

/// Delays in milliseconds as the shape `status` reports them: the count, the
/// nearest-rank p50 and p95 and the largest; only the count when there is none.
pub fn delay_shape(mut delays_ms: Vec<u64>) -> serde_json::Value {
    delays_ms.sort_unstable();
    let Some(&max) = delays_ms.last() else {
        return serde_json::json!({ "n": 0 });
    };
    serde_json::json!({
        "n": delays_ms.len(),
        "p50": rank(&delays_ms, 50),
        "p95": rank(&delays_ms, 95),
        "max": max,
    })
}

/// The spec §9 signals one snapshot gives: 1 recorded to offered, 2
/// refusals per reason, 3 offers per mail, 5 queue depth and oldest
/// age, 9 heads with mail pending and no drain since it arrived, 10
/// offered and never answered.
fn signals(state: &fgos_mailbox_core::MailboxState, now: Timestamp) -> serde_json::Value {
    use fgos_mailbox_core::MailState;
    let age = |at: Timestamp| now.as_millis().saturating_sub(at.as_millis());
    let offer_delay = |h: &fgos_mailbox_core::Header| match h.state {
        MailState::Offered { at } => Some(at.as_millis().saturating_sub(h.recorded_at.as_millis())),
        _ => None,
    };
    let latency = delay_shape(state.mails().filter_map(offer_delay).collect());
    let refusals: serde_json::Map<String, serde_json::Value> = state
        .counters()
        .totals()
        .map(|(reason, count)| (reason.code().to_string(), count.into()))
        .collect();
    let pending = |h: &&fgos_mailbox_core::Header| {
        matches!(h.state, MailState::Recorded | MailState::InFlight { .. })
    };
    let oldest_pending = state.mails().filter(pending).map(|h| h.recorded_at).min();
    let undrained: Vec<serde_json::Value> = state
        .bindings()
        .filter_map(|b| {
            let mine: Vec<&fgos_mailbox_core::Header> = state
                .mails()
                .filter(pending)
                .filter(|h| h.to == b.key && h.to_generation == b.generation)
                .collect();
            let oldest = mine.iter().map(|h| h.recorded_at).min()?;
            let drained_since = b.last_drain_at.is_some_and(|at| at >= oldest);
            (!drained_since).then(|| {
                serde_json::json!({
                    "name": b.name.as_str(),
                    "pending": mine.len(),
                    "lastDrainAgeMs": b.last_drain_at.map(age),
                })
            })
        })
        .collect();
    let offered: Vec<&fgos_mailbox_core::Header> = state
        .mails()
        .filter(|h| matches!(h.state, MailState::Offered { .. }))
        .collect();
    // A mail is in exactly one route: where it came from first, then what its wake came to.
    let route_of = |h: &fgos_mailbox_core::Header| {
        if h.origin.is_some() {
            "inbound"
        } else if h.effective_wake {
            "woken"
        } else if h.wake {
            "wakeDropped"
        } else {
            "notWoken"
        }
    };
    let expired = |h: &&fgos_mailbox_core::Header| {
        matches!(
            h.state,
            MailState::Refused {
                reason: RefusalReason::RecordTtl,
                ..
            }
        )
    };
    let by_route: serde_json::Map<String, serde_json::Value> = ROUTES
        .iter()
        .map(|&route| {
            let mails = || state.mails().filter(|h| route_of(h) == route);
            let mut shape = delay_shape(mails().filter_map(offer_delay).collect());
            shape["waiting"] = mails().filter(pending).count().into();
            shape["expired"] = mails().filter(expired).count().into();
            (route.to_string(), shape)
        })
        .collect();
    // Waiting mail no binding takes at its generation: role mail waits for the role's next
    // holder, the rest has nobody to receive it.
    let (awaiting_role_holder, unreachable): (Vec<_>, Vec<_>) = state
        .mails()
        .filter(pending)
        .filter(|h| {
            !state
                .bindings()
                .any(|b| b.key == h.to && b.generation == h.to_generation)
        })
        .partition(|h| h.to_role.is_some());
    serde_json::json!({
        "offerLatencyMs": latency,
        "byRoute": by_route,
        "unreachable": unreachable.len(),
        "awaitingRoleHolder": awaiting_role_holder.len(),
        "refusals": refusals,
        "offers": {
            "max": state.mails().map(|h| h.offers).max().unwrap_or(0),
            "repeated": state.mails().filter(|h| h.offers > 1).count(),
        },
        "queue": {
            "pending": state.mails().filter(pending).count(),
            "oldestAgeMs": oldest_pending.map(age),
        },
        "undrained": undrained,
        "offeredUnanswered": {
            "offered": offered.len(),
            "unanswered": offered.iter().filter(|h| !h.answered).count(),
        },
        "ack": ack_signal(state, now),
    })
}

/// The acknowledgement requests this machine's senders made: still waiting,
/// acknowledged (also late), and past their deadline with no acknowledgement.
/// Read from the snapshot as the sweep left it, plus the deadlines that
/// passed since, so `status` stays a read; a watch on a mail to another
/// machine is overdue only when its own sweep said so.
fn ack_signal(state: &fgos_mailbox_core::MailboxState, now: Timestamp) -> serde_json::Value {
    let (mut awaiting, mut acked) = (0u64, 0u64);
    let mut overdue_ids = Vec::new();
    for watch in state.ack_watches() {
        let late = watch.late(now);
        if watch.acked {
            acked += 1;
        } else if late {
            overdue_ids.push(watch.id.as_str().to_string());
        } else {
            awaiting += 1;
        }
    }
    serde_json::json!({
        "awaiting": awaiting,
        "acked": acked,
        "overdue": overdue_ids.len(),
        "overdueIds": overdue_ids,
    })
}

/// The status JSON as operator lines.
fn status_text(json: &serde_json::Value) -> String {
    let s = &json["signals"];
    let refusals = s["refusals"]
        .as_object()
        .filter(|m| !m.is_empty())
        .map_or_else(
            || "none".to_string(),
            |m| {
                m.iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            },
        );
    let latency = &s["offerLatencyMs"];
    let undrained = s["undrained"]
        .as_array()
        .filter(|a| !a.is_empty())
        .map_or_else(
            || "none".to_string(),
            |a| {
                a.iter()
                    .map(|u| {
                        format!(
                            "{} pending={} last_drain_age_ms={}",
                            u["name"].as_str().unwrap_or(""),
                            u["pending"],
                            u["lastDrainAgeMs"]
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            },
        );
    let outcome = &json["hookOutcome"];
    let mut lines = vec![
        "record: ok".to_string(),
        format!("record bytes: {}", json["recordBytes"]),
        format!("heads: {}", json["heads"]),
        format!(
            "recorded to offered (ms): n={} p50={} p95={} max={}",
            latency["n"], latency["p50"], latency["p95"], latency["max"]
        ),
        format!("refusals: {refusals}"),
        format!(
            "offers per mail: max={} repeated={}",
            s["offers"]["max"], s["offers"]["repeated"]
        ),
        format!(
            "queue: pending={} oldest_age_ms={}",
            s["queue"]["pending"], s["queue"]["oldestAgeMs"]
        ),
        format!("pending with no drain since: {undrained}"),
        format!(
            "offered and never answered: {} of {}",
            s["offeredUnanswered"]["unanswered"], s["offeredUnanswered"]["offered"]
        ),
        ack_line(&s["ack"]),
        format!(
            "last hook outcome: {}",
            outcome["reason"].as_str().unwrap_or("none")
        ),
    ];
    for route in ROUTES {
        let r = &s["byRoute"][route];
        lines.push(format!(
            "route {route} (ms): n={} p50={} p95={} max={} waiting={} expired={}",
            r["n"], r["p50"], r["p95"], r["max"], r["waiting"], r["expired"]
        ));
    }
    lines.push(format!(
        "waiting mail nobody can receive: {}",
        s["unreachable"]
    ));
    lines.push(format!(
        "role mail waiting for a holder: {}",
        s["awaitingRoleHolder"]
    ));
    if let Some(count) = json["hookLockBusy"]["count"].as_u64() {
        lines.push(format!(
            "hook drains skipped on a busy lock: {count} (mail stays pending until the next call)"
        ));
    }
    lines.join("\n")
}

/// The acknowledgement counts as one operator line, naming the overdue ids.
fn ack_line(ack: &serde_json::Value) -> String {
    let mut line = format!(
        "acknowledgement requests: awaiting={} acknowledged={} overdue={}",
        ack["awaiting"], ack["acked"], ack["overdue"]
    );
    let ids: Vec<&str> = ack["overdueIds"]
        .as_array()
        .map(|ids| ids.iter().filter_map(|id| id.as_str()).collect())
        .unwrap_or_default();
    if !ids.is_empty() {
        line.push_str(&format!(" ({})", ids.join(", ")));
    }
    line
}
