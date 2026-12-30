//! The one port of test selection and run (D-ADR0098): an [`Adapter`] per way of testing a project has, each known
//! by its name. It lists its units of choice, runs some or all of them and, where it can, says what a unit depends
//! on and what a change reaches. Unknown always means the test runs. The adapters live in `adapters/`; selection
//! (`plan`), the run (`run`, `cli`) and the old dependency map reach the project's tools only through them.

use super::adapters;
use super::outcome::TestResult;
use super::run::{ChildSpec, PressureSnapshot, Refusal};
use crate::settings::TestSettings;
use fgos_run_supervisor::machine_capacity::RunPressure;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// One test a unit holds, known before a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedTest {
    /// The group inside the unit; empty when the runner names none.
    pub classname: String,
    pub name: String,
    /// The test is marked not to run.
    pub ignored: bool,
}

/// A unit of choice: what the selector takes or leaves whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub name: String,
    /// The unit's tests; `None` when they are not known before a run.
    pub tests: Option<Vec<ListedTest>>,
}

/// What a unit's tests depend on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Inputs {
    #[default]
    Unknown,
    /// Project-relative paths and globs.
    Known(Vec<String>),
}

/// The units a change reaches: `artifacts` the ones it rebuilds, `tests` the ones whose tests it can affect. Both
/// sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct AffectedUnits {
    pub artifacts: Vec<String>,
    pub tests: Vec<String>,
}

/// What a change reaches in one adapter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Reach {
    /// Nothing is known: every unit of the adapter runs.
    #[default]
    Unknown,
    /// Files reached through the changed paths that the dependency map may not hold: each counts as changed.
    Files(Vec<String>),
    /// The units reached, `None` for all of them, and how that was decided.
    Units {
        units: Option<AffectedUnits>,
        why: String,
    },
}

/// A change to reach from.
pub struct ReachRequest<'a> {
    pub root: &'a Path,
    pub paths: &'a [String],
    /// The commit the recorded dependencies were taken at, when there is one.
    pub since: Option<&'a str>,
    /// The commit the change is compared with, when there is one.
    pub base: Option<&'a str>,
}

/// A local compile cache a run may build through: the environment its children get and the cache's version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileCache {
    pub env: Vec<(String, String)>,
    pub version: String,
}

/// What an adapter is told to run, and the ports it runs it through.
pub struct RunRequest<'a> {
    pub root: &'a Path,
    /// The main checkout: its `.fgos/runtime` holds the map and the scratch files.
    pub main: &'a Path,
    pub settings: &'a TestSettings,
    /// The units to run; `None` is all of them.
    pub units: Option<&'a [String]>,
    /// Every unit the adapter listed; empty when it lists none.
    pub listed: &'a [String],
    /// Run only the tests of these names; empty: no narrowing.
    pub only_tests: &'a [String],
    /// The caller's arguments for the runner.
    pub rest: &'a [String],
    /// Record what each unit reads.
    pub record: bool,
    /// The run already holds the machine's suite seat.
    pub queued: bool,
    /// The most failing units or tests that are run a second time.
    pub rerun_limit: usize,
    pub spawn: &'a dyn Fn(&ChildSpec) -> i32,
    pub pressure: &'a dyn Fn() -> PressureSnapshot,
    pub compile_cache: &'a dyn Fn() -> Option<CompileCache>,
}

/// What an adapter is asked before anything of a run starts.
pub struct ReadyRequest<'a> {
    pub root: &'a Path,
    pub settings: &'a TestSettings,
    /// Every unit the adapter listed.
    pub listed: &'a [String],
    pub record: bool,
    /// The run includes this adapter.
    pub selected: bool,
}

/// A failure that belongs to no test the adapter can name: a red known only by its unit, a killed child, a guard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnnamedFailure {
    pub unit: Option<String>,
    pub why: String,
}

/// What one run of an adapter produced.
#[derive(Debug, Default)]
pub struct RunOutcome {
    /// The exit code; 0 is green.
    pub status: i32,
    /// The JUnit file the run wrote, where its runner writes one.
    pub junit: Option<PathBuf>,
    /// How many tests each child says it ran; `None` for a child that does not say.
    pub counts: Vec<Option<u64>>,
    /// The results the run can name.
    pub results: Vec<TestResult>,
    /// `results` are not the full list of what ran (the runner names only its failures, say): no test is then
    /// called missing.
    pub partial: bool,
    /// Every failure that belongs to no test.
    pub unnamed: Vec<UnnamedFailure>,
    pub seconds: f64,
    pub cpu_seconds: Option<f64>,
    pub pressure: Option<RunPressure>,
    /// The machine's load when the run started and ended.
    pub load: Value,
    pub cache: Option<CompileCache>,
    /// The targets the runner named as failed.
    pub failed_targets: Vec<String>,
    /// What the second run of the failures did.
    pub rerun: Option<Value>,
}

