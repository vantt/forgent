//! `fgos mailbox send|inbox [--claim]|list [--long]|status`: the mailbox's
//! verbs as native operations (`mailbox.send`, `mailbox.inbox`,
//! `mailbox.inbox.claim`, `mailbox.list`, `mailbox.status`); `list` and
//! `status` read the record without its lock and create nothing,
//! thin wiring over the store's verbs. The record directory is the main
//! checkout's `.fgos` (`mailbox_root`); the caller is session identity's
//! writer (attribution only, spec §5.1). Every answer is the frame
//! contract's text; `--json` wraps it in the `fgos.v1` envelope.
//!
//! Straight-line: root, config and limits, then one or two `Record` holds
//! (a send to an Identity alias reads the record's heads in one more,
//! read-only hold first, `mailbox_identity`); this process takes the mailbox
//! lock with no other lock held. A role drain reads Identity's directory
//! under the hold, against the binding that is about to claim; it takes no
//! Identity write lock.
//!
//! `inbox --claim` writes its frames to stdout itself, through the store's
//! write-then-finish function, and finishes only after a successful flush;
//! the presenter then prints nothing more for it (with `--json`, only the
//! envelope, without the text).
pub(super) mod link_receipts;
mod typed_wake;

use super::mailbox_body;
use super::mailbox_config::project_mailbox;
use super::mailbox_identity::{
    address, address_resolved, alias_holder, handle_conflicts, head_roles_of, holder_left,
    identified, is_alias, names_role, register_confined_head, sender_role, session_of, state_root,
    Addressed,
};
use super::mailbox_remote;
use crate::exit_codes;
use crate::routing::Call;
use fgos_host_runtime::{
    EventSink, HostInvocation, InvocationControl, OperationProvider, OperationRequest,
    ProviderDescriptor, ProviderError, ProviderOutcome,
};
use fgos_identity::cli_dirs::claude_config_dir;
use fgos_mailbox::adapters::version::VersionSources;
use fgos_mailbox::adapters::TestedClis;
use fgos_mailbox::limits::{load, Loaded};
use fgos_mailbox::nudge::SystemNudge;
use fgos_mailbox::record::{Record, Wait};
use fgos_mailbox::verbs;
use fgos_mailbox_core::{
    list_text, record_error_text, record_unavailable_text, role_holder_text, AliasRefusal, Kind,
    ListRow, Liveness, MailId, Recipient, SendRequest, Timestamp, WriterKey,
};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::{SystemTime, UNIX_EPOCH};

/// Ask Identity whether the head being drained holds this role. Use the
/// binding under the current hold, including a just-registered successor,
/// rather than rereading the previous snapshot. Identity alone resolves
/// the role, including ambiguity and the two-step handover.
pub(super) fn holds_role(
    root: Option<&Path>,
    fgos_dir: &Path,
    binding: &fgos_mailbox_core::Binding,
    role: &str,
) -> bool {
    let Some(head) = verbs::head_view(binding) else {
        return false;
    };
    matches!(address(root, fgos_dir, role, &[head]),
        Addressed::Head { key, role_holder: Some(_) } if key == binding.key)
}

pub use super::mailbox_surface::{
    MailboxAnswer, AVAILABLE_SUBCOMMANDS, INBOX_CLAIM_DESCRIPTOR, INBOX_CLAIM_OPERATION_ID,
    INBOX_DESCRIPTOR, INBOX_OPERATION_ID, LIST_DESCRIPTOR, LIST_OPERATION_ID, SEND_DESCRIPTOR,
    SEND_OPERATION_ID, STATUS_DESCRIPTOR, STATUS_OPERATION_ID,
};

/// One `fgos mailbox` invocation, as the projector parsed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailboxRequest {
    Send {
        to: String,
        wake: bool,
        reply_to: Option<String>,
        /// `--need-ack`: the sender wants to be told the mail was taken in.
        need_ack: bool,
        /// `--reply-by`, in seconds; the key's default when `--need-ack` names none.
        reply_by_sec: Option<u64>,
        body: String,
        json: bool,
    },
    Inbox {
        claim: bool,
        json: bool,
    },
    List {
        long: bool,
        json: bool,
    },
    Status {
        json: bool,
    },
    /// The arguments do not form a request; the cause.
    Usage(String),
}

impl MailboxRequest {
    /// The operation this request runs.
    pub fn operation_id(&self) -> &'static str {
        match self {
            Self::Send { .. } | Self::Usage(_) => SEND_OPERATION_ID,
            Self::Inbox { claim: true, .. } => INBOX_CLAIM_OPERATION_ID,
            Self::Inbox { claim: false, .. } => INBOX_OPERATION_ID,
            Self::List { .. } => LIST_OPERATION_ID,
            Self::Status { .. } => STATUS_OPERATION_ID,
        }
    }
}

