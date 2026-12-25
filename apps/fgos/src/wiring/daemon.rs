//! `fgos daemon start|stop|restart|status|uninstall`, the owner's verbs over `fgosd`, and the two detached
//! processes the install door starts (`fgos internal daemon-move` and `daemon-replace`). The work is
//! `fgos_distribution`'s; this module builds its real environment and words the answers.

use crate::routing::Call;
use fgos_distribution::daemon_control::Look;
use fgos_distribution::daemon_install::{InstallEnv, Release};
use fgos_fgosd::files::Wish;
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome,
    OperationId, OperationProvider, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome,
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

pub const SUBCOMMANDS: &[&str] = &["start", "stop", "restart", "status", "uninstall"];
pub const STATUS_OPERATION_ID: &str = "daemon.status";
pub const RUN_OPERATION_ID: &str = "daemon.run";

const fn descriptor(
    id: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(id),
        operation_id: OperationId::from_static(id),
        component_class: Cow::Borrowed("fgosd"),
        mechanism: Cow::Borrowed("builtin"),
        lifecycle: ProviderLifecycle::Singleton,
        request_contract: ContractRef::from_static(request, "1.0.0"),
        outcome_contract: ContractRef::from_static(outcome, "1.0.0"),
        allowed_hosts: &["cli"],
        allowed_modes: &["sync"],
        capabilities: &[],
        replacement: None,
        concurrency: None,
        health: None,
    }
}

pub const STATUS_DESCRIPTOR: ProviderDescriptor = descriptor(
    STATUS_OPERATION_ID,
    "daemon.status.request",
    "daemon.status.outcome",
);
pub const RUN_DESCRIPTOR: ProviderDescriptor =
    descriptor(RUN_OPERATION_ID, "daemon.run.request", "daemon.run.outcome");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Start,
    Stop,
    Restart,
    Status,
    Uninstall,
}

impl Verb {
    pub fn operation_id(self) -> &'static str {
        match self {
            Self::Status => STATUS_OPERATION_ID,
            _ => RUN_OPERATION_ID,
        }
    }
}

/// One `fgos daemon` invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaemonRequest {
    pub verb: Verb,
}

pub fn project_request(args: &[OsString]) -> Result<DaemonRequest, CategorisedRefusal> {
    let verb = match Call::new(args).sub_word() {
        Some("start") => Verb::Start,
        Some("stop") => Verb::Stop,
        Some("restart") => Verb::Restart,
        Some("status") => Verb::Status,
        Some("uninstall") => Verb::Uninstall,
        other => {
            return Err(CategorisedRefusal::new(
                "validation",
                format!(
                    "unknown daemon subcommand \"{}\". Available: {}",
                    other.unwrap_or_default(),
                    SUBCOMMANDS.join(", ")
                ),
            ))
        }
    };
    Ok(DaemonRequest { verb })
}

/// The real machine's install door. Its detached processes are this binary's `internal` routes. `None` when no
/// home directory is known.
pub fn install_env() -> Option<InstallEnv<'static>> {
    let me = std::env::current_exe().ok()?.into_os_string();
    let internal = |words: &[&str]| {
        let mut argv = vec![me.clone(), "internal".into()];
        argv.extend(words.iter().map(OsString::from));
        argv
    };
    InstallEnv::system(
        &crate::wiring::scheduler::jobs_enabled,
        internal(&["daemon-replace"]),
        internal(&["daemon-move", "--dir"]),
    )
}

/// `daemon-move --dir <project>` and `daemon-replace <release dir> <artifact digest>`. Nobody reads their output;
/// what they did shows in the daemon's files and in doctor.
pub fn internal(route: &str, args: &[String]) -> i32 {
    let Some(env) = install_env() else {
        eprintln!("fgos internal {route}: no home directory is known");
        return 1;
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match (route, &words[..]) {
        ("daemon-move", ["--dir", project]) => env
            .await_move(&PathBuf::from(project))
            .map(|found| format!("{found:?}")),
        ("daemon-replace", [dir, digest]) => env
            .replace(&Release {
                dir: PathBuf::from(dir),
                artifact_digest: (*digest).to_string(),
            })
            .map(|done| format!("{done:?}")),
        _ => {
            eprintln!("usage: fgos internal daemon-move --dir <project> | daemon-replace <release dir> <digest>");
            return 2;
        }
    };
    match done {
        Ok(done) => {
            println!("{done}");
            0
        }
        Err(why) => {
            eprintln!("fgos internal {route}: {why}");
            1
        }
    }
}

fn wish_word(wish: Wish) -> &'static str {
    match wish {
        Wish::Run => "run",
        Wish::Stop => "stop",
        Wish::Uninstall => "uninstall",
    }
}

