//! Shared test fixtures for `test_run`, `rust_adapter`, and `node_adapter`.

pub(crate) mod old_release_reader;

use fgos_coding::settings::{test_settings, TestSettings};
use fgos_coding::test::adapter::{registry, Adapters, Unit};
use fgos_coding::test::fingerprint::{self, Stand, WorkTree};
use fgos_coding::test::plan::{AdapterPlan, PlanOutcome};
use fgos_coding::test::run::{PressureSnapshot, RunArgs};
use fgos_coding::test::store::{self, RunRow, UnitRow, UnitStatus};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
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
        tools: fgos_coding::settings::ToolSettings {
            node_run: Some(strings(&["runner", "--flag"])),
            ..Default::default()
        },
        ..TestSettings::default()
    }
}

pub fn full_plan(tests: usize) -> PlanOutcome {
    let all: Vec<String> = (0..tests).map(|i| format!("test/t{i}.test.mjs")).collect();
    PlanOutcome {
        full: true,
        why: Some("no change against main: the trunk tip itself, so the whole suite".into()),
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
        ..PlanOutcome::default()
    }
}

/// A selection of the node files `run` and of one crate.
pub fn light_plan(run: &[&str]) -> PlanOutcome {
    let mut plan = full_plan(3);
    plan.full = false;
    plan.why = None;
    let chosen = |name: &str, units: &[&str], of: usize| AdapterPlan {
        name: name.to_owned(),
        choices: of,
        units: Some(strings(units)),
        reasons: units
            .iter()
            .map(|t| (t.to_string(), "the test file itself changed".to_owned()))
            .collect(),
        ..AdapterPlan::default()
    };
    plan.adapters = vec![chosen("rust", &["one"], 2), chosen("node", run, 3)];
    plan
}

pub fn args(rest: &[&str]) -> RunArgs {
    RunArgs {
        shared: false,
        record: false,
        base: "main".into(),
        only: None,
        rest: strings(rest),
        only_tests: Vec::new(),
        report: None,
    }
}

/// [`args`] of a run that records what its tests read (`--record`), as the nightly full run asks.
pub fn recording(rest: &[&str]) -> RunArgs {
    RunArgs {
        record: true,
        ..args(rest)
    }
}

/// Git in `repo`, apart from the machine's own settings; answers its stdout.
pub fn git(repo: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

pub fn write(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Keeps one list of `unit` in the store of the repository `root`, recorded with the checkout as it stands: of a
/// green test unit, or, with `compile`, of what a group is built from.
pub fn keep_list(root: &Path, adapter: &str, unit: &str, entries: &[&str], compile: bool) {
    let stand = Stand::read(root).unwrap();
    let tree = WorkTree::read(root, &stand, &[]).unwrap();
    let list = strings(entries);
    let row = UnitRow {
        adapter: adapter.to_owned(),
        unit: unit.to_owned(),
        status: (!compile).then_some(UnitStatus::Passed),
        list: Some(list.clone()),
        inputs: (!compile).then(|| list.clone()),
        inputs_digest: tree.digest(if compile { &[] } else { &list }),
        complete: true,
        compile,
        ..UnitRow::default()
    };
    // A built-in adapter as the plans of these tests run it; a declared one as the project configures it.
    let (languages, told) = match adapter {
        "rust" | "node" => (vec![adapter], settings()),
        _ => (Vec::new(), test_settings(root).unwrap()),
    };
    let identity = registry(&strings(&languages), &told)
        .iter()
        .find(|built| built.name() == adapter)
        .and_then(|built| built.surroundings(root, &told))
        .unwrap_or_default();
    let run = RunRow {
        commit: Some(stand.commit.clone()),
        clean: stand.dirty.is_empty(),
        surroundings: fingerprint::surroundings(&tree, &identity)
            .map(|digest| (adapter.to_owned(), digest))
            .into_iter()
            .collect(),
        units: vec![row],
        ..RunRow::default()
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    store::record(root, &run, 30, now).unwrap();
}
