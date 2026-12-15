use fgos_work_item::query::order;

use crate::query::support::{depends, item, view};

#[test]
fn order_layers_open_items_and_ignores_resolved_ones() {
    let v = view(vec![
        item("done", "done"),
        depends(item("a", "todo"), &["done"]),
        depends(item("b", "todo"), &["a"]),
        depends(item("c", "todo"), &["a", "ghost"]),
    ]);
    let o = order(&v).unwrap();
    assert!(!o.cyclic);
    assert_eq!(o.layers, vec![vec!["a"], vec!["b", "c"]]);
}

#[test]
fn order_reports_a_cycle_without_layers() {
    let v = view(vec![
        depends(item("a", "todo"), &["b"]),
        depends(item("b", "todo"), &["a"]),
    ]);
    let o = order(&v).unwrap();
    assert!(o.cyclic);
    assert!(o.layers.is_empty());
}

#[test]
fn order_names_the_items_on_a_cycle_and_leaves_bystanders_out() {
    let v = view(vec![
        depends(item("c", "todo"), &["b"]),
        depends(item("b", "todo"), &["a"]),
        depends(item("a", "todo"), &["c"]),
        depends(item("tail", "todo"), &["a"]),
    ]);
    let o = order(&v).unwrap();
    assert!(o.cyclic);
    assert_eq!(o.cycle_members, vec!["a", "b", "c"]);
}
