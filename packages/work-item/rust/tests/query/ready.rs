use fgos_work_item::query::{ready, what_if};

use crate::query::support::{depends, item, view};

const NOW: &str = "2026-12-10T00:00:00Z";

#[test]
fn ready_keeps_only_todo_items_whose_dependencies_are_done_or_delivered() {
    let v = view(vec![
        item("a", "done"),
        item("b", "delivered"),
        item("w", "wontfix"),
        depends(item("c", "todo"), &["a", "b"]),
        depends(item("d", "todo"), &["a", "x"]),
        depends(item("e", "todo"), &["w"]),
        depends(item("f", "todo"), &["c"]),
        item("g", "blocked"),
    ]);
    assert_eq!(ready(&v, NOW), vec!["c"]);
}

#[test]
fn ready_answers_membership_in_id_order_and_leaves_the_order_of_work_to_the_value_lens() {
    // The `created` sort was retired with the one value order: `value_order.rs` owns the order of what is ready.
    let mut late = item("a", "todo");
    late.created = "2026-12-05".into();
    let v = view(vec![late, item("c", "todo"), item("b", "todo")]);
    assert_eq!(ready(&v, NOW), vec!["a", "b", "c"]);
}

#[test]
fn ready_waits_for_not_before_and_stops_at_the_ceiling() {
    let mut later = item("later", "todo");
    later.not_before = Some("2026-12-11".into());
    let mut today = item("today", "todo");
    today.not_before = Some("2026-12-10".into());
    let mut over = item("over", "todo");
    over.stage = Some("execute".into());
    over.ceiling = Some("plan".into());
    let mut at = item("at", "todo");
    at.stage = Some("plan".into());
    at.ceiling = Some("plan".into());
    let mut held = item("held", "todo");
    held.stage = Some("plan".into());
    held.ceiling = Some("exploring".into());
    let v = view(vec![later, today, over, at, held]);
    assert_eq!(ready(&v, NOW), vec!["at", "today"]);
}

#[test]
fn what_if_lists_only_items_that_the_done_item_newly_frees() {
    let v = view(vec![
        item("a", "todo"),
        item("b", "todo"),
        depends(item("c", "todo"), &["a"]),
        depends(item("d", "todo"), &["a", "b"]),
        depends(item("e", "backlog"), &["a"]),
        item("free", "todo"),
    ]);
    assert_eq!(what_if(&v, NOW, "a"), vec!["c"]);
    assert!(what_if(&v, NOW, "missing").is_empty());
}

#[test]
fn what_if_on_an_item_that_is_already_done_frees_nothing() {
    let v = view(vec![
        item("a", "done"),
        depends(item("b", "todo"), &["a"]),
        depends(item("c", "todo"), &["b"]),
    ]);
    assert!(what_if(&v, NOW, "a").is_empty());
}

#[test]
fn ready_ignores_the_ceiling_when_the_stage_is_outside_the_root_stage_list() {
    let mut odd = item("odd", "todo");
    odd.stage = Some("not-a-root-stage".into());
    odd.ceiling = Some("plan".into());
    let mut unstaged = item("unstaged", "todo");
    unstaged.ceiling = Some("plan".into());
    let v = view(vec![odd, unstaged]);
    assert_eq!(ready(&v, NOW), vec!["odd", "unstaged"]);
}

#[test]
fn ready_compares_a_full_not_before_timestamp_against_now() {
    let mut past = item("past", "todo");
    past.not_before = Some("2026-12-09T23:59:59Z".into());
    let mut exact = item("exact", "todo");
    exact.not_before = Some(NOW.into());
    let mut future = item("future", "todo");
    future.not_before = Some("2026-12-10T00:00:01Z".into());
    let v = view(vec![past, exact, future]);
    assert_eq!(ready(&v, NOW), vec!["exact", "past"]);
}

#[test]
fn ready_honours_a_held_waits_for_and_ignores_a_proposed_edge() {
    use fgos_work_item::model::event::ProposedEdge;
    let mut waits = item("w", "todo");
    waits.links.waits_for = vec!["open".into()];
    let mut proposes = item("p", "todo");
    proposes.links.proposed.push(ProposedEdge {
        relation: "dependsOn".into(),
        to: "open".into(),
        evidence: "names open".into(),
        pair_digest: "d".into(),
    });
    let mut related = item("r", "todo");
    related.links.related = vec!["open".into()];
    let v = view(vec![item("open", "todo"), waits, proposes, related]);
    assert_eq!(ready(&v, NOW), vec!["open", "p", "r"]);
    assert_eq!(what_if(&v, NOW, "open"), vec!["w"]);
}
