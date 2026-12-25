//! The cargo adapter of test selection: the crates of the project's Rust workspace (from `cargo metadata`), which
//! changed paths are Rust source, and which crates a change rebuilds and whose tests it reaches.
//!
//! What counts as Rust source is derived from the workspace itself: the first path segment of every crate directory
//! is a source prefix, plus the workspace files of [`RUST_SOURCE_FILES`]. A top-level directory that holds no crate is
//! never Rust source.

use super::plan::PlanOutcome;
use super::run::{ChildSpec, RunArgs};
use super::toolchain::{ChildRequest, ReachRequest, Reached, Toolchain};
use crate::settings::{TestSettings, VerifyCheck};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};

/// Workspace files whose change reaches every crate.
pub const RUST_SOURCE_FILES: [&str; 4] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "rust-toolchain",
];

/// A crate's own test, bench and example sources: built only into that crate's test targets, never into an artifact.
const CRATE_TEST_DIRS: [&str; 3] = ["tests/", "benches/", "examples/"];

/// One workspace member: `dir` relative to the workspace root with `/`, `deps` the members it links into its own
/// artifact (normal and build dependencies), `dev_deps` the members only its tests link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    pub name: String,
    pub dir: String,
    pub deps: Vec<String>,
    pub dev_deps: Vec<String>,
}

/// The crate directories a change touches: `source` the crates whose artifact changes, `test_only` the crates
/// touched only under their `tests/`, `benches/` or `examples/` directory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrateDirs {
    pub source: Vec<String>,
    pub test_only: Vec<String>,
}

/// What a change reaches: `artifacts` the crates rebuilt (and every crate linking one of them), `tests` those plus
/// every crate whose own tests link one of them, plus the test-only crates. Both sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Affected {
    pub artifacts: Vec<String>,
    pub tests: Vec<String>,
}

/// The Rust reach of a change: `crates` is `None` for the whole workspace; `why` says how it was decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustReach {
    pub crates: Option<Affected>,
    pub why: String,
}

/// The workspace crates of `root`, from `cargo metadata --format-version 1 --no-deps --offline` run there.
pub fn workspace_crates(root: &Path) -> Result<Vec<Crate>, String> {
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cargo metadata could not start: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(stderr
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("cargo metadata failed")
            .to_owned());
    }
    crates_from_metadata(root, &String::from_utf8_lossy(&output.stdout))
}

/// The crates `cargo metadata` JSON names, with directories relative to `root`.
pub fn crates_from_metadata(root: &Path, json: &str) -> Result<Vec<Crate>, String> {
    let value: Value =
        serde_json::from_str(json).map_err(|e| format!("cargo metadata is not JSON: {e}"))?;
    let packages = value["packages"]
        .as_array()
        .ok_or("cargo metadata names no packages")?;
    let names: BTreeSet<&str> = packages.iter().filter_map(|p| p["name"].as_str()).collect();
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let named = |package: &Value, dev: bool| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for dep in package["dependencies"].as_array().into_iter().flatten() {
            let is_dev = dep["kind"].as_str() == Some("dev");
            let name = dep["name"].as_str().unwrap_or_default();
            if is_dev == dev && names.contains(name) && !out.iter().any(|n| n == name) {
                out.push(name.to_owned());
            }
        }
        out
    };
    packages
        .iter()
        .map(|package| {
            let manifest = Path::new(package["manifest_path"].as_str().unwrap_or_default());
            let dir = manifest.parent().unwrap_or(Path::new(""));
            // The same spelling on both sides: `cargo metadata` reports the directory as it was reached
            // (a short 8.3 name on Windows) while `root` was resolved to its long form.
            let resolved = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
            let dir = resolved.strip_prefix(&root).unwrap_or(dir);
            Ok(Crate {
                name: package["name"]
                    .as_str()
                    .ok_or("a package without a name")?
                    .to_owned(),
                dir: dir
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/"),
                deps: named(package, false),
                dev_deps: named(package, true),
            })
        })
        .collect()
}

