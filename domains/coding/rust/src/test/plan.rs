//! `fgos coding test plan`: what a change selects and why. A base that does not resolve, no change at all (the trunk
//! tip itself, which a release check runs) or a missing map runs the whole suite and workspace: an unexplained
//! change is never a smaller run; a run that compares a branch's failing tests in a tree without the change selects by
//! the paths that change names. Also the audit `refresh` writes: what the old map's selection would have skipped.

use super::adapters::rust::{is_rust_source, source_prefixes};
use super::changes::{collect_changed, collect_range, Change};
use super::depmap::{self, DepMap};
use super::select::{audit_selection, defer_heavy, select_affected, DEFER_OVER_SECONDS};
use super::toolchain::{self, Affected, Crate, ReachRequest, Toolchain};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The crate graph reader: `cargo metadata` in production.
pub type Graph<'a> = &'a dyn Fn(&Path) -> Result<Vec<Crate>, String>;

/// What a plan reads.
pub struct PlanInput<'a> {
    /// The checkout the change is in.
    pub root: &'a Path,
    pub base: &'a str,
    pub defer_over: f64,
    /// Every test file of the checkout (the adapters' discovery).
    pub all_tests: Vec<String>,
    pub weights: &'a BTreeMap<String, f64>,
    /// The main checkout's dependency map.
    pub map_path: PathBuf,
    pub graph: Graph<'a>,
    /// The adapters of the project's languages.
    pub toolchains: &'a [Box<dyn Toolchain>],
    /// The paths of the change whose failing tests this run compares, when the caller names them: they select the
    /// tests where the checkout itself does not differ from the base.
    pub named_paths: Option<Vec<String>>,
}

/// A plan: the whole suite with its reason, or the selection.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanOutcome {
    pub full: bool,
    pub why: Option<String>,
    pub all_tests: Vec<String>,
    pub paths: Vec<String>,
    pub map_sha: Option<String>,
    pub refreshed_entries: usize,
    pub selected: Vec<String>,
    pub reasons: BTreeMap<String, String>,
    pub unmapped: Vec<String>,
    pub untouched: usize,
    pub run: Vec<String>,
    pub deferred: Vec<String>,
    /// `None`: the whole workspace.
    pub crates: Option<Affected>,
    pub rust_why: String,
}

impl PlanOutcome {
    fn full(why: String, all_tests: Vec<String>) -> Self {
        PlanOutcome {
            full: true,
            why: Some(why),
            all_tests,
            paths: Vec::new(),
            map_sha: None,
            refreshed_entries: 0,
            selected: Vec::new(),
            reasons: BTreeMap::new(),
            unmapped: Vec::new(),
            untouched: 0,
            run: Vec::new(),
            deferred: Vec::new(),
            crates: None,
            rust_why: String::new(),
        }
    }

    /// The JSON the Node selector printed for `plan --json`.
    pub fn to_json(&self) -> Value {
        if self.full {
            return json!({"full": true, "why": self.why, "allTests": self.all_tests});
        }
        let reasons: serde_json::Map<String, Value> = self
            .selected
            .iter()
            .map(|t| (t.clone(), json!(self.reasons[t])))
            .collect();
        json!({
            "full": false,
            "allTests": self.all_tests,
            "paths": self.paths,
            "mapSha": self.map_sha,
            "refreshedEntries": self.refreshed_entries,
            "selected": self.selected,
            "reasons": reasons,
            "unmapped": self.unmapped,
            "untouched": self.untouched,
            "run": self.run,
            "deferred": self.deferred,
            "crates": self.crates,
            "rustWhy": self.rust_why,
        })
    }
}

/// What `changes` select against `map`: the crates reached, the importers of changed JavaScript added (through edges
/// new since the map's commit), then the selection.
pub struct Reach {
    pub paths: Vec<String>,
    pub crates: Option<Affected>,
    pub rust_why: String,
    pub changes: Vec<Change>,
    pub selection: super::select::Selection,
}

pub fn select_for(
    root: &Path,
    map: &DepMap,
    changes: &[Change],
    all_tests: &[String],
    graph: Graph<'_>,
    toolchains: &[Box<dyn Toolchain>],
) -> Reach {
    let mut seen = std::collections::HashSet::new();
    let paths: Vec<String> = changes
        .iter()
        .filter(|c| seen.insert(c.path.clone()))
        .map(|c| c.path.clone())
        .collect();
    let (reach, importers) = toolchain::reach(
        toolchains,
        &ReachRequest {
            paths: &paths,
            root,
            map_sha: map.sha.as_deref(),
            graph,
        },
    );
    let mut with_reached = changes.to_vec();
    with_reached.extend(
        importers
            .iter()
            .map(|path| Change::new(path, "M", "importer")),
    );
    let rust_crates = reach.crates.as_ref().map(|c| c.artifacts.clone());
    let selection = select_affected(&map.tests, &with_reached, all_tests, rust_crates.as_deref());
    Reach {
        paths,
        crates: reach.crates,
        rust_why: reach.why,
        changes: with_reached,
        selection,
    }
}

