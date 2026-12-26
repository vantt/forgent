//! `fgos scheduler pulse` and `fgos scheduler jobs`: the composition root of the Scheduler component. It reads the
//! clock once, resolves the job table against the effective configuration, and gives the use case (`fgos-scheduler`)
//! its ports: a detached process per job, the job's own repo lock, a machine-local run record, the due sources and the
//! supervision queue as the sink of `due` events.
//!
//! The pulse runs no job's work. A job takes its own lock, `job_lock(root, name)`, as its first act, so a job still
//! running holds it and the next pulse records it skipped. Run records are machine-local files under
//! `.fgos/runtime/scheduler/`: a record per job per minute would flood a synced store, and what ran on this machine is
//! this machine's fact.
use super::supervision::open_queue;
use crate::routing::Call;
use fgos_config::provider::effective_value;
use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome,
    OperationId, OperationProvider, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome,
};
use fgos_scheduler::table::{self, Settings};
use fgos_scheduler::{
    DueEntry, DueSink, DueSources, Job, Jobs, Locks, Pulse, Raised, Run, RunLog, Runner, Secs,
};
use fgos_supervision::queue::{Queue, RaisedEvent};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const OPERATION_ID: &str = "scheduler.run";
/// The sub-commands `fgos scheduler` serves.
pub const SUBCOMMANDS: &[&str] = &["pulse", "jobs"];

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("scheduler"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("scheduler.run.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("scheduler.run.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Pulse,
    Jobs,
}

/// One `fgos scheduler` invocation, as the projector read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchedulerRequest {
    pub cwd: PathBuf,
    pub dir: Option<String>,
    pub home: Option<PathBuf>,
    pub verb: Result<Verb, String>,
}

pub fn project_request(args: &[OsString]) -> SchedulerRequest {
    let call = Call::new(args);
    let verb = match call.sub_word() {
        Some("pulse") => Ok(Verb::Pulse),
        Some("jobs") => Ok(Verb::Jobs),
        other => Err(format!(
            "scheduler takes pulse or jobs, not {}",
            other.unwrap_or("nothing")
        )),
    };
    SchedulerRequest {
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        dir: call.named_dir(),
        home: fgos_config::machine::home_dir(|key| std::env::var(key).ok()),
        verb,
    }
}

// ---- the ports ----------------------------------------------------------------------------------------------

/// The one clock read of a pulse.
struct Clock;

impl Pulse for Clock {
    fn beat(&self) -> Secs {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
}

/// The scheduler's directory: run records, job logs.
fn state_dir(root: &Path) -> PathBuf {
    root.join(".fgos").join("runtime").join("scheduler")
}

/// A job name is a lock and a file name: lowercase words joined by dashes.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The repo lock of one job (`scheduler-job:<name>`). A job takes it exclusively as its first act and keeps it
/// until it ends; the pulse only asks whether it is held.
pub fn job_lock(root: &Path, name: &str) -> Resource {
    Resource::new(
        format!("scheduler-job:{name}"),
        root.join(".fgos")
            .join("locks")
            .join(format!("scheduler-job-{name}.lock")),
    )
}

struct ConfigSettings<'a> {
    root: &'a Path,
}

impl ConfigSettings<'_> {
    fn value(&self, key: &str) -> Option<Value> {
        effective_value(self.root, key).ok().flatten()
    }
}

impl Settings for ConfigSettings<'_> {
    fn flag(&self, key: &str) -> Option<bool> {
        self.value(key)?.as_bool()
    }
    fn seconds(&self, key: &str) -> Option<u64> {
        self.value(key)?.as_u64()
    }
}

/// The built-in rows, then the project's, resolved against the effective configuration.
struct ConfigJobs<'a> {
    root: &'a Path,
}

