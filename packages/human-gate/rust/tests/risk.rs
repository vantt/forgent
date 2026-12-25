//! Risk from facts: paths matched against `riskPaths.classes`, high over medium over low; the bundled standard
//! classes; and this repository's own classes, which carry the former Iron Law module list as a high class.

use fgos_human_gate::frame::RiskClass;
use fgos_human_gate::risk::{classes_from_config, risk_of, PathClass};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn paths(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

// `migrations` keeps the retired `ironLaw` field: a class from an older config still reads.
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
fn the_highest_class_that_matches_wins_and_each_match_names_its_class() {
    let classes = table();
    assert_eq!(classes.len(), 2, "a class set to null is switched off");
    let rows: &[(&[&str], RiskClass, usize)] = &[
        (&["docs/a.md"], RiskClass::Low, 0),
        (&[".github/workflows/ci.yml"], RiskClass::Medium, 1),
        (
            &["db/migrations/001.sql", ".github/workflows/ci.yml"],
            RiskClass::High,
            2,
        ),
        (&["schema.sql"], RiskClass::High, 1),
    ];
    for (list, class, matched) in rows {
        let risk = risk_of(&paths(list), &classes);
        assert_eq!(
            (risk.risk_class, risk.matched.len()),
            (*class, *matched),
            "{list:?}"
        );
    }
    let risk = risk_of(
        &paths(&["schema.sql", ".github/workflows/ci.yml"]),
        &classes,
    );
    let named: Vec<(&str, &str)> = risk
        .matched
        .iter()
        .map(|m| (m.class.as_str(), m.path.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("migrations", "schema.sql"),
            ("ci", ".github/workflows/ci.yml")
        ]
    );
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
            (risk.risk_class, risk.matched.len()),
            (RiskClass::Low, 0),
            "{config}"
        );
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// This repository's effective config with no machine-wide file: the bundled standard under its committed
/// `.fgos/config.yaml`. The files are read from the Git index into a project of the test's own, because a linked
/// worktree made by fgOS carries no `.fgos` and a checkout that does may hold local state beside them.
pub(super) fn repo_classes() -> Vec<PathClass> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let base = fgos_process::test_support::temp_dir().join(format!(
        "fgos-human-gate-config-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let (project, home) = (base.join("project"), base.join("home"));
    std::fs::create_dir_all(project.join(".fgos")).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    for name in [".fgos/config.yaml", ".fgos/config.json"] {
        let committed = Command::new("git")
            .arg("-C")
            .arg(repo_root())
            .args(["show", &format!(":{name}")])
            .output()
            .expect("git runs");
        assert!(
            committed.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&committed.stderr)
        );
        std::fs::write(project.join(name), committed.stdout).unwrap();
    }
    let home_text = home.display().to_string();
    let snapshot = fgos_config::machine::project_snapshot(&project, |name| {
        (name == fgos_config::machine::HOME_VAR).then(|| home_text.clone())
    })
    .expect("the repository's config reads");
    std::fs::remove_dir_all(&base).unwrap();
    classes_from_config(&snapshot.value)
}

#[test]
fn the_bundled_standard_classes_make_migrations_ci_and_secrets_high() {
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
fn every_former_module_rules_path_stays_high_in_its_class_under_this_repositorys_config() {
    let classes = repo_classes();
    // The rows of `MODULE_RULES` (retired `src/evolve/iron-law.mjs`), each at the Rust file that does its job now:
    // the runner, the CLI entry, the Work store, the status and step machines, classify, the domain registry and
    // bin discovery.
    let former = [
        "packages/execution/rust/src/bind.rs",
        "packages/execution/engine/src/unit_run/mod.rs",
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
        assert_eq!(risk.risk_class, RiskClass::High, "{path}");
        assert!(
            risk.matched.iter().any(|m| m.class == "iron-law"),
            "{path}: {:?}",
            risk.matched
        );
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
        let risk = risk_of(&paths(&[path]), &classes);
        assert!(
            risk.matched.iter().all(|m| m.class != "iron-law"),
            "{path}: {:?}",
            risk.matched
        );
    }
}
