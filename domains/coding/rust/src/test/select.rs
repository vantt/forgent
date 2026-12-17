//! The selection rules: which test files a set of changes affects and why, which heavy ones are deferred to the full
//! run, what an old map's selection would have skipped (the audit), and what the recorded runs say.
//!
//! Nothing is dropped silently: a test the map has never seen is always selected, a changed test file is always
//! selected, and the reasons are the texts the Node selector printed.

use super::changes::Change;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

/// A test selected only through a dependency whose recorded cost is at least this many CPU seconds is left to the
/// full run on main.
pub const DEFER_OVER_SECONDS: f64 = 20.0;

/// What a change selects: the tests in discovery order, each one's reason, the ones selected only because the map
/// has never seen them, and how many were left out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    pub selected: Vec<String>,
    pub reasons: BTreeMap<String, String>,
    pub unmapped: Vec<String>,
    pub untouched: usize,
}

/// Selects the tests `changes` affect. `rust_crates`: the packages the change rebuilds, `None` for the whole
/// workspace.
pub fn select_affected(
    map_tests: &BTreeMap<String, Vec<String>>,
    changes: &[Change],
    all_tests: &[String],
    rust_crates: Option<&[String]>,
) -> Selection {
    let mut paths: Vec<&str> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for change in changes {
        if seen.insert(change.path.as_str()) {
            paths.push(change.path.as_str());
        }
    }
    // A file the importer closure added changed only through a module it imports: a dependency, not its own edit.
    let edited: HashSet<&str> = changes
        .iter()
        .filter(|c| c.source != "importer")
        .map(|c| c.path.as_str())
        .collect();
    let mut out = Selection::default();
    for test in all_tests {
        let reason = if !map_tests.contains_key(test) {
            out.unmapped.push(test.clone());
            Some("not in the dependency map".to_owned())
        } else if edited.contains(test.as_str()) {
            Some("the test file itself changed".to_owned())
        } else if seen.contains(test.as_str()) {
            Some("imports a changed module".to_owned())
        } else {
            map_tests[test].iter().find_map(|dep| {
                if let Some(package) = dep.strip_prefix("rust:") {
                    let hit = match rust_crates {
                        None => true,
                        Some(crates) if package == "workspace" => !crates.is_empty(),
                        Some(crates) => crates.iter().any(|c| c == package),
                    };
                    return hit.then(|| format!("uses {dep}, which a Rust change rebuilds"));
                }
                let hit = if dep.ends_with('/') {
                    paths.iter().find(|p| p.starts_with(dep.as_str()))
                } else {
                    paths.iter().find(|p| **p == dep.as_str())
                };
                hit.map(|p| format!("reads {dep}, changed: {p}"))
            })
        };
        if let Some(reason) = reason {
            out.selected.push(test.clone());
            out.reasons.insert(test.clone(), reason);
        }
    }
    out.untouched = all_tests.len() - out.selected.len();
    out
}

/// Splits a selection into the tests run now and the heavy ones left to the full run. A test is deferred only when it
/// is selected through a dependency and its recorded cost is at least `defer_over` seconds; a changed or unseen test
/// always runs; `defer_over <= 0` defers nothing.
pub fn defer_heavy(
    selected: &[String],
    reasons: &BTreeMap<String, String>,
    weights: &BTreeMap<String, f64>,
    defer_over: f64,
) -> (Vec<String>, Vec<String>) {
    if defer_over.is_nan() || defer_over <= 0.0 {
        return (selected.to_vec(), Vec::new());
    }
    let must_run = |test: &String| {
        reasons.get(test).is_some_and(|r| {
            r.starts_with("the test file itself changed")
                || r.starts_with("not in the dependency map")
        })
    };
    selected
        .iter()
        .cloned()
        .partition(|test| must_run(test) || weights.get(test).copied().unwrap_or(0.0) < defer_over)
}

/// What an old map's selection would have skipped: `selected` what it selects (nothing deferred), `misses` failing
/// tests outside it, `drift` tests whose new dependencies reach a changed path although the old map did not select
/// them, each with the reason the new map gives.
#[derive(Debug, Clone, PartialEq)]
pub struct AuditSelection {
    pub selected: Vec<String>,
    pub misses: Vec<String>,
    pub drift: Vec<(String, String)>,
}

pub fn audit_selection(
    old: &BTreeMap<String, Vec<String>>,
    new: &BTreeMap<String, Vec<String>>,
    changes: &[Change],
    all_tests: &[String],
    rust_crates: Option<&[String]>,
    failed: &[String],
) -> AuditSelection {
    let before = select_affected(old, changes, all_tests, rust_crates);
    let chosen: HashSet<&String> = before.selected.iter().collect();
    let after = select_affected(new, changes, all_tests, rust_crates);
    AuditSelection {
        misses: failed
            .iter()
            .filter(|t| !chosen.contains(t))
            .cloned()
            .collect(),
        drift: after
            .selected
            .iter()
            .filter(|t| !chosen.contains(t) && new.contains_key(*t))
            .map(|t| (t.clone(), after.reasons[t].clone()))
            .collect(),
        selected: before.selected,
    }
}