impl Jobs for ConfigJobs<'_> {
    fn list(&self) -> Result<Vec<Job>, String> {
        let rows = |key: &str| -> Result<Vec<table::Row>, String> {
            match effective_value(self.root, key).map_err(|e| format!("{key}: {e:?}"))? {
                Some(value) => table::parse_rows(&value).map_err(|e| format!("{key}: {e}")),
                None => Ok(Vec::new()),
            }
        };
        let builtin = rows("scheduler.builtinJobs")?;
        if builtin.is_empty() {
            return Err("scheduler.builtinJobs is not set".to_owned());
        }
        let settings = ConfigSettings { root: self.root };
        table::merge(builtin, rows("scheduler.jobs")?)?
            .iter()
            .map(|row| {
                if !valid_name(&row.name) {
                    return Err(format!(
                        "job '{}': a name is lowercase letters, digits and dashes",
                        row.name
                    ));
                }
                table::resolve(row, &settings)
            })
            .collect()
    }
}

/// Whether any job of the project's table is enabled: exactly then `fgosd` lists the project (`fgos doctor`'s
/// `machine-daemon` row). A table that cannot be read turns no pulse on.
pub fn jobs_enabled(root: &Path) -> Result<bool, String> {
    Ok(ConfigJobs { root }
        .list()
        .is_ok_and(|jobs| jobs.iter().any(|job| job.enabled)))
}

/// Starts the job's argv detached with the host binary for `fgos`, output to the job's log.
struct DetachedRunner<'a> {
    root: &'a Path,
}

impl Runner for DetachedRunner<'_> {
    fn start(&self, job: &Job) -> Result<(), String> {
        let dir = state_dir(self.root);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut argv: Vec<OsString> = job.argv.iter().map(OsString::from).collect();
        if job.argv.first().map(String::as_str) == Some("fgos") {
            argv[0] = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .into_os_string();
        }
        fgos_process::spawn_detached(
            &argv,
            self.root,
            &[],
            &[],
            Some(&dir.join(format!("{}.log", job.name))),
        )
        .map(drop)
        .map_err(|e| format!("start {}: {e}", job.argv[0]))
    }
}

/// Whether the job's lock is held: a try to take it, dropped at once.
struct LockProbe<'a> {
    root: &'a Path,
}

impl Locks for LockProbe<'_> {
    fn held(&self, job: &str) -> Result<bool, String> {
        let resource = job_lock(self.root, job);
        if let Some(parent) = resource.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        match acquire(&resource, Mode::Ex, Wait::Try, 0) {
            Acquire::Acquired(_) => Ok(false),
            Acquire::Held { .. } | Acquire::Timeout { .. } => Ok(true),
            Acquire::Unavailable { reason, detail } => {
                Err(format!("{}: {detail}", reason.as_str()))
            }
        }
    }
}

/// One file per job: `last` is the last run that started (what the next due instant counts from), `latest` the
/// last record of any kind, a skipped one included.
struct RunFiles<'a> {
    root: &'a Path,
}

fn run_json(run: &Run) -> Value {
    json!({
        "job": run.job, "started": run.started, "ended": run.ended,
        "exit": run.exit, "skipped": run.skipped,
    })
}

fn run_of(value: &Value) -> Option<Run> {
    Some(Run {
        job: value.get("job")?.as_str()?.to_owned(),
        started: value.get("started")?.as_u64()?,
        ended: value.get("ended").and_then(Value::as_u64),
        exit: value
            .get("exit")
            .and_then(Value::as_i64)
            .and_then(|e| i32::try_from(e).ok()),
        skipped: value.get("skipped")?.as_bool()?,
    })
}

impl RunFiles<'_> {
    fn read(&self, job: &str) -> Option<Value> {
        serde_json::from_slice(
            &std::fs::read(state_dir(self.root).join(format!("{job}.json"))).ok()?,
        )
        .ok()
    }
}

