//! The per-language port of test selection and run (D-ADR0098): one [`Toolchain`] per language a project uses, the
//! same shape as the authority check's `EdgeReader`. Selection (`plan`), the dependency map and the run (`run`,
//! `cli`) reach cargo and Node only through it; the Rust adapter lives in `cargo.rs`, the Node adapter in `node.rs`.
//! `EdgeReader` picks a reader by each file's path and `Toolchain` picks adapters by the project's languages: they
//! share only the language ids.

use super::cargo::{RustToolchain, ID as RUST};
use super::node::{NodeToolchain, ID as NODE};
use super::plan::{Graph, PlanOutcome};
use super::run::{ChildSpec, RunArgs};
use crate::settings::TestSettings;
use std::path::{Path, PathBuf};

/// The production crate-graph reader (`cargo metadata`), the `Graph` seam's default.
pub use super::cargo::workspace_crates;
pub use super::cargo::{Affected, Crate, RustReach};

/// What one adapter says a change reaches.
#[derive(Debug, Default)]
pub struct Reached {
    /// The Rust side's answer (`crates` is `None` for the whole workspace), `None` when no adapter gave one.
    pub rust: Option<RustReach>,
    /// Files whose import of a changed file the recorded map may not hold.
    pub importers: Vec<String>,
}

/// A change to reach from: the changed `paths` in the checkout at `root`, against a map recorded at `map_sha`.
pub struct ReachRequest<'a> {
    pub paths: &'a [String],
    pub root: &'a Path,
    pub map_sha: Option<&'a str>,
    pub graph: Graph<'a>,
}

/// One child of a run: the settings, the arguments after the adapter's own program, the extra environment, the
/// checkout and where to copy the child's stderr.
pub struct ChildRequest<'a> {
    pub settings: &'a TestSettings,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub root: &'a Path,
    pub stderr_copy: Option<PathBuf>,
}

/// One language's way to find its tests, reach from a change and run.
pub trait Toolchain {
    /// The language id, as `startContext.languages` and `--only` name it.
    fn id(&self) -> &'static str;

    /// The test files this language owns in the project at `root`.
    fn discover_tests(&self, root: &Path, settings: &TestSettings) -> Vec<String>;

    /// What the changed paths reach in this language.
    fn reach(&self, request: &ReachRequest<'_>) -> Reached;

    /// Whether this side runs for `plan` (and `--only`) in the checkout at `root`.
    fn runs(&self, plan: &PlanOutcome, args: &RunArgs, root: &Path) -> bool;

    /// The arguments this side's child gets for `plan`.
    fn job_args(&self, plan: &PlanOutcome, args: &RunArgs, root: &Path) -> Vec<String>;

    /// The child that runs this side.
    fn child_spec(&self, request: ChildRequest<'_>) -> ChildSpec;

    /// The variables naming the directories this language builds into, none by default.
    fn cache_env(&self) -> &'static [&'static str] {
        &[]
    }

    /// The command that prints the version of what compiles or runs this language; none by default.
    fn version_command(&self) -> Option<std::process::Command> {
        None
    }

    /// An advisory line when the project at `root` has no lint baseline for this language: none yet.
    fn lint_proposal(&self, _root: &Path) -> Option<String> {
        None
    }
}

/// The adapters of `languages`, in a fixed order (Rust, then Node); an id no adapter serves has none.
pub fn toolchains(languages: &[String]) -> Vec<Box<dyn Toolchain>> {
    let has = |id: &str| languages.iter().any(|l| l == id);
    let mut out: Vec<Box<dyn Toolchain>> = Vec::new();
    if has(RUST) {
        out.push(Box::new(RustToolchain));
    }
    if has(NODE) {
        out.push(Box::new(NodeToolchain));
    }
    out
}

/// The languages of the project at `root`: `startContext.languages`, set by the project or detected from its markers.
pub fn project_languages(root: &Path) -> Result<Vec<String>, String> {
    let value = fgos_config::provider::effective_value(root, "startContext.languages")
        .map_err(|r| format!("startContext.languages: {}: {}", r.reason, r.detail))?;
    Ok(value
        .as_ref()
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|l| l.as_str().map(str::to_owned))
        .collect())
}

/// The adapter of language `id`, when the project uses it.
pub fn side<'a>(toolchains: &'a [Box<dyn Toolchain>], id: &str) -> Option<&'a dyn Toolchain> {
    toolchains.iter().find(|t| t.id() == id).map(|t| &**t)
}

/// Every test file of the project, each adapter's discovery together.
pub fn discover_tests(
    toolchains: &[Box<dyn Toolchain>],
    root: &Path,
    settings: &TestSettings,
) -> Vec<String> {
    toolchains
        .iter()
        .flat_map(|t| t.discover_tests(root, settings))
        .collect()
}

/// What `paths` reach through every adapter. No Rust adapter answering reads as no Rust workspace: no crate reached.
pub fn reach(
    toolchains: &[Box<dyn Toolchain>],
    request: &ReachRequest<'_>,
) -> (RustReach, Vec<String>) {
    let mut rust = None;
    let mut importers = Vec::new();
    for reached in toolchains.iter().map(|t| t.reach(request)) {
        rust = rust.or(reached.rust);
        importers.extend(reached.importers);
    }
    let rust = rust.unwrap_or_else(|| RustReach {
        crates: Some(Affected::default()),
        why: "no Rust workspace".to_owned(),
    });
    (rust, importers)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        toolchains(&list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
            .iter()
            .map(|t| t.id().to_owned())
            .collect()
    }

    #[test]
    fn the_adapters_are_the_projects_languages_in_a_fixed_order_and_an_unknown_id_has_none() {
        assert_eq!(ids(&["node", "rust"]), ["rust", "node"]);
        assert_eq!(ids(&["node"]), ["node"]);
        assert!(ids(&["python"]).is_empty());
    }

    #[test]
    fn no_rust_adapter_reaches_no_crate_and_never_reads_the_graph() {
        let tcs = toolchains(&["node".to_owned()]);
        let (rust, importers) = reach(
            &tcs,
            &ReachRequest {
                paths: &["Cargo.toml".to_owned()],
                root: Path::new("."),
                map_sha: None,
                graph: &|_| panic!("the graph was read without a Rust adapter"),
            },
        );
        assert_eq!(rust.why, "no Rust workspace");
        assert_eq!(rust.crates, Some(Affected::default()));
        assert!(importers.is_empty());
    }

    #[test]
    fn a_project_without_languages_declared_reads_them_from_its_markers() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-langs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[workspace]\n").unwrap();
        assert_eq!(project_languages(&dir).unwrap(), ["rust"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
