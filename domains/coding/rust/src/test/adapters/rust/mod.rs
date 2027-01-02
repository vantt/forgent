//! The cargo adapter of test selection: the crates of the project's Rust workspace (from `cargo metadata`), which
//! changed paths are Rust source, and which crates a change rebuilds and whose tests it reaches.
//!
//! What counts as Rust source is derived from the workspace itself: the first path segment of every crate directory
//! is a source prefix, plus the workspace files of [`RUST_SOURCE_FILES`]. A top-level directory that holds no crate is
//! never Rust source. With a crate at the workspace root every path is.

mod inputs;
mod libtest;
mod lock;
pub(crate) mod run;
mod trace;

pub(crate) use run::compile_cache;
pub use run::{compile_cache_with, sccache_version};
pub use trace::strace_usable;

use crate::settings::TestSettings;
pub use crate::test::adapter::AffectedUnits as Affected;
pub use crate::test::adapter::CompileCache;
use crate::test::adapter::{
    Adapter, Choice, Inputs, Reach, ReachRequest, RunIdentity, RunOutcome, RunRequest, Unit,
    UnitRecord,
};
use crate::test::changes::text_at_revision;
use crate::test::fingerprint::DIGEST_ONLY;
use crate::test::outcome::TestResult;
use crate::test::run::{ChildSpec, Refusal};
use serde_json::Value;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

/// Workspace files whose change reaches every crate.
pub(crate) const RUST_SOURCE_FILES: [&str; 4] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "rust-toolchain",
];

/// The one workspace file a change is compared inside of.
const LOCK_FILE: &str = "Cargo.lock";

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
    /// The crate has a library, so it can hold doctests.
    pub lib: bool,
    /// The ids of the test binaries a build of the crate's tests makes.
    pub binaries: Vec<String>,
}

/// The crate directories a change touches: `source` the crates whose artifact changes, `test_only` the crates
/// touched only under their `tests/`, `benches/` or `examples/` directory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CrateDirs {
    pub source: Vec<String>,
    pub test_only: Vec<String>,
    /// A path under a directory of crates that belongs to none of them.
    pub stray: bool,
}

/// The Rust reach of a change: `crates` is `None` for the whole workspace; `why` says how it was decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustReach {
    pub crates: Option<Affected>,
    pub why: String,
    /// `crates` leaves out crates that only a list that holds shows are not affected: a path of no crate. Without one
    /// the whole workspace is reached.
    pub whole_without_lists: bool,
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

/// The features of `package` that a build of the workspace may turn on: its default ones, those a member asks of it,
/// and whatever these name.
fn enabled_features<'a>(package: &'a Value, packages: &'a [Value]) -> BTreeSet<&'a str> {
    let name = package["name"].as_str().unwrap_or_default();
    let words = |value: &'a Value| {
        value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
    };
    let mut waiting = vec!["default"];
    for other in packages {
        for dep in other["dependencies"].as_array().into_iter().flatten() {
            if dep["name"] == name {
                waiting.extend(words(&dep["features"]));
            }
        }
        for asked in other["features"].as_object().into_iter().flatten() {
            waiting.extend(
                words(asked.1)
                    .filter_map(|f| f.split_once('/'))
                    .filter(|(of, _)| of.trim_end_matches('?') == name)
                    .map(|(_, feature)| feature),
            );
        }
    }
    let mut on = BTreeSet::new();
    while let Some(feature) = waiting.pop() {
        if on.insert(feature) {
            waiting.extend(words(&package["features"][feature]));
        }
    }
    on
}