/// `sorted[min(len - 1, ceil(q * len) - 1)]`, none for an empty list.
fn quantile(sorted: &[f64], q: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let at = ((q * sorted.len() as f64).ceil() as usize).saturating_sub(1);
    Some(sorted[at.min(sorted.len() - 1)])
}

fn round(n: Option<f64>, digits: i32) -> Value {
    match n {
        None => Value::Null,
        Some(n) => {
            let scale = 10f64.powi(digits);
            json!((n * scale).round() / scale)
        }
    }
}

/// Every `/…` run of a full run's reason replaced by `<path>`, then the text before the first `:`.
fn reason_kind(why: &str) -> String {
    let mut out = String::new();
    let mut chars = why.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '/'
            && chars
                .peek()
                .is_some_and(|n| !n.is_whitespace() && *n != ':')
        {
            while chars
                .peek()
                .is_some_and(|n| !n.is_whitespace() && *n != ':')
            {
                chars.next();
            }
            out.push_str("<path>");
        } else {
            out.push(c);
        }
    }
    out.split(':').next().unwrap_or_default().to_owned()
}

/// What the run metrics lines say: runs, the share run full and why, wall median and p90, the median selected share
/// and the deferred files in total.
pub fn summarize_runs(entries: &[Value]) -> Value {
    let full: Vec<&Value> = entries.iter().filter(|e| e["mode"] == "full").collect();
    let mut kinds: Vec<(String, usize)> = Vec::new();
    for entry in &full {
        let kind = reason_kind(entry["why"].as_str().unwrap_or("unknown"));
        match kinds.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, count)) => *count += 1,
            None => kinds.push((kind, 1)),
        }
    }
    kinds.sort_by_key(|kind| std::cmp::Reverse(kind.1));
    let seconds = |v: &Value| v.as_f64().unwrap_or(0.0);
    let mut walls: Vec<f64> = entries
        .iter()
        .map(|e| seconds(&e["nodeSeconds"]) + seconds(&e["cargoSeconds"]))
        .collect();
    walls.sort_by(f64::total_cmp);
    let mut shares: Vec<f64> = entries
        .iter()
        .filter(|e| e["mode"] == "selected" && e["counts"]["all"].as_f64().unwrap_or(0.0) > 0.0)
        .map(|e| seconds(&e["counts"]["selected"]) / seconds(&e["counts"]["all"]))
        .collect();
    shares.sort_by(f64::total_cmp);
    json!({
        "runs": entries.len(),
        "fullShare": if entries.is_empty() { Value::Null } else { round(Some(full.len() as f64 / entries.len() as f64), 3) },
        "fullReasons": kinds.iter().map(|(why, count)| json!({"why": why, "count": count})).collect::<Vec<_>>(),
        "wallMedian": round(quantile(&walls, 0.5), 1),
        "wallP90": round(quantile(&walls, 0.9), 1),
        "selectedShareMedian": round(quantile(&shares, 0.5), 3),
        "deferredTotal": entries.iter().map(|e| e["counts"]["deferred"].as_u64().unwrap_or(0)).sum::<u64>(),
    })
}

