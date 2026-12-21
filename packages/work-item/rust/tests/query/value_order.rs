//! The owner lens and the agent lens over the value projection: the owning proof of the key chain (P0, flow-blocker,
//! goal-less slot, goal order, tail), the ceiling gate per stage, the two reminder facts, each value criterion, the
//! threshold that switches a judged criterion off, and the reason every item carries.

use fgos_work_item::model::item::Item;
use fgos_work_item::query::{
    agent_lens, owner_lens, reaches, Bucket, Criterion, Filter, LensFacts, OwnerOrder, Signal,
    SignalKind,
};
use serde_json::Value;

use super::support::{depends, fact, item, projection};

const NOW: &str = "2026-12-17T00:00:00Z";
const EXECUTE: &str = "execute";
const PLAN: &str = "plan";

fn open(id: &str, created: &str) -> Item {
    let mut i = item(id, "todo");
    i.created = created.into();
    i.ceiling = Some("execute".into());
    i
}

fn goal(id: &str, rank: u64) -> Item {
    let mut g = open(id, "2026-11-01");
    g.work_type = "goal".into();
    g.goal_rank = Some(rank);
    g.active = Some(true);
    g
}

fn in_goal(mut i: Item, g: &str) -> Item {
    i.goal = Some(g.into());
    i
}

fn order(items: Vec<Item>, targets: &[&str], incidents: &[&str], stage: &str) -> OwnerOrder {
    let targets: Vec<String> = targets.iter().map(|s| s.to_string()).collect();
    let incidents: Vec<String> = incidents.iter().map(|s| s.to_string()).collect();
    owner_lens(
        &projection(items),
        &LensFacts {
            now: NOW,
            flow_targets: &targets,
            incidents: &incidents,
        },
        &Filter {
            reaches: Some(stage),
            ..Filter::default()
        },
    )
}

fn plain(items: Vec<Item>) -> OwnerOrder {
    order(items, &[], &[], EXECUTE)
}

fn ids(o: &OwnerOrder) -> Vec<&str> {
    o.ordered.iter().map(|p| p.id.as_str()).collect()
}

fn with(mut i: Item, f: impl FnOnce(&mut Item)) -> Item {
    f(&mut i);
    i
}

#[test]
fn a_p0_comes_first_with_its_open_dependencies_just_before_it() {
    let mut p0 = depends(open("p0", "2026-12-10"), &["dep"]);
    p0.priority = "P0".into();
    let o = plain(vec![
        open("old", "2026-11-01"),
        p0,
        depends(open("dep", "2026-12-05"), &["deeper"]),
        open("deeper", "2026-12-06"),
    ]);
    assert_eq!(ids(&o), vec!["deeper", "dep", "p0", "old"]);
    assert_eq!(o.get("p0").unwrap().bucket, Bucket::P0);
    assert_eq!(
        o.get("dep").unwrap().bucket,
        Bucket::P0Dependency { of: "p0".into() }
    );
}

#[test]
fn flow_blockers_of_running_work_and_of_an_open_incident_come_before_goal_items_ordered_by_work_freed(
) {
    // `wide` frees two waiting items, `narrow` one; the incident's item frees none.
    let o = order(
        vec![
            goal("g", 1),
            in_goal(open("goal-item", "2026-11-01"), "g"),
            depends(open("running", "2026-12-01"), &["narrow"]),
            depends(open("ready", "2026-12-01"), &["wide"]),
            depends(open("other", "2026-12-01"), &["wide"]),
            open("narrow", "2026-12-02"),
            open("wide", "2026-12-03"),
            open("broken", "2026-12-04"),
        ],
        &["running", "ready"],
        &["broken"],
        EXECUTE,
    );
    assert_eq!(&ids(&o)[..3], &["wide", "narrow", "broken"]);
    assert_eq!(
        o.get("wide").unwrap().bucket,
        Bucket::FlowBlocker {
            blocks: vec!["ready".into()]
        }
    );
    assert_eq!(
        o.get("broken").unwrap().bucket,
        Bucket::FlowBlocker {
            blocks: vec!["incident".into()]
        }
    );
    assert!(o.position("goal-item") > o.position("broken"));
}

