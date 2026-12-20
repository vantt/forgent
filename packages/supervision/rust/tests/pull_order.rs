//! The pull order: the owning proof of the key chain (P0, flow-blocker, goal-less slot, goal order, tie-break), the
//! ceiling gate per stage, and the two reminder facts. Pure over a work-item view built item by item.
use fgos_supervision::portfolio::Plan;
use fgos_supervision::pull_order::{
    preparation, pull_order, reaches, Prepared, Pull, PullFacts, Why, Work, EXECUTE, PLAN,
};
use fgos_work_item::model::item::Item;
use fgos_work_item::model::view::View;

const NOW: &str = "2026-12-17T00:00:00Z";

fn item(id: &str, created: &str) -> Item {
    Item {
        id: id.into(),
        title: format!("title {id}"),
        domain: "coding".into(),
        work_type: "feature".into(),
        priority: "P2".into(),
        area: "work".into(),
        status: "todo".into(),
        status_b: None,
        status_c: None,
        status_category: "todo".into(),
        reason: None,
        stage: None,
        step: None,
        workflow: None,
        workflow_digest: None,
        goal: None,
        goal_rank: None,
        strategic_theme: None,
        reviewed: None,
        active: None,
        ceiling: Some("execute".into()),
        park_reason: None,
        not_before: None,
        waiting_on: None,
        links: Default::default(),
        origin: None,
        created: created.into(),
        created_by: None,
        imported_blob: None,
        value: Default::default(),
    }
}

fn depends(mut i: Item, on: &[&str]) -> Item {
    i.links.depends_on = on.iter().map(|s| s.to_string()).collect();
    i
}

fn goal(id: &str, rank: u64) -> Item {
    let mut g = item(id, "2026-11-01");
    g.work_type = "goal".into();
    g.goal_rank = Some(rank);
    g.active = Some(true);
    g
}

fn in_goal(mut i: Item, g: &str) -> Item {
    i.goal = Some(g.into());
    i
}

fn view(items: Vec<Item>) -> View {
    let mut v = View::default();
    for i in items {
        v.items.insert(i.id.clone(), i);
    }
    v
}

fn order(v: &View, targets: &[&str], incidents: &[&str], stage: &str) -> Pull {
    let targets: Vec<String> = targets.iter().map(|s| s.to_string()).collect();
    let incidents: Vec<String> = incidents.iter().map(|s| s.to_string()).collect();
    pull_order(
        v,
        &PullFacts {
            now: NOW,
            flow_targets: &targets,
            incidents: &incidents,
        },
        stage,
    )
}

fn ids(pull: &Pull) -> Vec<&str> {
    pull.pulled.iter().map(|p| p.item.as_str()).collect()
}

#[test]
fn a_p0_comes_first_with_its_open_dependencies_just_before_it() {
    let mut p0 = depends(item("p0", "2026-12-10"), &["dep"]);
    p0.priority = "P0".into();
    let v = view(vec![
        item("old", "2026-11-01"),
        p0,
        depends(item("dep", "2026-12-05"), &["deeper"]),
        item("deeper", "2026-12-06"),
    ]);
    let pull = order(&v, &[], &[], EXECUTE);
    assert_eq!(ids(&pull), vec!["deeper", "dep", "p0", "old"]);
    assert_eq!(pull.why("p0"), Some(&Why::P0));
    assert_eq!(
        pull.why("dep"),
        Some(&Why::P0Dependency { of: "p0".into() })
    );
}

#[test]
fn flow_blockers_of_running_work_and_of_an_open_incident_come_before_goal_items_ordered_by_work_freed(
) {
    // `wide` frees two waiting items, `narrow` one; the incident's item frees none.
    let v = view(vec![
        goal("g", 1),
        in_goal(item("goal-item", "2026-11-01"), "g"),
        depends(item("running", "2026-12-01"), &["narrow"]),
        depends(item("ready", "2026-12-01"), &["wide"]),
        depends(item("other", "2026-12-01"), &["wide"]),
        item("narrow", "2026-12-02"),
        item("wide", "2026-12-03"),
        item("broken", "2026-12-04"),
    ]);
    let pull = order(&v, &["running", "ready"], &["broken"], EXECUTE);
    assert_eq!(&ids(&pull)[..3], &["wide", "narrow", "broken"]);
    assert_eq!(
        pull.why("wide"),
        Some(&Why::FlowBlocker {
            blocks: vec!["ready".into()]
        })
    );
    assert_eq!(
        pull.why("broken"),
        Some(&Why::FlowBlocker {
            blocks: vec!["incident".into()]
        })
    );
    assert!(pull.position("goal-item") > pull.position("broken"));
}

#[test]
fn after_the_goal_less_slot_goals_go_in_owner_order_and_unblockers_lead_inside_a_goal() {
    let v = view(vec![
        goal("g1", 1),
        goal("g2", 2),
        in_goal(item("g2-a", "2026-11-01"), "g2"),
        in_goal(item("g1-plain", "2026-11-02"), "g1"),
        in_goal(item("g1-unblocker", "2026-11-20"), "g1"),
        depends(item("waits", "2026-11-03"), &["g1-unblocker"]),
        item("loose-old", "2026-10-01"),
        item("loose-new", "2026-12-01"),
    ]);
    let pull = order(&v, &[], &[], EXECUTE);
    assert_eq!(
        ids(&pull),
        vec![
            "loose-old",
            "g1-unblocker",
            "g1-plain",
            "g2-a",
            "waits",
            "loose-new"
        ]
    );
    assert_eq!(pull.why("loose-old"), Some(&Why::GoalLessSlot));
    assert_eq!(
        pull.why("g2-a"),
        Some(&Why::Goal {
            goal: "g2".into(),
            rank: 2
        })
    );
    assert_eq!(pull.why("loose-new"), Some(&Why::TieBreak));
}

