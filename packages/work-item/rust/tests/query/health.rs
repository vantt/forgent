use fgos_work_item::model::event::ProposedEdge;
use fgos_work_item::query::health;

use crate::query::support::{depends, item, view};

const NOW: &str = "2026-12-10T00:00:00Z";

fn proposal(relation: &str, to: &str) -> ProposedEdge {
    ProposedEdge {
        relation: relation.into(),
        to: to.into(),
        evidence: "x".into(),
        pair_digest: "old".into(),
    }
}

#[test]
fn health_counts_lonely_rows_neighbours_proposals_shortcuts_and_open_superseded_rows() {
    let mut linked = item("a", "todo");
    linked.links.related = vec!["b".into()];
    let mut proposer = item("p", "todo");
    proposer.links.proposed = vec![proposal("mergedInto", "lone"), proposal("dependsOn", "a")];
    let mut newer = item("newer", "todo");
    newer.links.supersedes = Some("old".into());
    // x -> y -> z and the shortcut x -> z.
    let mut x = depends(item("x", "todo"), &["y", "z"]);
    x.links.waits_for = vec![];
    let v = view(vec![
        linked,
        item("b", "todo"),
        item("lone", "todo"),
        item("done", "done"),
        proposer,
        newer,
        item("old", "todo"),
        x,
        depends(item("y", "backlog"), &["z"]),
        item("z", "backlog"),
    ]);
    let h = health(&v, NOW, &|_, p| p.relation == "dependsOn");
    assert_eq!(h.open_rows, 9);
    // `done` is not open; `lone`, `p` and `old`... p and lone name no held edge, `old` is named by `newer`.
    assert_eq!(h.rows_with_no_edge, 2);
    // `a` and `b` are ready and each other's open neighbour.
    assert_eq!(h.ready_with_open_neighbour, 2);
    assert_eq!(h.proposed_waiting, 2);
    assert_eq!(h.stale_proposed, 1);
    assert_eq!(h.redundant_edges, vec!["x -> z"]);
    assert_eq!(h.supersedes_open, vec!["newer", "p"]);
}

#[test]
fn health_of_a_cyclic_graph_lists_no_redundant_edge() {
    let v = view(vec![
        depends(item("a", "todo"), &["b"]),
        depends(item("b", "todo"), &["a"]),
    ]);
    assert!(health(&v, NOW, &|_, _| false).redundant_edges.is_empty());
}
