//! The test dependency map: what each test file touched in a recorded run, folded from the runner's dependency
//! records, stored packed (every path once, each test listing indexes) in the main checkout's
//! `.fgos/runtime/test-deps.json`, and read back spelled out. The map is measured, never hand-written.
//!
//! A recorded path that a run produced is no dependency, except a built artifact the project's artifact table
//! (`verify.tests.rust.artifacts`) names: under a cargo `target/` directory any artifact of the table, under run
//! output (`.fgos/runtime/`, `.fgos/logs/`) only a native library (`.node`, `.so`, `.dylib`, `.dll`), which a test
//! loads; a staged executable counts only when a test starts it (`rust:bin:<binary>`).

use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const DEP_MAP_VERSION: u64 = 1;
/// Where the map lives, relative to the main checkout.
pub const DEP_MAP_PATH: &str = ".fgos/runtime/test-deps.json";
/// The registry lock one map writer holds.
pub const MAP_LOCK: &str = "test-deps-map";

/// Paths whose bytes a run produces, never a change.
const RUN_OUTPUT_PREFIXES: [&str; 2] = [".fgos/runtime/", ".fgos/logs/"];
const LIBRARY_SUFFIXES: [&str; 4] = [".node", ".so", ".dylib", ".dll"];

/// One process's record: the test file that owns it and the paths it touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub owner: String,
    pub deps: Vec<String>,
}

/// A map spelled out: each test's dependency paths, and when each entry was recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DepMap {
    pub sha: Option<String>,
    pub generated_at: Option<String>,
    pub updated_at: Option<String>,
    pub recorded: BTreeMap<String, Option<String>>,
    pub tests: BTreeMap<String, Vec<String>>,
}

impl DepMap {
    /// How many entries were recorded after the map's full run.
    pub fn refreshed_entries(&self) -> usize {
        self.recorded
            .values()
            .filter(|at| **at != self.generated_at)
            .count()
    }
}

/// One recorded path as the map stores it: a stable path, `rust:<package>` for a built artifact, or `None` for run
/// output no change can touch.
pub fn normalize_dep(dep: &str, artifacts: &BTreeMap<String, String>) -> Option<String> {
    if dep.starts_with("cmd:") {
        return Some("rust:workspace".to_owned());
    }
    if let Some(binary) = dep.strip_prefix("rust:bin:") {
        // A binary the table does not name is taken to be its own package.
        let package = artifacts.get(binary).map_or(binary, String::as_str);
        return Some(format!("rust:{package}"));
    }
    let is_target = dep.starts_with("target/") || dep.contains("/target/");
    if is_target || RUN_OUTPUT_PREFIXES.iter().any(|p| dep.starts_with(p)) {
        let name = dep.rsplit('/').next().unwrap_or(dep);
        let loadable = LIBRARY_SUFFIXES.iter().any(|s| name.ends_with(s));
        return artifacts
            .get(name)
            .filter(|_| is_target || loadable)
            .map(|package| format!("rust:{package}"));
    }
    Some(dep.to_owned())
}

/// The records of a JSONL file; a blank, torn or foreign line is skipped.
pub fn read_records(path: &Path) -> Result<Vec<Record>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(parse_records(&text))
}

/// The records of JSONL text.
pub fn parse_records(text: &str) -> Vec<Record> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|value| {
            let owner = value["owner"].as_str()?.to_owned();
            let deps = value["deps"]
                .as_array()?
                .iter()
                .filter_map(|d| d.as_str().map(str::to_owned))
                .collect();
            Some(Record { owner, deps })
        })
        .collect()
}

/// Folds records into each test's dependency set, each test listing itself; `only` keeps those tests alone.
fn fold(
    records: &[Record],
    only: Option<&BTreeSet<String>>,
    artifacts: &BTreeMap<String, String>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut by_test: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for record in records {
        if only.is_some_and(|only| !only.contains(&record.owner)) {
            continue;
        }
        let set = by_test.entry(record.owner.clone()).or_default();
        set.extend(
            record
                .deps
                .iter()
                .filter_map(|d| normalize_dep(d, artifacts)),
        );
        set.insert(record.owner.clone());
    }
    by_test
}

