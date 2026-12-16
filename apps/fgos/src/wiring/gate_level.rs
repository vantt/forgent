//! `fgos gate-bypass show` (`gate.level.show`) and the gate-bypass level reader: the adapter that reads the level
//! the human gate door decides with. The door's crate `fgos-human-gate` owns the level names (`decide::LEVELS`)
//! and the rule that uses them; this module reads the project's effective config on disk (project, then the
//! machine's global file, then the bundled standard) and resolves which project the caller means through the Git
//! door. It fails closed: a refused config, an unknown value or no `HOME` reads as `off`.

use fgos_git::invocation_root::{
    read_repo_facts, resolve_invocation_root_with, FactsReader, RootPolicy, RootRequest,
};
use fgos_host_runtime::{
    ContractRef, EventSink, HostInvocation, InvocationControl, OperationId, OperationProvider,
    OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle, ProviderOutcome,
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub use fgos_human_gate::decide::DEFAULT_LEVEL;

/// Typed request for `gate.level.show`.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LevelShowRequest {}

/// Typed outcome for `gate.level.show`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LevelShowOutcome {
    pub level: String,
}

/// Static provider descriptor for `gate.level.show.builtin`.
pub const LEVEL_SHOW_DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed("gate.level.show.builtin"),
    operation_id: OperationId::from_static("gate.level.show"),
    component_class: Cow::Borrowed("human-gate"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("gate.level.show.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("gate.level.show.outcome", "1.0.0"),
    allowed_hosts: &["cli", "remote"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// The level of the project at `root`, read from the process environment.
pub fn read_level(root: &Path) -> String {
    level_with(root, |name| std::env::var(name).ok())
}

/// The level of the project at `root` with an injected environment `lookup`: the effective config's
/// `gateBypass.level` (the schema admits only `LEVELS`), or `off` when the config is refused or `HOME` is missing.
/// A legacy `.fgos/gate-bypass.json` is never read.
pub fn level_with(root: &Path, lookup: impl Fn(&str) -> Option<String>) -> String {
    fgos_config::machine::project_snapshot(root, lookup)
        .ok()
        .and_then(|snapshot| {
            snapshot.value["gateBypass"]["level"]
                .as_str()
                .map(str::to_string)
        })
        .unwrap_or_else(|| DEFAULT_LEVEL.to_string())
}

pub fn resolve_level_show() -> LevelShowOutcome {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let lookup = |name: &str| std::env::var(name).ok();
    let home = fgos_config::machine::home_dir(lookup);
    LevelShowOutcome {
        level: level_for_directory(&cwd, home.as_deref(), &read_repo_facts, lookup),
    }
}

/// The level of the project `cwd` acts on: the one every verb acts on, the nearest store below the Git top level,
/// never the machine's global directory under `home`. A checkout Git will not trust is refused, which reads as
/// the default level.
pub fn level_for_directory(
    cwd: &Path,
    home: Option<&Path>,
    read: FactsReader,
    lookup: impl Fn(&str) -> Option<String>,
) -> String {
    let request = RootRequest {
        cwd,
        dir: None,
        // `gate-bypass show` only reads: with no project it answers the default level and creates nothing.
        policy: RootPolicy::CallerTree,
        home,
    };
    match resolve_invocation_root_with(&request, read) {
        Ok(project) => level_with(&project.root, lookup),
        Err(_) => DEFAULT_LEVEL.to_string(),
    }
}

/// Built-in provider implementing `gate.level.show`.
#[derive(Debug, Clone)]
pub struct LevelShowProvider {
    descriptor: ProviderDescriptor,
}

impl LevelShowProvider {
    pub fn new() -> Self {
        Self {
            descriptor: LEVEL_SHOW_DESCRIPTOR,
        }
    }
}

impl Default for LevelShowProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for LevelShowProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        _request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event("gate.level.show.invoked");
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                Box::new(resolve_level_show()),
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_git::invocation_root::RepoFacts;
    use fgos_host_runtime::invocation_service::NoopEventSink;
    use fgos_host_runtime::CATALOG;
    use fgos_human_gate::decide::LEVELS;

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

    #[cfg_attr(
        windows,
        ignore = "Config is not supported on Windows yet (config-platform-unsupported), so the project config cannot be read"
    )]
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

    #[cfg_attr(
        windows,
        ignore = "Config is not supported on Windows yet (config-platform-unsupported), so the project config cannot be read"
    )]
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
}
