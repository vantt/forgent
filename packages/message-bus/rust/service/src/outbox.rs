//! The outbox of one project: one file per item under `<main checkout>/.fgos/runtime/message-bus/outbox/`. A sender
//! writes, the bus lists and takes. Nothing is written while no bus accepts items, so nothing piles up.

use crate::item::{channel, Item, Refusal, Service};
use fgos_holder_lock::port::{probe, Probe, Resource};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Items one outbox holds at most. A soft cap: senders writing at the same instant may pass it by their number.
pub const CAP: usize = 500;

/// The outbox directory of one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outbox {
    dir: PathBuf,
}

/// An item file of an outbox.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    path: PathBuf,
}

impl Entry {
    /// Read from the name, so making room reads no file.
    fn is_cast(&self) -> bool {
        self.name().split('.').nth(1) == Some(Service::Cast.as_str())
    }

    fn name(&self) -> &str {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
    }
}

impl Outbox {
    pub fn of_checkout(main_checkout: &Path) -> Self {
        Self {
            dir: main_checkout.join(".fgos/runtime/message-bus/outbox"),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Writes `item` whole or not at all. Over the cap the oldest cast item makes room.
    pub fn write(&self, item: &Item) -> Result<(), Refusal> {
        let row = channel(&item.channel).ok_or(Refusal::UnknownChannel)?;
        let bytes = serde_json::to_vec(item).map_err(|_| Refusal::NotReady)?;
        std::fs::create_dir_all(&self.dir).map_err(|_| Refusal::NotReady)?;
        let mut held = self.list();
        while held.len() >= CAP {
            let oldest = held
                .iter()
                .position(Entry::is_cast)
                .ok_or(Refusal::QueueFull)?;
            remove(&held.remove(oldest).path);
        }
        let name = format!(
            "{:013}.{}.{}.json",
            item.created_at_ms,
            row.service.as_str(),
            item.id
        );
        fgos_durable_file::replace_unsynced(&self.dir, &name, &bytes)
            .map(|_| ())
            .map_err(|_| Refusal::NotReady)
    }

    /// The item files, oldest first. A temporary file of a write under way is not one.
    pub fn list(&self) -> Vec<Entry> {
        let Ok(read) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut entries: Vec<Entry> = read
            .filter_map(Result::ok)
            .map(|found| Entry { path: found.path() })
            .filter(|entry| !entry.name().starts_with('.') && entry.name().ends_with(".json"))
            .collect();
        entries.sort();
        entries
    }

    /// Takes the item out of the outbox. `None` when it is already gone or does not hold an item; a broken file is
    /// removed, so it is not read again.
    pub fn take(&self, entry: &Entry) -> Option<Item> {
        let item = read(&entry.path);
        remove(&entry.path);
        item
    }

    /// Removes every item whose deadline has passed at `now_ms` and returns them, so their senders can be answered.
    pub fn expire(&self, now_ms: u64) -> Vec<Item> {
        self.list()
            .iter()
            .filter(|entry| read(&entry.path).is_none_or(|item| item.deadline_ms <= now_ms))
            .filter_map(|entry| self.take(entry))
            .collect()
    }
}

fn read(path: &Path) -> Option<Item> {
    serde_json::from_slice::<Item>(&std::fs::read(path).ok()?)
        .ok()
        .filter(|item| item.v == 1)
}

/// Removal is best effort: a file that stays is met again and dropped at its deadline.
fn remove(path: &Path) {
    let _ = std::fs::remove_file(path);
}

/// The one door of a sender. `open_lock` is the path of the registry lock `message-bus-open`, held by a bus only
/// while it accepts items: free means `not-running` and nothing is written. Never waits on a lock, and every
/// failure is an answer the caller may ignore: whatever was sent also travels its usual way.
pub fn submit(
    open_lock: &Path,
    outbox: &Outbox,
    channel_name: &str,
    to: Option<&str>,
    body: Value,
    now_ms: u64,
) -> Result<String, Refusal> {
    let row = channel(channel_name).ok_or(Refusal::UnknownChannel)?;
    if serde_json::to_vec(&body).map_or(true, |bytes| bytes.len() > row.max_bytes) {
        return Err(Refusal::TooLarge);
    }
    let lock = Resource::new("message-bus-open", open_lock);
    if !matches!(probe(&lock), Ok(Probe::Held)) {
        return Err(Refusal::NotRunning);
    }
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let id = format!(
        "{now_ms:x}-{:x}-{:x}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    );
    outbox.write(&Item {
        v: 1,
        id: id.clone(),
        channel: row.name.clone(),
        to: to.map(str::to_owned),
        from: None,
        created_at_ms: now_ms,
        deadline_ms: now_ms.saturating_add(row.deadline_ms),
        body,
    })?;
    Ok(id)
}
