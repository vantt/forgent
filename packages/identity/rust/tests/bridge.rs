//! Bridge keys and usable peers: which published records a machine keeps and
//! may connect to. Runs the real `ssh-keygen` on temporary state roots; never
//! touches the real state root.

use fgos_identity::bridge::{
    missing_peers, publish, read_records, signed_record, usable_peers, Endpoint, Peer,
    BRIDGE_PUBLISHED,
};
use fgos_identity::directory::Listed;
use fgos_identity::shared::{fold, published_payload, MachineRef, SESSION_PUBLISHED};
use fgos_identity::{pins, signing, EntryLog, Liveness, RawEvent, Refusal};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static NEXT: AtomicU64 = AtomicU64::new(0);
const PROJECT: &str = "0123456789abcdef0123456789abcdef";
const OTHER: &str = "fedcba9876543210fedcba9876543210";

/// A temporary state root removed when it goes out of scope.
struct Root(PathBuf);

impl std::ops::Deref for Root {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A machine named `machine_id` holding a freshly minted key.
fn machine(machine_id: &str) -> Root {
    let dir = std::env::temp_dir().join(format!(
        "fgos-identity-bridge-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("machine-id"), format!("{machine_id}\n")).unwrap();
    signing::mint_key(&dir).unwrap();
    Root(dir)
}

#[derive(Default)]
struct Log(Mutex<Vec<RawEvent>>);

impl Log {
    fn holding(payloads: &[&Value]) -> Self {
        let log = Self::default();
        for payload in payloads {
            log.append(BRIDGE_PUBLISHED, (*payload).clone()).unwrap();
        }
        log
    }

    fn events(&self) -> Vec<RawEvent> {
        self.0.lock().unwrap().clone()
    }
}

impl EntryLog for Log {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.0.lock().unwrap().push(RawEvent {
            event_type: event_type.into(),
            payload,
        });
        Ok(())
    }

    fn read(&self) -> Result<(Vec<RawEvent>, Option<String>), Refusal> {
        Ok((self.events(), None))
    }
}

fn endpoint(port: u16) -> Endpoint {
    Endpoint {
        bridge_key: "bridge-public-key".into(),
        addresses: vec!["100.64.0.1".parse().unwrap()],
        port,
    }
}

fn record(of: &Path, project: &str, port: u16, at: u64) -> Value {
    signed_record(of, project, &endpoint(port), at).unwrap()
}

/// `observer` pins the key of `of` as the owner would: seen, then confirmed.
fn pair(observer: &Path, of: &Path) {
    let signature = signing::sign(of, b"first contact").unwrap();
    let seen = signing::verify(observer, b"first contact", &signature).unwrap();
    pins::confirm(observer, &seen.machine_id, &seen.fingerprint).unwrap();
}

fn read(observer: &Path, project: &str, records: &[&Value]) -> usize {
    read_records(observer, &Log::holding(records), project).unwrap()
}

fn ports(observer: &Path) -> Vec<(String, u16)> {
    usable_peers(observer)
        .unwrap()
        .into_iter()
        .map(|peer| (peer.machine, peer.endpoint.port))
        .collect()
}

fn beta_at(port: u16) -> Vec<(String, u16)> {
    vec![("beta-bbbbbb".to_owned(), port)]
}

#[test]
fn a_confirmed_machines_record_makes_a_peer_and_an_old_record_published_again_changes_nothing() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    pair(&a, &b);
    assert_eq!(missing_peers(&a, PROJECT).unwrap(), ["beta-bbbbbb"]);
    let (old, new) = (record(&b, PROJECT, 1, 10), record(&b, PROJECT, 2, 20));

    // The store's order says the old one is last.
    assert_eq!(read(&a, PROJECT, &[&new, &old]), 1);
    assert_eq!(ports(&a), beta_at(2));
    assert!(missing_peers(&a, PROJECT).unwrap().is_empty());
    assert_eq!(
        read(&a, PROJECT, &[&new, &old]),
        0,
        "a kept record is not taken again"
    );
    assert_eq!(read(&a, PROJECT, &[&old]), 0);
    assert_eq!(ports(&a), beta_at(2));
}

#[test]
fn a_record_whose_signature_does_not_hold_is_not_kept() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    pair(&a, &b);
    let mut forged = record(&b, PROJECT, 1, 10);
    forged["port"] = 666.into();
    assert_eq!(read(&a, PROJECT, &[&forged]), 0);
    assert!(ports(&a).is_empty());

    // A forged newer record does not hide the genuine older one.
    assert_eq!(read(&a, PROJECT, &[&forged, &record(&b, PROJECT, 2, 5)]), 1);
    assert_eq!(ports(&a), beta_at(2));

    // Another key claiming to be the pinned one.
    let impostor = machine("beta-bbbbbb");
    let mut borrowed = record(&impostor, PROJECT, 3, 30);
    borrowed["sig"]["publicKey"] = record(&b, PROJECT, 1, 10)["sig"]["publicKey"].clone();
    assert_eq!(read(&a, PROJECT, &[&borrowed]), 0);
    assert_eq!(ports(&a), beta_at(2));
}

#[test]
fn an_unknown_machine_leaves_no_pin_and_an_unconfirmed_one_is_no_peer() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    let published = record(&b, PROJECT, 1, 10);
    assert_eq!(read(&a, PROJECT, &[&published]), 0);
    assert!(pins::list(&a).unwrap().is_empty(), "reading pins nothing");

    let signature = signing::sign(&b, b"first contact").unwrap();
    signing::verify(&a, b"first contact", &signature).unwrap();
    assert_eq!(read(&a, PROJECT, &[&published]), 0);
    assert!(ports(&a).is_empty());
    assert!(missing_peers(&a, PROJECT).unwrap().is_empty());
}

