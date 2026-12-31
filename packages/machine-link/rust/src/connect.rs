//! Connections: listens on the given addresses only, dials the given addresses, and carries one frame a stream.
//! Lock order: the registry first, then the trust set.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};

use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn::{Connection, Endpoint, IdleTimeout, RecvStream, SendStream, TransportConfig, VarInt};
use tokio::sync::{mpsc, Semaphore};
use tokio::task::{AbortHandle, JoinSet};
use tokio::time::{sleep, timeout};

use crate::keys::{client_tls, server_tls, LinkKey, PublicKey, Trust};
use crate::*;

const CLOSE_OVERDUE: VarInt = VarInt::from_u32(1);
const CLOSE_WITHDRAWN: VarInt = VarInt::from_u32(2);
const CLOSE_EXTRA: VarInt = VarInt::from_u32(3);
const CLOSE_LINK: VarInt = VarInt::from_u32(4);

const TAKEN: u8 = 0;
const FULL: u8 = 1;

/// A machine of the caller's current set. Its key is accepted; its addresses, if any, are dialed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peer {
    pub key: PublicKey,
    pub addresses: Vec<SocketAddr>,
}

/// What is known of one machine of the set.
#[derive(Clone, Debug, Default)]
pub struct PeerState {
    /// The hello of the newest open connection; absent while the machine is not connected.
    pub hello: Option<Vec<u8>>,
    /// Why the last dial failed, until one succeeds.
    pub last_error: Option<String>,
}

/// A frame a peer sent and this program has confirmed. The machine comes from the key, never from the bytes.
#[derive(Debug)]
pub struct Received {
    pub machine: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    #[error("no address to listen on")]
    NoAddress,
    #[error("the hello is over {MAX_HELLO_BYTES} bytes")]
    HelloTooLarge,
    #[error("cannot set up TLS: {0}")]
    Tls(String),
    #[error("cannot listen on {0}: {1}")]
    Listen(SocketAddr, std::io::Error),
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SendError {
    #[error("unreachable")]
    Unreachable,
    #[error("queue-full")]
    QueueFull,
    #[error("too-large")]
    TooLarge,
}

struct Live {
    connection: Connection,
    hello: Vec<u8>,
}

#[derive(Default)]
struct Registry {
    /// Oldest first, for each machine.
    live: HashMap<String, Vec<Live>>,
    dials: HashMap<String, (Peer, AbortHandle)>,
    errors: HashMap<String, String>,
    closed: bool,
    /// The hosts of every address of the set.
    callers: HashSet<IpAddr>,
    /// A machine of the set has no address, so it may call from anywhere.
    any_caller: bool,
}

struct Shared {
    key: LinkKey,
    hello: Vec<u8>,
    trust: Arc<Trust>,
    registry: Mutex<Registry>,
    endpoints: Vec<Endpoint>,
    transport: Arc<TransportConfig>,
    inbox: mpsc::Sender<Received>,
}

/// The running link. Dropping it closes every connection and port.
pub struct Link {
    shared: Arc<Shared>,
    accepts: Vec<AbortHandle>,
}

impl Link {
    /// Listens on `listen` and on nothing else. It trusts nobody until [`Link::set_peers`]. Must be called inside a
    /// tokio runtime.
    pub fn open(
        key: &LinkKey,
        listen: &[SocketAddr],
        hello: Vec<u8>,
    ) -> Result<(Self, mpsc::Receiver<Received>), LinkError> {
        if listen.is_empty() {
            return Err(LinkError::NoAddress);
        }
        if hello.len() > MAX_HELLO_BYTES {
            return Err(LinkError::HelloTooLarge);
        }
        let trust = Arc::new(Trust::default());
        let mut transport = TransportConfig::default();
        transport
            .keep_alive_interval(Some(KEEP_ALIVE))
            .max_idle_timeout(Some(
                IdleTimeout::try_from(IDLE).expect("a few seconds fit"),
            ))
            .max_concurrent_bidi_streams(VarInt::from_u32(MAX_STREAMS_PER_CONNECTION))
            .max_concurrent_uni_streams(VarInt::from_u32(0))
            .datagram_receive_buffer_size(None)
            .stream_receive_window(VarInt::from_u32(MAX_FRAME_BYTES as u32))
            .receive_window(VarInt::from_u32(
                MAX_FRAME_BYTES as u32 * MAX_STREAMS_PER_CONNECTION,
            ));
        let transport = Arc::new(transport);

        let tls = server_tls(key, trust.clone()).map_err(|e| LinkError::Tls(e.to_string()))?;
        let tls = QuicServerConfig::try_from(tls).map_err(|e| LinkError::Tls(e.to_string()))?;
        let mut server = quinn::ServerConfig::with_crypto(Arc::new(tls));
        server
            .transport_config(transport.clone())
            .max_incoming(MAX_UNFINISHED_HANDSHAKES)
            .incoming_buffer_size(HANDSHAKE_BUFFER)
            .incoming_buffer_size_total(HANDSHAKE_BUFFER * MAX_UNFINISHED_HANDSHAKES as u64);
        let endpoints = listen
            .iter()
            .map(|&at| Endpoint::server(server.clone(), at).map_err(|e| LinkError::Listen(at, e)))
            .collect::<Result<Vec<_>, _>>()?;

        let (inbox, received) = mpsc::channel(INBOX);
        let shared = Arc::new(Shared {
            key: key.clone(),
            hello,
            trust,
            registry: Mutex::default(),
            endpoints,
            transport,
            inbox,
        });
        let handshakes = Arc::new(Semaphore::new(MAX_UNFINISHED_HANDSHAKES));
        let accepts = shared
            .endpoints
            .iter()
            .map(|endpoint| {
                tokio::spawn(accept(shared.clone(), endpoint.clone(), handshakes.clone()))
                    .abort_handle()
            })
            .collect();
        Ok((Self { shared, accepts }, received))
    }

