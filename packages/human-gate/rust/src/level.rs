//! The gate-bypass level and its read operation `gate.level.show`.
//!
//! The level is read from the effective config (project, then the machine's global file, then the bundled
//! standard). It fails closed: a refused config, an unknown value or no `HOME` reads as `off`.

use fgos_git::invocation_root::{
    read_repo_facts, resolve_invocation_root_with, FactsReader, RootPolicy, RootRequest,
};
use fgos_host_runtime::contracts::{
    ContractRef, HostInvocation, OperationId, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome,
};
use fgos_host_runtime::invocation_service::{EventSink, InvocationControl, OperationProvider};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const LEVELS: &[&str] = &["off", "light", "standard", "heavy"];
pub const DEFAULT_LEVEL: &str = "off";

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
