//! The live machine register: what was last heard of another machine. It is
//! shown beside presence and decides nothing. Temporary state roots only.

use fgos_identity::live::{note_link, note_status, read, shown_with, Status};
use fgos_identity::presence::{survey, Found, PresenceDoor, PresenceRecord};
use fgos_identity::{signing, Refusal};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const PEER: &str = "beta-bbbbbb";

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

fn machine(machine_id: &str) -> Root {
    let dir = std::env::temp_dir().join(format!(
        "fgos-identity-live-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("machine-id"), format!("{machine_id}\n")).unwrap();
    signing::mint_key(&dir).unwrap();
    Root(dir)
}

fn status(run: &str, sent_at_ms: u64, free: u32) -> Status {
    Status {
        run: run.into(),
        sent_at_ms,
        fields: json!({ "freeLeads": free }),
    }
}

fn free(root: &Path) -> Value {
    read(root, PEER).unwrap().status.unwrap().status.fields["freeLeads"].clone()
}

#[test]
fn an_older_status_of_the_same_run_never_replaces_a_newer_one() {
    let root = machine("alpha-aaaaaa");
    assert!(note_status(&root, PEER, "beta", status("one", 20, 2)).unwrap());
    assert!(!note_status(&root, PEER, "beta", status("one", 10, 9)).unwrap());
    assert_eq!(free(&root), 2);
    // A new run is taken even when its sender's clock went back.
    assert!(note_status(&root, PEER, "beta", status("two", 5, 7)).unwrap());
    assert_eq!(free(&root), 7);

    note_link(&root, PEER, true).unwrap();
    note_link(&root, PEER, false).unwrap();
    let live = read(&root, PEER).unwrap();
    assert!(!live.link.unwrap().up);
    assert_eq!(live.handle.as_deref(), Some("beta"));
    assert_eq!(free(&root), 7, "a link change keeps the status");

    assert_eq!(
        note_link(&root, "alpha-aaaaaa", true).unwrap_err().reason,
        "live-self-refused"
    );
    assert_eq!(
        note_link(&root, "../x", true).unwrap_err().reason,
        "invalid-machine-id"
    );
}

/// An origin that holds one heartbeat of the peer.
#[derive(Debug)]
struct Origin(PresenceRecord);

impl PresenceDoor for Origin {
    fn read(&self, machines: &[String]) -> Result<Vec<Found>, Refusal> {
        Ok(machines
            .iter()
            .map(|machine| match *machine == self.0.machine {
                true => Found::Record(self.0.clone()),
                false => Found::Absent,
            })
            .collect())
    }

    fn publish(&self, _: &PresenceRecord) -> Result<(), Refusal> {
        unreachable!("a survey publishes nothing")
    }

    fn origin_key(&self) -> Result<String, Refusal> {
        Ok("origin".into())
    }

    fn stale_after_secs(&self) -> Result<u64, Refusal> {
        Ok(100)
    }
}

#[test]
fn what_is_heard_over_the_bridge_is_shown_beside_presence_and_changes_no_verdict() {
    let (root, peer) = (machine("alpha-aaaaaa"), machine(PEER));
    let signature = signing::sign(&peer, b"hi").unwrap();
    signing::verify(&root, b"hi", &signature).unwrap();
    let origin = Origin(PresenceRecord::heartbeat(&peer, "beta", 1, Default::default()).unwrap());
    let seen = || fs::read(root.join("identity/presence-seen/origin").join(PEER)).unwrap();

    let before = survey(&root, &origin, 1_000, 100).unwrap();
    let remembered = seen();
    note_link(&root, PEER, true).unwrap();
    note_status(&root, PEER, "beta", status("one", 1, 3)).unwrap();
    assert_eq!(seen(), remembered);

    // Past the threshold the peer is stale, whatever the register says.
    let after = survey(&root, &origin, 1_100, 100).unwrap();
    let states = |lines| {
        shown_with(&root, lines)
            .into_iter()
            .map(|line| (line["state"].clone(), line["live"]["link"]["up"].clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        states(&before),
        [
            (json!("unknown"), Value::Null),
            (json!("fresh"), json!(true))
        ]
    );
    assert_eq!(
        states(&after),
        [
            (json!("unknown"), Value::Null),
            (json!("stale"), json!(true))
        ]
    );
}
