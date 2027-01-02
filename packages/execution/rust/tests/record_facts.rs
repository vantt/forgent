//! The removal of a Unit run that names no workflow case, on the real disk path: a plain `fgos run` writes
//! `workflow: null`, and retention must be able to remove such a run once it is settled and nothing holds it.

use fgos_execution::record_facts::{remove_caseless_unit_run_at, Removal};
use fgos_execution::unit_record::unit_control_dir;
use fgos_run_supervisor::controller::lease::{
    acquire_run_control, build_run_control_holder, AcquireOptions,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("exec-record-facts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("assignments")).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

/// A settled unit run directory whose record carries `workflow`.
fn settled_run(fgos: &Path, id: &str, workflow: Value) -> PathBuf {
    let dir = fgos.join("assignments").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("unit.json"),
        json!({ "unitRunId": id, "workflow": workflow }).to_string(),
    )
    .unwrap();
    std::fs::write(dir.join("unit-summary.json"), r#"{"outcome":"pass"}"#).unwrap();
    std::fs::write(dir.join("payload.bin"), "0123456789").unwrap();
    dir
}

#[test]
fn a_settled_run_that_names_no_case_is_removed_and_a_run_that_names_a_case_is_kept() {
    let fgos = scratch("caseless");
    let plain = settled_run(&fgos, "unit-run-plain", Value::Null);
    let absent = fgos.join("assignments/unit-run-absent");
    std::fs::create_dir_all(&absent).unwrap();
    std::fs::write(
        absent.join("unit.json"),
        r#"{"unitRunId":"unit-run-absent"}"#,
    )
    .unwrap();
    std::fs::write(absent.join("unit-summary.json"), r#"{"outcome":"pass"}"#).unwrap();
    let cased = settled_run(&fgos, "unit-run-cased", json!({ "caseId": "case-1" }));

    for (id, dir) in [("unit-run-plain", &plain), ("unit-run-absent", &absent)] {
        assert!(matches!(
            remove_caseless_unit_run_at(&fgos, id),
            Ok(Removal::Removed)
        ));
        assert!(!dir.exists(), "{id} was not removed");
    }
    assert!(matches!(
        remove_caseless_unit_run_at(&fgos, "unit-run-cased"),
        Ok(Removal::Kept(_))
    ));
    assert!(cased.exists());
    let _ = std::fs::remove_dir_all(fgos);
}

#[test]
fn a_run_without_a_case_whose_controller_is_alive_or_that_is_unsettled_is_kept() {
    let fgos = scratch("held");
    let held = settled_run(&fgos, "unit-run-held", Value::Null);
    acquire_run_control(
        &unit_control_dir(&held),
        &AcquireOptions {
            holder: build_run_control_holder("test-controller"),
            ..AcquireOptions::default()
        },
    )
    .unwrap();
    let unsettled = settled_run(&fgos, "unit-run-unsettled", Value::Null);
    std::fs::remove_file(unsettled.join("unit-summary.json")).unwrap();
    let missing_record = settled_run(&fgos, "unit-run-norecord", Value::Null);
    std::fs::remove_file(missing_record.join("unit.json")).unwrap();

    // The held run keeps its settled summary: only the live controller keeps it.
    for (id, dir) in [
        ("unit-run-held", &held),
        ("unit-run-unsettled", &unsettled),
        ("unit-run-norecord", &missing_record),
    ] {
        assert!(
            matches!(remove_caseless_unit_run_at(&fgos, id), Ok(Removal::Kept(_))),
            "{id} was removed"
        );
        assert!(dir.exists());
    }
    let _ = std::fs::remove_dir_all(fgos);
}
