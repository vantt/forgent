//! Owning proof of the release rule: the order of its steps against a fixture host, with every external call a port.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use fgos_session_host::release::{
    envelope_data, failing_tests, has_unnamed_failure, merge_slot_hold, order, regenerate_files,
    release_subtree, run, run_checks_in, run_rollback, CheckKey, CheckPorts, CheckoutPorts,
    FailedRun, InputPorts, Order, Origin, Outcome, Recipe, ReleasePorts, Reused, RunOptions,
    STAGED_CHECK_ENV,
};
use serde_json::{json, Value};

const TIP: &str = "1bcb5a428aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const CHECKOUT: &str = "/work/release-check";
/// The branch point of [`TIP`] in the fixtures that have one, and where its checkout is made.
const BASE: &str = "0aaa000000000000000000000000000000000000";
const BASE_CHECKOUT: &str = "/work/release-check-base";

struct Fixture {
    record_paths: Vec<String>,
    recipe: Value,
    /// The trunk commit the last release recorded.
    released: RefCell<Option<String>>,
    /// The step the record shows as begun and never ended.
    step: RefCell<Option<String>>,
    /// Every step written, in order (`None` is a clear).
    steps_written: RefCell<Vec<Option<String>>>,
    /// The reason the merge slot reads held, on every look.
    land: Option<&'static str>,
    /// How many looks at the merge slot read free before it reads held.
    free_looks: usize,
    looks: RefCell<usize>,
    /// Argv lines that exit 2 (`fgctl`: activated, but not ready).
    not_ready: Vec<&'static str>,
    /// Argv lines that exit non-zero.
    failing: Vec<&'static str>,
    /// Argv lines that cannot be started at all.
    unrunnable: Vec<&'static str>,
    /// Argv lines that panic inside `ports.run`.
    panics: Vec<&'static str>,
    /// The owner question cannot be filed.
    ask_fails: bool,
    ran: RefCell<Vec<String>>,
    asked: RefCell<Vec<String>>,
    reports: RefCell<Vec<String>>,
    logs: RefCell<Vec<String>>,
    /// Every merge-slot look, checkout made or removed and argv run, in order, with the directory it ran in.
    events: RefCell<Vec<String>>,
    /// The check checkout cannot be made.
    make_fails: bool,
    /// The check checkout cannot be removed.
    remove_fails: bool,
    /// The environment each argv ran with beyond the inherited one, by argv line.
    envs: RefCell<Vec<ArgvEnv>>,
}

/// One argv line with the environment it ran with.
type ArgvEnv = (String, Vec<(String, String)>);

impl Fixture {
    fn with(recipe: Value) -> Fixture {
        Fixture {
            recipe,
            released: RefCell::default(),
            step: RefCell::default(),
            steps_written: RefCell::default(),
            land: None,
            free_looks: 0,
            looks: RefCell::default(),
            not_ready: vec![],
            failing: vec![],
            unrunnable: vec![],
            panics: vec![],
            ask_fails: false,
            ran: RefCell::default(),
            asked: RefCell::default(),
            reports: RefCell::default(),
            logs: RefCell::default(),
            events: RefCell::default(),
            make_fails: false,
            remove_fails: false,
            record_paths: Vec::new(),
            envs: RefCell::default(),
        }
    }
}

impl InputPorts for Fixture {
    fn record_paths(&self) -> Result<Vec<String>, String> {
        Ok(self.record_paths.clone())
    }
    fn tracked_files(&self, commit: &str) -> Result<Vec<String>, String> {
        let file = |id: &str, path: &str| format!("100644 blob {id}\t{path}");
        let tree = |code: &str, note: &str| {
            Ok(vec![
                file(note, "notes/a.md"),
                file(note, "index.md"),
                file(code, "src/a.rs"),
            ])
        };
        match commit {
            TIP => tree("1", "2"),
            "records" => tree("1", "1"),
            "code" => tree("0", "1"),
            _ => Err("unknown commit".into()),
        }
    }
}

impl CheckoutPorts for Fixture {
    fn make_check_checkout(&self, tip: &str) -> Result<PathBuf, String> {
        self.events.borrow_mut().push(format!("make {tip}"));
        if self.make_fails {
            return Err("no room for a checkout".into());
        }
        Ok(PathBuf::from(if tip == TIP {
            CHECKOUT
        } else {
            BASE_CHECKOUT
        }))
    }
    fn remove_check_checkout(&self, path: &Path, tip: &str) -> Result<(), String> {
        self.events
            .borrow_mut()
            .push(format!("remove {} {tip}", path.display()));
        if self.remove_fails {
            return Err("worktree-dirty-preserved".into());
        }
        Ok(())
    }
}

impl ReleasePorts for Fixture {
    fn recipe(&self) -> Result<Value, String> {
        Ok(self.recipe.clone())
    }
    fn trunk_tip(&self) -> Result<String, String> {
        Ok(format!("{TIP}\n"))
    }
    fn released_commit(&self) -> Result<Option<String>, String> {
        Ok(self.released.borrow().clone())
    }
    fn record_released(&self, commit: &str) -> Result<(), String> {
        *self.released.borrow_mut() = Some(commit.to_string());
        Ok(())
    }
    fn step(&self) -> Result<Option<String>, String> {
        Ok(self.step.borrow().clone())
    }
    fn set_step(&self, step: Option<&str>) -> Result<(), String> {
        *self.step.borrow_mut() = step.map(String::from);
        self.steps_written.borrow_mut().push(step.map(String::from));
        Ok(())
    }
    fn land_in_progress(&self) -> Result<Option<String>, String> {
        let look = *self.looks.borrow();
        *self.looks.borrow_mut() += 1;
        self.events.borrow_mut().push("look".into());
        Ok(if look < self.free_looks {
            None
        } else {
            self.land.map(String::from)
        })
    }
    fn run(&self, argv: &[String], dir: Option<&Path>) -> Result<i32, String> {
        let line = argv.join(" ");
        self.events.borrow_mut().push(format!(
            "run {line} in {}",
            dir.map_or("root".to_string(), |dir| dir.display().to_string())
        ));
        self.ran.borrow_mut().push(line.clone());
        if self.panics.contains(&line.as_str()) {
            panic!("check port panicked on {line}");
        }
        if self.unrunnable.contains(&line.as_str()) {
            return Err("no such program".into());
        }
        if self.not_ready.contains(&line.as_str()) {
            return Ok(2);
        }
        Ok(i32::from(self.failing.contains(&line.as_str())))
    }
    fn run_with_env(
        &self,
        argv: &[String],
        dir: Option<&Path>,
        env: &[(String, String)],
    ) -> Result<i32, String> {
        self.envs.borrow_mut().push((argv.join(" "), env.to_vec()));
        self.run(argv, dir)
    }
    fn run_side_by_side(
        &self,
        checks: &[Vec<String>],
        dir: &Path,
        env: &[(String, String)],
    ) -> Vec<Result<i32, String>> {
        self.events
            .borrow_mut()
            .push(format!("side by side {}", checks.len()));
        checks
            .iter()
            .map(|argv| self.run_with_env(argv, Some(dir), env))
            .collect()
    }
    fn make_stage_dir(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from("/stage"))
    }
    fn remove_stage_dir(&self, _path: &Path) {}
    fn ask_owner(&self, apply: &[String]) -> Result<String, String> {
        self.asked.borrow_mut().push(apply.join(" "));
        if self.ask_fails {
            Err("route-refused: no route".into())
        } else {
            Ok("q-1".into())
        }
    }
    fn report(&self, line: &str) {
        self.reports.borrow_mut().push(line.to_string());
    }
    fn log(&self, line: &str) {
        self.logs.borrow_mut().push(line.to_string());
    }
}

fn reversible() -> Value {
    json!({
        "reversible": true,
        "checks": [["check", "one"], ["check", "two"]],
        "apply": ["fixture-fgctl", "upgrade"],
        "probe": ["probe"],
        "rollback": ["fixture-fgctl", "repair"]
    })
}

#[test]
fn a_recipe_without_apply_answers_no_recipe_and_runs_nothing() {
    for recipe in [Value::Null, json!({}), json!({"checks": [["x"]]})] {
        let fixture = Fixture::with(recipe);
        assert_eq!(
            run(&fixture, RunOptions::default()).outcome,
            Outcome::NoRecipe
        );
        assert!(fixture.ran.borrow().is_empty());
    }
}

