use fgos_work_item::model::view::View;
use fgos_work_item::query::{goal_scope, top_unblock};

use crate::query::support::{depends, item, view};

fn chain() -> View {
    view(vec![
        item("a", "todo"),
        depends(item("b", "todo"), &["a"]),
        depends(item("c", "todo"), &["b"]),
        item("x", "todo"),
        depends(item("y", "todo"), &["x"]),
        item("fin", "done"),
    ])
}

#[test]
fn top_unblock_takes_the_largest_marginal_gain_first() {
    let picks = top_unblock(&chain(), None, 2);
    let got: Vec<_> = picks
        .iter()
        .map(|p| (p.id.as_str(), p.unblocks, p.newly_unblocks))
        .collect();
    assert_eq!(got, vec![("a", 2, 3), ("x", 1, 2)]);
}

#[test]
fn top_unblock_stops_at_k_and_when_nothing_adds_coverage() {
    assert_eq!(top_unblock(&chain(), None, 1).len(), 1);
    assert_eq!(top_unblock(&chain(), None, 50).len(), 2);
}

#[test]
fn goal_scope_is_the_goals_items_and_what_they_wait_on() {
    let mut member = depends(item("m", "todo"), &["dep"]);
    member.goal = Some("g".into());
    let v = view(vec![member, item("dep", "todo"), item("other", "todo")]);
    assert_eq!(goal_scope(&v, "g"), vec!["dep", "m"]);
    assert!(goal_scope(&v, "none").is_empty());
}

#[test]
fn top_unblock_under_a_goal_counts_only_scoped_items() {
    let mut a = item("a", "todo");
    a.goal = Some("g".into());
    let v = view(vec![
        a,
        depends(item("b", "todo"), &["a"]),
        item("z", "todo"),
    ]);
    let picks = top_unblock(&v, Some("g"), 5);
    let got: Vec<_> = picks.iter().map(|p| (p.id.as_str(), p.unblocks)).collect();
    assert_eq!(got, vec![("a", 0)]);
}

#[test]
fn top_unblock_breaks_a_tie_toward_the_smaller_id() {
    let v = view(vec![
        item("p", "todo"),
        depends(item("p2", "todo"), &["p"]),
        item("m", "todo"),
        depends(item("m2", "todo"), &["m"]),
    ]);
    let picks = top_unblock(&v, None, 2);
    let got: Vec<_> = picks
        .iter()
        .map(|p| (p.id.as_str(), p.newly_unblocks))
        .collect();
    assert_eq!(got, vec![("m", 2), ("p", 2)]);
}

#[test]
fn top_unblock_terminates_on_a_cycle_and_counts_each_member_once() {
    let v = view(vec![
        depends(item("a", "todo"), &["c"]),
        depends(item("b", "todo"), &["a"]),
        depends(item("c", "todo"), &["b"]),
    ]);
    let picks = top_unblock(&v, None, 5);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].id, "a");
    assert_eq!(picks[0].unblocks, 2);
    assert_eq!(picks[0].newly_unblocks, 3);
}
