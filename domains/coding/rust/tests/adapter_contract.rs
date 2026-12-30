//! The rules of the adapter contract, each proven through `plan` and `run` as a real run takes them, with a fake
//! adapter: the built-in adapters never answer "unknown", never name one test twice and never list test names.

use crate::support::{args, full_plan, no_pressure, strings, temp};
use fgos_coding::settings::TestSettings;
use fgos_coding::test::adapter::{
    Adapter, Adapters, AffectedUnits, ListedTest, Reach, ReachRequest, RunOutcome, RunRequest, Unit,
};
use fgos_coding::test::depmap::{self, DEP_MAP_PATH};
use fgos_coding::test::outcome::{Status, TestResult};
use fgos_coding::test::plan::{plan, render_text, PlanInput, PlanOutcome};
use fgos_coding::test::run::{run, ChildSpec, Hold, Refusal, RunArgs, RunPorts, Seat};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// The units each run of a fake was given.
type Asked = Rc<RefCell<Vec<Option<Vec<String>>>>>;

#[derive(Default)]
struct Fake {
    name: &'static str,
    units: Option<Vec<Unit>>,
    reach: Reach,
    results: Vec<(&'static str, &'static str, Status)>,
    partial: bool,
    every_unit: bool,
    status: i32,
    asked: Asked,
}

impl Adapter for Fake {
    fn name(&self) -> &str {
        self.name
    }

    fn list(&self, _root: &Path, _settings: &TestSettings) -> Result<Option<Vec<Unit>>, String> {
        Ok(self.units.clone())
    }

    fn run(&self, request: &RunRequest<'_>) -> Result<RunOutcome, Refusal> {
        self.asked
            .borrow_mut()
            .push(request.units.map(<[String]>::to_vec));
        Ok(RunOutcome {
            status: self.status,
            counts: vec![Some(1)],
            results: self
                .results
                .iter()
                .map(|(suite, name, status)| TestResult::new(self.name, suite, "", name, *status))
                .collect(),
            partial: self.partial,
            ..RunOutcome::default()
        })
    }

    fn reach(&self, _request: &ReachRequest<'_>) -> Reach {
        self.reach.clone()
    }

    fn reports_every_unit(&self) -> bool {
        self.every_unit
    }
}

fn unit(name: &str, tests: Option<&[(&str, bool)]>) -> Unit {
    Unit {
        name: name.to_owned(),
        tests: tests.map(|tests| {
            tests
                .iter()
                .map(|(name, ignored)| ListedTest {
                    classname: String::new(),
                    name: (*name).to_owned(),
                    ignored: *ignored,
                })
                .collect()
        }),
    }
}

fn run_of(
    root: &Path,
    plan: &PlanOutcome,
    args: &RunArgs,
    adapters: &Adapters,
) -> Result<i32, Refusal> {
    let spawn = |_: &ChildSpec| -> i32 { panic!("a fake starts no child") };
    let queue = |_: Seat| -> Result<Hold, String> { Ok(Box::new(())) };
    let ports = RunPorts {
        spawn: &spawn,
        queue: &queue,
        pressure: &no_pressure,
        agents: &|| None,
        root: root.to_path_buf(),
        main: root.to_path_buf(),
        compile_cache: &|| None,
        adapters,
    };
    run(plan, args, &TestSettings::default(), &ports)
}

/// The report line of a run of one fake over everything it lists.
fn line_of(fake: Fake, expected: i32) -> Value {
    line_with(fake, args(false, &[]), expected)
}

fn line_with(fake: Fake, mut asked: RunArgs, expected: i32) -> Value {
    let root = temp("contract-line");
    let report = root.join("report");
    asked.report = Some(report.clone());
    let adapters: Adapters = vec![Box::new(fake)];
    assert_eq!(
        run_of(&root, &full_plan(0), &asked, &adapters),
        Ok(expected)
    );
    let line = serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    let _ = fs::remove_dir_all(&root);
    line
}

