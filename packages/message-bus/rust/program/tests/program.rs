//! Real bus processes, each with a temporary home and state root, on loopback, with a stand-in `tailscale` on
//! `PATH` and a stand-in release. Never the account's own home, key or network. A bus runs in a child that is this
//! test binary again ([`bus_child`]), because only the library takes the paths as arguments.

use fgos_fgosd::files::{Machine, ProjectEntry};
use fgos_identity::bridge::{self, Endpoint, BRIDGE_PUBLISHED};
use fgos_identity::{pins, project, signing, EntryLog, RawEvent, Refusal};
use fgos_machine_link::{Link, LinkKey, Peer as LinkPeer, PublicKey};
use fgos_message_bus::declare::Declared;
use fgos_message_bus::item::Refusal as Word;
use fgos_message_bus::outbox::{cancel, submit, submit_event, submit_routed, Outbox, Route};
use fgos_message_bus_program::{run, Args, EXIT_LOCK_HELD};
use fgos_process::test_support::Scratch;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CHILD: &str = "MBUS_TEST_CHILD";
const STAND_IN: &str = env!("CARGO_BIN_EXE_fixture-message-bus-stand-in");

/// Not a test of its own: the body of a bus process the tests below start.
#[test]
fn bus_child() {
    let Some(root) = std::env::var_os(CHILD).map(PathBuf::from) else {
        return;
    };
    let code = run(Args {
        home: root.join("home"),
        state_root: root.join("state"),
        publish: None,
    });
    std::process::exit(i32::from(code));
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn link_program(as_name: &Path) {
    std::fs::create_dir_all(as_name.parent().unwrap()).unwrap();
    // A link, not a copy: a program just written may still be open in a child another test is starting.
    #[cfg(unix)]
    std::os::unix::fs::symlink(STAND_IN, as_name).unwrap();
    #[cfg(windows)]
    {
        std::fs::copy(STAND_IN, as_name.with_extension("exe")).unwrap();
    }
}

/// The stand-in as the host of a release, which must be a file inside the release. Copied by a process of its own,
/// so no child another test starts can hold it open for writing.
fn install_host(at: &Path) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    #[cfg(unix)]
    assert!(Command::new("cp")
        .arg(STAND_IN)
        .arg(at)
        .status()
        .unwrap()
        .success());
    #[cfg(windows)]
    std::fs::copy(STAND_IN, at.with_extension("exe"))
        .map(drop)
        .unwrap();
}

/// One machine: its home, state root and one project, with a bus that can be started in it.
struct Host {
    root: Scratch,
    name: &'static str,
    bus: Option<Child>,
}

impl Drop for Host {
    fn drop(&mut self) {
        self.kill();
    }
}

impl Host {
    /// Every host clones the same project.
    fn new(name: &'static str, project: &str) -> Self {
        let root = Scratch::new("mbus-program-");
        let (home, state, dir) = (root.join("home"), root.join("state"), root.join("project"));
        std::fs::create_dir_all(&state).unwrap();
        std::fs::write(state.join("machine-id"), format!("{name}\n")).unwrap();
        signing::mint_key(&state).unwrap();
        std::fs::create_dir_all(dir.join(".fgos/installation")).unwrap();
        std::fs::write(dir.join(".fgos/project.json"), project).unwrap();
        let digest = "a".repeat(64);
        install_host(&state.join(format!("releases/sha256-{digest}/bin/fgos")));
        std::fs::write(
            dir.join(".fgos/installation/activation.json"),
            json!({ "status": "ready", "artifactDigest": format!("sha256:{digest}") }).to_string(),
        )
        .unwrap();
        Machine::of_home(&home)
            .write_entry(&ProjectEntry {
                stem: "one".into(),
                directory: dir,
                env: [(
                    "FGOS_STATE_ROOT".to_owned(),
                    state.to_string_lossy().into_owned(),
                )]
                .into(),
            })
            .unwrap();
        link_program(&root.join("bin/tailscale"));
        let loopback = json!(["127.0.0.1"]);
        std::fs::write(
            root.join("tailscale.json"),
            json!({
                "BackendState": "Running",
                "Self": { "UserID": 1, "TailscaleIPs": loopback },
                "Peer": { "other": { "UserID": 1, "TailscaleIPs": loopback } },
            })
            .to_string(),
        )
        .unwrap();
        Self {
            root,
            name,
            bus: None,
        }
    }