#[test]
fn a_trunk_tip_equal_to_the_recorded_release_is_nothing_new_and_no_record_counts_as_new() {
    let fixture = Fixture::with(reversible());
    *fixture.released.borrow_mut() = Some(TIP.to_string());
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::NothingNew
    );
    assert!(fixture.ran.borrow().is_empty());
    assert!(fixture.reports.borrow().is_empty());

    // A record naming another commit is a trunk that moved on.
    let fixture = Fixture::with(reversible());
    *fixture.released.borrow_mut() = Some("0000000".to_string());
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );

    // No record at all: the trunk is new.
    assert_eq!(
        run(&Fixture::with(reversible()), RunOptions::default()).outcome,
        Outcome::Released
    );
}

#[test]
fn the_checks_carry_the_commit_the_last_release_recorded_as_their_base_and_none_without_a_record() {
    let base_of = |check: &str, fixture: &Fixture| {
        fixture
            .envs
            .borrow()
            .iter()
            .find(|(line, _)| line == check)
            .map(|(_, env)| env.clone())
    };
    let want = vec![("FGOS_RELEASE_BASE".to_string(), "0123abc".to_string())];

    let fixture = Fixture::with(reversible());
    *fixture.released.borrow_mut() = Some("0123abc\n".to_string());
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );
    assert_eq!(base_of("check one", &fixture), Some(want.clone()));
    assert_eq!(base_of("check two", &fixture), Some(want));

    // No release on record: the base stays unnamed and the checks run as plain argv.
    let fixture = Fixture::with(reversible());
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );
    assert_eq!(base_of("check one", &fixture), None);
    assert!(fixture.ran.borrow().iter().any(|line| line == "check one"));
}

#[test]
fn a_released_outcome_records_the_trunk_commit_it_put_in_place() {
    let fixture = Fixture::with(reversible());
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );
    assert_eq!(fixture.released.borrow().as_deref(), Some(TIP));
    // The same trunk is then nothing new.
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::NothingNew
    );

    // A rolled-back release records nothing.
    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["probe"];
    assert!(matches!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::RolledBack { .. }
    ));
    assert_eq!(*fixture.released.borrow(), None);
}

#[test]
fn a_land_holding_the_merge_slot_refuses_the_release_and_reports_it() {
    let mut fixture = Fixture::with(reversible());
    fixture.land = Some("a land holds the merge slot");
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::LandInProgress {
            reason: "a land holds the merge slot".into()
        }
    );
    assert!(fixture.ran.borrow().is_empty());
    assert_eq!(fixture.reports.borrow().len(), 1);
    assert!(fixture.reports.borrow()[0].contains("merge slot"));
}

#[test]
fn a_land_that_takes_the_slot_during_the_checks_stops_the_release_before_apply() {
    let mut fixture = Fixture::with(reversible());
    fixture.land = Some("a land holds the merge slot");
    fixture.free_looks = 1;
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "land-in-progress"
    );
    assert_eq!(*fixture.ran.borrow(), ["check one", "check two"]);
    assert!(fixture.steps_written.borrow().is_empty());
}

#[test]
fn every_outcome_that_changed_or_refused_something_reports_to_the_owner() {
    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["check one"];
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "checks-failed"
    );
    assert_eq!(fixture.reports.borrow().len(), 1);

    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["probe", "fixture-fgctl repair"];
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "rollback-failed"
    );
    assert_eq!(fixture.reports.borrow().len(), 1);

    let mut fixture = Fixture::with(reversible());
    *fixture.step.borrow_mut() = Some("applying".into());
    fixture.failing = vec!["fixture-fgctl repair"];
    assert_eq!(run_rollback(&fixture).code(), "rollback-failed");
    assert_eq!(fixture.reports.borrow().len(), 1);

    // Nothing changed: no report.
    let fixture = Fixture::with(reversible());
    *fixture.released.borrow_mut() = Some(TIP.to_string());
    run(&fixture, RunOptions::default());
    assert!(fixture.reports.borrow().is_empty());
}

#[test]
fn a_question_that_cannot_be_filed_goes_to_the_log_not_to_the_question_route() {
    let mut recipe = reversible();
    recipe["reversible"] = json!(false);
    let mut fixture = Fixture::with(recipe);
    fixture.ask_fails = true;
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "ask-failed"
    );
    assert!(fixture.reports.borrow().is_empty());
    let logs = fixture.logs.borrow();
    assert_eq!(logs.len(), 1);
    assert!(logs[0].contains("ask-failed") && logs[0].contains("no route"));
}

#[test]
fn the_first_failing_check_refuses_the_release_before_anything_is_applied() {
    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["check two"];
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::ChecksFailed {
            argv: vec!["check".into(), "two".into()],
            exit: 1,
            log: None,
            failing: vec![]
        }
    );
    assert_eq!(*fixture.ran.borrow(), ["check one", "check two"]);
}

/// Owns `parallelChecks` in a release run. No other test hands the checks to the side-by-side port, or shows that
/// every check runs to its end, that the first red one in recipe order ends the run, and that the stage waits for all.
#[test]
fn parallel_checks_all_start_together_the_first_red_in_recipe_order_ends_the_run_and_the_stage_waits_for_all(
) {
    let mut recipe = reversible();
    recipe["parallelChecks"] = json!(true);
    recipe["stage"] = json!([["stage", "it"]]);
    let mut fixture = Fixture::with(recipe.clone());
    fixture.failing = vec!["check one"];
    let outcome = run(&fixture, RunOptions::default()).outcome;
    assert_eq!(outcome.code(), "checks-failed");
    assert!(matches!(outcome, Outcome::ChecksFailed { argv, .. } if argv == ["check", "one"]));
    assert!(fixture
        .events
        .borrow()
        .contains(&"side by side 2".to_string()));
    assert_eq!(
        *fixture.ran.borrow(),
        ["check one", "check two"],
        "the green check still runs to its end; no stage"
    );

    let fixture = Fixture::with(recipe);
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "released"
    );
    assert_eq!(
        fixture.ran.borrow()[..3],
        ["check one", "check two", "stage it"],
        "the stage runs only after both checks"
    );
}

/// Owns the directory every step runs in. No other test observes the directory an argv ran in or the checkout's
/// life, so none proves where the checks run: in a checkout of the tip made after the merge-slot look and removed
/// right after the last check that ran, while apply, probe and rollback run from the project root.
#[test]
fn the_checks_run_in_a_checkout_of_the_tip_made_before_them_and_removed_after_them_and_nothing_else_does(
) {
    let make = format!("make {TIP}");
    let remove = format!("remove {CHECKOUT} {TIP}");

    // Every check passes: made after the first look, removed before the second look and the apply.
    let fixture = Fixture::with(reversible());
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );
    assert_eq!(
        *fixture.events.borrow(),
        [
            "look".to_string(),
            make.clone(),
            format!("run check one in {CHECKOUT}"),
            format!("run check two in {CHECKOUT}"),
            remove.clone(),
            "look".to_string(),
            "run fixture-fgctl upgrade in root".to_string(),
            "run probe in root".to_string(),
        ]
    );

    // The first failing check ends the checks; the checkout is still removed.
    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["check one"];
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "checks-failed"
    );
    assert_eq!(
        *fixture.events.borrow(),
        [
            "look".to_string(),
            make.clone(),
            format!("run check one in {CHECKOUT}"),
            remove.clone(),
        ]
    );

    // A check that cannot be started ends as not run; the checkout is still removed and nothing later runs.
    let mut fixture = Fixture::with(reversible());
    fixture.unrunnable = vec!["check one"];
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "check-not-run"
    );
    assert_eq!(
        *fixture.events.borrow(),
        [
            "look".to_string(),
            make.clone(),
            format!("run check one in {CHECKOUT}"),
            remove.clone(),
        ]
    );
    assert!(fixture.steps_written.borrow().is_empty());

    // A rollback after a failed probe runs from the root too.
    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["probe"];
    run(&fixture, RunOptions::default());
    assert_eq!(
        fixture.events.borrow().last().map(String::as_str),
        Some("run fixture-fgctl repair in root")
    );
    let fixture = Fixture::with(reversible());
    *fixture.step.borrow_mut() = Some("applying".into());
    run_rollback(&fixture);
    assert_eq!(
        *fixture.events.borrow(),
        ["run fixture-fgctl repair in root"]
    );

    // No checks: no checkout.
    let mut recipe = reversible();
    recipe["checks"] = json!([]);
    let fixture = Fixture::with(recipe);
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );
    assert!(fixture
        .events
        .borrow()
        .iter()
        .all(|event| !event.starts_with("make") && !event.starts_with("remove")));

    // A checkout that cannot be made refuses the release with nothing run.
    let mut fixture = Fixture::with(reversible());
    fixture.make_fails = true;
    let outcome = run(&fixture, RunOptions::default()).outcome;
    assert_eq!(outcome.code(), "check-checkout-failed");
    assert!(!outcome.is_answer());
    assert!(fixture.ran.borrow().is_empty());
    assert_eq!(*fixture.events.borrow(), ["look".to_string(), make]);
    assert_eq!(fixture.reports.borrow().len(), 1);
    assert!(fixture.reports.borrow()[0].contains("no room for a checkout"));

    // A checkout that cannot be removed is reported and logged; the outcome stands.
    let mut fixture = Fixture::with(reversible());
    fixture.remove_fails = true;
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );
    let expected = format!(
        "the release check checkout at {CHECKOUT} was not removed: worktree-dirty-preserved"
    );
    assert!(fixture.reports.borrow().contains(&expected));
    assert_eq!(*fixture.logs.borrow(), [expected]);
    let mut fixture = Fixture::with(reversible());
    fixture.remove_fails = true;
    fixture.failing = vec!["check two"];
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "checks-failed"
    );
    assert_eq!(fixture.reports.borrow().len(), 2);
}

