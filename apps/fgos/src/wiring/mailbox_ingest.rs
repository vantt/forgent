//! Taking mail that other machines sent (`mailbox.message-sent` in stream
//! `project:mailbox`) into this project's mailbox record, from the detached
//! sync child after its fetch. Never in the hook: verification runs
//! `ssh-keygen`.
//!
//! The Store says what is new: every event of the stream that this consumer has not taken, in whatever order it
//! arrived, a gap in another writer's events holding nothing back. The record keeps no position of its own, only
//! which mail it held back and why (`remote-held.json`). An event is marked taken after the record holds what was
//! made of it, so a failure in between judges it again, which the core's once-per-`(machine, id)` rule makes
//! harmless, and no dropped mail is ever left without its refusal.
//!
//! The first ingest takes a baseline: of what the stream holds then, only mail still inside the age window is
//! delivered, so an old log never replays into a fresh record. A record that still holds the positions an older
//! release kept passes over what is below them, once. Each later mail is verified in the contract's order (shape,
//! the sender's session owned by its signer, signature, pin, age) and only then given to the core, which applies
//! the same caps the same-machine mailbox has to each verified sender, takes it once by `(machine, id)` and binds
//! it to the recipient's current generation. A mail that fails verification is dropped and counted; it never
//! stops the others.
//!
//! A version 3 mail whose body cannot be judged yet is held, not settled: it is not marked taken, so the next
//! ingest is given it again. A body is judged absent (expired) only after a body fetch that followed this sync's
//! event fetch; a clone without the mail-body fetch mapping, a failed body fetch and a failed Git read all leave
//! the mail held. A hold ends when the mail is delivered or goes stale under the age rule below.
//!
//! The direct link (`message_bus::mail`) may have taken a mail first. Its id is then remembered,
//! so this read passes it over: nothing about it is counted, refused or settled a second time. A
//! new mail of a machine that already holds `IDS_PER_MACHINE` ids is held the same way a body is.
use super::identity_log::StoreLogDoor;
use super::mailbox_body::{BodyFetch, BodyMirror, Resolved};
use super::mailbox_config::CrossMachine;
use super::mailbox_identity::{session_of, state_root};
use super::mailbox_remote::{
    settled_payload, signed_bytes, MAIL_SENT, MAIL_SETTLED, SENT_DOMAIN, SENT_DOMAIN_BODY_REF,
    SENT_DOMAIN_WAKE, STREAM, WIRE_MAX_BODY_BYTES,
};
use fgos_identity::current::machine_info;
use fgos_identity::pins::PinState;
use fgos_identity::shared::{self, EntryLog};
use fgos_identity::text::iso_utc_secs;
use fgos_identity::{signing, Signature};
use fgos_mailbox::adapters::TestedClis;
use fgos_mailbox::record::{IngestBatch, Record, Reported, Wait};
use fgos_mailbox::verbs;
use fgos_mailbox_core::{
    Cli, CounterReason, Ingested, Limits, NudgeReport, RemoteDrop, RemoteMail, RemoteWake,
    Settlement, Timestamp, WriterKey, IDS_PER_MACHINE,
};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// The name under which the Store keeps what this ingest has taken of the mail stream.
const CONSUMER: &str = "mailbox";
/// The file beside the record that lists the mail held back and why.
const HELD_FILE: &str = "remote-held.json";

/// `mailbox.remote.maxAgeSec` and `mailbox.remote.clockSkewSec` of the wire contract.
pub(super) const MAX_AGE_SEC: u64 = 86_400;
pub(super) const CLOCK_SKEW_SEC: u64 = 300;

/// Whether an event stamped `ts` is young enough for a record with no baseline to read: the same
/// bound `verify` holds a mail's signed `sentAt` to.
fn within_age_window(ts: &str, now_secs: u64) -> bool {
    iso_utc_secs(ts).is_some_and(|at| now_secs.saturating_sub(at) <= MAX_AGE_SEC + CLOCK_SKEW_SEC)
}

/// What one ingest did, for the child's stderr when something went wrong and for tests.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Mails recorded for a head of this record.
    pub taken: usize,
    /// Mails the core refused (caps, size, no such head), with the refusal code, in order.
    pub refused: Vec<(String, &'static str)>,
    /// Mails dropped before the core saw them, counted by reason.
    pub dropped: usize,
    /// Whether this run only took the baseline.
    pub baseline: bool,
    /// Verified mails held back, by the sender's mail id and the reason; the next ingest is given them again.
    pub held: Vec<(String, String)>,
    /// The machines those held mails came from.
    pub held_machines: BTreeSet<String>,
    /// Settlement events appended to the shared log, which still have to be pushed.
    pub settled: usize,
    /// What the nudge for each recorded wake mail came to, by the local id of the mail.
    pub nudges: Vec<(String, NudgeReport)>,
}

