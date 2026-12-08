//! Owning proofs of the standing-order scheduling source: which step is next, when it starts a planner, and why it
//! starts none.
use fgos_supervision::{
    keeper::NeedKind,
    portfolio::{head_name, read_plan, Plan},
    sources::Source,
    standing_order_source::*,
};
use std::collections::BTreeMap;

const ROW_A: &str = "p-aaaaaaaaaa";
const ROW_B: &str = "p-bbbbbbbbbb";
const ROW_C: &str = "p-cccccccccc";
const DISCUSSION: &str = "ds-dddddddddd-demo";

const ORDER: &str = "# Standing owner orders\n\nNewest first.\n\n\
## 2026-12-07 10:40: the newest order\n\nWords.\n\n**Order.**\n\
1. Clear the blockages first: `p-aaaaaaaaaa` and `p-bbbbbbbbbb`.\n\
2. Then `p-cccccccccc`, in step\n   with its discussion ds-dddddddddd.\n\
3. Then one rc release and a split across the two machines.\n\n\
## 2026-12-06 07:22: an older order\n\n**Order.**\n1. Old step for `p-oooooooooo`.\n";

fn plan(dir: &str, status: &str, source: &[&str]) -> Plan {
    let sources: String = source.iter().map(|s| format!("  - {s}\n")).collect();
    read_plan(
        dir,
        &format!("---\ntitle: T\npriority: P1\nstatus: {status}\nsource:\n{sources}---\n| id | title | depends-on | footprint | wave | status |\n|---|---|---|---|---|---|\n| 1 | One | - | src/x | 1 | ready |\n"),
    )
    .unwrap()
}

struct World {
    order: &'static str,
    plans: Vec<Plan>,
    rows: BTreeMap<String, String>,
    settled: Vec<String>,
    live_planners: Vec<String>,
    lead_load: usize,
    max_leads: usize,
}
impl World {
    fn new() -> Self {
        let mut rows = BTreeMap::new();
        for id in [ROW_A, ROW_B, ROW_C] {
            rows.insert(id.to_owned(), "proposed".to_owned());
        }
        Self {
            order: ORDER,
            plans: vec![],
            rows,
            settled: vec![],
            live_planners: vec![],
            lead_load: 0,
            max_leads: 4,
        }
    }
    fn verdict(&self) -> Standing {
        self.source().verdict()
    }
    fn source(&self) -> StandingOrders<'_> {
        StandingOrders {
            order: self.order,
            plans: &self.plans,
            rows: &self.rows,
            settled: &self.settled,
            live_planners: &self.live_planners,
            lead_load: self.lead_load,
            max_leads: self.max_leads,
            project_handle: "demo",
        }
    }
}

fn start(item: &str) -> Standing {
    Standing::Start { item: item.into() }
}

#[test]
fn the_first_step_with_no_plan_starts_the_planner_of_its_first_unplanned_row() {
    let w = World::new();
    assert_eq!(w.verdict(), start(ROW_A));
    let records = w.source().records().unwrap();
    assert_eq!(records.len(), 1);
    let need = records[0].needs.as_ref().unwrap();
    assert_eq!(
        (records[0].item.as_str(), records[0].step.as_str()),
        (ROW_A, "plan")
    );
    assert_eq!(need.kind, NeedKind::Role);
    assert_eq!(
        need.reference,
        format!("head:planner-{}", head_name("demo", ROW_A))
    );
    assert_eq!(need.max_rounds, Some(1));
}

#[test]
fn a_row_named_by_a_plan_source_or_done_is_planned_and_the_next_row_starts() {
    let mut w = World::new();
    w.plans = vec![plan("261201-0000-one", "running", &[ROW_A])];
    assert_eq!(w.verdict(), start(ROW_B));
    w.rows.insert(ROW_B.into(), "done".into());
    // Step 1 is planned; step 2 names a row and a discussion that is not settled.
    assert_eq!(w.verdict(), start(ROW_C));
    assert!(w.source().closed(ROW_A));
    assert!(w.source().closed(ROW_B));
    assert!(!w.source().closed(ROW_C));
}

#[test]
fn a_withdrawn_plan_does_not_plan_the_row_it_names() {
    let mut w = World::new();
    w.plans = vec![plan("261201-0000-one", "withdrawn", &[ROW_A])];
    assert_eq!(w.verdict(), start(ROW_A));
}

