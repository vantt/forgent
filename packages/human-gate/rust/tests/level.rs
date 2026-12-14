//! The gate-bypass level reader and its `gate.level.show` provider.

use fgos_git::invocation_root::RepoFacts;
use fgos_host_runtime::contracts::{
    ContractRef, HostInvocation, OperationId, OperationRequest, ProviderOutcome,
};
use fgos_host_runtime::invocation_service::{InvocationControl, NoopEventSink, OperationProvider};
use fgos_host_runtime::CATALOG;
use fgos_human_gate::level::{
    level_for_directory, level_with, LevelShowOutcome, LevelShowProvider, LevelShowRequest, LEVELS,
    LEVEL_SHOW_DESCRIPTOR,
};
use std::path::Path;

#[test]
fn test_descriptor_matches_catalog() {
    let catalog_entry = CATALOG
        .iter()
        .find(|op| op.operation_id.as_str() == "gate.level.show")
        .expect("catalog must contain gate.level.show");
    assert_eq!(
        LEVEL_SHOW_DESCRIPTOR.operation_id,
        catalog_entry.operation_id
    );
    assert_eq!(
        LEVEL_SHOW_DESCRIPTOR.request_contract,
        catalog_entry.request_contract
    );
    assert_eq!(
        LEVEL_SHOW_DESCRIPTOR.outcome_contract,
        catalog_entry.outcome_contract
    );
}

/// A project at `<dir>/project` and an empty home at `<dir>/home`; `files` are written under `project/.fgos`.
fn level(tag: &str, files: &[(&str, &str)], home: bool) -> String {
    let dir = std::env::temp_dir().join(format!(
        "fgos-human-gate-level-{tag}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("project");
    std::fs::create_dir_all(root.join(".fgos")).unwrap();
    std::fs::create_dir_all(dir.join("home")).unwrap();
    for (name, text) in files {
        std::fs::write(root.join(".fgos").join(name), text).unwrap();
    }
    let home_dir = dir.join("home").to_string_lossy().into_owned();
    let got = level_with(&root, |k| {
        (home && k == fgos_config::machine::HOME_VAR).then(|| home_dir.clone())
    });
    let _ = std::fs::remove_dir_all(&dir);
    got
}

#[test]
fn test_level_fails_closed() {
    assert_eq!(level("none", &[], true), "off");
    assert_eq!(
        level(
            "set",
            &[("config.yaml", "gateBypass:\n  level: standard\n")],
            true
        ),
        "standard"
    );
    // A refused config is `off`, and a legacy file does not override the refusal.
    let legacy = ("gate-bypass.json", r#"{"level":"light"}"#);
    assert_eq!(
        level(
            "bogus",
            &[("config.yaml", "gateBypass:\n  level: bogus\n"), legacy],
            true
        ),
        "off"
    );
    assert_eq!(
        level(
            "broken",
            &[("config.yaml", "gateBypass: [unclosed\n"), legacy],
            true
        ),
        "off"
    );
    assert_eq!(
        level(
            "nohome",
            &[("config.yaml", "gateBypass:\n  level: heavy\n")],
            false
        ),
        "off"
    );
}

/// The standalone `.fgos/gate-bypass.json` of the old shape is not read: with no config setting the level, the
/// bundled standard's level applies.
#[test]
fn test_a_legacy_gate_bypass_file_is_ignored() {
    let legacy = ("gate-bypass.json", r#"{"level":"light"}"#);
    assert_eq!(level("legacy", &[legacy], true), "off");
}

#[test]
fn test_level_is_read_from_the_project_a_subdirectory_belongs_to() {
    let dir =
        std::env::temp_dir().join(format!("fgos-human-gate-level-sub-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (project, deeper) = (dir.join("project"), dir.join("project").join("a").join("b"));
    std::fs::create_dir_all(project.join(".fgos")).unwrap();
    std::fs::create_dir_all(&deeper).unwrap();
    std::fs::write(
        project.join(".fgos").join("config.yaml"),
        "gateBypass:\n  level: standard\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let home_text = dir.join("home").to_string_lossy().into_owned();
    let lookup = |k: &str| (k == fgos_config::machine::HOME_VAR).then(|| home_text.clone());
    let top = std::fs::canonicalize(&project).unwrap();
    let repository = |_: &Path| {
        Ok(RepoFacts::Repository {
            work_tree: Some(top.clone()),
            trusted_main: Some(top.clone()),
        })
    };
    assert_eq!(
        level_for_directory(&deeper, Some(&dir.join("home")), &repository, lookup),
        "standard"
    );
    // Below the Git top level of a nested repository the project above is not reached.
    let nested = deeper.clone();
    let nested_top = std::fs::canonicalize(&deeper).unwrap();
    let nested_repository = |_: &Path| {
        Ok(RepoFacts::Repository {
            work_tree: Some(nested_top.clone()),
            trusted_main: Some(nested_top.clone()),
        })
    };
    assert_eq!(
        level_for_directory(&nested, Some(&dir.join("home")), &nested_repository, lookup),
        "off"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn test_provider_invoke_completed() {
    let provider = LevelShowProvider::new();
    let invocation = HostInvocation::new("cli");
    let request = OperationRequest::new(
        OperationId::from_static("gate.level.show"),
        ContractRef::from_static("gate.level.show.request", "1.0.0"),
        Box::new(LevelShowRequest::default()),
    );
    let control = InvocationControl::new(None, None, Vec::new());
    let outcome = provider
        .invoke(&invocation, request, control, &NoopEventSink)
        .await
        .expect("provider invoke must succeed");

    match outcome {
        ProviderOutcome::Completed {
            contract, output, ..
        } => {
            assert_eq!(contract.id(), "gate.level.show.outcome");
            assert_eq!(contract.version(), "1.0.0");
            let info = output
                .downcast_ref::<LevelShowOutcome>()
                .expect("output must be LevelShowOutcome");
            assert!(LEVELS.contains(&info.level.as_str()));
        }
        _ => panic!("expected completed outcome"),
    }
}
