//! One proof per write-time check: base version, idempotency key, link target, cycle, mergedInto, and the
//! domain, workType and ceiling of an item.

use std::collections::BTreeMap;

use fgos_work_item::model::checks::*;
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::view::View;
use fgos_work_item::{DomainSpec, Registry};
use serde_json::json;

use crate::model::support::*;

struct OneDomain;

impl Registry for OneDomain {
    fn domain(&self, domain: &str) -> Option<DomainSpec> {
        (domain == "coding").then(|| DomainSpec {
            work_types: vec!["feature".into(), "bug".into()],
            layer_b: BTreeMap::new(),
            ..DomainSpec::default()
        })
    }
}

fn items(ids: &[&str]) -> View {
    View::fold(sequenced(
        ids.iter().map(|id| created(id, "todo")).collect(),
    ))
}

#[test]
fn base_version_must_equal_the_key_of_the_last_event_on_the_target() {
    let view = items(&["p-aaaaaaaa", "p-bbbbbbbb"]);
    check_base_version(&view, "p-bbbbbbbb", "create-p-bbbbbbbb").unwrap();
    check_base_version(&view, "p-new", "").unwrap();
    let refusal = check_base_version(&view, "p-bbbbbbbb", "").unwrap_err();
    assert_eq!(refusal.code, code::STALE_BASE_VERSION);
    assert_eq!(refusal.carries["expected"], json!(""));
    assert_eq!(refusal.carries["actual"], json!("create-p-bbbbbbbb"));
}

#[test]
fn a_recorded_idempotency_key_is_a_replay() {
    let view = items(&["p-aaaaaaaa"]);
    check_idempotency(&view, "p-aaaaaaaa", "fresh").unwrap();
    check_idempotency(&view, "p-other", "create-p-aaaaaaaa").unwrap();
    let refusal = check_idempotency(&view, "p-aaaaaaaa", "create-p-aaaaaaaa").unwrap_err();
    assert_eq!(refusal.code, code::REPLAYED_KEY);
    assert_eq!(
        refusal.carries["idempotencyKey"],
        json!("create-p-aaaaaaaa")
    );
}

#[test]
fn a_link_to_an_unknown_item_is_refused() {
    let view = items(&["p-aaaaaaaa"]);
    for relation in ["dependsOn", "parent", "mergedInto", "discoveredFrom"] {
        let refusal = check_link(&view, "p-aaaaaaaa", relation, "p-missing").unwrap_err();
        assert_eq!(refusal.code, code::UNKNOWN_ITEM, "{relation}");
        assert_eq!(refusal.carries["id"], json!("p-missing"));
    }
    let refusal = check_link(&view, "p-missing", "dependsOn", "p-aaaaaaaa").unwrap_err();
    assert_eq!(refusal.carries["id"], json!("p-missing"));
}

#[test]
fn a_source_link_holds_free_text() {
    check_link(
        &items(&["p-aaaaaaaa"]),
        "p-aaaaaaaa",
        "source",
        "ds-whatever",
    )
    .unwrap();
}

#[test]
fn a_dependency_that_closes_a_cycle_is_refused_with_the_cycle() {
    let view = View::fold(sequenced(vec![
        created("p-aaaaaaaa", "todo"),
        created("p-bbbbbbbb", "todo"),
        created("p-cccccccc", "todo"),
        link("p-aaaaaaaa", "dependsOn", "p-bbbbbbbb", "", "k1"),
        link("p-bbbbbbbb", "dependsOn", "p-cccccccc", "", "k2"),
    ]));
    check_link(&view, "p-aaaaaaaa", "dependsOn", "p-cccccccc").unwrap();
    let refusal = check_link(&view, "p-cccccccc", "dependsOn", "p-aaaaaaaa").unwrap_err();
    assert_eq!(refusal.code, code::CYCLE);
    assert_eq!(refusal.carries["relation"], json!("dependsOn"));
    assert_eq!(refusal.carries["target"], json!("p-aaaaaaaa"));
    let cycle = refusal.carries["cycle"].as_array().unwrap();
    assert_eq!(cycle.len(), 3);
    let selfdep = check_link(&view, "p-aaaaaaaa", "dependsOn", "p-aaaaaaaa").unwrap_err();
    assert_eq!(selfdep.code, code::CYCLE);
}

#[test]
fn a_parent_that_closes_a_cycle_is_refused() {
    let view = View::fold(sequenced(vec![
        created("p-aaaaaaaa", "todo"),
        created("p-bbbbbbbb", "todo"),
        link("p-aaaaaaaa", "parent", "p-bbbbbbbb", "", "k1"),
    ]));
    let refusal = check_link(&view, "p-bbbbbbbb", "parent", "p-aaaaaaaa").unwrap_err();
    assert_eq!(refusal.code, code::CYCLE);
    assert_eq!(refusal.carries["relation"], json!("parent"));
}

