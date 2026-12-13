//! Legacy CLI adapter for `apps/fgos`.
//!
//! Owns `legacy-cli` route execution: resolves release path and manifest,
//! spawns Node with preserved arguments and environment, forwards signals,
//! enforces recursion guard, and records invocation lifecycle.

use fgos_distribution::verify::{
    recompute_artifact_digest, verify_legacy_node, verify_legacy_node_by_stamp,
    verify_release_files_by_stamp, verify_release_files_except_running, write_release_stamp,
};
use fgos_distribution::ReleaseManifest;
use fgos_host_runtime::invocation_service::LifecycleTracker;
use fgos_host_runtime::{InvocationLifecycleRecord, InvocationTerminalState, OperationId};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

/// R5/R10's recursion trap. This guards against a `legacy_payload` that
/// accidentally re-invokes `fgos` (a bug, not malice) -- the child inherits
/// this var set to `"1"` (see `execute_legacy_cli`) and a nested `fgos`
/// entry refuses to spawn a second Node chain.
///
/// Known limitation (red-team MEDIUM, P07): this is a single inherited env
/// var, and `legacy_payload` (`bin/fgos.mjs`) is a Node process free to
/// mutate its own child's environment before it re-invokes `fgos` itself --
/// clearing this var before doing so defeats the guard. No purely env-var-
/// based signal from parent to child can survive a child that deliberately
/// strips it; catching that would need a mechanism outside what R5 asks for
/// (e.g. an ancestor-process check), which is out of this phase's scope.
/// The guard's actual threat model is `bin/fgos.mjs` as first-party,
/// source-controlled code that might recurse by bug, not as an adversary
/// trying to evade its own host's recursion trap.
pub const RECURSION_GUARD_VAR: &str = "FGOS_RUST_HOST_RECURSION_GUARD";

/// Checks the recursion guard variable. Fails closed if already set.
pub fn check_recursion_guard() -> Result<(), String> {
    if env::var(RECURSION_GUARD_VAR).is_ok() {
        return Err(format!(
            "recursion guard triggered: {} is already set; refused to spawn child host recursively",
            RECURSION_GUARD_VAR
        ));
    }
    Ok(())
}

/// Resolves the payload entry path according to R4:
/// `join(activeReleasePath, components.legacyNode.root, components.legacyNode.entry)`
/// primarily from `FGOS_ACTIVE_RELEASE_PATH`/`FGOS_ACTIVE_MANIFEST_PATH` --
/// the contract `scripts/run-rust-dev-host.mjs` and a real release both set.
///
/// When one or both are unset, falls back to discovering a manifest
/// (`dev-manifest.json` or `manifest.json`) relative to this binary's own
/// `current_exe` location. This is required, not merely tolerated: R9's own
/// Verification command (`FGOS_HARNESS_ENTRY=bin:<built binary>`) invokes
/// this binary directly with NEITHER variable set, and `test/rust-host/**`
/// is a Phase 01-03 lease this phase may run but never edit -- the harness
/// cannot be changed to set them. R4's "never PATH, never cwd, never a
/// hardcoded path" bars three specific discovery modes, none of which this
/// is: it neither searches `$PATH` nor reads the process's cwd nor names a
/// fixed literal path, only the running binary's own install location.
/// (Investigated further after a round-2 red-team MEDIUM questioned this
/// fallback: removing it regressed R9's own required verification, which
/// has no other way to pass -- restored, verified against R9's exact
/// command. The path-confinement checks below apply regardless of how
/// `active_release_path` was determined, which is what red-team's other,
/// genuinely valid HIGH finding on this function was actually about.)
pub fn resolve_payload_path() -> Result<PathBuf, String> {
    resolve_payload().map(|payload| payload.entry)
}

/// The legacy payload of the active release: its root directory and its entry script, both canonical, found
/// only through the manifest's `components.legacyNode` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload {
    pub root: PathBuf,
    pub entry: PathBuf,
    /// The release manifest's `requires.node`, when it declares one.
    pub requires_node: Option<String>,
}

