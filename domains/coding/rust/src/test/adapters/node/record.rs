//! What a Node run records of its tests' inputs: every run keeps the dependency map current, and answers the complete
//! list of each file that ran whole and passed. Any other run may add to a list and never takes from one.

use super::report::Said;
use crate::test::adapter::{ReachRequest, RunRequest};
use crate::test::changes::{commit_and_tree, text_at_revision};
use crate::test::depmap::{self, Record, DEP_MAP_PATH};
use crate::test::run::{now, MAP_LOCK_WAIT_MS};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The map entry of a test that depends on the names of the whole checkout, and on its whole content. No changed
/// path is spelled so: [`root_entries`] hands them to the selector when such a change happens.
const ROOT_NAMES: &str = "./";
const ROOT_CONTENT: &str = "**/";

/// The entries of the whole checkout a change reaches: its content by any change, its names by a path added, removed
/// or renamed since the map's commit. Without that commit any change may be either.
pub(super) fn root_entries(request: &ReachRequest<'_>) -> Vec<String> {
    if request.paths.is_empty() {
        return Vec::new();
    }
    let renamed = request.since.is_none_or(|since| {
        let at_commit = text_at_revision(request.root, since);
        request.paths.iter().any(|path| {
            !request.root.join(path).exists() || !matches!(at_commit(path), Ok(Some(_)))
        })
    });
    let mut out = vec![ROOT_CONTENT.to_owned()];
    if renamed {
        out.push(ROOT_NAMES.to_owned());
    }
    out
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
                .filter_map(|d| depmap::normalize_dep(d, artifacts)),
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
            } else if depmap::normalize_dep(&format!("{dir}/"), artifacts).is_some() {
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
}

/// Keeps what the run recorded. A file that ran whole, passed and recorded all of it replaces its entry of the map and
/// answers its input list; any other (a narrowed run, one a guard ended, a record that is not whole) only adds to the
/// entries that exist. A project without a map gets one from the first run that has a whole list.
pub(super) fn keep(
    record_file: &Path,
    said: &Said,
    ran_files: &[String],
    request: &RunRequest<'_>,
) -> Lists {
    let text = std::fs::read_to_string(record_file).unwrap_or_default();
    let records = depmap::parse_records(&text);
    let narrowed = !request.only_tests.is_empty() || !request.rest.is_empty();
    // A red that names no file says nothing of which lists are whole.
    let unattributed = said.status != 0 && said.failed_files.is_empty();
    let whole = !narrowed && matches!(said.status, 0 | 1) && !unattributed;
    let unfinished = unfinished(&text);
    let (partial, passed): (Vec<String>, Vec<String>) = ran_files
        .iter()
        .filter(|f| !said.failed_files.contains(f))
        .cloned()
        .partition(|f| unfinished.contains(f));
    let mut lists = Lists::default();
    for (owner, list) in input_lists(&text, &request.settings.rust_artifacts) {
        if !ran_files.contains(&owner) {
            continue;
        }
        let into = if whole && passed.contains(&owner) {
            &mut lists.complete
        } else {
            &mut lists.partial
        };
        into.insert(owner, list.into_iter().collect());
    }
    if records.is_empty() {
        return lists;
    }
    if unattributed && !narrowed {
        eprintln!("coding test: the run failed without naming a file, so the map only grows");
    }
    let replaced = if whole { &passed[..] } else { &[] };
    let grown = if whole {
        partial
    } else {
        records.iter().map(|r| r.owner.clone()).collect()
    };
    if let Err(error) = write(&records, replaced, &grown, request) {
        eprintln!("coding test: the map was not updated: {error}");
    }
    lists
}

/// Writes `records` into the main checkout's map: replacing the entries of `replaced`, adding to the existing entries
/// of `grown`. A missing map is built from the records of `replaced`.
fn write(
    records: &[Record],
    replaced: &[String],
    grown: &[String],
    request: &RunRequest<'_>,
) -> Result<(), String> {
    let map_path = request.main.join(DEP_MAP_PATH);
    let artifacts = &request.settings.rust_artifacts;
    depmap::with_lock(request.main, MAP_LOCK_WAIT_MS, || {
        if !map_path.exists() {
            let whole: Vec<Record> = records
                .iter()
                .filter(|r| replaced.contains(&r.owner))
                .cloned()
                .collect();
            if whole.is_empty() {
                return Ok(());
            }
            let sha = commit_and_tree(request.root, "HEAD")
                .ok()
                .map(|(sha, _)| sha);
            return depmap::write_atomic(&map_path, &depmap::build(&whole, sha, &now(), artifacts));
        }
        let map = depmap::read(&map_path)?;
        let mut records = records.to_vec();
        let kept: BTreeSet<&String> = grown
            .iter()
            .filter(|owner| map.tests.contains_key(*owner))
            .collect();
        records.extend(kept.iter().map(|owner| Record {
            owner: (*owner).clone(),
            deps: map.tests[*owner].clone(),
        }));
        let owners: Vec<String> = replaced.iter().chain(kept).cloned().collect();
        depmap::write_atomic(
            &map_path,
            &depmap::merge(&map, &records, &owners, &now(), artifacts),
        )
    })
    .and_then(|written| written)
}
