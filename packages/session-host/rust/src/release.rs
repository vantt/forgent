//! The release rule: what `release run` does with a project's recipe (`release.*` config keys), in order, and nothing
//! about what the recipe runs. The recipe is project data: `reversible` (boolean, default false), `checks` (argv
//! lists), `stage` (argv lists run in the check checkout after the checks), `apply`, `probe`, `rollback` (argv
//! lists). An unset `apply` means the project declares no release.
//!
//! Every external call (the config read, the git and lock reads, the release record, running an argv, the owner
//! question and the report) is behind [`ReleasePorts`], so the proof drives fixtures; the run supervisor owns the
//! real adapters. An argv runs with no shell: the checks in a checkout of the trunk tip, every other step from the
//! project root.

use fgos_host_runtime::child_env::{ONLY_TESTS_VAR, ONLY_TEST_IDS_VAR};
use fgos_host_runtime::verify_contract::{read_check_report, CheckRead, TestIdentity, REPORT_ENV};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// A recipe as read from `release.*`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Recipe {
    pub reversible: bool,
    pub checks: Vec<Vec<String>>,
    /// The checks run side by side, all started at once, instead of one after another; the stage still waits for
    /// every check.
    pub parallel_checks: bool,
    /// Commands run in the check checkout once every check passed, to put the checked tree where `apply` takes it.
    pub stage: Vec<Vec<String>>,
    pub apply: Option<Vec<String>>,
    pub probe: Option<Vec<String>>,
    pub rollback: Option<Vec<String>>,
}

fn argv_of(value: &Value, key: &str) -> Result<Vec<String>, String> {
    let list = value
        .as_array()
        .filter(|list| !list.is_empty())
        .ok_or_else(|| format!("release.{key} must be a non-empty list of words"))?;
    list.iter()
        .map(|word| {
            word.as_str()
                .filter(|word| !word.is_empty() && !word.contains('\0'))
                .map(String::from)
                .ok_or_else(|| format!("release.{key} holds a word that is not a plain string"))
        })
        .collect()
}

impl Recipe {
    /// Reads the `release` subtree. Null or an absent value is the empty recipe; a key outside the seven, a wrong
    /// type, `reversible` without a `rollback`, or a `stage` without `reversible`, is refused with the reason.
    pub fn from_value(value: &Value) -> Result<Recipe, String> {
        let empty = Map::new();
        let object = match value {
            Value::Null => &empty,
            Value::Object(object) => object,
            _ => return Err("release must be a mapping".into()),
        };
        let mut recipe = Recipe::default();
        for (key, value) in object {
            if value.is_null() {
                continue;
            }
            match key.as_str() {
                "reversible" => {
                    recipe.reversible = value
                        .as_bool()
                        .ok_or("release.reversible must be true or false")?
                }
                "parallelChecks" => {
                    recipe.parallel_checks = value
                        .as_bool()
                        .ok_or("release.parallelChecks must be true or false")?
                }
                "checks" => {
                    let list = value.as_array().ok_or("release.checks must be a list")?;
                    for entry in list {
                        recipe.checks.push(argv_of(entry, "checks")?);
                    }
                }
                "stage" => {
                    let list = value.as_array().ok_or("release.stage must be a list")?;
                    for entry in list {
                        recipe.stage.push(argv_of(entry, "stage")?);
                    }
                }
                "apply" => recipe.apply = Some(argv_of(value, "apply")?),
                "probe" => recipe.probe = Some(argv_of(value, "probe")?),
                "rollback" => recipe.rollback = Some(argv_of(value, "rollback")?),
                other => return Err(format!("release.{other} is not a release key")),
            }
        }
        if recipe.reversible && recipe.rollback.is_none() {
            return Err("release.reversible is true but release.rollback is not set".into());
        }
        if !recipe.reversible && !recipe.stage.is_empty() {
            return Err("release.stage needs a reversible release: an irreversible release is applied by the owner, so nothing is staged for it".into());
        }
        Ok(recipe)
    }
}

/// The `release` subtree inside the `data` of `fgos config show --path release --json` (`{path, present, value,
/// provenance, ...}`): in its `value`, the first object that holds a recipe key, with a leaf given as `{value: x}`
/// (a value with its provenance) reduced to `x`. `Null` when the answer holds no recipe key.
pub fn release_subtree(answer: &Value) -> Value {
    const KEYS: [&str; 7] = [
        "reversible",
        "checks",
        "parallelChecks",
        "stage",
        "apply",
        "probe",
        "rollback",
    ];
    fn leaf(value: &Value) -> Value {
        match value {
            Value::Object(object) if object.contains_key("value") => leaf(&object["value"]),
            Value::Array(list) => Value::Array(list.iter().map(leaf).collect()),
            other => other.clone(),
        }
    }
    fn find(value: &Value) -> Option<Value> {
        match value {
            Value::Object(object) => {
                if KEYS.iter().any(|key| object.contains_key(*key)) {
                    let reduced: Map<String, Value> = object
                        .iter()
                        .filter(|(key, _)| KEYS.contains(&key.as_str()))
                        .map(|(key, value)| (key.clone(), leaf(value)))
                        .collect();
                    return Some(Value::Object(reduced));
                }
                object.values().find_map(find)
            }
            Value::Array(list) => list.iter().find_map(find),
            _ => None,
        }
    }
    find(answer.get("value").unwrap_or(answer)).unwrap_or(Value::Null)
}

/// The strings of a list value inside the `data` of `fgos config show --path <key> --json`, an entry given as
/// `{value: x}` reduced to `x`.
pub fn string_list(answer: &Value) -> Vec<String> {
    answer["value"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.get("value").unwrap_or(entry).as_str())
        .map(String::from)
        .collect()
}

/// Why the lock report (`fgos lock-status --json`, its `data`) holds the merge slot: a `merge-slot` row, or one of
/// its instances, whose status reads `held` or `unknown` (a slot whose holder cannot be judged is never taken as
/// free). `None` when the slot is free.
pub fn merge_slot_hold(report: &Value) -> Option<String> {
    fn status_inside(value: &Value) -> Option<&'static str> {
        match value {
            Value::Object(object) => match object.get("status").and_then(Value::as_str) {
                Some("held") => Some("held"),
                Some("unknown") => Some("unknown"),
                _ => object.values().find_map(status_inside),
            },
            Value::Array(list) => list.iter().find_map(status_inside),
            _ => None,
        }
    }
    fn walk(value: &Value) -> Option<&'static str> {
        match value {
            Value::Object(object) => {
                if object.get("name").and_then(Value::as_str) == Some("merge-slot") {
                    return status_inside(value);
                }
                object.values().find_map(walk)
            }
            Value::Array(list) => list.iter().find_map(walk),
            _ => None,
        }
    }
    walk(report).map(|status| match status {
        "held" => "a land holds the merge slot".to_string(),
        _ => "the merge slot status is unknown, so it counts as held".to_string(),
    })
}

