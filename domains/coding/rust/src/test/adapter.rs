//! The one port of test selection and run (D-ADR0098): an [`Adapter`] per way of testing a project has, each known
//! by its name. It lists its units of choice, runs some or all of them and, where it can, says what a unit depends
//! on and what a change reaches. Unknown always means the test runs. The adapters live in `adapters/`; selection
//! (`plan`) and the run (`run`, `cli`) reach the project's tools only through them.

use super::adapters;
use super::depmap::Recorded;
use super::outcome::TestResult;
use super::run::{ChildSpec, PressureSnapshot, Refusal};
use super::seats::{Held, TestSeats};
use crate::settings::TestSettings;
use fgos_run_supervisor::machine_capacity::RunPressure;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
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

/// The list one unit of the last run recorded, kept with its result. `compile` lists name what a group of units is
/// built from, whatever its tests did; an entry `<adapter>:<name>` of another list names such a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRecord {
    pub unit: String,
    pub entries: Vec<String>,
    /// The adapter saw all the unit depends on. The run still has to be green and unfiltered for the list to count
    /// as complete.
    pub complete: bool,
    pub compile: bool,
}

/// What a run was made of, beside the files of the project: a result is comparable only with one of the same.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct RunIdentity {
    /// The command words that ran the tests.
    pub command: Vec<String>,
    /// How the units were chosen at build time.
    pub group: Vec<String>,
    /// The tools and runner really used.
    pub tools: Vec<String>,
    /// The environment variables that shape the run, unset ones as empty.
    pub env: Vec<(String, String)>,
}

/// The first line a tool prints about itself, run in `root`.
pub(crate) fn said_by(root: &Path, program: &'static str, args: &[&str]) -> Option<String> {
    let mut command = std::process::Command::new(program);
    command
        .args(args)
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let out = command.output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())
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
    /// Files reached through the changed paths that no kept list may hold yet: each counts as changed.
    Files(Vec<String>),
    /// The units reached, `None` for all of them, and how that was decided.
    Units {
        units: Option<AffectedUnits>,
        why: String,
        /// A unit whose lists do not hold is reached whatever `units` says.
        whole_without_lists: bool,
    },
}

/// What the selector takes or leaves whole, with the units whose lists are kept for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    /// The units a run keeps lists of; the choice is left out only when each of them has a list that holds.
    pub kept: Vec<String>,
    /// A part of it keeps no list in any run, so no list can show that a change leaves it alone.
    pub unprovable: bool,
}

/// A change to reach from.
pub struct ReachRequest<'a> {
    pub root: &'a Path,
    pub paths: &'a [String],
    /// The commit the change is compared with, when there is one.
    pub base: Option<&'a str>,
    /// What each compile group was built from, by unit, as far as runs have said.
    pub compiled: &'a std::collections::BTreeMap<String, Vec<String>>,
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
    /// The run already holds the machine's suite seat.
    pub queued: bool,
    /// The most failing units or tests that are run a second time.
    pub rerun_limit: usize,
    pub spawn: &'a dyn Fn(&ChildSpec) -> i32,
    pub pressure: &'a dyn Fn() -> PressureSnapshot,
    pub compile_cache: &'a dyn Fn() -> Option<CompileCache>,
    /// The machine's test seats: a run that builds takes its own after it has built.
    pub seats: &'a TestSeats,
    /// The seats already held for a run that builds nothing; `None` otherwise.
    pub held: Option<&'a Held>,
    /// The run was asked to record what its tests read (`--record`). An adapter that has to watch its tests for that
    /// watches them only then.
    pub record: bool,
    /// Gives back the machine-wide queue this run holds, for an adapter that still has work of its own once the last
    /// test has ended; `None` where another job of the run follows.
    pub release_queue: Option<&'a dyn Fn()>,
}

