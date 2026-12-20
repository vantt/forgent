use std::collections::BTreeMap;

use fgos_work_item::query::suggest;

use crate::query::support::{depends, item, view};

fn texts(rows: &[(&str, &str)]) -> BTreeMap<String, String> {
    rows.iter()
        .map(|(id, t)| (id.to_string(), t.to_string()))
        .collect()
}

#[test]
fn a_bare_mention_is_related_and_a_directed_phrase_is_a_blocking_candidate() {
    let v = view(vec![
        item("p-aaaa", "todo"),
        item("p-bbbb", "todo"),
        item("p-cccc", "todo"),
        item("p-dddd", "todo"),
    ]);
    let t = texts(&[
        ("p-aaaa", "Looks like p-bbbb in spirit."),
        (
            "p-cccc",
            "This waits for the row p-aaaa, then ships. Also replaces p-dddd.",
        ),
    ]);
    let got: Vec<_> = suggest(&v, &t, None)
        .into_iter()
        .map(|s| (s.from, s.to, s.relation, s.blocking, s.signal))
        .collect();
    assert_eq!(
        got,
        vec![
            (
                "p-aaaa".into(),
                "p-bbbb".into(),
                Some("related"),
                false,
                "named-id"
            ),
            (
                "p-cccc".into(),
                "p-aaaa".into(),
                Some("dependsOn"),
                true,
                "directed-phrase"
            ),
            (
                "p-cccc".into(),
                "p-dddd".into(),
                Some("supersedes"),
                false,
                "directed-phrase"
            ),
        ]
    );
}

#[test]
fn held_proposed_and_resolved_pairs_and_self_mentions_are_left_out() {
    let mut linked = item("p-aaaa", "todo");
    linked.links.related = vec!["p-bbbb".into()];
    let mut asked = item("p-cccc", "todo");
    asked
        .links
        .proposed
        .push(fgos_work_item::model::event::ProposedEdge {
            relation: "dependsOn".into(),
            to: "p-aaaa".into(),
            evidence: "x".into(),
            pair_digest: "d".into(),
        });
    let v = view(vec![
        linked,
        item("p-bbbb", "todo"),
        asked,
        item("p-done", "done"),
    ]);
    let t = texts(&[
        ("p-aaaa", "p-bbbb p-aaaa p-done"),
        ("p-bbbb", "see p-aaaa"),
        ("p-cccc", "after p-aaaa"),
    ]);
    assert!(suggest(&v, &t, None).is_empty());
}

#[test]
fn asking_about_one_row_keeps_its_edges_and_adds_unordered_sibling_hints() {
    let mut a = item("p-aaaa", "todo");
    a.links.parent = Some("p-top".into());
    let mut b = item("p-bbbb", "todo");
    b.links.parent = Some("p-top".into());
    let mut c = depends(item("p-cccc", "todo"), &["p-aaaa"]);
    c.links.parent = Some("p-top".into());
    let v = view(vec![item("p-top", "todo"), a, b, c, item("p-zzzz", "todo")]);
    let t = texts(&[("p-zzzz", "after p-bbbb"), ("p-aaaa", "unrelated")]);
    let got: Vec<_> = suggest(&v, &t, Some("p-aaaa"))
        .into_iter()
        .map(|s| (s.to, s.relation, s.signal))
        .collect();
    assert_eq!(
        got,
        vec![("p-bbbb".to_string(), None, "siblings-unordered")]
    );
}