/// The `data` of the one JSON envelope (`{contract, generated_at, data_hash, data}`) a host verb prints with
/// `--json`. The envelope is pretty-printed over many lines, so the whole stdout is one value, never a last line.
pub fn envelope_data(stdout: &str) -> Result<Value, String> {
    let envelope: Value = serde_json::from_str(stdout.trim())
        .map_err(|e| format!("the host printed no single JSON envelope: {e}"))?;
    match envelope {
        Value::Object(mut object) => object
            .remove("data")
            .ok_or_else(|| "the host envelope has no data".to_string()),
        _ => Err("the host envelope is not an object".to_string()),
    }
}

/// The check checkout both a release run and a checks-only run use: one door for making and removing it.
pub trait CheckoutPorts {
    /// Makes a clean, exact checkout of the commit `tip` outside the project root, carrying the tip's committed
    /// `.fgos` bytes, and returns its path. The checks run there. Made once per run, before the first check.
    fn make_check_checkout(&self, tip: &str) -> Result<PathBuf, String>;
    /// Removes the checkout `make_check_checkout` made for `tip`. Called once the checks end, however they ended.
    fn remove_check_checkout(&self, path: &Path, tip: &str) -> Result<(), String>;
    /// The file every check's output is appended to (`None` when the ports keep no log).
    fn log_path(&self) -> Option<PathBuf> {
        None
    }
}

/// What a check's own report file says of it (see [`fgos_host_runtime::verify_contract`]).
fn red_evidence(ports: &dyn CheckoutPorts, report: &Path) -> (Option<PathBuf>, CheckRead) {
    (ports.log_path(), read_check_report(report))
}

/// The environment that names the report file of one check.
pub fn report_env(report: &Path) -> (String, String) {
    (
        REPORT_ENV.to_string(),
        report.to_string_lossy().into_owned(),
    )
}

/// The environment that narrows a check to `tests`; empty when there are none. A runner of an older release reads
/// the names alone.
pub fn only_tests_env(tests: &[TestIdentity]) -> Vec<(String, String)> {
    if tests.is_empty() {
        return Vec::new();
    }
    let mut names: Vec<&str> = Vec::new();
    for test in tests {
        if !names.contains(&test.name.as_str()) {
            names.push(&test.name);
        }
    }
    vec![
        (ONLY_TESTS_VAR.to_string(), json!(names).to_string()),
        (ONLY_TEST_IDS_VAR.to_string(), json!(tests).to_string()),
    ]
}

/// The report files of the checks of one run, removed with it. A directory that cannot be made leaves the checks
/// without a report, so their reds name nothing.
struct Reports {
    dir: PathBuf,
    next: AtomicU64,
}

impl Reports {
    fn new() -> Reports {
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "fgos-check-reports-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        Reports {
            dir,
            next: AtomicU64::new(0),
        }
    }

    /// A file no earlier check of this run was handed.
    fn file(&self) -> PathBuf {
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        let path = self.dir.join(format!("check-{n}"));
        let _ = std::fs::remove_file(&path);
        path
    }
}

impl Drop for Reports {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The external calls of a release run.
pub trait ReleasePorts: CheckoutPorts + InputPorts {
    /// The `release` subtree of the effective config (`Null` when nothing is set).
    fn recipe(&self) -> Result<Value, String>;
    /// The trunk tip's commit.
    fn trunk_tip(&self) -> Result<String, String>;
    /// The trunk commit the last `released` outcome recorded (`None` when no release was ever recorded).
    fn released_commit(&self) -> Result<Option<String>, String>;
    /// Records the trunk commit a release put in place.
    fn record_released(&self, commit: &str) -> Result<(), String>;
    /// The step (`applying` or `probing`) the record shows as begun and never ended, if any.
    fn step(&self) -> Result<Option<String>, String>;
    /// Writes (`Some`) or clears (`None`) the step in the record.
    fn set_step(&self, step: Option<&str>) -> Result<(), String>;
    /// Why a land holds the merge slot (`Some`), or `None` when none does.
    fn land_in_progress(&self) -> Result<Option<String>, String>;
    /// Runs one argv (no shell) and returns its exit code: in `dir` when given (a check's checkout), else from the
    /// project root.
    fn run(&self, argv: &[String], dir: Option<&Path>) -> Result<i32, String>;
    /// [`ReleasePorts::run`] with `env` (name, value) added to the argv's environment after everything else.
    fn run_with_env(
        &self,
        argv: &[String],
        dir: Option<&Path>,
        env: &[(String, String)],
    ) -> Result<i32, String>;
    /// Runs every argv of `checks` in `dir`, each with its own entry of `envs`, all started at once, and returns
    /// each one's result in the order given. This default runs them one after another; an adapter that can run
    /// children side by side overrides it.
    fn run_side_by_side(
        &self,
        checks: &[Vec<String>],
        dir: &Path,
        envs: &[Vec<(String, String)>],
    ) -> Vec<Result<i32, String>> {
        checks
            .iter()
            .zip(envs)
            .map(|(argv, env)| self.run_with_env(argv, Some(dir), env))
            .collect()
    }
    /// Makes the empty directory a run's stage commands write the tree to, outside the check checkout, one per run.
    fn make_stage_dir(&self) -> Result<PathBuf, String>;
    /// Removes the directory `make_stage_dir` made. Called once the run ends, however it ended.
    fn remove_stage_dir(&self, path: &Path);
    /// Files the owner question carrying the exact apply argv; returns its id.
    fn ask_owner(&self, apply: &[String]) -> Result<String, String>;
    /// Writes one report line to the owner (information, not a choice).
    fn report(&self, line: &str);
    /// Writes one line to the run's log, for what cannot go through the owner's question store.
    fn log(&self, line: &str);
}

/// How a release run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The recipe names no `apply`: the project declares no release.
    NoRecipe,
    /// The trunk tip is the commit the last release recorded.
    NothingNew,
    LandInProgress {
        reason: String,
    },
    ChecksFailed {
        argv: Vec<String>,
        exit: i32,
        /// The log the check wrote to (`None` when the ports keep no log).
        log: Option<PathBuf>,
        /// The failing test names read from the check's own output.
        failing: Vec<String>,
    },
    /// The recipe is irreversible: the owner was asked, nothing was applied.
    Asked {
        question: String,
    },
    Released,
    /// `apply` or `probe` failed and `rollback` ran and passed (or `--rollback` ran it).
    RolledBack {
        reason: String,
    },
    /// A step could not be made: `code` names it.
    Failed {
        code: &'static str,
        detail: String,
    },
}