#[test]
fn withdrawing_the_confirmation_removes_the_peer_at_once() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    pair(&a, &b);
    read(&a, PROJECT, &[&record(&b, PROJECT, 1, 10)]);
    pins::forget(&a, "beta-bbbbbb").unwrap();
    assert!(ports(&a).is_empty());

    // Pinned again but not confirmed: the kept record alone is not enough.
    let signature = signing::sign(&b, b"again").unwrap();
    signing::verify(&a, b"again", &signature).unwrap();
    assert!(ports(&a).is_empty());
}

#[test]
fn a_rekeyed_machine_replaces_its_record_even_when_its_clock_went_back() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    pair(&a, &b);
    let old = record(&b, PROJECT, 1, 5_000);
    read(&a, PROJECT, &[&old]);

    let rekeyed = machine("beta-bbbbbb");
    let new = record(&rekeyed, PROJECT, 2, 100);
    assert_eq!(
        read(&a, PROJECT, &[&old, &new]),
        0,
        "the new key is not pinned"
    );

    pins::forget(&a, "beta-bbbbbb").unwrap();
    pair(&a, &rekeyed);
    assert!(
        ports(&a).is_empty(),
        "the record under the old key is no peer"
    );
    assert_eq!(missing_peers(&a, PROJECT).unwrap(), ["beta-bbbbbb"]);
    assert_eq!(read(&a, PROJECT, &[&old, &new]), 1);
    assert_eq!(ports(&a), beta_at(2));
}

#[test]
fn a_record_naming_another_machine_or_copied_from_another_project_is_not_kept() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    let c = machine("gamma-cccccc");
    pair(&a, &b);
    pair(&a, &c);
    // Signed by gamma, naming beta.
    let mut named = record(&c, PROJECT, 1, 10);
    named["machine"] = "beta-bbbbbb".into();
    assert_eq!(read(&a, PROJECT, &[&named]), 0);

    assert_eq!(read(&a, OTHER, &[&record(&b, PROJECT, 1, 10)]), 0);
    assert!(ports(&a).is_empty());
}

#[test]
fn a_peer_reaches_only_the_projects_that_hold_its_record_and_its_newest_address_wins() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    pair(&a, &b);
    read(&a, PROJECT, &[&record(&b, PROJECT, 1, 10)]);
    let third = "00000000000000000000000000000000";
    assert_eq!(missing_peers(&a, third).unwrap(), ["beta-bbbbbb"]);
    read(&a, OTHER, &[&record(&b, OTHER, 2, 20)]);
    let peers = usable_peers(&a).unwrap();
    assert_eq!(
        peers,
        [Peer {
            machine: "beta-bbbbbb".into(),
            endpoint: endpoint(2),
            at: 20,
            projects: vec![PROJECT.into(), OTHER.into()],
        }]
    );
}

#[test]
fn this_machine_is_never_its_own_peer() {
    let a = machine("alpha-aaaaaa");
    pair(&a, &a);
    assert_eq!(read(&a, PROJECT, &[&record(&a, PROJECT, 1, 10)]), 0);
    assert!(ports(&a).is_empty());
    assert!(missing_peers(&a, PROJECT).unwrap().is_empty());
}

#[test]
fn a_record_is_published_only_on_a_change_and_is_later_than_the_one_before_it() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    pair(&a, &b);
    // The last record was made by a clock far ahead of today's.
    let ahead = u64::MAX / 2;
    let log = Log::holding(&[&record(&b, PROJECT, 1, ahead)]);
    assert!(!publish(&b, &log, PROJECT, &endpoint(1)).unwrap());
    assert!(publish(&b, &log, PROJECT, &endpoint(2)).unwrap());
    assert_eq!(log.events()[1].payload["at"], ahead + 1);
    read_records(&a, &log, PROJECT).unwrap();
    assert_eq!(ports(&a), beta_at(2));

    // A new machine key publishes the same endpoint again.
    let rekeyed = machine("beta-bbbbbb");
    assert!(publish(&rekeyed, &log, PROJECT, &endpoint(2)).unwrap());
    assert!(!publish(&rekeyed, &log, PROJECT, &endpoint(2)).unwrap());
}

#[test]
fn a_bridge_record_in_the_log_changes_nothing_in_the_session_directory() {
    let (a, b) = (machine("alpha-aaaaaa"), machine("beta-bbbbbb"));
    let session = published_payload(
        &b,
        &Listed {
            id: "beta-bbbbbb/session".into(),
            handle: "claude-abcd@beta".into(),
            cli: "claude".into(),
            project_id: Some(PROJECT.into()),
            clone: None,
            registered_at: "2026-01-01T00:00:00.000Z".into(),
            roles: Vec::new(),
            liveness: Liveness::Alive,
            remote: None,
            ids: None,
            matched: Vec::new(),
            stale: Vec::new(),
        },
        &MachineRef {
            id: "beta-bbbbbb".into(),
            handle: "beta".into(),
        },
    )
    .unwrap();
    let session = RawEvent {
        event_type: SESSION_PUBLISHED.into(),
        payload: session,
    };
    let bridge = RawEvent {
        event_type: BRIDGE_PUBLISHED.into(),
        payload: record(&b, PROJECT, 1, 10),
    };
    let without = fold(&a, std::slice::from_ref(&session), None, None).cache();
    let with = fold(&a, &[bridge.clone(), session, bridge], None, None).cache();
    assert_eq!(with, without);
}
