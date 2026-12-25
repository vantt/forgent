//! Behaviour: the decision log is the real Event Store. An answered record and a settle against it are read back
//! from the `project` stream of a temp repository; a settle against an unknown decision is refused.
#![cfg(any(target_os = "linux", target_os = "macos"))]
use fgos_choice::testing::{raw, FakeModel};
use fgos_choice::{choose, ChooseRequest, DecisionLog};
use fgos_choice_event_log::EventLog;
use fgos_event_store::layout::StreamId;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// A temp Git repository holding what an initialised project has before its first append: the activation fence
/// and the store's 0700 lock directories.
fn project() -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let base = fgos_process::test_support::temp_dir()
        .join(format!("fgos-choice-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let state = base.join("state");
    let root = base.join("repo");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    std::env::set_var("FGOS_STATE_ROOT", &state);
    git(&root, &["init", "-q", "-b", "work"]);
    git(&root, &["config", "fgos.machineid", "m-test"]);
    std::fs::write(root.join("a"), "a").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "init"]);
    let fence = root.join(".fgos/locks/activation.lock");
    std::fs::create_dir_all(&fence).unwrap();
    std::fs::write(
        fence.join("TOMBSTONE"),
        "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
    )
    .unwrap();
    let common = root.join(format!(".{}", "git"));
    for dir in [
        common.join("fgos"),
        common.join("fgos/events"),
        common.join("fgos/events/locks"),
    ] {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    root
}

#[test]
fn an_answered_record_and_its_settle_are_read_back_from_the_store() {
    let root = project();
    let log = EventLog::open(&root, "writer-one").unwrap();
    let payload = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let kinds = fgos_choice::kinds::Kinds::load(&payload).unwrap();
    let model = FakeModel::new(Ok(BTreeMap::from([(
        "q".to_owned(),
        raw("k1", &[("k1", 0.9), ("k2", 0.1)]),
    )])));
    let request: ChooseRequest = serde_json::from_value(serde_json::json!({
        "job": "t", "state": {"text": "SECRET-STATE-TEXT"}, "questions": {"q": {"kind": "intent"}}
    }))
    .unwrap();
    let answered = choose(&request, &kinds, Some(&model), &log).unwrap();

    assert!(log.settled("nope:1", "q", "clear", "secretary").is_err());
    log.settled(&answered.decision_id, "q", "unclear", "secretary")
        .unwrap();
    assert!(log
        .settled(&answered.decision_id, "zz", "x", "secretary")
        .is_err());

    let clone = fgos_event_store::clone::open(&root).unwrap().unwrap();
    let read = clone
        .read_stream(&StreamId::parse("project").unwrap())
        .unwrap();
    let ours: Vec<_> = read
        .sequence
        .iter()
        .filter(|e| e.event_type.starts_with("choice."))
        .collect();
    assert_eq!(ours.len(), 2, "{ours:?}");
    assert_eq!(ours[0].event_type, "choice.answered");
    assert_eq!(
        format!("{}:{}", ours[0].origin, ours[0].seq),
        answered.decision_id
    );
    assert_eq!(ours[0].payload["questions"]["q"]["choice"], "clear");
    assert!(!ours[0].payload.to_string().contains("SECRET-STATE-TEXT"));
    assert_eq!(ours[1].event_type, "choice.settled");
    assert_eq!(ours[1].payload["pick"], "unclear");
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
}