/// `fgos mailbox send --to <name> [--wake] [--reply-to <id>] [--need-ack
/// [--reply-by <90s|30m|2h>]] [--] <body>`,
/// `fgos mailbox inbox [--claim]`, `fgos mailbox list [--long]`, `fgos
/// mailbox status`; `--json` on each, `--dir` accepted and ignored (the
/// record is always the main checkout's).
pub fn project_mailbox_request(args: &[OsString]) -> MailboxRequest {
    use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
    let call = Call::new(args);
    let sub = call.sub_word();
    let own: &[&str] = match sub {
        Some("send") => &["to", "reply-to", "wake", "need-ack", "reply-by"],
        Some("inbox") => &["claim"],
        Some("list") => &["long"],
        _ => &[],
    };
    if let Some(flag) = call.flag_outside(own) {
        return MailboxRequest::Usage(format!("unknown flag --{flag}"));
    }
    let mut positional = call.arguments();
    // A flag that takes no value is on whether or not the shared parser handed it the next token as a value: the
    // usage line puts `--wake` before the body, and that token is then a word of the call (a verb takes one
    // body at most, so its place among the words does not matter).
    let mut switch = |name: &str| match call.flags().flag(name) {
        None => false,
        Some(FlagValue::One(FlagScalar::Str(word))) => {
            positional.push(word.clone());
            true
        }
        Some(_) => true,
    };
    let (wake, need_ack, claim, long, json) = (
        switch("wake"),
        switch("need-ack"),
        switch("claim"),
        switch("long"),
        switch("json"),
    );
    let text = |name: &str| match call.flags().flag(name) {
        Some(FlagValue::One(FlagScalar::Str(word))) => Some(word.clone()),
        _ => None,
    };
    let (to, reply_to) = (text("to"), text("reply-to"));
    // A bare `--reply-by` names no duration: refused as any other unreadable one is.
    let reply_by = call
        .flags()
        .flag("reply-by")
        .map(|_| text("reply-by").unwrap_or_default());
    match sub {
        Some("send") => {
            let Some(to) = to.filter(|t| !t.is_empty()) else {
                return MailboxRequest::Usage("send needs --to <name>".to_string());
            };
            let [body] = positional.as_slice() else {
                return MailboxRequest::Usage("send needs exactly one body; quote it".to_string());
            };
            let reply_by_sec = match reply_by {
                Some(_) if !need_ack => {
                    return MailboxRequest::Usage("--reply-by needs --need-ack".to_string())
                }
                Some(text) => match parse_duration_sec(&text) {
                    Some(secs) => Some(secs),
                    None => {
                        return MailboxRequest::Usage(format!(
                            "--reply-by wants a duration such as 90s, 30m or 2h, not \"{text}\""
                        ))
                    }
                },
                None => None,
            };
            MailboxRequest::Send {
                to,
                wake,
                reply_to,
                need_ack,
                reply_by_sec,
                body: body.clone(),
                json,
            }
        }
        Some("inbox") if positional.is_empty() => MailboxRequest::Inbox { claim, json },
        Some("inbox") => MailboxRequest::Usage("inbox takes no positional argument".to_string()),
        Some("list") if positional.is_empty() => MailboxRequest::List { long, json },
        Some("status") if positional.is_empty() => MailboxRequest::Status { json },
        Some(verb @ ("list" | "status")) => {
            MailboxRequest::Usage(format!("{verb} takes no positional argument"))
        }
        _ => MailboxRequest::Usage("mailbox needs send, inbox, list or status".to_string()),
    }
}

/// A duration of whole seconds, minutes or hours (`90s`, `30m`, `2h`); `None`
/// for anything else, zero or too large to count in seconds.
fn parse_duration_sec(text: &str) -> Option<u64> {
    let unit = text.chars().last()?;
    let per_unit: u64 = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        _ => return None,
    };
    let digits = &text[..text.len() - 1];
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(per_unit))
        .filter(|secs| *secs > 0)
}

/// The seconds an acknowledgement request waits: `--reply-by`, or the
/// `mailbox.ack.replyBySec` default, inside what the record can keep. The
/// floor is the in-flight lifetime (a shorter deadline fires before the
/// mail can be offered twice); the ceiling is the header horizon (the
/// header must outlive its deadline). A reply names `--reply-to` to count
/// after the loop window, which the help says.
fn ack_deadline(requested: Option<u64>, limits: &fgos_mailbox_core::Limits) -> Result<u64, String> {
    let (min, max) = (limits.in_flight_ttl_sec, limits.header_horizon_sec());
    let secs = requested.unwrap_or(limits.ack.reply_by_sec);
    if (min..=max).contains(&secs) {
        return Ok(secs);
    }
    let source = if requested.is_some() {
        "--reply-by"
    } else {
        "mailbox.ack.replyBySec"
    };
    Err(format!(
        "{source} {secs}s is outside what a local acknowledgement can wait: {min}s to {max}s"
    ))
}

fn usage_answer(cause: &str) -> MailboxAnswer {
    MailboxAnswer {
        text: String::new(),
        data: json!({ "ok": false, "usage": cause }),
        json: false,
        exit: exit_codes::validation(),
        already_written: false,
        warning: Some(format!(
            "fgos: mailbox: {cause}. See \"fgos mailbox --help\"."
        )),
    }
}

fn now() -> Timestamp {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    Timestamp::from_millis(millis)
}