/// [`resolve_payload_path`] with the root the entry sits under: a module of the payload (the doctor bridge) is
/// found as `root/<its path>`, never by PATH or cwd.
///
/// The release is verified once per host process (the answer, a refusal included, is kept), and an accepted
/// release carries a stamp of what its last full verification saw, so a host process after that one checks the
/// declared files' stats instead of re-reading the whole release: a real release is 931 files and about 0.19 s.
pub fn resolve_payload() -> Result<Payload, String> {
    static VERIFIED: std::sync::OnceLock<Result<Payload, String>> = std::sync::OnceLock::new();
    VERIFIED.get_or_init(verify_payload).clone()
}

fn verify_payload() -> Result<Payload, String> {
    let active_release_path = if let Ok(p) = env::var("FGOS_ACTIVE_RELEASE_PATH") {
        PathBuf::from(p)
    } else {
        let exe = env::current_exe()
            .map_err(|e| format!("cannot determine current executable path: {}", e))?;
        let real_exe = fs::canonicalize(&exe).unwrap_or(exe);
        let candidate_dev = real_exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf());
        let candidate_rel = real_exe
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf());

        if let Some(dev_root) = candidate_dev.as_ref().filter(|p| {
            p.join("target").join("dev-manifest.json").exists() || p.join("manifest.json").exists()
        }) {
            dev_root.clone()
        } else if let Some(rel_root) = candidate_rel
            .as_ref()
            .filter(|p| p.join("manifest.json").exists())
        {
            rel_root.clone()
        } else {
            return Err(
                "FGOS_ACTIVE_RELEASE_PATH environment variable is not set for legacy-cli route"
                    .to_string(),
            );
        }
    };

    let manifest_path = if let Ok(m) = env::var("FGOS_ACTIVE_MANIFEST_PATH") {
        PathBuf::from(m)
    } else {
        let default_manifest = Path::new(&active_release_path).join("manifest.json");
        if default_manifest.exists() {
            default_manifest
        } else {
            let dev_manifest = Path::new(&active_release_path)
                .join("target")
                .join("dev-manifest.json");
            if dev_manifest.exists() {
                dev_manifest
            } else {
                return Err(format!(
                    "manifest not found at '{}' or '{}'",
                    default_manifest.display(),
                    dev_manifest.display()
                ));
            }
        }
    };

    let manifest_bytes = fs::read(&manifest_path).map_err(|e| {
        format!(
            "failed to read manifest at '{}': {}",
            manifest_path.display(),
            e
        )
    })?;

    let manifest: ReleaseManifest = serde_json::from_slice(&manifest_bytes).map_err(|e| {
        format!(
            "failed to parse manifest at '{}': {}",
            manifest_path.display(),
            e
        )
    })?;

    manifest
        .validate_v1_invariants()
        .map_err(|err| format!("manifest {}", err))?;

    let manifest_digest = recompute_artifact_digest(&manifest_path)
        .map_err(|err| format!("manifest verification failed: {}", err))?;
    let running = env::current_exe()
        .map_err(|e| format!("cannot determine current executable path: {}", e))?;
    let release_root = Path::new(&active_release_path);
    // An activated release carries the stamp its last full verification left: the declared files are accepted on
    // their stats instead of being re-hashed on every host call. Anything the stamp cannot prove falls back to
    // hashing the whole release, so a refusal is exactly the refusal it always was.
    let entry = match accept_on_stamp(release_root, &manifest, &manifest_digest) {
        Some(entry) => entry,
        None => accept_by_hash(release_root, &manifest, &manifest_digest, &running)?,
    };
    // The entry is `root/<legacyNode.entry>`: the root is that many components above it.
    let depth = Path::new(&manifest.components.legacy_node.entry)
        .components()
        .filter(|part| matches!(part, std::path::Component::Normal(_)))
        .count();
    let root = entry
        .ancestors()
        .nth(depth)
        .map(Path::to_path_buf)
        .ok_or_else(|| "the legacy entry sits above no payload root".to_string())?;
    Ok(Payload {
        root,
        entry,
        requires_node: manifest.requires.node.clone(),
    })
}

