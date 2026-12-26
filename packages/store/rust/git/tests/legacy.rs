mod support;

use fgos_store::envelope::Seal;
use fgos_store_core::error::ErrorCode;
use fgos_store_git::legacy::LegacyDoor;
use std::{fs, path::Path};
use support::{git, World};

fn commit_files(root: &Path, files: &[(&str, &str)]) -> (String, String) {
    for (name, text) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        git(root, &["add", "-f", name]);
    }
    let tree = git(root, &["write-tree"]);
    let commit = git(
        root,
        &[
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.invalid",
            "commit-tree",
            &tree,
            "-m",
            "fixture",
        ],
    );
    (tree, commit)
}

#[test]
fn legacy_history_is_read_only_through_its_door_and_only_as_the_fence_pins_it() {
    let world = World::new();
    let clone = world.clone("a", "machine-aa", 'a');
    let (driver, repo) = clone.open_repo();
    let door = LegacyDoor::new(&driver, &repo);
    assert!(door.read().unwrap().is_empty(), "no fence, no history");

    let baseline = "{\"ts\":\"2026-01-02T00:00:00.000Z\",\"seq\":1}\n";
    let domain = "{\"ts\":\"2026-01-01T00:00:00.000Z\",\"seq\":7}\n";
    let files = [("events.jsonl", baseline), ("events/work.jsonl", domain)];
    let (data, source) = commit_files(&clone.root, &files);
    let seal = Seal::Legacy {
        from_commit: source.clone(),
        tree_of_fgos_events: data,
    };
    let line = String::from_utf8(seal.canonical_line().unwrap()).unwrap();
    let (_, sealed) = commit_files(&clone.root, &[("seal.json", &line)]);
    git(&clone.root, &["update-ref", "refs/fgos/legacy", &sealed]);
    git(&clone.root, &["read-tree", "--empty"]);
    let fence = serde_json::json!({
        "legacyRefOid": sealed,
        "sealDigest": seal.digest().unwrap(),
        "fromCommit": source,
    })
    .to_string();
    let (_, head) = commit_files(&clone.root, &[(".fgos/events", &fence)]);
    git(&clone.root, &["update-ref", "HEAD", &head]);

    let events = door.read().unwrap();
    let order: Vec<_> = events.iter().map(|e| e.provenance.file.as_str()).collect();
    assert_eq!(order, ["events/work.jsonl", "events.jsonl"]);
    door.verify().unwrap();

    git(&clone.root, &["update-ref", "refs/fgos/legacy", &source]);
    assert_eq!(
        door.read().unwrap_err().code,
        ErrorCode::StoreLegacyMismatch
    );
}
