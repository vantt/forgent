//! The measure an `--all` run records and how two measures compare. The recording wiring over the event store
//! is proven in `apps/fgos/tests/authority_check.rs`.

use fgos_component_authority::check::{check_all, Measure, MemTree, Side};
use fgos_component_authority::{Component, Layering, Model};
use serde_json::{json, Value};

fn stack() -> Layering {
    serde_json::from_value(json!({
        "id": "stack", "aliases": [], "questions": [], "meaning": "m", "granularity": "g",
        "distinctFrom": "d",
        "values": [{"name": "T3", "meaning": "m"}, {"name": "T0", "meaning": "m"}],
        "rules": ["order-downward"], "source": "declared",
    }))
    .unwrap()
}

fn component(id: &str, path: &str, value: &str) -> Component {
    let row: Value = json!({
        "id": id, "canonical": id, "aliases": [], "meaning": "m", "summary": "s",
        "paths": [path], "exceptions": [], "owns": [], "mustNotOwn": [],
        "spec": "docs/spec.md", "status": "live", "stack": value,
    });
    serde_json::from_value(row).unwrap()
}

fn model() -> Model {
    Model {
        layers: serde_json::from_value(json!({
            "layerings": [stack()],
            "domains": [],
            "coverage": {"roots": ["src/"], "ignore": []},
        }))
        .unwrap(),
        components: vec![
            component("low", "src/low/", "T0"),
            component("high", "src/high/", "T3"),
        ],
        contracts: vec![],
        doors: vec![],
    }
}

fn measure_of(m: &Model, files: &[(&str, &str)]) -> Measure {
    let tree = files
        .iter()
        .fold(MemTree::new(), |tree, (path, text)| tree.with(*path, *text));
    let listed = tree.paths();
    let report = check_all(
        m,
        &Side {
            tree: &tree,
            listed: &listed,
        },
    )
    .unwrap();
    Measure::of(m, &report)
}

const HIGH: (&str, &str) = ("src/high/h.mjs", "export const h = 1;");
const UP: &str = "import { h } from '../high/h.mjs';";

#[test]
fn a_measure_counts_violations_by_rule_and_by_owning_component() {
    let m = model();
    let measure = measure_of(
        &m,
        &[
            HIGH,
            ("src/low/a.mjs", UP),
            ("src/low/b.mjs", UP),
            ("src/stray/lost.mjs", "export {};"),
        ],
    );
    assert_eq!(measure.violations, 2);
    assert_eq!(measure.by_component.get("low"), Some(&2));
    assert_eq!(measure.by_rule[0].violations, 2);
    assert_eq!(measure.by_rule[0].files, 2);
    assert_eq!(measure.unowned, 1);
    assert_eq!(measure.top_components(5), [("low", 2)]);
}

#[test]
fn a_rise_names_every_count_that_grew_and_none_that_held_or_fell() {
    let m = model();
    let before = measure_of(&m, &[HIGH, ("src/low/a.mjs", UP)]);
    let after = measure_of(&m, &[HIGH, ("src/low/a.mjs", UP), ("src/low/b.mjs", UP)]);
    let names: Vec<String> = after
        .rises_over(&before)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        names,
        [
            "violations: 1 -> 2",
            "rule stack/order-downward: 1 -> 2",
            "component low: 1 -> 2"
        ]
    );
    assert!(before.rises_over(&after).is_empty());
    assert!(after.rises_over(&after).is_empty());
}

#[test]
fn a_measure_survives_the_event_payload_round_trip() {
    let m = model();
    let measure = measure_of(&m, &[HIGH, ("src/low/a.mjs", UP)]);
    let back: Measure = serde_json::from_value(serde_json::to_value(&measure).unwrap()).unwrap();
    assert_eq!(back, measure);
}
