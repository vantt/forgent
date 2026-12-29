//! `verify.reuse`: whether a green check of an earlier evidence file still stands after the tree moved. It weakens a
//! proof, so every doubt runs the check.
//!
//! A check is reused only from the newest run of it that really ran, on an ancestor of this HEAD, under the same
//! moment, check and test policy, machine fingerprint and fgOS release, when that run's merge base is this one or an ancestor of it, when it was green and nothing the check
//! reads changed since. A check reads its `reads` globs, everything when it declares none. The pack's `tests` check
//! asks its selector instead: what the branch selects now was selected then, what changed since selects none of it,
//! and every changed path the selector cannot place is outside the check's `reads`.
//!
//! A verify of the same tree replaces its evidence file, so a reused entry can leave no run to reuse; the check then
//! runs again.

use crate::settings::VerifyCheck;
use crate::test::changes::{collect_range, is_ancestor, Change};
use crate::test::depmap::{self, DepMap};
use crate::test::plan::{plan, select_for, Graph, PlanInput};
use crate::test::select::DEFER_OVER_SECONDS;
use crate::test::toolchain::{self, Toolchain};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The test files and the crates a change selects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selected {
    pub tests: Vec<String>,
    pub crates: Vec<String>,
}

impl Selected {
    pub fn to_json(&self) -> Value {
        json!({"tests": self.tests, "crates": self.crates})
    }

    fn from_json(value: &Value) -> Option<Self> {
        let list = |key: &str| {
            value[key]
                .as_array()?
                .iter()
                .map(|v| v.as_str().map(str::to_owned))
                .collect::<Option<Vec<String>>>()
        };
        Some(Selected {
            tests: list("tests")?,
            crates: list("crates")?,
        })
    }
}

/// What the paths changed since an earlier run reach.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Delta {
    pub selected: Selected,
    /// Changed paths that are no crate's source, no test file and no dependency the map holds.
    pub unplaced: Vec<String>,
}

/// What reuse reads of the project.
pub struct ReusePorts<'a> {
    /// The machine the checks run on: its system and the versions of the project's toolchains.
    pub environment: String,
    /// The fgOS release that runs the checks.
    pub release: String,
    /// What the pack's `tests` check selects from a merge base to the worktree; `None`: the whole suite, or unknown.
    pub branch: &'a dyn Fn(&str) -> Option<Selected>,
    /// What these changes reach; `None`: everything, or unknown.
    pub delta: &'a dyn Fn(&[Change]) -> Option<Delta>,
}

/// The policy an earlier record must share.
pub(crate) struct Policy<'a> {
    pub moment: &'a str,
    pub checks_digest: &'a str,
    pub tests_digest: &'a str,
    pub merge_base: &'a str,
    pub head: &'a str,
}

/// The evidence file whose run of `check` still stands, if any. `tests` marks the pack's `tests` check.
pub(crate) fn standing(
    evidence_dir: &Path,
    root: &Path,
    policy: &Policy<'_>,
    ports: &ReusePorts<'_>,
    check: &VerifyCheck,
    tests: bool,
) -> Option<PathBuf> {
    if !tests && check.reads.is_empty() {
        return None;
    }
    let (path, evidence, entry) = newest_run(evidence_dir, root, policy, ports, &check.name)?;
    if entry["exit"] != 0 {
        return None;
    }
    let from = evidence["head"].as_str()?;
    // A check reads its base too: an earlier run that started later than this one does saw less of the branch.
    if !is_ancestor(root, evidence["mergeBase"].as_str()?, policy.merge_base) {
        return None;
    }
    let changes = collect_range(root, from, policy.head).ok()?;
    let read = |path: &str| reads(&check.reads, path);
    let stands = if tests {
        let then = Selected::from_json(&entry["selection"])?;
        let now = (ports.branch)(policy.merge_base)?;
        let held = |now: &[String], then: &[String]| now.iter().all(|one| then.contains(one));
        let apart = |now: &[String], other: &[String]| now.iter().all(|one| !other.contains(one));
        held(&now.tests, &then.tests)
            && held(&now.crates, &then.crates)
            && (changes.is_empty() || {
                let delta = (ports.delta)(&changes)?;
                apart(&now.tests, &delta.selected.tests)
                    && apart(&now.crates, &delta.selected.crates)
                    && delta.unplaced.iter().all(|path| !read(path))
            })
    } else {
        changes.iter().all(|change| !read(&change.path))
    };
    stands.then_some(path)
}

/// Whether a check that declares `globs` may read `path`: everything when it declares none, and always the project's
/// `.fgos`, which a glob cannot name.
fn reads(globs: &[String], path: &str) -> bool {
    globs.is_empty()
        || path.starts_with(".fgos/")
        || fgos_write_scope::matches(path.as_bytes(), globs).unwrap_or(true)
}