/// The crates `cargo metadata` JSON names, with directories relative to `root`.
pub(crate) fn crates_from_metadata(root: &Path, json: &str) -> Result<Vec<Crate>, String> {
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
            let features_on = enabled_features(package, packages);
            let manifest = Path::new(package["manifest_path"].as_str().unwrap_or_default());
            let dir = manifest.parent().unwrap_or(Path::new(""));
            // The same spelling on both sides: `cargo metadata` reports the directory as it was reached
            // (a short 8.3 name on Windows) while `root` was resolved to its long form.
            let resolved = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
            let dir = resolved.strip_prefix(&root).unwrap_or(dir);
            let name = package["name"].as_str().unwrap_or_default();
            Ok(Crate {
                binaries: package["targets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|t| {
                        t["test"] == true
                            && t["required-features"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(Value::as_str)
                                .all(|feature| features_on.contains(feature))
                    })
                    .filter_map(|t| {
                        let target = t["name"].as_str()?;
                        Some(match t["kind"][0].as_str()? {
                            "test" => format!("{name}::{target}"),
                            kind @ ("bin" | "example" | "bench") => {
                                format!("{name}::{kind}/{target}")
                            }
                            "custom-build" => return None,
                            _ => name.to_owned(),
                        })
                    })
                    .collect(),
                name: package["name"]
                    .as_str()
                    .ok_or("a package without a name")?
                    .to_owned(),
                dir: dir
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/"),
                lib: package["targets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .flat_map(|t| t["kind"].as_array().into_iter().flatten())
                    .filter_map(Value::as_str)
                    .any(|kind| kind.ends_with("lib") || kind == "proc-macro"),
                deps: named(package, false),
                dev_deps: named(package, true),
            })
        })
        .collect()
}

/// The distinct first path segments of the crate directories, each with a trailing `/`; the empty prefix, which every
/// path has, for a crate at the workspace root.
pub(crate) fn source_prefixes(crates: &[Crate]) -> Vec<String> {
    let set: BTreeSet<String> = crates
        .iter()
        .map(|c| match c.dir.split('/').next().unwrap_or_default() {
            "" => String::new(),
            first => format!("{first}/"),
        })
        .collect();
    set.into_iter().collect()
}

/// Whether `path` is Rust source: a workspace file or a path under a source prefix.
pub(crate) fn is_rust_source(path: &str, prefixes: &[String]) -> bool {
    RUST_SOURCE_FILES.contains(&path) || prefixes.iter().any(|p| path.starts_with(p.as_str()))
}

/// The crate directories `paths` touch, or `None` for "the whole workspace". A file inside a package directory (the
/// first two segments) but outside any crate belongs to every crate of that package; a path under a package root
/// that `is_other_workspace` names (a Cargo workspace of its own), or under a directory with no crate, reaches no
/// crate here: only the input lists of the tests can say who uses it. A workspace file widens to the whole
/// workspace. A crate at the workspace root (the empty directory) is added for every path no deeper crate holds.
pub(crate) fn changed_crate_dirs(
    paths: &[String],
    crate_dirs: &[String],
    prefixes: &[String],
    is_other_workspace: &dyn Fn(&str) -> bool,
) -> Option<CrateDirs> {
    let mut source: Vec<String> = Vec::new();
    let mut tests: Vec<String> = Vec::new();
    let mut stray = false;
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
        // What the crate in `dir` has in `path`: its tests alone, or what it is built from.
        let touched = |dir: &str, source: &mut Vec<String>, tests: &mut Vec<String>| {
            let inside = path.strip_prefix(dir).unwrap_or_default();
            let inside = inside.trim_start_matches('/');
            match CRATE_TEST_DIRS.iter().any(|d| inside.starts_with(d)) {
                true => add(tests, dir),
                false => add(source, dir),
            }
        };
        let owner = crate_dirs
            .iter()
            .filter(|dir| !dir.is_empty())
            .filter(|dir| path == *dir || path.starts_with(&format!("{dir}/")))
            .max_by_key(|dir| dir.len());
        if let Some(owner) = owner {
            touched(owner, &mut source, &mut tests);
            continue;
        }
        // The root package holds the rest of the tree as well; that only adds to what follows.
        if crate_dirs.iter().any(String::is_empty) {
            touched("", &mut source, &mut tests);
        }
        let package_root = path.split('/').take(2).collect::<Vec<_>>().join("/");
        let members: Vec<&String> = crate_dirs
            .iter()
            .filter(|dir| dir.starts_with(&format!("{package_root}/")))
            .collect();
        if members.is_empty() && is_other_workspace(&package_root) {
            continue;
        }
        stray |= members.is_empty()
            && prefixes
                .iter()
                .any(|p| !p.is_empty() && path.starts_with(p.as_str()));
        for dir in members {
            add(&mut source, dir);
        }
    }
    let test_only = tests.into_iter().filter(|d| !source.contains(d)).collect();
    Some(CrateDirs {
        source,
        test_only,
        stray,
    })
}