/// Whether `path` can select anything in this tree. A file below a directory the checkout does not have (its first two
/// segments) belongs to something only the other side of the comparison has, such as a new crate.
fn in_this_tree(root: &Path, path: &str) -> bool {
    let mut parts = path.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(first), Some(second), Some(_)) => root.join(first).join(second).is_dir(),
        _ => true,
    }
}

/// A dropped path that the change's own side could give to no crate: under a crate prefix, with no `Cargo.toml` of the
/// change in its package (its first two segments). There it widens to the whole workspace, so dropping it here would
/// run less than was run there.
fn widens_where_dropped(input: &PlanInput<'_>, named: &[String]) -> Option<String> {
    if !input.root.join("Cargo.toml").is_file() {
        return None;
    }
    // An unreadable graph already reads as the whole workspace.
    let prefixes = source_prefixes(&(input.graph)(input.root).ok()?);
    let has_manifest = |path: &str| {
        let package: Vec<&str> = path.split('/').take(2).collect();
        let package = format!("{}/", package.join("/"));
        named
            .iter()
            .any(|n| n.starts_with(&package) && n.ends_with("/Cargo.toml"))
    };
    named
        .iter()
        .find(|path| {
            !in_this_tree(input.root, path)
                && is_rust_source(path, &prefixes)
                && !has_manifest(path)
        })
        .cloned()
}

/// The plan of the change in `input.root` against `input.base`.
pub fn plan(input: &PlanInput<'_>) -> PlanOutcome {
    let all_tests = input.all_tests.clone();
    let mut changes = match collect_changed(input.root, input.base) {
        Ok(collected) => collected.changes,
        Err(why) => return PlanOutcome::full(why, all_tests),
    };
    let named = input.named_paths.as_deref().unwrap_or_default();
    if changes.is_empty() && !named.is_empty() {
        if let Some(path) = widens_where_dropped(input, named) {
            return PlanOutcome::full(
                format!("{path} is in no crate and not in this tree, so the whole suite"),
                all_tests,
            );
        }
        changes = named
            .iter()
            .filter(|path| in_this_tree(input.root, path))
            .map(|path| Change::new(path, "M", "named"))
            .collect();
    } else if changes.is_empty() {
        return PlanOutcome::full(
            format!(
                "no change against {}: the trunk tip itself, so the whole suite",
                input.base
            ),
            all_tests,
        );
    }
    let map = match depmap::read(&input.map_path) {
        Ok(map) => map,
        Err(why) => return PlanOutcome::full(why, all_tests),
    };
    let reach = select_for(
        input.root,
        &map,
        &changes,
        &all_tests,
        input.graph,
        input.toolchains,
    );
    let selection = reach.selection;
    let (run, deferred) = defer_heavy(
        &selection.selected,
        &selection.reasons,
        input.weights,
        input.defer_over,
    );
    PlanOutcome {
        full: false,
        why: None,
        all_tests,
        paths: reach.paths,
        map_sha: map.sha.clone(),
        refreshed_entries: map.refreshed_entries(),
        selected: selection.selected,
        reasons: selection.reasons,
        unmapped: selection.unmapped,
        untouched: selection.untouched,
        run,
        deferred,
        crates: reach.crates,
        rust_why: reach.rust_why,
    }
}