#[test]
fn after_the_goal_less_slot_goals_go_in_owner_order_and_unblockers_lead_inside_a_goal() {
    let o = plain(vec![
        goal("g1", 1),
        goal("g2", 2),
        in_goal(open("g2-a", "2026-11-01"), "g2"),
        in_goal(open("g1-plain", "2026-11-02"), "g1"),
        in_goal(open("g1-unblocker", "2026-11-20"), "g1"),
        depends(open("waits", "2026-11-03"), &["g1-unblocker"]),
        open("loose-old", "2026-10-01"),
        open("loose-new", "2026-12-01"),
    ]);
    assert_eq!(
        ids(&o),
        vec![
            "loose-old",
            "g1-unblocker",
            "g1-plain",
            "g2-a",
            "waits",
            "loose-new"
        ]
    );
    assert_eq!(o.get("loose-old").unwrap().bucket, Bucket::GoalLessSlot);
    assert_eq!(
        o.get("g2-a").unwrap().bucket,
        Bucket::Goal {
            goal: "g2".into(),
            rank: 2
        }
    );
    assert_eq!(o.get("loose-new").unwrap().bucket, Bucket::Tail);
}

#[test]
fn a_new_item_recorded_with_its_links_takes_its_place_at_the_next_call() {
    let mut items = vec![
        goal("g", 1),
        in_goal(open("goal-item", "2026-11-01"), "g"),
        open("ready", "2026-12-01"),
    ];
    let before = order(items.clone(), &["ready"], &[], EXECUTE);
    assert_eq!(before.position("new"), None);
    items.push(open("new", "2026-12-16"));
    items[2] = depends(open("ready", "2026-12-01"), &["new"]);
    let after = order(items, &["ready"], &[], EXECUTE);
    assert_eq!(after.position("new"), Some(0));
    assert!(matches!(
        after.get("new").unwrap().bucket,
        Bucket::FlowBlocker { .. }
    ));
}

#[test]
fn only_open_items_whose_ceiling_reaches_the_stage_are_pulled() {
    let no_ceiling = with(open("none", "2026-11-01"), |i| i.ceiling = None);
    let plan_only = with(open("plan-only", "2026-11-02"), |i| {
        i.ceiling = Some("plan".into())
    });
    let done = with(open("done", "2026-11-03"), |i| i.status = "done".into());
    let items = vec![
        no_ceiling.clone(),
        plan_only,
        done,
        open("exec", "2026-11-04"),
    ];
    assert_eq!(ids(&order(items.clone(), &[], &[], EXECUTE)), vec!["exec"]);
    assert_eq!(
        ids(&order(items, &[], &[], PLAN)),
        vec!["plan-only", "exec"]
    );
    assert!(!reaches(&no_ceiling, PLAN));
}

#[test]
fn the_reminder_facts_name_a_p0_over_a_waiting_flow_blocker_and_a_goal_order_that_fights_the_graph()
{
    let mut p0 = open("p0", "2026-12-10");
    p0.priority = "P0".into();
    let o = order(
        vec![
            p0,
            depends(open("running", "2026-12-01"), &["blocker"]),
            open("blocker", "2026-12-02"),
            goal("g1", 1),
            goal("g2", 2),
            in_goal(depends(open("first", "2026-11-01"), &["later"]), "g1"),
            in_goal(open("later", "2026-11-02"), "g2"),
        ],
        &["running"],
        &[],
        EXECUTE,
    );
    assert_eq!(
        o.p0_over_flow_blockers,
        vec![("p0".to_owned(), "blocker".to_owned())]
    );
    assert_eq!(
        o.order_fights_graph,
        vec![("first".to_owned(), "later".to_owned())]
    );
}

fn with_value(mut i: Item, mission: &str, tier: &str, effort: &str, risk: &str) -> Item {
    i.value.mission = fact(mission);
    i.value.tier = fact(tier);
    i.value.effort = fact(effort);
    i.value.risk = fact(risk);
    i
}

#[test]
fn the_goal_less_slot_takes_the_head_of_the_tail_by_vector_not_the_oldest() {
    // Both carry every fact, so every criterion is on; the newer one is the better mission.
    let o = plain(vec![
        with_value(open("old-self", "2026-10-01"), "self", "dod", "S", "low"),
        with_value(
            open("new-project", "2026-12-01"),
            "workflow",
            "dod",
            "S",
            "low",
        ),
    ]);
    assert_eq!(ids(&o), vec!["new-project", "old-self"]);
    assert_eq!(o.get("new-project").unwrap().bucket, Bucket::GoalLessSlot);
}