/// The distinct first path segments of the crate directories, each with a trailing `/`.
pub fn source_prefixes(crates: &[Crate]) -> Vec<String> {
    let set: BTreeSet<String> = crates
        .iter()
        .filter_map(|c| c.dir.split('/').next().filter(|s| !s.is_empty()))
        .map(|first| format!("{first}/"))
        .collect();
    set.into_iter().collect()
}

/// Whether `path` is Rust source: a workspace file or a path under a source prefix.
pub fn is_rust_source(path: &str, prefixes: &[String]) -> bool {
    RUST_SOURCE_FILES.contains(&path) || prefixes.iter().any(|p| path.starts_with(p.as_str()))
}

/// The crate directories `paths` touch, or `None` for "the whole workspace". A file inside a package directory (the
/// first two segments) but outside any crate belongs to every crate of that package; a path under a package root
/// that `is_other_workspace` names (a Cargo workspace of its own) reaches nothing; any other Rust path no crate owns,
/// and a workspace file, widen to the whole workspace.
pub fn changed_crate_dirs(
    paths: &[String],
    crate_dirs: &[String],
    prefixes: &[String],
    is_other_workspace: &dyn Fn(&str) -> bool,
) -> Option<CrateDirs> {
    let mut source: Vec<String> = Vec::new();
    let mut tests: Vec<String> = Vec::new();
    let add = |set: &mut Vec<String>, dir: &str| {
        if !set.iter().any(|d| d == dir) {
            set.push(dir.to_owned());
        }
    };
    for path in paths {
        if RUST_SOURCE_FILES.contains(&path.as_str()) {
            return None;
        }
        if !is_rust_source(path, prefixes) {
            continue;
        }
        let owner = crate_dirs
            .iter()
            .filter(|dir| path == *dir || path.starts_with(&format!("{dir}/")))
            .max_by_key(|dir| dir.len());
        if let Some(owner) = owner {
            let inside = path.get(owner.len() + 1..).unwrap_or_default();
            if CRATE_TEST_DIRS.iter().any(|d| inside.starts_with(d)) {
                add(&mut tests, owner);
            } else {
                add(&mut source, owner);
            }
            continue;
        }
        let package_root = path.split('/').take(2).collect::<Vec<_>>().join("/");
        let members: Vec<&String> = crate_dirs
            .iter()
            .filter(|dir| dir.starts_with(&format!("{package_root}/")))
            .collect();
        if members.is_empty() && is_other_workspace(&package_root) {
            continue;
        }
        if members.is_empty() {
            return None;
        }
        for dir in members {
            add(&mut source, dir);
        }
    }
    let test_only = tests.into_iter().filter(|d| !source.contains(d)).collect();
    Some(CrateDirs { source, test_only })
}

/// What `paths` reach among `crates`, or `None` for the whole workspace.
pub fn affected_crates(
    paths: &[String],
    crates: &[Crate],
    prefixes: &[String],
    is_other_workspace: &dyn Fn(&str) -> bool,
) -> Option<Affected> {
    let dirs: Vec<String> = crates.iter().map(|c| c.dir.clone()).collect();
    let changed = changed_crate_dirs(paths, &dirs, prefixes, is_other_workspace)?;
    let mut artifacts: BTreeSet<String> = crates
        .iter()
        .filter(|c| changed.source.contains(&c.dir))
        .map(|c| c.name.clone())
        .collect();
    loop {
        let grown: Vec<String> = crates
            .iter()
            .filter(|c| {
                !artifacts.contains(&c.name) && c.deps.iter().any(|d| artifacts.contains(d))
            })
            .map(|c| c.name.clone())
            .collect();
        if grown.is_empty() {
            break;
        }
        artifacts.extend(grown);
    }
    let mut tests = artifacts.clone();
    for c in crates {
        if c.dev_deps.iter().any(|d| artifacts.contains(d)) || changed.test_only.contains(&c.dir) {
            tests.insert(c.name.clone());
        }
    }
    Some(Affected {
        artifacts: artifacts.into_iter().collect(),
        tests: tests.into_iter().collect(),
    })
}