    fn state(&self) -> PathBuf {
        self.root.join("state")
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn command(&self) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![self.root.join("bin")];
        paths.extend(std::env::split_paths(&path));
        command
            .args(["--exact", "bus_child", "--nocapture"])
            .env_clear()
            .env(CHILD, &*self.root)
            .env("MBUS_TAILSCALE_STATUS", self.root.join("tailscale.json"))
            .env("PATH", std::env::join_paths(paths).unwrap())
            .env("HOME", self.root.join("home"))
            .env("USERPROFILE", self.root.join("home"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        for kept in ["SYSTEMROOT", "TEMP", "TMP", "TMPDIR"] {
            if let Some(value) = std::env::var_os(kept) {
                command.env(kept, value);
            }
        }
        command
    }

    fn start(&mut self) {
        let mut child = self.command().spawn().unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        assert!(
            lines.any(|line| line.unwrap().ends_with("ready")),
            "{} never said ready",
            self.name
        );
        std::thread::spawn(move || lines.for_each(drop));
        self.bus = Some(child);
    }

    fn kill(&mut self) {
        if let Some(mut child) = self.bus.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn read(&self, file: &str) -> Value {
        std::fs::read(self.state().join("message-bus").join(file))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Value::Null)
    }

    fn open_lock(&self) -> PathBuf {
        Machine::of_home(&self.root.join("home"))
            .lock_root()
            .join("message-bus-open.lock")
    }

    fn send(&self, channel: &str, to: Option<&str>, text: &str) -> Result<String, Word> {
        submit(
            &self.open_lock(),
            &Outbox::of_checkout(&self.project()),
            channel,
            to,
            json!({ "text": text }),
            now_ms(),
        )
    }

    fn delivered(&self, channel: &str) -> Vec<Value> {
        std::fs::read_to_string(self.project().join("delivered.jsonl"))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            // The bus's own word to the store that a link is up is no item anyone sent.
            .filter(|item| item["channel"] == channel)
            .filter(|item| channel != "store-sync" || item["body"]["kind"] != "link")
            .collect()
    }

    fn got(&self, channel: &str, text: &str) -> bool {
        self.delivered(channel)
            .iter()
            .any(|item| item["body"]["text"] == text)
    }

    /// The owner's confirmation of `other`'s key on this machine.
    fn confirm(&self, other: &Host) {
        self.pin(other);
        pins::confirm(&self.state(), other.name, "fp").unwrap();
    }

    fn pin(&self, other: &Host) {
        let key = signing::own_public_key(&other.state()).unwrap();
        pins::record(
            &self.state(),
            &pins::Pin::new(other.name, &key, "fp", "2026-01-01T00:00:00Z"),
        )
        .unwrap();
    }

    /// What the host does with a bridge record of `other` found in the project's log, at `port` when given.
    fn learns(&self, other: &Host, port: Option<u16>, at: u64) {
        eventually("an endpoint", || !other.read("endpoint.json").is_null());
        let mut endpoint: Endpoint = serde_json::from_value(other.read("endpoint.json")).unwrap();
        endpoint.port = port.unwrap_or(endpoint.port);
        let id = project::read(&self.project()).unwrap().project_id;
        let record = bridge::signed_record(&other.state(), &id, &endpoint, at).unwrap();
        let log = Log(Mutex::new(vec![RawEvent {
            event_type: BRIDGE_PUBLISHED.into(),
            payload: record,
        }]));
        bridge::read_records(&self.state(), &log, &id).unwrap();
    }

    /// How often the bus has told the store to compare numbers over a link.
    fn compared(&self) -> usize {
        std::fs::read_to_string(self.project().join("delivered.jsonl"))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|item| item["channel"] == "store-sync" && item["body"]["kind"] == "link")
            .count()
    }

    fn accepting(&self) {
        eventually("the bus to accept items", || {
            self.read("status.json")["state"] == "accepting"
        });
    }

    fn up(&self, other: &Host) {
        eventually("a link", || {
            self.read("status.json")["peers"][other.name]["up"] == true
        });
    }
}

struct Log(Mutex<Vec<RawEvent>>);

impl EntryLog for Log {
    fn append(&self, _: &str, _: Value) -> Result<(), Refusal> {
        unreachable!("only read")
    }