#[test]
fn a_settled_discussion_in_a_step_starts_its_planner_by_its_directory() {
    let mut w = World::new();
    w.rows.insert(ROW_A.into(), "done".into());
    w.rows.insert(ROW_B.into(), "done".into());
    w.rows.insert(ROW_C.into(), "done".into());
    w.settled = vec![DISCUSSION.into()];
    assert_eq!(w.verdict(), start(DISCUSSION));
    w.plans = vec![plan(
        "261201-0000-one",
        "ready",
        &[&format!("plans/discussions/{DISCUSSION}/DISCUSSION.md")],
    )];
    // Planned through its source; step 3 names no item.
    assert!(matches!(w.verdict(), Standing::Hold { number: 3, .. }));
}

#[test]
fn a_draft_plan_in_a_step_starts_a_planner_that_takes_it_to_ready() {
    let mut w = World::new();
    w.order = "## 2026-12-07 10:40: o\n1. Finish `261201-0000-draft` now.\n";
    w.plans = vec![plan("261201-0000-draft", "draft", &[])];
    assert_eq!(w.verdict(), start("261201-0000-draft"));
    w.plans = vec![plan("261201-0000-draft", "ready", &[])];
    assert_eq!(w.verdict(), Standing::Idle(Idle::Exhausted));
}

#[test]
fn nothing_starts_when_every_step_is_planned_or_the_order_has_no_steps() {
    let mut w = World::new();
    for id in [ROW_A, ROW_B, ROW_C] {
        w.rows.insert(id.into(), "done".into());
    }
    w.settled = vec![];
    // Step 3 names nothing, so the order is not exhausted: it is held.
    assert!(matches!(w.verdict(), Standing::Hold { number: 3, .. }));
    w.order = "## 2026-12-07 10:40: o\n1. Only `p-aaaaaaaaaa`.\n";
    assert_eq!(w.verdict(), Standing::Idle(Idle::Exhausted));
    assert!(w.source().records().unwrap().is_empty());
    w.order = "# Orders\n\nNo dated section.\n";
    assert_eq!(w.verdict(), Standing::Idle(Idle::NoOrder));
}

#[test]
fn only_the_newest_dated_section_counts_whatever_its_place_in_the_file() {
    let mut w = World::new();
    assert_eq!(newest_steps(ORDER).unwrap().0, "2026-12-07 10:40");
    // The older section's row is never read.
    assert_eq!(named_rows(ORDER), [ROW_A, ROW_B, ROW_C]);
    w.order = "## 2026-12-01 09:00: old\n1. Old `p-oooooooooo`.\n\n## 2026-12-08 08:00: new\n1. New `p-aaaaaaaaaa`.\n";
    assert_eq!(w.verdict(), start(ROW_A));
    assert_eq!(newest_steps(w.order).unwrap().1, ["1. New `p-aaaaaaaaaa`."]);
}

#[test]
fn nothing_starts_when_the_lead_load_and_live_planners_reach_the_tighter_cap() {
    let mut w = World::new();
    w.max_leads = 4;
    w.lead_load = 2;
    assert_eq!(w.verdict(), Standing::Idle(Idle::AtCap));
    w.lead_load = 1;
    assert_eq!(w.verdict(), start(ROW_A));
    // A live planner of another item counts against the same cap.
    w.live_planners = vec!["head:planner-demo-other".into()];
    assert_eq!(w.verdict(), Standing::Idle(Idle::AtCap));
    // A cap below two is the tighter one.
    w.live_planners.clear();
    w.lead_load = 0;
    w.max_leads = 1;
    assert_eq!(w.verdict(), start(ROW_A));
    w.lead_load = 1;
    assert_eq!(w.verdict(), Standing::Idle(Idle::AtCap));
    assert!(w.source().records().unwrap().is_empty());
    assert_eq!(Idle::AtCap.reason(), "at-cap");
}

#[test]
fn nothing_starts_when_a_planner_for_the_item_is_already_live() {
    let mut w = World::new();
    w.live_planners = vec![format!("head:planner-{}", head_name("demo", ROW_A))];
    w.max_leads = 4;
    assert_eq!(w.verdict(), Standing::Idle(Idle::PlannerLive(ROW_A.into())));
    assert!(w.source().records().unwrap().is_empty());
}

#[test]
fn a_step_that_names_no_planner_input_is_held_for_judgement_and_starts_nothing() {
    let mut w = World::new();
    w.order = "## 2026-12-07 10:40: o\n1. Then one rc release, no row named.\n";
    assert!(matches!(w.verdict(), Standing::Hold { number: 1, .. }));
    let records = w.source().records().unwrap();
    assert_eq!(records.len(), 1);
    assert!(records[0].needs.is_none());
    assert_eq!(records[0].item, "standing-order-2026-12-07-10-40-step-1");
    // A row the backlog does not hold is no planner input either.
    w.order = "## 2026-12-07 10:40: o\n1. Plan `p-eeeeeeeeee`.\n";
    assert!(matches!(w.verdict(), Standing::Hold { number: 1, .. }));
}