/// What a verified mail says its body is: the text itself (versions 1 and 2), or the hash and
/// length of the blob that holds it in the sender's mail-body ref (version 3).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Body {
    Inline(String),
    Held { hash: String, bytes: u64 },
}

/// A mail that passed verification, owned so the record can borrow it.
pub(super) struct Verified {
    pub(super) machine: String,
    pub(super) id: String,
    from: WriterKey,
    pub(super) from_id: String,
    pub(super) to_id: String,
    pub(super) body: Body,
    /// The signed event asked for a wake and its machine's key is confirmed here.
    wake: bool,
    /// The signed request for an acknowledgement within this many seconds.
    ack_within_sec: Option<u64>,
    /// The id the signer's machine gave the mail this one answers.
    reply_to: Option<String>,
}

fn text<'a>(object: &'a Value, key: &str) -> Option<&'a str> {
    object.get(key)?.as_str()
}

/// Checks one `mailbox.message-sent` payload in the contract's order.
pub(super) fn verify(
    root: &Path,
    payload: &Value,
    ts: &str,
    now_secs: u64,
    cross: &CrossMachine,
) -> Result<Verified, (CounterReason, String)> {
    let malformed = |machine: &str| (CounterReason::RemoteMalformed, machine.to_owned());
    let claimed = payload["from"]["machine"]
        .as_str()
        .unwrap_or("?")
        .to_owned();
    // Version 1 is a plain mail; version 2 is the same with a signed `wake: true` under its own
    // domain; version 3 holds the body's hash and length instead of the body, with `wake` optional
    // (and then `true`) under its own domain. Any other version, or a flag that does not belong to
    // its version, is malformed.
    let (domain, wake_asked, held) = match payload.get("v").and_then(Value::as_u64) {
        Some(1) if payload.get("wake").is_none() => (SENT_DOMAIN, false, false),
        Some(2) if payload.get("wake") == Some(&Value::Bool(true)) => {
            (SENT_DOMAIN_WAKE, true, false)
        }
        Some(3) if matches!(payload.get("wake"), None | Some(Value::Bool(true))) => {
            (SENT_DOMAIN_BODY_REF, payload.get("wake").is_some(), true)
        }
        _ => return Err(malformed(&claimed)),
    };
    let shape = || -> Option<(String, String, String, String, Body)> {
        if text(payload, "kind")? != "message" {
            return None;
        }
        let from = payload.get("from")?;
        let to = payload.get("to")?;
        let body = if held {
            let hash = text(payload, "bodyHash")?;
            let bytes = payload.get("bodyBytes")?.as_u64()?;
            let lowercase_hex = hash.len() == 64
                && hash
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
            if payload.get("body").is_some() || !lowercase_hex || bytes > WIRE_MAX_BODY_BYTES {
                return None;
            }
            Body::Held {
                hash: hash.to_owned(),
                bytes,
            }
        } else {
            Body::Inline(text(payload, "body")?.to_owned())
        };
        Some((
            text(payload, "id")?.to_owned(),
            text(from, "id")?.to_owned(),
            text(from, "machine")?.to_owned(),
            text(to, "id")?.to_owned(),
            body,
        ))
    };
    let Some((id, from_id, machine, to_id, body)) = shape() else {
        return Err(malformed(&claimed));
    };
    // Two optional fields every version may carry under its own signature: the acknowledgement
    // request, an integer of 1 to the maximum age, and the id of the sender machine's mail this
    // one answers. One of the wrong type or range is malformed, never silently ignored.
    let ack_within_sec = match payload.get("ackWithinSec") {
        None => None,
        Some(value) => match value.as_u64().filter(|sec| (1..=MAX_AGE_SEC).contains(sec)) {
            Some(sec) => Some(sec),
            None => return Err(malformed(&machine)),
        },
    };
    let reply_to = match payload.get("reply_to") {
        None => None,
        Some(Value::String(id)) => Some(id.clone()),
        Some(_) => return Err(malformed(&machine)),
    };
    // The sender's session belongs to the machine that signed for it.
    let Some((owner, local)) = from_id.split_once('/') else {
        return Err(malformed(&machine));
    };
    if owner != machine || id.is_empty() || id.len() > 128 {
        return Err(malformed(&machine));
    }
    let Ok(from) = WriterKey::new(local.to_owned()) else {
        return Err(malformed(&machine));
    };
    let mut unsigned = payload.clone();
    let signature: Option<Signature> = unsigned
        .as_object_mut()
        .and_then(|object| object.remove("sig"))
        .and_then(|sig| serde_json::from_value(sig).ok());
    // Checked before the signature: verifying pins an unknown machine id.
    let verified = signature
        .as_ref()
        .filter(|signature| signature.machine_id == machine)
        .and_then(|signature| {
            let bytes = signed_bytes(domain, &unsigned).ok()?;
            signing::verify(root, &bytes, signature).ok()
        });
    let Some(verified) = verified else {
        return Err((CounterReason::RemoteSignature, machine));
    };
    if cross.require_confirmed && verified.state != PinState::Confirmed {
        return Err((CounterReason::RemoteUnconfirmed, machine));
    }
    let Some(sent_at) = iso_utc_secs(ts) else {
        return Err(malformed(&machine));
    };
    if now_secs.saturating_sub(sent_at) > MAX_AGE_SEC + CLOCK_SKEW_SEC {
        return Err((CounterReason::RemoteStale, machine));
    }
    // A wake never rests on a key that is only seen, even where plain mail from one is taken.
    let wake = wake_asked && verified.state == PinState::Confirmed;
    Ok(Verified {
        machine,
        id,
        from,
        from_id,
        to_id,
        body,
        wake,
        ack_within_sec,
        reply_to,
    })
}

