//! `distribution.running-builds`, read from this machine's files when asked. Only the declared fields leave the
//! machine: no path, and a fact that cannot be read is `unknown`.

use fgos_fgosd::files::Machine;
use fgos_holder_lock::port::{probe, Probe, Resource};
use fgos_process::facts::{boot_id, identity_of};
use fgos_process::ProcId;
use serde_json::{json, Value};
use std::path::Path;

const UNKNOWN: &str = "unknown";
/// Projects in one part of the reply, far under the channel's `replyMaxBytes`.
const PROJECTS_PER_PART: usize = 40;

/// The bodies of the reply's parts: the machine's programs, then its projects.
pub(super) fn running_builds(home: &Path, state: &Path) -> Vec<Value> {
    let machine = Machine::of_home(home);
    let mut parts =
        vec![json!({ "fgosd": fgosd(&machine), "messageBus": message_bus(&machine, state) })];
    let (entries, problems) = machine.read_entries();
    let mut projects: Vec<Value> = entries
        .iter()
        .map(|entry| project(state, &entry.directory))
        .collect();
    // An entry that cannot be read is still a project of this machine.
    projects.extend(problems.iter().map(|_| {
        json!({ "id": UNKNOWN, "name": UNKNOWN, "artifactDigest": UNKNOWN,
                "sourceRevision": UNKNOWN, "activatedAt": UNKNOWN })
    }));
    parts.extend(
        projects
            .chunks(PROJECTS_PER_PART)
            .map(|chunk| json!({ "projects": chunk })),
    );
    parts
}

fn text(value: &Value) -> &str {
    value.as_str().filter(|s| !s.is_empty()).unwrap_or(UNKNOWN)
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Whether the program that owns the registry lock `name` holds it: the lock is the truth of whether it runs.
/// `None` when the lock cannot be read.
fn held(machine: &Machine, name: &str) -> Option<bool> {
    let lock = Resource::new(name, machine.lock_root().join(format!("{name}.lock")));
    probe(&lock).ok().map(|probe| probe == Probe::Held)
}

/// One program. While it runs, `running_build` is what the running process says about itself. Where only the
/// installed build is known (it is stopped, or the running build is unknown), its record answers as `installed`:
/// `Err` when that record cannot be read.
fn program(
    held: Option<bool>,
    running_build: Option<String>,
    installed: Result<Option<String>, ()>,
) -> Value {
    let (version, state) = match (held, installed) {
        (Some(true), Ok(Some(digest))) if running_build.as_deref().is_none_or(str::is_empty) => {
            (Some(digest), "installed")
        }
        (Some(true), _) => (running_build, "running"),
        (Some(false), Ok(Some(digest))) => (Some(digest), "installed"),
        (Some(false), Ok(None)) => (None, "missing"),
        (Some(false), Err(())) | (None, _) => (None, UNKNOWN),
    };
    let version = version.filter(|v| !v.is_empty());
    json!({ "version": version.as_deref().unwrap_or(UNKNOWN), "state": state })
}

fn fgosd(machine: &Machine) -> Value {
    // The status outlives its worker, so it speaks only while the process that wrote it is alive.
    let running_build = machine.read_status().ok().flatten().and_then(|status| {
        let worker = status.worker?;
        let alive = identity_of(ProcId(worker.pid))?.start_time == worker.start_time;
        (alive && status.boot_id == boot_id()).then_some(status.digest)
    });
    let installed = machine
        .read_installed()
        .map(|record| record.map(|record| record.digest))
        .map_err(|_| ());
    program(held(machine, "fgosd"), running_build, installed)
}

/// The digest in the bus's install record, which `distribution` writes beside `installed.json`.
fn installed_bus(machine: &Machine) -> Result<Option<String>, ()> {
    let bytes = match std::fs::read(machine.dir().join("message-bus.json")) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    let record: Value = serde_json::from_slice(&bytes).map_err(|_| ())?;
    record["digest"]
        .as_str()
        .map(|d| Some(d.to_owned()))
        .ok_or(())
}

fn message_bus(machine: &Machine, state: &Path) -> Value {
    // The bus's status names a version and no digest, so it cannot be matched to the installed build.
    let running_build = read_json(&state.join("message-bus/status.json"))
        .and_then(|status| status["version"].as_str().map(str::to_owned));
    program(
        held(machine, "message-bus"),
        running_build,
        installed_bus(machine),
    )
}

fn project(state: &Path, directory: &Path) -> Value {
    let info = fgos_identity::project::project_info(state, directory).ok();
    let activation =
        fgos_host_runtime::activation::ready_activation(directory).unwrap_or(Value::Null);
    let manifest = activation["releasePath"]
        .as_str()
        .and_then(|release| read_json(&Path::new(release).join("manifest.json")))
        .unwrap_or(Value::Null);
    json!({
        "id": info.as_ref().map_or(UNKNOWN, |i| i.id.as_str()),
        "name": info.as_ref().map_or(UNKNOWN, |i| i.handle.as_str()),
        "artifactDigest": text(&activation["artifactDigest"]),
        "sourceRevision": text(&manifest["sourceRevision"]),
        "activatedAt": text(&activation["activatedAt"]),
    })
}
