//! The fast lane's refusals and its chain: which step runs after which, where a run stops, and the closing record it
//! writes. The host's ports over the real doors are proven by `test/cli/fast-lane.test.mjs`.

use fgos_supervision::fast_lane::{
    check, check_area, check_live_proof, drive, plan_md, row_paths, AreaModel, Chain, CheckLine,
    Facts, FastLaneRefusal, Record, Row, RunAnswer, Stop,
};
use fgos_supervision::portfolio::{read_plan, Plan};

fn row() -> Row {
    Row {
        id: "p-abcdef2345".into(),
        title: "Fix one-hunk supervision edge case".into(),
        status: "open".into(),
        area: Some("supervision".into()),
        why: "The supervision edge case behaves as specified.".into(),
        done_when: "The edge case holds and is covered by its owning test.".into(),
    }
}

fn facts() -> Facts {
    Facts {
        dir: "261213-1200-fast-p-abcdef2345".into(),
        created: "2026-12-13".into(),
        base: "05af4367a8036875ea7eb8ef16d790ac19cb1f52".into(),
        host: "fg-server-sqs7es".into(),
    }
}

fn plan_citing(dir: &str, status: &str, source: &str) -> Plan {
    let text = format!(
        "---\ntitle: t\nstatus: {status}\npriority: P2\ncreated: 2026-12-13\nsource:\n  - {source}\n---\n"
    );
    read_plan(dir, &text).unwrap()
}

#[test]
fn a_row_not_open_or_already_in_a_live_plans_source_is_refused_by_name_and_any_area_is_taken() {
    assert_eq!(check(&row(), &[]), Ok(()));

    let mut done = row();
    done.status = "done".into();
    assert_eq!(check(&done, &[]).unwrap_err().code(), "row-not-open");

    let mut vague = row();
    vague.done_when = " ".into();
    assert_eq!(
        check(&vague, &[]).unwrap_err().code(),
        "row-done-when-missing"
    );

    let cited = [plan_citing("261213-1200-x", "draft", "p-abcdef2345")];
    assert!(matches!(
        check(&row(), &cited),
        Err(FastLaneRefusal::RowAlreadyPlanned(_))
    ));
    let withdrawn = [plan_citing("261213-1200-x", "withdrawn", "p-abcdef2345")];
    assert_eq!(check(&row(), &withdrawn), Ok(()));

    // The area is a free label the plan prints: any non-blank one is taken, `unplaced` included; a blank one is not.
    for label in ["not-a-component", "unplaced"] {
        let mut elsewhere = row();
        elsewhere.area = Some(label.into());
        assert_eq!(check(&elsewhere, &[]), Ok(()), "{label}");
    }
    for blank in [None, Some(" ".to_owned())] {
        let mut none = row();
        none.area = blank;
        assert_eq!(check(&none, &[]).unwrap_err().code(), "row-area-missing");
    }
}

#[test]
fn a_rows_why_and_done_when_are_read_from_its_markdown_up_to_the_next_heading() {
    use fgos_supervision::fast_lane::row_section;
    let row = "---\nid: p-x\n---\n\n# Why\n\nIt breaks.\n\n```\n# not a heading\n```\n\n## Done when\n\nIt works.\n\n# Notes\n\nx\n";
    assert_eq!(
        row_section(row, "Why").as_deref(),
        Some("It breaks.\n\n```\n# not a heading\n```")
    );
    assert_eq!(row_section(row, "Done when").as_deref(), Some("It works."));
    assert_eq!(row_section(row, "Missing"), None);
}

struct Model;

impl AreaModel for Model {
    fn knows(&self, area: &str) -> bool {
        area == "supervision"
    }
    fn nearest(&self, _: &str) -> Vec<String> {
        vec!["documentation".into(), "config".into()]
    }
}

#[test]
fn a_row_whose_area_is_not_a_row_of_the_authority_model_is_refused_with_the_nearest_rows_before_any_plan(
) {
    let mut docs = row();
    docs.area = Some("docs".into());
    let why = check_area(&docs, Some(&Model)).unwrap_err();
    assert_eq!(why.code(), "row-area-unknown");
    let text = why.to_string();
    assert!(
        text.contains("\"docs\"") && text.contains("documentation, config"),
        "{text}"
    );
    assert!(check_area(&row(), Some(&Model)).is_ok());
    // No readable model: the plan check stays the judge.
    assert!(check_area(&docs, None).is_ok());
}

#[test]
fn a_done_when_that_needs_a_live_head_or_an_activated_release_is_refused_by_name_before_any_plan() {
    assert!(check_live_proof(&row()).is_ok());
    let mut live = row();
    live.done_when =
        "The npm smoke passes in a confined supervisor on the Activated Release.".into();
    let why = check_live_proof(&live).unwrap_err();
    assert_eq!(why.code(), "row-needs-live-proof");
}

#[test]
fn the_files_a_row_names_are_read_from_its_text() {
    let mut named = row();
    named.why = "Edit `core/config-schema/a.schema.yaml` (see https://x.y/z/w.html and plans/p/q.md) and src/lib.rs.".into();
    named.done_when = "src/lib.rs, a glob like tests/*.rs, and docs/how-to/x.md: hold.".into();
    assert_eq!(
        row_paths(&named),
        [
            "core/config-schema/a.schema.yaml",
            "src/lib.rs",
            "docs/how-to/x.md"
        ]
    );
}