/// The Identity handle the shared directory publishes for the session `full_id`.
pub(super) fn handle_of(main: &Path, root: &Path, writer: &str, full_id: &str) -> Option<String> {
    let log = StoreLogDoor
        .open_stream(main, writer, shared::STREAM)
        .ok()??;
    let view = shared::read_view(root, main, log.as_ref()).ok()?;
    view.resolve(full_id).ok().map(|listed| listed.handle)
}

/// Each head of this record under the session id Identity publishes for it, which is what a
/// sender names.
pub(super) fn published_heads(
    fgos_dir: &Path,
    root: &Path,
    limits: &Limits,
) -> Result<Vec<(String, WriterKey)>, String> {
    Ok(verbs::heads(fgos_dir, limits)?
        .iter()
        .filter_map(|head| {
            Some((
                session_of(root, &head.key, &head.cli, Some(&head.head))?.id,
                head.key.clone(),
            ))
        })
        .collect())
}

/// What the core is asked to take for one verified mail.
pub(super) fn remote_mail<'a>(
    mail: &'a Verified,
    body: &'a str,
    handle: Option<&'a str>,
    to: &'a WriterKey,
    stop_drains: &'a BTreeSet<Cli>,
    nudge_clis: &'a BTreeSet<Cli>,
) -> RemoteMail<'a> {
    RemoteMail {
        machine: &mail.machine,
        id: &mail.id,
        from: &mail.from,
        handle,
        to,
        body,
        max_body_bytes: WIRE_MAX_BODY_BYTES,
        wake: mail.wake,
        ack_within_sec: mail.ack_within_sec,
        reply_to: mail.reply_to.as_deref(),
        stop_drains,
        nudge_clis,
    }
}

