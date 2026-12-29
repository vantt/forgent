//! `distribution.running-builds`, read from this machine's files when asked. Only the declared fields leave the
//! machine: no path, and a fact that cannot be read is `unknown`.

use fgos_fgosd::files::Machine;
use fgos_holder_lock::port::{probe, Probe, Resource};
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
fn held(machine: &Machine, name: &str) -> bool {
    let lock = Resource::new(name, machine.lock_root().join(format!("{name}.lock")));
    matches!(probe(&lock), Ok(Probe::Held))
}

fn fgosd(machine: &Machine) -> Value {
    let running = held(machine, "fgosd");
    // The worker's status names a version; an installed binary's record names none.
    let version = match machine.read_status() {
        Ok(Some(status)) if !status.version.is_empty() => status.version,
        _ => UNKNOWN.to_owned(),
    };
    let state = match (running, machine.read_installed()) {
        (true, _) => "running",
        (false, Ok(Some(_))) => "installed",
        (false, Ok(None)) => "missing",
        (false, Err(_)) => UNKNOWN,
    };
    json!({ "version": version, "state": state })
}

fn message_bus(machine: &Machine, state: &Path) -> Value {
    let running = held(machine, "message-bus");
    let status = read_json(&state.join("message-bus/status.json")).unwrap_or(Value::Null);
    json!({
        "version": text(&status["version"]),
        "state": if running { "running" } else { "stopped" },
    })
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