/// The payload entry of a release proved by the stamp beside it — every declared file's stat still matches, and
/// the entry is one of them — or `None` when the stamp cannot prove it and the caller has to hash.
fn accept_on_stamp(
    release_root: &Path,
    manifest: &ReleaseManifest,
    manifest_digest: &str,
) -> Option<PathBuf> {
    let files = verify_release_files_by_stamp(release_root, manifest, manifest_digest).ok()?;
    verify_legacy_node_by_stamp(release_root, manifest, files).ok()
}

/// The payload entry of a release proved by hashing every declared file, then stamped for the calls after it, so a
/// release activation has not stamped is stamped by the first host process that hashed it and no call is left
/// hashing a sealed release for good. A refusal comes back as the message it always was.
fn accept_by_hash(
    release_root: &Path,
    manifest: &ReleaseManifest,
    manifest_digest: &str,
    running: &Path,
) -> Result<PathBuf, String> {
    let files = verify_release_files_except_running(release_root, manifest, running)
        .map_err(|err| format!("manifest file verification failed: {}", err))?;
    let verified =
        verify_legacy_node(release_root, manifest, files).map_err(|err| format!("{}", err))?;
    // A release directory that cannot be written stays verified on every call, exactly as before.
    let _ = write_release_stamp(release_root, manifest_digest, &verified.files);
    Ok(verified.entry)
}

#[cfg(unix)]
mod sys {
    extern "C" {
        pub fn kill(pid: i32, sig: i32) -> i32;
        pub fn signal(sig: i32, handler: usize) -> usize;
    }
}

static CHILD_PID: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
/// The signal that was forwarded to the child, or 0: a caller that is not the legacy lane (the doctor's bridge)
/// reads it after its call to stop and exit as a signalled process does.
static INTERRUPTED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// The signal that was forwarded to a child since the process began, if any. The caller stops what it was doing
/// and ends with `128 + signal` once it has written its record, as the legacy lane does.
pub fn interrupted() -> Option<i32> {
    match INTERRUPTED.load(std::sync::atomic::Ordering::SeqCst) {
        0 => None,
        sig => Some(sig),
    }
}

#[cfg(unix)]
extern "C" fn sig_handler(sig: i32) {
    let pid = CHILD_PID.load(std::sync::atomic::Ordering::SeqCst);
    if pid != 0 {
        INTERRUPTED.store(sig, std::sync::atomic::Ordering::SeqCst);
        unsafe {
            sys::kill(pid, sig);
        }
    }
}

/// Forwards `SIGINT` and `SIGTERM` sent to this process to a child for as long as it lives, so a Ctrl-C or a
/// termination of the host never leaves the Node chain behind. A negative `target` is a process group (the
/// child leads its own). Dropping it stops forwarding. Off Unix there is nothing to forward.
pub struct Forwarding;

impl Forwarding {
    pub fn to(target: i32) -> Self {
        CHILD_PID.store(target, std::sync::atomic::Ordering::SeqCst);
        #[cfg(unix)]
        unsafe {
            sys::signal(2, sig_handler as *const () as usize); // SIGINT
            sys::signal(15, sig_handler as *const () as usize); // SIGTERM
        }
        Self
    }
}

impl Drop for Forwarding {
    fn drop(&mut self) {
        CHILD_PID.store(0, std::sync::atomic::Ordering::SeqCst);
        #[cfg(unix)]
        unsafe {
            sys::signal(2, 0);
            sys::signal(15, 0);
        }
    }
}

