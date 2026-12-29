//! The sender's side of mail over the direct link between two machines. Once the event of a send
//! is in the shared log, a copy is handed to message-bus, and what the other machine answers is
//! kept in one small machine-local file beside the record. Git still carries the mail and its
//! settlement: nothing here changes what `send` answers, and a settlement always wins over a
//! receipt.
use super::super::mailbox_config::project_mailbox;
use super::super::mailbox_remote::Context;
use fgos_fgosd::files::Machine;
use fgos_identity::text::{iso_utc_now, iso_utc_secs};
use fgos_mailbox::record::{Paths, Record, Reported, Wait};
use fgos_mailbox_core::Timestamp;
use fgos_message_bus::item::{Answer, Item, Refusal};
use fgos_message_bus::outbox::{self, Outbox};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "link-receipts.json";
const KEPT: usize = 500;
const KEPT_MS: u64 = 7 * 86_400 * 1000;
/// How many of the latest sends `linkReceipts` measures, and how long one may wait for its answer
/// before it counts as unanswered.
const MEASURED: usize = 100;
const UNANSWERED_AFTER_MS: u64 = 30_000;

/// One mail handed to the link. Times are this machine's clock in milliseconds; `sent_at_ms` is
/// the signed `sentAt` of the mail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    /// The mail id.
    pub id: String,
    /// The id of the item that carried it, which the answer names.
    pub item: String,
    pub machine: String,
    pub sent_at_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received_at_ms: Option<u64>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// An `iso_utc` instant in milliseconds.
fn millis(text: &str) -> Option<u64> {
    let fraction = text
        .split_once('.')
        .and_then(|(_, rest)| rest.get(..3))
        .and_then(|digits| digits.parse::<u64>().ok())
        .unwrap_or(0);
    Some(iso_utc_secs(text)?.saturating_mul(1000) + fraction)
}

fn file(fgos_dir: &Path) -> PathBuf {
    Paths::new(fgos_dir).sync_log().with_file_name(FILE)
}