/// The newest record in which `name` really ran under `policy` on an ancestor of this HEAD: its path, the evidence
/// and the check's entry.
fn newest_run(
    evidence_dir: &Path,
    root: &Path,
    policy: &Policy<'_>,
    ports: &ReusePorts<'_>,
    name: &str,
) -> Option<(PathBuf, Value, Value)> {
    let listed = |dir: &Path| {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
    };
    let mut found: Vec<(PathBuf, Value, Value)> = listed(evidence_dir)
        .flat_map(|tree| listed(&tree))
        .filter_map(|path| {
            let evidence: Value =
                serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok()?;
            let same = evidence["moment"] == policy.moment
                && evidence["checksDigest"] == policy.checks_digest
                && evidence["testsDigest"] == policy.tests_digest
                && evidence["environment"] == ports.environment.as_str()
                && evidence["release"] == ports.release.as_str();
            let entry = evidence["checks"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|entry| entry["name"] == name && entry.get("reused").is_none())?
                .clone();
            same.then_some((path, evidence, entry))
        })
        .collect();
    found.sort_by(|a, b| b.1["at"].as_str().cmp(&a.1["at"].as_str()));
    found.into_iter().find(|(_, evidence, _)| {
        evidence["head"]
            .as_str()
            .is_some_and(|head| is_ancestor(root, head, "HEAD"))
    })
}

/// The fingerprint of this machine for a project of `toolchains`; `None` when a version cannot be read. A project
/// with no toolchain has its system alone.
pub fn environment_fingerprint(root: &Path, toolchains: &[Box<dyn Toolchain>]) -> Option<String> {
    let mut out = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    for mut command in toolchains.iter().filter_map(|t| t.version_command()) {
        let output = command
            .current_dir(root)
            .stdin(std::process::Stdio::null())
            .output()
            .ok()
            .filter(|output| output.status.success())?;
        out.push_str(&format!(
            " | {}",
            String::from_utf8(output.stdout).ok()?.trim()
        ));
    }
    Some(out)
}

/// The release that runs: the binary's own file, told apart by path, size and time. `None` when unreadable.
pub fn release_identity() -> Option<String> {
    let exe = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .ok()?;
    let meta = std::fs::metadata(&exe).ok()?;
    let built = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(format!(
        "{} {} {}",
        exe.display(),
        meta.len(),
        built.as_nanos()
    ))
}

/// The pack's selector over one worktree, as the `tests` check's own run reads it.
pub struct Selector<'a> {
    pub root: &'a Path,
    pub main: &'a Path,
    pub all_tests: Vec<String>,
    pub weights: std::collections::BTreeMap<String, f64>,
    pub graph: Graph<'a>,
    pub toolchains: &'a [Box<dyn Toolchain>],
}

impl Selector<'_> {
    /// What a run against `base` runs; `None` for the whole suite or workspace.
    pub fn branch(&self, base: &str) -> Option<Selected> {
        let outcome = plan(&PlanInput {
            root: self.root,
            base,
            defer_over: DEFER_OVER_SECONDS,
            all_tests: self.all_tests.clone(),
            weights: &self.weights,
            map_path: self.main.join(depmap::DEP_MAP_PATH),
            graph: self.graph,
            toolchains: self.toolchains,
            named_paths: None,
        });
        if outcome.full {
            return None;
        }
        Some(Selected {
            tests: outcome.run,
            crates: outcome.crates?.tests,
        })
    }

    /// What `changes` reach, and which of their paths the selector cannot place; `None` when it cannot tell.
    pub fn delta(&self, changes: &[Change]) -> Option<Delta> {
        let map = depmap::read(&self.main.join(depmap::DEP_MAP_PATH)).ok()?;
        let reach = select_for(
            self.root,
            &map,
            changes,
            &self.all_tests,
            self.graph,
            self.toolchains,
        );
        let prefixes = if self.root.join("Cargo.toml").is_file() {
            crate::test::cargo::source_prefixes(&(self.graph)(self.root).ok()?)
        } else {
            Vec::new()
        };
        let unplaced = reach
            .paths
            .iter()
            .filter(|path| !self.placed(&map, &prefixes, path))
            .cloned()
            .collect();
        Some(Delta {
            selected: Selected {
                tests: reach.selection.selected,
                crates: reach.crates?.tests,
            },
            unplaced,
        })
    }

    fn placed(&self, map: &DepMap, prefixes: &[String], path: &str) -> bool {
        let rust = !prefixes.is_empty() && crate::test::cargo::is_rust_source(path, prefixes);
        let known: BTreeSet<&str> = self.all_tests.iter().map(String::as_str).collect();
        rust || known.contains(path)
            || map.tests.contains_key(path)
            || map.tests.values().flatten().any(|dep| {
                if dep.ends_with('/') {
                    path.starts_with(dep.as_str())
                } else {
                    dep == path
                }
            })
    }
}

/// The adapters of a project and its test files.
pub type ProjectTests = (Vec<Box<dyn Toolchain>>, Vec<String>);

/// The adapters of the project at `root`, and its test files.
pub fn project_tests(
    root: &Path,
    settings: &crate::settings::TestSettings,
) -> Result<ProjectTests, String> {
    let toolchains = toolchain::toolchains(&toolchain::project_languages(root)?);
    let tests = toolchain::discover_tests(&toolchains, root, settings);
    Ok((toolchains, tests))
}