impl RunLog for RunFiles<'_> {
    fn record(&self, run: &Run) -> Result<(), String> {
        let dir = state_dir(self.root);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let previous = self.read(&run.job);
        let last = if run.skipped {
            previous.as_ref().map_or(Value::Null, |p| p["last"].clone())
        } else {
            run_json(run)
        };
        let bytes = serde_json::to_vec(&json!({"last": last, "latest": run_json(run)}))
            .map_err(|e| e.to_string())?;
        fgos_durable_file::replace_durably(&dir, &format!("{}.json", run.job), &bytes)
            .map(drop)
            .map_err(|e| e.to_string())
    }

    fn last(&self, job: &str) -> Result<Option<Run>, String> {
        Ok(self.read(job).and_then(|v| run_of(&v["last"])))
    }
}

/// The one-off entries the project knows: timed waits, question deadlines, backlog `notBefore` instants (read by
/// the supervision host, which owns the records).
struct ProjectDueSources<'a> {
    root: &'a Path,
}

impl DueSources for ProjectDueSources<'_> {
    fn list(&self) -> Result<Vec<DueEntry>, String> {
        super::supervision::due_entries(self.root)
    }
}

/// Raises each due entry as one `due` event on the supervision queue, which keeps the owner machine where
/// host-aware claims put it. The id comes from the entry's stable id, so a repeat is a duplicate.
struct QueueSink {
    queue: Queue,
}

impl DueSink for QueueSink {
    fn raise(&self, entry: &DueEntry) -> Result<Raised, String> {
        let stable = entry.id();
        let event = RaisedEvent {
            id: fgos_supervision::queue::event_id(fgos_supervision::queue::DUE_KIND, &stable, ""),
            kind: fgos_supervision::queue::DUE_KIND.to_owned(),
            subject: entry.reference.clone(),
            ts: fgos_identity::text::iso_utc_now(),
            reason: format!("{} fell due at {}", entry.kind, entry.instant),
            next_command: String::new(),
        };
        let answered = self.queue.raise(vec![event]).map_err(|e| e.detail)?;
        Ok(match answered.first() {
            Some(fgos_supervision::queue::Raised::New) => Raised::New,
            _ => Raised::Duplicate,
        })
    }
}

// ---- the use ------------------------------------------------------------------------------------------------

fn answer(request: &SchedulerRequest) -> Result<Value, CategorisedRefusal> {
    let verb = request
        .verb
        .clone()
        .map_err(|m| CategorisedRefusal::new("validation", m))?;
    let root = resolve_invocation_root(&RootRequest {
        cwd: &request.cwd,
        dir: request.dir.as_deref(),
        policy: RootPolicy::CallerTree,
        home: request.home.as_deref(),
    })
    .map_err(|r| CategorisedRefusal::new("validation", r.message))?
    .root;
    let jobs = ConfigJobs { root: &root };
    let runner = DetachedRunner { root: &root };
    let locks = LockProbe { root: &root };
    let log = RunFiles { root: &root };
    let sources = ProjectDueSources { root: &root };
    let failed = |m: String| CategorisedRefusal::new("precondition", m);
    match verb {
        Verb::Jobs => {
            // `jobs` raises nothing, so its sink is never reached.
            let sink = Unreachable;
            let ports = ports(&jobs, &runner, &locks, &log, &sources, &sink);
            let listed = fgos_scheduler::jobs(&ports, Clock.beat()).map_err(failed)?;
            let rows: Vec<Value> = listed
                .iter()
                .map(|j| {
                    json!({
                        "name": j.name, "enabled": j.enabled, "intervalSec": j.interval_sec,
                        "last": j.last.as_ref().map(run_json), "nextDue": j.next_due,
                    })
                })
                .collect();
            Ok(json!({ "jobs": rows }))
        }
        Verb::Pulse => {
            let sink = QueueSink {
                queue: open_queue(&root)?,
            };
            let ports = ports(&jobs, &runner, &locks, &log, &sources, &sink);
            let report = fgos_scheduler::pulse(&Clock, &ports);
            Ok(json!({
                "started": report.started, "skipped": report.skipped, "raised": report.raised,
                "duplicates": report.duplicates,
                "failed": report.failed.iter().map(|(id, why)| json!({"id": id, "reason": why})).collect::<Vec<_>>(),
            }))
        }
    }
}

