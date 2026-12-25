//! The link comes back by itself. The runs of one case are independent and go side by side.

mod common;

use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{loopback, until, Node};
use fgos_message_bus_link::{LinkKey, SendError};
use tokio::net::UdpSocket;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

const RUNS: usize = 5;
const RECOVERY: Duration = Duration::from_secs(5);
const BLOCKED: Duration = Duration::from_secs(45);
const PEER_PROCESS: &str = "FGOS_LINK_TEST_PEER";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

/// The other machine as a process of its own, so that it can be killed with no goodbye. It sends its generation to
/// its caller over and over.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "started by the killed-peer case as the peer process"]
async fn peer_process() {
    let spec = std::env::var(PEER_PROCESS).expect("started by the killed-peer case");
    let [generation, port, own_key, caller_key, caller_address] =
        spec.split(' ').collect::<Vec<_>>().try_into().unwrap();
    let node = Node::at(
        "b",
        LinkKey::from_pkcs8(&unhex(own_key)).unwrap(),
        loopback(port.parse().unwrap()),
    );
    let caller = LinkKey::from_pkcs8(&unhex(caller_key)).unwrap();
    node.trusts(&[("a", &caller, Some(caller_address.parse().unwrap()))]);
    println!("\nlistening {}", node.address().port());
    loop {
        let _ = node.link.send("a", generation.as_bytes()).await;
        sleep(Duration::from_millis(100)).await;
    }
}

struct PeerProcess(Child);

impl Drop for PeerProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start_peer(spec: String) -> (PeerProcess, u16) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["peer_process", "--exact", "--ignored", "--nocapture"])
        .env(PEER_PROCESS, spec)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let peer = PeerProcess(child);
    let port = BufReader::new(stdout)
        .lines()
        .find_map(|line| {
            line.unwrap()
                .strip_prefix("listening ")
                .map(|p| p.parse().unwrap())
        })
        .expect("the peer process says where it listens");
    (peer, port)
}

/// Waits until a frame of this generation has arrived and a send is confirmed.
async fn both_ways(a: &mut Node, generation: &str) {
    loop {
        let got = a.inbox.recv().await.unwrap();
        if got.bytes == generation.as_bytes() {
            break;
        }
    }
    while a.link.send("b", b"ping").await.is_err() {
        sleep(Duration::from_millis(100)).await;
    }
}

async fn killed_and_started_again() -> Duration {
    let pkcs8 = LinkKey::generate().unwrap();
    let own = LinkKey::generate().unwrap();
    let peer_key = LinkKey::from_pkcs8(&pkcs8).unwrap();
    let mut a = Node::at("a", LinkKey::from_pkcs8(&own).unwrap(), loopback(0));
    // The child only needs the caller's public key; it gets the pair because that is what `LinkKey` reads.
    let (peer_hex, own_hex, caller) = (hex(&pkcs8), hex(&own), a.address());
    let spec =
        |generation: u8, port: u16| format!("{generation} {port} {peer_hex} {own_hex} {caller}");

    let (peer, port) = start_peer(spec(1, 0));
    a.trusts(&[("b", &peer_key, Some(loopback(port)))]);
    timeout(RECOVERY, both_ways(&mut a, "1"))
        .await
        .expect("a first link");

    drop(peer);
    let start = Instant::now();
    let (_peer, _) = start_peer(spec(2, port));
    timeout(RECOVERY, both_ways(&mut a, "2"))
        .await
        .expect("both ways again after the restart");
    start.elapsed()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn a_peer_killed_and_started_again_is_reached_within_five_seconds() {
    let mut runs = JoinSet::new();
    for _ in 0..RUNS {
        runs.spawn(killed_and_started_again());
    }
    while let Some(took) = runs.join_next().await {
        let took = took.unwrap();
        eprintln!("back after a restart in {took:?}");
        assert!(took < RECOVERY);
    }
}

/// Forwards datagrams to `target`, or drops every one of them while `blocked`.
async fn relay(target: SocketAddr, blocked: Arc<AtomicBool>) -> SocketAddr {
    let front = Arc::new(UdpSocket::bind(loopback(0)).await.unwrap());
    let address = front.local_addr().unwrap();
    tokio::spawn(async move {
        let mut callers = std::collections::HashMap::new();
        let mut buffer = vec![0u8; 65536];
        loop {
            // A port that closed makes some systems report an error here; the relay goes on.
            let Ok((length, caller)) = front.recv_from(&mut buffer).await else {
                continue;
            };
            if blocked.load(Ordering::SeqCst) {
                continue;
            }
            if let std::collections::hash_map::Entry::Vacant(entry) = callers.entry(caller) {
                let back = Arc::new(UdpSocket::bind(loopback(0)).await.unwrap());
                back.connect(target).await.unwrap();
                entry.insert(back.clone());
                let (front, blocked) = (front.clone(), blocked.clone());
                tokio::spawn(async move {
                    let mut buffer = vec![0u8; 65536];
                    loop {
                        let Ok(length) = back.recv(&mut buffer).await else {
                            continue;
                        };
                        if !blocked.load(Ordering::SeqCst) {
                            let _ = front.send_to(&buffer[..length], caller).await;
                        }
                    }
                });
            }
            let _ = callers[&caller].send(&buffer[..length]).await;
        }
    });
    address
}

async fn blocked_and_opened() -> Duration {
    let (a, b) = (Node::new("a"), Node::new("b"));
    let blocked = Arc::new(AtomicBool::new(false));
    let to_a = relay(a.address(), blocked.clone()).await;
    let to_b = relay(b.address(), blocked.clone()).await;
    a.trusts(&[("b", &b.key, Some(to_b))]);
    b.trusts(&[("a", &a.key, Some(to_a))]);
    until("a link", RECOVERY, || {
        a.connected_to("b") && b.connected_to("a")
    })
    .await;
    a.link.send("b", b"before").await.unwrap();
    b.link.send("a", b"before").await.unwrap();

    blocked.store(true, Ordering::SeqCst);
    let closed = Instant::now();
    let first = Instant::now();
    assert_eq!(
        a.link.send("b", b"into the block").await,
        Err(SendError::Unreachable)
    );
    assert!(
        first.elapsed() < Duration::from_secs(3),
        "an unconfirmed frame is given up after two seconds"
    );
    assert!(!a.connected_to("b"), "and its connection with it");
    while closed.elapsed() < BLOCKED {
        assert_eq!(a.link.send("b", b"lost").await, Err(SendError::Unreachable));
        assert_eq!(b.link.send("a", b"lost").await, Err(SendError::Unreachable));
        sleep(Duration::from_millis(500)).await;
    }

    blocked.store(false, Ordering::SeqCst);
    let start = Instant::now();
    while a.link.send("b", b"after").await.is_err() || b.link.send("a", b"after").await.is_err() {
        assert!(
            start.elapsed() < RECOVERY,
            "no link {RECOVERY:?} after the path opened"
        );
        sleep(Duration::from_millis(100)).await;
    }
    start.elapsed()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_path_blocked_for_45_seconds_works_again_within_five_seconds_of_opening() {
    let mut runs = JoinSet::new();
    for _ in 0..RUNS {
        runs.spawn(blocked_and_opened());
    }
    while let Some(took) = runs.join_next().await {
        let took = took.unwrap();
        eprintln!("back after the block in {took:?}");
        assert!(took < RECOVERY);
    }
}
