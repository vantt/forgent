//! The fast-lane renderer and its refusals (plan 261213-0816-fast-lane-and-unblocking, criterion 2). No other test
//! proves them: the module is new. The rendered text is the golden fixture the plan check also proves
//! (`test/scripts/fixtures/fast-lane-plan/`).

use fgos_supervision::fast_lane::{
    check, check_area, check_live_proof, finish, probe_plan_md, render, resumable, row_paths,
    AreaModel, Facts, FastLaneRefusal, Finish, PostLand, Row, Waits, PHASE_FILE,
};
use fgos_supervision::portfolio::{read_plan, Plan};
use std::path::PathBuf;

fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../test/scripts/fixtures/fast-lane-plan")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn row() -> Row {
    Row {
        id: "p-abcdef2345".into(),
        title: "Fix one-hunk supervision edge case".into(),
        status: "open".into(),
        area: Some("supervision".into()),
        why: "The supervision edge case described in `p-abcdef2345` behaves as specified without waiting on a full planning cycle.".into(),
        done_when: "The behaviour described in `p-abcdef2345`'s Done when holds and is covered by its owning test.".into(),
    }
}

/// The fixture's own values of the fields a real render varies: directory, dates, base and host.
fn fixture_facts() -> Facts {
    Facts {
        dir: "fast-lane-plan".into(),
        created: "2026-12-13".into(),
        base: "05af4367a8036875ea7eb8ef16d790ac19cb1f52".into(),
        host: "fg-server-sqs7es".into(),
    }
}

