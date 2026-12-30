//! Preparation over the pull: which committed items are prepared, at which artifact, in which order. The order itself
//! (P0, flow-blocker, goal-less slot, goal order, tail, the ceiling gate per stage, the reminder facts) is owned by
//! `packages/work-item/rust/tests/query/value_order.rs`: its cases moved there with every assertion kept.
use fgos_supervision::portfolio::Plan;
use fgos_supervision::pull_order::{preparation, pull_order, Prepared, PullFacts, Work, PLAN};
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
        host: None,
        prefer_host: None,
        intent: None,
    }
}

fn view(items: Vec<Item>) -> View {
    let mut v = View::default();
    for i in items {
        v.items.insert(i.id.clone(), i);
    }
    v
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
        prefer_host: None,
        lane: None,
        phases: vec![],
    }
}

fn prepared(work: &Work, plans: &[Plan]) -> Vec<(String, &'static str, String)> {
    let pull = pull_order(
        &work.view,
        &PullFacts {
            now: NOW,
            flow_targets: &[],
            incidents: &[],
            signals: &[],
        },
        PLAN,
    );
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