/// The stored (packed) form of `tests`: `{version, sha, generatedAt, recorded, paths, tests, updatedAt?}`.
fn pack(
    tests: &BTreeMap<String, BTreeSet<String>>,
    sha: &Option<String>,
    generated_at: &Option<String>,
    recorded: &BTreeMap<String, Option<String>>,
    updated_at: Option<&str>,
) -> Value {
    let paths: BTreeSet<&String> = tests.values().flatten().collect();
    let index: BTreeMap<&String, usize> = paths.iter().enumerate().map(|(i, p)| (*p, i)).collect();
    let packed: Map<String, Value> = tests
        .iter()
        .map(|(name, deps)| {
            let mut ids: Vec<usize> = deps.iter().map(|d| index[d]).collect();
            ids.sort_unstable();
            (name.clone(), json!(ids))
        })
        .collect();
    let mut stored = json!({
        "version": DEP_MAP_VERSION,
        "sha": sha,
        "generatedAt": generated_at,
        "recorded": recorded,
        "paths": paths,
        "tests": packed,
    });
    if let Some(at) = updated_at {
        stored["updatedAt"] = json!(at);
    }
    stored
}

/// The stored map folded from a full run's records; every test is recorded at `generated_at`.
pub fn build(
    records: &[Record],
    sha: Option<String>,
    generated_at: &str,
    artifacts: &BTreeMap<String, String>,
) -> Value {
    let tests = fold(records, None, artifacts);
    let at = Some(generated_at.to_owned());
    let recorded = tests.keys().map(|t| (t.clone(), at.clone())).collect();
    pack(&tests, &sha, &at, &recorded, None)
}

/// `base` with the entry of each test in `passed` replaced by what `records` say; every other entry stays, `sha`
/// stays the full run's. Each replaced test is stamped `recorded_at`.
pub fn merge(
    base: &DepMap,
    records: &[Record],
    passed: &[String],
    recorded_at: &str,
    artifacts: &BTreeMap<String, String>,
) -> Value {
    let mut tests: BTreeMap<String, BTreeSet<String>> = base
        .tests
        .iter()
        .map(|(t, deps)| (t.clone(), deps.iter().cloned().collect()))
        .collect();
    let mut recorded = base.recorded.clone();
    let only: BTreeSet<String> = passed.iter().cloned().collect();
    for (name, deps) in fold(records, Some(&only), artifacts) {
        recorded.insert(name.clone(), Some(recorded_at.to_owned()));
        tests.insert(name, deps);
    }
    pack(
        &tests,
        &base.sha,
        &base.generated_at,
        &recorded,
        Some(recorded_at),
    )
}

/// A stored map spelled out, as [`read`] returns it.
pub fn spelled_out(stored: &Value, label: &str) -> Result<DepMap, String> {
    let foreign = || format!("{label} is not a version {DEP_MAP_VERSION} dependency map");
    if stored["version"].as_u64() != Some(DEP_MAP_VERSION) {
        return Err(foreign());
    }
    let (Some(tests), Some(paths)) = (stored["tests"].as_object(), stored["paths"].as_array())
    else {
        return Err(foreign());
    };
    let text = |v: &Value| v.as_str().map(str::to_owned);
    let generated_at = text(&stored["generatedAt"]);
    let mut map = DepMap {
        sha: text(&stored["sha"]),
        generated_at: generated_at.clone(),
        updated_at: text(&stored["updatedAt"]),
        ..DepMap::default()
    };
    for (test, ids) in tests {
        let deps = ids
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| {
                i.as_u64()
                    .and_then(|i| paths.get(i as usize))
                    .and_then(text)
            })
            .collect();
        map.tests.insert(test.clone(), deps);
        // A map written before entries carried their own time has every entry at its full run.
        let at = text(&stored["recorded"][test]).or_else(|| generated_at.clone());
        map.recorded.insert(test.clone(), at);
    }
    Ok(map)
}

/// The map at `path`; an error (never an empty map) when it is absent or not a map of this version.
pub fn read(path: &Path) -> Result<DepMap, String> {
    let label = path.display().to_string();
    let unreadable = |why: String| format!("no readable dependency map at {label}: {why}");
    let text = std::fs::read_to_string(path).map_err(|e| {
        unreadable(match e.kind() {
            std::io::ErrorKind::NotFound => "ENOENT".to_owned(),
            _ => e.to_string(),
        })
    })?;
    let stored: Value = serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
    spelled_out(&stored, &label)
}

/// Writes the stored map through the durable-file door (a temporary file, a rename): a reader never sees half of it.
pub fn write_atomic(path: &Path, stored: &Value) -> Result<(), String> {
    let dir = path.parent().ok_or("the map path has no directory")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let name = path
        .file_name()
        .ok_or("the map path has no file name")?
        .to_string_lossy();
    let bytes = format!("{stored}\n");
    fgos_durable_file::replace_durably_with_mode(dir, &name, bytes.as_bytes(), 0o644)
        .map(|_| ())
        .map_err(|e| format!("{}: {e:?}", path.display()))
}