/// Takes the new verified mail from the shared log into the record. `Ok` with an empty report when
/// nothing is to be read (no store, cross-machine mail off).
pub fn ingest(
    fgos_dir: &Path,
    hold: &Hold<'_>,
    cross: &CrossMachine,
    body_fetch: &BodyFetch,
    nudge: &dyn Fn(&RemoteWake) -> Option<NudgeReport>,
) -> Result<Report, String> {
    let Hold {
        record,
        limits,
        wait,
        now,
    } = *hold;
    let mut report = Report::default();
    let (Some(main), Some(root)) = (fgos_dir.parent(), state_root()) else {
        return Ok(report);
    };
    if !cross.enabled {
        return Ok(report);
    }
    let refusal = |r: fgos_identity::Refusal| format!("{}: {}", r.reason, r.detail);
    let machine = machine_info(&root).map_err(refusal)?;
    let Some(log) = StoreLogDoor
        .open_store(main, &machine.id, STREAM)
        .map_err(refusal)?
    else {
        return Ok(report);
    };
    let (envelopes, took_before) = log.untaken(CONSUMER).map_err(refusal)?;
    let own_origin = log.own_origin().map_err(refusal)?;
    let held = record
        .hold(wait, now, limits, |state, _| {
            Reported::unchanged((
                state.remote_baselined(),
                state.remote_cursor().clone(),
                state.taken_ids(now, limits),
            ))
        })
        .map_err(|e| e.to_string())?;
    let (baselined, cursor, mut taken) = held.value.value;

    // What this run has judged, to be marked taken once the record holds the outcome.
    let mut judged = Vec::new();
    let mut verified = Vec::new();
    let mut drops: Vec<(CounterReason, String)> = Vec::new();
    // What the receiver tells a sender at once: a mail that passed verification and was refused,
    // and one whose signature held but whose machine the owner has not confirmed here, so the
    // sender's owner can see why it did not arrive.
    let mut refusals: Vec<(String, &'static str)> = Vec::new();
    let now_secs = now.as_millis() / 1000;
    let mut bodies = BodyMirror::new(main, &cross.remote);
    for event in &envelopes {
        // The position an older release kept in the record.
        let already = !took_before && event.seq <= cursor.get(&event.origin).copied().unwrap_or(0);
        // A record with no baseline reads the stream from its start: mail still inside the age
        // window takes the normal path below, older mail is passed over without a count, so an
        // old log is never replayed into a fresh record.
        let too_old = !baselined && !within_age_window(&event.ts, now_secs);
        if event.origin == own_origin
            || event.event_type != MAIL_SENT
            || already
            || too_old
            || event.payload["to"]["machine"].as_str() != Some(machine.id.as_str())
        {
            judged.push(event.clone());
            continue;
        }
        match verify(&root, &event.payload, &event.ts, now_secs, cross) {
            Ok(mut mail) => {
                if taken.knows(&mail.machine, &mail.id) {
                    judged.push(event.clone());
                    continue;
                }
                if !taken.admit(&mail.machine, &mail.id, IDS_PER_MACHINE) {
                    report.held.push((
                        mail.id.clone(),
                        format!("this record holds {IDS_PER_MACHINE} ids of that machine"),
                    ));
                    report.held_machines.insert(mail.machine.clone());
                    continue;
                }
                // A version 3 body is read from the sender's mirror only after its header verified.
                if let Body::Held { hash, bytes } = &mail.body {
                    // Absence is a verdict only after a body fetch; a failed read is never one.
                    let verdict = match (bodies.resolve(&mail.machine, hash, *bytes), body_fetch) {
                        (Err(why), _) => Err(why),
                        (Ok(Resolved::Expired), BodyFetch::NotFetched(why)) => Err(why.clone()),
                        (Ok(found), _) => Ok(found),
                    };
                    match verdict {
                        Err(why) => {
                            report.held.push((mail.id.clone(), why));
                            report.held_machines.insert(mail.machine.clone());
                            continue;
                        }
                        Ok(Resolved::Body(text)) => mail.body = Body::Inline(text),
                        Ok(Resolved::Expired) => {
                            refusals
                                .push((mail.id.clone(), CounterReason::RemoteBodyExpired.code()));
                            drops.push((CounterReason::RemoteBodyExpired, mail.machine.clone()));
                        }
                        Ok(Resolved::Malformed) => {
                            drops.push((CounterReason::RemoteMalformed, mail.machine.clone()));
                        }
                    }
                }
                if matches!(mail.body, Body::Inline(_)) {
                    verified.push(mail);
                }
            }
            Err(drop) => {
                if drop.0 == CounterReason::RemoteUnconfirmed {
                    if let Some(id) = event.payload["id"].as_str() {
                        refusals.push((id.to_owned(), CounterReason::RemoteUnconfirmed.code()));
                    }
                }
                drops.push(drop);
            }
        }
        judged.push(event.clone());
    }
    report.baseline = !baselined;
    report.dropped = drops.len();

    // The recipient is the head whose published session id the sender named.
    let owners = published_heads(fgos_dir, &root, limits)?;
    let (stop_drains, nudge_clis) = (
        TestedClis::embedded().stop_drains(),
        TestedClis::embedded().nudge_clis(),
    );
    let handles: Vec<Option<String>> = verified
        .iter()
        .map(|mail| handle_of(main, &root, &machine.id, &mail.from_id))
        .collect();
    let mut mails = Vec::new();
    let mut ids = Vec::new();
    for (mail, handle) in verified.iter().zip(&handles) {
        let Some((_, to)) = owners.iter().find(|(id, _)| *id == mail.to_id) else {
            drops.push((CounterReason::RemoteMisaddressed, mail.machine.clone()));
            refusals.push((mail.id.clone(), CounterReason::UnknownName.code()));
            report.dropped += 1;
            continue;
        };
        // A held body was read when its header verified; one still held has no text to give.
        let Body::Inline(body) = &mail.body else {
            drops.push((CounterReason::RemoteMalformed, mail.machine.clone()));
            report.dropped += 1;
            continue;
        };
        mails.push(remote_mail(
            mail,
            body,
            handle.as_deref(),
            to,
            &stop_drains,
            &nudge_clis,
        ));
        ids.push(mail.id.clone());
    }
    let counted: Vec<RemoteDrop<'_>> = drops
        .iter()
        .map(|(reason, machine)| RemoteDrop {
            reason: *reason,
            machine,
        })
        .collect();
    if !(baselined && mails.is_empty() && counted.is_empty() && refusals.is_empty()) {
        let held = record
            .ingest(
                &IngestBatch {
                    mails: &mails,
                    drops: &counted,
                    refusals: &refusals,
                    cursor: &cursor,
                },
                wait,
                now,
                limits,
            )
            .map_err(|e| e.to_string())?;
        for (id, result) in ids.into_iter().zip(held.value.value) {
            match result {
                Ok(Ingested::Recorded { id: local, wake }) => {
                    report.taken += 1;
                    if let Some(sent) = nudge(&wake) {
                        report.nudges.push((local.to_string(), sent));
                    }
                }
                Ok(Ingested::Duplicate) => {}
                Err(refused) => report.refused.push((id, refused.code())),
            }
        }
    }
    note_held(record, &report.held)?;
    if !judged.is_empty() {
        log.take(CONSUMER, &judged).map_err(refusal)?;
    }
    report.settled = settle(&log, &root, &machine.id, hold).map_err(|e| format!("settle: {e}"))?;
    Ok(report)
}

/// Keeps which mail is held back and why, beside the record; no file while nothing is held.
fn note_held(record: &Record, held: &[(String, String)]) -> Result<(), String> {
    let dir = record.paths().mailbox_dir();
    let file = dir.join(HELD_FILE);
    let failed = |why: std::io::Error| format!("{}: {why}", file.display());
    if held.is_empty() {
        return match std::fs::remove_file(&file) {
            Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(failed(why)),
            _ => Ok(()),
        };
    }
    let rows: Vec<Value> = held
        .iter()
        .map(|(id, why)| serde_json::json!({"id": id, "why": why}))
        .collect();
    std::fs::create_dir_all(&dir).map_err(failed)?;
    fgos_durable_file::replace_unsynced(&dir, HELD_FILE, Value::from(rows).to_string().as_bytes())
        .map(|_| ())
        .map_err(|e| failed(e.source))
}

/// What one hold of the record is asked with.
#[derive(Clone, Copy)]
pub struct Hold<'a> {
    pub record: &'a Record,
    pub limits: &'a Limits,
    pub wait: Wait,
    pub now: Timestamp,
}