#[test]
fn the_closing_record_is_a_done_fast_plan_citing_the_row_with_the_written_files_in_its_footprint() {
    let mut special = row();
    special.title = r#"Fix \path\ "quoted" edge case"#.into();
    let text = plan_md(&special, &facts(), &["src/a.rs".into()]);
    let plan = read_plan(&facts().dir, &text).unwrap();
    assert!(plan.is_fast());
    assert_eq!(plan.status, "done");
    assert_eq!(plan.title, special.title);
    assert_eq!(plan.source, ["p-abcdef2345"]);
    assert_eq!(plan.footprint.len(), 2, "{:?}", plan.footprint);
}

/// Ports that answer what the test scripts and log what the chain asked.
struct Host {
    validation: RunAnswer,
    work: RunAnswer,
    too_big: bool,
    checks: Vec<CheckLine>,
    minutes: u64,
    log: Vec<String>,
    record: Option<Record>,
}

fn answer(unit_run: &str) -> RunAnswer {
    RunAnswer {
        unit_run: unit_run.into(),
        outcome: "pass".into(),
        summary: "ok".into(),
        launches: 1,
        rounds: 1,
        ..RunAnswer::default()
    }
}

fn host() -> Host {
    Host {
        validation: RunAnswer {
            needs_writes: vec!["src/a.rs".into()],
            ..answer("unit-run-check")
        },
        work: answer("unit-run-work"),
        too_big: false,
        checks: vec![CheckLine {
            name: "tests".into(),
            exit: 1,
            origin: "inherited".into(),
            failing: vec!["old".into()],
        }],
        minutes: 20,
        log: Vec::new(),
        record: None,
    }
}

impl Chain for Host {
    fn minutes_left(&self) -> u64 {
        self.minutes
    }
    fn prepare(&mut self) -> Result<(), Stop> {
        self.log.push("prepare".into());
        Ok(())
    }
    fn validate(&mut self, _: &str, minutes: u64) -> Result<RunAnswer, Stop> {
        self.log.push(format!("validate {minutes}m"));
        Ok(self.validation.clone())
    }
    fn judge_writes(&mut self, writes: &[String]) -> Result<(), Stop> {
        self.log.push(format!("judge {}", writes.join(",")));
        match self.too_big {
            true => Err(Stop::new("fast-lane-not-small", "too many")),
            false => Ok(()),
        }
    }
    fn implement(&mut self, _: &str, _: &[String], rounds: u64, _: u64) -> Result<RunAnswer, Stop> {
        self.log.push(format!("implement rounds={rounds}"));
        Ok(self.work.clone())
    }
    fn verify(&mut self, _: u64) -> Result<Vec<CheckLine>, Stop> {
        self.log.push("verify".into());
        Ok(self.checks.clone())
    }
    fn land(&mut self) -> Result<String, Stop> {
        self.log.push("land".into());
        Ok("abc123".into())
    }
    fn close(&mut self, record: &Record) -> Result<(), Stop> {
        self.log.push("close".into());
        self.record = Some(record.clone());
        Ok(())
    }
}

#[test]
fn a_run_validates_before_any_code_then_works_verifies_lands_and_reports_from_its_runs() {
    let mut host = host();
    let outcome = drive(&row(), &facts(), &mut host);
    assert_eq!(outcome.stop, None);
    assert_eq!(outcome.landed.as_deref(), Some("abc123"));
    assert_eq!(
        host.log,
        [
            "prepare",
            "validate 5m",
            "judge src/a.rs",
            "implement rounds=2",
            "verify",
            "land",
            "close"
        ]
    );
    let report = host.record.unwrap().report_md;
    for said in [
        "Landed as `abc123`",
        "unit-run-check",
        "unit-run-work",
        "| tests | 1 | inherited | old |",
    ] {
        assert!(report.contains(said), "{said}: {report}");
    }
}

#[test]
fn a_run_stops_with_one_line_before_the_land_and_closes_nothing() {
    type Break = fn(&mut Host);
    let cases: [(&str, Break, &str); 6] = [
        (
            "validation-failed",
            |h| {
                h.validation.outcome = "blocked".into();
                h.validation.blocker = "the function\nis gone".into();
            },
            "validate",
        ),
        (
            "validation-named-no-file",
            |h| h.validation.needs_writes.clear(),
            "validate",
        ),
        ("fast-lane-not-small", |h| h.too_big = true, "judge"),
        (
            "work-not-passed",
            |h| h.work.outcome = "findings".into(),
            "implement",
        ),
        (
            "verify-new-red",
            |h| h.checks[0].origin = "introduced".into(),
            "verify",
        ),
        ("time-budget-spent", |h| h.minutes = 0, "prepare"),
    ];
    for (code, break_it, last) in cases {
        let mut host = host();
        break_it(&mut host);
        let outcome = drive(&row(), &facts(), &mut host);
        let stop = outcome.stop.expect(code);
        assert_eq!(stop.code, code);
        assert!(!stop.why.contains('\n'), "{}", stop.why);
        assert_eq!(outcome.landed, None, "{code}");
        assert!(host.log.last().unwrap().starts_with(last), "{:?}", host.log);
    }
}

#[test]
fn the_run_ceiling_is_a_counter_that_shortens_the_fix_round_and_then_refuses_the_work() {
    let mut one_round = host();
    one_round.validation.launches = 7;
    drive(&row(), &facts(), &mut one_round);
    assert!(one_round.log.contains(&"implement rounds=1".to_owned()));

    let mut none = host();
    none.validation.launches = 10;
    let outcome = drive(&row(), &facts(), &mut none);
    assert_eq!(outcome.stop.unwrap().code, "frame-exhausted");
}
