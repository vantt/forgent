//! Loopback links for the tests. Every key is made here and every address is 127.0.0.1 with a port the system gives.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use fgos_message_bus_link::{Link, LinkKey, Peer, Received};
use tokio::sync::mpsc::Receiver;

pub struct Node {
    pub name: &'static str,
    pub key: LinkKey,
    pub link: Link,
    pub inbox: Receiver<Received>,
}

impl Node {
    pub fn new(name: &'static str) -> Self {
        Self::at(
            name,
            LinkKey::from_pkcs8(&LinkKey::generate().unwrap()).unwrap(),
            loopback(0),
        )
    }

    pub fn at(name: &'static str, key: LinkKey, listen: SocketAddr) -> Self {
        let (link, inbox) =
            Link::open(&key, &[listen], format!("hello from {name}").into_bytes()).unwrap();
        Self {
            name,
            key,
            link,
            inbox,
        }
    }

    pub fn address(&self) -> SocketAddr {
        self.link.local_addresses()[0]
    }

    /// Takes exactly these machines: each with its key and the addresses to dial it at.
    pub fn trusts(&self, peers: &[(&str, &LinkKey, Option<SocketAddr>)]) {
        let set: BTreeMap<String, Peer> = peers
            .iter()
            .map(|(name, key, address)| {
                let peer = Peer {
                    key: key.public(),
                    addresses: address.iter().copied().collect(),
                };
                (name.to_string(), peer)
            })
            .collect();
        self.link.set_peers(set);
    }

    pub fn connected_to(&self, machine: &str) -> bool {
        self.link
            .peers()
            .get(machine)
            .is_some_and(|state| state.hello.is_some())
    }

    pub fn dial_error(&self, machine: &str) -> Option<String> {
        self.link
            .peers()
            .get(machine)
            .and_then(|state| state.last_error.clone())
    }
}

pub fn loopback(port: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], port))
}

pub async fn until(what: &str, limit: Duration, mut holds: impl FnMut() -> bool) {
    let start = Instant::now();
    while !holds() {
        assert!(start.elapsed() < limit, "no {what} within {limit:?}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Long enough for several dials; a refusal that holds this long is not a slow connection.
pub const SEVERAL_DIALS: Duration = Duration::from_millis(2000);