/// What an adapter is asked before anything of a run starts.
pub struct ReadyRequest<'a> {
    pub root: &'a Path,
    pub settings: &'a TestSettings,
    /// Every unit the adapter listed.
    pub listed: &'a [String],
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
    /// What each unit took, where its runner times a unit and not each test.
    pub unit_millis: std::collections::BTreeMap<String, u64>,
    /// The tests the run's own build holds, where the adapter lists them after it; a test among them with no result
    /// is missing.
    pub listed: Option<Vec<Unit>>,
    /// The run is red before any test started: what it was to run would not build.
    pub built_nothing: bool,
    /// `None` when the adapter cannot name what it ran with: nothing of the run gets a fingerprint.
    pub identity: Option<RunIdentity>,
    /// Built test programs, as `(unit, sha256)`, that were red watched and green unwatched: run them unwatched
    /// until they are built anew.
    pub run_untraced: Vec<(String, String)>,
}

fn both<T: Clone>(a: Option<T>, b: &Option<T>, join: impl FnOnce(T, T) -> T) -> Option<T> {
    match (a, b.clone()) {
        (Some(a), Some(b)) => Some(join(a, b)),
        (a, b) => a.or(b),
    }
}

impl RunOutcome {
    /// Adds the outcome of the next batch of the same run.
    pub(crate) fn absorb(&mut self, next: RunOutcome) {
        // Status 1 alone says that failing tests are all that is red, so any other red outranks it.
        if self.status == 0 || (self.status == 1 && next.status > 1) {
            self.status = next.status;
        }
        self.junit = None;
        self.counts.extend(next.counts);
        self.results.extend(next.results);
        self.partial |= next.partial;
        self.unnamed.extend(next.unnamed);
        self.seconds += next.seconds;
        self.failed_targets.extend(next.failed_targets);
        self.unit_millis.extend(next.unit_millis);
        self.built_nothing |= next.built_nothing;
        self.run_untraced.extend(next.run_untraced);
        self.rerun = both(self.rerun.take(), &next.rerun, joined_reruns);
        // Batches that ran with different things cannot be compared with anything.
        self.identity = self
            .identity
            .take()
            .filter(|i| next.identity.as_ref() == Some(i));
    }
}

/// Two reruns as one: every file and flaky file of both, red when either was.
fn joined_reruns(mut a: Value, b: Value) -> Value {
    for key in ["files", "targets", "flaky"] {
        let more = b[key].as_array().cloned().unwrap_or_default();
        match a[key].as_array_mut() {
            Some(list) => list.extend(more),
            None if !more.is_empty() => a[key] = Value::from(more),
            None => {}
        }
    }
    if a["status"] == 0 {
        a["status"] = b["status"].clone();
    }
    let seconds = a["seconds"].as_f64().unwrap_or(0.0) + b["seconds"].as_f64().unwrap_or(0.0);
    a["seconds"] = Value::from(seconds);
    a
}

/// One way of testing a project.
pub trait Adapter {
    /// The name `--only`, the settings and every test identity carry.
    fn name(&self) -> &str;

    /// The units of choice; `None` when they are not known before a run.
    fn list(&self, root: &Path, settings: &TestSettings) -> Result<Option<Vec<Unit>>, String>;

    /// What a run of it depends on beside the units' lists, as far as it can be told before one: its tools, the
    /// variables it is told through, the files its command names and its lock. Without it no list holds.
    fn surroundings(&self, root: &Path, settings: &TestSettings) -> Option<RunIdentity>;