fn ports<'a>(
    jobs: &'a dyn Jobs,
    runner: &'a dyn Runner,
    locks: &'a dyn Locks,
    log: &'a dyn RunLog,
    sources: &'a dyn DueSources,
    sink: &'a dyn DueSink,
) -> fgos_scheduler::Ports<'a> {
    fgos_scheduler::Ports {
        jobs,
        runner,
        locks,
        log,
        sources,
        sink,
    }
}

struct Unreachable;

impl DueSink for Unreachable {
    fn raise(&self, _: &DueEntry) -> Result<Raised, String> {
        Err("the job listing raises no event".to_owned())
    }
}

/// The provider of `scheduler.run`.
pub struct SchedulerProvider {
    descriptor: ProviderDescriptor,
}

impl SchedulerProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for SchedulerProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for SchedulerProvider {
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
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let request = request
                .input
                .downcast_ref::<SchedulerRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not SchedulerRequest".into())
                })?;
            let contract = DESCRIPTOR.outcome_contract.clone();
            Ok(match answer(request) {
                Ok(value) => ProviderOutcome::completed(contract, Box::new(JsonOutcome(value))),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(config: Option<&str>) -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-pulse-on-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(root.join(".fgos")).unwrap();
        if let Some(text) = config {
            std::fs::write(root.join(".fgos").join("config.yaml"), text).unwrap();
        }
        root
    }

    // The keeper spells a due entry's stable id itself (it cannot depend on the scheduler); this is the one place the
    // two spellings are held equal, so a timed wait's event is the event the keeper looks for.
    #[test]
    fn the_keeper_and_the_scheduler_spell_a_due_entrys_stable_id_the_same() {
        let entry = DueEntry {
            kind: fgos_supervision::keeper::WAIT_DUE_KIND.to_owned(),
            reference: "plan-x:lead".to_owned(),
            instant: 1_767_225_600,
        };
        assert_eq!(
            entry.id(),
            fgos_supervision::keeper::due_stable_id(&entry.kind, &entry.reference, 1_767_225_600)
        );
    }

    #[test]
    fn the_pulse_is_on_while_a_job_of_the_table_is_enabled_and_off_when_the_table_cannot_be_read() {
        // The built-in presence job has no switch, so the standard table alone turns the pulse on.
        let bare = project(None);
        assert_eq!(jobs_enabled(&bare), Ok(true));
        let with_own = project(Some(
            "scheduler:\n  jobs:\n    - name: nightly\n      argv: [fgos, x]\n      intervalSec: 3600\n",
        ));
        assert_eq!(jobs_enabled(&with_own), Ok(true));
        // A project row that clashes with a built-in name is refused by the table, so nothing is turned on.
        let clash = project(Some(
            "scheduler:\n  jobs:\n    - name: presence\n      argv: [fgos, x]\n      intervalSec: 3600\n",
        ));
        assert_eq!(jobs_enabled(&clash), Ok(false));
        for dir in [bare, with_own, clash] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn the_mail_sync_job_keeps_the_interval_a_project_sets_under_either_name_of_the_section() {
        for config in [
            "store:\n  sync:\n    intervalSec: 60\n",
            "eventStore:\n  sync:\n    intervalSec: 60\n",
            "eventStore:\n  sync:\n    intervalSec: 60\nscheduler:\n  jobs:\n    - name: own\n      argv: [fgos, x]\n      intervalKey: eventStore.sync.intervalSec\n",
        ] {
            let root = project(Some(config));
            let jobs = ConfigJobs { root: &root }.list().unwrap();
            for job in jobs.iter().filter(|job| ["mailbox-sync", "own"].contains(&job.name.as_str())) {
                assert_eq!(job.interval_sec, 60, "{} in {config}", job.name);
            }
            assert!(jobs.iter().any(|job| job.name == "mailbox-sync"));
            let _ = std::fs::remove_dir_all(root);
        }
    }
}