/// The Rust reach of `paths` in the workspace at `root`, `graph` reading its crates. No `Cargo.toml` at `root`: no
/// Rust workspace, and cargo never runs.
pub fn rust_reach(
    paths: &[String],
    root: &Path,
    graph: &dyn Fn(&Path) -> Result<Vec<Crate>, String>,
) -> RustReach {
    let none = |why: &str| RustReach {
        crates: Some(Affected::default()),
        why: why.to_owned(),
    };
    if !root.join("Cargo.toml").is_file() {
        return none("no Rust workspace");
    }
    let crates = match graph(root) {
        Ok(crates) => crates,
        Err(error) => {
            return RustReach {
                crates: None,
                why: format!(
                    "crate graph unreadable ({})",
                    error.lines().next().unwrap_or_default()
                ),
            }
        }
    };
    let prefixes = source_prefixes(&crates);
    if !paths.iter().any(|p| is_rust_source(p, &prefixes)) {
        return none("no Rust source changed");
    }
    let other = |dir: &str| root.join(dir).join("Cargo.lock").exists();
    match affected_crates(paths, &crates, &prefixes, &other) {
        None => RustReach {
            crates: None,
            why: "a workspace manifest or an unowned Rust path changed".to_owned(),
        },
        Some(affected) => RustReach {
            why: format!(
                "{} crate(s) rebuilt, {} with tests to run",
                affected.artifacts.len(),
                affected.tests.len()
            ),
            crates: Some(affected),
        },
    }
}

/// How many tests the `test result:` lines of a `cargo test` run say ran (passed and failed; ignored and filtered
/// out did not); `None` without such a line.
pub fn cargo_tests_ran(stdout: &str) -> Option<u64> {
    let mut total = None;
    for line in stdout.lines() {
        let Some(result) = line.strip_prefix("test result:") else {
            continue;
        };
        let ran: u64 = result
            .split([';', '.'])
            .filter_map(|part| {
                let part = part.trim();
                part.strip_suffix(" passed")
                    .or_else(|| part.strip_suffix(" failed"))
                    .and_then(|n| n.trim().parse::<u64>().ok())
            })
            .sum();
        total = Some(total.unwrap_or(0) + ran);
    }
    total
}

/// The Rust side of the toolchain port: the workspace's crates, the crates a change reaches, `cargo test`.
pub struct RustToolchain;

/// The language id of the Rust adapter.
pub const ID: &str = "rust";