#[test]
fn an_irreversible_recipe_files_a_question_with_the_apply_argv_and_applies_nothing() {
    let mut recipe = reversible();
    recipe["reversible"] = json!(false);
    let fixture = Fixture::with(recipe);
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Asked {
            question: "q-1".into()
        }
    );
    assert_eq!(*fixture.asked.borrow(), ["fixture-fgctl upgrade"]);
    assert_eq!(*fixture.ran.borrow(), ["check one", "check two"]);
    assert_eq!(*fixture.released.borrow(), None);
}

#[test]
fn a_rollback_that_activated_but_is_not_ready_counts_as_rolled_back_with_the_reason() {
    let mut recipe = reversible();
    recipe["rollback"] = json!(["fgctl", "repair"]);
    let mut fixture = Fixture::with(recipe.clone());
    fixture.failing = vec!["probe"];
    fixture.not_ready = vec!["fgctl repair"];
    match run(&fixture, RunOptions::default()).outcome {
        Outcome::RolledBack { reason } => {
            assert!(reason.contains("probe exited 1"), "{reason}");
            assert!(reason.contains("not all ok"), "{reason}");
        }
        other => panic!("expected rolled back, got {other:?}"),
    }

    let mut fixture = Fixture::with(recipe);
    *fixture.step.borrow_mut() = Some("applying".into());
    fixture.not_ready = vec!["fgctl repair"];
    assert_eq!(run_rollback(&fixture).code(), "rolled-back");
}

#[test]
fn exit_two_from_a_rollback_is_rolled_back_only_when_the_command_is_fgctl() {
    for (program, code, line) in [
        ("fgctl", "rolled-back", "fgctl repair"),
        ("make", "rollback-failed", "make repair"),
    ] {
        let mut recipe = reversible();
        recipe["rollback"] = json!([program, "repair"]);
        let mut fixture = Fixture::with(recipe.clone());
        fixture.failing = vec!["probe"];
        fixture.not_ready = vec![line];
        assert_eq!(run(&fixture, RunOptions::default()).outcome.code(), code);

        let mut fixture = Fixture::with(recipe);
        *fixture.step.borrow_mut() = Some("applying".into());
        fixture.not_ready = vec![line];
        assert_eq!(run_rollback(&fixture).code(), code);
    }
}

#[test]
fn a_passing_probe_releases_and_a_failing_probe_runs_the_rollback() {
    let fixture = Fixture::with(reversible());
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::Released
    );
    assert_eq!(
        *fixture.ran.borrow(),
        ["check one", "check two", "fixture-fgctl upgrade", "probe"]
    );
    assert_eq!(fixture.reports.borrow().len(), 1);

    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["probe"];
    assert!(matches!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::RolledBack { .. }
    ));
    assert_eq!(
        fixture.ran.borrow().last().map(String::as_str),
        Some("fixture-fgctl repair")
    );
    assert_eq!(fixture.reports.borrow().len(), 1);

    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["fixture-fgctl upgrade"];
    assert!(matches!(
        run(&fixture, RunOptions::default()).outcome,
        Outcome::RolledBack { .. }
    ));
}

#[test]
fn the_step_in_progress_is_recorded_before_apply_and_probe_and_cleared_on_every_terminal_outcome() {
    let fixture = Fixture::with(reversible());
    run(&fixture, RunOptions::default());
    assert_eq!(
        *fixture.steps_written.borrow(),
        [Some("applying".into()), Some("probing".into()), None]
    );
    assert_eq!(*fixture.step.borrow(), None);

    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["probe", "fixture-fgctl repair"];
    assert_eq!(
        run(&fixture, RunOptions::default()).outcome.code(),
        "rollback-failed"
    );
    assert_eq!(*fixture.step.borrow(), None);

    // A run that never reached apply leaves another run's step alone.
    let mut fixture = Fixture::with(reversible());
    *fixture.step.borrow_mut() = Some("applying".into());
    fixture.failing = vec!["check one"];
    run(&fixture, RunOptions::default());
    assert_eq!(*fixture.step.borrow(), Some("applying".into()));
}

#[test]
fn the_rollback_path_refuses_without_a_step_in_flight_and_otherwise_runs_only_the_rollback() {
    let fixture = Fixture::with(reversible());
    assert_eq!(run_rollback(&fixture).code(), "no-release-in-flight");
    assert!(fixture.ran.borrow().is_empty());

    for step in ["applying", "probing"] {
        let fixture = Fixture::with(reversible());
        *fixture.step.borrow_mut() = Some(step.into());
        assert!(matches!(run_rollback(&fixture), Outcome::RolledBack { .. }));
        assert_eq!(*fixture.ran.borrow(), ["fixture-fgctl repair"]);
        assert_eq!(*fixture.step.borrow(), None);
    }

    let fixture = Fixture::with(Value::Null);
    *fixture.step.borrow_mut() = Some("applying".into());
    assert_eq!(run_rollback(&fixture), Outcome::NoRecipe);
}

#[test]
fn a_malformed_recipe_is_refused_by_name() {
    for recipe in [
        json!({"apply": "upgrade"}),
        json!({"reversible": true, "apply": ["a"]}),
        json!({"apply": ["a"], "shell": "x"}),
        json!({"checks": [[]]}),
        json!({"reversible": false, "stage": [["tar"]], "apply": ["a"]}),
        json!({"stage": [["tar"]]}),
        json!({"parallelChecks": "yes", "apply": ["a"]}),
    ] {
        assert_eq!(
            run(&Fixture::with(recipe), RunOptions::default())
                .outcome
                .code(),
            "recipe-invalid"
        );
    }
    assert!(Recipe::from_value(&json!({"reversible": false, "apply": ["a"]})).is_ok());
}

#[test]
fn the_recipe_and_the_merge_slot_are_read_out_of_the_hosts_real_data_shapes() {
    // `config show --path release --json`: data {path, present, value, provenance, ...}.
    let set = json!({"path": "release", "present": true, "provenance": {"layer": "project"},
    "value": {
        "reversible": {"value": true, "file": "x"},
        "apply": {"value": ["a", "b"]},
        "rollback": ["r"]
    }});
    let recipe = Recipe::from_value(&release_subtree(&set)).unwrap();
    assert!(recipe.reversible);
    assert_eq!(recipe.apply, Some(vec!["a".into(), "b".into()]));
    let unset = json!({"path": "release", "present": false, "value": null, "provenance": null});
    assert_eq!(release_subtree(&unset), Value::Null);
    assert_eq!(
        run(
            &Fixture::with(release_subtree(&unset)),
            RunOptions::default()
        )
        .outcome,
        Outcome::NoRecipe
    );

    // `lock-status --json`: rows {name, status, instances: [{status}]}.
    let free = json!({"locks": [{"name": "merge-slot", "status": "free", "instances": [{"status": "free"}]},
        {"name": "main-checkout", "status": "held", "instances": [{"status": "held"}]}]});
    let held = json!({"locks": [{"name": "merge-slot", "status": "held", "instances": [{"status": "held"}]}]});
    let unknown = json!({"locks": [{"name": "merge-slot", "status": "unknown", "instances": [{"status": "unknown"}]}]});
    assert_eq!(merge_slot_hold(&free), None);
    assert!(merge_slot_hold(&held).unwrap().contains("holds"));
    assert!(merge_slot_hold(&unknown).unwrap().contains("unknown"));
}

