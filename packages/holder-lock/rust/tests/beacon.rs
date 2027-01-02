//! The commit-activity beacon's reader, judge and writer (`fgos_holder_lock::beacon`): the contract's vectors, the
//! pre-commit hook's fail table, and clearing by its own writer.

use std::fs;
use std::path::PathBuf;

use fgos_holder_lock::beacon::{
    beacon_path, clear_beacon_if_own, judge_and_write, judge_beacon, parse_beacon, read_beacon,
    BeaconRead, Cleared, Decision,
};
use serde_json::{json, Value};

const NOW: i64 = 1_700_000_100_000;
const WINDOW: i64 = 20_000;

fn fgos_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-beacon-{tag}-{}-{nanos}/.fgos",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn present(writer: Value, written_at: i64) -> BeaconRead {
    let raw = json!({"v":1,"kind":"beacon","writer":{"id":writer,"source":"pre-commit"},"writtenAt":written_at,"windowMs":WINDOW,"auditPid":1})
        .to_string();
    BeaconRead::Present {
        record: parse_beacon(&raw).unwrap(),
        raw,
    }
}

#[test]
fn every_beacon_vector_of_the_contract_parses_or_is_refused_as_written() {
    let doc: Value = serde_json::from_str(include_str!(
        "../../contracts/main-checkout-activity.v1.json"
    ))
    .unwrap();
    let rows = doc["vectors"].as_array().unwrap();
    assert!(rows.len() >= 12);
    for row in rows {
        let parsed = parse_beacon(row["raw"].as_str().unwrap());
        assert_eq!(
            parsed.is_some(),
            row["valid"].as_bool().unwrap(),
            "{}",
            row["name"]
        );
    }
}

/// One judge row: name, what the file holds, the committing writer, and the expected decision, reason, age and
/// remaining window.
type Case = (
    &'static str,
    BeaconRead,
    Value,
    Decision,
    &'static str,
    Option<i64>,
    Option<i64>,
);

#[test]
fn a_commit_is_refused_only_inside_another_writers_window() {
    let me = json!("s1");
    let cases: Vec<Case> = vec![
        (
            "no beacon",
            BeaconRead::None,
            me.clone(),
            Decision::Allow,
            "none",
            None,
            None,
        ),
        (
            "corrupt",
            BeaconRead::Corrupt,
            me.clone(),
            Decision::Allow,
            "corrupt",
            None,
            None,
        ),
        (
            "same writer in its window",
            present(json!("s1"), NOW - 1_000),
            me.clone(),
            Decision::Allow,
            "same-writer",
            None,
            None,
        ),
        (
            "same numeric writer named as text",
            present(json!(42), NOW - 1_000),
            json!(42),
            Decision::Allow,
            "same-writer",
            None,
            None,
        ),
        (
            "other writer in its window",
            present(json!("s2"), NOW - 5_000),
            me.clone(),
            Decision::Refuse,
            "other-writer-active",
            Some(5_000),
            Some(15_000),
        ),
        (
            "other writer at the window's edge",
            present(json!("s2"), NOW - WINDOW),
            me.clone(),
            Decision::Refuse,
            "other-writer-active",
            Some(WINDOW),
            Some(0),
        ),
        (
            "other writer, window elapsed",
            present(json!("s2"), NOW - WINDOW - 1),
            me.clone(),
            Decision::Allow,
            "expired",
            Some(WINDOW + 1),
            None,
        ),
        (
            "other writer slightly in the future",
            present(json!("s2"), NOW + 1_000),
            me.clone(),
            Decision::Refuse,
            "other-writer-active",
            Some(0),
            Some(WINDOW),
        ),
        (
            "other writer further ahead than its window",
            present(json!("s2"), NOW + WINDOW + 1),
            me.clone(),
            Decision::Allow,
            "corrupt",
            None,
            None,
        ),
    ];
    for (name, read, writer, decision, reason, age, remaining) in cases {
        let verdict = judge_beacon(&read, &writer, NOW);
        assert_eq!(
            (
                verdict.decision,
                verdict.reason,
                verdict.age_ms,
                verdict.remaining_ms
            ),
            (decision, reason, age, remaining),
            "{name}"
        );
    }
}

