//! The open link, with a queue and a task for each peer so that a slow one delays no other.

use crate::Event;
use fgos_message_bus::decide::Carried;
use fgos_message_bus_link::{Link, LinkError, LinkKey, Peer, Received};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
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

/// Bytes for a peer, what they carry, and the count of the queue they wait in.
type Outgoing = (Vec<u8>, Option<Carried>, Option<Arc<AtomicUsize>>);

/// What waits to be sent to one peer. Each lane has a cap of its own, so a full one pushes out nothing of another.
struct PeerQueue {
    queue: mpsc::UnboundedSender<Outgoing>,
    held: HashMap<&'static str, Arc<AtomicUsize>>,
}

impl PeerQueue {
    fn push(&mut self, lane: &'static str, cap: usize, bytes: Vec<u8>, carried: Option<Carried>) {
        let held = self.held.entry(lane).or_default();
        if held.load(Ordering::Relaxed) >= cap {
            return;
        }
        held.fetch_add(1, Ordering::Relaxed);
        let _ = self.queue.send((bytes, carried, Some(held.clone())));
    }
}

pub(crate) struct Wire {
    link: Arc<Link>,
    pub inbox: mpsc::Receiver<Received>,
    senders: HashMap<String, (PeerQueue, AbortHandle)>,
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
                let (queue, waiting) = mpsc::unbounded_channel();
                let queue = PeerQueue {
                    queue,
                    held: HashMap::new(),
                };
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

    /// Queues bytes for `machine` in `lane`, which holds `cap`. A full lane loses them; a call and its answer are
    /// sent again by the services.
    pub fn send(
        &mut self,
        machine: &str,
        lane: &'static str,
        cap: usize,
        bytes: Vec<u8>,
        carried: Option<Carried>,
    ) {
        if let Some((queue, _)) = self.senders.get_mut(machine) {
            queue.push(lane, cap, bytes, carried);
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
    mut waiting: mpsc::UnboundedReceiver<Outgoing>,
    events: Events<Event>,
) {
    let slots = Arc::new(Semaphore::new(IN_FLIGHT));
    loop {
        let (bytes, carried, held) = match tokio::time::timeout(PROBE_IDLE, waiting.recv()).await {
            Ok(Some(outgoing)) => outgoing,
            Ok(None) => return,
            Err(_) => (Vec::new(), None, None),
        };
        let Ok(slot) = slots.clone().acquire_owned().await else {
            return;
        };
        if let Some(held) = held {
            held.fetch_sub(1, Ordering::Relaxed);
        }
        let (link, machine, events) = (link.clone(), machine.clone(), events.clone());
        tokio::spawn(async move {
            let _slot = slot;
            if link.send(&machine, &bytes).await.is_ok() {
                let _ = events.send(Event::Confirmed(machine, carried));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_lane_loses_only_its_own_frames() {
        let (queue, mut waiting) = mpsc::unbounded_channel();
        let mut peer = PeerQueue {
            queue,
            held: HashMap::new(),
        };
        for _ in 0..2_000 {
            peer.push("store-sync", 200, b"event".to_vec(), None);
        }
        peer.push("notice", 200, b"notice".to_vec(), None);
        let held: Vec<Vec<u8>> = std::iter::from_fn(|| waiting.try_recv().ok())
            .map(|(bytes, _, _)| bytes)
            .collect();
        assert_eq!(held.len(), 201);
        assert_eq!(held.last().map(Vec::as_slice), Some(b"notice".as_slice()));
    }
}