    /// The addresses listened on, with the ports the system chose.
    pub fn local_addresses(&self) -> Vec<SocketAddr> {
        self.shared
            .endpoints
            .iter()
            .filter_map(|e| e.local_addr().ok())
            .collect()
    }

    /// Replaces the set. A connection whose key left its machine is closed before this returns.
    pub fn set_peers(&self, peers: BTreeMap<String, Peer>) {
        let mut registry = self.shared.registry();
        self.shared
            .trust
            .replace(peers.iter().map(|(machine, peer)| (machine, peer.key)));
        registry.live.retain(|machine, connections| {
            connections.retain(|live| {
                let stays = self
                    .shared
                    .trust
                    .machine_of_connection(&live.connection)
                    .as_ref()
                    == Some(machine);
                if !stays {
                    live.connection.close(CLOSE_WITHDRAWN, b"withdrawn");
                }
                stays
            });
            !connections.is_empty()
        });
        registry.dials.retain(|machine, (dialed, task)| {
            let stays = peers.get(machine) == Some(dialed);
            if !stays {
                task.abort();
            }
            stays
        });
        registry
            .errors
            .retain(|machine, _| peers.contains_key(machine));
        registry.callers = peers
            .values()
            .flat_map(|peer| peer.addresses.iter().map(SocketAddr::ip))
            .collect();
        registry.any_caller = peers.values().any(|peer| peer.addresses.is_empty());
        for (machine, peer) in peers {
            if !peer.addresses.is_empty() {
                registry.dials.entry(machine.clone()).or_insert_with(|| {
                    let task = tokio::spawn(dial(self.shared.clone(), machine, peer.clone()));
                    (peer, task.abort_handle())
                });
            }
        }
    }

    /// Every machine that is connected or has failed a dial.
    pub fn peers(&self) -> BTreeMap<String, PeerState> {
        let registry = self.shared.registry();
        let mut states: BTreeMap<String, PeerState> = BTreeMap::new();
        for (machine, error) in &registry.errors {
            states.entry(machine.clone()).or_default().last_error = Some(error.clone());
        }
        for (machine, connections) in &registry.live {
            if let Some(live) = connections
                .iter()
                .rev()
                .find(|l| l.connection.close_reason().is_none())
            {
                states.entry(machine.clone()).or_default().hello = Some(live.hello.clone());
            }
        }
        states
    }

