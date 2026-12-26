mod support;

use fgos_store_core::error::ErrorCode;
use fgos_store_git::legacy::{order, parse_file, LegacyDoor};
use fgos_store_git::Seal;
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
        "sealDigest": fgos_store_core::envelope::sha256(&seal.canonical_line().unwrap()),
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

fn order_vectors() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../../../contracts/vectors/legacy-order.v1.json"
    ))
    .unwrap()
}

#[test]
fn history_is_ordered_and_named_by_its_source_as_the_frozen_vectors_say() {
    let vectors = order_vectors();
    let mut events = vec![];
    for file in vectors["files"].as_array().unwrap() {
        let lines: Vec<_> = file["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let raw = lines.join("\n") + "\n";
        events.extend(parse_file(file["file"].as_str().unwrap(), &raw).unwrap());
    }
    let ordered = order(events);
    assert_eq!(ordered.len(), vectors["expected"].as_array().unwrap().len());
    for (actual, expected) in ordered.iter().zip(vectors["expected"].as_array().unwrap()) {
        assert_eq!(actual.event, expected["event"]);
        assert_eq!(actual.raw, expected["raw"]);
        assert_eq!(actual.provenance.file, expected["file"]);
        assert_eq!(actual.provenance.line as u64, expected["line"]);
    }
}

#[test]
fn a_history_line_is_accepted_only_whole_and_with_the_hash_it_names() {
    let refused = |raw: &str| {
        assert_eq!(
            parse_file("history", raw).err().unwrap().code,
            ErrorCode::StoreIntegrity,
            "{raw}"
        );
    };
    for raw in order_vectors()["invalidHashLines"].as_array().unwrap() {
        refused(raw.as_str().unwrap());
    }
    for raw in [
        r#"{"ts":"x","h":""}"#,
        r#"{"ts":"x","seq":null}"#,
        r#"{"ts":"x","seq":1.5}"#,
        "{\"ts\":\"x\"}\r\n",
    ] {
        assert_eq!(parse_file("history", raw).unwrap().len(), 1);
    }
    for raw in [
        "{\n",
        "\n",
        "[]",
        r#"{"ts":5}"#,
        r#"{"ts":"x","seq":"5"}"#,
        r#"{"ts":"\ud800"}"#,
    ] {
        refused(raw);
    }
}