#[test]
fn a_new_item_recorded_with_its_links_takes_its_place_at_the_next_call() {
    let mut items = vec![
        goal("g", 1),
        in_goal(item("goal-item", "2026-11-01"), "g"),
        depends(item("ready", "2026-12-01"), &[]),
    ];
    let before = order(&view(items.clone()), &["ready"], &[], EXECUTE);
    assert_eq!(before.position("new"), None);
    items.push(item("new", "2026-12-16"));
    items[2] = depends(item("ready", "2026-12-01"), &["new"]);
    let after = order(&view(items), &["ready"], &[], EXECUTE);
    assert_eq!(after.position("new"), Some(0));
    assert!(matches!(after.why("new"), Some(Why::FlowBlocker { .. })));
}

#[test]
fn only_open_items_whose_ceiling_reaches_the_stage_are_pulled() {
    let mut no_ceiling = item("none", "2026-11-01");
    no_ceiling.ceiling = None;
    let mut plan_only = item("plan-only", "2026-11-02");
    plan_only.ceiling = Some("plan".into());
    let mut done = item("done", "2026-11-03");
    done.status = "done".into();
    let v = view(vec![
        no_ceiling,
        plan_only,
        done,
        item("exec", "2026-11-04"),
    ]);
    assert_eq!(ids(&order(&v, &[], &[], EXECUTE)), vec!["exec"]);
    assert_eq!(ids(&order(&v, &[], &[], PLAN)), vec!["plan-only", "exec"]);
    assert!(!reaches(&v.items["none"], PLAN));
}

#[test]
fn the_reminder_facts_name_a_p0_over_a_waiting_flow_blocker_and_a_goal_order_that_fights_the_graph()
{
    let mut p0 = item("p0", "2026-12-10");
    p0.priority = "P0".into();
    let v = view(vec![
        p0,
        depends(item("running", "2026-12-01"), &["blocker"]),
        item("blocker", "2026-12-02"),
        goal("g1", 1),
        goal("g2", 2),
        in_goal(depends(item("first", "2026-11-01"), &["later"]), "g1"),
        in_goal(item("later", "2026-11-02"), "g2"),
    ]);
    let pull = order(&v, &["running"], &[], EXECUTE);
    assert_eq!(
        pull.p0_over_flow_blockers,
        vec![("p0".to_owned(), "blocker".to_owned())]
    );
    assert_eq!(
        pull.order_fights_graph,
        vec![("first".to_owned(), "later".to_owned())]
    );
}

fn plan_answering(dir: &str, status: &str, item: &str) -> Plan {
    Plan {
        dir: dir.into(),
        title: dir.into(),
        status: status.into(),
        priority: "P2".into(),
        created: "2026-11-01".into(),
        blocked_by: vec![],
        footprint: vec![],
        source: vec![item.into()],
        lead: None,
        host: None,
        lane: None,
        phases: vec![],
    }
}

fn prepared(work: &Work, plans: &[Plan]) -> Vec<(String, &'static str, String)> {
    let pull = order(&work.view, &[], &[], PLAN);
    preparation(plans, work, &pull)
        .into_iter()
        .map(
            |Prepared {
                 key,
                 artifact,
                 status,
                 ..
             }| (key, artifact, status),
        )
        .collect()
}

// Criterion 2 (D14, D16): no other test proves which committed items are prepared, at which artifact, in which order.
#[test]
fn committed_items_without_a_plan_are_prepared_in_pull_order_at_their_latest_artifact_and_no_ceiling_is_never_prepared(
) {
    let mut none = item("none", "2026-10-01");
    none.ceiling = None;
    let mut work = Work {
        view: view(vec![
            none,
            item("bare", "2026-11-03"),
            item("settled-item", "2026-11-01"),
            item("open-item", "2026-11-02"),
            item("planned-item", "2026-10-15"),
            item("paused-item", "2026-10-20"),
        ]),
        now: NOW.into(),
        ..Work::default()
    };
    for (dir, id, status) in [
        ("ds-aaaaaaaaaa-s", "settled-item", "settled"),
        ("ds-bbbbbbbbbb-o", "open-item", "open"),
        ("ds-cccccccccc-p", "paused-item", "paused"),
    ] {
        work.discussions.insert(dir.into(), vec![id.into()]);
        work.discussion_status.insert(dir.into(), status.into());
    }
    let plans = [plan_answering("planned", "draft", "planned-item")];
    assert_eq!(
        prepared(&work, &plans),
        vec![
            (
                "ds-aaaaaaaaaa-s".to_owned(),
                "discussion",
                "settled".to_owned()
            ),
            (
                "ds-bbbbbbbbbb-o".to_owned(),
                "discussion",
                "open".to_owned()
            ),
            ("bare".to_owned(), "item", "init".to_owned()),
        ]
    );
}