fn failed(text: String, json: bool, warning: Option<String>) -> MailboxAnswer {
    MailboxAnswer {
        data: json!({ "ok": false, "text": text }),
        text,
        json,
        exit: exit_codes::unexpected(),
        already_written: false,
        warning,
    }
}

/// The record directory and its limits, or the failed answer; opens no
/// record.
fn locate(json: bool) -> Result<(PathBuf, Loaded, Option<String>), Box<MailboxAnswer>> {
    let fgos_dir = record_dir(json)?;
    let loaded = super::mailbox_config::project_limits(&fgos_dir)
        .map_err(|f| failed(format!("mailbox config: {}", f.detail()), json, None))?;
    let warning = ignored_keys_warning(&loaded);
    Ok((fgos_dir, loaded, warning))
}

/// The warning naming unknown mailbox config keys, when there are any.
fn ignored_keys_warning(loaded: &Loaded) -> Option<String> {
    (!loaded.ignored_keys.is_empty()).then(|| {
        format!(
            "fgos: warning: ignored unknown mailbox config keys: {}",
            loaded.ignored_keys.join(", ")
        )
    })
}

/// The record directory of the caller's project, or the failed answer.
fn record_dir(json: bool) -> Result<PathBuf, Box<MailboxAnswer>> {
    let cwd = std::env::current_dir()
        .map_err(|_| failed(record_error_text("cwd-unreadable"), json, None))?;
    record_dir_from(
        std::env::var_os("CLAUDE_PROJECT_DIR").as_deref(),
        &cwd,
        json,
    )
}

fn record_dir_from(
    claude_project_dir: Option<&std::ffi::OsStr>,
    cwd: &Path,
    json: bool,
) -> Result<PathBuf, Box<MailboxAnswer>> {
    super::mailbox_root::mailbox_fgos_dir(claude_project_dir, cwd).map_err(|e| {
        let text = if e.is_permanent() {
            record_unavailable_text(e.code())
        } else {
            record_error_text(e.code())
        };
        Box::new(failed(text, json, None))
    })
}

/// The record directory, its record and its limits, or the failed answer.
fn open(json: bool) -> Result<(PathBuf, Record, Loaded, Option<String>), Box<MailboxAnswer>> {
    let (fgos_dir, loaded, warning) = locate(json)?;
    let record = Record::open(&fgos_dir)
        .map_err(|e| failed(record_error_text(e.code()), json, warning.clone()))?;
    Ok((fgos_dir, record, loaded, warning))
}

/// `list`: every head of the record not judged dead, with its handle
/// (derived through Identity), CLI, tier and liveness; `--long` adds the key.
fn list(long: bool, json: bool) -> MailboxAnswer {
    let (fgos_dir, loaded, warning) = match locate(json) {
        Ok(located) => located,
        Err(answer) => return *answer,
    };
    let heads = match verbs::heads(&fgos_dir, &loaded.limits) {
        Ok(heads) => heads,
        Err(text) => return failed(text, json, warning),
    };
    let root = state_root();
    let rows: Vec<ListRow> = heads
        .into_iter()
        .map(|head| {
            let handle = root
                .as_deref()
                .and_then(|root| session_of(root, &head.key, &head.cli, Some(&head.head)))
                .map(|info| info.handle);
            let roles = match (root.as_deref(), handle.as_deref()) {
                (Some(root), Some(handle)) => head_roles_of(root, handle),
                _ => Vec::new(),
            };
            ListRow {
                handle,
                roles,
                tier: TestedClis::embedded().tier(&head.cli),
                name: head.name,
                key: head.key,
                cli: head.cli,
                liveness: head.liveness,
            }
        })
        .collect();
    let data: Vec<Value> = rows
        .iter()
        .map(|row| {
            let mut entry = json!({
                "name": row.name.as_str(),
                "handle": row.handle,
                "cli": row.cli.as_str(),
                "tier": row.tier,
                "liveness": liveness_word(row.liveness),
                "roles": row.roles,
            });
            if long {
                entry["key"] = Value::from(row.key.as_str());
            }
            entry
        })
        .collect();
    let text = list_text(&rows, long, &loaded.limits);
    MailboxAnswer {
        data: json!({ "ok": true, "heads": data, "text": text }),
        text,
        json,
        exit: exit_codes::ok(),
        already_written: false,
        warning,
    }
}

/// Pending incoming mails shown by `status`, before "and N more".
const INCOMING_SHOWN: usize = 5;

