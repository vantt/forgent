//! What a full look at the durable place says to `events status`, kept beside the database under the mirror tips it
//! was made from. Opening the place reads the whole history of every mirror; while the tips are the same the answer
//! is the same, so `status` and the doctor row read this file instead. A sync writes it; a reader that finds other
//! tips, or no file, looks itself and writes nothing.

use crate::files::Layout;
use fgos_store_git::GitPlace;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const FILE: &str = "place-summary.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Summary {
    /// Every mirror ref of the remote, by name.
    tips: BTreeMap<String, String>,
    /// The mirrors the look could not use: machine, code and why.
    pub unusable: Vec<(String, String, String)>,
    /// The clones whose events are on this machine's ref.
    pub own_clones: BTreeSet<String>,
}

/// The mirror refs of `remote` among `refs`.
pub(crate) fn mirrors(refs: &BTreeMap<String, String>, remote: &str) -> BTreeMap<String, String> {
    let prefix = format!("refs/fgos/remotes/{remote}/events/");
    refs.iter()
        .filter(|(name, _)| name.starts_with(&prefix))
        .map(|(name, tip)| (name.clone(), tip.clone()))
        .collect()
}

impl Summary {
    pub(crate) fn of(place: &GitPlace, machine: &str, tips: BTreeMap<String, String>) -> Self {
        Self {
            tips,
            unusable: place
                .unusable()
                .map(|(of, refusal)| {
                    (
                        of.to_owned(),
                        refusal.code.as_str().to_owned(),
                        refusal.detail.clone(),
                    )
                })
                .collect(),
            own_clones: place.clones_on(machine),
        }
    }

    /// The kept answer, when it was made from exactly `tips`.
    pub(crate) fn kept(layout: &Layout, tips: &BTreeMap<String, String>) -> Option<Self> {
        let bytes = std::fs::read(layout.root.join(FILE)).ok()?;
        serde_json::from_slice::<Self>(&bytes)
            .ok()
            .filter(|summary| summary.tips == *tips)
    }

    /// A summary that cannot be written only makes the next reader look itself.
    pub(crate) fn keep(&self, layout: &Layout) {
        if let Ok(bytes) = serde_json::to_vec(self) {
            let _ = fgos_durable_file::replace_durably(&layout.root, FILE, &bytes);
        }
    }
}
