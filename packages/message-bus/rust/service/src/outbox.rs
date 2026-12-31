//! The outbox of one project: one file per item under `<main checkout>/.fgos/runtime/message-bus/outbox/`. A sender
//! writes, the bus lists and takes. Nothing is written while no bus accepts items, so nothing piles up.

use crate::declare::Declared;
use crate::item::{channel, Delivery, Item, Refusal, Service};
use fgos_holder_lock::port::{probe, Probe, Resource};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The file beside the outbox that holds this checkout's clone id.
const CLONE_FILE: &str = "clone";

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

    /// Read from the name. `None` for a file written without it.
    fn channel(&self) -> Option<&str> {
        let parts: Vec<&str> = self.name().split('.').collect();
        (parts.len() == 5).then(|| parts[2])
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

    /// The clone id this checkout's senders last named, if any.
    pub fn clone_id(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.dir.with_file_name(CLONE_FILE)).ok()?;
        Some(text.trim().to_owned()).filter(|id| !id.is_empty())
    }

    fn declare_clone(&self, id: &str) {
        if self.clone_id().as_deref() == Some(id) {
            return;
        }
        // A lost write is made again by the next item; until then an item for this clone reaches it still.
        if let Some(dir) = self.dir.parent() {
            if std::fs::create_dir_all(dir).is_ok() {
                let _ = fgos_durable_file::replace_unsynced(dir, CLONE_FILE, id.as_bytes());
            }
        }
    }

    /// Writes `item` whole or not at all. Over its channel's cap that channel's oldest cast item makes room. A soft
    /// cap: senders writing at the same instant may pass it by their number.
    pub fn write(&self, item: &Item) -> Result<(), Refusal> {
        let row = channel(&item.channel).ok_or(Refusal::UnknownChannel)?;
        let bytes = serde_json::to_vec(item).map_err(|_| Refusal::NotReady)?;
        std::fs::create_dir_all(&self.dir).map_err(|_| Refusal::NotReady)?;
        let mut held = self.list();
        held.retain(|entry| entry.channel() == Some(row.name.as_str()));
        while held.len() >= row.outbox_cap {
            // A merged channel gives up the older item of the same name first: the new one replaces what it said.
            let same = (row.delivery == Delivery::Merge)
                .then(|| {
                    held.iter().position(|entry| {
                        entry.is_cast()
                            && read(&entry.path).is_some_and(|old| old.name == item.name)
                    })
                })
                .flatten();
            let oldest = same
                .or_else(|| held.iter().position(Entry::is_cast))
                .ok_or(Refusal::QueueFull)?;
            remove(&held.remove(oldest).path);
        }
        let name = format!(
            "{:013}.{}.{}.{}.json",
            item.created_at_ms,
            row.service.as_str(),
            row.name,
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

/// How an item is routed beyond its channel.
#[derive(Debug, Clone, Default)]
pub struct Route<'a> {
    /// The destination machine; `None` is every usable peer.
    pub to: Option<&'a str>,
    /// The destination clone; `None` is every clone of the project there.
    pub to_clone: Option<&'a str>,
    /// The sending clone.
    pub clone: Option<&'a str>,
    /// Waits for the new items of its project.
    pub catch_up: bool,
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
    let route = Route {
        to,
        ..Route::default()
    };
    submit_routed(open_lock, outbox, channel_name, route, body, now_ms)
}

/// [`submit`] for a sender that names its clone, the destination clone or a catch-up item.
pub fn submit_routed(
    open_lock: &Path,
    outbox: &Outbox,
    channel_name: &str,
    route: Route<'_>,
    body: Value,
    now_ms: u64,
) -> Result<String, Refusal> {
    send(
        open_lock,
        outbox,
        channel_name,
        (None, None),
        (route, None),
        body,
        now_ms,
    )
}

/// [`submit_routed`] for a caller that bounds the item's life: it is worth delivering for `lifetime_ms`, never longer
/// than the channel's `deadlineMs`, which the other doors give it.
pub fn submit_lasting(
    open_lock: &Path,
    outbox: &Outbox,
    channel_name: &str,
    route: Route<'_>,
    lifetime_ms: u64,
    body: Value,
    now_ms: u64,
) -> Result<String, Refusal> {
    send(
        open_lock,
        outbox,
        channel_name,
        (None, None),
        (route, Some(lifetime_ms)),
        body,
        now_ms,
    )
}

/// The door of an event: `name` must be one a producer declares, and goes on that declaration's channel.
pub fn submit_event(
    open_lock: &Path,
    outbox: &Outbox,
    declared: &Declared,
    (name, level): (&str, Option<&str>),
    route: Route<'_>,
    body: Value,
    now_ms: u64,
) -> Result<String, Refusal> {
    let event = declared.event(name).ok_or(Refusal::UndeclaredName)?;
    send(
        open_lock,
        outbox,
        event.channel(),
        (Some(name), level),
        (route, None),
        body,
        now_ms,
    )
}

fn send(
    open_lock: &Path,
    outbox: &Outbox,
    channel_name: &str,
    (name, level): (Option<&str>, Option<&str>),
    (route, lifetime_ms): (Route<'_>, Option<u64>),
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
    if let Some(clone) = route.clone {
        outbox.declare_clone(clone);
    }
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let id = format!(
        "{now_ms:x}-{:x}-{:x}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    );
    outbox.write(&Item {
        name: name.map(str::to_owned),
        level: level.map(str::to_owned),
        v: 1,
        id: id.clone(),
        channel: row.name.clone(),
        to: route.to.map(str::to_owned),
        from: None,
        clone: route.clone.map(str::to_owned),
        to_clone: route.to_clone.map(str::to_owned),
        catch_up: route.catch_up,
        cancels: None,
        created_at_ms: now_ms,
        deadline_ms: now_ms
            .saturating_add(lifetime_ms.map_or(row.deadline_ms, |ms| ms.min(row.deadline_ms))),
        body,
    })?;
    Ok(id)
}

/// Cancels the query or command `call_id` that this checkout offered on `channel_name`: its bus answers the call
/// `cancelled` and tells the other one. A call already answered is left as it is.
pub fn cancel(
    open_lock: &Path,
    outbox: &Outbox,
    channel_name: &str,
    call_id: &str,
    now_ms: u64,
) -> Result<(), Refusal> {
    let row = channel(channel_name)
        .filter(|row| row.replies())
        .ok_or(Refusal::UnknownChannel)?;
    let lock = Resource::new("message-bus-open", open_lock);
    if !matches!(probe(&lock), Ok(Probe::Held)) {
        return Err(Refusal::NotRunning);
    }
    outbox.write(&Item {
        name: None,
        level: None,
        v: 1,
        id: format!("cancel-{call_id}"),
        channel: row.name.clone(),
        to: None,
        from: None,
        clone: None,
        to_clone: None,
        catch_up: false,
        cancels: Some(call_id.to_owned()),
        created_at_ms: now_ms,
        deadline_ms: now_ms.saturating_add(row.deadline_ms),
        body: Value::Null,
    })
}