impl Outcome {
    pub fn code(&self) -> &'static str {
        match self {
            Outcome::NoRecipe => "no-recipe",
            Outcome::NothingNew => "nothing-new",
            Outcome::LandInProgress { .. } => "land-in-progress",
            Outcome::ChecksFailed { .. } => "checks-failed",
            Outcome::Asked { .. } => "asked",
            Outcome::Released => "released",
            Outcome::RolledBack { .. } => "rolled-back",
            Outcome::Failed { code, .. } => code,
        }
    }

    /// `asked` and `released` are answers; every other outcome is a refusal.
    pub fn is_answer(&self) -> bool {
        matches!(self, Outcome::Asked { .. } | Outcome::Released)
    }

    /// The one line the owner is told when this outcome ends a run. A run that changed or refused nothing (no
    /// recipe, nothing new) is silent, an `asked` run's question is its own report, and an `ask-failed` run has no
    /// question route to report through (it goes to the log).
    pub fn report_line(&self) -> Option<String> {
        match self {
            Outcome::NoRecipe | Outcome::NothingNew | Outcome::Asked { .. } => None,
            Outcome::Failed {
                code: "ask-failed", ..
            } => None,
            Outcome::Released => Some("release applied".to_string()),
            Outcome::LandInProgress { reason } => Some(format!("release not started: {reason}")),
            Outcome::RolledBack { reason } => Some(format!("release rolled back: {reason}")),
            Outcome::ChecksFailed { argv, exit, .. } => Some(format!(
                "release refused: check `{}` exited {exit}",
                line_of(argv)
            )),
            Outcome::Failed { code, detail } => Some(format!("release failed ({code}): {detail}")),
        }
    }

    pub fn to_value(&self) -> Value {
        let mut out = json!({ "outcome": self.code() });
        match self {
            Outcome::ChecksFailed {
                argv,
                exit,
                log,
                failing,
            } => {
                out["argv"] = json!(argv);
                out["exit"] = json!(exit);
                if let Some(log) = log {
                    out["log"] = json!(log);
                }
                if !failing.is_empty() {
                    out["failing"] = json!(failing);
                }
            }
            Outcome::LandInProgress { reason } => out["reason"] = json!(reason),
            Outcome::Asked { question } => out["question"] = json!(question),
            Outcome::RolledBack { reason } => out["reason"] = json!(reason),
            Outcome::Failed { detail, .. } => out["detail"] = json!(detail),
            _ => {}
        }
        out
    }
}

/// The `precondition` exit of `fgctl repair`: activated, but `fgos doctor` still lists checks that need a person.
const ROLLBACK_ACTIVATED_NOT_READY: i32 = 2;

/// Only `fgctl repair` reports "activated, not ready" as exit 2; for any other command exit 2 is a plain failure.
fn rollback_reads_exit_two_as_activated(argv: &[String]) -> bool {
    argv.first()
        .and_then(|program| Path::new(program).file_stem())
        .is_some_and(|name| name == "fgctl")
}

fn failed(code: &'static str, why: String) -> Outcome {
    Outcome::Failed { code, detail: why }
}

fn line_of(argv: &[String]) -> String {
    argv.join(" ")
}

/// Options for a release or checks-only run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RunOptions {
    /// Keep the check checkout on disk after checks end instead of removing it.
    pub keep_checkout: bool,
    /// Run the checks of a checks-only run even when a green run of the same key is recorded. A kept checkout
    /// is a request for a run too, so it never reuses a record.
    pub no_reuse: bool,
}

/// Outcome of a release run together with any check checkout kept for debugging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunReport {
    pub outcome: Outcome,
    pub checkout: Option<PathBuf>,
}

impl RunReport {
    pub fn to_value(&self) -> Value {
        let mut out = self.outcome.to_value();
        if let Some(checkout) = &self.checkout {
            out["checkout"] = json!(checkout);
        }
        out
    }
}

/// Removes the stage directory when the run ends, on every exit.
struct StageDirGuard<'a> {
    ports: &'a dyn ReleasePorts,
    dir: Option<PathBuf>,
}

impl Drop for StageDirGuard<'_> {
    fn drop(&mut self) {
        if let Some(dir) = self.dir.take() {
            self.ports.remove_stage_dir(&dir);
        }
    }
}

/// The variable the apply step always carries: `fgctl upgrade` then takes no source but the one it names.
pub const RELEASE_RUN_ENV: &str = "FGOS_RELEASE_RUN";
/// Set on apply, probe and rollback: the readiness checks those run compare the active payload with the commit it was
/// staged from, since the trunk may have moved on while the run went.
pub const STAGED_CHECK_ENV: &str = "FGOS_RELEASE_STAGED_CHECK";
/// Names the directory a stage command writes the checked tree to.
pub const STAGE_DIR_ENV: &str = "FGOS_RELEASE_STAGE_DIR";
/// Names the trunk commit the last release put in place, for the checks of a run that has one on record: a check
/// that selects by change (`fgos coding test run`) compares the tip against it, because the tip checked out is
/// `main` itself and a comparison with `main` always reads as no change.
pub const RELEASE_BASE_ENV: &str = "FGOS_RELEASE_BASE";
/// Names the source `fgctl upgrade` applies.
pub const UPGRADE_SOURCE_ENV: &str = "FGCTL_FROM";

struct CheckoutGuard<'a> {
    ports: &'a dyn CheckoutPorts,
    checkout: Option<PathBuf>,
    tip: &'a str,
    keep: bool,
}

impl<'a> CheckoutGuard<'a> {
    fn new(ports: &'a dyn CheckoutPorts, checkout: PathBuf, tip: &'a str, keep: bool) -> Self {
        Self {
            ports,
            checkout: Some(checkout),
            tip,
            keep,
        }
    }

    fn path(&self) -> &Path {
        self.checkout.as_deref().expect("checkout still held")
    }

    /// Removes the checkout unless `keep` is set, disarming `Drop`. Returns the removal error if any.
    fn finish(mut self) -> Option<String> {
        let checkout = self.checkout.take()?;
        if self.keep {
            return None;
        }
        self.ports.remove_check_checkout(&checkout, self.tip).err()
    }
}

impl Drop for CheckoutGuard<'_> {
    fn drop(&mut self) {
        if let Some(checkout) = self.checkout.take() {
            if !self.keep {
                let _ = self.ports.remove_check_checkout(&checkout, self.tip);
            }
        }
    }
}

/// The release steps, in order: no recipe, nothing new (the trunk tip is the commit the last release recorded; with
/// no record the trunk counts as new), land in progress, each check, the irreversible stop (the owner is asked with
/// the exact apply argv), land in progress again, apply, probe, rollback on a failure. The step in progress is
/// recorded before apply and probe and cleared on every terminal outcome of this run; a `released` outcome records
/// the trunk commit it put in place. The owner gets one report line for every outcome that changed or refused
/// something. Returns the kept check checkout path in [`RunReport::checkout`] when `options.keep_checkout` kept one.
pub fn run(ports: &dyn ReleasePorts, options: RunOptions) -> RunReport {
    let mut marked = false;
    let mut kept_checkout = None;
    let outcome = steps(
        ports,
        &mut marked,
        options.keep_checkout,
        &mut kept_checkout,
    );
    RunReport {
        outcome: finish(ports, outcome, marked),
        checkout: kept_checkout,
    }
}

fn finish(ports: &dyn ReleasePorts, outcome: Outcome, clear_step: bool) -> Outcome {
    let cleared = if clear_step {
        ports.set_step(None)
    } else {
        Ok(())
    };
    let outcome = match cleared {
        Err(why) => failed(
            "state-unwritable",
            format!(
                "{}; the in-flight step was not cleared: {why}",
                outcome.code()
            ),
        ),
        Ok(()) => outcome,
    };
    match &outcome {
        Outcome::Failed {
            code: "ask-failed",
            detail,
        } => ports.log(&format!(
            "release ask-failed: the owner question was not filed, so nothing waits for the owner: {detail}"
        )),
        _ => {
            if let Some(line) = outcome.report_line() {
                ports.report(&line);
            }
        }
    }
    outcome
}