/// Runs `f` while this process holds the map writer lock of the main checkout `main` (registry lock
/// `test-deps-map`), so two writers never lose each other's entries: `f` reads the map afresh. A second writer waits
/// at most `wait_ms`; a dead holder frees the lock in the kernel.
pub fn with_lock<T>(main: &Path, wait_ms: u64, f: impl FnOnce() -> T) -> Result<T, String> {
    use fgos_holder_lock::{
        acquire, holders, lock_path, Acquire, HoldersList, Mode, Resource, Wait,
    };
    let params = BTreeMap::from([(
        "fgosDir".to_owned(),
        main.join(".fgos").to_string_lossy().into_owned(),
    )]);
    let path = lock_path(MAP_LOCK, &params).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let resource = Resource::new(MAP_LOCK, &path);
    match acquire(
        &resource,
        Mode::Ex,
        Wait::Ms(wait_ms),
        fgos_holder_lock::DEFAULT_KILL_WAIT_MS,
    ) {
        Acquire::Acquired(handle) => {
            let out = f();
            drop(handle);
            Ok(out)
        }
        Acquire::Unavailable { detail, .. } => Err(format!("{MAP_LOCK} cannot be taken: {detail}")),
        _ => {
            let holder = match holders(&resource) {
                Ok(HoldersList::List(list)) if !list.is_empty() => list
                    .iter()
                    .map(|h| format!("pid {}", h.pid.0))
                    .collect::<Vec<_>>()
                    .join(", "),
                _ => "another process".to_owned(),
            };
            Err(format!("{MAP_LOCK} is held by {holder}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artifacts() -> BTreeMap<String, String> {
        [
            ("fgos", "fgos"),
            ("fgctl", "fgctl"),
            ("fgosd", "fgos-fgosd"),
            ("fgos-message-bus", "fgos-message-bus-program"),
            ("fgos-coding", "fgos-coding"),
            ("fgos.node", "fgos-node-addon"),
            ("libfgos_node_addon.so", "fgos-node-addon"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect()
    }

    fn record(owner: &str, deps: &[&str]) -> Record {
        Record {
            owner: owner.into(),
            deps: deps.iter().map(|d| d.to_string()).collect(),
        }
    }

    #[test]
    fn a_run_produced_path_is_no_dependency_and_a_built_artifact_maps_to_its_package() {
        let a = artifacts();
        assert_eq!(normalize_dep(".fgos/runtime/tmp/x.json", &a), None);
        assert_eq!(normalize_dep(".fgos/logs/a.log", &a), None);
        assert_eq!(
            normalize_dep("target/debug/fgos", &a).as_deref(),
            Some("rust:fgos")
        );
        assert_eq!(
            normalize_dep("x/target/release/fgctl", &a).as_deref(),
            Some("rust:fgctl")
        );
        assert_eq!(
            normalize_dep(".fgos/runtime/addon/fgos.node", &a).as_deref(),
            Some("rust:fgos-node-addon")
        );
        // A staged executable under run output counts only when started.
        assert_eq!(normalize_dep(".fgos/runtime/dev-host/fgos", &a), None);
        assert_eq!(
            normalize_dep("rust:bin:fgos", &a).as_deref(),
            Some("rust:fgos")
        );
        // A binary whose package has another name maps through the table.
        assert_eq!(
            normalize_dep("rust:bin:fgosd", &a).as_deref(),
            Some("rust:fgos-fgosd")
        );
        assert_eq!(
            normalize_dep("cmd:cargo", &a).as_deref(),
            Some("rust:workspace")
        );
        assert_eq!(normalize_dep("target/debug/unknown", &a), None);
        assert_eq!(
            normalize_dep("scripts/a.mjs", &a).as_deref(),
            Some("scripts/a.mjs")
        );
        // Without the table no artifact is a dependency.
        assert_eq!(normalize_dep("target/debug/fgos", &BTreeMap::new()), None);
    }

    #[test]
    fn records_of_one_test_file_fold_into_one_sorted_list_that_includes_the_file() {
        let stored = build(
            &[
                record("test/a.test.mjs", &["scripts/z.mjs", "target/debug/fgos"]),
                record("test/a.test.mjs", &["scripts/b.mjs", ".fgos/runtime/x"]),
                record("test/b.test.mjs", &["scripts/b.mjs"]),
            ],
            Some("abc".into()),
            "2026-12-17T00:00:00.000Z",
            &artifacts(),
        );
        let map = spelled_out(&stored, "m").unwrap();
        assert_eq!(
            map.tests["test/a.test.mjs"],
            [
                "rust:fgos",
                "scripts/b.mjs",
                "scripts/z.mjs",
                "test/a.test.mjs"
            ]
        );
        assert_eq!(
            map.tests["test/b.test.mjs"],
            ["scripts/b.mjs", "test/b.test.mjs"]
        );
        assert_eq!(map.sha.as_deref(), Some("abc"));
        assert_eq!(map.refreshed_entries(), 0);
        let paths = stored["paths"].as_array().unwrap();
        assert!(paths.windows(2).all(|w| w[0].as_str() < w[1].as_str()));
    }

    #[test]
    fn a_merged_map_replaces_only_passing_entries_and_keeps_its_full_run_commit() {
        let base = spelled_out(
            &build(
                &[record("t/a", &["x"]), record("t/b", &["y"])],
                Some("full".into()),
                "T0",
                &BTreeMap::new(),
            ),
            "m",
        )
        .unwrap();
        let merged = merge(
            &base,
            &[
                record("t/a", &["x2"]),
                record("t/b", &["y2"]),
                record("t/c", &["z"]),
            ],
            &["t/a".to_owned(), "t/c".to_owned()],
            "T1",
            &BTreeMap::new(),
        );
        let map = spelled_out(&merged, "m").unwrap();
        assert_eq!(map.tests["t/a"], ["t/a", "x2"]);
        assert_eq!(map.tests["t/b"], ["t/b", "y"]);
        assert_eq!(map.tests["t/c"], ["t/c", "z"]);
        assert_eq!(map.sha.as_deref(), Some("full"));
        assert_eq!(map.generated_at.as_deref(), Some("T0"));
        assert_eq!(map.updated_at.as_deref(), Some("T1"));
        assert_eq!(map.recorded["t/a"].as_deref(), Some("T1"));
        assert_eq!(map.recorded["t/b"].as_deref(), Some("T0"));
        assert_eq!(map.refreshed_entries(), 2);
    }

    #[test]
    fn a_map_without_entry_times_reads_every_entry_at_its_full_run() {
        let stored = json!({"version": 1, "sha": "s", "generatedAt": "G", "paths": ["a", "t"], "tests": {"t": [0, 1]}});
        let map = spelled_out(&stored, "m").unwrap();
        assert_eq!(map.recorded["t"].as_deref(), Some("G"));
        assert_eq!(map.tests["t"], ["a", "t"]);
    }

    #[test]
    fn a_missing_or_foreign_map_is_an_error_never_empty() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-depmap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let missing = dir.join("absent.json");
        let error = read(&missing).unwrap_err();
        assert!(
            error.starts_with("no readable dependency map at "),
            "{error}"
        );
        assert!(error.ends_with(": ENOENT"), "{error}");
        let foreign = dir.join("foreign.json");
        std::fs::write(&foreign, r#"{"version": 2, "tests": {}, "paths": []}"#).unwrap();
        assert_eq!(
            read(&foreign).unwrap_err(),
            format!("{} is not a version 1 dependency map", foreign.display())
        );
        std::fs::write(&foreign, r#"{"version": 1, "tests": null, "paths": []}"#).unwrap();
        assert!(read(&foreign).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_map_written_by_the_node_selector_reads_and_rewrites_to_an_equal_document() {
        // Written by `buildDepMap` of the retired Node selector (scripts/lib/test-deps.mjs, deleted after 6ee377a190) at 6ee377a190 from the records beside it, then
        // `JSON.stringify(map)`: the stored form both sides write.
        let node: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/depmap/node-written-v1.json"
        ))
        .unwrap();
        let records = parse_records(include_str!(
            "../../tests/fixtures/depmap/node-records.jsonl"
        ));
        let rust = build(
            &records,
            node["sha"].as_str().map(str::to_owned),
            node["generatedAt"].as_str().unwrap(),
            &artifacts(),
        );
        assert_eq!(rust, node);
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-depmap-rt-{}", std::process::id()));
        let file = dir.join("test-deps.json");
        write_atomic(&file, &node).unwrap();
        let back: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(back, node);
        assert_eq!(read(&file).unwrap(), spelled_out(&node, "x").unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