/// The mails pending for the calling session: how many, and for the
/// first few the sender, the age and whether it crossed machines. Read from
/// the snapshot without the lock through the same `MailboxState::inbox` that
/// `inbox` lists, so nothing is offered, claimed or written; no body is
/// read. `None` when nothing is pending, the caller has no address, or the
/// record cannot be read (the rest of the answer already says that).
fn incoming_summary(
    fgos_dir: &Path,
    limits: &fgos_mailbox_core::Limits,
    now: Timestamp,
) -> Option<(Value, String)> {
    let key = caller()?;
    let existing = Record::read_existing(fgos_dir, limits).ok()??;
    let mail: Vec<_> = existing
        .state
        .inbox(&key)
        .into_iter()
        .filter(|item| item.kind == Kind::Mail)
        .collect();
    if mail.is_empty() {
        return None;
    }
    let secs = now.as_millis() / 1000;
    let rows: Vec<(String, u64, bool)> = mail
        .iter()
        .map(|item| {
            let crossed = existing
                .state
                .mail(&item.id)
                .is_some_and(|header| header.origin.is_some());
            let age = secs.saturating_sub(item.recorded_at.as_millis() / 1000);
            (item.from_label.clone(), age, crossed)
        })
        .collect();
    let shown: Vec<Value> = rows
        .iter()
        .take(INCOMING_SHOWN)
        .map(
            |(from, age, crossed)| json!({ "from": from, "ageSecs": age, "crossMachine": crossed }),
        )
        .collect();
    let mut line = format!(
        "incoming: {} pending for this session (not yet offered; `fgos mailbox inbox` lists them)",
        rows.len()
    );
    for (from, age, crossed) in rows.iter().take(INCOMING_SHOWN) {
        line.push_str(&format!(
            "\n  from {from}, {} ago{}",
            mailbox_remote::ago(*age),
            if *crossed {
                ", from another machine"
            } else {
                ""
            }
        ));
    }
    if rows.len() > INCOMING_SHOWN {
        line.push_str(&format!("\n  and {} more", rows.len() - INCOMING_SHOWN));
    }
    Some((json!({ "pending": rows.len(), "shown": shown }), line))
}

/// `status`: the record's verdict and the spec §9 signals, report-only. A
/// project config the mailbox cannot read fails the answer and is named in
/// it (`config`), while the record is still read under the contract's
/// defaults.
fn status(json: bool) -> MailboxAnswer {
    match record_dir(json) {
        Ok(fgos_dir) => status_of(&fgos_dir, json),
        Err(answer) => *answer,
    }
}

/// `status` for the project whose main checkout holds `root`, as `fgos doctor` asks it: the project is the
/// directory named, never the one `CLAUDE_PROJECT_DIR` points at, and the answer is the `--json` data.
pub fn status_for_root(root: &Path) -> MailboxAnswer {
    match record_dir_from(None, root, true) {
        Ok(fgos_dir) => status_of(&fgos_dir, true),
        Err(answer) => *answer,
    }
}