#[test]
fn merged_into_needs_an_existing_other_item() {
    let view = items(&["p-aaaaaaaa", "p-bbbbbbbb"]);
    check_merged_into(&view, "p-aaaaaaaa", "p-bbbbbbbb").unwrap();
    assert_eq!(
        check_merged_into(&view, "p-aaaaaaaa", "p-gone")
            .unwrap_err()
            .code,
        code::UNKNOWN_ITEM
    );
    assert_eq!(
        check_merged_into(&view, "p-aaaaaaaa", "p-aaaaaaaa")
            .unwrap_err()
            .code,
        code::CYCLE
    );
}

#[test]
fn discovered_from_and_merged_into_cannot_point_at_the_item_itself() {
    let view = items(&["p-aaaaaaaa", "p-bbbbbbbb"]);
    for relation in ["discoveredFrom", "mergedInto"] {
        check_link(&view, "p-aaaaaaaa", relation, "p-bbbbbbbb").unwrap();
        let refusal = check_link(&view, "p-aaaaaaaa", relation, "p-aaaaaaaa").unwrap_err();
        assert_eq!(refusal.code, code::CYCLE, "{relation}");
        assert_eq!(refusal.carries["relation"], json!(relation));
        assert_eq!(refusal.carries["target"], json!("p-aaaaaaaa"));
    }
}

#[test]
fn domain_work_type_and_ceiling_are_checked() {
    check_classification(&OneDomain, "coding", "bug", Some("plan")).unwrap();
    check_classification(&OneDomain, "coding", "feature", None).unwrap();
    let refusal = check_classification(&OneDomain, "sales", "bug", None).unwrap_err();
    assert_eq!(refusal.code, code::UNKNOWN_DOMAIN);
    let refusal = check_classification(&OneDomain, "coding", "epic", None).unwrap_err();
    assert_eq!(refusal.code, code::UNKNOWN_WORK_TYPE);
    assert_eq!(refusal.carries["workType"], json!("epic"));
    let refusal = check_classification(&OneDomain, "coding", "bug", Some("clarify")).unwrap_err();
    assert_eq!(refusal.code, code::INVALID_CEILING);
    assert_eq!(refusal.carries["ceiling"], json!("clarify"));
}

#[test]
fn waits_for_closes_a_cycle_with_depends_on_and_related_refuses_only_itself() {
    let mut view = items(&["p-aaaaaaaa", "p-bbbbbbbb"]);
    view.apply(
        100,
        &link(
            "p-aaaaaaaa",
            "dependsOn",
            "p-bbbbbbbb",
            "create-p-aaaaaaaa",
            "k1",
        ),
    );
    let refusal = check_link(&view, "p-bbbbbbbb", "waitsFor", "p-aaaaaaaa").unwrap_err();
    assert_eq!(refusal.code, code::CYCLE);
    check_link(&view, "p-bbbbbbbb", "related", "p-aaaaaaaa").unwrap();
    check_link(&view, "p-bbbbbbbb", "supersedes", "p-aaaaaaaa").unwrap();
    let own = check_link(&view, "p-aaaaaaaa", "related", "p-aaaaaaaa").unwrap_err();
    assert_eq!(own.code, code::CYCLE);
}

#[test]
fn accept_needs_a_proposed_edge_of_that_pair() {
    let view = items(&["p-aaaaaaaa", "p-bbbbbbbb"]);
    let refusal = check_accept(&view, "p-bbbbbbbb", "waitsFor", "p-aaaaaaaa").unwrap_err();
    assert_eq!(refusal.code, code::NOT_PROPOSED);
    assert_eq!(refusal.carries["relation"], json!("waitsFor"));
    assert_eq!(refusal.carries["target"], json!("p-aaaaaaaa"));
}

#[test]
fn a_goal_fact_must_point_at_a_goal_item_and_a_strategic_theme_must_be_on_the_list() {
    let view = items(&["p-aaaaaaaa"]);
    let not_goal = check_goal_target(&view, "p-aaaaaaaa").unwrap_err();
    assert_eq!(not_goal.code, code::NOT_A_GOAL);
    assert_eq!(
        check_goal_target(&view, "p-gone").unwrap_err().code,
        code::UNKNOWN_ITEM
    );
    check_is_goal("g", "goal").unwrap();
    assert_eq!(
        check_is_goal("g", "bug").unwrap_err().code,
        code::NOT_A_GOAL
    );
    let known = vec!["GA".to_string(), "GB".to_string()];
    check_strategic_theme("GB", &known).unwrap();
    let unknown = check_strategic_theme("GZ", &known).unwrap_err();
    assert_eq!(unknown.code, code::STRATEGIC_THEME_UNKNOWN);
    assert_eq!(unknown.carries["strategicTheme"], json!("GZ"));
}