/// What `paths` reach among `crates`, or `None` for the whole workspace.
pub(crate) fn affected_crates(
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
    rust_reach_from(paths, root, graph, None, &BTreeMap::new())
}

/// Whether a source below `dir` holds a documentation example that `cargo test` runs. No run records what such a
/// test reads.
fn has_doctests(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            return has_doctests(&path);
        }
        path.extension().is_some_and(|x| x == "rs")
            && std::fs::read_to_string(&path).is_ok_and(|text| runs_an_example(&text))
    })
}

/// The words of each documentation comment of `source`, one group per comment; `None` for a comment taken from a
/// file or a macro, whose words are not here.
fn documentation(source: &str) -> Vec<Option<Vec<&str>>> {
    let mut out = Vec::new();
    let mut lines = Vec::new();
    let mut block = false;
    for line in source.lines().map(str::trim_start) {
        let started = ["/**", "/*!"].iter().find_map(|o| line.strip_prefix(o));
        if block || started.is_some() {
            let text = started.unwrap_or_else(|| line.strip_prefix('*').unwrap_or(line));
            block = !text.contains("*/");
            lines.push(text.split("*/").next().unwrap_or_default());
            if !block {
                out.push(Some(std::mem::take(&mut lines)));
            }
            continue;
        }
        if let Some(doc) = line
            .strip_prefix("///")
            .or_else(|| line.strip_prefix("//!"))
        {
            lines.push(doc);
            continue;
        }
        if !lines.is_empty() {
            out.push(Some(std::mem::take(&mut lines)));
        }
        let attribute = line.starts_with("#[") || line.starts_with("#![");
        if let Some((_, value)) = line.split_once("doc =").filter(|_| attribute) {
            let value = value.trim_start();
            out.push(
                value
                    .starts_with('"')
                    .then(|| vec![value.trim_start_matches('"')]),
            );
        }
    }
    out.push(Some(lines));
    out
}

/// Whether a documentation comment of `source` may hold a fence that is compiled and run.
fn runs_an_example(source: &str) -> bool {
    documentation(source).into_iter().any(|comment| {
        let Some(lines) = comment else { return true };
        let mut inside = false;
        lines.iter().any(|line| {
            let Some(tags) = line.trim_start().strip_prefix("```") else {
                return false;
            };
            inside = !inside;
            let tags = tags.split(['"', ']']).next().unwrap_or_default();
            let mut tags = tags.split([',', ' ']).filter(|t| !t.is_empty());
            inside && tags.all(|t| matches!(t, "rust" | "should_panic") || t.starts_with("edition"))
        })
    })
}

/// The crates into which a changed path was compiled or embedded, wherever it lies.
fn crates_built_from(paths: &[String], compiled: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    compiled
        .iter()
        .filter(|(_, files)| {
            paths.iter().any(|path| {
                files
                    .iter()
                    .any(|file| crate::test::fingerprint::covers(file, path))
            })
        })
        .filter_map(|(unit, _)| unit.strip_prefix("rust:").map(str::to_owned))
        .collect()
}