#[test]
fn a_pretty_printed_envelope_is_one_value_and_a_one_line_scrap_is_not_an_answer() {
    let pretty = "{\n  \"contract\": \"fgos.v1\",\n  \"generated_at\": \"2026-11-25T00:00:00Z\",\n  \"data_hash\": \"abc\",\n  \"data\": {\n    \"path\": \"release\"\n  }\n}\n";
    assert_eq!(envelope_data(pretty).unwrap(), json!({"path": "release"}));
    assert!(envelope_data("  \"data\": {}\n}\n").is_err());
    assert!(envelope_data("{\"contract\": \"fgos.v1\"}").is_err());
}

struct CheckFixture {
    record_paths: Vec<String>,
    /// The commit the worktree's `HEAD` names.
    head: &'static str,
    recipe: Value,
    /// Argv lines that exit non-zero.
    failing: Vec<&'static str>,
    /// Argv lines that cannot be started at all.
    unrunnable: Vec<&'static str>,
    /// Argv lines that panic inside `ports.run`.
    panics: Vec<&'static str>,
    /// Every argv run, with the directory it ran in.
    ran: RefCell<Vec<(String, PathBuf)>>,
    /// The tip, checkout and removal calls, in order.
    events: RefCell<Vec<String>>,
    /// The checkout cannot be made.
    make_fails: bool,
    /// The checkout cannot be removed.
    remove_fails: bool,
    /// The worktree's tip cannot be read.
    tip_fails: bool,
    /// The text an argv line writes to the shared log when it runs.
    writes: Vec<(&'static str, &'static str)>,
    /// The shared log every check appends to.
    log: RefCell<String>,
    /// The environment fingerprint the machine reads (`None`: unreadable).
    env: Option<String>,
    /// The green runs on record; a run that ends green adds its key.
    records: RefCell<Vec<(CheckKey, Reused)>>,
    /// The branch point of the tip against the trunk (`None`: it cannot be read).
    base: Option<&'static str>,
    /// Argv lines that exit non-zero at the branch point.
    base_failing: Vec<&'static str>,
    /// Argv lines that cannot be started at the branch point.
    base_unrunnable: Vec<&'static str>,
    /// The text an argv line writes to the shared log when it runs at the branch point.
    base_writes: Vec<(&'static str, &'static str)>,
    /// Every run that was narrowed to test names: argv, directory, names.
    narrowed: RefCell<Vec<(String, PathBuf, Vec<String>)>>,
}

impl CheckFixture {
    fn with(recipe: Value) -> CheckFixture {
        CheckFixture {
            record_paths: vec![],
            head: TIP,
            recipe,
            failing: vec![],
            unrunnable: vec![],
            panics: vec![],
            ran: RefCell::default(),
            events: RefCell::default(),
            make_fails: false,
            remove_fails: false,
            tip_fails: false,
            writes: vec![],
            log: RefCell::default(),
            env: None,
            records: RefCell::default(),
            base: None,
            base_failing: vec![],
            base_unrunnable: vec![],
            base_writes: vec![],
            narrowed: RefCell::new(vec![]),
        }
    }

    /// A machine that reads its environment, so its green runs are recorded and found.
    fn recording(recipe: Value) -> CheckFixture {
        CheckFixture {
            env: Some("linux x86_64".into()),
            ..CheckFixture::with(recipe)
        }
    }
}

impl InputPorts for CheckFixture {
    fn record_paths(&self) -> Result<Vec<String>, String> {
        Ok(self.record_paths.clone())
    }
    // Every commit has its own note; only the one named `code` has other code than the rest.
    fn tracked_files(&self, commit: &str) -> Result<Vec<String>, String> {
        let code = if commit == "code" { "2" } else { "1" };
        Ok(vec![
            format!("100644 blob {commit}\tnotes/a.md"),
            format!("100644 blob {code}\tsrc/a.rs"),
        ])
    }
}

impl CheckoutPorts for CheckFixture {
    fn make_check_checkout(&self, tip: &str) -> Result<PathBuf, String> {
        self.events.borrow_mut().push(format!("make {tip}"));
        if self.make_fails {
            return Err("no room for a checkout".into());
        }
        Ok(PathBuf::from(if tip == TIP {
            CHECKOUT
        } else {
            BASE_CHECKOUT
        }))
    }
    fn remove_check_checkout(&self, path: &Path, tip: &str) -> Result<(), String> {
        self.events
            .borrow_mut()
            .push(format!("remove {} {tip}", path.display()));
        if self.remove_fails {
            return Err("worktree-dirty-preserved".into());
        }
        Ok(())
    }
    fn log_path(&self) -> Option<PathBuf> {
        Some(PathBuf::from("/work/run.log"))
    }
    fn log_len(&self) -> u64 {
        self.log.borrow().len() as u64
    }
    fn log_reader(&self, from: u64) -> Option<Box<dyn std::io::BufRead>> {
        let tail = self.log.borrow().as_bytes()[from as usize..].to_vec();
        Some(Box::new(std::io::Cursor::new(tail)))
    }
}

impl CheckPorts for CheckFixture {
    fn head_tip(&self, worktree: &Path) -> Result<String, String> {
        self.events
            .borrow_mut()
            .push(format!("tip of {}", worktree.display()));
        if self.tip_fails {
            return Err("no tip".into());
        }
        Ok(self.head.to_string())
    }
    fn recipe(&self) -> Result<Value, String> {
        Ok(self.recipe.clone())
    }
    fn run(&self, argv: &[String], dir: &Path, only_tests: &[String]) -> Result<i32, String> {
        let line = argv.join(" ");
        if !only_tests.is_empty() {
            self.narrowed
                .borrow_mut()
                .push((line.clone(), dir.to_path_buf(), only_tests.to_vec()));
        }
        self.ran
            .borrow_mut()
            .push((line.clone(), dir.to_path_buf()));
        if self.panics.contains(&line.as_str()) {
            panic!("check port panicked on {line}");
        }
        let at_base = dir == Path::new(BASE_CHECKOUT);
        let (failing, unrunnable, writes) = if at_base {
            (&self.base_failing, &self.base_unrunnable, &self.base_writes)
        } else {
            (&self.failing, &self.unrunnable, &self.writes)
        };
        if unrunnable.contains(&line.as_str()) {
            return Err("no such program".into());
        }
        for (argv, text) in writes {
            if *argv == line {
                self.log.borrow_mut().push_str(text);
            }
        }
        Ok(i32::from(failing.contains(&line.as_str())))
    }
    fn run_side_by_side(
        &self,
        checks: &[Vec<String>],
        dir: &Path,
        only_tests: &[String],
    ) -> Vec<Result<i32, String>> {
        self.events
            .borrow_mut()
            .push(format!("side by side {}", checks.len()));
        checks
            .iter()
            .map(|argv| self.run(argv, dir, only_tests))
            .collect()
    }
    fn environment(&self) -> Option<String> {
        self.env.clone()
    }
    fn branch_point(&self, tip: &str) -> Result<String, String> {
        self.events
            .borrow_mut()
            .push(format!("branch point of {tip}"));
        self.base
            .map(String::from)
            .ok_or_else(|| "no trunk".to_string())
    }
    fn recorded_green(&self, key: &CheckKey) -> Option<Reused> {
        self.records
            .borrow()
            .iter()
            .find(|(recorded, _)| recorded == key)
            .map(|(_, reused)| reused.clone())
    }
    fn record_green(&self, key: &CheckKey) {
        self.records.borrow_mut().push((
            key.clone(),
            Reused {
                machine: "machine-here".into(),
                at: "2026-12-15T00:00:00.000Z".into(),
            },
        ));
    }
}