fn land_check(ports: &dyn ReleasePorts) -> Result<(), Outcome> {
    match ports.land_in_progress() {
        Ok(Some(reason)) => Err(Outcome::LandInProgress { reason }),
        Ok(None) => Ok(()),
        Err(why) => Err(failed("lock-unreadable", why)),
    }
}

fn mark(ports: &dyn ReleasePorts, marked: &mut bool, step: &str) -> Result<(), Outcome> {
    *marked = true;
    ports.set_step(Some(step)).map_err(|why| {
        failed(
            "state-unwritable",
            format!("the {step} step was not recorded: {why}"),
        )
    })
}

/// Runs every check in a checkout of `tip` made for them and removed after them on every exit (unless `keep_checkout`
/// is true), then the `stage` commands (when `stage_dir` is given) in the same checkout, each with
/// `FGOS_RELEASE_STAGE_DIR` set. `Some` is the outcome that ends the run (nothing is made when there is nothing to
/// run; a failed stage command ends the run the way a failed check does). A removal that fails
/// is reported and logged; the outcome stands.
fn run_checks(
    ports: &dyn ReleasePorts,
    recipe: &Recipe,
    stage_dir: Option<&Path>,
    tip: &str,
    base: Option<&str>,
    keep_checkout: bool,
    kept_checkout: &mut Option<PathBuf>,
) -> Option<Outcome> {
    let checks = &recipe.checks;
    let stage: &[Vec<String>] = if stage_dir.is_some() {
        &recipe.stage
    } else {
        &[]
    };
    if checks.is_empty() && stage.is_empty() {
        return None;
    }
    let checkout = match ports.make_check_checkout(tip) {
        Ok(path) => path,
        Err(why) => return Some(failed("check-checkout-failed", why)),
    };
    if keep_checkout {
        *kept_checkout = Some(checkout.clone());
    }
    let guard = CheckoutGuard::new(ports, checkout.clone(), tip, keep_checkout);
    let mut ended = None;
    let stage_env: Vec<(String, String)> = stage_dir
        .map(|dir| {
            vec![(
                STAGE_DIR_ENV.to_string(),
                dir.to_string_lossy().into_owned(),
            )]
        })
        .unwrap_or_default();
    let check_env: Vec<(String, String)> = base
        .map(|base| vec![(RELEASE_BASE_ENV.to_string(), base.to_string())])
        .unwrap_or_default();
    // Side by side, every check runs to its end and the first red one in recipe order ends the run. Each check
    // reports into a file of its own.
    let reports = Reports::new();
    let with_report = |report: &Path| {
        let mut env = check_env.clone();
        env.push(report_env(report));
        env
    };
    let together = recipe.parallel_checks && checks.len() > 1;
    if together {
        let files: Vec<PathBuf> = checks.iter().map(|_| reports.file()).collect();
        let envs: Vec<_> = files.iter().map(|file| with_report(file)).collect();
        let results = ports.run_side_by_side(checks, guard.path(), &envs);
        ended = checks
            .iter()
            .zip(results)
            .zip(&files)
            .find_map(|((check, ran), file)| check_ended(ports, check, ran, false, file));
    }
    let commands = checks
        .iter()
        .filter(|_| !together)
        .map(|argv| (argv, false))
        .chain(stage.iter().map(|argv| (argv, true)));
    for (check, staging) in commands {
        if ended.is_some() {
            break;
        }
        let report = reports.file();
        let ran = if staging {
            ports.run_with_env(check, Some(guard.path()), &stage_env)
        } else {
            ports.run_with_env(check, Some(guard.path()), &with_report(&report))
        };
        ended = check_ended(ports, check, ran, staging, &report);
    }
    if let Some(why) = guard.finish() {
        let line = format!(
            "the release check checkout at {} was not removed: {why}",
            checkout.display()
        );
        ports.report(&line);
        ports.log(&line);
    }
    ended
}

/// How one check or stage command ended the run: `None` when it exited 0, else the outcome that ends it.
fn check_ended(
    ports: &dyn ReleasePorts,
    check: &[String],
    ran: Result<i32, String>,
    staging: bool,
    report: &Path,
) -> Option<Outcome> {
    match ran {
        Ok(0) => None,
        Ok(exit) => {
            let (log, read) = red_evidence(ports, report);
            Some(Outcome::ChecksFailed {
                argv: check.to_vec(),
                exit,
                log,
                failing: names_of(&failing_of(&read)),
            })
        }
        Err(why) => Some(failed(
            if staging {
                "stage-not-run"
            } else {
                "check-not-run"
            },
            format!("{}: {why}", line_of(check)),
        )),
    }
}