    /// Sends one frame and waits until the peer's program confirms it has it. A peer that does not confirm in time
    /// loses its connections at once and is dialed again. Nothing is sent a second time.
    pub async fn send(&self, machine: &str, bytes: &[u8]) -> Result<(), SendError> {
        if bytes.len() > MAX_FRAME_BYTES {
            return Err(SendError::TooLarge);
        }
        let newest = self
            .shared
            .registry()
            .live
            .get(machine)
            .and_then(|connections| {
                let open = connections
                    .iter()
                    .rev()
                    .find(|l| l.connection.close_reason().is_none());
                open.map(|l| l.connection.clone())
            });
        let connection = newest.ok_or(SendError::Unreachable)?;
        match timeout(PASSED, exchange(&connection, bytes)).await {
            Ok(Some(TAKEN)) => Ok(()),
            Ok(Some(FULL)) => Err(SendError::QueueFull),
            Ok(_) => Err(SendError::Unreachable),
            Err(_) => {
                // The other connections with this machine share its path and its program.
                for live in self
                    .shared
                    .registry()
                    .live
                    .remove(machine)
                    .unwrap_or_default()
                {
                    live.connection.close(CLOSE_OVERDUE, b"overdue");
                }
                Err(SendError::Unreachable)
            }
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        let mut registry = self.shared.registry();
        registry.closed = true;
        for (_, task) in registry.dials.values() {
            task.abort();
        }
        self.accepts.iter().for_each(AbortHandle::abort);
        registry.live.clear();
        for endpoint in &self.shared.endpoints {
            endpoint.close(CLOSE_LINK, b"closed");
        }
    }
}

impl Shared {
    fn registry(&self) -> MutexGuard<'_, Registry> {
        self.registry
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Whether a machine of the set may call from `host`. This only spares handshake slots; the key is still what
    /// admits.
    fn awaits(&self, host: IpAddr) -> bool {
        let registry = self.registry();
        registry.any_caller || registry.callers.contains(&host)
    }