/// Tells the senders what their mails came to here: each refusal the record kept, and an offer or
/// a refusal after the fact for each recorded mail not yet told. Each is a signed event of this
/// machine appended to the shared log; the record forgets one only after its event is written, so a
/// failure in between repeats an event the sender folds once, and a failed append is tried again at
/// the next ingest.
fn settle(
    log: &super::identity_log::StoreLog,
    root: &Path,
    machine: &str,
    hold: &Hold<'_>,
) -> Result<usize, String> {
    let Hold {
        record,
        limits,
        wait,
        now,
    } = *hold;
    let refusal = |r: fgos_identity::Refusal| format!("{}: {}", r.reason, r.detail);
    let held = record
        .hold(wait, now, limits, |state, _| {
            Reported::unchanged((
                state.unsettled_remote(),
                state.pending_remote_refusals().to_vec(),
            ))
        })
        .map_err(|e| e.to_string())?;
    let (unsettled, refused) = held.value.value;
    let mut told = Vec::new();
    let mut told_refusals = Vec::new();
    let mut appended = 0;
    // A failure stops at the first event it cannot write: what was written is forgotten below.
    let outcome = (|| {
        for pending in &refused {
            let payload =
                settled_payload(root, &pending.id, machine, "refused", Some(&pending.code))
                    .map_err(refusal)?;
            log.append(MAIL_SETTLED, payload).map_err(refusal)?;
            told_refusals.push(pending.id.clone());
            appended += 1;
        }
        for mail in unsettled {
            let (outcome, reason) = match mail.settlement {
                Settlement::Offered => ("offered", None),
                Settlement::Refused(code) => ("refused", Some(code)),
            };
            let payload = settled_payload(root, &mail.origin.id, machine, outcome, reason)
                .map_err(refusal)?;
            log.append(MAIL_SETTLED, payload).map_err(refusal)?;
            told.push(mail.id);
            appended += 1;
        }
        Ok::<(), String>(())
    })();
    if !told.is_empty() || !told_refusals.is_empty() {
        record
            .hold(wait, now, limits, |state, _| Reported {
                changed: state.mark_remote_settled(&told)
                    | state.clear_remote_refusals(&told_refusals),
                value: (),
            })
            .map_err(|e| e.to_string())?;
    }
    outcome.map(|()| appended)
}

#[cfg(test)]
mod tests {
    use super::{verify, within_age_window, Body, CLOCK_SKEW_SEC, MAX_AGE_SEC};
    use crate::wiring::mailbox_config::CrossMachine;
    use crate::wiring::mailbox_remote::{
        sign_payload, SENT_DOMAIN, SENT_DOMAIN_BODY_REF, SENT_DOMAIN_WAKE,
    };
    use fgos_identity::{machine, pins, signing};
    use fgos_mailbox_core::CounterReason;
    use serde_json::{json, Value};
    use std::path::{Path, PathBuf};

    fn state_root(tag: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ingest-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
        machine::mint(&root, tag).unwrap();
        signing::mint_key(&root).unwrap();
        root
    }

