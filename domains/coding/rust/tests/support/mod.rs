//! Shared test fixtures for `test_run`, `rust_adapter`, and `node_adapter`.

use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapter::{registry, Adapters, AffectedUnits, Unit};
use fgos_coding::test::plan::PlanOutcome;
use fgos_coding::test::run::{PressureSnapshot, RunArgs};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static DIRS: AtomicUsize = AtomicUsize::new(0);

pub fn temp(label: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-coding-{label}-{}-{}",
        std::process::id(),
        DIRS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

pub fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

pub fn adapters(languages: &[&str]) -> Adapters {
    registry(&strings(languages), &TestSettings::default())
}

pub fn both() -> Adapters {
    adapters(&["rust", "node"])
}

pub fn no_pressure() -> PressureSnapshot {
    PressureSnapshot::default()
}

pub fn settings() -> TestSettings {
    TestSettings {
        node_run: Some(strings(&["runner", "--flag"])),
        ..TestSettings::default()
    }
}

pub fn full_plan(tests: usize) -> PlanOutcome {
    let all: Vec<String> = (0..tests).map(|i| format!("test/t{i}.test.mjs")).collect();
    PlanOutcome {
        full: true,
        why: Some("no change against main: the trunk tip itself, so the whole suite".into()),
        units_of: None,
        more_units: BTreeMap::new(),
        unknown: vec![],
        listed: BTreeMap::from([(
            "node".to_owned(),
            all.iter()
                .map(|name| Unit {
                    name: name.clone(),
                    tests: None,
                })
                .collect(),
        )]),
        all_tests: all,
        paths: vec![],
        map_sha: None,
        refreshed_entries: 0,
        selected: vec![],
        reasons: BTreeMap::new(),
        unmapped: vec![],
        untouched: 0,
        run: vec![],
        deferred: vec![],
        crates: None,
        rust_why: String::new(),
    }
}

pub fn light_plan(run: &[&str]) -> PlanOutcome {
    let mut plan = full_plan(3);
    plan.full = false;
    plan.why = None;
    plan.selected = strings(run);
    plan.run = strings(run);
    plan.reasons = run
        .iter()
        .map(|t| (t.to_string(), "the test file itself changed".to_owned()))
        .collect();
    plan.units_of = Some("rust".to_owned());
    plan.crates = Some(AffectedUnits {
        artifacts: strings(&["one"]),
        tests: strings(&["one"]),
    });
    plan
}

pub fn args(record: bool, rest: &[&str]) -> RunArgs {
    RunArgs {
        shared: false,
        base: "main".into(),
        only: None,
        record,
        rest: strings(rest),
        only_tests: Vec::new(),
        report: None,
    }
}