/// [`rust_reach`] of a change from the commit `base`, whose `Cargo.lock` says what a changed lock reaches.
pub fn rust_reach_from(
    paths: &[String],
    root: &Path,
    graph: &dyn Fn(&Path) -> Result<Vec<Crate>, String>,
    base: Option<&str>,
    compiled: &BTreeMap<String, Vec<String>>,
) -> RustReach {
    let none = |why: &str| RustReach {
        crates: Some(Affected::default()),
        why: why.to_owned(),
        whole_without_lists: false,
    };
    let all = |why: String| RustReach {
        crates: None,
        why,
        whole_without_lists: false,
    };
    if !root.join("Cargo.toml").is_file() {
        return none("no Rust workspace");
    }
    let crates = match graph(root) {
        Ok(crates) => crates,
        Err(error) => {
            return all(format!(
                "crate graph unreadable ({})",
                error.lines().next().unwrap_or_default()
            ))
        }
    };
    let prefixes = source_prefixes(&crates);
    let built_from = crates_built_from(paths, compiled);
    if built_from.is_empty() && !paths.iter().any(|p| is_rust_source(p, &prefixes)) {
        return none("no Rust source changed");
    }
    if crates
        .iter()
        .any(|c| c.dir.is_empty() && built_from.contains(&c.name))
    {
        return all("a file built into the root package changed".to_owned());
    }
    let mut paths = paths.to_vec();
    if paths.iter().any(|p| p == LOCK_FILE) {
        let now = std::fs::read_to_string(root.join(LOCK_FILE)).ok();
        let before = base.and_then(|base| text_at_revision(root, base)(LOCK_FILE).ok().flatten());
        let (Some(before), Some(now)) = (before, now) else {
            return all("Cargo.lock changed, and there is nothing to compare it with".to_owned());
        };
        // A lock named as changed that reads as before belongs to a change this tree does not have.
        if before == now {
            return all(
                "Cargo.lock is named as changed and this tree does not show how".to_owned(),
            );
        }
        let Some(relinked) = lock::relinked(&before, &now) else {
            return all(
                "Cargo.lock changed the set of packages, or is in a form this reader does not know"
                    .to_owned(),
            );
        };
        // The root package has no directory of its own to name: all of it is the workspace.
        if crates
            .iter()
            .any(|c| c.dir.is_empty() && relinked.contains(&c.name))
        {
            return all("Cargo.lock changed the links of the root package".to_owned());
        }
        paths.retain(|p| p != LOCK_FILE);
        paths.extend(
            crates
                .iter()
                .filter(|c| relinked.contains(&c.name))
                .map(|c| format!("{}/Cargo.toml", c.dir)),
        );
    }
    // A crate a changed file is built into changed, whatever directory the file lies in.
    paths.extend(
        crates
            .iter()
            .filter(|c| built_from.contains(&c.name))
            .map(|c| format!("{}/Cargo.toml", c.dir)),
    );
    let other = |dir: &str| root.join(dir).join(LOCK_FILE).exists();
    let dirs: Vec<String> = crates.iter().map(|c| c.dir.clone()).collect();
    // The links of a lock are read in full, so what they leave out needs no list to prove it.
    let narrowed = changed_crate_dirs(&paths, &dirs, &prefixes, &other).is_some_and(|c| c.stray);
    match affected_crates(&paths, &crates, &prefixes, &other) {
        None => all("a workspace manifest changed".to_owned()),
        Some(affected) => RustReach {
            why: format!(
                "{} crate(s) rebuilt, {} with tests to run",
                affected.artifacts.len(),
                affected.tests.len()
            ),
            crates: Some(affected),
            whole_without_lists: narrowed,
        },
    }
}

