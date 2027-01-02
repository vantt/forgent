//! What a Node run records of its tests' inputs: the complete list of each file that ran every test of its own and
//! passed. Any other
//! run may add to a list and never takes from one.
//!
//! A recorded path that a run produced is no input, except a built artifact the project's artifact table
//! (`verify.tests.rust.artifacts`) names: under a cargo `target/` directory any artifact of the table, under run
//! output (`.fgos/runtime/`, `.fgos/logs/`) only a native library (`.node`, `.so`, `.dylib`, `.dll`), which a test
//! loads; a staged executable counts only when a test starts it (`rust:bin:<binary>`).

use super::report::Said;
use crate::test::adapter::RunRequest;
use crate::test::depmap::Recorded;
use crate::test::outcome::Status;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The entry of a test that depends on the whole content of the checkout.
const ROOT_CONTENT: &str = "**/";

/// Paths whose bytes a run produces, never a change.
const RUN_OUTPUT_PREFIXES: [&str; 2] = [".fgos/runtime/", ".fgos/logs/"];
const LIBRARY_SUFFIXES: [&str; 4] = [".node", ".so", ".dylib", ".dll"];

/// One recorded path as a list holds it: a stable path, `rust:<package>` for a built artifact, or `None` for run
/// output no change can touch.
fn normalize_dep(dep: &str, artifacts: &BTreeMap<String, String>) -> Option<String> {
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

/// The input list of each owner of the records in `text`: its paths, a handed directory as `dir/**` and the whole
/// checkout as `**` (content) or `./` (names).
fn input_lists(
    text: &str,
    artifacts: &BTreeMap<String, String>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut lists: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut trees: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(owner) = value["owner"].as_str() else {
            continue;
        };
        let strings = |key: &str| {
            value[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let list = lists.entry(owner.to_owned()).or_default();
        list.insert(owner.to_owned());
        list.extend(
            strings("deps")
                .iter()
                .filter_map(|d| normalize_dep(d, artifacts)),
        );
        trees
            .entry(owner.to_owned())
            .or_default()
            .extend(strings("trees"));
    }
    for (owner, handed) in trees {
        let Some(list) = lists.get_mut(&owner) else {
            continue;
        };
        for dir in handed {
            if dir == "." {
                list.remove(ROOT_CONTENT);
                list.insert("**".to_owned());
            } else if normalize_dep(&format!("{dir}/"), artifacts).is_some() {
                list.remove(&format!("{dir}/"));
                list.insert(format!("{dir}/**"));
            }
        }
    }
    lists
}

/// The owners whose records are not whole: a process that wrote its start and never its record, or a record that
/// says it is incomplete.
fn unfinished(text: &str) -> BTreeSet<String> {
    let mut open: BTreeMap<(String, u64), i64> = BTreeMap::new();
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(owner) = value["owner"].as_str() else {
            continue;
        };
        if value["incomplete"] == true {
            out.insert(owner.to_owned());
        }
        if let Some(pid) = value["pid"].as_u64() {
            *open.entry((owner.to_owned(), pid)).or_default() +=
                if value["start"] == true { 1 } else { -1 };
        }
    }
    out.extend(
        open.into_iter()
            .filter(|(_, starts)| *starts > 0)
            .map(|((owner, _), _)| owner),
    );
    out
}

/// The input lists of one run by test file.
#[derive(Debug, Default)]
pub(super) struct Lists {
    /// The files that ran whole, passed and recorded all of it.
    pub(super) complete: BTreeMap<String, Vec<String>>,
    /// Every other file that recorded something: its list may add tests and is not complete.
    pub(super) partial: BTreeMap<String, Vec<String>>,
    /// What the dependency map takes: every path a file touched, a handed directory as `dir/`.
    pub(super) map: Recorded,
}

/// The entry of the dependency map for each owner of the records in `text`.
fn map_lists(text: &str, artifacts: &BTreeMap<String, String>) -> BTreeMap<String, Vec<String>> {
    let mut lists: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for value in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        // A start says only that a process began: with nothing else of a file, its entry stays as it was.
        .filter(|value| value["start"] != true)
    {
        let Some(owner) = value["owner"].as_str() else {
            continue;
        };
        let list = lists.entry(owner.to_owned()).or_default();
        list.insert(owner.to_owned());
        let deps = value["deps"].as_array().into_iter().flatten();
        list.extend(
            deps.filter_map(Value::as_str)
                .filter_map(|d| normalize_dep(d, artifacts)),
        );
    }
    lists
        .into_iter()
        .map(|(owner, list)| (owner, list.into_iter().collect()))
        .collect()
}

/// What the run recorded, by whether the list is whole: only a file that ran whole, passed and recorded all of it
/// has a complete one.
pub(super) fn keep(
    record_file: &Path,
    said: &Said,
    ran_files: &[String],
    request: &RunRequest<'_>,
) -> Lists {
    let text = std::fs::read_to_string(record_file).unwrap_or_default();
    let narrowed = !request.only_tests.is_empty() || !request.rest.is_empty();
    // A red that names no file says nothing of which lists are whole.
    let unattributed = said.status != 0 && said.failed_files.is_empty();
    let whole = !narrowed && matches!(said.status, 0 | 1) && !unattributed;
    let unfinished = unfinished(&text);
    let mut lists = Lists::default();
    for (owner, list) in input_lists(&text, &request.settings.tools.rust_artifacts) {
        if !ran_files.contains(&owner) {
            continue;
        }
        // A test left out read nothing, so the list is not of the whole file.
        let skipped = said
            .results
            .iter()
            .any(|r| r.status == Status::Skipped && r.test.suite == owner);
        let passed =
            !skipped && !said.failed_files.contains(&owner) && !unfinished.contains(&owner);
        let into = if whole && passed {
            &mut lists.complete
        } else {
            &mut lists.partial
        };
        into.insert(owner, list.into_iter().collect());
    }
    // A run narrowed by name or argument saw only a part of each file, which must not replace its entry.
    if whole {
        for (owner, list) in map_lists(&text, &request.settings.tools.rust_artifacts) {
            if !ran_files.contains(&owner) {
                continue;
            }
            let into = match said.failed_files.contains(&owner) {
                true => &mut lists.map.other,
                false => &mut lists.map.passed,
            };
            into.insert(owner, list);
        }
    }
    lists
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_produced_path_is_no_dependency_and_a_built_artifact_maps_to_its_package() {
        let artifacts: BTreeMap<String, String> = [
            ("fgos", "fgos"),
            ("fgctl", "fgctl"),
            ("fgosd", "fgos-fgosd"),
            ("fgos.node", "fgos-node-addon"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect();
        let a = &artifacts;
        assert_eq!(normalize_dep(".fgos/runtime/tmp/x.json", a), None);
        assert_eq!(normalize_dep(".fgos/logs/a.log", a), None);
        assert_eq!(
            normalize_dep("target/debug/fgos", a).as_deref(),
            Some("rust:fgos")
        );
        assert_eq!(
            normalize_dep("x/target/release/fgctl", a).as_deref(),
            Some("rust:fgctl")
        );
        assert_eq!(
            normalize_dep(".fgos/runtime/addon/fgos.node", a).as_deref(),
            Some("rust:fgos-node-addon")
        );
        // A staged executable under run output counts only when started.
        assert_eq!(normalize_dep(".fgos/runtime/dev-host/fgos", a), None);
        assert_eq!(
            normalize_dep("rust:bin:fgos", a).as_deref(),
            Some("rust:fgos")
        );
        // A binary whose package has another name maps through the table.
        assert_eq!(
            normalize_dep("rust:bin:fgosd", a).as_deref(),
            Some("rust:fgos-fgosd")
        );
        assert_eq!(
            normalize_dep("cmd:cargo", a).as_deref(),
            Some("rust:workspace")
        );
        assert_eq!(normalize_dep("target/debug/unknown", a), None);
        assert_eq!(
            normalize_dep("scripts/a.mjs", a).as_deref(),
            Some("scripts/a.mjs")
        );
        // Without the table no artifact is a dependency.
        assert_eq!(normalize_dep("target/debug/fgos", &BTreeMap::new()), None);
    }
}