    /// Takes a connection into use if the set still gives its key to a machine, and serves what the peer sends.
    fn admit(self: &Arc<Self>, connection: Connection, hello: Vec<u8>) {
        let mut registry = self.registry();
        let machine = self
            .trust
            .machine_of_connection(&connection)
            .filter(|_| !registry.closed);
        let Some(machine) = machine else {
            connection.close(CLOSE_WITHDRAWN, b"withdrawn");
            return;
        };
        registry.errors.remove(&machine);
        let connections = registry.live.entry(machine.clone()).or_default();
        connections.retain(|l| l.connection.close_reason().is_none());
        if connections.len() >= CONNECTIONS_PER_MACHINE {
            connections
                .remove(0)
                .connection
                .close(CLOSE_EXTRA, b"extra");
        }
        connections.push(Live {
            connection: connection.clone(),
            hello,
        });
        tokio::spawn(serve(self.clone(), machine, connection));
    }
}

/// Writes one frame on a stream of its own and reads the peer's one-byte answer.
async fn exchange(connection: &Connection, bytes: &[u8]) -> Option<u8> {
    let (mut send, mut recv) = connection.open_bi().await.ok()?;
    send.write_all(bytes).await.ok()?;
    send.finish().ok()?;
    recv.read_to_end(1).await.ok()?.first().copied()
}

async fn serve(shared: Arc<Shared>, machine: String, connection: Connection) {
    // Ends with the connection; the streams in progress end with it too.
    while let Ok((send, recv)) = connection.accept_bi().await {
        tokio::spawn(take(
            shared.clone(),
            machine.clone(),
            connection.clone(),
            send,
            recv,
        ));
    }
    let mut registry = shared.registry();
    if let Some(connections) = registry.live.get_mut(&machine) {
        connections.retain(|l| l.connection.stable_id() != connection.stable_id());
        if connections.is_empty() {
            registry.live.remove(&machine);
        }
    }
}

async fn take(
    shared: Arc<Shared>,
    machine: String,
    connection: Connection,
    mut send: SendStream,
    mut recv: RecvStream,
) {
    let Ok(Ok(bytes)) = timeout(PASSED, recv.read_to_end(MAX_FRAME_BYTES)).await else {
        return;
    };
    let answer = {
        let _registry = shared.registry();
        if shared.trust.machine_of_connection(&connection).as_ref() != Some(&machine) {
            return;
        }
        match shared.inbox.try_send(Received { machine, bytes }) {
            Ok(()) => TAKEN,
            Err(mpsc::error::TrySendError::Full(_)) => FULL,
            Err(mpsc::error::TrySendError::Closed(_)) => return,
        }
    };
    if send.write_all(&[answer]).await.is_ok() {
        let _ = send.finish();
    }
}

async fn accept(shared: Arc<Shared>, endpoint: Endpoint, handshakes: Arc<Semaphore>) {
    while let Some(incoming) = endpoint.accept().await {
        if !shared.awaits(incoming.remote_address().ip()) {
            incoming.ignore();
            continue;
        }
        let Ok(permit) = handshakes.clone().try_acquire_owned() else {
            incoming.refuse();
            continue;
        };
        let shared = shared.clone();
        tokio::spawn(async move {
            let greeted = timeout(PASSED, async {
                let connection = incoming.accept().ok()?.await.ok()?;
                let (mut send, mut recv) = connection.accept_bi().await.ok()?;
                let hello = recv.read_to_end(MAX_HELLO_BYTES).await.ok()?;
                send.write_all(&shared.hello).await.ok()?;
                send.finish().ok()?;
                Some((connection, hello))
            })
            .await;
            drop(permit);
            if let Ok(Some((connection, hello))) = greeted {
                shared.admit(connection, hello);
            }
        });
    }
}

/// One machine's own task: dial, hold the connection until it closes, pause, dial again.
async fn dial(shared: Arc<Shared>, machine: String, peer: Peer) {
    loop {
        // All its addresses at once: one that answers is enough, and a dead one delays none.
        let mut attempts = JoinSet::new();
        for &address in &peer.addresses {
            let (shared, machine) = (shared.clone(), machine.clone());
            attempts.spawn(async move {
                timeout(PASSED, call(&shared, &machine, address))
                    .await
                    .unwrap_or_else(|_| Err(format!("{address}: no handshake in time")))
            });
        }
        let mut failure = String::new();
        let mut answered = None;
        while let Some(attempt) = attempts.join_next().await {
            match attempt {
                Ok(Ok(greeted)) => {
                    answered = Some(greeted);
                    break;
                }
                Ok(Err(error)) => failure = error,
                Err(_) => {}
            }
        }
        drop(attempts);
        match answered {
            Some((connection, hello)) => {
                shared.admit(connection.clone(), hello);
                connection.closed().await;
            }
            None => {
                shared.registry().errors.insert(machine.clone(), failure);
            }
        }
        sleep(REDIAL).await;
    }
}

/// One dial to one address, to the end of the hello. The listener's hello proves it accepted our key.
async fn call(
    shared: &Shared,
    machine: &str,
    address: SocketAddr,
) -> Result<(Connection, Vec<u8>), String> {
    let failed = |error: &dyn std::fmt::Display| format!("{address}: {error}");
    let endpoint = shared
        .endpoints
        .iter()
        .find(|e| {
            e.local_addr()
                .is_ok_and(|local| local.is_ipv4() == address.is_ipv4())
        })
        .ok_or_else(|| failed(&"no listening address of its family"))?;
    let tls = client_tls(&shared.key, shared.trust.clone(), machine).map_err(|e| failed(&e))?;
    let tls = QuicClientConfig::try_from(tls).map_err(|e| failed(&e))?;
    let mut config = quinn::ClientConfig::new(Arc::new(tls));
    config.transport_config(shared.transport.clone());
    // The name is required by the API and judged by nobody: the key is what names a machine.
    let connecting = endpoint
        .connect_with(config, address, "fgos")
        .map_err(|e| failed(&e))?;
    let connection = connecting.await.map_err(|e| failed(&e))?;
    let (mut send, mut recv) = connection.open_bi().await.map_err(|e| failed(&e))?;
    send.write_all(&shared.hello)
        .await
        .map_err(|e| failed(&e))?;
    send.finish().map_err(|e| failed(&e))?;
    let hello = recv
        .read_to_end(MAX_HELLO_BYTES)
        .await
        .map_err(|e| failed(&e))?;
    Ok((connection, hello))
}