#[test]
fn a_row_renders_the_golden_fast_lane_plan_and_phase_file_ready_and_without_a_lead_byte_for_byte() {
    let rendered = render(&row(), &fixture_facts());
    assert_eq!(rendered.plan_md, fixture("plan.md"));
    assert_eq!(rendered.phase_md, fixture(PHASE_FILE));
    assert_eq!(
        rendered.paths(),
        [
            "plans/fast-lane-plan/plan.md".to_owned(),
            format!("plans/fast-lane-plan/{PHASE_FILE}")
        ]
    );
    let plan = read_plan(&rendered.dir, &rendered.plan_md).unwrap();
    assert!(plan.is_fast());
    assert_eq!((plan.status.as_str(), plan.lead), ("ready", None));
    assert_eq!(plan.source, ["p-abcdef2345"]);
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

#[test]
fn a_title_with_a_backslash_and_a_quote_reads_back_equal() {
    let mut with_specials = row();
    with_specials.title = r#"Fix \path\ "quoted" edge case"#.into();
    let rendered = render(&with_specials, &fixture_facts());
    let plan = read_plan(&rendered.dir, &rendered.plan_md).unwrap();
    assert_eq!(plan.title, with_specials.title);
}

#[test]
fn a_retry_resumes_the_only_live_fast_plan_that_is_ready_or_running_with_no_lead_and_no_other() {
    let fast = |status: &str| {
        let text = render(&row(), &fixture_facts())
            .plan_md
            .replace("status: ready", &format!("status: {status}"));
        read_plan("261213-1200-x", &text).unwrap()
    };
    let dir_of = |plans: &[Plan]| resumable(&row(), plans, &|_| false).map(|p| p.dir.clone());
    assert_eq!(dir_of(&[fast("ready")]).as_deref(), Some("261213-1200-x"));
    // A call that died between the claim and the lead start leaves `running` with no lead: resumed; a live lead is not.
    assert_eq!(dir_of(&[fast("running")]).as_deref(), Some("261213-1200-x"));
    assert!(resumable(&row(), &[fast("running")], &|_| true).is_none());
    assert_eq!(dir_of(&[fast("draft")]), None);
    // A normal plan, or a second live plan, is the refusal of `check`, never a resume.
    let normal = read_plan(
        "261213-1200-x",
        &render(&row(), &fixture_facts())
            .plan_md
            .replace("lane: fast\n", ""),
    )
    .unwrap();
    assert_eq!(dir_of(&[normal]), None);
    assert_eq!(
        dir_of(&[fast("ready"), fast("withdrawn")]).as_deref(),
        Some("261213-1200-x")
    );
    let mut other = fast("ready");
    other.dir = "261213-1300-y".into();
    assert_eq!(dir_of(&[fast("ready"), other]), None);
    let mut done = row();
    done.status = "done".into();
    assert!(resumable(&done, &[fast("ready")], &|_| false).is_none());
}

/// Fake ports for the sequence after the land: a script per port and a log of what ran.
#[derive(Default)]
struct Door {
    ready: Option<&'static str>,
    origin: std::cell::RefCell<Vec<Result<bool, String>>>,
    claim: std::cell::RefCell<Vec<Result<(), String>>>,
    start: Option<&'static str>,
    undo: Option<&'static str>,
    log: std::cell::RefCell<Vec<String>>,
}

impl Door {
    fn note(&self, what: &str) {
        self.log.borrow_mut().push(what.to_owned());
    }
    fn next<T: Clone>(queue: &std::cell::RefCell<Vec<T>>) -> T {
        let mut queue = queue.borrow_mut();
        if queue.len() > 1 {
            queue.remove(0)
        } else {
            queue[0].clone()
        }
    }
    fn ran(&self) -> Vec<String> {
        self.log.borrow().clone()
    }
}

impl PostLand for Door {
    fn set_ready(&self) -> Result<(), String> {
        self.note("ready");
        self.ready.map_or(Ok(()), |e| Err(e.to_owned()))
    }
    fn origin_holds(&self) -> Result<bool, String> {
        self.note("origin");
        Self::next(&self.origin)
    }
    fn claim(&self) -> Result<(), String> {
        self.note("claim");
        Self::next(&self.claim)
    }
    fn start(&self) -> Result<(), String> {
        self.note("start");
        self.start.map_or(Ok(()), |e| Err(e.to_owned()))
    }
    fn undo_claim(&self) -> Result<(), String> {
        self.note("undo");
        self.undo.map_or(Ok(()), |e| Err(e.to_owned()))
    }
    fn pause(&self, _ms: u64) {
        self.note("pause");
    }
}

const WAITS: Waits = Waits {
    origin_ms: 3,
    busy_ms: 2,
    step_ms: 1,
};

fn door() -> Door {
    Door {
        origin: vec![Ok(true)].into(),
        claim: vec![Ok(())].into(),
        ..Door::default()
    }
}

#[test]
fn after_the_land_the_plan_is_recorded_ready_then_origin_is_checked_then_claimed_then_started() {
    let door = door();
    assert_eq!(finish(&door, None, &WAITS), Finish::Admitted);
    assert_eq!(door.ran(), ["ready", "origin", "claim", "start"]);
}

#[test]
fn a_hold_or_a_refused_record_stops_after_ready_with_no_claim_and_no_start() {
    let held = door();
    assert_eq!(
        finish(&held, Some("held-max-leads".into()), &WAITS),
        Finish::Held("held-max-leads".into())
    );
    assert_eq!(held.ran(), ["ready"]);

    let refused = Door {
        ready: Some("record-down"),
        ..door()
    };
    assert_eq!(
        finish(&refused, None, &WAITS),
        Finish::Held("plan-record-refused: record-down".into())
    );
    assert_eq!(refused.ran(), ["ready"]);
}

#[test]
fn a_push_seen_late_is_waited_for_within_the_bound_then_named_and_never_claimed_early() {
    let late = Door {
        origin: vec![Ok(false), Ok(false), Ok(true)].into(),
        ..door()
    };
    assert_eq!(finish(&late, None, &WAITS), Finish::Admitted);
    assert_eq!(
        late.ran(),
        ["ready", "origin", "pause", "origin", "pause", "origin", "claim", "start"]
    );

    let never = Door {
        origin: vec![Ok(false)].into(),
        ..door()
    };
    assert_eq!(
        finish(&never, None, &WAITS),
        Finish::Held("held-origin-not-updated".into())
    );
    assert!(!never.ran().iter().any(|s| s == "claim" || s == "start"));

    let broken = Door {
        origin: vec![Err("fetch-failed".to_owned())].into(),
        ..door()
    };
    assert_eq!(
        finish(&broken, None, &WAITS),
        Finish::Held("origin-unreadable: fetch-failed".into())
    );
}

#[test]
fn a_busy_claim_is_waited_out_then_named_and_any_other_refusal_is_named_at_once() {
    let busy = "lock-busy".to_owned();
    let waits_out = Door {
        claim: vec![Err(busy.clone()), Ok(())].into(),
        ..door()
    };
    assert_eq!(finish(&waits_out, None, &WAITS), Finish::Admitted);

    let stuck = Door {
        claim: vec![Err(busy)].into(),
        ..door()
    };
    assert_eq!(
        finish(&stuck, None, &WAITS),
        Finish::Held("admission-claim-refused:lock-busy".into())
    );
    assert!(!stuck.ran().contains(&"start".to_owned()));

    let other = Door {
        claim: vec![Err("held-claimed:head:lead-x".to_owned())].into(),
        ..door()
    };
    assert_eq!(
        finish(&other, None, &WAITS),
        Finish::Held("admission-claim-refused:held-claimed:head:lead-x".into())
    );
    assert!(!other.ran().contains(&"pause".to_owned()));
}

#[test]
fn a_refused_lead_start_gives_the_claim_back_so_the_plan_is_ready_again() {
    let failed = Door {
        start: Some("session-start-unavailable"),
        ..door()
    };
    assert_eq!(
        finish(&failed, None, &WAITS),
        Finish::Held("start-failed:session-start-unavailable".into())
    );
    assert_eq!(failed.ran().last().map(String::as_str), Some("undo"));

    let stuck = Door {
        start: Some("x"),
        undo: Some("record-down"),
        ..door()
    };
    assert_eq!(
        finish(&stuck, None, &WAITS),
        Finish::Held("start-failed:x; claim-not-released:record-down".into())
    );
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
fn the_files_a_row_names_are_read_from_its_text_and_probed_in_the_footprint_the_lead_would_widen_to(
) {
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
    let rendered = render(&named, &fixture_facts());
    let probe = probe_plan_md(&rendered, &row_paths(&named));
    let plan = read_plan(&rendered.dir, &probe).unwrap();
    assert_eq!(plan.footprint.len(), 4, "{:?}", plan.footprint);
}