    fn cross(require_confirmed: bool) -> CrossMachine {
        CrossMachine {
            enabled: true,
            require_confirmed,
            body_ref: false,
            body_lifetime_sec: 604800,
            remote: "origin".into(),
            sync_interval_sec: 60,
        }
    }

    fn signed(sender: &Path, from_id: &str, machine: &str, body: &str) -> Value {
        let payload = json!({
            "v": 1, "id": "m1", "from": { "id": from_id, "machine": machine },
            "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message", "body": body,
            "sentAt": "2026-10-29T00:00:00.000Z",
        });
        sign_payload(sender, SENT_DOMAIN, payload).unwrap()
    }

    const TS: &str = "2026-10-29T12:00:00.000Z";
    const NOW: u64 = 1_793_275_200; // 2026-10-29T12:00:00Z

    /// A record with no baseline reads an event only inside the age window `verify` allows; the
    /// first ingest is the one place mail older than that is passed over uncounted.
    #[test]
    fn a_baseline_less_record_reads_only_events_inside_the_age_window() {
        let now = 1_900_000_000_u64;
        let at = |secs: u64| fgos_identity::text::iso_utc(secs, 0);
        assert!(within_age_window(&at(now - MAX_AGE_SEC), now));
        assert!(within_age_window(
            &at(now - MAX_AGE_SEC - CLOCK_SKEW_SEC),
            now
        ));
        assert!(!within_age_window(
            &at(now - MAX_AGE_SEC - CLOCK_SKEW_SEC - 1),
            now
        ));
        assert!(!within_age_window("not a time", now));
    }

    #[test]
    fn the_shortest_body_lifetime_is_the_longest_age_at_which_a_header_is_still_taken() {
        assert_eq!(
            crate::wiring::mailbox_config::MIN_BODY_LIFETIME_SEC,
            MAX_AGE_SEC + CLOCK_SKEW_SEC
        );
    }

