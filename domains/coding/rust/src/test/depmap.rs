//! The dependency map: the paths each test unit touched in an earlier recorded run, stored packed (every path once,
//! each unit listing indexes) in the main checkout's `.fgos/runtime/test-deps.json`, and read back spelled out. It
//! chooses a unit of an adapter that has one when no kept list of the unit is usable, so a unit whose list is missing,
//! not whole or naming everything is chosen no wider than by what it touched. The map is measured, never hand-written.

use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const DEP_MAP_VERSION: u64 = 1;
/// Where the map lives, relative to the main checkout.
pub const DEP_MAP_PATH: &str = ".fgos/runtime/test-deps.json";
/// The registry lock one map writer holds.
pub const MAP_LOCK: &str = "test-deps-map";

/// A map spelled out: each test's dependency paths, and when each entry was recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DepMap {
    pub sha: Option<String>,
    pub generated_at: Option<String>,
    pub updated_at: Option<String>,
    pub recorded: BTreeMap<String, Option<String>>,
    pub tests: BTreeMap<String, Vec<String>>,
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

/// What one recorded run touched, by unit: of the units that passed, and of the others it ran.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recorded {
    pub passed: BTreeMap<String, Vec<String>>,
    pub other: BTreeMap<String, Vec<String>>,
}

/// `base` with the entry of each passed unit replaced. With `whole` (the commit of a clean run of every unit) the map
/// moves to that commit, and the entry of a unit that did not pass keeps what it had and gains what it touched now,
/// so nothing it needs is lost with the older commit. A unit that never passed gets no entry: it is chosen every time.
pub fn merge(base: &DepMap, run: &Recorded, recorded_at: &str, whole: Option<String>) -> Value {
    let mut tests: BTreeMap<String, BTreeSet<String>> = base
        .tests
        .iter()
        .map(|(t, deps)| (t.clone(), deps.iter().cloned().collect()))
        .collect();
    let mut recorded = base.recorded.clone();
    for (name, deps) in &run.passed {
        recorded.insert(name.clone(), Some(recorded_at.to_owned()));
        tests.insert(name.clone(), deps.iter().cloned().collect());
    }
    if whole.is_some() {
        for (name, deps) in &run.other {
            if let Some(entry) = tests.get_mut(name) {
                entry.extend(deps.iter().cloned());
            }
        }
    }
    let sha = whole.clone().or_else(|| base.sha.clone());
    let generated_at = match whole {
        Some(_) => Some(recorded_at.to_owned()),
        None => base.generated_at.clone(),
    };
    pack(&tests, &sha, &generated_at, &recorded, Some(recorded_at))
}

/// The first of `paths` that the map entry `dep` names: a directory (a trailing `/`) by anything below it.
pub fn hit<'a>(dep: &str, mut paths: impl Iterator<Item = &'a String>) -> Option<&'a String> {
    paths.find(|path| match dep.ends_with('/') {
        true => path.starts_with(dep),
        false => *path == dep,
    })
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

    fn run(passed: &[(&str, &str)], other: &[(&str, &str)]) -> Recorded {
        let of = |list: &[(&str, &str)]| {
            list.iter()
                .map(|(unit, dep)| (unit.to_string(), vec![dep.to_string()]))
                .collect()
        };
        Recorded {
            passed: of(passed),
            other: of(other),
        }
    }

    #[test]
    fn a_recorded_run_replaces_the_passing_entries_and_a_whole_one_moves_the_map() {
        let empty = DepMap::default();
        let first = merge(&empty, &run(&[("t/a", "x"), ("t/b", "y")], &[]), "T0", None);
        let base = spelled_out(&first, "m").unwrap();
        assert_eq!(base.sha, None);
        let part = merge(
            &base,
            &run(&[("t/a", "x2")], &[("t/b", "y2"), ("t/c", "z")]),
            "T1",
            None,
        );
        let map = spelled_out(&part, "m").unwrap();
        assert_eq!(map.tests["t/a"], ["x2"]);
        assert_eq!(map.tests["t/b"], ["y"]);
        assert!(!map.tests.contains_key("t/c"));
        let whole = merge(
            &map,
            &run(&[("t/a", "x3")], &[("t/b", "y3")]),
            "T2",
            Some("abc".into()),
        );
        let map = spelled_out(&whole, "m").unwrap();
        assert_eq!(map.sha.as_deref(), Some("abc"));
        assert_eq!(map.tests["t/b"], ["y", "y3"]);
    }

    #[test]
    fn a_directory_entry_is_hit_by_anything_below_it() {
        let paths = ["a/b/c".to_owned()];
        assert!(hit("a/", paths.iter()).is_some());
        assert!(hit("a/b/c", paths.iter()).is_some());
        assert!(hit("a/b", paths.iter()).is_none());
    }
}