    fn read(&self) -> Result<(Vec<RawEvent>, Option<String>), Refusal> {
        Ok((self.0.lock().unwrap().clone(), None))
    }
}

fn eventually(what: &str, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < until, "waited too long for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn project_file() -> String {
    let dir = Scratch::new("mbus-project-");
    project::mint(&dir, "demo", false).unwrap();
    std::fs::read_to_string(dir.join(".fgos/project.json")).unwrap()
}

/// Sockets the process holds, where the system lists them.
fn sockets(child: &Child) -> usize {
    std::fs::read_dir(format!("/proc/{}/fd", child.id()))
        .into_iter()
        .flatten()
        .filter_map(|fd| std::fs::read_link(fd.ok()?.path()).ok())
        .filter(|target| target.to_string_lossy().starts_with("socket:"))
        .count()
}

#[test]
fn a_machine_paired_with_none_opens_no_port_and_a_second_instance_exits() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let b = Host::new("machine-b", &project);
    // Seen but not confirmed is not paired.
    a.pin(&b);
    a.start();
    let status = a.read("status.json");
    assert_eq!(
        (&status["state"], &status["listening"]),
        (&json!("unpaired"), &Value::Null)
    );
    assert_eq!(sockets(a.bus.as_ref().unwrap()), 0);
    assert!(a.read("endpoint.json").is_null());
    assert!(!a.root.join("home/.fgos/private/message-bus/key").exists());
    assert_eq!(a.send("broadcast", None, "x"), Err(Word::NotRunning));

    let second = a.command().output().unwrap();
    assert_eq!(second.status.code(), Some(i32::from(EXIT_LOCK_HELD)));

    // The parent going away ends the process.
    let child = a.bus.as_mut().unwrap();
    drop(child.stdin.take());
    eventually("the bus to end", || child.try_wait().unwrap().is_some());
}

#[test]
fn the_key_of_the_bus_is_kept_in_the_private_directory_that_confinement_hides() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let b = Host::new("machine-b", &project);
    a.confirm(&b);
    a.start();
    eventually("the key to be made", || !a.read("endpoint.json").is_null());
    assert!(a.root.join("home/.fgos/private/message-bus/key").is_file());
    assert!(!a.state().join("message-bus/key").exists());
}

#[test]
fn three_machines_one_off_and_items_reach_usable_peers_only() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let mut b = Host::new("machine-b", &project);
    let mut c = Host::new("machine-c", &project);
    for (one, other) in [(&a, &b), (&b, &a), (&a, &c), (&c, &a), (&b, &c), (&c, &b)] {
        one.confirm(other);
    }
    for host in [&mut a, &mut b, &mut c] {
        host.start();
    }
    for (one, other) in [(&a, &b), (&b, &a), (&a, &c), (&c, &a)] {
        one.learns(other, None, 1);
    }
    a.up(&b);
    a.up(&c);
    a.accepting();

    let sent = Instant::now();
    a.send("broadcast", None, "to both").unwrap();
    eventually("both notices", || {
        b.got("broadcast", "to both") && c.got("broadcast", "to both")
    });
    assert!(
        sent.elapsed() < Duration::from_secs(2),
        "{:?}",
        sent.elapsed()
    );

    // A call to one machine reaches it alone, and its answer comes back as a mail item in the project it left.
    let id = a.send("mail", Some("machine-b"), "for b").unwrap();
    eventually("the answer", || {
        a.delivered("mail").iter().any(|item| {
            item["from"] == "machine-b" && item["body"] == json!({ "id": id, "answer": "received" })
        })
    });
    assert!(b.got("mail", "for b"));
    assert_eq!(b.delivered("mail")[0]["from"], "machine-a");
    assert!(!c.got("mail", "for b"));
    // Identity is told of the link.
    eventually("the link state", || {
        a.delivered("broadcast")
            .iter()
            .any(|item| item["from"] == "machine-b" && item["body"]["up"] == true)
    });

    c.kill();
    let sent = Instant::now();
    a.send("broadcast", None, "one is off").unwrap();
    eventually("the notice", || b.got("broadcast", "one is off"));
    assert!(
        sent.elapsed() < Duration::from_secs(2),
        "{:?}",
        sent.elapsed()
    );

    // A withdrawn confirmation takes the peer out.
    pins::forget(&a.state(), "machine-b").unwrap();
    eventually("b to leave", || {
        a.read("status.json")["peers"].get("machine-b").is_none()
    });
    let _ = a.send("broadcast", None, "after forget");
    std::thread::sleep(Duration::from_secs(1));
    assert!(!b.got("broadcast", "after forget"));
}

