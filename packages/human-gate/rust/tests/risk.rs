//! Risk from facts: paths matched against `riskPaths.classes`, high over medium over low, with the Iron Law flag; the
//! bundled standard classes; and this repository's own classes, which carry the Iron Law module list.

use fgos_human_gate::frame::RiskClass;
use fgos_human_gate::risk::{classes_from_config, iron_law, risk_of, IronLaw, PathClass};
use serde_json::json;
use std::path::{Path, PathBuf};

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn table() -> Vec<PathClass> {
    classes_from_config(&json!({
        "riskPaths": { "classes": {
            "migrations": { "risk": "high", "ironLaw": true, "patterns": ["**/migrations/**", "**/*.sql"] },
            "ci": { "risk": "medium", "patterns": [".github/workflows/**"] },
            "off": null
        } }
    }))
}

#[test]
fn the_highest_class_that_matches_wins_and_its_iron_law_flag_carries() {
    let classes = table();
    assert_eq!(classes.len(), 2, "a class set to null is switched off");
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
    let risk = risk_of(
        &paths(&["schema.sql", ".github/workflows/ci.yml"]),
        &classes,
    );
    let named: Vec<(&str, bool)> = risk
        .matched
        .iter()
        .map(|m| (m.class.as_str(), m.iron_law))
        .collect();
    assert_eq!(named, [("migrations", true), ("ci", false)]);
}

#[test]
fn the_iron_law_stops_a_change_to_an_iron_law_class_until_acknowledged_or_the_level_is_warn() {
    // Owns: the Iron Law verdict and its wording. No other test proves the level and the caller's word natively; the
    // flag test above proves only which paths trip it.
    let classes = table();
    let tripped = risk_of(
        &paths(&["schema.sql", "db/migrations/1.sql", "docs/a.md"]),
        &classes,
    );
    let rows = [
        (None, false, IronLaw::Refused),
        (Some("ask"), false, IronLaw::Refused),
        (Some("off"), false, IronLaw::Refused),
        (Some("warn"), false, IronLaw::Warned),
        (None, true, IronLaw::Acknowledged),
        (Some("warn"), true, IronLaw::Acknowledged),
    ];
    for (level, acknowledged, verdict) in rows {
        assert_eq!(
            iron_law(&tripped, level, acknowledged),
            verdict,
            "{level:?} {acknowledged}"
        );
    }
    assert_eq!(
        tripped.iron_law_matches(),
        "Matched classes: [migrations]; matched paths: [schema.sql, db/migrations/1.sql]."
    );
    // A class without the flag never trips it, whatever its risk.
    let clear = risk_of(&paths(&[".github/workflows/ci.yml"]), &classes);
    assert_eq!(iron_law(&clear, None, false), IronLaw::Clear);
}

#[test]
fn an_absent_or_malformed_table_makes_every_path_low() {
    for config in [
        json!({}),
        json!({ "riskPaths": { "classes": "nope" } }),
        json!({ "riskPaths": { "classes": [{ "risk": "high", "patterns": ["**"] }] } }),
        json!({ "riskPaths": { "classes": { "bad": { "risk": "extreme", "patterns": ["**"] } } } }),
    ] {
        let risk = risk_of(
            &paths(&["db/migrations/001.sql"]),
            &classes_from_config(&config),
        );
        assert_eq!(
            (risk.risk_class, risk.iron_law, risk.matched.len()),
            (RiskClass::Low, false, 0),
            "{config}"
        );
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// This repository's effective config with no machine-wide file: the bundled standard under its own
/// `.fgos/config.yaml`.
fn repo_classes() -> Vec<PathClass> {
    let home = std::env::temp_dir().join(format!("fgos-human-gate-risk-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let home_text = home.display().to_string();
    let snapshot = fgos_config::machine::project_snapshot(&repo_root(), |name| {
        (name == fgos_config::machine::HOME_VAR).then(|| home_text.clone())
    })
    .expect("the repository's config reads");
    let _ = std::fs::remove_dir(&home);
    classes_from_config(&snapshot.value)
}

#[test]
fn the_bundled_standard_classes_make_migrations_ci_and_secrets_high_without_the_iron_law() {
    let classes = repo_classes();
    let dotenv = format!(".{}", "env");
    let local_dotenv = format!("app/.{}.local", "env");
    for path in [
        "db/migrations/001_init.rb",
        "schema.sql",
        ".github/workflows/ci.yml",
        dotenv.as_str(),
        local_dotenv.as_str(),
        "config/client_secret.json",
        "tls/server.pem",
        "tls/server.key",
    ] {
        let risk = risk_of(&paths(&[path]), &classes);
        assert_eq!(risk.risk_class, RiskClass::High, "{path}");
        assert!(!risk.iron_law, "{path}");
        assert!(
            risk.matched
                .iter()
                .any(|m| ["migrations", "ci", "secrets"].contains(&m.class.as_str())),
            "{path}: {:?}",
            risk.matched
        );
    }
    for path in ["package-lock.json", "Cargo.lock", "docs/readme.md"] {
        assert_eq!(
            risk_of(&paths(&[path]), &classes).risk_class,
            RiskClass::Low,
            "{path}"
        );
    }
}

#[test]
fn every_former_iron_law_module_path_still_trips_the_iron_law_under_this_repositorys_config() {
    let classes = repo_classes();
    // The rows of `MODULE_RULES` (retired `src/evolve/iron-law.mjs`), each at the Rust file that does its job now:
    // the runner, the CLI entry, the Work store, the status and step machines, classify, the domain registry and
    // bin discovery.
    let former = [
        "packages/execution/rust/src/bind.rs",
        "packages/execution/engine/src/unit_run/mod.rs",
        "bin/fgos.mjs",
        "apps/fgos/src/main.rs",
        "apps/fgos/src/wiring/backlog_door.rs",
        "packages/work-item/rust/src/model/transition.rs",
        "packages/workflow/rust/src/propose/classify.rs",
        "packages/work-item/rust/src/model/stage.rs",
        "packages/workflow/rust/src/definition/catalog.rs",
        "packages/distribution/rust/src/bin_cache.rs",
    ];
    for path in former {
        let risk = risk_of(&paths(&[path]), &classes);
        assert!(risk.iron_law, "{path}: {:?}", risk.matched);
        assert_eq!(risk.risk_class, RiskClass::High, "{path}");
    }
    for (path, class) in [
        ("packages/git/rust/src/lib.rs", "cores"),
        ("packages/holder-lock/rust/src/lib.rs", "cores"),
        ("packages/event-store/rust/src/lib.rs", "cores"),
        ("packages/human-gate/rust/src/decide.rs", "human-gate"),
        ("packages/questions/contracts/refusals.v1.json", "contracts"),
        ("core/config-schema/riskPaths.schema.yaml", "config-schema"),
    ] {
        let risk = risk_of(&paths(&[path]), &classes);
        assert_eq!(risk.risk_class, RiskClass::High, "{path}");
        assert!(!risk.iron_law, "{path} is high without the Iron Law");
        assert!(
            risk.matched.iter().any(|m| m.class == class),
            "{path}: {:?}",
            risk.matched
        );
    }
    for path in [
        "packages/execution/contracts/bind.v1.json",
        "apps/fgos/src/routing.rs",
        "docs/platform/runner/spec.md",
    ] {
        assert!(!risk_of(&paths(&[path]), &classes).iron_law, "{path}");
    }
}
