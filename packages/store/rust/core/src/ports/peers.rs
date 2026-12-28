//! The other clones. Messages may be lost, repeated or reordered; the rules of exchange live in [`crate::sync`].
use crate::{envelope::Envelope, error::Error, floor::Floor, order::Positions};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Message {
    /// What the sender has on disk: the numbers, and the digest of each run of numbers.
    Numbers {
        held: Positions,
        hashes: BTreeMap<String, String>,
    },
    /// Send `writer`'s events from number `from`.
    Want {
        writer: String,
        from: u64,
    },
    Events {
        events: Vec<Envelope>,
    },
    Floor {
        floor: Box<Floor>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Received {
    /// The name the adapter gives the sender.
    pub from: String,
    pub message: Message,
}

pub trait Peers {
    /// The peers a message can be handed to now. That one is linked says nothing about its store receiving.
    fn linked(&self) -> Result<Vec<String>, Error>;
    /// Hands a message over without waiting for the peer. It may never arrive.
    fn send(&mut self, to: &str, message: &Message) -> Result<(), Error>;
    /// What has arrived since the last call.
    fn receive(&mut self) -> Result<Vec<Received>, Error>;
}