#[test]
fn an_events_item_at_its_cap_crosses_the_link_whole() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let mut b = Host::new("machine-b", &project);
    a.confirm(&b);
    b.confirm(&a);
    a.start();
    b.start();
    a.learns(&b, None, 1);
    b.learns(&a, None, 1);
    a.up(&b);
    a.accepting();
    assert_eq!(
        a.read("status.json")["peers"]["machine-b"]["channels"],
        json!([
            "broadcast",
            "fleet-command",
            "fleet-query",
            "mail",
            "store-sync"
        ])
    );

    let body = json!("x".repeat(49_152 - 2));
    submit(
        &a.open_lock(),
        &Outbox::of_checkout(&a.project()),
        "store-sync",
        None,
        body.clone(),
        now_ms(),
    )
    .unwrap();
    eventually("the events item", || !b.delivered("store-sync").is_empty());
    assert_eq!(b.delivered("store-sync")[0]["body"], body);

    // The bus reads which clone a checkout is from what that checkout's sender named.
    b.learns(&a, None, 2);
    b.accepting();
    let route = |to_clone, clone| Route {
        to_clone,
        clone,
        ..Route::default()
    };
    let send = |from: &Host, route: Route<'_>, text: &str| {
        submit_routed(
            &from.open_lock(),
            &Outbox::of_checkout(&from.project()),
            "store-sync",
            route,
            json!({ "text": text }),
            now_ms(),
        )
        .unwrap();
    };
    send(&b, route(None, Some("clone-b")), "from b");
    eventually("b's item", || a.got("store-sync", "from b"));
    assert_eq!(a.delivered("store-sync")[0]["clone"], "clone-b");
    // The bus reads its projects again within two seconds.
    std::thread::sleep(Duration::from_secs(3));
    send(&a, route(Some("clone-gone"), None), "for another clone");
    send(&a, route(Some("clone-b"), None), "for this clone");
    eventually("the named item", || b.got("store-sync", "for this clone"));
    assert!(!b.got("store-sync", "for another clone"));
}

/// A machine whose bus speaks the previous contract, where the store's channel was `events`: the link itself, with
/// that hello, confirming every frame and answering each mail.
struct OldPeer {
    runtime: tokio::runtime::Runtime,
    got: std::sync::Arc<Mutex<Vec<Value>>>,
}

impl OldPeer {
    fn start(host: &Host, peer: &Host) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let key = LinkKey::from_pkcs8(&LinkKey::generate().unwrap()).unwrap();
        let hello =
            json!({ "v": 1, "version": "0", "channels": ["events", "mail", "notice", "status"] });
        let _inside = runtime.enter();
        let (link, mut inbox) = Link::open(
            &key,
            &["127.0.0.1:0".parse().unwrap()],
            hello.to_string().into_bytes(),
        )
        .unwrap();
        let endpoint = Endpoint {
            bridge_key: key.public().to_string(),
            addresses: vec!["127.0.0.1".parse().unwrap()],
            port: link.local_addresses()[0].port(),
        };
        std::fs::create_dir_all(host.state().join("message-bus")).unwrap();
        std::fs::write(
            host.state().join("message-bus/endpoint.json"),
            serde_json::to_vec(&endpoint).unwrap(),
        )
        .unwrap();
        eventually("the bus's endpoint", || {
            !peer.read("endpoint.json").is_null()
        });
        let theirs: Endpoint = serde_json::from_value(peer.read("endpoint.json")).unwrap();
        link.set_peers(
            [(
                peer.name.to_owned(),
                LinkPeer {
                    key: PublicKey::from_hex(&theirs.bridge_key).unwrap(),
                    addresses: vec![SocketAddr::new(theirs.addresses[0], theirs.port)],
                },
            )]
            .into(),
        );
        let got = std::sync::Arc::new(Mutex::new(Vec::new()));
        let kept = got.clone();
        runtime.spawn(async move {
            while let Some(received) = inbox.recv().await {
                let Ok(frame) = serde_json::from_slice::<Value>(&received.bytes) else {
                    continue;
                };
                if frame["item"]["channel"] == "mail" {
                    let answer = json!({
                        "frame": "answer",
                        "project": frame["project"],
                        "answer": { "id": frame["item"]["id"], "answer": "received" },
                    });
                    let _ = link
                        .send(&received.machine, answer.to_string().as_bytes())
                        .await;
                }
                kept.lock().unwrap().push(frame);
            }
        });
        Self { runtime, got }
    }

    fn got(&self, channel: &str) -> usize {
        let got = self.got.lock().unwrap();
        got.iter()
            .filter(|frame| frame["item"]["channel"] == channel)
            .count()
    }
}

