//! Putting bodies into the outbox of the clone's main checkout, outside every lock. Nothing fails a caller: while no
//! bus accepts items nothing is written, and what was not carried is asked for when numbers are next compared.

use super::{highest, parts, state, wire::Body};
use crate::{files::Layout, lock::QueueLock};
use fgos_holder_lock::port::{probe, Probe, Resource};
use fgos_message_bus::{
    item::channel,
    outbox::{self, Outbox, Route},
};
use fgos_store_core::{envelope::Envelope, ports::lock::Lock, ports::peers::Message};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const CHANNEL: &str = "store-sync";
/// Room an item needs around the events it carries.
const AROUND: usize = 1024;

/// Where this clone's items go.
pub(crate) struct Outward<'a> {
    /// The lock the bus holds while it accepts items.
    bus: &'a Path,
    main: PathBuf,
    layout: &'a Layout,
    lock: &'a QueueLock,
    clone: Option<String>,
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

impl<'a> Outward<'a> {
    /// `None` while no bus accepts items, or where the clone has no main checkout.
    pub(crate) fn of(
        bus: &'a Path,
        layout: &'a Layout,
        lock: &'a QueueLock,
        clone: Option<String>,
    ) -> Option<Self> {
        let main = (layout.common_dir.file_name()? == ".git")
            .then(|| layout.common_dir.parent())??
            .to_owned();
        let open = Resource::new("message-bus-open", bus);
        matches!(probe(&open), Ok(Probe::Held)).then(|| Self {
            bus,
            main,
            layout,
            lock,
            clone,
        })
    }

    pub(super) fn send(&self, to: Option<(&str, Option<&str>)>, body: &Body, catch_up: bool) {
        let Some(max) = channel(CHANNEL).map(|row| row.max_bytes) else {
            return;
        };
        let Ok(value) = serde_json::to_value(body) else {
            return;
        };
        let bytes = value.to_string();
        let bodies = if bytes.len() <= max {
            vec![value]
        } else {
            parts::cut(bytes.as_bytes(), max)
                .into_iter()
                .filter_map(|part| serde_json::to_value(Body::Part(part)).ok())
                .collect()
        };
        for body in bodies {
            let route = Route {
                to: to.map(|to| to.0),
                to_clone: to.and_then(|to| to.1),
                clone: self.clone.as_deref(),
                catch_up,
            };
            let outbox = Outbox::of_checkout(&self.main);
            // Every refusal is one to ignore: the comparison of numbers asks again.
            if outbox::submit_routed(self.bus, &outbox, CHANNEL, route, body, now_ms()).is_err() {
                return;
            }
        }
    }

    /// The events, in as few items as hold them; one too long for an item goes alone and is cut.
    pub(super) fn send_events(
        &self,
        to: Option<(&str, Option<&str>)>,
        events: &[Envelope],
        catch_up: bool,
    ) {
        let max = channel(CHANNEL).map_or(0, |row| row.max_bytes);
        let mut ledgers: BTreeMap<&str, Vec<&Envelope>> = BTreeMap::new();
        for event in events {
            ledgers.entry(&event.stream).or_default().push(event);
        }
        for (ledger, events) in ledgers {
            let mut batch = Vec::new();
            let mut size = AROUND;
            for event in events {
                let length = serde_json::to_vec(event).map_or(0, |bytes| bytes.len() + 1);
                if !batch.is_empty() && size + length > max {
                    self.events_item(to, ledger, std::mem::take(&mut batch), catch_up);
                    size = AROUND;
                }
                size += length;
                batch.push(event.clone());
            }
            if !batch.is_empty() {
                self.events_item(to, ledger, batch, catch_up);
            }
        }
    }

    fn events_item(
        &self,
        to: Option<(&str, Option<&str>)>,
        ledger: &str,
        events: Vec<Envelope>,
        catch_up: bool,
    ) {
        let body = Body::Message {
            ledger: ledger.to_owned(),
            message: Message::Events { events },
        };
        self.send(to, &body, catch_up);
    }

    /// This clone's own new events, to every peer, with the instant noted.
    pub(crate) fn written(&self, events: &[Envelope]) {
        let now = now_ms();
        if let Ok(_guard) = self.lock.acquire() {
            if let Ok(mut state) = state::read(&self.layout.root) {
                for (writer, seq) in highest(events) {
                    state.sent(&writer, seq, now);
                }
                let _ = state::write(&self.layout.root, &state);
            }
        }
        self.send_events(None, events, false);
    }
}