/// A repository whose one source file differs from `main`, with a map that knows the units `known`, none of which
/// reads that file.
fn changed_project(known: &[&str]) -> PathBuf {
    let root = temp("contract");
    let git = |args: &[&str]| {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    fs::write(root.join(".gitignore"), ".fgos/runtime/\n").unwrap();
    fs::write(root.join("source.txt"), "1").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    fs::write(root.join("source.txt"), "2").unwrap();
    let records: Vec<depmap::Record> = known
        .iter()
        .map(|owner| depmap::Record {
            owner: (*owner).into(),
            deps: strings(&["other/"]),
        })
        .collect();
    let map = depmap::build(&records, None, "T0", &BTreeMap::new());
    depmap::write_atomic(&root.join(DEP_MAP_PATH), &map).unwrap();
    root
}

/// The plan of `root` the way the CLI builds it: from what each adapter lists.
fn plan_of(root: &Path, adapters: &Adapters) -> PlanOutcome {
    let listed: BTreeMap<String, Vec<Unit>> = adapters
        .iter()
        .filter_map(|a| {
            let units = a.list(root, &TestSettings::default()).unwrap()?;
            Some((a.name().to_owned(), units))
        })
        .collect();
    let mut out = plan(&PlanInput {
        root,
        base: "main",
        defer_over: 20.0,
        all_tests: listed.values().flatten().map(|u| u.name.clone()).collect(),
        weights: &BTreeMap::new(),
        map_path: root.join(DEP_MAP_PATH),
        adapters,
        named_paths: None,
    });
    out.listed = listed;
    out
}

#[test]
fn an_adapter_that_does_not_know_what_a_change_reaches_runs_all_its_units_and_the_plan_says_why() {
    let root = changed_project(&["u1", "u2"]);
    let asked = Asked::default();
    let adapters: Adapters = vec![Box::new(Fake {
        name: "blind",
        units: Some(vec![unit("u1", None), unit("u2", None)]),
        asked: asked.clone(),
        ..Fake::default()
    })];
    let plan = plan_of(&root, &adapters);
    assert!(!plan.full && plan.selected.is_empty(), "{plan:?}");
    let text = render_text(&plan);
    assert!(
        text.contains("blind: every unit (what the change reaches is unknown)"),
        "{text}"
    );
    assert_eq!(plan.to_json()["unknownReach"], json!(["blind"]));
    assert_eq!(run_of(&root, &plan, &args(false, &[]), &adapters), Ok(0));
    assert_eq!(*asked.borrow(), [None]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn every_adapter_that_answers_by_unit_runs_the_units_it_answered() {
    let root = changed_project(&["listed-unit"]);
    let answer = |unit: &str| Reach::Units {
        units: Some(AffectedUnits {
            artifacts: Vec::new(),
            tests: strings(&[unit]),
        }),
        why: "asked".to_owned(),
    };
    let (first, second, third) = (Asked::default(), Asked::default(), Asked::default());
    let fourth = Asked::default();
    let adapters: Adapters = vec![
        // Neither of its units is in the map, so the old map's choice holds both.
        Box::new(Fake {
            name: "fourth",
            units: Some(vec![unit("new-one", None), unit("new-two", None)]),
            reach: answer("new-one"),
            asked: fourth.clone(),
            ..Fake::default()
        }),
        Box::new(Fake {
            name: "first",
            reach: answer("a"),
            asked: first.clone(),
            ..Fake::default()
        }),
        Box::new(Fake {
            name: "second",
            reach: answer("b"),
            asked: second.clone(),
            ..Fake::default()
        }),
        Box::new(Fake {
            name: "third",
            units: Some(vec![unit("listed-unit", None)]),
            reach: answer("listed-unit"),
            asked: third.clone(),
            ..Fake::default()
        }),
    ];
    let plan = plan_of(&root, &adapters);
    assert_eq!(plan.run, strings(&["new-one", "new-two"]));
    assert!(render_text(&plan).contains("second: b (asked)"));
    assert_eq!(run_of(&root, &plan, &args(false, &[]), &adapters), Ok(0));
    assert_eq!(*first.borrow(), [Some(strings(&["a"]))]);
    assert_eq!(*second.borrow(), [Some(strings(&["b"]))]);
    assert_eq!(*third.borrow(), [Some(strings(&["listed-unit"]))]);
    assert_eq!(*fourth.borrow(), [Some(strings(&["new-one"]))]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn two_results_with_one_identity_end_the_run_red_with_or_without_a_report() {
    let twice = || Fake {
        name: "twice",
        results: vec![("s", "t", Status::Passed), ("s", "t", Status::Passed)],
        ..Fake::default()
    };
    let root = temp("contract-twice");
    let adapters: Adapters = vec![Box::new(twice())];
    assert_eq!(
        run_of(&root, &full_plan(0), &args(false, &[]), &adapters),
        Ok(1)
    );
    let _ = fs::remove_dir_all(&root);
    let line = line_of(twice(), 1);
    assert_eq!(line["namesAreWholeFailure"], false);
    assert_eq!(line["missingJudged"], false);
    assert_eq!(line["failing"], json!([]));
}

#[test]
fn the_report_line_names_the_listed_tests_that_gave_no_result_and_the_skipped_ones() {
    let fake = |partial| Fake {
        name: "x",
        units: Some(vec![
            unit(
                "named",
                Some(&[
                    ("ran", false),
                    ("gone", false),
                    ("off", true),
                    ("skip", false),
                ]),
            ),
            unit("silent", None),
        ]),
        results: vec![
            ("named", "ran", Status::Passed),
            ("named", "skip", Status::Skipped),
        ],
        partial,
        ..Fake::default()
    };
    let of = |suite: &str, name: &str| json!({"adapter": "x", "suite": suite, "classname": "", "name": name});
    // A listed test with no result makes the run red, whatever the exit of its runner said.
    let line = line_of(fake(false), 1);
    assert_eq!(line["namesAreWholeFailure"], false, "{line}");
    assert_eq!(
        line["missing"],
        json!([of("named", "gone"), of("silent", "")])
    );
    assert_eq!(line["skipped"], json!([of("named", "skip")]));
    // The unit listed without names is not judged for an adapter that does not report every unit.
    assert_eq!(line["missingJudged"], false, "{line}");
    let every = Fake {
        every_unit: true,
        ..fake(false)
    };
    assert_eq!(line_of(every, 1)["missingJudged"], true);
    // A runner that cannot name everything it ran calls nothing missing and does not know what is; its green run
    // still has no red without a name.
    let line = line_of(fake(true), 0);
    assert_eq!(line["missing"], json!([]));
    assert_eq!(line["missingJudged"], false, "{line}");
    assert_eq!(line["namesAreWholeFailure"], true, "{line}");
}

#[test]
fn missing_is_judged_only_against_a_full_list_that_no_runner_argument_narrows() {
    let fake = |units| Fake {
        name: "x",
        units,
        every_unit: true,
        results: vec![("named", "ran", Status::Passed)],
        ..Fake::default()
    };
    let full = || Some(vec![unit("named", Some(&[("ran", false)]))]);
    let line = line_of(fake(full()), 0);
    assert_eq!(line["missingJudged"], true, "{line}");
    assert_eq!(line["missing"], json!([]));
    for (units, rest) in [(None, &[][..]), (full(), &["--skip"][..])] {
        let line = line_with(fake(units), args(false, rest), 0);
        assert_eq!(line["missing"], json!([]));
        assert_eq!(line["missingJudged"], false, "{line}");
        assert_eq!(line["namesAreWholeFailure"], true, "{line}");
    }
}

#[test]
fn a_red_adapter_that_names_no_failing_test_is_not_covered_by_the_names_of_another() {
    let root = temp("contract-two-reds");
    let report = root.join("report");
    let mut asked = args(false, &[]);
    asked.report = Some(report.clone());
    let red = |name, results| {
        Box::new(Fake {
            name,
            results,
            status: 1,
            ..Fake::default()
        })
    };
    let adapters: Adapters = vec![
        red("named", vec![("s", "t", Status::Failed)]),
        red("nameless", Vec::new()),
    ];
    assert_eq!(run_of(&root, &full_plan(0), &asked, &adapters), Ok(1));
    let line: Value = serde_json::from_str(&fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!(line["namesAreWholeFailure"], false, "{line}");
    let _ = fs::remove_dir_all(&root);
}