#[test]
fn a_peer_of_the_previous_contract_exchanges_mail_and_is_sent_no_store_sync() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let b = Host::new("machine-b", &project);
    a.confirm(&b);
    b.confirm(&a);
    a.start();
    let old = OldPeer::start(&b, &a);
    a.learns(&b, None, 1);
    a.up(&b);
    a.accepting();

    a.send("store-sync", None, "not for it").unwrap();
    let asked = a
        .send("fleet-query", Some("machine-b"), "nor this")
        .unwrap();
    eventually("to be told", || {
        a.delivered("fleet-query")
            .iter()
            .any(|item| item["body"]["id"] == asked && item["body"]["answer"] == "unknown-channel")
    });
    let id = a.send("mail", Some("machine-b"), "for b").unwrap();
    eventually("the answer", || {
        a.delivered("mail")
            .iter()
            .any(|item| item["body"] == json!({ "id": id, "answer": "received" }))
    });
    assert_eq!(
        (
            old.got("mail"),
            old.got("store-sync"),
            old.got("fleet-query")
        ),
        (1, 0, 0)
    );
    assert_eq!(
        a.read("status.json")["peers"]["machine-b"]["channels"],
        json!(["events", "mail", "notice", "status"])
    );
    old.runtime.shutdown_background();
}

// The bus's own tests give it the value a hello carries; only two real programs show that one sends it and the other
// reads it.
#[test]
fn a_peer_back_before_its_old_connection_is_dropped_makes_a_comparison_start() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let mut b = Host::new("machine-b", &project);
    a.confirm(&b);
    b.confirm(&a);
    a.start();
    b.start();
    a.learns(&b, None, 1);
    b.learns(&a, None, 1);
    a.up(&b);
    eventually("the first comparison", || a.compared() > 0);
    // One link coming up may tell twice; both are here before the count is taken.
    std::thread::sleep(Duration::from_secs(1));
    let before = a.compared();

    // Killed, so nothing closes its connections, and back at once: this side never sees the link down.
    b.kill();
    b.start();
    eventually("another comparison", || a.compared() > before);
}

#[test]
fn a_query_is_answered_in_parts_over_the_link_and_a_cancel_ends_the_receiver() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let mut b = Host::new("machine-b", &project);
    a.confirm(&b);
    b.confirm(&a);
    a.start();
    b.start();
    a.learns(&b, None, 1);
    b.learns(&a, None, 1);
    a.up(&b);
    a.accepting();

    let replies = |a: &Host, id: &str| -> Vec<(String, Value)> {
        a.delivered("fleet-query")
            .iter()
            .filter(|item| item["body"]["id"] == id)
            .map(|item| {
                let body = &item["body"];
                (
                    body["answer"].as_str().unwrap_or_default().to_owned(),
                    body["body"].clone(),
                )
            })
            .collect()
    };
    let id = a.send("fleet-query", Some("machine-b"), "three").unwrap();
    eventually("the whole reply", || replies(&a, &id).len() == 4);
    assert_eq!(
        replies(&a, &id),
        [
            ("part".to_owned(), json!(0)),
            ("part".to_owned(), json!(1)),
            ("part".to_owned(), json!(2)),
            ("done".to_owned(), Value::Null)
        ]
    );

    let id = a.send("fleet-query", Some("machine-b"), "forever").unwrap();
    eventually("a part of an endless reply", || {
        !replies(&a, &id).is_empty()
    });
    cancel(
        &a.open_lock(),
        &Outbox::of_checkout(&a.project()),
        "fleet-query",
        &id,
        now_ms(),
    )
    .unwrap();
    eventually("to hear it is cancelled", || {
        replies(&a, &id)
            .last()
            .is_some_and(|(word, _)| word == "cancelled")
    });
    let alive = || std::fs::read_to_string(b.project().join("alive")).unwrap_or_default();
    eventually("the receiver to end", || {
        let before = alive();
        std::thread::sleep(Duration::from_millis(500));
        before == alive()
    });

    // A named event is counted by name in the status file, on both sides.
    let declared = Declared::parse(
        &[r#"{"events":[{"name":"x.said","channel":"broadcast"}]}"#],
        &[],
    )
    .unwrap();
    submit_event(
        &a.open_lock(),
        &Outbox::of_checkout(&a.project()),
        &declared,
        ("x.said", None),
        Route::default(),
        json!("named"),
        now_ms(),
    )
    .unwrap();
    eventually("both to count it", || {
        a.read("status.json")["events"]["x.said"]["sent"] == 1
            && b.read("status.json")["events"]["x.said"]["delivered"] == 1
    });
}