/// The answer of `status`: the lock first, the files only as detail.
fn status(env: &InstallEnv) -> Value {
    let look: Look = match env.look() {
        Ok(look) => look,
        Err(reason) => return json!({ "state": "not looked at", "reason": reason }),
    };
    let state = match look.running {
        Some(true) => "running",
        Some(false) => "not running",
        None => "cannot tell",
    };
    let worker = look.status.as_ref().map(|s| {
        json!({
            "pid": s.worker.as_ref().map(|w| w.pid),
            "startedAt": s.started_at,
            "version": s.version,
            "turns": s.turns,
            "memoryBytes": s.memory_bytes,
            "memoryStartBytes": s.memory_start_bytes,
        })
    });
    let (entries, mut problems) = env.entry.projects();
    let projects: Vec<Value> = entries
        .iter()
        .map(|entry| {
            let row = look
                .status
                .as_ref()
                .and_then(|s| s.projects.get(&entry.stem));
            json!({
                "directory": entry.directory,
                "lastStartAt": row.and_then(|r| r.last_start_at.as_ref()),
                "lastEndAt": row.and_then(|r| r.last_end_at.as_ref()),
                "lastExit": row.and_then(|r| r.last_exit),
                "note": row.and_then(|r| r.note.as_ref()),
            })
        })
        .collect();
    let parts: Vec<Value> = look
        .status
        .iter()
        .flat_map(|s| &s.parts)
        .map(|(name, part)| {
            json!({
                "name": name,
                "state": part.state,
                "pid": part.process.as_ref().map(|p| p.pid),
                "restarts": part.restarts,
                "lastDeath": part.last_death,
                "lastDeathAt": part.last_death_at,
                "reason": part.reason,
            })
        })
        .collect();
    problems.extend(look.status.iter().flat_map(|s| s.problems.clone()));
    let guard = look.guard.as_ref();
    json!({
        "state": state,
        "wish": wish_word(look.wish),
        "installed": look.installed.as_ref().map(|i| json!({
            "path": look.binary,
            "digest": i.digest,
            "sourceTime": i.source_time,
            "state": if i.good { "good" } else { "trying" },
        })),
        "worker": worker,
        "restarts": guard.map(|g| g.restarts),
        "lastDeath": guard.and_then(|g| g.last_death.as_ref()),
        "lastDeathAt": guard.and_then(|g| g.last_death_at.as_ref()),
        "parts": parts,
        "projects": projects,
        "problems": problems.iter().map(|p| json!({ "file": p.file, "reason": p.reason })).collect::<Vec<_>>(),
    })
}

fn uninstall(env: &InstallEnv) -> Result<Value, String> {
    let done = env.uninstall()?;
    Ok(json!({
        "removed": done.removed,
        "skipped": done.skipped,
        "projects": done.projects,
        "notes": done.lines(),
    }))
}

fn answer(verb: Verb) -> Result<Value, CategorisedRefusal> {
    let env = install_env()
        .ok_or_else(|| CategorisedRefusal::new("precondition", "no home directory is known"))?;
    let done = match verb {
        Verb::Status => Ok(status(&env)),
        Verb::Uninstall => uninstall(&env),
        Verb::Start => env.start_daemon().map(|()| json!({ "state": "running" })),
        Verb::Stop => env
            .stop_daemon()
            .map(|()| json!({ "state": "not running" })),
        Verb::Restart => env.restart_daemon().map(|()| json!({ "state": "running" })),
    };
    done.map_err(|why| CategorisedRefusal::new("precondition", why))
}

/// The provider behind `daemon.status` and `daemon.run`.
pub struct DaemonProvider {
    descriptor: ProviderDescriptor,
}

impl DaemonProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for DaemonProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{}.invoked", self.descriptor.operation_id));
            let request = request
                .input
                .downcast_ref::<DaemonRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not DaemonRequest".into())
                })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match answer(request.verb) {
                Ok(value) => ProviderOutcome::completed(contract, Box::new(JsonOutcome(value))),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}