#[test]
fn a_green_checks_only_run_is_recorded_and_the_next_run_of_the_same_key_reuses_it_without_a_checkout(
) {
    let fixture = CheckFixture::recording(reversible());
    let first = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(first.green && first.reused.is_none());
    assert_eq!(fixture.records.borrow().len(), 1);

    let ran_before = fixture.ran.borrow().len();
    let second = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(second.green);
    assert_eq!(fixture.ran.borrow().len(), ran_before, "no argv ran again");
    assert_eq!(
        fixture
            .events
            .borrow()
            .iter()
            .filter(|e| e.starts_with("make "))
            .count(),
        1,
        "the reused answer made no checkout"
    );
    let value = second.to_value();
    assert_eq!(value["reused"]["machine"], "machine-here");
    assert_eq!(value["reused"]["at"], "2026-12-15T00:00:00.000Z");
    assert!(value["note"].as_str().unwrap().contains("reused"));
    assert!(second.checks.iter().all(|c| c.exit == Some(0)));
}

#[test]
fn a_red_run_is_never_recorded_and_a_changed_environment_or_check_list_runs_again() {
    let mut red = CheckFixture::recording(reversible());
    red.failing = vec!["check one"];
    let report = run_checks_in(&red, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.green);
    assert!(red.records.borrow().is_empty(), "red is never recorded");

    let fixture = CheckFixture::recording(reversible());
    run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    let recorded = fixture.records.borrow()[0].0.clone();
    for changed in [
        CheckKey {
            env: "macos aarch64".into(),
            ..recorded.clone()
        },
        CheckKey {
            checks: "[[\"other\"]]".into(),
            ..recorded.clone()
        },
        CheckKey {
            inputs: "ffff".into(),
            ..recorded.clone()
        },
    ] {
        assert_eq!(fixture.recorded_green(&changed), None);
    }

    let unreadable = CheckFixture::with(reversible());
    run_checks_in(&unreadable, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(
        unreadable.records.borrow().is_empty(),
        "an unreadable environment records and reuses nothing"
    );
}

// The record is found by what was checked, so a later commit that only recorded work reuses it.
#[test]
fn a_green_is_reused_while_only_record_paths_changed() {
    let mut fixture = CheckFixture::recording(reversible());
    fixture.record_paths = vec!["notes/".into()];
    let check = |fixture: &CheckFixture| {
        run_checks_in(fixture, Path::new("/work/wt"), RunOptions::default()).unwrap()
    };
    assert_eq!(check(&fixture).reused, None);
    fixture.head = "records";
    assert!(check(&fixture).reused.is_some());
    fixture.head = "code";
    assert_eq!(check(&fixture).reused, None);
}

#[test]
fn no_reuse_and_a_kept_checkout_run_the_checks_even_when_a_green_run_is_recorded() {
    for options in [
        RunOptions {
            no_reuse: true,
            ..RunOptions::default()
        },
        RunOptions {
            keep_checkout: true,
            ..RunOptions::default()
        },
    ] {
        let fixture = CheckFixture::recording(reversible());
        run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
        let ran_before = fixture.ran.borrow().len();
        let again = run_checks_in(&fixture, Path::new("/work/wt"), options).unwrap();
        assert!(again.reused.is_none());
        assert!(
            fixture.ran.borrow().len() > ran_before,
            "the checks ran again"
        );
    }
}

#[test]
fn a_red_check_carries_its_log_path_and_the_failing_test_names_of_its_own_output_only() {
    let mut fixture = CheckFixture::with(reversible());
    fixture.failing = vec!["check one", "check two"];
    fixture.writes = vec![
        (
            "check one",
            "not ok 3 - parses a frame\ntest a::b ... FAILED\n",
        ),
        ("check two", "not ok 1 - closes the lock\n"),
    ];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert_eq!(report.checks[0].failing, vec!["parses a frame", "a::b"]);
    assert_eq!(report.checks[1].failing, vec!["closes the lock"]);
    let value = report.to_value();
    assert_eq!(value["checks"][0]["log"], json!("/work/run.log"));
    assert_eq!(
        value["checks"][0]["failing"],
        json!(["parses a frame", "a::b"])
    );

    let mut green = CheckFixture::with(reversible());
    green.writes = vec![("check one", "not ok 1 - stale name\n")];
    let value = run_checks_in(&green, Path::new("/work/wt"), RunOptions::default())
        .unwrap()
        .to_value();
    assert!(value["checks"][0].get("log").is_none());
    assert!(value["checks"][0].get("failing").is_none());
}

/// Owns the origin of a red check and `noNewRed`: only the red checks run again, once, in a checkout of the
/// branch point made after the tip's is removed; a green check never reruns.
#[test]
fn a_red_check_is_introduced_inherited_environment_or_incomplete_by_a_rerun_of_only_the_red_checks_at_the_branch_point(
) {
    let three = || {
        let mut recipe = reversible();
        recipe["checks"] = json!([["check", "one"], ["check", "two"], ["check", "three"]]);
        recipe
    };
    let at_base = |fixture: &CheckFixture| -> Vec<String> {
        fixture
            .ran
            .borrow()
            .iter()
            .filter(|(_, dir)| dir == Path::new(BASE_CHECKOUT))
            .map(|(line, _)| line.clone())
            .collect()
    };
    let origins = |report: &fgos_session_host::release::CheckReport| -> Vec<Option<Origin>> {
        report.checks.iter().map(|check| check.origin).collect()
    };

    // Inherited: red at the base with every failing name the tip reports. Only that check reruns there.
    let mut fixture = CheckFixture::with(three());
    fixture.base = Some(BASE);
    fixture.failing = vec!["check one"];
    fixture.writes = vec![("check one", "not ok 1 - parses a frame\n")];
    fixture.base_failing = vec!["check one"];
    fixture.base_writes = vec![("check one", "not ok 1 - parses a frame\nnot ok 2 - other\n")];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.green && report.no_new_red);
    assert_eq!(origins(&report), [Some(Origin::Inherited), None, None]);
    assert_eq!(at_base(&fixture), ["check one"], "green checks never rerun");
    assert_eq!(
        report.checks[0].failing,
        ["parses a frame"],
        "the tip's own names"
    );
    assert_eq!(
        *fixture.narrowed.borrow(),
        [(
            "check one".to_string(),
            PathBuf::from(BASE_CHECKOUT),
            vec!["parses a frame".to_string()]
        )],
        "only the branch point's run is narrowed, to the tip's failing names"
    );
    assert_eq!(
        *fixture.events.borrow(),
        [
            "tip of /work/wt".to_string(),
            format!("make {TIP}"),
            format!("remove {CHECKOUT} {TIP}"),
            format!("branch point of {TIP}"),
            format!("make {BASE}"),
            format!("remove {BASE_CHECKOUT} {BASE}"),
        ]
    );
    let value = report.to_value();
    assert_eq!(value["noNewRed"], true);
    assert_eq!(value["checks"][0]["origin"], "inherited");
    assert!(value["checks"][1].get("origin").is_none());

    // Introduced: green at the base, or red there without one of the tip's failing names.
    let mut fixture = CheckFixture::with(three());
    fixture.base = Some(BASE);
    fixture.failing = vec!["check one", "check two"];
    fixture.writes = vec![
        ("check one", "not ok 1 - a\n"),
        ("check two", "not ok 1 - a\nnot ok 2 - new\n"),
    ];
    fixture.base_failing = vec!["check two"];
    fixture.base_writes = vec![("check two", "not ok 1 - a\n")];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.no_new_red);
    assert_eq!(
        origins(&report),
        [Some(Origin::Introduced), Some(Origin::Introduced), None]
    );
    assert_eq!(at_base(&fixture), ["check one", "check two"]);
    assert_eq!(report.to_value()["noNewRed"], false);

    // With no name at all there is nothing to compare: nothing runs at the branch point, and the red is never the
    // trunk's.
    let mut fixture = CheckFixture::with(three());
    fixture.base = Some(BASE);
    fixture.failing = vec!["check one"];
    fixture.base_failing = vec!["check one"];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.no_new_red);
    assert_eq!(origins(&report), [Some(Origin::Incomplete), None, None]);
    assert!(fixture.narrowed.borrow().is_empty());
    assert!(report.note.unwrap().contains("names no failing test"));
    assert!(!fixture.events.borrow().contains(&format!("make {BASE}")));

    // A list that reached the cap, or holds a name that may be cut, is not known to be the whole failure: a new
    // failure could hide behind it, so such a red is never the trunk's and nothing runs at the branch point.
    let many: &'static str = (0..20)
        .map(|i| format!("not ok {i} - case {i}\n"))
        .collect::<String>()
        .leak();
    let cut: &'static str = format!("not ok 1 - {}\n", "n".repeat(200)).leak();
    for names in [many, cut] {
        let mut fixture = CheckFixture::with(three());
        fixture.base = Some(BASE);
        fixture.failing = vec!["check one"];
        fixture.writes = vec![("check one", names)];
        fixture.base_failing = vec!["check one"];
        fixture.base_writes = vec![("check one", names)];
        let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
        assert_eq!(origins(&report), [Some(Origin::Incomplete), None, None]);
        assert!(!report.no_new_red);
        assert!(at_base(&fixture).is_empty());
    }

    // Environment: a check that cannot run on the tip is not rerun, and it is never no-new-red.
    let mut fixture = CheckFixture::with(three());
    fixture.base = Some(BASE);
    fixture.unrunnable = vec!["check two"];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.no_new_red);
    assert_eq!(origins(&report), [None, Some(Origin::Environment), None]);
    assert!(at_base(&fixture).is_empty());
    assert!(!fixture
        .events
        .borrow()
        .iter()
        .any(|e| e.starts_with("branch point")));

    // Incomplete: no branch point, a base checkout that cannot be made, a check that cannot run at the base, or a
    // kept tip checkout that holds the checkout path. Every red check is incomplete, and the note says why.
    let mut no_base = CheckFixture::with(three());
    no_base.failing = vec!["check one", "check three"];
    let report = run_checks_in(&no_base, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert_eq!(
        origins(&report),
        [Some(Origin::Incomplete), None, Some(Origin::Incomplete)]
    );
    assert!(!report.no_new_red);
    assert!(report.note.unwrap().contains("no trunk"));

    let mut base_unrunnable = CheckFixture::with(three());
    base_unrunnable.base = Some(BASE);
    base_unrunnable.failing = vec!["check one"];
    base_unrunnable.writes = vec![("check one", "not ok 1 - a\n")];
    base_unrunnable.base_unrunnable = vec!["check one"];
    let report = run_checks_in(
        &base_unrunnable,
        Path::new("/work/wt"),
        RunOptions::default(),
    )
    .unwrap();
    assert_eq!(origins(&report), [Some(Origin::Incomplete), None, None]);

    // Incomplete, never inherited: the base's red names the tip's failing test but not the whole of its own failure,
    // so it may have failed before reaching what the tip reds on.
    let mut base_cut = CheckFixture::with(three());
    base_cut.base = Some(BASE);
    base_cut.failing = vec!["check one"];
    base_cut.writes = vec![("check one", "not ok 1 - a\n")];
    base_cut.base_failing = vec!["check one"];
    base_cut.base_writes = vec![(
        "check one",
        "not ok 1 - a\nerror: could not compile `x` (lib test)\n",
    )];
    let report = run_checks_in(&base_cut, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert_eq!(origins(&report), [Some(Origin::Incomplete), None, None]);
    assert!(!report.no_new_red);

    let mut kept = CheckFixture::with(three());
    kept.base = Some(BASE);
    kept.failing = vec!["check one"];
    let keep = RunOptions {
        keep_checkout: true,
        ..RunOptions::default()
    };
    let report = run_checks_in(&kept, Path::new("/work/wt"), keep).unwrap();
    assert_eq!(origins(&report), [Some(Origin::Incomplete), None, None]);
    assert!(at_base(&kept).is_empty());

    // A recorded green run of the base for the same checks and environment marks every red introduced, and no
    // base checkout is made; on a tip that is its own branch point every red counts, with no rerun either.
    let mut recorded = CheckFixture::recording(three());
    recorded.base = Some(BASE);
    recorded.failing = vec!["check one"];
    recorded.records.borrow_mut().push((
        CheckKey {
            inputs: BASE.into(),
            checks: json!(three()["checks"]).to_string(),
            env: "linux x86_64".into(),
        },
        Reused {
            machine: "peer".into(),
            at: "2026-12-18T00:00:00.000Z".into(),
        },
    ));
    let report = run_checks_in(&recorded, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert_eq!(origins(&report), [Some(Origin::Introduced), None, None]);
    assert!(at_base(&recorded).is_empty());
    assert!(!recorded.events.borrow().contains(&format!("make {BASE}")));

    let mut on_trunk = CheckFixture::with(three());
    on_trunk.base = Some(TIP);
    on_trunk.failing = vec!["check one"];
    let report = run_checks_in(&on_trunk, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert_eq!(origins(&report), [Some(Origin::Introduced), None, None]);
    assert!(!report.no_new_red);
    assert_eq!(on_trunk.ran.borrow().len(), 3, "nothing reruns");

    // A green run asks for no branch point and answers noNewRed true.
    let green = CheckFixture::with(three());
    let report = run_checks_in(&green, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(report.no_new_red && report.to_value()["noNewRed"] == true);
    assert!(!green
        .events
        .borrow()
        .iter()
        .any(|e| e.starts_with("branch point")));
}

#[test]
fn failing_names_come_from_node_tap_and_cargo_lines_deduplicated_and_capped() {
    let output = "ok 1 - fine\n  not ok 2 - nested case\nnot ok 2 - nested case\ntest x::y ... ok\ntest x::z ... FAILED\nfailures:\n";
    assert_eq!(
        failing_tests(output.as_bytes()),
        vec!["nested case", "x::z"]
    );
    let many: String = (0..50).map(|n| format!("not ok {n} - t{n}\n")).collect();
    assert_eq!(failing_tests(many.as_bytes()).len(), 20);
}

#[test]
fn a_not_ok_line_marked_todo_or_skip_is_not_a_failing_name() {
    let output = "not ok 1 - wanted later # TODO not yet\nnot ok 2 - env gap # skip no gpu\nnot ok 3 - real # a note\n";
    assert_eq!(failing_tests(output.as_bytes()), vec!["real"]);
}

/// A node failure as the runner writes it: the `not ok` line, then its block, indented.
fn node_failure(name: &str) -> String {
    format!("not ok 1 - {name}\n  ---\n  duration_ms: 1\n  ...\n")
}

#[test]
fn a_bare_not_ok_line_inside_cargo_output_is_not_a_failing_name() {
    let output = format!(
        "{}running 2 tests\nnot ok 1 - alpha\n  not ok 2 - beta\ntest x::z ... FAILED\ntest result: FAILED.\n{}",
        node_failure("before"),
        node_failure("after")
    );
    assert_eq!(
        failing_tests(output.as_bytes()),
        vec!["before", "x::z", "after"]
    );
    let two_binaries =
        "running 1 test\nnot ok 1 - alpha\nrunning 3 tests\nnot ok 2 - beta\nnot ok 1 - alpha\n";
    assert!(failing_tests(two_binaries.as_bytes()).is_empty());
}

#[test]
fn a_not_ok_line_with_its_block_is_named_whatever_cargo_output_surrounds_it() {
    let named = |output: String| failing_tests(output.as_bytes());
    let (one, two) = (node_failure("one"), node_failure("two"));
    // A node test's child started a test binary that has not reported yet, or died without reporting.
    assert_eq!(named(format!("{one}running 1 test\n{two}")), ["one", "two"]);
    // That binary reported only after the new failure.
    assert_eq!(
        named(format!("{one}running 1 test\n{two}test result: ok.\n")),
        ["one", "two"]
    );
    assert_eq!(named(format!("running 1 test\n{two}")), ["two"]);
    // The cargo line is part of a node failure's own error text.
    let quoting = "not ok 1 - one\n  ---\n  error: |-\n    running 1 test\n  ...\n";
    assert_eq!(named(format!("{quoting}{two}")), ["one", "two"]);
    // With no cargo output, a runner that prints no block is still read.
    assert_eq!(named("not ok 1 - plain\n".to_owned()), ["plain"]);
    // Accepted: a whole node run that a passing Rust test expects to fail stays counted. Its lines look like a real
    // failure, and dropping them by line order would also drop real ones, so the error falls towards a false red.
    assert_eq!(
        named(format!("running 1 test\n{two}test result: ok.\n")),
        ["two"]
    );
    // Accepted: after a nested binary's own result line, the outer binary's echo is counted.
    assert_eq!(
        named("running 5 tests\nrunning 1 test\ntest result: ok.\nnot ok 1 - alpha\n".to_owned()),
        ["alpha"]
    );
}

#[test]
fn a_not_ok_line_lost_from_its_block_leaves_the_red_partly_unnamed_by_nodes_own_count() {
    let unnamed = |output: &str| has_unnamed_failure(output.as_bytes());
    // Node writes the line and its block apart, so a cargo test sharing the stream can print between them.
    let split = format!(
        "{}running 1 test\nnot ok 2 - new\nchild progress\n  ---\n  type: 'test'\n  ...\n\
         test result: ok.\n# fail 2\n# cancelled 0\n",
        node_failure("known")
    );
    assert_eq!(failing_tests(split.as_bytes()), ["known"]);
    assert!(unnamed(&split));
    // Node counts neither a suite nor a TODO, counts a cancelled test apart, and each run closes with its own count.
    let block = |line: &str, kind: &str| format!("{line}\n  ---\n  type: '{kind}'\n  ...\n");
    let run = [
        block("    not ok 1 - in suite", "test"),
        block("not ok 1 - suite", "suite"),
        block("    not ok 1 - same name", "test"),
        block("not ok 2 - same name", "test"),
        block("not ok 3 - timed out", "test"),
        block("not ok 4 - later # TODO", "test"),
        block("ok 5 - passing suite", "suite"),
        "# # fail 9\n# fail 3\n# cancelled 1\n".to_owned(),
    ]
    .concat();
    assert!(!unnamed(&run));
    assert!(!unnamed(&run.repeat(2)));
    // A suite's line never stands in for a lost test.
    assert!(unnamed(&run.replace("# fail 3", "# fail 4")));
    // A bare echo is neither a failure node counted nor a stand-in for one.
    let echoed = "running 1 test\nnot ok 1 - alpha\nnot ok 2 - beta\ntest result: ok.\n";
    assert!(!unnamed(&format!("{run}{echoed}")));
    assert!(unnamed(&format!(
        "{echoed}{}",
        run.replace("# fail 3", "# fail 4")
    )));
}

#[test]
fn a_failure_part_that_names_no_test_is_seen_in_a_checks_output() {
    let unnamed = |output: &str| has_unnamed_failure(output.as_bytes());
    // Cargo closes a run that went on past a failing target with the number that failed.
    let failed = "test a ... FAILED\ntest result: FAILED. 0 passed; 1 failed;\nerror: test failed, to rerun pass `-p x --lib`\n\
                  error: 1 target failed:\n    `-p x --lib`\n";
    assert!(!unnamed(failed));
    assert!(!unnamed("not ok 1 - alpha\n  ---\n"));
    // A result line may count more failures than the output names: one name was lost to interleaved output.
    let lost = "test a ... FAILED\ntest result: FAILED. 3 passed; 1 failed; 0 ignored;\n\
                test b ... FAILED\ntest result: FAILED. 0 passed; 2 failed; 0 ignored;\n\
                error: test failed, to rerun pass `--lib`\nerror: test failed, to rerun pass `--test t`\n\
                error: 2 targets failed:\n";
    assert!(unnamed(lost));
    assert!(!unnamed(&lost.replace(
        "test b ... FAILED",
        "test b ... FAILED\ntest c ... FAILED"
    )));
    // Without that line cargo stopped at the first failing target, so a later one may hide a new failure.
    let stopped =
        "test result: FAILED. 0 passed; 1 failed;\nerror: test failed, to rerun pass `--lib`\n";
    assert!(unnamed(stopped));
    assert!(unnamed(
        "test result: FAILED.\nerror: doctest failed, to rerun pass `--doc`\n"
    ));
    assert!(unnamed(&format!("{failed}{stopped}")));
    let both = "test result: FAILED.\nerror: test failed, to rerun pass `--lib`\n\
                test result: FAILED.\nerror: doctest failed, to rerun pass `--doc`\nerror: 2 targets failed:\n";
    assert!(!unnamed(both));
    for output in [
        "error: could not compile `x` (lib test) due to 1 previous error\n",
        "error: failed to run custom build command for `x v0.1.0`\n",
        "  process didn't exit successfully: `x` (signal: 11, SIGSEGV)\n",
        "check failure without test names: node\n",
        "running 1 test\nerror: test failed, to rerun pass `-p x --lib`\n",
    ] {
        assert!(unnamed(output), "{output}");
        assert!(unnamed(&format!("{failed}{output}")), "{output}");
    }
}

#[test]
fn the_regenerate_files_come_out_of_the_config_answer_with_or_without_provenance() {
    assert_eq!(
        regenerate_files(&json!({"value": ["a.json", {"value": "b.json"}]})),
        vec!["a.json", "b.json"]
    );
    assert_eq!(
        regenerate_files(&json!({"value": {"value": ["a.json"]}})),
        vec!["a.json"]
    );
    assert!(regenerate_files(&json!({"value": null})).is_empty());
}

#[test]
fn a_checks_only_run_is_green_when_every_check_exits_zero_and_runs_them_in_a_checkout_of_the_committed_tip(
) {
    let fixture = CheckFixture::with(reversible());
    let report =
        run_checks_in(&fixture, Path::new("/work/lead-wt"), RunOptions::default()).unwrap();
    assert!(report.green);
    assert_eq!(report.note, None);
    assert_eq!(report.tip.as_deref(), Some(TIP));
    // The checks ran in the made checkout, never in the worktree, and the checkout was removed after them.
    assert_eq!(
        *fixture.ran.borrow(),
        [
            ("check one".to_string(), PathBuf::from(CHECKOUT)),
            ("check two".to_string(), PathBuf::from(CHECKOUT)),
        ]
    );
    assert_eq!(
        *fixture.events.borrow(),
        [
            "tip of /work/lead-wt".to_string(),
            format!("make {TIP}"),
            format!("remove {CHECKOUT} {TIP}"),
        ]
    );
    let value = report.to_value();
    assert_eq!(value["tip"], TIP);
    assert_eq!(
        value["checks"],
        json!([{"argv": ["check", "one"], "exit": 0}, {"argv": ["check", "two"], "exit": 0}])
    );
}

#[test]
fn a_checks_only_run_removes_its_checkout_when_checks_are_red_or_cannot_run_and_names_a_failed_removal(
) {
    let mut fixture = CheckFixture::with(reversible());
    fixture.failing = vec!["check one"];
    fixture.unrunnable = vec!["check two"];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.green);
    assert_eq!(
        fixture.events.borrow()[..3],
        [
            "tip of /work/wt".to_string(),
            format!("make {TIP}"),
            format!("remove {CHECKOUT} {TIP}"),
        ],
        "the tip's checkout is removed before anything else happens"
    );

    let mut fixture = CheckFixture::with(reversible());
    fixture.remove_fails = true;
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(report.green);
    assert_eq!(
        report.note.as_deref(),
        Some("the check checkout at /work/release-check was not removed: worktree-dirty-preserved")
    );
}

#[test]
fn a_checks_only_run_whose_checkout_cannot_be_made_is_an_error_that_runs_no_check() {
    let mut fixture = CheckFixture::with(reversible());
    fixture.make_fails = true;
    let why = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap_err();
    assert_eq!(why, "check-checkout-failed: no room for a checkout");
    assert!(fixture.ran.borrow().is_empty());
}

#[test]
fn a_checks_only_run_is_red_and_still_reports_every_check_when_one_fails_or_cannot_run() {
    let mut fixture = CheckFixture::with(reversible());
    fixture.failing = vec!["check one"];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.green);
    assert_eq!(fixture.ran.borrow().len(), 2);
    assert_eq!(report.checks[0].exit, Some(1));
    assert_eq!(report.checks[1].exit, Some(0));

    let mut fixture = CheckFixture::with(reversible());
    fixture.unrunnable = vec!["check two"];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(!report.green);
    assert_eq!(report.checks[1].exit, None);
    assert_eq!(report.checks[1].error.as_deref(), Some("no such program"));
}

/// Owns `parallelChecks` in a checks-only run: the checks go to the side-by-side port and each is still reported.
#[test]
fn a_checks_only_run_with_parallel_checks_starts_them_together_and_reports_each() {
    let mut recipe = reversible();
    recipe["parallelChecks"] = json!(true);
    let mut fixture = CheckFixture::with(recipe);
    fixture.failing = vec!["check two"];
    let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(fixture
        .events
        .borrow()
        .contains(&"side by side 2".to_string()));
    assert!(!report.green);
    assert_eq!(report.checks[0].exit, Some(0));
    assert_eq!(report.checks[1].exit, Some(1));
    assert_eq!(fixture.ran.borrow().len(), 2);
}

#[test]
fn a_checks_only_run_with_no_checks_is_green_with_a_note_and_runs_nothing() {
    for recipe in [Value::Null, json!({}), json!({"apply": ["x"]})] {
        let fixture = CheckFixture::with(recipe);
        let report = run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
        assert!(report.green);
        assert!(report.checks.is_empty());
        assert!(report.note.unwrap().contains("no checks"));
        assert!(fixture.ran.borrow().is_empty());
        assert!(
            !fixture
                .events
                .borrow()
                .iter()
                .any(|e| e.starts_with("make ")),
            "no checks must not make a checkout"
        );
    }
}

#[test]
fn a_checks_only_run_never_touches_apply_probe_or_rollback_and_refuses_an_invalid_recipe() {
    // The port set has no apply, probe, rollback, merge-slot or record call; the recipe's other steps are
    // never run.
    let fixture = CheckFixture::with(reversible());
    run_checks_in(&fixture, Path::new("/work/wt"), RunOptions::default()).unwrap();
    assert!(fixture
        .ran
        .borrow()
        .iter()
        .all(|(line, _)| line.starts_with("check ")));

    let invalid = CheckFixture::with(json!({"reversible": true}));
    let why = run_checks_in(&invalid, Path::new("/work/wt"), RunOptions::default()).unwrap_err();
    assert!(why.starts_with("recipe-invalid"));

    // A tip that cannot be read ends as check-checkout-failed and runs no check.
    let mut no_tip = CheckFixture::with(reversible());
    no_tip.tip_fails = true;
    let why = run_checks_in(&no_tip, Path::new("/work/wt"), RunOptions::default()).unwrap_err();
    assert!(why.starts_with("check-checkout-failed"), "{why}");
    assert!(no_tip.ran.borrow().is_empty());
}

#[test]
fn a_check_that_panics_through_a_test_port_still_removes_the_checkout() {
    let make = format!("make {TIP}");
    let remove = format!("remove {CHECKOUT} {TIP}");

    let mut release_fixture = Fixture::with(reversible());
    release_fixture.panics = vec!["check one"];
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run(&release_fixture, RunOptions::default())
    }));
    assert!(caught.is_err());
    assert_eq!(
        *release_fixture.events.borrow(),
        [
            "look".to_string(),
            make.clone(),
            format!("run check one in {CHECKOUT}"),
            remove.clone(),
        ]
    );

    let mut check_fixture = CheckFixture::with(reversible());
    check_fixture.panics = vec!["check one"];
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = run_checks_in(&check_fixture, Path::new("/work/wt"), RunOptions::default());
    }));
    assert!(caught.is_err());
    assert_eq!(
        *check_fixture.events.borrow(),
        ["tip of /work/wt".to_string(), make, remove,]
    );
}

