//! Machine presence: the signed record, the observer's memory and the staleness judge. Runs the real `ssh-keygen`
//! on temporary state roots; never touches the real state root.

use fgos_identity::presence::{
    judge, observe, survey, Found, PresenceDoor, PresenceRecord, Verdict,
};
use fgos_identity::{signing, Refusal};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static NEXT: AtomicU64 = AtomicU64::new(0);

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

fn state_root() -> Root {
    let dir = std::env::temp_dir().join(format!(
        "fgos-identity-presence-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    Root(dir)
}

/// A machine named `machine_id` holding a freshly minted key.
fn machine(machine_id: &str) -> Root {
    let root = state_root();
    fs::write(root.join("machine-id"), format!("{machine_id}\n")).unwrap();
    signing::mint_key(&root).unwrap();
    root
}

const T: u64 = 1800;

#[test]
fn two_observers_with_clocks_hours_apart_reach_the_same_verdict_and_a_new_value_restarts_the_age() {
    let m1 = machine("m1");
    let (a, b) = (state_root(), state_root());
    let first = PresenceRecord::heartbeat(&m1, "box", 1).unwrap();
    // Observer b's clock runs five hours ahead of observer a's; each only ever compares its own readings.
    let skew = 5 * 3600;
    for (root, base) in [(&a, 1_000u64), (&b, 1_000 + skew)] {
        let seen = observe(root, &first, base).unwrap();
        assert_eq!(
            judge(Some(&first), Some(&seen), base + T - 1, T),
            Verdict::Fresh { age_secs: T - 1 }
        );
        let seen = observe(root, &first, base + T).unwrap();
        assert_eq!(
            judge(Some(&first), Some(&seen), base + T, T),
            Verdict::Stale { age_secs: T },
            "an unchanged value past T is stale on either clock"
        );
        // The machine publishes again: a new value, so the age starts over at the observer's own time.
        let second = PresenceRecord::heartbeat(&m1, "box", 2).unwrap();
        let seen = observe(root, &second, base + T + 10).unwrap();
        assert_eq!(
            judge(Some(&second), Some(&seen), base + T + 20, T),
            Verdict::Fresh { age_secs: 10 }
        );
    }
}

#[test]
fn a_machine_whose_presence_never_existed_is_unknown_never_stale() {
    assert_eq!(judge(None, None, 10_000_000, T), Verdict::Unknown);
}

#[test]
fn a_retired_machine_is_judged_retired_at_once_and_a_machine_cannot_retire_itself() {
    let (m1, m2) = (machine("m1"), machine("m2"));
    assert_eq!(
        PresenceRecord::retirement(&m1, "m1", 1, "gone")
            .unwrap_err()
            .reason,
        "retire-self-refused"
    );
    let marker = PresenceRecord::retirement(&m1, "m2", 7, "disk burned").unwrap();
    marker.check(&m2, "m2").unwrap();
    assert_eq!(
        judge(Some(&marker), None, 5, T),
        Verdict::Retired {
            by: "m1".into(),
            reason: "disk burned".into()
        }
    );
}

#[test]
fn a_record_signed_by_another_machine_or_changed_after_signing_is_refused() {
    let (m1, m2, observer) = (machine("m1"), machine("m2"), state_root());
    let ok = PresenceRecord::heartbeat(&m1, "box", 1).unwrap();
    ok.check(&observer, "m1").unwrap();
    // The ref is named for another machine than the record's.
    assert_eq!(
        ok.check(&observer, "m2").unwrap_err().reason,
        "presence-invalid"
    );
    // A heartbeat of m1 signed by m2.
    let mut forged = PresenceRecord::heartbeat(&m2, "box", 1).unwrap();
    forged.machine = "m1".into();
    assert_eq!(
        forged.check(&observer, "m1").unwrap_err().reason,
        "presence-invalid"
    );
    // The sequence changed after signing.
    let mut changed = ok.clone();
    changed.seq = 99;
    assert_eq!(
        changed.check(&observer, "m1").unwrap_err().reason,
        "bad-signature"
    );
}

#[derive(Debug)]
struct Door(Mutex<Vec<Found>>);

impl PresenceDoor for Door {
    fn read(&self, machines: &[String]) -> Result<Vec<Found>, Refusal> {
        assert_eq!(
            machines,
            ["m1"],
            "the observer asks about itself and its pinned machines"
        );
        Ok(self.0.lock().unwrap().clone())
    }
    fn publish(&self, _: &PresenceRecord) -> Result<(), Refusal> {
        unreachable!("a survey publishes nothing")
    }
    fn stale_after_secs(&self) -> Result<u64, Refusal> {
        Ok(T)
    }
}

#[test]
fn a_survey_lists_each_known_machine_with_its_verdict_on_the_observers_clock() {
    let me = machine("m1");
    let record = PresenceRecord::heartbeat(&me, "box", 1).unwrap();
    let door = Door(Mutex::new(vec![Found::Record(record)]));
    let lines = survey(&me, &door, 100, T).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].machine, "m1");
    assert_eq!(lines[0].verdict, Verdict::Fresh { age_secs: 0 });
    *door.0.lock().unwrap() = vec![Found::Absent];
    assert_eq!(
        survey(&me, &door, 100, T).unwrap()[0].verdict,
        Verdict::Unknown
    );
}