fn steps(
    ports: &dyn ReleasePorts,
    marked: &mut bool,
    keep_checkout: bool,
    kept_checkout: &mut Option<PathBuf>,
) -> Outcome {
    let recipe = match ports.recipe().and_then(|value| Recipe::from_value(&value)) {
        Ok(recipe) => recipe,
        Err(why) => return failed("recipe-invalid", why),
    };
    let Some(apply) = recipe.apply.clone() else {
        return Outcome::NoRecipe;
    };
    let tip = match ports.trunk_tip() {
        Ok(tip) => tip.trim().to_string(),
        Err(why) => return failed("trunk-unreadable", why),
    };
    let released = match ports.released_commit() {
        Ok(Some(released)) if released.trim() == tip => return Outcome::NothingNew,
        Ok(released) => released
            .map(|commit| commit.trim().to_string())
            .filter(|commit| !commit.is_empty()),
        Err(why) => return failed("state-unreadable", why),
    };
    if let Err(outcome) = land_check(ports) {
        return outcome;
    }
    // Staging only serves an apply this run goes on to run; an irreversible release stops at the owner's question.
    let stage_dir = if recipe.reversible && !recipe.stage.is_empty() {
        match ports.make_stage_dir() {
            Ok(dir) => Some(dir),
            Err(why) => return failed("stage-dir-failed", why),
        }
    } else {
        None
    };
    let _stage_guard = StageDirGuard {
        ports,
        dir: stage_dir.clone(),
    };
    if let Some(outcome) = run_checks(
        ports,
        &recipe,
        stage_dir.as_deref(),
        &tip,
        released.as_deref(),
        keep_checkout,
        kept_checkout,
    ) {
        return outcome;
    }
    if !recipe.reversible {
        return match ports.ask_owner(&apply) {
            Ok(question) => Outcome::Asked { question },
            Err(why) => failed("ask-failed", why),
        };
    }
    // A land may have taken the slot while the checks ran: nothing is applied under it.
    if let Err(outcome) = land_check(ports) {
        return outcome;
    }
    let rollback = recipe.rollback.clone().unwrap_or_default();
    let staged_check = (STAGED_CHECK_ENV.to_string(), "1".to_string());
    let undo = |reason: String| -> Outcome {
        match ports.run_with_env(&rollback, None, std::slice::from_ref(&staged_check)) {
            Ok(0) => Outcome::RolledBack { reason },
            // fgctl exits 2 when the release it activated still lists checks that need a person: the rollback did
            // activate, so the release is rolled back.
            Ok(ROLLBACK_ACTIVATED_NOT_READY) if rollback_reads_exit_two_as_activated(&rollback) => Outcome::RolledBack {
                reason: format!(
                    "{reason}; the rollback activated the previous release but its doctor checks are not all ok (exit {ROLLBACK_ACTIVATED_NOT_READY})"
                ),
            },
            Ok(exit) => failed(
                "rollback-failed",
                format!("{reason}; rollback exited {exit}"),
            ),
            Err(why) => failed("rollback-failed", format!("{reason}; rollback: {why}")),
        }
    };
    if let Err(outcome) = mark(ports, marked, "applying") {
        return outcome;
    }
    let mut apply_env = vec![
        (RELEASE_RUN_ENV.to_string(), "1".to_string()),
        staged_check.clone(),
    ];
    if let Some(dir) = &stage_dir {
        apply_env.push((
            UPGRADE_SOURCE_ENV.to_string(),
            dir.to_string_lossy().into_owned(),
        ));
    }
    match ports.run_with_env(&apply, None, &apply_env) {
        Ok(0) => {}
        Ok(exit) => return undo(format!("apply exited {exit}")),
        Err(why) => return undo(format!("apply did not run: {why}")),
    }
    if let Some(probe) = &recipe.probe {
        if let Err(outcome) = mark(ports, marked, "probing") {
            return outcome;
        }
        match ports.run_with_env(probe, None, std::slice::from_ref(&staged_check)) {
            Ok(0) => {}
            Ok(exit) => return undo(format!("probe exited {exit}")),
            Err(why) => return undo(format!("probe did not run: {why}")),
        }
    }
    match ports.record_released(&tip) {
        Ok(()) => Outcome::Released,
        Err(why) => failed(
            "state-unwritable",
            format!("the release was applied but its commit was not recorded: {why}"),
        ),
    }
}

/// Whether a requested release starts now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order {
    /// The trunk tip is what the last release put in place, or the project declares no release: the request is
    /// served with no run.
    NothingNew,
    /// Not now, and nothing failed: look again later. The word names why.
    Later(&'static str),
    /// The recipe cannot be run as it is: the requester needs someone to look.
    Unrunnable {
        code: &'static str,
        detail: String,
    },
    Start {
        tip: String,
    },
}

/// The reads that decide what a check verdict stands for.
pub trait InputPorts {
    /// `checks.recordPaths` of the effective config.
    fn record_paths(&self) -> Result<Vec<String>, String>;
    /// Every file `commit` tracks, as `git ls-tree -r` lines: `<mode> <type> <id>\t<path>`.
    fn tracked_files(&self, commit: &str) -> Result<Vec<String>, String>;
}

/// What a check verdict on `commit` stands for: a digest of every tracked file outside `checks.recordPaths`, so
/// commits that differ only in records share their verdicts. With no record path, or when it cannot be read, the
/// commit id itself: the verdict then holds for that commit only.
pub fn inputs_of(ports: &(impl InputPorts + ?Sized), commit: &str) -> String {
    let digest = || -> Option<String> {
        let records = ports
            .record_paths()
            .ok()
            .filter(|paths| !paths.is_empty())?;
        let files = ports.tracked_files(commit).ok()?;
        let mut hash = Sha256::new();
        for line in &files {
            let (_, path) = line.split_once('\t')?;
            let is_record = records.iter().any(|record| {
                path == record || (record.ends_with('/') && path.starts_with(record.as_str()))
            });
            if !is_record {
                hash.update(line.as_bytes());
                hash.update([0]);
            }
        }
        Some(format!("inputs:{:x}", hash.finalize()))
    };
    digest().unwrap_or_else(|| commit.to_string())
}

/// The last failed run a new request is weighed against.
#[derive(Debug, Clone, Copy)]
pub struct FailedRun<'a> {
    pub commit: &'a str,
    /// The run ended on a red check, not on a gate, host or runner fault.
    pub checks: bool,
}

/// The request trigger of an unattended release, before anything is made: a release is declared and reversible, the
/// trunk tip is new and did not fail already (`failed`: the last failed run; after red checks a tip with the same
/// [`inputs_of`] as its commit counts as the same), and no land holds the merge slot. A state or host read that fails is `Later`; [`run`] reads all of them again.
pub fn order(ports: &dyn ReleasePorts, failed: Option<FailedRun<'_>>) -> Order {
    let value = match ports.recipe() {
        Ok(value) => value,
        Err(_) => return Order::Later("config-unreadable"),
    };
    let recipe = match Recipe::from_value(&value) {
        Ok(recipe) => recipe,
        Err(detail) => {
            return Order::Unrunnable {
                code: "recipe-invalid",
                detail,
            }
        }
    };
    if recipe.apply.is_none() {
        return Order::NothingNew;
    }
    let Ok(tip) = ports.trunk_tip().map(|tip| tip.trim().to_string()) else {
        return Order::Later("trunk-unreadable");
    };
    match ports.released_commit() {
        Ok(Some(released)) if released.trim() == tip => return Order::NothingNew,
        Ok(_) => {}
        Err(_) => return Order::Later("state-unreadable"),
    }
    if let Some(failed) = failed {
        if failed.commit == tip {
            return Order::Later("commit-failed");
        }
        if failed.checks && inputs_of(ports, failed.commit) == inputs_of(ports, &tip) {
            return Order::Later("inputs-unchanged");
        }
    }
    // The owner applies an irreversible release, asked by a release run a head makes.
    if !recipe.reversible {
        return Order::Unrunnable {
            code: "recipe-irreversible",
            detail: "release.reversible is false: a head's release run asks the owner".into(),
        };
    }
    match ports.land_in_progress() {
        Ok(None) => Order::Start { tip },
        Ok(Some(_)) => Order::Later("land-in-progress"),
        Err(_) => Order::Later("lock-unreadable"),
    }
}

/// The rollback path alone (the secretary's, when the supervisor does not come back after a release): runs the
/// recipe's `rollback` and reports it, whatever it ends in. It refuses `no-release-in-flight` unless the record
/// shows a step that never ended; the caller holds the release lock, so the run that wrote it is dead. Once the
/// rollback has run, its outcome, whatever it is, retires that step.
pub fn run_rollback(ports: &dyn ReleasePorts) -> Outcome {
    let mut ran = false;
    let outcome = rollback_steps(ports, &mut ran);
    finish(ports, outcome, ran)
}