/// The lines of a JSONL file that parse; a torn line is skipped, an absent file has none.
pub fn read_json_lines(path: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(entries: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        entries
            .iter()
            .map(|(t, deps)| (t.to_string(), deps.iter().map(|d| d.to_string()).collect()))
            .collect()
    }

    fn changes(paths: &[&str]) -> Vec<Change> {
        paths
            .iter()
            .map(|p| Change::new(p, "M", "committed"))
            .collect()
    }

    fn tests(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_change_selects_exactly_the_tests_whose_dependencies_it_touches_and_says_why() {
        let m = map(&[
            ("t/a", &["t/a", "scripts/x.mjs"]),
            ("t/b", &["t/b", "docs/"]),
            ("t/c", &["t/c", "scripts/y.mjs"]),
        ]);
        let all = tests(&["t/a", "t/b", "t/c"]);
        let got = select_affected(
            &m,
            &changes(&["scripts/x.mjs", "docs/a/b.md"]),
            &all,
            Some(&[]),
        );
        assert_eq!(got.selected, ["t/a", "t/b"]);
        assert_eq!(
            got.reasons["t/a"],
            "reads scripts/x.mjs, changed: scripts/x.mjs"
        );
        assert_eq!(got.reasons["t/b"], "reads docs/, changed: docs/a/b.md");
        assert_eq!(got.untouched, 1);
        assert!(got.unmapped.is_empty());
    }

    #[test]
    fn a_changed_or_unmapped_test_is_always_selected() {
        let m = map(&[("t/a", &["t/a"]), ("t/b", &["t/b"])]);
        let all = tests(&["t/a", "t/b", "t/new"]);
        let mut list = changes(&["t/a"]);
        list.push(Change::new("t/b", "M", "importer"));
        let got = select_affected(&m, &list, &all, Some(&[]));
        assert_eq!(got.reasons["t/a"], "the test file itself changed");
        assert_eq!(got.reasons["t/b"], "imports a changed module");
        assert_eq!(got.reasons["t/new"], "not in the dependency map");
        assert_eq!(got.unmapped, ["t/new"]);
    }

    #[test]
    fn a_rust_change_selects_only_tests_using_a_reached_artifact() {
        let m = map(&[
            ("t/a", &["t/a", "rust:fgos"]),
            ("t/b", &["t/b", "rust:fgctl"]),
            ("t/w", &["t/w", "rust:workspace"]),
        ]);
        let all = tests(&["t/a", "t/b", "t/w"]);
        let reached = tests(&["fgos"]);
        let got = select_affected(&m, &changes(&["apps/fgos/src/a.rs"]), &all, Some(&reached));
        assert_eq!(got.selected, ["t/a", "t/w"]);
        assert_eq!(
            got.reasons["t/a"],
            "uses rust:fgos, which a Rust change rebuilds"
        );
        let none = select_affected(&m, &changes(&["docs/a.md"]), &all, Some(&[]));
        assert!(none.selected.is_empty());
        let whole = select_affected(&m, &changes(&["Cargo.lock"]), &all, None);
        assert_eq!(whole.selected, ["t/a", "t/b", "t/w"]);
    }

    #[test]
    fn a_heavy_dependency_selected_test_is_deferred_and_a_changed_or_unseen_one_runs() {
        let selected = tests(&["t/heavy", "t/changed", "t/new", "t/light"]);
        let reasons: BTreeMap<String, String> = [
            ("t/heavy", "reads x, changed: x"),
            ("t/changed", "the test file itself changed"),
            ("t/new", "not in the dependency map"),
            ("t/light", "reads x, changed: x"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect();
        let weights: BTreeMap<String, f64> = [
            ("t/heavy", 25.0),
            ("t/changed", 99.0),
            ("t/new", 99.0),
            ("t/light", 3.0),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b))
        .collect();
        let (run, deferred) = defer_heavy(&selected, &reasons, &weights, DEFER_OVER_SECONDS);
        assert_eq!(run, ["t/changed", "t/new", "t/light"]);
        assert_eq!(deferred, ["t/heavy"]);
        let (run, deferred) = defer_heavy(&selected, &reasons, &weights, 0.0);
        assert_eq!(run, selected);
        assert!(deferred.is_empty());
    }

    #[test]
    fn the_audit_counts_misses_and_drift() {
        let old = map(&[("t/a", &["t/a", "x"]), ("t/b", &["t/b"])]);
        let new = map(&[("t/a", &["t/a", "x"]), ("t/b", &["t/b", "x"])]);
        let all = tests(&["t/a", "t/b", "t/c"]);
        let got = audit_selection(
            &old,
            &new,
            &changes(&["x"]),
            &all,
            Some(&[]),
            &tests(&["t/b"]),
        );
        assert_eq!(got.selected, ["t/a", "t/c"]);
        assert_eq!(got.misses, ["t/b"]);
        assert_eq!(
            got.drift,
            [("t/b".to_owned(), "reads x, changed: x".to_owned())]
        );
    }

    #[test]
    fn run_metrics_are_summarised() {
        let entries = vec![
            json!({"mode": "full", "why": "no readable dependency map at /a/b.json: ENOENT", "nodeSeconds": 10, "cargoSeconds": 5, "counts": {"all": 10, "selected": 10, "deferred": 0}}),
            json!({"mode": "selected", "nodeSeconds": 2, "cargoSeconds": null, "counts": {"all": 10, "selected": 2, "deferred": 3}}),
            json!({"mode": "selected", "nodeSeconds": 4, "counts": {"all": 10, "selected": 5, "deferred": 1}}),
        ];
        let s = summarize_runs(&entries);
        assert_eq!(s["runs"], 3);
        assert_eq!(s["fullShare"].as_f64(), Some(0.333));
        assert_eq!(
            s["fullReasons"],
            json!([{"why": "no readable dependency map at <path>", "count": 1}])
        );
        assert_eq!(s["wallMedian"].as_f64(), Some(4.0));
        assert_eq!(s["wallP90"].as_f64(), Some(15.0));
        assert_eq!(s["selectedShareMedian"].as_f64(), Some(0.2));
        assert_eq!(s["deferredTotal"], 4);
        assert_eq!(summarize_runs(&[])["fullShare"], Value::Null);
    }
}