#[test]
fn an_allowed_commit_writes_its_beacon_and_a_refused_one_leaves_the_other_in_place() {
    let dir = fgos_dir("write");
    let first = judge_and_write(&dir, &json!("s1"), Some("pre-commit"), WINDOW, NOW, 77);
    assert_eq!((first.judgement.reason, first.warnings.len()), ("none", 0));
    let BeaconRead::Present { record, .. } = read_beacon(&dir).unwrap() else {
        panic!("no beacon written");
    };
    assert_eq!(
        record,
        json!({"v":1,"kind":"beacon","writer":{"id":"s1","source":"pre-commit"},"writtenAt":NOW,"windowMs":WINDOW,"auditPid":77})
    );
    let other = judge_and_write(&dir, &json!("s2"), None, WINDOW, NOW + 1_000, 78);
    assert_eq!(other.judgement.decision, Decision::Refuse);
    let BeaconRead::Present { record, .. } = read_beacon(&dir).unwrap() else {
        panic!("beacon gone");
    };
    assert_eq!(
        record["writer"]["id"], "s1",
        "a refused commit writes nothing"
    );
    let leftovers: Vec<_> = fs::read_dir(dir.join("runtime"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(leftovers.len(), 1, "no temp file stays: {leftovers:?}");
    let _ = fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_corrupt_beacon_fails_open_and_is_overwritten() {
    let dir = fgos_dir("corrupt");
    fs::create_dir_all(beacon_path(&dir).parent().unwrap()).unwrap();
    fs::write(beacon_path(&dir), "nope").unwrap();
    let gate = judge_and_write(&dir, &json!("s1"), None, WINDOW, NOW, 1);
    assert_eq!(
        (gate.judgement.decision, gate.judgement.reason),
        (Decision::Allow, "corrupt")
    );
    assert_eq!(gate.warnings.len(), 1, "{:?}", gate.warnings);
    assert!(matches!(
        read_beacon(&dir).unwrap(),
        BeaconRead::Present { .. }
    ));
    let _ = fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn an_unreadable_beacon_and_a_failed_write_warn_and_still_allow() {
    let dir = fgos_dir("unreadable");
    // A directory where the beacon belongs can be neither read nor replaced.
    fs::create_dir_all(beacon_path(&dir).join("x")).unwrap();
    let gate = judge_and_write(&dir, &json!("s1"), None, WINDOW, NOW, 1);
    assert_eq!(gate.judgement.decision, Decision::Allow);
    assert_eq!(gate.warnings.len(), 2, "{:?}", gate.warnings);
    assert!(gate.warnings[0].contains("could not be read"));
    assert!(gate.warnings[1].contains("could not write"));
    let _ = fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn only_the_writer_of_a_beacon_clears_it() {
    let dir = fgos_dir("clear");
    assert_eq!(
        clear_beacon_if_own(&dir, &json!("s1")).unwrap(),
        Cleared::NoBeacon
    );
    judge_and_write(&dir, &json!("s1"), None, WINDOW, NOW, 1);
    assert_eq!(
        clear_beacon_if_own(&dir, &json!("s2")).unwrap(),
        Cleared::NotOwner
    );
    assert!(beacon_path(&dir).exists());
    assert_eq!(
        clear_beacon_if_own(&dir, &json!("s1")).unwrap(),
        Cleared::Cleared
    );
    assert!(!beacon_path(&dir).exists());
    fs::write(beacon_path(&dir), "nope").unwrap();
    assert_eq!(
        clear_beacon_if_own(&dir, &json!("s1")).unwrap(),
        Cleared::Corrupt
    );
    assert!(
        beacon_path(&dir).exists(),
        "a corrupt beacon is left for the hook to overwrite"
    );
    let _ = fs::remove_dir_all(dir.parent().unwrap());
}