fn rollback_steps(ports: &dyn ReleasePorts, ran: &mut bool) -> Outcome {
    let recipe = match ports.recipe().and_then(|value| Recipe::from_value(&value)) {
        Ok(recipe) => recipe,
        Err(why) => return failed("recipe-invalid", why),
    };
    match ports.step() {
        Ok(Some(_)) => {}
        Ok(None) => {
            return failed(
                "no-release-in-flight",
                "no release step is recorded as begun and unended".into(),
            )
        }
        Err(why) => return failed("state-unreadable", why),
    }
    let Some(rollback) = recipe.rollback else {
        return Outcome::NoRecipe;
    };
    *ran = true;
    let staged_check = [(STAGED_CHECK_ENV.to_string(), "1".to_string())];
    match ports.run_with_env(&rollback, None, &staged_check) {
        Ok(0) => Outcome::RolledBack {
            reason: "rollback requested".into(),
        },
        Ok(ROLLBACK_ACTIVATED_NOT_READY) if rollback_reads_exit_two_as_activated(&rollback) => Outcome::RolledBack {
            reason: format!(
                "rollback requested; it activated the previous release but its doctor checks are not all ok (exit {ROLLBACK_ACTIVATED_NOT_READY})"
            ),
        },
        Ok(exit) => failed("rollback-failed", format!("rollback exited {exit}")),
        Err(why) => failed("rollback-failed", why),
    }
}

/// The external calls of a checks-only run: reading the recipe, resolving the worktree's committed tip, the check
/// checkout (the one `release run` uses) and running one argv. Nothing else is reachable from [`run_checks_in`]: no
/// apply, probe, rollback, merge-slot look or release record.
pub trait CheckPorts: CheckoutPorts + InputPorts {
    /// The commit the worktree's `HEAD` names (uncommitted edits are not part of it).
    fn head_tip(&self, worktree: &Path) -> Result<String, String>;
    /// The `release` subtree of the effective config (`Null` when nothing is set).
    fn recipe(&self) -> Result<Value, String>;
    /// Runs one argv (no shell) with `dir` as its working directory and returns its exit code. The check is handed
    /// the file `report` for its report lines. A non-empty `only` asks it to run only those tests; a check that
    /// cannot narrow runs everything.
    fn run(
        &self,
        argv: &[String],
        dir: &Path,
        only: &[TestIdentity],
        report: &Path,
    ) -> Result<i32, String>;
    /// Runs every argv of `checks` in `dir`, each with its own file of `reports`, all started at once, and returns
    /// each one's result in the order given. This default runs them one after another; an adapter that can run
    /// children side by side overrides it.
    fn run_side_by_side(
        &self,
        checks: &[Vec<String>],
        dir: &Path,
        only: &[TestIdentity],
        reports: &[PathBuf],
    ) -> Vec<Result<i32, String>> {
        checks
            .iter()
            .zip(reports)
            .map(|(argv, report)| self.run(argv, dir, only, report))
            .collect()
    }
    /// What results already kept say of `tests` at the commit `commit`: `Some(true)` failed there, `Some(false)` did
    /// not, `None` nothing is kept. Only results of a clean tree at that very commit answer. The default keeps none.
    fn stored_red(&self, _commit: &str, tests: &[TestIdentity]) -> Vec<Option<bool>> {
        vec![None; tests.len()]
    }
    /// The fingerprint of the machine the checks run on (`None`: it cannot be read, so no record is used or
    /// written). The default has none, so a port that keeps no records never reuses.
    fn environment(&self) -> Option<String> {
        None
    }
    /// The branch point of `tip`: the commit where it left the project's trunk, its merge base with the trunk tip.
    /// A red check is rerun there to tell what the branch introduced from what the trunk already had. The default
    /// cannot read one, so every red check of such a port is `incomplete`.
    fn branch_point(&self, _tip: &str) -> Result<String, String> {
        Err("this port reads no branch point".to_string())
    }
    /// The recorded green run of exactly `key`, from this machine or any peer whose records reached it.
    fn recorded_green(&self, _key: &CheckKey) -> Option<Reused> {
        None
    }
    /// Records that every check of `key` passed. Best effort: a record that cannot be written costs only a later rerun.
    fn record_green(&self, _key: &CheckKey) {}
}

/// What a green check run is recorded and found by: its [`inputs_of`], the project's `release.checks` (as the JSON
/// text of the argv lists) and the environment fingerprint. A run of other inputs, list or environment never matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckKey {
    /// [`inputs_of`] the checked commit.
    pub inputs: String,
    pub checks: String,
    pub env: String,
}

/// The original run a reused result stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reused {
    pub machine: String,
    pub at: String,
}

/// The machine fingerprint a check result is only valid under: operating system, architecture and the compiler and
/// runtime versions the checks build and test with. `None` when a version cannot be read.
pub fn environment_fingerprint() -> Option<String> {
    let version = |mut command: std::process::Command| -> Option<String> {
        let out = command
            .arg("--version")
            .output()
            .ok()
            .filter(|out| out.status.success())?;
        let text = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (!text.is_empty()).then_some(text)
    };
    Some(format!(
        "{} {} | {} | node {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        version(std::process::Command::new("rustc"))?,
        version(std::process::Command::new("node"))?
    ))
}

/// The files `verify.regenerate.files` declares, out of the `data` of `fgos config show --path verify.regenerate.files
/// --json` (`{value: [...]}`, a leaf possibly given as `{value: x}` with its provenance). Empty when none.
pub fn regenerate_files(answer: &Value) -> Vec<String> {
    fn text(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.clone()),
            Value::Object(object) => object.get("value").and_then(text),
            _ => None,
        }
    }
    let mut value = answer.get("value").unwrap_or(answer);
    while let Some(inner) = value.as_object().and_then(|o| o.get("value")) {
        value = inner;
    }
    value
        .as_array()
        .map(|list| list.iter().filter_map(text).collect())
        .unwrap_or_default()
}

/// Where a red check of a checks-only run came from, judged against the branch point of the checked tip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The branch caused it: the check is green at the branch point, or red there without every failing name the
    /// tip reports.
    Introduced,
    /// The trunk already had it: the check is red at the branch point too, with every failing name the tip reports
    /// (at least one).
    Inherited,
    /// The check could not be run on the tip at all.
    Environment,
    /// No comparison could be made: the branch point could not be read or checked out, the check could not run
    /// there, or it is red on both sides without naming a failing test.
    Incomplete,
}

impl Origin {
    pub fn as_str(self) -> &'static str {
        match self {
            Origin::Introduced => "introduced",
            Origin::Inherited => "inherited",
            Origin::Environment => "environment",
            Origin::Incomplete => "incomplete",
        }
    }
}

/// The tests a report names as failed, each once.
fn failing_of(read: &CheckRead) -> Vec<TestIdentity> {
    match read {
        CheckRead::Reported(report) => report.names.failing.clone(),
        CheckRead::Unreported | CheckRead::Invalid(_) => Vec::new(),
    }
}

/// The names to show for `tests`: a test's own name, else its suite; each once.
fn names_of(tests: &[TestIdentity]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for test in tests {
        let name = if test.name.is_empty() {
            &test.suite
        } else {
            &test.name
        };
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    names
}

/// One check of a checks-only run: its argv and how it ended (`exit` is `None` when it could not be run, with `error`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub argv: Vec<String>,
    pub exit: Option<i32>,
    pub error: Option<String>,
    /// The log the check wrote to; set on a red check only.
    pub log: Option<PathBuf>,
    /// What the check's own report file says.
    pub report: CheckRead,
    /// Where the check's red came from; set on a red check only.
    pub origin: Option<Origin>,
}