#[test]
fn keep_checkout_keeps_the_check_checkout_and_records_its_path_in_the_report() {
    let keep = RunOptions {
        keep_checkout: true,
        ..RunOptions::default()
    };

    let release_fixture = Fixture::with(reversible());
    let release_report = run(&release_fixture, keep);
    assert_eq!(release_report.outcome, Outcome::Released);
    assert_eq!(release_report.checkout, Some(PathBuf::from(CHECKOUT)));
    assert_eq!(release_report.to_value()["checkout"], CHECKOUT);
    assert!(release_fixture
        .events
        .borrow()
        .iter()
        .all(|event| !event.starts_with("remove ")));

    let mut failing_release = Fixture::with(reversible());
    failing_release.failing = vec!["check one"];
    let failed_report = run(&failing_release, keep);
    assert_eq!(failed_report.outcome.code(), "checks-failed");
    assert_eq!(failed_report.checkout, Some(PathBuf::from(CHECKOUT)));
    assert_eq!(failed_report.to_value()["checkout"], CHECKOUT);
    assert!(failing_release
        .events
        .borrow()
        .iter()
        .all(|event| !event.starts_with("remove ")));

    let check_fixture = CheckFixture::with(reversible());
    let check_report = run_checks_in(&check_fixture, Path::new("/work/wt"), keep).unwrap();
    assert!(check_report.green);
    assert_eq!(check_report.checkout, Some(PathBuf::from(CHECKOUT)));
    assert_eq!(check_report.to_value()["checkout"], CHECKOUT);
    assert!(check_fixture
        .events
        .borrow()
        .iter()
        .all(|event| !event.starts_with("remove ")));

    let mut no_checks = reversible();
    no_checks["checks"] = json!([]);
    let empty_report =
        run_checks_in(&CheckFixture::with(no_checks), Path::new("/work/wt"), keep).unwrap();
    assert_eq!(empty_report.checkout, None);
    assert!(empty_report.to_value().get("checkout").is_none());
}

