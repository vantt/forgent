//! Owning proofs of the standing-order source: which step is current, the input it names, and when it is held. It
//! starts nothing: the step's items are started from the machine's list.
use fgos_supervision::{
    keeper::{ActorState, Decision, Record},
    portfolio::{read_plan, Plan},
    sources::{collect_records, source_status_decisions, Resolver, Source},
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
        }
    }
}

fn current(number: usize, item: &str) -> Standing {
    Standing::Current {
        number,
        item: item.into(),
    }
}

#[test]
fn the_first_step_with_no_plan_is_current_and_the_source_starts_nothing_for_it() {
    let w = World::new();
    assert_eq!(w.verdict(), current(1, ROW_A));
    assert!(w.source().records().unwrap().is_empty());
    assert_eq!(w.source().status().unwrap(), format!("step-1:{ROW_A}"));
}

#[test]
fn a_row_named_by_a_plan_source_or_done_is_planned_and_the_next_row_is_current() {
    let mut w = World::new();
    w.plans = vec![plan("261201-0000-one", "running", &[ROW_A])];
    assert_eq!(w.verdict(), current(1, ROW_B));
    w.rows.insert(ROW_B.into(), "done".into());
    // Step 1 is planned; step 2 names a row and a discussion that is not settled.
    assert_eq!(w.verdict(), current(2, ROW_C));
    assert!(w.source().closed(ROW_A));
    assert!(w.source().closed(ROW_B));
    assert!(!w.source().closed(ROW_C));
}

#[test]
fn a_withdrawn_plan_does_not_plan_the_row_it_names() {
    let mut w = World::new();
    w.plans = vec![plan("261201-0000-one", "withdrawn", &[ROW_A])];
    assert_eq!(w.verdict(), current(1, ROW_A));
}

#[test]
fn a_settled_discussion_in_a_step_is_named_by_its_directory() {
    let mut w = World::new();
    w.rows.insert(ROW_A.into(), "done".into());
    w.rows.insert(ROW_B.into(), "done".into());
    w.rows.insert(ROW_C.into(), "done".into());
    w.settled = vec![DISCUSSION.into()];
    assert_eq!(w.verdict(), current(2, DISCUSSION));
    w.plans = vec![plan(
        "261201-0000-one",
        "ready",
        &[&format!("plans/discussions/{DISCUSSION}/DISCUSSION.md")],
    )];
    // Planned through its source; step 3 names no item.
    assert!(matches!(w.verdict(), Standing::Hold { number: 3, .. }));
}

#[test]
fn a_draft_plan_in_a_step_is_an_input_until_it_is_ready() {
    let mut w = World::new();
    w.order = "## 2026-12-07 10:40: o\n1. Finish `261201-0000-draft` now.\n";
    w.plans = vec![plan("261201-0000-draft", "draft", &[])];
    assert_eq!(w.verdict(), current(1, "261201-0000-draft"));
    w.plans = vec![plan("261201-0000-draft", "ready", &[])];
    assert_eq!(w.verdict(), Standing::Idle(Idle::Exhausted));
}

#[test]
fn no_step_is_current_when_every_step_is_planned_or_the_order_has_no_steps() {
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
    assert_eq!(w.verdict(), current(1, ROW_A));
    assert_eq!(newest_steps(w.order).unwrap().1, ["1. New `p-aaaaaaaaaa`."]);
}

/// The keeper's facts when no head exists.
struct NobodyLive;

impl Resolver for NobodyLive {
    fn actor(&self, _: &Record) -> ActorState {
        ActorState::NotLive
    }
    fn answered(&self, _: &str) -> bool {
        false
    }
    fn start_hold(&self, _: &Record) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn an_idle_keeper_records_why_once_per_change_and_never_repeats_an_unchanged_reason() {
    let names = vec!["standing-orders".to_string()];
    let mut w = World::new();
    let mut past: Vec<Decision> = vec![];
    // One keeper wake: collect the source's state, record only the edge.
    let wake = |w: &World, past: &mut Vec<Decision>| {
        let src = w.source();
        let h = NobodyLive;
        let collected =
            collect_records(&[("standing-orders", Ok(&src))], &h, 2, Default::default()).unwrap();
        let edge = source_status_decisions(&names, &collected.states, past);
        past.extend(edge.clone());
        edge.into_iter().map(|d| d.reason).collect::<Vec<_>>()
    };
    for id in [ROW_A, ROW_B, ROW_C] {
        w.rows.insert(id.into(), "done".into());
    }
    w.order = "## 2026-12-07 10:40: o\n1. Only `p-aaaaaaaaaa`.\n";
    assert_eq!(wake(&w, &mut past), ["idle:standing-order-exhausted"]);
    assert!(wake(&w, &mut past).is_empty(), "same reason, no repeat");
    w.order = "# Orders\n\nNo dated section.\n";
    assert_eq!(wake(&w, &mut past), ["idle:no-order"]);
    assert!(wake(&w, &mut past).is_empty());
    // Work resumes, then the same idle reason is a new change and is recorded again.
    w.order = ORDER;
    assert_eq!(wake(&w, &mut past), ["source-active"]);
    for id in [ROW_A, ROW_B, ROW_C] {
        w.rows.insert(id.into(), "done".into());
    }
    w.order = "## 2026-12-07 10:40: o\n1. Only `p-aaaaaaaaaa`.\n";
    assert_eq!(wake(&w, &mut past), ["idle:standing-order-exhausted"]);
}

#[test]
fn a_step_that_names_no_input_is_held_for_judgement() {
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