fn status_of(fgos_dir: &Path, json: bool) -> MailboxAnswer {
    let (loaded, config_failure) = match super::mailbox_config::project_limits(fgos_dir) {
        Ok(loaded) => (loaded, None),
        Err(failure) => match load(None) {
            Ok(defaults) => (defaults, Some(failure)),
            Err(e) => return failed(format!("mailbox config: {e}"), json, None),
        },
    };
    let warning = ignored_keys_warning(&loaded);
    let answer = verbs::status(fgos_dir, now(), &loaded.limits);
    let mut data = answer.json;
    let mut text = answer.text;
    let ok = answer.record_ok && config_failure.is_none();
    data["ok"] = Value::from(ok);
    if let Some(failure) = &config_failure {
        data["config"] = Value::from(failure.reason());
        text = format!(
            "config: {} ({})\n{text}",
            failure.reason(),
            failure.detail()
        );
    }
    // A head whose handle does not name it alone (Identity holds it for
    // another session, or another head derives it too) is named with the
    // full id that still reaches it.
    if data["record"] == "ok" {
        let conflicts = state_root()
            .zip(verbs::heads(fgos_dir, &loaded.limits).ok())
            .map(|(root, heads)| handle_conflicts(&root, &heads))
            .unwrap_or_default();
        data["handleConflicts"] = conflicts
            .iter()
            .map(|c| json!({ "name": c.name, "handle": c.handle, "id": c.id, "other": c.other }))
            .collect();
        for c in &conflicts {
            text.push_str(&format!(
                "\nhandle not unique: {} {} is also {}; reach it by its full id {}",
                c.name, c.handle, c.other, c.id
            ));
        }
    }
    // Mail waiting for this session: counted and named from the same pending read `inbox` shows, never consumed.
    if data["record"] == "ok" {
        if let Some((incoming, line)) = incoming_summary(fgos_dir, &loaded.limits, now()) {
            data["incoming"] = incoming;
            text.push_str(&format!("\n{line}"));
        }
    }
    // Mail that crosses machines: what this machine's recent sends came to, when the project turned it on.
    if let (Ok((_, cross)), Some(root), Some(main)) =
        (project_mailbox(fgos_dir), state_root(), fgos_dir.parent())
    {
        if cross.enabled {
            let secs = now().as_millis() / 1000;
            match mailbox_remote::sent_summary(main, &root, secs) {
                Ok(mut summary) => {
                    let receipts = link_receipts::load(fgos_dir);
                    summary.mark_received(&receipts);
                    data["linkReceipts"] = link_receipts::measured(&receipts, now().as_millis());
                    data["crossMachine"] = json!({
                        "sent": summary.sent,
                        "offered": summary.offered,
                        "waiting": summary.waiting,
                        "refused": summary.refused,
                        "recent": summary.recent_json(),
                        "receiptLatencyMs": summary.receipt_latency_json(),
                    });
                    text.push_str(&format!("\n{}", summary.text()));
                    text.push_str(&format!("\n{}", summary.receipt_latency_line()));
                    for line in summary.recent_lines(secs) {
                        text.push_str(&format!("\n{line}"));
                    }
                }
                Err(why) => text.push_str(&format!("\ncross-machine: unavailable ({why})")),
            }
            let unconfirmed = mailbox_remote::unconfirmed_machines(&root);
            data["crossMachine"]["requireConfirmed"] = Value::from(cross.require_confirmed);
            data["crossMachine"]["acceptedPayloadVersions"] =
                json!(mailbox_remote::ACCEPTED_PAYLOAD_VERSIONS);
            text.push_str(&format!(
                "\ncross-machine: this machine takes mail payload versions {}",
                mailbox_remote::ACCEPTED_PAYLOAD_VERSIONS
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            data["crossMachine"]["takesAckRequests"] = Value::from(true);
            text.push_str("\ncross-machine: this machine takes acknowledgement requests");
            data["crossMachine"]["bodyRef"] = json!({ "on": cross.body_ref });
            if cross.body_ref {
                let kept = mailbox_remote::body_sent_times(main, &root)
                    .and_then(|sent| mailbox_body::held(main, &sent));
                match kept {
                    Ok(held) => {
                        data["crossMachine"]["bodyRef"] = json!({
                            "on": true,
                            "kept": held.count,
                            "unnamed": held.unnamed,
                            "oldestSentSecs": held.oldest_sent_secs,
                            "lifetimeSec": cross.body_lifetime_sec,
                        });
                        text.push_str(&format!("\n{}", held.text(secs, cross.body_lifetime_sec)));
                    }
                    Err(why) => text.push_str(&format!(
                        "\ncross-machine: mail bodies are kept in this machine's mail-body ref (mailbox.remote.bodyRef is on); unavailable ({why})"
                    )),
                }
            } else {
                text.push_str(
                    "\ncross-machine: mail bodies stay inside the signed event (mailbox.remote.bodyRef is off)",
                );
            }
            data["crossMachine"]["unconfirmedMachines"] = unconfirmed
                .iter()
                .map(|(id, _)| Value::from(id.as_str()))
                .collect();
            for (machine, fingerprint) in &unconfirmed {
                text.push_str(&format!(
                    "\ncross-machine: key of machine {machine} is seen, not confirmed ({fingerprint}); compare it with the fingerprint that machine reports, then `fgos identity pins --confirm {machine} --fingerprint <fingerprint>`{}",
                    if cross.require_confirmed { ", or its mail is refused" } else { "" }
                ));
            }
        }
    }
    MailboxAnswer {
        data,
        text,
        json,
        exit: if ok {
            exit_codes::ok()
        } else {
            exit_codes::unexpected()
        },
        already_written: false,
        warning,
    }
}

fn liveness_word(liveness: Liveness) -> &'static str {
    match liveness {
        Liveness::Alive => "alive",
        Liveness::Dead => "dead",
        Liveness::Unknown => "unknown",
    }
}

/// An alias refusal's candidates as typed objects for `--json`.
fn typed_candidates(refusal: &AliasRefusal) -> Value {
    let (AliasRefusal::Unknown { candidates, .. } | AliasRefusal::Ambiguous { candidates }) =
        refusal;
    candidates
        .iter()
        .map(|c| {
            json!({
                "id": c.id,
                "handle": c.handle,
                "liveness": liveness_word(c.liveness),
            })
        })
        .collect()
}

/// Where the recipient's CLI version can be read on this machine; the one place the host builds it,
/// for a send here and for the sync child's wake of mail from another machine.
pub(crate) fn version_sources(max_read_bytes: u64) -> VersionSources {
    VersionSources {
        claude_sessions: claude_config_dir(
            std::env::var_os("HOME").as_deref(),
            std::env::var_os("CLAUDE_CONFIG_DIR").as_deref(),
        )
        .map(|dir| dir.join("sessions")),
        codex_program: PathBuf::from("codex"),
        max_read_bytes,
    }
}

/// The host's nudge, run with the program the version gate read.
pub(crate) fn system_nudge(versions: &VersionSources) -> typed_wake::HostNudge {
    typed_wake::HostNudge {
        push: SystemNudge {
            codex_program: versions.codex_program.clone(),
            timeout: std::time::Duration::from_secs(5),
            claude_sessions: versions.claude_sessions.clone(),
            max_read_bytes: versions.max_read_bytes,
        },
        versions: versions.clone(),
    }
}

/// Makes a confined head a head of this record when it could not register
/// itself (its hook cannot write the record): the caller's own CLI session, and
/// `holder`, the CLI session Identity says holds the alias a send names. See
/// [`register_confined_head`].
fn register_confined_heads(
    fgos_dir: &Path,
    record: &Record,
    limits: &fgos_mailbox_core::Limits,
    wait: Wait,
    caller: &WriterKey,
    holder: Option<&WriterKey>,
) {
    let Some(root) = state_root() else {
        return;
    };
    let project = super::mailbox_root::project_name(fgos_dir);
    for key in std::iter::once(caller).chain(holder) {
        register_confined_head(&root, fgos_dir, record, &project, key, limits, wait, now());
    }
}

/// The caller's writer key: session identity's, attribution only; a head
/// session attempt is its CLI session, as its hook binds it
/// (`head_cli_session`).
fn caller() -> Option<WriterKey> {
    let id = fgos_mailbox::hook::resolve::head_cli_session(&|name| std::env::var(name).ok())
        .unwrap_or_else(|| fgos_identity::resolve_current().id.to_string());
    WriterKey::new(id).ok()
}

/// The answer to a send that went (or was refused) on the cross-machine path.
fn remote_answer(
    recorded: bool,
    text: String,
    json: bool,
    warning: Option<String>,
) -> MailboxAnswer {
    let text = if recorded {
        format!(
            "{text}\n{}",
            fgos_mailbox_core::NudgeReport::path_sentence("remote-recorded")
        )
    } else {
        text
    };
    let mut data =
        json!({ "ok": recorded, "recorded": recorded, "crossMachine": true, "text": text });
    if recorded {
        data["path"] = json!("remote-recorded");
    }
    MailboxAnswer {
        data,
        text,
        json,
        exit: if recorded {
            exit_codes::ok()
        } else {
            exit_codes::unexpected()
        },
        already_written: false,
        warning,
    }
}

/// Runs one mailbox request.
pub fn answer(request: &MailboxRequest) -> MailboxAnswer {
    match request {
        MailboxRequest::Usage(cause) => usage_answer(cause),
        MailboxRequest::Send {
            to,
            wake,
            reply_to,
            need_ack,
            reply_by_sec,
            body,
            json,
        } => {
            let (fgos_dir, record, loaded, warning) = match open(*json) {
                Ok(opened) => opened,
                Err(answer) => return *answer,
            };
            let need_ack = if *need_ack {
                match ack_deadline(*reply_by_sec, &loaded.limits) {
                    Ok(secs) => Some(secs),
                    Err(cause) => return usage_answer(&cause),
                }
            } else {
                None
            };
            let Some(from) = caller() else {
                return failed(record_error_text("caller-unknown"), *json, warning);
            };
            let versions = version_sources(loaded.hook.hook.max_read_bytes);
            let wait = Wait::Ms(loaded.hook.verbs.lock_wait_ms);
            // The session an alias names, asked before anything is registered or routed: one its process has
            // left is refused here, so registering it cannot take the address from the session now running.
            let holder = is_alias(to).then(|| alias_holder(to)).flatten();
            // A name with `@` is a handle: a session the lookup found by another of its identifiers (a tab
            // label) is never delivered to under that name, so it is neither judged nor registered here.
            let listed = holder
                .as_ref()
                .and_then(|answer| answer.as_ref().ok())
                .filter(|listed| !to.contains('@') || listed.handle == *to);
            let left = listed.is_some_and(|holder| {
                holder_left(
                    &fgos_dir,
                    holder,
                    versions.claude_sessions.as_deref(),
                    &loaded.limits,
                )
            });
            let holder_key = listed
                .filter(|_| !left)
                .and_then(|listed| listed.ids.as_ref()?.cli_session.as_ref())
                .and_then(|cli| WriterKey::new(cli.id.clone()).ok());
            register_confined_heads(
                &fgos_dir,
                &record,
                &loaded.limits,
                wait,
                &from,
                holder_key.as_ref(),
            );
            if left {
                let mut answer = failed(
                    "Refused: recipient-session-not-running.".to_string(),
                    *json,
                    warning,
                );
                answer.data["recorded"] = json!(false);
                return answer;
            }
            let heads_read = verbs::heads(&fgos_dir, &loaded.limits);
            let (recipient, role_holder) = if is_alias(to) {
                let heads = match &heads_read {
                    Ok(heads) => heads.as_slice(),
                    Err(text) => return failed(text.clone(), *json, warning),
                };
                let root = state_root();
                match address_resolved(root.as_deref(), &fgos_dir, to, heads, holder) {
                    Addressed::Head { key, role_holder } => {
                        let recipient = match &role_holder {
                            Some((role, _)) => Recipient::Role {
                                role: role.clone(),
                                key,
                            },
                            None => Recipient::Key(key),
                        };
                        (recipient, role_holder)
                    }
                    Addressed::Refused(refusal) => {
                        // No head of this record answers: a session of another
                        // machine may, when mail crosses machines here.
                        if let Ok((_, cross)) = project_mailbox(&fgos_dir) {
                            let ctx = mailbox_remote::Context {
                                fgos_dir: &fgos_dir,
                                record: &record,
                                limits: &loaded.limits,
                                cross: &cross,
                                wait,
                                now: now(),
                            };
                            match mailbox_remote::send(
                                &ctx,
                                &from,
                                to,
                                body,
                                reply_to.as_deref(),
                                *wake,
                                need_ack,
                            ) {
                                mailbox_remote::Outcome::NotRemote => {}
                                mailbox_remote::Outcome::Recorded(text) => {
                                    return remote_answer(true, text, *json, warning)
                                }
                                mailbox_remote::Outcome::Refused(text) => {
                                    return remote_answer(false, text, *json, warning)
                                }
                            }
                        }
                        // A role no live head holds: the core keeps the mail
                        // for the role's next holder when a head held it
                        // before, and otherwise refuses it as it is here.
                        match refusal {
                            refusal @ AliasRefusal::Unknown { .. } if names_role(to) => (
                                Recipient::RoleHeld {
                                    role: to.clone(),
                                    otherwise: refusal,
                                },
                                None,
                            ),
                            refusal => (Recipient::Refused(refusal), None),
                        }
                    }
                }
            } else {
                // Exact short name, exact key, then any identifier of an Identity record, then the core's
                // prefixes: an exact answer always beats a prefix.
                let heads = heads_read.as_ref().map_or(&[][..], Vec::as_slice);
                let exact = heads
                    .iter()
                    .any(|head| head.name.as_str() == to || head.key.as_str() == to);
                match (!exact)
                    .then(|| identified(state_root().as_deref(), &fgos_dir, to, heads))
                    .flatten()
                {
                    Some(Addressed::Head { key, .. }) => (Recipient::Key(key), None),
                    Some(Addressed::Refused(refusal)) => (Recipient::Refused(refusal), None),
                    None => (Recipient::Name(to.clone()), None),
                }
            };
            // The sender's head role as Identity holds it now, stamped on the
            // mail so a reply to this session's name reaches the role's next
            // holder once the session has ended.
            let from_role = state_root().and_then(|root| {
                let me = heads_read
                    .as_ref()
                    .ok()?
                    .iter()
                    .find(|head| head.key == from)?;
                sender_role(&root, &me.key, &me.cli, Some(&me.head))
            });
            let candidates = match &recipient {
                Recipient::Refused(refusal)
                | Recipient::RoleHeld {
                    otherwise: refusal, ..
                } => Some(typed_candidates(refusal)),
                Recipient::Name(_) | Recipient::Key(_) | Recipient::Role { .. } => None,
            };
            let req = SendRequest {
                from,
                to: recipient,
                body,
                wake: *wake,
                reply_to: reply_to.as_deref().map(MailId::from_text),
                need_ack,
                from_role,
                dead_keys: Default::default(),
                stop_drains: TestedClis::embedded().stop_drains(),
                nudge_clis: TestedClis::embedded().nudge_clis(),
            };
            let nudge = system_nudge(&versions);
            let mut sent =
                verbs::send(&record, req, wait, now(), &loaded.limits, &versions, &nudge);
            if let Some(path) = sent.path {
                sent.text.push('\n');
                sent.text
                    .push_str(&fgos_mailbox_core::NudgeReport::path_sentence(path));
            }
            if let (true, Some((role, handle))) = (sent.recorded, role_holder) {
                sent.text = format!(
                    "{}\n{}",
                    sent.text,
                    role_holder_text(&role, &handle, &loaded.limits)
                );
            }
            let mut data =
                json!({ "ok": sent.recorded, "recorded": sent.recorded, "text": sent.text });
            if let Some(path) = sent.path {
                data["path"] = json!(path);
            }
            if let (false, Some(candidates)) = (sent.recorded, candidates) {
                data["candidates"] = candidates;
            }
            MailboxAnswer {
                data,
                text: sent.text,
                json: *json,
                exit: if sent.recorded {
                    exit_codes::ok()
                } else {
                    exit_codes::unexpected()
                },
                already_written: false,
                warning,
            }
        }
        MailboxRequest::List { long, json } => list(*long, *json),
        MailboxRequest::Status { json } => status(*json),
        MailboxRequest::Inbox { claim: false, json } => {
            let (fgos_dir, record, loaded, warning) = match open(*json) {
                Ok(opened) => opened,
                Err(answer) => return *answer,
            };
            let Some(key) = caller() else {
                return failed(record_error_text("caller-unknown"), *json, warning);
            };
            let wait = Wait::Ms(loaded.hook.verbs.lock_wait_ms);
            register_confined_heads(&fgos_dir, &record, &loaded.limits, wait, &key, None);
            match verbs::inbox(
                &record,
                &key,
                Wait::Ms(loaded.hook.verbs.lock_wait_ms),
                now(),
                &loaded.limits,
            ) {
                Ok(text) => MailboxAnswer {
                    data: json!({ "ok": true, "text": text }),
                    text,
                    json: *json,
                    exit: exit_codes::ok(),
                    already_written: false,
                    warning,
                },
                Err(text) => failed(text, *json, warning),
            }
        }
        MailboxRequest::Inbox { claim: true, json } => {
            let (fgos_dir, record, loaded, warning) = match open(*json) {
                Ok(opened) => opened,
                Err(answer) => return *answer,
            };
            let Some(key) = caller() else {
                return failed(record_error_text("caller-unknown"), *json, warning);
            };
            let wait = Wait::Ms(loaded.hook.verbs.lock_wait_ms);
            register_confined_heads(&fgos_dir, &record, &loaded.limits, wait, &key, None);
            let root = state_root();
            let handle_of =
                |key: &WriterKey,
                 cli: &fgos_mailbox_core::Cli,
                 head: Option<&fgos_process::facts::Record>| {
                    session_of(root.as_deref()?, key, cli, head).map(|info| info.handle)
                };
            let mut stdout = std::io::stdout().lock();
            let holder = |binding: &fgos_mailbox_core::Binding, role: &str| {
                holds_role(root.as_deref(), &fgos_dir, binding, role)
            };
            // The supervisor names the checkpoint on the claim a confined head's hook sent, in the environment of
            // the host child only (the argv is the one the permission table decided); a claim a person or head
            // makes itself has none and takes every pending item.
            let at = std::env::var(fgos_mailbox::hook::shell::ClaimAt::ENV)
                .ok()
                .and_then(|value| fgos_mailbox::hook::shell::ClaimAt::from_env_value(&value));
            let claimed = match at {
                // A claim for a hook that reads its mail through a size-limited door takes what its
                // checkpoint takes, as the hook's own drain does.
                Some(at) => fgos_mailbox::hook::shell::inbox_claim_at(
                    &record,
                    &key,
                    wait,
                    &now,
                    &loaded.limits,
                    &loaded.hook,
                    at,
                    &handle_of,
                    &holder,
                    &mut stdout,
                ),
                None => verbs::inbox_claim_with_roles(
                    &record,
                    &key,
                    wait,
                    &now,
                    &loaded.limits,
                    &handle_of,
                    &holder,
                    &mut stdout,
                ),
            };
            match claimed {
                Ok(done) => MailboxAnswer {
                    data: json!({
                        "ok": done.written,
                        "claimed": done.claimed.iter().map(MailId::as_str).collect::<Vec<_>>(),
                        "written": done.written,
                        "finished": done.finished,
                    }),
                    text: String::new(),
                    json: *json,
                    exit: if done.written {
                        exit_codes::ok()
                    } else {
                        exit_codes::unexpected()
                    },
                    already_written: true,
                    warning,
                },
                Err(text) => failed(text, *json, warning),
            }
        }
    }
}

/// The provider of one of the three mailbox operations.
pub struct MailboxProvider {
    descriptor: ProviderDescriptor,
}

impl MailboxProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for MailboxProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{}.invoked", self.descriptor.operation_id));
            let request = request
                .input
                .downcast_ref::<MailboxRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not MailboxRequest".into())
                })?;
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                Box::new(answer(request)),
            ))
        })
    }
}

