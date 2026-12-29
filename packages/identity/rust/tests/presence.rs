//! Machine presence: the signed record, the observer's memory and the staleness judge. Runs the real `ssh-keygen`
//! on temporary state roots; never touches the real state root.

use fgos_identity::presence::{
    judge, observe, survey, Found, Offer, PresenceDoor, PresenceRecord, Verdict,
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
    let dir = fgos_process::test_support::temp_dir().join(format!(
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

fn leads(free: u32) -> Offer {
    Offer {
        free_leads: Some(free),
        ..Offer::default()
    }
}

/// `record` as a reader gets it from the ref named for `expected`.
fn received(
    observer: &Path,
    record: &PresenceRecord,
    expected: &str,
) -> Result<PresenceRecord, Refusal> {
    let value = serde_json::to_value(record).unwrap();
    PresenceRecord::received(observer, &value, expected)
}

#[test]
fn two_observers_with_clocks_hours_apart_reach_the_same_verdict_and_a_new_value_restarts_the_age() {
    let m1 = machine("m1");
    let (a, b) = (state_root(), state_root());
    let first = PresenceRecord::heartbeat(&m1, "box", 1, Offer::default()).unwrap();
    // Observer b's clock runs five hours ahead of observer a's; each only ever compares its own readings.
    let skew = 5 * 3600;
    for (root, base) in [(&a, 1_000u64), (&b, 1_000 + skew)] {
        let seen = observe(root, "origin", &first, base).unwrap();
        assert_eq!(
            judge(Some(&first), Some(&seen), base + T - 1, T),
            Verdict::Fresh { age_secs: T - 1 }
        );
        let seen = observe(root, "origin", &first, base + T).unwrap();
        assert_eq!(
            judge(Some(&first), Some(&seen), base + T, T),
            Verdict::Stale { age_secs: T },
            "an unchanged value past T is stale on either clock"
        );
        // The machine publishes again: a new value, so the age starts over at the observer's own time.
        let second = PresenceRecord::heartbeat(&m1, "box", 2, Offer::default()).unwrap();
        let seen = observe(root, "origin", &second, base + T + 10).unwrap();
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
    received(&m2, &marker, "m2").unwrap();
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
    let ok = PresenceRecord::heartbeat(&m1, "box", 1, Offer::default()).unwrap();
    received(&observer, &ok, "m1").unwrap();
    // The ref is named for another machine than the record's.
    assert_eq!(
        received(&observer, &ok, "m2").unwrap_err().reason,
        "presence-invalid"
    );
    // A heartbeat of m1 signed by m2.
    let mut forged = PresenceRecord::heartbeat(&m2, "box", 1, Offer::default()).unwrap();
    forged.machine = "m1".into();
    assert_eq!(
        received(&observer, &forged, "m1").unwrap_err().reason,
        "presence-invalid"
    );
    // The sequence changed after signing.
    let mut changed = ok.clone();
    changed.seq = 99;
    assert_eq!(
        received(&observer, &changed, "m1").unwrap_err().reason,
        "bad-signature"
    );
}

#[test]
fn what_a_machine_offers_travels_under_the_signature_and_a_record_without_it_reads_as_missing() {
    let (me, observer) = (machine("m1"), state_root());
    let offer = Offer {
        rooms: Some([("fast-lead".to_owned(), 1), ("worker".to_owned(), 4)].into()),
        planners_and_leads: Some(2),
        ..leads(3)
    };
    let record = PresenceRecord::heartbeat(&me, "box", 1, offer.clone()).unwrap();
    assert_eq!(received(&observer, &record, "m1").unwrap().offer, offer);
    let mut changed = record.clone();
    changed.offer.rooms = Some([("worker".to_owned(), 9)].into());
    assert_eq!(
        received(&observer, &changed, "m1").unwrap_err().reason,
        "bad-signature"
    );
    let door = Door(Mutex::new(vec![Found::Record(record)]), "origin");
    let line = &survey(&me, &door, 100, T).unwrap()[0];
    assert_eq!(
        (&line.offer, line.handle.as_deref()),
        (&offer, Some("box")),
        "the survey answers the offer with the verdict"
    );
    let silent = PresenceRecord::heartbeat(&me, "box", 2, Offer::default()).unwrap();
    let written = serde_json::to_value(&silent).unwrap();
    for key in ["freeLeads", "rooms", "plannersAndLeads"] {
        assert!(written.get(key).is_none(), "{key}");
    }
    assert_eq!(
        received(&observer, &silent, "m1").unwrap().offer,
        Offer::default(),
        "missing, not zero"
    );
}

#[test]
fn a_signed_record_with_a_field_this_reader_does_not_know_still_verifies() {
    let (me, observer) = (machine("m1"), state_root());
    let mut value = serde_json::json!({
        "machine": "m1", "handle": "box", "seq": 1, "at": "2026-01-01T00:00:00Z", "later": {"a": 1},
    });
    let canonical = fgos_canonical_json::canonical_json(&value).unwrap();
    let sig = signing::sign(&me, format!("fgos-presence/1\n{canonical}").as_bytes()).unwrap();
    value["sig"] = serde_json::to_value(sig).unwrap();
    let record = PresenceRecord::received(&observer, &value, "m1").unwrap();
    assert_eq!(record.seq, 1);
}

#[derive(Debug)]
struct Door(Mutex<Vec<Found>>, &'static str);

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
    fn origin_key(&self) -> Result<String, Refusal> {
        Ok(self.1.to_owned())
    }
    fn stale_after_secs(&self) -> Result<u64, Refusal> {
        Ok(T)
    }
}

#[test]
fn a_survey_lists_each_known_machine_with_its_verdict_on_the_observers_clock() {
    let me = machine("m1");
    let record = PresenceRecord::heartbeat(&me, "box", 1, Offer::default()).unwrap();
    let door = Door(Mutex::new(vec![Found::Record(record)]), "origin");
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

#[test]
fn a_dead_machine_read_from_two_origins_in_turn_turns_stale_in_both() {
    let me = machine("m1");
    // Each origin holds its own last value of the dead machine.
    let doors = [("a", 1), ("b", 2)].map(|(origin, seq)| {
        let record = PresenceRecord::heartbeat(&me, "box", seq, Offer::default()).unwrap();
        Door(Mutex::new(vec![Found::Record(record)]), origin)
    });
    for now in [100, 100 + T / 2] {
        for door in &doors {
            survey(&me, door, now, T).unwrap();
        }
    }
    for door in &doors {
        assert_eq!(
            survey(&me, door, 100 + T, T).unwrap()[0].verdict,
            Verdict::Stale { age_secs: T }
        );
    }
}
