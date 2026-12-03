use fgos_observe::case_journal::{materialize_cases, read_all_case_records};
use fgos_observe::metrics_cli::snapshot::read_last_snapshot;
use fgos_observe::shard::{read_store, UnsafeShard};
use std::fs;
use std::path::{Path, PathBuf};

fn read_values(root: &Path, store: &str) -> Vec<serde_json::Value> {
    let read =
        read_store(root, store, UnsafeShard::Fail).expect("should read the golden fixture store");
    assert!(
        read.invalid.is_empty(),
        "golden fixture has invalid lines: {:?}",
        read.invalid
    );
    read.records
        .into_iter()
        .map(|record| record.value)
        .collect()
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A scratch copy of the golden fixture, so a migration never writes into the tracked tree.
fn scratch_copy(fixture_root: &Path) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgos-observe-fixture-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_dir(&fixture_root.join(".fgos"), &root.join(".fgos"));
    root
}

#[test]
fn test_observe_golden_fixtures() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let fixture_root = Path::new(manifest_dir).join("../../../test/fixtures/observe");

    assert!(
        fixture_root.join(".fgos").exists(),
        "fixture .fgos directory must exist at {}",
        fixture_root.display()
    );

    // 1. The old case and snapshot shards migrate into records and read back through the records; a second run
    // copies nothing.
    let root = scratch_copy(&fixture_root);
    let migrate = |root: &Path| {
        let req = fgos_observe::contract::ObserveRequest {
            operation: "metrics".into(),
            sub: "case".into(),
            args: vec!["migrate".into()],
            root: root.to_path_buf(),
            stdin: None,
        };
        fgos_observe::metrics_cli::case::dispatch_case(&req).expect("the migration is complete")
    };
    let first = migrate(&root);
    assert_eq!(first["cases"]["written"], 2, "{first}");
    assert_eq!(first["snapshots"]["written"], 1, "{first}");
    let second = migrate(&root);
    assert_eq!(second["cases"]["written"], 0, "{second}");
    assert_eq!(second["snapshots"]["written"], 0, "{second}");

    let case_records =
        read_all_case_records(&root).expect("should read case records from the migrated fixture");
    assert_eq!(
        case_records.len(),
        2,
        "expected 2 case records (open + close)"
    );

    let materialized = materialize_cases(&case_records);
    assert_eq!(materialized.len(), 1, "expected 1 materialized case");
    let case = &materialized[0];
    assert_eq!(case.name, "golden-case-1");
    assert_eq!(case.project, "observe-golden-fixture");
    assert_eq!(case.harness, "fgos");
    assert_eq!(case.verdict.as_deref(), Some("usable"));
    assert_eq!(case.interventions, Some(0));
    assert_eq!(case.items, vec!["tsk-golden-1"]);
    assert_eq!(case.sessions, vec!["coord-golden-01"]);

    let snapshot = read_last_snapshot(&root)
        .unwrap()
        .expect("the migrated snapshot is readable");
    assert_eq!(snapshot["type"], "snapshot");
    assert_eq!(snapshot["case"], "golden-case-1");
    let _ = fs::remove_dir_all(&root);

    // 2. Assert friction shard can be read
    let friction_records = read_values(&fixture_root, "friction");
    assert!(
        friction_records.len() >= 4,
        "expected at least 4 friction records (migrated recorded+resolved, migration marker, new recorded+resolved)"
    );

    let types: Vec<&str> = friction_records
        .iter()
        .filter_map(|r| r.get("type").and_then(|t| t.as_str()))
        .collect();
    assert!(
        types.contains(&"migration"),
        "fixture must contain migration record"
    );
    assert!(
        types.contains(&"friction-recorded"),
        "fixture must contain friction-recorded record"
    );
    assert!(
        types.contains(&"friction-resolved"),
        "fixture must contain friction-resolved record"
    );
}