#[cfg(test)]
mod projection_tests {
    use super::*;

    fn project(args: &[&str]) -> MailboxRequest {
        let args: Vec<OsString> = std::iter::once("mailbox")
            .chain(args.iter().copied())
            .map(OsString::from)
            .collect();
        project_mailbox_request(&args)
    }

    fn send(wake: bool, body: &str) -> MailboxRequest {
        MailboxRequest::Send {
            to: "a".into(),
            wake,
            reply_to: None,
            need_ack: false,
            reply_by_sec: None,
            body: body.into(),
            json: false,
        }
    }

    #[test]
    fn a_switch_before_the_body_leaves_the_body_a_word_of_the_call() {
        assert_eq!(
            project(&["send", "--to", "a", "hello"]),
            send(false, "hello")
        );
        assert_eq!(
            project(&["send", "--wake", "--to", "a", "hello"]),
            send(true, "hello")
        );
        assert_eq!(
            project(&["send", "--to", "a", "--wake", "hello"]),
            send(true, "hello")
        );
        assert_eq!(
            project(&["send", "--to", "a", "hello", "--wake"]),
            send(true, "hello")
        );
        assert_eq!(
            project(&["send", "--to", "a", "--wake", "--", "--looks like a flag"]),
            send(true, "--looks like a flag")
        );
        assert!(matches!(
            project(&["send", "--to", "a", "one", "two"]),
            MailboxRequest::Usage(_)
        ));
        assert_eq!(
            project(&["inbox", "--claim", "stray"]),
            MailboxRequest::Usage("inbox takes no positional argument".into())
        );
    }

    #[test]
    fn a_flag_of_another_sub_command_or_spelled_with_an_equals_sign_is_unknown() {
        assert_eq!(
            project(&["inbox", "--wake"]),
            MailboxRequest::Usage("unknown flag --wake".into())
        );
        assert_eq!(
            project(&["send", "--to=a", "hello"]),
            MailboxRequest::Usage("unknown flag --to=a".into())
        );
    }

    #[test]
    fn a_reply_by_without_a_duration_is_a_usage_error() {
        assert_eq!(
            project(&[
                "send",
                "--to",
                "a",
                "--need-ack",
                "--reply-by",
                "x",
                "hello"
            ]),
            MailboxRequest::Usage(
                "--reply-by wants a duration such as 90s, 30m or 2h, not \"x\"".into()
            )
        );
        assert_eq!(
            project(&["send", "--to", "a", "--reply-by", "30m", "hello"]),
            MailboxRequest::Usage("--reply-by needs --need-ack".into())
        );
    }
}