#[test]
fn inside_the_tail_mission_tier_unblocks_waiting_effort_then_risk_and_age_decide_in_that_order() {
    let base =
        |id: &str, created: &str| with_value(open(id, created), "project", "dod", "M", "low");
    let o = plain(vec![
        with(base("age-late", "2026-12-02"), |_| {}),
        with(base("age-early", "2026-12-01"), |_| {}),
        with(base("risk-high", "2026-11-01"), |i| {
            i.value.risk = fact("high")
        }),
        with(base("effort-small", "2026-11-02"), |i| {
            i.value.effort = fact("S")
        }),
        with(base("tier-better", "2026-11-03"), |i| {
            i.value.tier = fact("ship-faster")
        }),
        with(base("mission-self", "2026-11-04"), |i| {
            i.value.mission = fact("self")
        }),
    ]);
    // Mission self last; among the rest the better tier first, then the smaller effort, then lower risk, then age.
    assert_eq!(
        ids(&o),
        vec![
            "tier-better",
            "effort-small",
            "age-early",
            "age-late",
            "risk-high",
            "mission-self"
        ]
    );
}

#[test]
fn waiting_is_open_questions_before_unsettled_friction_never_a_sum_and_a_settled_signal_waits_on_nothing(
) {
    let base = projection(vec![open("a", "2026-12-01"), open("b", "2026-12-02")]);
    let signal = |id: &str, kind, open: bool, item: &str| Signal {
        id: id.into(),
        kind,
        open,
        items: vec![item.into()],
    };
    let ask = |signals: Vec<Signal>| {
        owner_lens(
            &fgos_work_item::query::ValueProjection::from_view(base.view().clone(), signals),
            &LensFacts {
                now: NOW,
                flow_targets: &[],
                incidents: &[],
            },
            &Filter::default(),
        )
    };
    let mut signals: Vec<Signal> = (0..5)
        .map(|n| signal(&format!("f{n}"), SignalKind::Friction, true, "a"))
        .collect();
    signals.push(signal("q1", SignalKind::Question, true, "b"));
    assert_eq!(ids(&ask(signals.clone())), vec!["b", "a"]);
    // The same signal id, settled, replaces the open one.
    signals.push(signal("q1", SignalKind::Question, false, "b"));
    let settled = ask(signals);
    assert_eq!(ids(&settled), vec!["a", "b"]);
    assert!(settled
        .get("a")
        .unwrap()
        .line()
        .contains("waiting 0 questions, 5 friction"));
}

#[test]
fn inside_a_goal_the_facet_with_the_most_open_rows_goes_first_then_unblockers() {
    let facet = |mut i: Item, label: &str| {
        i.value.done_when_facet = Some(label.into());
        i
    };
    let o = plain(vec![
        goal("g", 1),
        facet(in_goal(open("lone", "2026-11-01"), "g"), "docs"),
        facet(in_goal(open("proof-1", "2026-11-02"), "g"), "proof"),
        facet(in_goal(open("proof-2", "2026-11-03"), "g"), "proof"),
        facet(in_goal(open("proof-unblocker", "2026-11-04"), "g"), "proof"),
        depends(open("waits", "2026-11-05"), &["proof-unblocker"]),
    ]);
    // `waits` is goal-less: the slot. Inside the goal the three-row facet leads, its unblocker first.
    assert_eq!(
        ids(&o),
        vec!["waits", "proof-unblocker", "proof-1", "proof-2", "lone"]
    );
}

#[test]
fn a_judged_criterion_under_the_threshold_is_off_and_the_line_says_so() {
    // One of three carries a tier: 33% is under 80%, so the tier does not order and age does.
    let o = plain(vec![
        with(open("old", "2026-11-01"), |_| {}),
        with(open("new-tier", "2026-12-01"), |i| {
            i.value.tier = fact("ship-faster")
        }),
        open("mid", "2026-11-15"),
    ]);
    assert_eq!(ids(&o), vec!["old", "mid", "new-tier"]);
    assert!(o.get("old").unwrap().line().contains("tier off (33%)"));
    assert!(o.get("old").unwrap().line().contains("mission off (0%)"));
}