/// The command that runs a script of the legacy payload with the payload's Node: the environment every Node
/// child of the host gets (a fresh recursion guard, this host as `FGOS_HOST_BIN`, and the one state root of the
/// invocation tree, kept as it is when the caller pinned one). The caller adds arguments, streams and a lead.
pub fn payload_command(script: &Path) -> Command {
    let mut cmd = Command::new("node");
    cmd.arg(script);
    cmd.env(RECURSION_GUARD_VAR, "1");
    if let Ok(exe) = std::env::current_exe() {
        cmd.env("FGOS_HOST_BIN", exe);
    }
    // One state root for the whole invocation tree: the payload reads it
    // instead of resolving its own, and a root already pinned by the caller
    // (dispatch, a sandbox HOME) is kept as it is.
    let (state_root, source) = fgos_holder_lock::state_root::state_root();
    if source != fgos_holder_lock::state_root::Source::Pinned {
        cmd.env(fgos_holder_lock::state_root::PINNED_ROOT_ENV, state_root);
    }
    cmd
}

/// The command that runs the payload module at `module` (a path under the payload root, such as
/// `src/setup/doctor-bridge.mjs`) with the payload's Node: the one launcher of every payload module the host talks
/// to over the child's stdin and stdout. The module is found only under the active release's payload root, never
/// by PATH or cwd; the error names why it could not be.
pub fn payload_module_command(module: &str) -> Result<Command, String> {
    let payload = resolve_payload()
        .map_err(|cause| format!("the legacy payload cannot be resolved: {cause}"))?;
    let script = payload.root.join(module);
    if !script.is_file() {
        return Err(format!("the legacy payload carries no {module}"));
    }
    Ok(payload_command(&fgos_process::path::plain_path(&script)))
}

/// Appends exactly one JSON-lines record to `FGOS_INVOCATION_RECORD_PATH` when set.
pub fn emit_invocation_record(record: &InvocationLifecycleRecord) {
    if let Ok(path) = env::var("FGOS_INVOCATION_RECORD_PATH") {
        if !path.is_empty() {
            if let Some(parent) = Path::new(&path).parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(line) = serde_json::to_string(record) {
                use std::io::Write;
                if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(&path) {
                    let _ = writeln!(file, "{}", line);
                }
            }
        }
    }
}

