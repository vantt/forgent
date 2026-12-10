//! Layer b and c: write-time check, default by position, tombstoned ids.

use std::collections::BTreeMap;

use fgos_work_item::model::refusal::code;
use fgos_work_item::DomainSpec;

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn spec() -> DomainSpec {
    DomainSpec {
        work_types: vec!["feature".into(), "design".into()],
        layer_b: map(&[
            ("in-flight", "todo"),
            ("todo", "todo"),
            ("parked", "backlog"),
            ("delivered", "delivered"),
        ]),
        layer_c: BTreeMap::from([(
            "feature".to_string(),
            map(&[
                ("build-queued", "in-flight"),
                ("build-ready", "todo"),
                ("shelved", "parked"),
            ]),
        )]),
        default_c: BTreeMap::from([("feature".to_string(), map(&[("todo", "build-ready")]))]),
        ..DomainSpec::default()
    }
}

#[test]
fn a_chosen_c_must_map_through_b_to_the_current_status() {
    let s = spec();
    s.check_layer_c("feature", "build-queued", "todo").unwrap();
    s.check_layer_c("feature", "shelved", "backlog").unwrap();
    let refusal = s.check_layer_c("feature", "shelved", "todo").unwrap_err();
    assert_eq!(refusal.code, code::UNKNOWN_LAYER_C);
    assert_eq!(refusal.carries["statusC"], "shelved");
    assert_eq!(refusal.carries["status"], "todo");
    let refusal = s
        .check_layer_c("feature", "undeclared", "todo")
        .unwrap_err();
    assert_eq!(refusal.carries["workType"], "feature");
}

#[test]
fn a_work_type_with_no_layer_c_uses_its_b_names() {
    let s = spec();
    s.check_layer_c("design", "in-flight", "todo").unwrap();
    assert!(s.check_layer_c("design", "in-flight", "delivered").is_err());
    assert!(s.check_layer_c("design", "build-queued", "todo").is_err());
}

#[test]
fn a_domain_with_no_layer_b_uses_the_layer_a_names() {
    let s = DomainSpec::default();
    s.check_layer_c("feature", "awaiting-human", "awaiting-human")
        .unwrap();
    assert!(s
        .check_layer_c("feature", "awaiting-human", "todo")
        .is_err());
    assert!(s.check_layer_c("feature", "doing-ish", "todo").is_err());
    assert_eq!(s.default_layer_c("feature", "paused"), "paused");
}

#[test]
fn the_default_c_follows_the_registry_then_the_first_mapping_name_then_b() {
    let s = spec();
    assert_eq!(
        s.default_layer_c("feature", "todo"),
        "build-ready",
        "registry default for the position"
    );
    assert_eq!(
        s.default_layer_c("feature", "backlog"),
        "shelved",
        "first c that maps to the status"
    );
    assert_eq!(
        s.default_layer_c("design", "backlog"),
        "parked",
        "no c list: the b name"
    );
    assert_eq!(
        s.default_layer_c("design", "wontfix"),
        "wontfix",
        "no b maps: the status name"
    );
}

#[test]
fn a_tombstoned_id_still_displays_and_is_flagged_when_the_mapping_drifted() {
    let s = spec();
    let ok = s.display_layer_c("feature", "build-queued", "todo");
    assert_eq!((ok.status_c.as_str(), ok.drifted), ("build-queued", false));
    let moved = s.display_layer_c("feature", "shelved", "todo");
    assert_eq!((moved.status_c.as_str(), moved.drifted), ("shelved", true));
    let gone = s.display_layer_c("feature", "retired-name", "todo");
    assert_eq!(
        (gone.status_c.as_str(), gone.drifted),
        ("retired-name", true)
    );
}