/// The plan as text, line for line what the Node selector printed.
pub fn render_text(plan: &PlanOutcome) -> String {
    if plan.full {
        return format!("full run: {}\n", plan.why.as_deref().unwrap_or_default());
    }
    let mut out = format!(
        "changed paths: {}; map built at {}{}\n",
        plan.paths.len(),
        plan.map_sha.as_deref().unwrap_or("unknown commit"),
        if plan.refreshed_entries > 0 {
            format!(", {} entries refreshed since", plan.refreshed_entries)
        } else {
            String::new()
        }
    );
    out.push_str(&format!(
        "node tests: {} of {} selected ({} only because the map has not seen them); {} run now, {} heavy deferred to the full run\n",
        plan.selected.len(),
        plan.all_tests.len(),
        plan.unmapped.len(),
        plan.run.len(),
        plan.deferred.len()
    ));
    if !plan.deferred.is_empty() {
        out.push_str(&format!(
            "  deferred (each costs at least {DEFER_OVER_SECONDS} s of CPU in the suite baseline): {}\n",
            plan.deferred.join(", ")
        ));
    }
    for test in plan.selected.iter().take(40) {
        out.push_str(&format!("  {test}  <- {}\n", plan.reasons[test]));
    }
    if plan.selected.len() > 40 {
        out.push_str(&format!("  ... and {} more\n", plan.selected.len() - 40));
    }
    let rust = match &plan.crates {
        None => "whole workspace".to_owned(),
        Some(c) if c.tests.is_empty() => "none".to_owned(),
        Some(c) => format!("cargo test -p {}", c.tests.join(" -p ")),
    };
    out.push_str(&format!("rust: {rust} ({})\n", plan.rust_why));
    out
}

/// The checkout an audit reads: its root, the crate-graph reader and the adapters of its languages.
pub struct Checkout<'a> {
    pub root: &'a Path,
    pub graph: Graph<'a>,
    pub toolchains: &'a [Box<dyn Toolchain>],
}

/// The audit line of a refresh: how many failures the OLD map's selection (importers and Rust crates included,
/// nothing deferred) would have skipped between its commit and `to`, and which files' new dependencies drifted onto
/// a changed path. Never fails: a skipped audit says why.
pub fn audit(
    old: Option<&DepMap>,
    new: &DepMap,
    to: &str,
    failed: &[String],
    all_tests: &[String],
    checkout: &Checkout<'_>,
) -> Value {
    let mut line = json!({
        "at": fgos_host_runtime::civil_time::format_system_time_utc(std::time::SystemTime::now()),
        "from": old.and_then(|m| m.sha.clone()),
        "to": to,
        "failing": failed.len(),
    });
    let skipped = |mut line: Value, why: String| {
        line["skipped"] = json!(why);
        line
    };
    let Some(old) = old else {
        return skipped(line, "no previous map".to_owned());
    };
    let Some(from) = &old.sha else {
        return skipped(line, "the previous map names no commit".to_owned());
    };
    let changes = match collect_range(checkout.root, from, to) {
        Ok(changes) => changes,
        Err(why) => return skipped(line, why),
    };
    let reach = select_for(
        checkout.root,
        old,
        &changes,
        all_tests,
        checkout.graph,
        checkout.toolchains,
    );
    let rust_crates = reach.crates.as_ref().map(|c| c.artifacts.clone());
    let result = audit_selection(
        &old.tests,
        &new.tests,
        &reach.changes,
        all_tests,
        rust_crates.as_deref(),
        failed,
    );
    line["changedPaths"] = json!(reach.paths.len());
    line["selected"] = json!(result.selected.len());
    line["misses"] = json!(result.misses);
    line["drift"] = json!(result
        .drift
        .iter()
        .map(|(test, via)| json!({"test": test, "via": via}))
        .collect::<Vec<_>>());
    line["refreshedEntries"] = json!(old.refreshed_entries());
    line
}

/// The audit line as text, as the Node selector printed it.
pub fn render_audit(line: &Value) -> String {
    if let Some(why) = line["skipped"].as_str() {
        return format!("coding test audit: skipped ({why})\n");
    }
    let names = |list: Vec<String>| {
        if list.is_empty() {
            String::new()
        } else {
            format!(
                ": {}{}",
                list.iter().take(10).cloned().collect::<Vec<_>>().join(", "),
                if list.len() > 10 { ", ..." } else { "" }
            )
        }
    };
    let short = |v: &Value| {
        v.as_str()
            .unwrap_or_default()
            .chars()
            .take(10)
            .collect::<String>()
    };
    let misses: Vec<String> = line["misses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let drift: Vec<String> = line["drift"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| {
            format!(
                "{} ({})",
                d["test"].as_str().unwrap_or_default(),
                d["via"].as_str().unwrap_or_default()
            )
        })
        .collect();
    format!(
        "coding test audit: map at {} to {}: {} changed paths, {} tests selected, {} failed\n\
         coding test audit: {} failing files the old map would have skipped{}\n\
         coding test audit: {} files whose dependencies drifted onto a changed path{}\n",
        short(&line["from"]),
        short(&line["to"]),
        line["changedPaths"],
        line["selected"],
        line["failing"],
        misses.len(),
        names(misses.clone()),
        drift.len(),
        names(drift.clone()),
    )
}