#[test]
fn a_requested_release_starts_only_for_a_new_commit_that_has_not_failed_and_no_land_holds() {
    let start = || Order::Start {
        tip: TIP.to_string(),
    };
    let fixture = Fixture::with(reversible());
    assert_eq!(order(&fixture, None), start());
    let red = |commit| {
        Some(FailedRun {
            commit,
            checks: true,
        })
    };
    assert_eq!(order(&fixture, red("another")), start());
    assert_eq!(order(&fixture, red(TIP)), Order::Later("commit-failed"));
    *fixture.released.borrow_mut() = Some(TIP.to_string());
    assert_eq!(order(&fixture, red(TIP)), Order::NothingNew);
    assert_eq!(order(&Fixture::with(Value::Null), None), Order::NothingNew);

    let mut held = Fixture::with(reversible());
    held.land = Some("a land holds the merge slot");
    assert_eq!(order(&held, None), Order::Later("land-in-progress"));

    let irreversible = Fixture::with(json!({"apply": ["a"]}));
    assert!(matches!(
        order(&irreversible, None),
        Order::Unrunnable {
            code: "recipe-irreversible",
            ..
        }
    ));
    assert!(fixture.ran.borrow().is_empty());
}

// A verdict stands for the inputs, not the commit: red checks are not started again while only records changed.
#[test]
fn red_checks_are_not_rerun_while_the_inputs_are_unchanged() {
    let mut fixture = Fixture::with(reversible());
    let start = Order::Start {
        tip: TIP.to_string(),
    };
    let failed = |commit, checks| Some(FailedRun { commit, checks });
    assert_eq!(order(&fixture, failed("records", true)), start);
    fixture.record_paths = vec!["notes/".into(), "index.md".into()];
    assert_eq!(
        order(&fixture, failed("records", true)),
        Order::Later("inputs-unchanged")
    );
    assert_eq!(order(&fixture, failed("code", true)), start);
    // A run that died or met a full gate is tried again.
    assert_eq!(order(&fixture, failed("records", false)), start);
    assert_eq!(order(&fixture, failed("gone", true)), start);
}

#[test]
fn apply_probe_and_rollback_tell_the_readiness_checks_to_judge_the_staged_commit() {
    let mut fixture = Fixture::with(reversible());
    fixture.failing = vec!["probe"];
    run(&fixture, RunOptions::default());
    for line in ["fixture-fgctl upgrade", "probe", "fixture-fgctl repair"] {
        let envs = fixture.envs.borrow();
        let env = &envs.iter().find(|(l, _)| l == line).unwrap().1;
        assert!(
            env.iter().any(|(name, _)| name == STAGED_CHECK_ENV),
            "{line}: {env:?}"
        );
    }
}