impl CheckResult {
    /// The tests the check's report names as failed.
    pub fn failing(&self) -> Vec<TestIdentity> {
        failing_of(&self.report)
    }

    /// [`CheckResult::failing`] as names to show.
    pub fn failing_names(&self) -> Vec<String> {
        names_of(&self.failing())
    }

    /// Whether [`CheckResult::failing`] stands for all of a red check's failure: the report says so and names a
    /// test. A check that wrote none names nothing.
    pub fn names_whole_failure(&self) -> bool {
        matches!(&self.report, CheckRead::Reported(report)
            if report.names_are_whole_failure && !report.names.failing.is_empty())
    }
}

/// What a checks-only run answers: every check with its result, green only when every one exited 0, and no new red
/// when every check is green or its red is inherited from the branch point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckReport {
    pub green: bool,
    pub no_new_red: bool,
    /// The committed tip the checks ran against (`None` when there were no checks, so nothing was checked out).
    pub tip: Option<String>,
    pub checks: Vec<CheckResult>,
    pub note: Option<String>,
    /// The kept check checkout path when `RunOptions::keep_checkout` kept one (`None` otherwise).
    pub checkout: Option<PathBuf>,
    /// Set when no check ran here: the report is a recorded green run of the same tip, checks and environment,
    /// and this names the machine and instant of the run it stands for.
    pub reused: Option<Reused>,
}

impl CheckReport {
    pub fn to_value(&self) -> Value {
        let checks: Vec<Value> = self
            .checks
            .iter()
            .map(|check| {
                let mut entry = json!({"argv": check.argv, "exit": check.exit});
                if let Some(error) = &check.error {
                    entry["error"] = json!(error);
                }
                if let Some(log) = &check.log {
                    entry["log"] = json!(log);
                }
                let failing = check.failing_names();
                if check.exit != Some(0) && !failing.is_empty() {
                    entry["failing"] = json!(failing);
                }
                if let Some(origin) = check.origin {
                    entry["origin"] = json!(origin.as_str());
                }
                entry
            })
            .collect();
        let mut value = json!({"green": self.green, "noNewRed": self.no_new_red, "checks": checks});
        if let Some(tip) = &self.tip {
            value["tip"] = json!(tip);
        }
        if let Some(note) = &self.note {
            value["note"] = json!(note);
        }
        if let Some(checkout) = &self.checkout {
            value["checkout"] = json!(checkout);
        }
        if let Some(reused) = &self.reused {
            value["reused"] = json!({"machine": reused.machine, "at": reused.at});
        }
        value
    }
}

/// The project's `checks`, each argv with no shell, run in a check checkout of the worktree's committed `HEAD` (the
/// checkout `release run` uses, carrying the committed `.fgos`) and removed afterwards however the checks ended
/// unless `options.keep_checkout` is true (in which case its path is returned in [`CheckReport::checkout`]).
/// Edits not committed in `worktree` are not checked. All checks run so the report names every red one. An empty
/// list is green with a note and makes no checkout. A recipe that cannot be read, a tip that cannot be resolved or a
/// checkout that cannot be made is the `Err`; a checkout that cannot be removed is named in the report's note. When a
/// check is red, the tip's checkout is removed first and each red check gets its [`Origin`] from the branch point
/// (see `mark_origins`): only red checks rerun there, once; a green check never does.
pub fn run_checks_in(
    ports: &dyn CheckPorts,
    worktree: &Path,
    options: RunOptions,
) -> Result<CheckReport, String> {
    let recipe = ports
        .recipe()
        .and_then(|value| Recipe::from_value(&value))
        .map_err(|why| format!("recipe-invalid: {why}"))?;
    if recipe.checks.is_empty() {
        return Ok(CheckReport {
            green: true,
            no_new_red: true,
            tip: None,
            checks: vec![],
            note: Some("the project declares no checks".to_string()),
            checkout: None,
            reused: None,
        });
    }
    let tip = ports
        .head_tip(worktree)
        .map_err(|why| format!("check-checkout-failed: {why}"))?;
    let key = ports.environment().map(|env| CheckKey {
        inputs: inputs_of(ports, &tip),
        checks: json!(recipe.checks).to_string(),
        env,
    });
    if let Some(reused) = key
        .as_ref()
        .filter(|_| !options.no_reuse && !options.keep_checkout)
        .and_then(|key| ports.recorded_green(key))
    {
        return Ok(CheckReport {
            green: true,
            no_new_red: true,
            tip: Some(tip),
            checks: recipe
                .checks
                .iter()
                .map(|argv| CheckResult {
                    argv: argv.clone(),
                    exit: Some(0),
                    error: None,
                    log: None,
                    report: CheckRead::Unreported,
                    origin: None,
                })
                .collect(),
            note: Some(format!(
                "reused: these checks passed on machine {} at {} for the same inputs, these checks and this environment; \
                 nothing ran here (--no-reuse runs them again)",
                reused.machine, reused.at
            )),
            checkout: None,
            reused: Some(reused),
        });
    }
    let checkout = ports
        .make_check_checkout(&tip)
        .map_err(|why| format!("check-checkout-failed: {why}"))?;
    let guard = CheckoutGuard::new(ports, checkout.clone(), &tip, options.keep_checkout);
    let mut checks = run_listed(
        ports,
        &recipe.checks,
        guard.path(),
        recipe.parallel_checks,
        &[],
    );
    let removal_err = guard.finish();
    let green = checks.iter().all(|check| check.exit == Some(0));
    if let (true, Some(key)) = (green, &key) {
        ports.record_green(key);
    }
    let mut notes: Vec<String> = removal_err
        .map(|why| {
            format!(
                "the check checkout at {} was not removed: {why}",
                checkout.display()
            )
        })
        .into_iter()
        .collect();
    if !green {
        notes.extend(mark_origins(
            ports,
            &tip,
            &mut checks,
            key.as_ref(),
            options,
            recipe.parallel_checks,
        ));
    }
    let no_new_red = checks
        .iter()
        .all(|check| check.exit == Some(0) || check.origin == Some(Origin::Inherited));
    Ok(CheckReport {
        green,
        no_new_red,
        tip: Some(tip),
        checks,
        note: (!notes.is_empty()).then(|| notes.join("; ")),
        checkout: options.keep_checkout.then_some(checkout),
        reused: None,
    })
}

