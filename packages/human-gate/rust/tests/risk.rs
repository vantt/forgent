//! Risk from facts: paths matched against `riskPaths.classes`, high over medium over low, with the Iron Law flag.

use fgos_human_gate::frame::RiskClass;
use fgos_human_gate::risk::{classes_from_config, risk_of, PathClass};
use serde_json::json;

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn table() -> Vec<PathClass> {
    classes_from_config(&json!({
        "riskPaths": { "classes": [
            { "name": "migrations", "risk": "high", "ironLaw": true, "paths": ["**/migrations/**", "**/*.sql"] },
            { "name": "ci", "risk": "medium", "paths": [".github/workflows/**"] }
        ] }
    }))
}

#[test]
fn the_highest_class_that_matches_wins_and_its_iron_law_flag_carries() {
    let classes = table();
    assert_eq!(classes.len(), 2);
    let rows: &[(&[&str], RiskClass, bool, usize)] = &[
        (&["docs/a.md"], RiskClass::Low, false, 0),
        (&[".github/workflows/ci.yml"], RiskClass::Medium, false, 1),
        (
            &["db/migrations/001.sql", ".github/workflows/ci.yml"],
            RiskClass::High,
            true,
            2,
        ),
        (&["schema.sql"], RiskClass::High, true, 1),
    ];
    for (list, class, iron_law, matched) in rows {
        let risk = risk_of(&paths(list), &classes);
        assert_eq!(
            (risk.risk_class, risk.iron_law, risk.matched.len()),
            (*class, *iron_law, *matched),
            "{list:?}"
        );
    }
}

#[test]
fn an_absent_or_malformed_table_makes_every_path_low() {
    for config in [json!({}), json!({ "riskPaths": { "classes": "nope" } })] {
        let risk = risk_of(
            &paths(&["db/migrations/001.sql"]),
            &classes_from_config(&config),
        );
        assert_eq!(
            (risk.risk_class, risk.iron_law, risk.matched.len()),
            (RiskClass::Low, false, 0)
        );
    }
}