/// How many tests the `test result:` lines of a `cargo test` run say ran (passed and failed; ignored and filtered
/// out did not); `None` without such a line.
pub(crate) fn cargo_tests_ran(stdout: &str) -> Option<u64> {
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

/// The adapter of the project's cargo workspace: the crates a change reaches, `cargo test` or a JUnit runner.
pub(crate) struct RustAdapter {
    /// The crate graph reader, `cargo metadata` outside tests.
    graph: fn(&Path) -> Result<Vec<Crate>, String>,
    /// What it answered, asked once.
    crates: OnceCell<Result<Vec<Crate>, String>>,
    /// What this adapter's runs recorded, by test binary.
    recorded: RefCell<BTreeMap<String, inputs::Recorded>>,
    /// The lists of binaries whose run proves none: they may add tests only.
    partial: RefCell<BTreeMap<String, Vec<String>>>,
}

impl Default for RustAdapter {
    fn default() -> Self {
        RustAdapter::reading(workspace_crates)
    }
}

impl RustAdapter {
    fn reading(graph: fn(&Path) -> Result<Vec<Crate>, String>) -> Self {
        RustAdapter {
            graph,
            crates: OnceCell::new(),
            recorded: RefCell::default(),
            partial: RefCell::default(),
        }
    }

    /// The crate graph of the one checkout this process runs in.
    fn crates(&self, root: &Path) -> Result<&[Crate], String> {
        match self.crates.get_or_init(|| (self.graph)(root)) {
            Ok(crates) => Ok(crates),
            Err(why) => Err(why.clone()),
        }
    }
}

/// The name of the Rust adapter, its language id.
pub(crate) const ID: &str = "rust";

/// Whether there is a workspace to build at `root`.
fn has_workspace(root: &Path) -> bool {
    root.join("Cargo.toml").is_file()
}

/// `-p <crate>` for each crate chosen, else `--workspace`; then the exact test names to narrow to.
fn cargo_args(units: Option<&[String]>, only_tests: &[String]) -> Vec<String> {
    let mut out: Vec<String> = match units {
        Some(units) => units
            .iter()
            .flat_map(|name| ["-p".to_owned(), name.clone()])
            .collect(),
        None => vec!["--workspace".to_owned()],
    };
    if !only_tests.is_empty() {
        out.extend(["--".to_owned(), "--exact".to_owned()]);
        out.extend(only_tests.iter().map(|name| libtest_name(name)));
    }
    out
}

/// The child that runs `args` with the declared JUnit runner, else `cargo test` running every selected test binary
/// even after a red one, so one red run names every red binary.
fn child_spec(
    settings: &TestSettings,
    args: Vec<String>,
    env: Vec<(String, String)>,
    root: &Path,
    stderr_copy: Option<std::path::PathBuf>,
) -> ChildSpec {
    let base: Vec<String> = match &settings.tools.rust_junit {
        Some(runner) => runner.run.clone(),
        None => ["cargo", "test", "--no-fail-fast"]
            .map(str::to_owned)
            .to_vec(),
    };
    ChildSpec {
        program: base[0].clone(),
        args: base.into_iter().skip(1).chain(args).collect(),
        env,
        cwd: root.to_path_buf(),
        scrub: true,
        stdout_copy: None,
        stderr_copy,
        stdout_to_stderr: false,
    }
}

impl Adapter for RustAdapter {
    fn name(&self) -> &str {
        ID
    }

    /// Without a workspace there is no unit; with one the binaries are not known before a build.
    fn list(&self, root: &Path, _settings: &TestSettings) -> Result<Option<Vec<Unit>>, String> {
        Ok((!has_workspace(root)).then(Vec::new))
    }

    fn surroundings(&self, root: &Path, settings: &TestSettings) -> Option<RunIdentity> {
        Some(run::surroundings(root, settings))
    }

    fn run(&self, request: &RunRequest<'_>) -> Result<RunOutcome, Refusal> {
        let crates = match has_workspace(request.root) {
            true => self.crates(request.root).unwrap_or_default().to_vec(),
            false => Vec::new(),
        };
        let args = cargo_args(request.units, request.only_tests);
        let (outcome, recorded, partial) = run::run_cargo(request, &args, &crates);
        self.recorded.borrow_mut().extend(recorded);
        self.partial.borrow_mut().extend(partial);
        Ok(outcome)
    }

    /// The recorded list of the binary `unit` and the globs declared for it, its crate or `*`. Declared globs add to
    /// a recorded list and never stand for one.
    fn inputs(&self, _root: &Path, unit: &str, settings: &TestSettings) -> Inputs {
        let package = unit.split("::").next().unwrap_or(unit);
        let keys = BTreeSet::from([unit, package, "*"]);
        // Globs are declared for tests; a crate's compile inputs are only ever what was compiled.
        let mut known: BTreeSet<String> = settings
            .adapters
            .get(ID)
            .filter(|_| !unit.starts_with("rust:"))
            .into_iter()
            .flat_map(|a| keys.iter().filter_map(|key| a.inputs.get(*key)))
            .flatten()
            .cloned()
            .collect();
        match self.recorded.borrow().get(unit) {
            Some(Ok(list)) => known.extend(list.iter().cloned()),
            _ => return Inputs::Unknown,
        }
        Inputs::Known(known.into_iter().collect())
    }

    /// Each binary's recorded list with the declared globs, and what each crate was compiled from.
    fn records(
        &self,
        root: &Path,
        settings: &TestSettings,
        results: &[TestResult],
    ) -> Vec<UnitRecord> {
        let recorded: Vec<String> = self.recorded.borrow().keys().cloned().collect();
        let units: BTreeSet<&str> = results
            .iter()
            .map(|r| r.test.suite.as_str())
            .chain(recorded.iter().map(String::as_str))
            .collect();
        units
            .into_iter()
            .filter_map(|unit| {
                let partial = self.partial.borrow().get(unit).cloned();
                let known = match self.inputs(root, unit, settings) {
                    Inputs::Known(list) => Some(list),
                    Inputs::Unknown => None,
                };
                if known.is_none() && partial.is_none() {
                    return None;
                }
                let complete = partial.is_none() && known.is_some();
                let entries: BTreeSet<String> =
                    known.into_iter().chain(partial.clone()).flatten().collect();
                Some(UnitRecord {
                    unit: unit.to_owned(),
                    entries: entries.into_iter().collect(),
                    complete,
                    compile: unit.starts_with("rust:"),
                })
            })
            .collect()
    }

    /// The sources, manifest and build script of the crate `name` and of every crate it links, with what each was
    /// compiled from; `workspace` is all of them.
    fn expand(
        &self,
        root: &Path,
        name: &str,
        compiled: &BTreeMap<String, Vec<String>>,
    ) -> Option<Vec<String>> {
        let crates = self.crates(root).ok()?;
        let mut names: BTreeSet<&str> = match name {
            "workspace" => crates.iter().map(|c| c.name.as_str()).collect(),
            name => BTreeSet::from([name]),
        };
        let mut waiting: Vec<&str> = names.iter().copied().collect();
        // The lock counts in the fingerprint alone: what a change of it reaches is for the dependency reach, and naming
        // the file would choose every list on any change of it.
        let lock = format!("{DIGEST_ONLY}{LOCK_FILE}");
        let mut out: BTreeSet<String> = RUST_SOURCE_FILES
            .into_iter()
            .map(|file| if file == LOCK_FILE { &lock } else { file })
            // The build reads these too, and no run records it.
            .chain([
                ".cargo/config.toml",
                ".cargo/config",
                ".config/nextest.toml",
            ])
            .map(str::to_owned)
            .collect();
        while let Some(name) = waiting.pop() {
            let found = crates.iter().find(|c| c.name == name)?;
            let below = |file: &str| match found.dir.as_str() {
                "" => file.to_owned(),
                dir => format!("{dir}/{file}"),
            };
            out.extend(["Cargo.toml", "build.rs", "src/"].map(below));
            out.extend(compiled.get(&format!("rust:{name}"))?.iter().cloned());
            for dep in &found.deps {
                if names.insert(dep) {
                    waiting.push(dep);
                }
            }
        }
        Some(out.into_iter().collect())
    }

    /// A crate is the unit of choice; its test binaries keep the lists.
    fn choices(&self, root: &Path, _listed: Option<&[Unit]>) -> Option<Vec<Choice>> {
        if !has_workspace(root) {
            return Some(Vec::new());
        }
        let crates = self.crates(root).ok()?;
        Some(
            crates
                .iter()
                .map(|c| Choice {
                    name: c.name.clone(),
                    kept: c.binaries.clone(),
                    unprovable: c.lib && has_doctests(&root.join(&c.dir).join("src")),
                })
                .collect(),
        )
    }

    fn package_units(&self, root: &Path, path: &str) -> Option<Vec<String>> {
        self.crates(root)
            .ok()?
            .iter()
            .filter(|c| !c.dir.is_empty() && path.starts_with(&format!("{}/", c.dir)))
            .max_by_key(|c| c.dir.len())
            .map(|c| vec![c.name.clone()])
    }

    fn skips_are_static(&self) -> bool {
        true
    }

    fn reach(&self, request: &ReachRequest<'_>) -> Reach {
        let graph = |root: &Path| self.crates(root).map(<[Crate]>::to_vec);
        let reach = rust_reach_from(
            request.paths,
            request.root,
            &graph,
            request.base,
            request.compiled,
        );
        Reach::Units {
            units: reach.crates,
            why: reach.why,
            whole_without_lists: reach.whole_without_lists,
        }
    }

    /// A dropped path under a crate prefix, with no `Cargo.toml` of the change in its package (its first two
    /// segments): this tree has neither the file nor a list naming it, so nothing here can say who uses it and the
    /// whole workspace runs.
    fn unplaced(&self, root: &Path, named: &[String], absent: &[String]) -> Option<String> {
        if !has_workspace(root) {
            return None;
        }
        // An unreadable graph already reads as the whole workspace.
        let prefixes = source_prefixes(self.crates(root).ok()?);
        let has_manifest = |path: &str| {
            let package: Vec<&str> = path.split('/').take(2).collect();
            let package = format!("{}/", package.join("/"));
            named
                .iter()
                .any(|n| n.starts_with(&package) && n.ends_with("/Cargo.toml"))
        };
        absent
            .iter()
            .find(|path| is_rust_source(path, &prefixes) && !has_manifest(path))
            .map(|path| format!("{path} is in no crate and not in this tree"))
    }

    fn builds(&self) -> bool {
        true
    }

    fn covers_without_list(&self) -> bool {
        true
    }

    fn lists_on_request(&self) -> bool {
        true
    }

    fn cache_env(&self) -> &'static [&'static str] {
        &[fgos_convention::CARGO_TARGET_DIR_ENV]
    }

    fn build_output(&self) -> &'static [&'static str] {
        &["target"]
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

    #[test]
    fn the_crate_graph_is_read_once_however_many_lists_name_a_crate() {
        static READ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let adapter = RustAdapter::reading(|_| {
            READ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(graph())
        });
        let compiled = BTreeMap::from([("rust:git".to_owned(), Vec::new())]);
        for _ in 0..3 {
            assert!(adapter.expand(Path::new("."), "git", &compiled).is_some());
        }
        assert_eq!(READ.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    #[test]
    fn a_documentation_test_is_seen_in_every_form_a_comment_takes() {
        for source in [
            "/// ```\n/// f();\n/// ```\n",
            "//! ```no_run\n//! ```\n//! ```\n//! f();\n//! ```\n",
            "#![doc = include_str!(\"../README.md\")]\n",
            "#[doc = include_str!(\"a.md\")]\n",
            "/** Adds.\n```\nf();\n```\n*/\n",
            "/*!\n * ```\n * f();\n * ```\n */\n",
            "#[doc = \"```\"]\n",
        ] {
            assert!(runs_an_example(source), "{source}");
        }
        for source in [
            "/// ```text\n/// x\n/// ```\n",
            "/** Words only. */\nfn f() {}\n",
            "#[doc(hidden)]\nfn f() {}\n",
        ] {
            assert!(!runs_an_example(source), "{source}");
        }
    }

    #[test]
    fn a_target_is_left_out_only_when_its_features_are_really_off() {
        let target = |name: &str, feature: &str| serde_json::json!({"name": name, "kind": ["test"], "test": true, "required-features": [feature]});
        let metadata = serde_json::json!({"packages": [
            {
                "name": "a",
                "manifest_path": "/w/a/Cargo.toml",
                "features": {"default": ["on"], "on": ["onward"], "onward": [], "asked": [], "off": []},
                "dependencies": [],
                "targets": [target("by_default", "onward"), target("by_a_member", "asked"), target("never", "off")],
            },
            {
                "name": "b",
                "manifest_path": "/w/b/Cargo.toml",
                "features": {},
                "dependencies": [{"name": "a", "kind": "dev", "features": ["asked"]}],
                "targets": [],
            },
        ]});
        let crates = crates_from_metadata(Path::new("/w"), &metadata.to_string()).unwrap();
        assert_eq!(crates[0].binaries, ["a::by_default", "a::by_a_member"]);
    }

    fn krate(name: &str, dir: &str, deps: &[&str], dev: &[&str]) -> Crate {
        Crate {
            name: name.into(),
            dir: dir.into(),
            deps: deps.iter().map(|s| s.to_string()).collect(),
            dev_deps: dev.iter().map(|s| s.to_string()).collect(),
            lib: true,
            binaries: Vec::new(),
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
        // A package root that is a workspace of its own, or one with no crate, reaches no crate here.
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
            Some(Affected::default())
        );
        // A workspace file widens to the whole workspace; `rust_reach_from` looks inside a changed lock first.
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