#[test]
fn every_ordered_item_carries_a_reason_with_a_criterion_code_on_one_line() {
    let o = plain(vec![
        goal("g", 1),
        in_goal(
            with_value(open("a", "2026-11-01"), "project", "dod", "S", "low"),
            "g",
        ),
        open("b", "2026-11-02"),
    ]);
    for ordered in &o.ordered {
        assert!(!ordered.reasons.is_empty());
        assert!(ordered.line().contains("age "));
        assert!(!ordered.line().contains('\n'));
    }
    let line = o.get("a").unwrap().line();
    assert!(line.starts_with("goal g (rank 1)"), "{line}");
    assert!(
        line.contains("mission project") || line.contains("mission off"),
        "{line}"
    );
}

#[test]
fn the_agent_lens_sorts_by_the_criteria_it_is_given_over_the_same_vectors_and_changes_nothing() {
    let p = projection(vec![
        with(open("a", "2026-11-01"), |i| i.value.effort = fact("L")),
        with(open("b", "2026-11-02"), |i| i.value.effort = fact("S")),
    ]);
    let facts = LensFacts {
        now: NOW,
        flow_targets: &[],
        incidents: &[],
    };
    let by_effort = agent_lens(&p, &facts, &Filter::default(), &[Criterion::EffortRisk]);
    let by_age = agent_lens(&p, &facts, &Filter::default(), &[Criterion::Age]);
    let names =
        |v: &[fgos_work_item::query::Ordered]| v.iter().map(|o| o.id.clone()).collect::<Vec<_>>();
    assert_eq!(names(&by_effort), vec!["b", "a"]);
    assert_eq!(names(&by_age), vec!["a", "b"]);
    assert_eq!(
        p,
        projection(vec![
            with(open("a", "2026-11-01"), |i| i.value.effort = fact("L")),
            with(open("b", "2026-11-02"), |i| i.value.effort = fact("S")),
        ])
    );
    assert_eq!(Criterion::parse("effort-risk"), Some(Criterion::EffortRisk));
    assert_eq!(Criterion::parse("nope"), None);
}

#[test]
fn the_ready_filter_keeps_the_relative_order_of_the_owner_lens() {
    let items = vec![
        open("blocker", "2026-12-01"),
        depends(open("waits", "2026-11-01"), &["blocker"]),
        open("free", "2026-12-05"),
    ];
    let p = projection(items);
    let facts = LensFacts {
        now: NOW,
        flow_targets: &[],
        incidents: &[],
    };
    let all = owner_lens(&p, &facts, &Filter::default());
    let ready = owner_lens(
        &p,
        &facts,
        &Filter {
            ready: true,
            ..Filter::default()
        },
    );
    let kept: Vec<&str> = ids(&all)
        .into_iter()
        .filter(|id| ready.position(id).is_some())
        .collect();
    assert_eq!(kept, ids(&ready));
    assert_eq!(ids(&ready), vec!["blocker", "free"]);
    let _ = Value::Null;
}

// Criterion 9 (VO-D5): a take is a deviation only when no answered item is the lens's first item for the stage.
#[test]
fn a_take_that_answers_the_first_item_is_no_deviation_and_any_other_names_advice_and_choice() {
    use fgos_work_item::query::deviation_of;
    let mut best = open("best", "2026-11-02");
    best.value.tier = fact("ship-faster");
    let mut mid = open("mid", "2026-11-01");
    mid.value.tier = fact("dod");
    let mut low = open("low", "2026-11-01");
    low.value.tier = fact("polish");
    let ordered = order(vec![low, best, mid], &[], &[], EXECUTE).ordered;
    let ids = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(deviation_of(&ordered, &ids(&["best", "low"])), None);
    assert_eq!(
        deviation_of(&ordered, &ids(&["low", "mid"])),
        Some(("best".to_owned(), "mid".to_owned())),
        "the choice is the best-placed item the artifact answers"
    );
    assert_eq!(
        deviation_of(&ordered, &[]),
        None,
        "an artifact answering no row has nothing to deviate from"
    );
    assert_eq!(
        deviation_of(&[], &ids(&["x"])),
        None,
        "no advice, no deviation"
    );
    assert_eq!(
        deviation_of(&ordered, &ids(&["unlisted"])),
        Some(("best".to_owned(), "unlisted".to_owned()))
    );
}