/// The receipts, oldest first. A file that cannot be read holds none: it is a measurement, and
/// the settlements in the shared log still say what became of each mail.
pub fn load(fgos_dir: &Path) -> Vec<Receipt> {
    std::fs::read(file(fgos_dir))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Called only inside a hold of the record, which serialises the writers.
fn save(fgos_dir: &Path, mut receipts: Vec<Receipt>, now_ms: u64) {
    receipts.retain(|r| now_ms.saturating_sub(r.sent_at_ms) <= KEPT_MS);
    receipts.drain(..receipts.len().saturating_sub(KEPT));
    let file = file(fgos_dir);
    if let (Some(dir), Ok(bytes)) = (file.parent(), serde_json::to_vec(&receipts)) {
        let _ = fgos_durable_file::replace_unsynced(dir, FILE, &bytes);
    }
}

/// Hands the mail of one recorded send to message-bus, when one accepts items on this machine.
pub fn submit_sent(ctx: &Context<'_>, main: &Path, payload: &Value, body: &str, machine: &str) {
    // The lock of the bus is under the account's own home, whatever the state root says: one
    // account runs one bus.
    let Some(home) = fgos_process::facts::account_home() else {
        return;
    };
    let open_lock = Machine::of_home(&home)
        .lock_root()
        .join("message-bus-open.lock");
    submit(ctx, &open_lock, main, payload, body, machine);
}

fn submit(
    ctx: &Context<'_>,
    open_lock: &Path,
    main: &Path,
    payload: &Value,
    body: &str,
    machine: &str,
) {
    let (Some(id), Some(sent_at_ms)) = (
        payload["id"].as_str(),
        payload["sentAt"].as_str().and_then(millis),
    ) else {
        return;
    };
    let mut item = json!({ "payload": payload, "ts": iso_utc_now() });
    if payload.get("body").is_none() {
        item["body"] = Value::from(body);
    }
    // The item and its receipt are written in one hold, so an answer cannot be read before the
    // receipt it completes exists.
    let _ = ctx.record.hold(ctx.wait, ctx.now, ctx.limits, |_, _| {
        let now = now_ms();
        let outbox = Outbox::of_checkout(main);
        if let Ok(item) = outbox::submit(open_lock, &outbox, "mail", Some(machine), item, now) {
            let mut receipts = load(ctx.fgos_dir);
            receipts.push(Receipt {
                id: id.to_owned(),
                item,
                machine: machine.to_owned(),
                sent_at_ms,
                received_at_ms: None,
            });
            save(ctx.fgos_dir, receipts, now);
        }
        Reported::unchanged(())
    });
}

/// Takes the other machine's answer to a mail this machine submitted: the item's body is the
/// answer itself. Only `received`, from the machine the mail went to, completes a receipt.
pub fn answered(fgos_dir: &Path, item: &Item) -> Answer {
    let done = Answer {
        id: item.id.clone(),
        answer: "done".to_owned(),
        code: None,
    };
    if item.body["answer"] != "received" {
        return done;
    }
    let held = project_mailbox(fgos_dir).ok().and_then(|(loaded, _)| {
        let now = now_ms();
        let wait = Wait::Ms(loaded.hook.verbs.lock_wait_ms);
        Record::open(fgos_dir)
            .ok()?
            .hold(wait, Timestamp::from_millis(now), &loaded.limits, |_, _| {
                let mut receipts = load(fgos_dir);
                if let Some(receipt) = receipts.iter_mut().find(|r| {
                    item.body["id"] == r.item.as_str()
                        && item.from.as_deref() == Some(r.machine.as_str())
                        && r.received_at_ms.is_none()
                }) {
                    receipt.received_at_ms = Some(now);
                    save(fgos_dir, receipts, now);
                }
                Reported::unchanged(())
            })
            .ok()
    });
    match held {
        Some(_) => done,
        None => Answer::refusal(&item.id, Refusal::NotReady),
    }
}

/// What the latest sends over the link came to. A mail unanswered past the limit counts as slower
/// than any answer, so a percentile that falls on one is `null`; a younger unanswered one is not
/// judged yet.
pub fn measured(receipts: &[Receipt], now_ms: u64) -> Value {
    let recent = &receipts[receipts.len().saturating_sub(MEASURED)..];
    let answered = recent.iter().filter(|r| r.received_at_ms.is_some()).count();
    let mut took: Vec<u64> = recent
        .iter()
        .filter_map(|r| match r.received_at_ms {
            Some(at) => Some(at.saturating_sub(r.sent_at_ms)),
            None => (now_ms.saturating_sub(r.sent_at_ms) > UNANSWERED_AFTER_MS).then_some(u64::MAX),
        })
        .collect();
    took.sort_unstable();
    let percentile = |percent: usize| {
        let rank = (took.len() * percent).div_ceil(100);
        rank.checked_sub(1)
            .and_then(|i| took.get(i))
            .filter(|ms| **ms != u64::MAX)
    };
    json!({
        "submitted": recent.len(),
        "answered": answered,
        "unanswered": took.iter().filter(|ms| **ms == u64::MAX).count(),
        "medianMs": percentile(50),
        "p99Ms": percentile(99),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_holder_lock::port::{acquire, Acquire, Mode, Resource, Wait as LockWait};
    use fgos_mailbox_core::Limits;

    #[test]
    fn a_send_over_the_link_leaves_one_item_and_its_receipt_only_while_a_bus_accepts_items() {
        let main = std::env::temp_dir().join(format!("fgos-link-submit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&main);
        let fgos_dir = main.join(".fgos");
        std::fs::create_dir_all(&fgos_dir).unwrap();
        let record = Record::open(&fgos_dir).unwrap();
        let limits: Limits = fgos_mailbox::limits::load(None).unwrap().limits;
        let cross = super::super::super::mailbox_config::CrossMachine {
            enabled: true,
            require_confirmed: true,
            body_ref: true,
            body_lifetime_sec: 604_800,
            remote: "origin".into(),
            sync_interval_sec: 60,
        };
        let ctx = Context {
            fgos_dir: &fgos_dir,
            record: &record,
            limits: &limits,
            cross: &cross,
            wait: Wait::Try,
            now: Timestamp::from_millis(now_ms()),
        };
        // A header whose body is kept by reference carries none, so the item carries it beside.
        let payload = json!({ "id": "m1", "sentAt": iso_utc_now(), "bodyHash": "x" });
        let lock = main.join("message-bus-open.lock");
        let outbox = Outbox::of_checkout(&main);

        submit(&ctx, &lock, &main, &payload, "hello", "beta");
        assert!(outbox.list().is_empty());
        assert!(load(&fgos_dir).is_empty());

        let resource = Resource::new("message-bus-open", &lock);
        let held = acquire(&resource, Mode::Ex, LockWait::Try, 0);
        assert!(matches!(held, Acquire::Acquired(_)), "{held:?}");
        submit(&ctx, &lock, &main, &payload, "hello", "beta");
        let entries = outbox.list();
        let item = outbox.take(&entries[0]).unwrap();
        assert_eq!((entries.len(), item.to.as_deref()), (1, Some("beta")));
        assert_eq!(item.body["body"], "hello");
        assert_eq!(item.body["payload"], payload);
        let receipts = load(&fgos_dir);
        assert_eq!(
            (receipts[0].id.as_str(), receipts[0].item.as_str()),
            ("m1", item.id.as_str())
        );
        drop(held);
        let _ = std::fs::remove_dir_all(&main);
    }

    #[test]
    fn a_mail_unanswered_past_the_limit_is_slower_than_every_answered_one() {
        let receipt = |sent_at_ms, took: Option<u64>| Receipt {
            id: "m".into(),
            item: "i".into(),
            machine: "beta".into(),
            sent_at_ms,
            received_at_ms: took.map(|t| sent_at_ms + t),
        };
        let receipts = [
            receipt(0, Some(100)),
            receipt(0, Some(300)),
            receipt(0, None),
            receipt(99_000, None),
        ];
        assert_eq!(
            measured(&receipts, 100_000),
            json!({ "submitted": 4, "answered": 2, "unanswered": 1, "medianMs": 300, "p99Ms": null })
        );
    }
}
