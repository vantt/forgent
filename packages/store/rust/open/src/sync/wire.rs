//! What a `store-sync` item carries: the messages of the rules of exchange, and pieces of one that is too long.

use super::parts::Part;
use fgos_store_core::ports::peers::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(super) enum Body {
    /// The bus's own word that the link to the sender is up: compare numbers with it.
    Link {
        up: bool,
    },
    /// The numbers of every ledger, asking for the receiver's own in return.
    Pulse {
        ledgers: BTreeMap<String, Message>,
        /// The ids the sender wrote under before: they are no clone any more.
        #[serde(default)]
        former: BTreeSet<String>,
    },
    /// The answer of a pulse.
    Numbers {
        ledgers: BTreeMap<String, Message>,
        #[serde(default)]
        former: BTreeSet<String>,
    },
    /// The numbers on disk after events arrived.
    Held {
        ledgers: BTreeMap<String, Message>,
    },
    /// Events, a floor or a request, of one ledger.
    Message {
        ledger: String,
        message: Message,
    },
    /// The way back holds the sender's store: it takes nothing in.
    NotReceiving {},
    Part(Part),
}