/// Runs `checks` in `dir`, side by side when `parallel` and there is more than one, each with a report file of its
/// own. `only` holds, per check, the tests it is narrowed to (none for a check without an entry). Side by side the
/// checks get the union, and only when every one of them has tests.
fn run_listed(
    ports: &dyn CheckPorts,
    checks: &[Vec<String>],
    dir: &Path,
    parallel: bool,
    only: &[Vec<TestIdentity>],
) -> Vec<CheckResult> {
    let together = parallel && checks.len() > 1;
    let reports = Reports::new();
    let files: Vec<PathBuf> = checks.iter().map(|_| reports.file()).collect();
    let only_of = |i: usize| only.get(i).map_or(&[][..], Vec::as_slice);
    let mut results = if together {
        let mut union: Vec<TestIdentity> = Vec::new();
        if (0..checks.len()).all(|i| !only_of(i).is_empty()) {
            for test in only.iter().flatten() {
                if !union.contains(test) {
                    union.push(test.clone());
                }
            }
        }
        ports
            .run_side_by_side(checks, dir, &union, &files)
            .into_iter()
            .map(Some)
            .collect()
    } else {
        vec![None; checks.len()]
    };
    checks
        .iter()
        .zip(results.iter_mut())
        .enumerate()
        .map(|(i, (argv, ran))| {
            let ran = ran
                .take()
                .unwrap_or_else(|| ports.run(argv, dir, only_of(i), &files[i]));
            let (exit, error) = match ran {
                Ok(exit) => (Some(exit), None),
                Err(why) => (None, Some(why)),
            };
            let (log, report) = red_evidence(ports, &files[i]);
            CheckResult {
                argv: argv.clone(),
                exit,
                error,
                log: log.filter(|_| exit != Some(0)),
                report,
                origin: None,
            }
        })
        .collect()
}

/// Sets the origin of every red check of `checks`, run on `tip`: the one comparison with the branch point, of
/// `release check` and of a domain pack's pre-land verify.
/// A check that could not run is `environment`. The
/// others are judged at the branch point: on a tip that is its own branch point every red is `introduced`; a recorded green run
/// of the branch point for the same checks and environment makes each red `introduced`. A red whose report does not
/// name its whole failure is `incomplete`. A test that kept results say passed at the branch point makes its check
/// `introduced`, and a check whose every failing test they say failed there is `inherited`. Otherwise only the red
/// checks run once more, narrowed to the failing tests nothing is kept of, in a check checkout of the branch point
/// removed on every path; a red there that does not name its whole failure, or that ends in another exit status than the
/// tip's when every failing test was asked for, is `incomplete`. With no branch point, or
/// with the tip's checkout kept where the branch point's would go, every red check is `incomplete`. Returns a note
/// naming why the branch point was not measured, or a checkout that was not removed.
pub fn mark_origins(
    ports: &dyn CheckPorts,
    tip: &str,
    checks: &mut [CheckResult],
    key: Option<&CheckKey>,
    options: RunOptions,
    parallel: bool,
) -> Option<String> {
    for check in checks.iter_mut().filter(|check| check.exit.is_none()) {
        check.origin = Some(Origin::Environment);
    }
    let red: Vec<usize> = (0..checks.len())
        .filter(|&i| checks[i].exit.is_some_and(|exit| exit != 0))
        .collect();
    if red.is_empty() {
        return None;
    }
    let set = |checks: &mut [CheckResult], origin: Origin| {
        for &i in &red {
            checks[i].origin = Some(origin);
        }
    };
    let base = if options.keep_checkout {
        Err("the kept check checkout holds the checkout path".to_string())
    } else {
        ports.branch_point(tip)
    };
    let base = match base {
        Ok(base) => base,
        Err(why) => {
            set(checks, Origin::Incomplete);
            return Some(format!("the branch point was not measured: {why}"));
        }
    };
    // A tip that is its own branch point has nothing to compare with: every red counts.
    if base == tip {
        set(checks, Origin::Introduced);
        return None;
    }
    let base_green = key
        .filter(|_| !options.no_reuse)
        .and_then(|key| {
            ports.recorded_green(&CheckKey {
                inputs: inputs_of(ports, &base),
                ..key.clone()
            })
        })
        .is_some();
    if base_green {
        set(checks, Origin::Introduced);
        return None;
    }
    // Names that are not the whole failure prove nothing by failing on both sides: such a red counts as it is, and
    // running it again could not change that.
    let (red, unnamed): (Vec<usize>, Vec<usize>) = red
        .into_iter()
        .partition(|&i| checks[i].names_whole_failure());
    for &i in &unnamed {
        checks[i].origin = Some(Origin::Incomplete);
    }
    let unnamed_note = (!unnamed.is_empty()).then(|| {
        "a red check names no failing test for all or part of its failure, so it was not compared with the branch point"
            .to_string()
    });
    // What is already known of the branch point is not run again.
    let mut again: Vec<Vec<TestIdentity>> = Vec::new();
    let red: Vec<usize> = red
        .into_iter()
        .filter(|&i| {
            let failing = checks[i].failing();
            let known = if options.no_reuse {
                vec![None; failing.len()]
            } else {
                ports.stored_red(&base, &failing)
            };
            if known.contains(&Some(false)) {
                checks[i].origin = Some(Origin::Introduced);
                return false;
            }
            let unknown: Vec<TestIdentity> = failing
                .into_iter()
                .zip(known)
                .filter(|(_, known)| known.is_none())
                .map(|(test, _)| test)
                .collect();
            if unknown.is_empty() {
                checks[i].origin = Some(Origin::Inherited);
                return false;
            }
            again.push(unknown);
            true
        })
        .collect();
    if red.is_empty() {
        return unnamed_note;
    }
    let checkout = match ports.make_check_checkout(&base) {
        Ok(checkout) => checkout,
        Err(why) => {
            for &i in &red {
                checks[i].origin = Some(Origin::Incomplete);
            }
            let why = format!("the branch point {base} was not checked out: {why}");
            return Some(
                unnamed_note
                    .into_iter()
                    .chain([why])
                    .collect::<Vec<_>>()
                    .join("; "),
            );
        }
    };
    let guard = CheckoutGuard::new(ports, checkout.clone(), &base, false);
    let argvs: Vec<Vec<String>> = red.iter().map(|&i| checks[i].argv.clone()).collect();
    let at_base = run_listed(ports, &argvs, guard.path(), parallel, &again);
    let removal_err = guard.finish();
    for ((&i, at_base), asked) in red.iter().zip(at_base).zip(&again) {
        let check = &mut checks[i];
        check.origin = Some(match at_base.exit {
            Some(0) => Origin::Introduced,
            None => Origin::Incomplete,
            // A base red that does not name its whole failure may have stopped before what the tip reds on.
            Some(_) if !at_base.names_whole_failure() => Origin::Incomplete,
            // Asked for every test the tip reds on, a check red for those alone ends there as it did on the tip. Another
            // exit status is a red no test name explains. A narrower question proves nothing about the status.
            Some(exit) if asked.len() == check.failing().len() && Some(exit) != check.exit => {
                Origin::Incomplete
            }
            Some(_) if asked.iter().all(|test| at_base.failing().contains(test)) => {
                Origin::Inherited
            }
            Some(_) => Origin::Introduced,
        });
    }
    let notes: Vec<String> = unnamed_note
        .into_iter()
        .chain(removal_err.map(|why| {
            format!(
                "the branch point checkout at {} was not removed: {why}",
                checkout.display()
            )
        }))
        .collect();
    (!notes.is_empty()).then(|| notes.join("; "))
}
