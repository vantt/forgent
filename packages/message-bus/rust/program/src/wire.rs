//! The open link, with a queue and a task for each peer so that a slow one delays no other.

use crate::Event;
use fgos_message_bus::decide::Carried;
use fgos_message_bus_link::{Link, LinkError, LinkKey, Peer, Received};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::mpsc::Sender as Events;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Semaphore};
use tokio::task::AbortHandle;

/// Sends under way at once to one peer, well under the streams a connection allows.
const IN_FLIGHT: usize = 16;
/// A peer sent nothing this long is sent an empty frame. A peer that restarted or vanished does not confirm it, so
/// its dead connection is dropped and dialed again within seconds, not at the idle timeout, even when only this
/// side can dial. The receiving program ignores an empty frame.
const PROBE_IDLE: Duration = Duration::from_secs(2);

/// Bytes for a peer, and what they carry.
type Outgoing = (Vec<u8>, Option<Carried>);

pub(crate) struct Wire {
    link: Arc<Link>,
    pub inbox: mpsc::Receiver<Received>,
    senders: HashMap<String, (mpsc::Sender<Outgoing>, AbortHandle)>,
    events: Events<Event>,
    /// The addresses asked for.
    pub own: BTreeSet<IpAddr>,
    /// The addresses listened on.
    pub listening: Vec<SocketAddr>,
}

/// A port free on `address` now.
pub(crate) fn free_port(address: IpAddr) -> std::io::Result<u16> {
    Ok(UdpSocket::bind((address, 0))?.local_addr()?.port())
}

impl Wire {
    /// Listens on `port` of each address of `own` that takes it. A taken port is the error `AddrInUse`. Must be
    /// called inside a tokio runtime.
    pub fn open(
        key: &LinkKey,
        own: &BTreeSet<IpAddr>,
        port: u16,
        hello: &[u8],
        events: Events<Event>,
    ) -> Result<Self, LinkError> {
        let mut listen: Vec<SocketAddr> = own.iter().map(|&ip| SocketAddr::new(ip, port)).collect();
        loop {
            match Link::open(key, &listen, hello.to_vec()) {
                Ok((link, inbox)) => {
                    return Ok(Self {
                        listening: link.local_addresses(),
                        link: Arc::new(link),
                        inbox,
                        senders: HashMap::new(),
                        events,
                        own: own.clone(),
                    })
                }
                // An address this system cannot listen on (no IPv6, say) is left out.
                Err(LinkError::Listen(at, error))
                    if error.kind() != std::io::ErrorKind::AddrInUse && listen.len() > 1 =>
                {
                    listen.retain(|address| *address != at);
                }
                Err(error) => return Err(error),
            }
        }
    }

    pub fn set_peers(&mut self, peers: BTreeMap<String, Peer>) {
        self.senders.retain(|machine, (_, task)| {
            let stays = peers.contains_key(machine);
            if !stays {
                task.abort();
            }
            stays
        });
        for machine in peers.keys() {
            if !self.senders.contains_key(machine) {
                let (queue, waiting) = mpsc::channel(fgos_message_bus::decide::PEER_QUEUE);
                let task = tokio::spawn(sender(
                    self.link.clone(),
                    machine.clone(),
                    waiting,
                    self.events.clone(),
                ));
                self.senders
                    .insert(machine.clone(), (queue, task.abort_handle()));
            }
        }
        self.link.set_peers(peers);
    }

    /// Queues bytes for `machine`. A full queue loses them; a call and its answer are sent again by the services.
    pub fn send(&self, machine: &str, bytes: Vec<u8>, carried: Option<Carried>) {
        if let Some((queue, _)) = self.senders.get(machine) {
            let _ = queue.try_send((bytes, carried));
        }
    }

    /// Whether each peer is connected, and why the last dial failed.
    pub fn states(&self) -> BTreeMap<String, fgos_message_bus_link::PeerState> {
        self.link.peers()
    }
}

impl Drop for Wire {
    fn drop(&mut self) {
        // Closes every connection now; the tasks let go of the link a moment later.
        self.set_peers(BTreeMap::new());
    }
}

async fn sender(
    link: Arc<Link>,
    machine: String,
    mut waiting: mpsc::Receiver<Outgoing>,
    events: Events<Event>,
) {
    let slots = Arc::new(Semaphore::new(IN_FLIGHT));
    loop {
        let (bytes, carried) = match tokio::time::timeout(PROBE_IDLE, waiting.recv()).await {
            Ok(Some(outgoing)) => outgoing,
            Ok(None) => return,
            Err(_) => (Vec::new(), None),
        };
        let Ok(slot) = slots.clone().acquire_owned().await else {
            return;
        };
        let (link, machine, events) = (link.clone(), machine.clone(), events.clone());
        tokio::spawn(async move {
            let _slot = slot;
            if link.send(&machine, &bytes).await.is_ok() {
                let _ = events.send(Event::Confirmed(machine, carried));
            }
        });
    }
}