impl Toolchain for RustToolchain {
    fn id(&self) -> &'static str {
        ID
    }

    /// Rust tests are the crates' own; no test file is discovered.
    fn discover_tests(&self, _root: &Path, _settings: &TestSettings) -> Vec<String> {
        Vec::new()
    }

    fn reach(&self, request: &ReachRequest<'_>) -> Reached {
        Reached {
            rust: Some(rust_reach(request.paths, request.root, request.graph)),
            importers: Vec::new(),
        }
    }

    /// Off when the project has no workspace, or the plan reached no crate with tests.
    fn runs(&self, plan: &PlanOutcome, args: &RunArgs, root: &Path) -> bool {
        let none = !plan.full && plan.crates.as_ref().is_some_and(|c| c.tests.is_empty());
        args.only.as_deref().is_none_or(|only| only == ID)
            && root.join("Cargo.toml").is_file()
            && !none
    }

    /// `-p <crate>` for each crate with tests the plan reached, else `--workspace`.
    fn job_args(&self, plan: &PlanOutcome, args: &RunArgs, _root: &Path) -> Vec<String> {
        let mut out: Vec<String> = match (&plan.crates, plan.full || plan.crates.is_none()) {
            (Some(crates), false) => crates
                .tests
                .iter()
                .flat_map(|name| ["-p".to_owned(), name.clone()])
                .collect(),
            _ => vec!["--workspace".to_owned()],
        };
        if !args.only_tests.is_empty() {
            out.extend(["--".to_owned(), "--exact".to_owned()]);
            out.extend(args.only_tests.iter().map(|name| libtest_name(name)));
        }
        out
    }

    /// The ladder CI runs for Rust: check, clippy as CI runs it, build, then the affected tests.
    fn default_checks(&self) -> Vec<VerifyCheck> {
        let step = |name: &str, run: &[&str]| VerifyCheck {
            name: name.to_owned(),
            run: run.iter().map(|w| (*w).to_owned()).collect(),
        };
        vec![
            step(
                "check",
                &["cargo", "check", "--locked", "--workspace", "--all-targets"],
            ),
            step(
                "clippy",
                &[
                    "cargo",
                    "clippy",
                    "--locked",
                    "--workspace",
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings",
                ],
            ),
            step("build", &["cargo", "build", "--locked", "--workspace"]),
            step(
                "tests",
                &["fgos", "coding", "test", "run", "--base", "{base}"],
            ),
        ]
    }

    /// Advisory only: a root with no clippy config and no `[lints]`/`[workspace.lints]` table has no lint baseline.
    fn lint_proposal(&self, root: &Path) -> Option<String> {
        let configured = root.join("clippy.toml").is_file()
            || root.join(".clippy.toml").is_file()
            || std::fs::read_to_string(root.join("Cargo.toml")).is_ok_and(|text| {
                text.lines().map(str::trim_start).any(|l| {
                    ["[lints", "[workspace.lints"]
                        .iter()
                        .any(|t| l.strip_prefix(t).is_some_and(|r| r.starts_with([']', '.'])))
                })
            });
        (!configured).then(|| {
            "this Rust project has no lint baseline; add `[workspace.lints.clippy]` to Cargo.toml or a `clippy.toml` (the default checks run clippy with `-D warnings`)".to_owned()
        })
    }

    /// Every selected test binary runs even after a red one, so one red run names every red binary.
    fn child_spec(&self, request: ChildRequest<'_>) -> ChildSpec {
        ChildSpec {
            program: "cargo".to_owned(),
            args: ["test".to_owned(), "--no-fail-fast".to_owned()]
                .into_iter()
                .chain(request.args)
                .collect(),
            env: request.env,
            cwd: request.root.to_path_buf(),
            scrub: true,
            stdout_copy: None,
            stderr_copy: request.stderr_copy,
            stdout_to_stderr: false,
        }
    }
}

