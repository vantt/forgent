//! The `mail` channel's receiver (mailbox): a mail that came over the direct link is taken into
//! this project's mailbox record early. The same event also travels through Git, so whatever the
//! link cannot judge is answered `not-ready` and records nothing: the Git copy is then judged as
//! if the link did not exist. An item whose body is an answer completes a send of this machine.
//!
//! A link take marks nothing of the shared log as taken and sets no baseline; only the read of that
//! log does. Settlements stay events in Git.

use fgos_message_bus::item::{Answer, Item, Refusal};
use std::path::Path;

pub(super) fn deliver(project: &Path, items: &[&Item]) -> Vec<Answer> {
    items.iter().map(|item| receive(project, item)).collect()
}

#[cfg(not(unix))]
fn receive(_project: &Path, item: &Item) -> Answer {
    Answer::refusal(&item.id, Refusal::NotReady)
}

#[cfg(unix)]
fn receive(project: &Path, item: &Item) -> Answer {
    let fgos_dir = project.join(".fgos");
    if item.body.get("answer").is_some() {
        return crate::wiring::mailbox_verbs::link_receipts::answered(&fgos_dir, item);
    }
    let answer = |answer: &str, code: Option<&str>| Answer {
        id: item.id.clone(),
        answer: answer.to_owned(),
        code: code.map(str::to_owned),
    };
    match unix::take(&fgos_dir, item) {
        Ok(unix::Taken::Received) => answer("received", None),
        Ok(unix::Taken::AlreadyJudged) => answer("already-judged", None),
        Ok(unix::Taken::Refused(code)) => answer("refused", Some(code)),
        Err(unix::NotReady) => Answer::refusal(&item.id, Refusal::NotReady),
    }
}

#[cfg(unix)]
mod unix {
    use crate::wiring::mailbox_body::sha256_hex;
    use crate::wiring::mailbox_config::project_mailbox;
    use crate::wiring::mailbox_identity::state_root;
    use crate::wiring::mailbox_ingest::{self, Body};
    use crate::wiring::mailbox_sync::remote_nudge;
    use fgos_identity::current::machine_info;
    use fgos_identity::text::iso_utc_secs;
    use fgos_mailbox::adapters::TestedClis;
    use fgos_mailbox::record::{IngestBatch, Record, Reported, Wait};
    use fgos_mailbox_core::{CounterReason, Ingested, Timestamp, LINK_IDS_PER_MACHINE};
    use fgos_message_bus::item::Item;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    pub(super) enum Taken {
        /// The record holds the mail, taken now or before.
        Received,
        AlreadyJudged,
        Refused(&'static str),
    }

    /// Nothing was recorded; Git carries the mail.
    pub(super) struct NotReady;

    impl<E: std::fmt::Display> From<E> for NotReady {
        fn from(why: E) -> Self {
            eprintln!("fgos internal message-bus deliver: mail: {why}");
            NotReady
        }
    }

    pub(super) fn take(fgos_dir: &Path, item: &Item) -> Result<Taken, NotReady> {
        let (loaded, cross) = project_mailbox(fgos_dir).map_err(|failure| failure.reason())?;
        let (Some(main), Some(root), true) = (fgos_dir.parent(), state_root(), cross.enabled)
        else {
            return Err(NotReady);
        };
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let (now, now_secs) = (Timestamp::from_millis(millis), millis / 1000);

        let payload = &item.body["payload"];
        // The age of a link copy is judged by the signed time: the event's own time is not signed.
        let sent_at = payload["sentAt"].as_str().unwrap_or_default();
        if iso_utc_secs(sent_at)
            .is_some_and(|at| at > now_secs.saturating_add(mailbox_ingest::CLOCK_SKEW_SEC))
        {
            return Err(NotReady);
        }
        let refused = |reason: CounterReason| Ok(Taken::Refused(reason.code()));
        // The link proved which machine sent the item; only that machine's own mail is taken. This
        // comes before the signature check, which pins an unknown machine.
        if item.from.as_deref() != payload["from"]["machine"].as_str() {
            return refused(CounterReason::RemoteSignature);
        }
        let mut mail = match mailbox_ingest::verify(&root, payload, sent_at, now_secs, &cross) {
            Ok(mail) => mail,
            Err((reason, _)) => return refused(reason),
        };
        let machine = machine_info(&root).map_err(|r| r.reason)?;
        if payload["to"]["machine"].as_str() != Some(machine.id.as_str()) {
            return refused(CounterReason::RemoteMisaddressed);
        }
        if let Body::Held { hash, bytes } = &mail.body {
            let beside = item.body["body"]
                .as_str()
                .filter(|text| text.len() as u64 == *bytes && sha256_hex(text.as_bytes()) == *hash);
            let Some(text) = beside else {
                return refused(CounterReason::RemoteMalformed);
            };
            mail.body = Body::Inline(text.to_owned());
        }
        let Body::Inline(body) = &mail.body else {
            return refused(CounterReason::RemoteMalformed);
        };

        let record = Record::open(fgos_dir)?;
        let wait = Wait::Ms(loaded.hook.verbs.lock_wait_ms);
        let limits = &loaded.limits;
        // What an earlier take left: the mail itself, or only the memory of its id.
        let look = || {
            record.hold(wait, now, limits, |state, _| {
                Reported::unchanged((
                    state.remote_baselined(),
                    state.remote_cursor().clone(),
                    state.holds_remote(&mail.machine, &mail.id),
                    state.taken_ids(now, limits),
                ))
            })
        };
        let (baselined, cursor, holds, taken) = look()?.value.value;
        if !baselined {
            return Err(NotReady);
        }
        if holds {
            return Ok(Taken::Received);
        }
        if taken.knows(&mail.machine, &mail.id) {
            return Ok(Taken::AlreadyJudged);
        }
        if taken.held_by(&mail.machine) >= LINK_IDS_PER_MACHINE {
            return Err(NotReady);
        }
        let owners = mailbox_ingest::published_heads(fgos_dir, &root, limits)?;
        let Some((_, to)) = owners.iter().find(|(id, _)| *id == mail.to_id) else {
            return Err(NotReady);
        };
        let handle = mailbox_ingest::handle_of(main, &root, &machine.id, &mail.from_id);
        let (stop_drains, nudge_clis) = (
            TestedClis::embedded().stop_drains(),
            TestedClis::embedded().nudge_clis(),
        );
        let mails = [mailbox_ingest::remote_mail(
            &mail,
            body,
            handle.as_deref(),
            to,
            &stop_drains,
            &nudge_clis,
        )];
        let held = record.ingest(
            &IngestBatch {
                mails: &mails,
                drops: &[],
                refusals: &[],
                cursor: &cursor,
            },
            wait,
            now,
            limits,
        )?;
        match held.value.value.into_iter().next() {
            Some(Ok(Ingested::Recorded { wake, .. })) => {
                if let Some(sent) = remote_nudge(&loaded)(&wake) {
                    eprintln!("fgos internal message-bus deliver: nudge: {sent:?}");
                }
                Ok(Taken::Received)
            }
            // Another delivery or the read of the log took it in between.
            Some(Ok(Ingested::Duplicate)) => Ok(if look()?.value.value.2 {
                Taken::Received
            } else {
                Taken::AlreadyJudged
            }),
            Some(Err(refusal)) => Ok(Taken::Refused(refusal.code())),
            None => Err(NotReady),
        }
    }
}
