//! The `store-sync` channel's receiver (Store): what another clone's store sends, and the bus's own word that a link is
//! up, go to this project's store, which stores, compares and answers.

use crate::wiring::store_host;
use fgos_message_bus::item::{Answer, Item, Refusal};
use fgos_store_open::Arrived;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn deliver(project: &Path, items: &[&Item]) -> Vec<Answer> {
    let word = match take(project, items) {
        Ok(true) => Some("done"),
        Ok(false) => None,
        Err(why) => {
            eprintln!("fgos internal message-bus deliver: store-sync: {why}");
            None
        }
    };
    items
        .iter()
        .map(|item| match word {
            Some(word) => Answer {
                id: item.id.clone(),
                answer: word.to_owned(),
                code: None,
            },
            None => Answer::refusal(&item.id, Refusal::NotReady),
        })
        .collect()
}

/// False for a directory that is in no repository.
fn take(project: &Path, items: &[&Item]) -> Result<bool, String> {
    let arrived: Vec<Arrived> = items
        .iter()
        .filter_map(|item| {
            Some(Arrived {
                from: item.from.clone()?,
                clone: item.clone.clone(),
                body: item.body.clone(),
            })
        })
        .collect();
    let Some(mut store) =
        store_host::open_for_writing(project, "fgos").map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    for why in store.deliver(&arrived, now_ms).map_err(|e| e.to_string())? {
        eprintln!("fgos internal message-bus deliver: store-sync: {why}");
    }
    Ok(true)
}