/// One way of testing a project.
pub trait Adapter {
    /// The name `--only`, the settings and every test identity carry.
    fn name(&self) -> &str;

    /// The units of choice; `None` when they are not known before a run.
    fn list(&self, root: &Path, settings: &TestSettings) -> Result<Option<Vec<Unit>>, String>;

    /// Runs some units or all of them.
    fn run(&self, request: &RunRequest<'_>) -> Result<RunOutcome, Refusal>;

    /// What the tests of `unit` depend on.
    fn inputs(&self, _root: &Path, _unit: &str, _settings: &TestSettings) -> Inputs {
        Inputs::Unknown
    }

    /// What the changed paths reach.
    fn reach(&self, _request: &ReachRequest<'_>) -> Reach {
        Reach::Unknown
    }

    /// Refuses a run that could prove nothing, before any adapter starts one.
    fn ready(&self, _request: &ReadyRequest<'_>) -> Result<(), Refusal> {
        Ok(())
    }

    /// Why a changed path this tree does not have, out of `named`, could belong to any unit: then the whole suite
    /// runs. `absent` are the named paths whose package the tree does not have.
    fn unplaced(&self, _root: &Path, _named: &[String], _absent: &[String]) -> Option<String> {
        None
    }

    /// Whether a run that is not partial has a result from every unit it ran, so a unit listed without test names can
    /// be judged by its results.
    fn reports_every_unit(&self) -> bool {
        false
    }

    /// Whether its runs build before they test, so they take a build seat.
    fn builds(&self) -> bool {
        false
    }

    /// The variables naming the directories it builds into.
    fn cache_env(&self) -> &'static [&'static str] {
        &[]
    }

    /// An advisory line when the project at `root` has no lint baseline.
    fn lint_proposal(&self, _root: &Path) -> Option<String> {
        None
    }
}

pub type Adapters = Vec<Box<dyn Adapter>>;

/// The adapters of the project: those of its `languages`, then one per adapter `settings` declares, by name. A
/// language no adapter serves has none.
pub fn registry(languages: &[String], settings: &TestSettings) -> Adapters {
    let mut out = adapters::built_in(languages);
    out.extend(adapters::declared(settings));
    out
}

/// The project's languages: `startContext.languages`, set by the project or detected from its markers.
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

/// The adapter named `name`, when the project has it.
pub fn named<'a>(adapters: &'a [Box<dyn Adapter>], name: &str) -> Option<&'a dyn Adapter> {
    adapters.iter().find(|a| a.name() == name).map(|a| &**a)
}

/// The names of the adapters, in their order.
pub fn names(adapters: &[Box<dyn Adapter>]) -> Vec<&str> {
    adapters.iter().map(|a| a.name()).collect()
}

/// The units `adapter` lists, `None` when it does not say.
pub fn listed_units(
    adapter: &dyn Adapter,
    root: &Path,
    settings: &TestSettings,
) -> Result<Option<Vec<Unit>>, String> {
    adapter
        .list(root, settings)
        .map_err(|why| format!("adapter {}: {why}", adapter.name()))
}

/// What a change reaches through every adapter.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reached {
    /// The files reached through the changed ones.
    pub files: Vec<String>,
    /// Each adapter that answers by unit, in adapter order, with its units (`None`: all) and why.
    pub units: Vec<(String, Option<AffectedUnits>, String)>,
    /// The adapters that do not know what the change reaches: every unit of theirs runs.
    pub unknown: Vec<String>,
}

pub fn reach(adapters: &[Box<dyn Adapter>], request: &ReachRequest<'_>) -> Reached {
    let mut out = Reached::default();
    for adapter in adapters {
        match adapter.reach(request) {
            Reach::Unknown => out.unknown.push(adapter.name().to_owned()),
            Reach::Files(files) => out.files.extend(files),
            Reach::Units { units, why } => {
                out.units.push((adapter.name().to_owned(), units, why));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        let languages: Vec<String> = list.iter().map(|s| (*s).to_owned()).collect();
        names(&registry(&languages, &TestSettings::default()))
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_adapters_are_the_projects_languages_in_a_fixed_order_and_an_unknown_id_has_none() {
        assert_eq!(ids(&["node", "rust"]), ["rust", "node"]);
        assert_eq!(ids(&["node"]), ["node"]);
        assert!(ids(&["python"]).is_empty());
    }

    #[test]
    fn a_change_to_no_modules_file_reaches_no_unit_and_only_the_whole_checkout_entries() {
        let adapters = registry(&["node".to_owned()], &TestSettings::default());
        let reached = reach(
            &adapters,
            &ReachRequest {
                root: Path::new("."),
                paths: &["README.md".to_owned()],
                since: None,
                base: None,
            },
        );
        assert_eq!(
            reached,
            Reached {
                files: vec!["**/".to_owned(), "./".to_owned()],
                ..Reached::default()
            }
        );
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