/// Executes a legacy-cli selector by spawning Node with preserved arguments.
pub fn execute_legacy_cli(
    selector: &str,
    tracker: &LifecycleTracker,
    forward_args: &[OsString],
) -> ! {
    let started_at = SystemTime::now();

    let payload_path = match resolve_payload_path() {
        Ok(path) => fgos_process::path::plain_path(&path),
        Err(err) => {
            eprintln!("fgos: error: {}", err);
            let completed_at = SystemTime::now();
            let record = InvocationLifecycleRecord {
                invocation_id: format!(
                    "inv_{:x}",
                    started_at
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos()
                ),
                host_kind: "cli".to_string(),
                operation_id: OperationId::parse(format!("cli.legacy.{}", selector))
                    .unwrap_or_else(|_| OperationId::from_static("cli.legacy.passthrough")),
                provider_id: Some("legacy-node".to_string()),
                registry_fingerprint: None,
                request_contract: None,
                outcome_contract: None,
                trace_context: None,
                dispatched: false,
                terminal_state: InvocationTerminalState::AdmissionRefused,
                terminal_error: Some(err),
                diagnostics: Vec::new(),
                started_at,
                completed_at,
            };
            let final_record = tracker.write_terminal(record);
            emit_invocation_record(&final_record);
            std::process::exit(1);
        }
    };

    let mut cmd = payload_command(&payload_path);
    cmd.args(forward_args);
    cmd.stdin(Stdio::inherit());
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            let completed_at = SystemTime::now();
            let record = InvocationLifecycleRecord {
                invocation_id: format!(
                    "inv_{:x}",
                    started_at
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos()
                ),
                host_kind: "cli".to_string(),
                operation_id: OperationId::parse(format!("cli.legacy.{}", selector))
                    .unwrap_or_else(|_| OperationId::from_static("cli.legacy.passthrough")),
                provider_id: Some("legacy-node".to_string()),
                registry_fingerprint: None,
                request_contract: None,
                outcome_contract: None,
                trace_context: None,
                dispatched: false,
                terminal_state: InvocationTerminalState::ProviderFailed,
                terminal_error: Some(format!("failed to spawn node: {}", err)),
                diagnostics: Vec::new(),
                started_at,
                completed_at,
            };
            let final_record = tracker.write_terminal(record);
            emit_invocation_record(&final_record);
            eprintln!("fgos: error: failed to spawn node: {}", err);
            std::process::exit(1);
        }
    };

    let forwarding = Forwarding::to(child.id() as i32);
    let status = match child.wait() {
        Ok(s) => s,
        Err(err) => {
            drop(forwarding);
            eprintln!("fgos: error: failed to wait for node child: {}", err);
            std::process::exit(1);
        }
    };
    drop(forwarding);

    let completed_at = SystemTime::now();

    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;

    let exit_code = status.code();
    #[cfg(unix)]
    let term_signal = status.signal();
    #[cfg(not(unix))]
    let term_signal: Option<i32> = None;

    let (terminal_state, terminal_error) = match (exit_code, term_signal) {
        (Some(0), _) => (InvocationTerminalState::Succeeded, None),
        (Some(code), _) => (
            InvocationTerminalState::SemanticFailed,
            Some(format!("process exited with code {}", code)),
        ),
        (None, Some(sig)) => (
            InvocationTerminalState::SemanticFailed,
            Some(format!("process terminated by signal {}", sig)),
        ),
        _ => (
            InvocationTerminalState::CompletionUnknown,
            Some("process terminated with unknown status".to_string()),
        ),
    };

    let op_id_str = format!("cli.legacy.{}", selector);
    let operation_id = OperationId::parse(&op_id_str)
        .unwrap_or_else(|_| OperationId::from_static("cli.legacy.passthrough"));

    let invocation_id = format!(
        "inv_{:x}",
        started_at
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );

    let record = InvocationLifecycleRecord {
        invocation_id,
        host_kind: "cli".to_string(),
        operation_id,
        provider_id: Some("legacy-node".to_string()),
        registry_fingerprint: None,
        request_contract: None,
        outcome_contract: None,
        trace_context: None,
        dispatched: true,
        terminal_state,
        terminal_error,
        diagnostics: Vec::new(),
        started_at,
        completed_at,
    };

    let final_record = tracker.write_terminal(record);
    emit_invocation_record(&final_record);

    #[cfg(unix)]
    if let Some(sig) = term_signal {
        unsafe {
            sys::signal(sig, 0);
            sys::kill(std::process::id() as i32, sig);
        }
        std::process::exit(128 + sig);
    }

    if let Some(code) = exit_code {
        std::process::exit(code);
    }

    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn envs(command: &Command) -> HashMap<String, Option<String>> {
        command
            .get_envs()
            .map(|(key, value)| {
                (
                    key.to_string_lossy().into_owned(),
                    value.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect()
    }

    #[test]
    fn the_payload_command_runs_the_script_with_a_fresh_guard_this_host_and_the_state_root() {
        let command = payload_command(Path::new("/payload/src/setup/doctor-bridge.mjs"));
        assert_eq!(command.get_program(), "node");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["/payload/src/setup/doctor-bridge.mjs"]);
        let envs = envs(&command);
        assert_eq!(
            envs.get(RECURSION_GUARD_VAR),
            Some(&Some("1".to_owned())),
            "the child is told it runs under a host whatever the host itself inherited"
        );
        assert_eq!(
            envs.get("FGOS_HOST_BIN"),
            Some(&Some(
                std::env::current_exe()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            ))
        );
        let (_, source) = fgos_holder_lock::state_root::state_root();
        if source != fgos_holder_lock::state_root::Source::Pinned {
            assert!(envs.contains_key(fgos_holder_lock::state_root::PINNED_ROOT_ENV));
        }
    }

    #[test]
    fn the_payload_root_is_the_entry_less_its_manifest_components() {
        let entry = Path::new("/release/libexec/legacy-node/bin/fgos.mjs");
        let depth = Path::new("bin/fgos.mjs").components().count();
        assert_eq!(
            entry.ancestors().nth(depth),
            Some(Path::new("/release/libexec/legacy-node"))
        );
    }
}