    /// Runs some units or all of them.
    fn run(&self, request: &RunRequest<'_>) -> Result<RunOutcome, Refusal>;

    /// What the tests of `unit` depend on.
    fn inputs(&self, _root: &Path, _unit: &str, _settings: &TestSettings) -> Inputs {
        Inputs::Unknown
    }

    /// The lists of the last run, complete or not, by unit.
    fn records(
        &self,
        root: &Path,
        settings: &TestSettings,
        results: &[TestResult],
    ) -> Vec<UnitRecord> {
        let units: std::collections::BTreeSet<&str> =
            results.iter().map(|r| r.test.suite.as_str()).collect();
        units
            .into_iter()
            .filter_map(|unit| match self.inputs(root, unit, settings) {
                Inputs::Known(entries) => Some(UnitRecord {
                    unit: unit.to_owned(),
                    entries,
                    complete: true,
                    compile: false,
                }),
                Inputs::Unknown => None,
            })
            .collect()
    }

    /// The entries the group `name` of this adapter stands for, `compiled` holding the compile lists known by unit;
    /// `None` when they cannot all be named.
    fn expand(
        &self,
        _root: &Path,
        _name: &str,
        _compiled: &std::collections::BTreeMap<String, Vec<String>>,
    ) -> Option<Vec<String>> {
        None
    }

    /// The units of choice, out of what [`Self::list`] answered; `None` when they cannot be named, so everything
    /// runs.
    fn choices(&self, _root: &Path, listed: Option<&[Unit]>) -> Option<Vec<Choice>> {
        listed.map(|units| {
            units
                .iter()
                .map(|unit| Choice {
                    name: unit.name.clone(),
                    kept: vec![unit.name.clone()],
                    unprovable: false,
                })
                .collect()
        })
    }

    /// The units of choice of the package `path` is in; `None` where no package is known.
    fn package_units(&self, _root: &Path, _path: &str) -> Option<Vec<String>> {
        None
    }

    /// A skipped test of this adapter is left out by its source alone, so a unit with only such tests and green ones
    /// has a list that holds.
    fn skips_are_static(&self) -> bool {
        false
    }

    /// Its reach already answers for a unit that no list was ever kept of.
    fn covers_without_list(&self) -> bool {
        false
    }

    /// Its lists are recorded only by a run that asks for it, so one whose inputs moved on since still selects by the
    /// paths it names; else such a unit runs.
    fn lists_on_request(&self) -> bool {
        false
    }

    /// What the changed paths reach.
    fn reach(&self, _request: &ReachRequest<'_>) -> Reach {
        Reach::Unknown
    }

    /// A unit of the adapter with no usable list is chosen by the dependency map, where the project has one.
    fn has_map(&self) -> bool {
        false
    }

    /// What the units of the last recorded run touched, for the dependency map.
    fn map_entries(&self) -> Recorded {
        Recorded::default()
    }

    /// For each commit of `since` that a kept list was recorded at (`None`: not known), the files beyond
    /// `request.paths` that reach the change through a link such a list may not hold.
    fn joined_since(
        &self,
        _request: &ReachRequest<'_>,
        _since: &BTreeSet<Option<String>>,
    ) -> BTreeMap<Option<String>, Vec<String>> {
        BTreeMap::new()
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

    /// Whether a run of some units runs only those, so the chosen ones can run in batches.
    fn narrows(&self) -> bool {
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

    /// What its builds write into the checkout, which is no input of any test: a path from the root, or
    /// `**/<name>` for a directory of that name anywhere.
    fn build_output(&self) -> &'static [&'static str] {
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
    /// The adapters that narrowed `units` in a way only a list that holds can prove: without one, every unit of
    /// theirs is reached.
    pub whole_without_lists: Vec<String>,
}

pub fn reach(adapters: &[Box<dyn Adapter>], request: &ReachRequest<'_>) -> Reached {
    let mut out = Reached::default();
    for adapter in adapters {
        match adapter.reach(request) {
            Reach::Unknown => out.unknown.push(adapter.name().to_owned()),
            Reach::Files(files) => out.files.extend(files),
            Reach::Units {
                units,
                why,
                whole_without_lists,
            } => {
                if whole_without_lists {
                    out.whole_without_lists.push(adapter.name().to_owned());
                }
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
    fn a_project_without_languages_declared_reads_them_from_its_markers() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-langs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[workspace]\n").unwrap();
        assert_eq!(project_languages(&dir).unwrap(), ["rust"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