#[test]
fn switched_off_while_running_it_stays_up_and_closes_the_link() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let mut b = Host::new("machine-b", &project);
    a.confirm(&b);
    b.confirm(&a);
    a.start();
    b.start();
    a.learns(&b, None, 1);
    a.accepting();
    let port = a.read("endpoint.json")["port"].as_u64().unwrap() as u16;
    assert!(UdpSocket::bind(("127.0.0.1", port)).is_err());

    let config = a.root.join("home/.fgos");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(
        config.join("config.yaml"),
        "messageBus:\n  enabled: false\n",
    )
    .unwrap();
    eventually("the bus to say disabled", || {
        a.read("status.json")["state"] == "disabled"
    });
    eventually("the port to be free", || {
        UdpSocket::bind(("127.0.0.1", port)).is_ok()
    });
    assert_eq!(a.send("broadcast", None, "x"), Err(Word::NotRunning));
    assert_eq!(a.bus.as_mut().unwrap().try_wait().unwrap(), None);

    std::fs::write(config.join("config.yaml"), "messageBus:\n  enabled: true\n").unwrap();
    a.accepting();
    assert_eq!(a.read("endpoint.json")["port"], port);
}

#[test]
fn a_restarted_peer_that_cannot_dial_back_is_reached_again_within_seconds() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let mut b = Host::new("machine-b", &project);
    a.confirm(&b);
    b.confirm(&a);
    a.start();
    b.start();
    a.learns(&b, None, 1);
    // B knows A's key and a port where nothing listens, so only A dials.
    b.learns(&a, Some(9), 1);
    a.up(&b);
    b.up(&a);

    b.kill();
    b.start();
    // Nothing is sent meanwhile: the bus alone has to notice that the connection it holds is dead.
    std::thread::sleep(Duration::from_secs(5));
    let sent = Instant::now();
    a.send("broadcast", None, "back").unwrap();
    eventually("the notice after the restart", || {
        b.got("broadcast", "back")
    });
    assert!(
        sent.elapsed() < Duration::from_secs(2),
        "{:?}",
        sent.elapsed()
    );
}

#[test]
fn a_taken_port_is_given_up_for_another_that_is_kept() {
    let project = project_file();
    let mut a = Host::new("machine-a", &project);
    let b = Host::new("machine-b", &project);
    a.confirm(&b);
    let holder = UdpSocket::bind("127.0.0.1:0").unwrap();
    let taken = holder.local_addr().unwrap().port();
    std::fs::create_dir_all(a.state().join("message-bus")).unwrap();
    std::fs::write(a.state().join("message-bus/port"), taken.to_string()).unwrap();
    a.start();
    eventually("another port", || {
        a.read("endpoint.json")["port"]
            .as_u64()
            .is_some_and(|port| port != u64::from(taken))
    });
    let port = a.read("endpoint.json")["port"].clone();
    a.kill();
    a.start();
    assert_eq!(a.read("endpoint.json")["port"], port);
}

/// The library takes its paths from its arguments: it never asks for the account's home or default state root.
#[test]
fn the_library_never_asks_for_the_accounts_own_paths() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut read = 0;
    for file in std::fs::read_dir(src).unwrap() {
        let path = file.unwrap().path();
        if path.ends_with("main.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for asked in [
            "account_home",
            "home_dir",
            "home_for_state_root",
            "state_root()",
            "lock_root()\n",
            "state_root::lock_root",
            "env::var",
            "USERPROFILE",
            "\"HOME\"",
        ] {
            // `Machine::lock_root` is of the home passed in.
            let text = text.replace("machine.lock_root()", "");
            assert!(!text.contains(asked), "{} names {asked}", path.display());
        }
        read += 1;
    }
    assert!(read >= 5);
}