/// The name libtest filters on, out of the name its result line prints.
fn libtest_name(printed: &str) -> String {
    [" - should panic", " - compile fail", " - compile"]
        .iter()
        .find_map(|suffix| printed.strip_suffix(suffix))
        .unwrap_or(printed)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn krate(name: &str, dir: &str, deps: &[&str], dev: &[&str]) -> Crate {
        Crate {
            name: name.into(),
            dir: dir.into(),
            deps: deps.iter().map(|s| s.to_string()).collect(),
            dev_deps: dev.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn graph() -> Vec<Crate> {
        vec![
            krate("git", "packages/git/rust", &[], &[]),
            krate("host", "apps/fgos", &["git"], &[]),
            krate("addon", "packages/node-addon/rust", &["git"], &[]),
            krate("tester", "packages/tester/rust", &[], &["git"]),
            krate("pack", "domains/coding/rust", &["git"], &[]),
        ]
    }

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn never(_: &str) -> bool {
        false
    }

    #[test]
    fn a_crate_change_reaches_linking_artifacts_and_dev_dependent_tests() {
        let crates = graph();
        let prefixes = source_prefixes(&crates);
        let got = affected_crates(
            &paths(&["packages/git/rust/src/lib.rs"]),
            &crates,
            &prefixes,
            &never,
        )
        .unwrap();
        assert_eq!(got.artifacts, ["addon", "git", "host", "pack"]);
        assert_eq!(got.tests, ["addon", "git", "host", "pack", "tester"]);
        let leaf = affected_crates(
            &paths(&["apps/fgos/src/main.rs"]),
            &crates,
            &prefixes,
            &never,
        )
        .unwrap();
        assert_eq!(leaf.artifacts, ["host"]);
        assert_eq!(leaf.tests, ["host"]);
    }

    #[test]
    fn a_change_only_under_tests_benches_examples_is_test_only() {
        let crates = graph();
        let prefixes = source_prefixes(&crates);
        for inside in ["tests/a.rs", "benches/b.rs", "examples/c.rs"] {
            let got = affected_crates(
                &paths(&[&format!("packages/git/rust/{inside}")]),
                &crates,
                &prefixes,
                &never,
            )
            .unwrap();
            assert!(got.artifacts.is_empty(), "{inside}");
            assert_eq!(got.tests, ["git"], "{inside}");
        }
        // A test-only touch of a crate whose source also changed is that crate's source change.
        let both = changed_crate_dirs(
            &paths(&[
                "packages/git/rust/tests/a.rs",
                "packages/git/rust/src/lib.rs",
            ]),
            &graph().iter().map(|c| c.dir.clone()).collect::<Vec<_>>(),
            &prefixes,
            &never,
        )
        .unwrap();
        assert_eq!(both.source, ["packages/git/rust"]);
        assert!(both.test_only.is_empty());
    }

    #[test]
    fn package_root_other_workspace_and_unowned_paths() {
        let crates = graph();
        let prefixes = source_prefixes(&crates);
        // A contract file beside a package's crate belongs to that crate.
        let contract = affected_crates(
            &paths(&["packages/git/contracts/a.json"]),
            &crates,
            &prefixes,
            &never,
        )
        .unwrap();
        assert_eq!(contract.artifacts, ["addon", "git", "host", "pack"]);
        // A package root that is a workspace of its own reaches nothing; unnamed, it widens to everything.
        let other = |dir: &str| dir == "apps/gateway";
        let gateway = affected_crates(
            &paths(&["apps/gateway/src/a.rs"]),
            &crates,
            &prefixes,
            &other,
        );
        assert_eq!(gateway, Some(Affected::default()));
        assert_eq!(
            affected_crates(
                &paths(&["apps/gateway/src/a.rs"]),
                &crates,
                &prefixes,
                &never
            ),
            None
        );
        // A workspace file widens to the whole workspace.
        for file in RUST_SOURCE_FILES {
            assert_eq!(
                affected_crates(&paths(&[file]), &crates, &prefixes, &never),
                None
            );
        }
    }

    #[test]
    fn prefixes_are_the_first_segments_of_crate_dirs_and_a_crateless_dir_is_not_rust() {
        let prefixes = source_prefixes(&graph());
        assert_eq!(prefixes, ["apps/", "domains/", "packages/"]);
        assert!(is_rust_source("domains/coding/pack.yaml", &prefixes));
        assert!(is_rust_source("Cargo.lock", &prefixes));
        assert!(!is_rust_source("components/x/a.rs", &prefixes));
        assert!(!is_rust_source("docs/a.md", &prefixes));
        let reach = rust_reach(
            &paths(&["components/x/a.rs"]),
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../..")
                .as_path(),
            &|_| Ok(graph()),
        );
        assert_eq!(reach.why, "no Rust source changed");
        assert_eq!(reach.crates, Some(Affected::default()));
    }

    #[test]
    fn a_project_without_a_workspace_reaches_no_crate_and_never_reads_the_graph() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-no-ws-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let reach = rust_reach(&paths(&["Cargo.toml"]), &dir, &|_| {
            panic!("the graph was read without a workspace")
        });
        assert_eq!(reach.why, "no Rust workspace");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