    #[test]
    fn only_a_mail_that_passes_every_check_in_order_is_taken_and_each_failure_has_its_own_counted_reason(
    ) {
        let sender = state_root("sender");
        let receiver = state_root("receiver");
        let machine = machine::read(&sender).unwrap();
        let reason =
            |result: Result<_, (CounterReason, String)>| result.err().map(|(reason, _)| reason);

        let good = signed(&sender, &format!("{machine}/s1"), &machine, "hi");
        // Seen but not confirmed: dropped while confirmation is required, taken when it is not.
        assert_eq!(
            reason(verify(&receiver, &good, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteUnconfirmed)
        );
        assert!(verify(&receiver, &good, TS, NOW, &cross(false)).is_ok());
        let fingerprint = signing::key_fingerprint(&sender).unwrap().unwrap();
        pins::confirm(&receiver, &machine, &fingerprint).unwrap();
        let taken = verify(&receiver, &good, TS, NOW, &cross(true))
            .expect("a confirmed machine's mail is taken");
        assert_eq!(
            (taken.from.as_str(), taken.machine.as_str()),
            ("s1", machine.as_str())
        );
        assert_eq!(taken.body, Body::Inline("hi".into()));

        let mut forged = good.clone();
        forged["body"] = json!("changed after signing");
        assert_eq!(
            reason(verify(&receiver, &forged, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteSignature)
        );
        let mut unsigned = good.clone();
        unsigned.as_object_mut().unwrap().remove("sig");
        assert_eq!(
            reason(verify(&receiver, &unsigned, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteSignature)
        );

        // A session its signer does not own, or a payload of the wrong shape.
        let stolen = signed(&sender, "other-machine/s1", &machine, "hi");
        assert_eq!(
            reason(verify(&receiver, &stolen, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteMalformed)
        );
        let mut shapeless = good.clone();
        shapeless["kind"] = json!("notice");
        assert_eq!(
            reason(verify(&receiver, &shapeless, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteMalformed)
        );

        // Older than the maximum age plus the clock tolerance.
        let old = NOW + MAX_AGE_SEC + 301;
        assert_eq!(
            reason(verify(&receiver, &good, TS, old, &cross(true))),
            Some(CounterReason::RemoteStale)
        );
        assert!(verify(&receiver, &good, TS, NOW + MAX_AGE_SEC, &cross(true)).is_ok());

        // Signed by another machine than the one the payload names.
        let impostor = state_root("impostor");
        let claimed = signed(&impostor, &format!("{machine}/s1"), &machine, "hi");
        assert_eq!(
            reason(verify(&receiver, &claimed, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteSignature)
        );

        // ackWithinSec is taken in versions 1-3 under that version's own domain, with the reply
        // target beside it; a value of the wrong type or range is malformed, never ignored.
        let from_id = format!("{machine}/s1");
        let flagged = |v: u64, domain: &str, edit: &dyn Fn(&mut Value)| {
            let mut payload = json!({
                "v": v, "id": "a1", "from": { "id": from_id, "machine": machine },
                "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message",
                "sentAt": "2026-10-29T00:00:00.000Z",
            });
            match v {
                3 => {
                    payload["bodyHash"] = json!("a".repeat(64));
                    payload["bodyBytes"] = json!(2);
                }
                _ => payload["body"] = json!("hi"),
            }
            if v == 2 {
                payload["wake"] = json!(true);
            }
            payload["ackWithinSec"] = json!(600);
            payload["reply_to"] = json!("origin-id");
            edit(&mut payload);
            sign_payload(&sender, domain, payload).unwrap()
        };
        for (v, domain) in [
            (1, SENT_DOMAIN),
            (2, SENT_DOMAIN_WAKE),
            (3, SENT_DOMAIN_BODY_REF),
        ] {
            let taken = verify(
                &receiver,
                &flagged(v, domain, &|_| {}),
                TS,
                NOW,
                &cross(true),
            )
            .expect("a flagged mail of this version is taken");
            assert_eq!(taken.ack_within_sec, Some(600), "version {v}");
            assert_eq!(taken.reply_to.as_deref(), Some("origin-id"), "version {v}");
            let plain = flagged(v, domain, &|p| {
                let object = p.as_object_mut().unwrap();
                object.remove("ackWithinSec");
                object.remove("reply_to");
            });
            let taken = verify(&receiver, &plain, TS, NOW, &cross(true)).unwrap();
            assert_eq!((taken.ack_within_sec, taken.reply_to), (None, None));
        }
        let bad = |value: Value| {
            reason(verify(
                &receiver,
                &flagged(1, SENT_DOMAIN, &|p| p["ackWithinSec"] = value.clone()),
                TS,
                NOW,
                &cross(true),
            ))
        };
        let expect = Some(CounterReason::RemoteMalformed);
        for value in [json!(0), json!(-5), json!(1.5), json!("600"), json!(null)] {
            assert_eq!(bad(value.clone()), expect, "{value}");
        }
        assert_eq!(bad(json!(MAX_AGE_SEC + 1)), expect);
        assert!(bad(json!(MAX_AGE_SEC)).is_none());
        let reply_not_text = flagged(1, SENT_DOMAIN, &|p| p["reply_to"] = json!(7));
        assert_eq!(
            reason(verify(&receiver, &reply_not_text, TS, NOW, &cross(true))),
            expect
        );
    }

    #[test]
    fn a_wake_is_signed_as_version_two_under_its_own_domain_and_only_a_confirmed_machine_ever_wakes(
    ) {
        let sender = state_root("wake-sender");
        let receiver = state_root("wake-receiver");
        let machine = machine::read(&sender).unwrap();
        let from_id = format!("{machine}/s1");
        let reason =
            |result: Result<_, (CounterReason, String)>| result.err().map(|(reason, _)| reason);
        let wake_payload = |v: u64, domain: &str| {
            let payload = json!({
                "v": v, "id": "w1", "from": { "id": from_id, "machine": machine },
                "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message", "body": "hi",
                "sentAt": "2026-10-29T00:00:00.000Z", "wake": true,
            });
            sign_payload(&sender, domain, payload).unwrap()
        };
        let wake_v2 = wake_payload(2, SENT_DOMAIN_WAKE);

        // Seen, not confirmed, with confirmation not required: the mail is taken, its wake is not.
        let seen = verify(&receiver, &wake_v2, TS, NOW, &cross(false))
            .expect("plain mail from a seen machine is taken");
        assert!(!seen.wake);
        let fingerprint = signing::key_fingerprint(&sender).unwrap().unwrap();
        pins::confirm(&receiver, &machine, &fingerprint).unwrap();
        let confirmed = verify(&receiver, &wake_v2, TS, NOW, &cross(true))
            .expect("a confirmed machine's wake mail is taken");
        assert!(confirmed.wake);

        // Version 1 never carries a wake, and a version 2 event is signed under the wake domain only.
        let plain = signed(&sender, &from_id, &machine, "hi");
        assert!(
            !verify(&receiver, &plain, TS, NOW, &cross(true))
                .unwrap()
                .wake
        );
        let mut flagged = plain.clone();
        flagged["wake"] = json!(true);
        assert_eq!(
            reason(verify(&receiver, &flagged, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteMalformed)
        );
        let wrong_domain = wake_payload(2, SENT_DOMAIN);
        assert_eq!(
            reason(verify(&receiver, &wrong_domain, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteSignature)
        );
        let mut no_flag = wake_v2.clone();
        no_flag.as_object_mut().unwrap().remove("wake");
        assert_eq!(
            reason(verify(&receiver, &no_flag, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteMalformed)
        );
        let mut v3 = wake_payload(3, SENT_DOMAIN_WAKE);
        v3["v"] = json!(3);
        assert_eq!(
            reason(verify(&receiver, &v3, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteMalformed)
        );
    }

    #[test]
    fn a_body_reference_header_goes_stale_by_the_same_age_rule_which_ends_any_hold() {
        let sender = state_root("ref-stale-sender");
        let receiver = state_root("ref-stale-receiver");
        let machine = machine::read(&sender).unwrap();
        let payload = json!({
            "v": 3, "id": "r1", "from": { "id": format!("{machine}/s1"), "machine": machine },
            "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message",
            "bodyHash": "a".repeat(64), "bodyBytes": 5, "sentAt": "2026-10-29T00:00:00.000Z",
        });
        let header = sign_payload(&sender, SENT_DOMAIN_BODY_REF, payload).unwrap();
        // Age is judged before any body is looked up, so a header held for want of its body is
        // dropped the first time it is read past the age limit.
        assert!(verify(&receiver, &header, TS, NOW + MAX_AGE_SEC, &cross(false)).is_ok());
        assert_eq!(
            verify(
                &receiver,
                &header,
                TS,
                NOW + MAX_AGE_SEC + 301,
                &cross(false)
            )
            .err()
            .map(|(reason, _)| reason),
            Some(CounterReason::RemoteStale)
        );
    }

    #[test]
    fn a_body_reference_mail_is_signed_under_its_own_domain_with_an_optional_signed_wake() {
        let sender = state_root("ref-sender");
        let receiver = state_root("ref-receiver");
        let machine = machine::read(&sender).unwrap();
        let from_id = format!("{machine}/s1");
        let hash = "a".repeat(64);
        let reason =
            |result: Result<_, (CounterReason, String)>| result.err().map(|(reason, _)| reason);
        let header = |edit: &dyn Fn(&mut Value), domain: &str| {
            let mut payload = json!({
                "v": 3, "id": "r1", "from": { "id": from_id, "machine": machine },
                "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message",
                "bodyHash": hash, "bodyBytes": 5, "sentAt": "2026-10-29T00:00:00.000Z",
            });
            edit(&mut payload);
            sign_payload(&sender, domain, payload).unwrap()
        };
        let plain = header(&|_| {}, SENT_DOMAIN_BODY_REF);
        let taken = verify(&receiver, &plain, TS, NOW, &cross(false)).expect(
            "a body reference from a seen machine is taken when confirmation is not required",
        );
        assert_eq!(
            taken.body,
            Body::Held {
                hash: hash.clone(),
                bytes: 5
            }
        );
        assert!(!taken.wake);
        assert_eq!(
            reason(verify(&receiver, &plain, TS, NOW, &cross(true))),
            Some(CounterReason::RemoteUnconfirmed)
        );

        // Wake rides the same domain as a signed field, and only a confirmed machine ever wakes.
        let woken = header(&|p| p["wake"] = json!(true), SENT_DOMAIN_BODY_REF);
        assert!(
            !verify(&receiver, &woken, TS, NOW, &cross(false))
                .unwrap()
                .wake
        );
        let fingerprint = signing::key_fingerprint(&sender).unwrap().unwrap();
        pins::confirm(&receiver, &machine, &fingerprint).unwrap();
        assert!(
            verify(&receiver, &woken, TS, NOW, &cross(true))
                .unwrap()
                .wake
        );

        let malformed = |edit: &dyn Fn(&mut Value)| {
            reason(verify(
                &receiver,
                &header(edit, SENT_DOMAIN_BODY_REF),
                TS,
                NOW,
                &cross(true),
            ))
        };
        let expect = Some(CounterReason::RemoteMalformed);
        assert_eq!(malformed(&|p| p["body"] = json!("inline too")), expect);
        assert_eq!(malformed(&|p| p["wake"] = json!(false)), expect);
        assert_eq!(
            malformed(&|p| p["bodyHash"] = json!("A".repeat(64))),
            expect
        );
        assert_eq!(
            malformed(&|p| p["bodyHash"] = json!("a".repeat(63))),
            expect
        );
        assert_eq!(malformed(&|p| p["bodyBytes"] = json!("5")), expect);
        assert_eq!(malformed(&|p| p["bodyBytes"] = json!(2049)), expect);
        assert_eq!(
            malformed(&|p| {
                p.as_object_mut().unwrap().remove("bodyBytes");
            }),
            expect
        );
        assert_eq!(
            reason(verify(
                &receiver,
                &header(&|_| {}, SENT_DOMAIN),
                TS,
                NOW,
                &cross(true)
            )),
            Some(CounterReason::RemoteSignature),
            "version 3 is not valid under the version 1 domain"
        );
    }
}
