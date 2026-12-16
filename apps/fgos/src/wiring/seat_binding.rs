//! The host's in-process door to the seat decisions the doctor and `workflow start` ask by name (one seat's binding
//! and its explanation, the dry bind of a unit), and the machine every seat decision of the host runs on.
//!
//! [`serve_on`] takes the op and one JSON request `{ runner, ... }`, the `runner` section being the caller's
//! snapshot (nothing here reads config of its own), and answers `{ op, result, ... }` with `result`:
//!
//! - `ok`: the decision, under the key of its op (`binding`, `explanation`, `dryBind`); `bind` answers `refused`
//!   instead when the binding is `{ refused }` (a refusal is a decision);
//! - `failed`: the derivation refused the request as a model error (an override naming a tier no seat could
//!   take, a runner that does not check), under `failure: { name, code, message }`;
//! - `error`: anything that is not a decision, with a `code` and a `message`.
//!
//! Per-op request fields:
//!
//! - `bind`, `explain`: `ask`, `walk`, `session`, `accountState`, `now`;
//! - `dry-bind`: `unit`, `session`, `overrides`, `raiseAuthorized`, `workflowId`, `collaboration` or `shipped`,
//!   `now`.
//!
//! `session` is `{ headless, hasNativeAgent, postureAtLaunch, pathEnv }`; `pathEnv` replaces the PATH the
//! machine looks programs up on. Every file the machine reads is opened no-follow beneath its root and read
//! under a byte cap.

use std::cell::OnceCell;
use std::path::{Path, PathBuf};

use fgos_execution::bind::{bind, BindRequest, BindSession};
use fgos_execution::executor_model::ModelError;
use fgos_execution::explain::explain_seat;
use fgos_execution::ports::{Backend, Machine};
use fgos_execution::tools::{Head, ToolProbe};
use serde_json::{json, Value};

/// The most bytes of any file the machine reads (the registry, a tool index's `meta.json`).
const READ_CAP: usize = 1024 * 1024;

const REGISTRY_ENV: &str = "FGOS_CONFINEMENT_BACKEND_REGISTRY_PATH";
const REGISTRY_FILE: &str = "confinement-backends.json";
const REGISTRY_CONTRACT: &str = "confinement-backend-registry.v1";

/// One request answered on `machine`: `bind` (one seat), `explain` (its binding and why) or `dry-bind` (every seat
/// of a unit).
pub(crate) fn serve_on(op: &str, request: &Value, machine: &HostMachine) -> Value {
    let Some(runner) = request.get("runner").filter(|runner| runner.is_object()) else {
        return invalid(op, &format!("{op} needs a runner section"));
    };
    let session = session_of(request);
    let now = now_of(request);
    match op {
        "bind" | "explain" => {
            let Some(ask) = request.get("ask").filter(|ask| ask.is_object()) else {
                return invalid(op, &format!("{op} needs an ask"));
            };
            let empty_walk = json!({});
            let bind_request = BindRequest {
                ask,
                runner,
                session: session.bind,
                walk: request.get("walk").unwrap_or(&empty_walk),
                account_state: request.get("accountState").filter(|state| !state.is_null()),
            };
            if op == "bind" {
                return match bind(&bind_request, machine, now) {
                    Ok(binding) => {
                        let result = if binding.get("refused").is_some() {
                            "refused"
                        } else {
                            "ok"
                        };
                        answer(op, result, json!({ "binding": binding }))
                    }
                    Err(failure) => failed(op, &failure),
                };
            }
            match explain_seat(&bind_request, machine, now) {
                Ok(explained) => answer(
                    op,
                    "ok",
                    json!({ "explanation": {
                        "binding": explained.binding,
                        "output": explained.output,
                        "launchView": explained.launch_view,
                        "walk": explained.walk,
                    } }),
                ),
                Err(failure) => failed(op, &failure),
            }
        }
        "dry-bind" => dry_bind(op, request, runner, &session, machine, now),
        _ => invalid(
            op,
            &format!("unknown operation {op}; expected bind, explain or dry-bind"),
        ),
    }
}

/// `simulateUnitBindings(unit, runnerConfig, { session, overrides, raiseAuthorized, workflowId, collaboration })`:
/// every seat the unit's pattern would dispatch, bound in the pattern's order without running any of them. The
/// collaboration is the caller's when it gives one, else resolved over the bundled catalog (or the `shipped` the
/// caller names) and the runner section.
fn dry_bind(
    op: &str,
    request: &Value,
    runner: &Value,
    session: &Session,
    machine: &HostMachine,
    now: u64,
) -> Value {
    let Some(unit) = request.get("unit").filter(|unit| unit.is_object()) else {
        return invalid(op, "dry-bind needs a unit");
    };
    let resolved;
    let collaboration = match request.get("collaboration").filter(|c| c.is_object()) {
        Some(given) => given,
        None => {
            // The bundled catalog, unless the caller names the one it resolves against.
            let shipped = request
                .get("shipped")
                .filter(|s| s.is_object())
                .cloned()
                .unwrap_or_else(crate::wiring::unit_run_host::machine::shipped_catalog);
            let pattern = unit.get("pattern");
            let selectors = json!({
                "callerObject": pattern.filter(|p| p.is_object()),
                "callerString": pattern.filter(|p| p.is_string()),
            });
            let ask = fgos_execution::patterns::ResolveOptions {
                unit: Some(unit),
                selectors: Some(&selectors),
                request: None,
                in_case: false,
                reason: None,
                runner_config: Some(runner),
                shipped: Some(&shipped),
                origins: None,
            };
            match fgos_execution::patterns::resolve_collaboration(
                &ask,
                &fgos_execution::hosts::CrateTables,
                &fgos_execution::hosts::CrateSeating,
            ) {
                Ok(c) => {
                    resolved = c.to_json();
                    &resolved
                }
                Err(failure) => {
                    let (code, message) = match failure {
                        fgos_execution::patterns::CollaborationFailure::Collaboration(e) => {
                            (e.code, e.message)
                        }
                        fgos_execution::patterns::CollaborationFailure::Seat(e) => {
                            (e.code, e.message)
                        }
                    };
                    return answer(
                        op,
                        "failed",
                        json!({ "failure": { "name": "CollaborationError", "code": code, "message": message } }),
                    );
                }
            }
        }
    };
    let effective = collaboration
        .pointer("/pin/effective")
        .or_else(|| collaboration.get("effective"))
        .filter(|e| !e.is_null())
        .unwrap_or(collaboration);
    let options = fgos_execution_engine::planning::bind_facade::DryBindOptions {
        session: Some(session.bind),
        overrides: request
            .get("overrides")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        raise_authorized: request.get("raiseAuthorized") == Some(&Value::Bool(true)),
        workflow_id: request.get("workflowId").and_then(Value::as_str),
    };
    match fgos_execution_engine::planning::bind_facade::simulate_unit_bindings(
        unit, runner, effective, &options, machine, now,
    ) {
        Ok(simulated) => answer(op, "ok", json!({ "dryBind": simulated })),
        Err(e) => answer(
            op,
            "failed",
            json!({ "failure": { "name": e.name, "code": e.code, "message": e.message } }),
        ),
    }
}

// ---- the request ------------------------------------------------------------------------------------------

struct Session {
    bind: BindSession,
    path_env: Option<String>,
    /// What the caller states about herdr; the host's own detection answers when it states nothing.
    herdr_present: Option<bool>,
}

fn session_of(request: &Value) -> Session {
    let session = request.get("session").unwrap_or(&Value::Null);
    let flag = |key: &str| session.get(key) == Some(&Value::Bool(true));
    Session {
        bind: BindSession {
            headless: flag("headless"),
            has_native_agent: flag("hasNativeAgent"),
            posture_at_launch: flag("postureAtLaunch"),
        },
        path_env: session
            .get("pathEnv")
            .and_then(Value::as_str)
            .map(str::to_string),
        herdr_present: session.get("herdrPresent").and_then(Value::as_bool),
    }
}

/// Epoch milliseconds the request names, else the clock.
fn now_of(request: &Value) -> u64 {
    request
        .get("now")
        .and_then(Value::as_u64)
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as u64)
        })
}

// ---- the answer -------------------------------------------------------------------------------------------

fn answer(op: &str, result: &str, body: Value) -> Value {
    let mut line = json!({ "op": op, "result": result });
    if let (Some(line), Value::Object(body)) = (line.as_object_mut(), body) {
        line.extend(body);
    }
    line
}

fn error(op: &str, code: &str, message: &str) -> Value {
    answer(op, "error", json!({ "code": code, "message": message }))
}

fn invalid(op: &str, message: &str) -> Value {
    error(op, "invalid-request", message)
}

/// A derivation refused as a model error: a decision of the model, not a fault of the route.
fn failed(op: &str, failure: &ModelError) -> Value {
    answer(
        op,
        "failed",
        json!({ "failure": { "name": failure.name, "code": failure.code, "message": failure.message } }),
    )
}

// ---- the machine ------------------------------------------------------------------------------------------

/// A file's bytes, opened no-follow beneath `root` and read under [`READ_CAP`]. A missing file, a link, a
/// non-regular file or a file over the cap is `None`: nothing this route reads is worth following out of its root.
#[cfg(unix)]
pub(crate) fn read_beneath(root: &Path, relative: &Path) -> Option<Vec<u8>> {
    fgos_durable_file::open_beneath(root, relative)
        .ok()
        .flatten()?
        .read(READ_CAP)
        .ok()
        .map(|read| read.bytes)
}

#[cfg(not(unix))]
pub(crate) fn read_beneath(root: &Path, relative: &Path) -> Option<Vec<u8>> {
    let path = root.join(relative);
    let meta = std::fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > READ_CAP as u64 {
        return None;
    }
    std::fs::read(path).ok()
}

/// Whether the directory `relative` exists beneath `root`, no link followed.
#[cfg(unix)]
fn dir_exists_beneath(root: &Path, relative: &Path) -> bool {
    matches!(
        fgos_durable_file::open_dir_beneath(root, relative),
        Ok(Some(_))
    )
}

#[cfg(not(unix))]
fn dir_exists_beneath(root: &Path, relative: &Path) -> bool {
    std::fs::symlink_metadata(root.join(relative)).is_ok_and(|meta| meta.is_dir())
}

/// Where a path is read from: its parent directory as the root, its last name as the relative path.
fn split_root(path: &Path) -> Option<(PathBuf, PathBuf)> {
    Some((
        path.parent()?.to_path_buf(),
        PathBuf::from(path.file_name()?),
    ))
}

/// The real machine, as the executor model and the tool probe read it.
pub(crate) struct HostMachine {
    path_env: String,
    herdr_present: Option<bool>,
    registry: OnceCell<Option<Value>>,
}

impl HostMachine {
    pub(crate) fn new(path_env: Option<&str>, herdr_present: Option<bool>) -> Self {
        HostMachine {
            herdr_present,
            path_env: path_env.map(str::to_string).unwrap_or_else(|| {
                std::env::var_os("PATH")
                    .map(|path| path.to_string_lossy().into_owned())
                    .unwrap_or_default()
            }),
            registry: OnceCell::new(),
        }
    }

    /// This machine with its confinement backend registry given instead of read (a test names its own).
    pub(crate) fn with_registry(self, registry: Option<Value>) -> Self {
        let _ = self.registry.set(registry);
        self
    }

    /// The machine confinement backend registry: `FGOS_CONFINEMENT_BACKEND_REGISTRY_PATH`, else
    /// `<global dir>/confinement-backends.json`. A missing, unreadable or invalid registry carries nothing.
    fn registry(&self) -> Option<&Value> {
        self.registry
            .get_or_init(|| {
                let path = std::env::var(REGISTRY_ENV)
                    .ok()
                    .filter(|path| !path.is_empty())
                    .map(PathBuf::from)
                    .or_else(|| {
                        fgos_config::machine::global_dir(|key| std::env::var(key).ok())
                            .map(|dir| dir.join(REGISTRY_FILE))
                    })?;
                let (root, relative) = split_root(&path)?;
                let doc: Value = serde_json::from_slice(&read_beneath(&root, &relative)?).ok()?;
                (doc.get("contract") == Some(&json!(REGISTRY_CONTRACT))
                    && doc.get("confinementBackends").is_some_and(Value::is_object))
                .then_some(doc)
            })
            .as_ref()
    }
}

/// Herdr as the process environment shows it: `HERDR_ENV=1` and an existing `HERDR_SOCKET_PATH`.
fn herdr_in_environment() -> bool {
    fgos_execution_engine::unit_run::machine_reads::herdr_present()
}

/// A path with a separator is judged by its executable bit, as Node does; a bare name is looked up on `path_env`
/// through the one PATH door.
fn program_present(program: &str, path_env: &str) -> bool {
    if program.is_empty() {
        return false;
    }
    if program.contains(['/', '\\']) {
        let path = Path::new(program);
        return path.metadata().is_ok_and(|meta| {
            !meta.is_dir() && {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    meta.permissions().mode() & 0o111 != 0
                }
                #[cfg(not(unix))]
                {
                    true
                }
            }
        });
    }
    let pathext = std::env::var("PATHEXT").unwrap_or_default();
    fgos_process::spawn::resolve_program(program, path_env, &pathext, cfg!(windows)).is_some()
}

impl Machine for HostMachine {
    fn on_path(&self, program: &str) -> bool {
        program_present(program, &self.path_env)
    }

    fn posture_backend(&self, id: &str) -> Option<Backend> {
        let instance = self.registry()?.get("confinementBackends")?.get(id)?;
        Some(Backend {
            enabled: instance.get("enabled") != Some(&Value::Bool(false)),
            kind: instance
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            executable: instance
                .get("executable")
                .and_then(Value::as_str)
                .filter(|executable| !executable.is_empty())
                .map(str::to_string),
        })
    }

    fn herdr_present(&self) -> bool {
        self.herdr_present.unwrap_or_else(herdr_in_environment)
    }

    fn home_dir(&self) -> Option<String> {
        fgos_config::machine::home_dir(|key| std::env::var(key).ok())
            .map(|home| home.to_string_lossy().into_owned())
    }
}

/// The tool probe: the machine's PATH, and the repository root a tool's `scanTarget` and `HEAD` resolve against.
pub(crate) struct HostProbe<'a> {
    machine: &'a HostMachine,
    repo_root: PathBuf,
}

impl<'a> HostProbe<'a> {
    pub(crate) fn new(machine: &'a HostMachine, repo_root: Option<PathBuf>) -> Self {
        HostProbe {
            machine,
            repo_root: repo_root
                .or_else(|| std::env::current_dir().ok())
                .unwrap_or_else(|| PathBuf::from(".")),
        }
    }

    /// The root and the relative path a scan target is read from: an absolute target is its own filesystem root.
    fn scan_path(&self, scan_target: &str, leaf: Option<&str>) -> (PathBuf, PathBuf) {
        let target = Path::new(scan_target);
        let (root, relative) = if target.is_absolute() {
            let relative: PathBuf = target.components().skip(1).collect();
            (
                PathBuf::from(std::path::MAIN_SEPARATOR.to_string()),
                relative,
            )
        } else {
            // `.` and `./x` name the root and what lies beneath it: the current-directory steps carry nothing.
            let relative: PathBuf = target
                .components()
                .filter(|part| !matches!(part, std::path::Component::CurDir))
                .collect();
            (self.repo_root.clone(), relative)
        };
        (
            root,
            leaf.map_or(relative.clone(), |leaf| relative.join(leaf)),
        )
    }
}

impl ToolProbe for HostProbe<'_> {
    fn present(&self, command: &str) -> bool {
        self.machine.on_path(command)
    }

    fn scan_target_exists(&self, scan_target: &str) -> bool {
        let (root, relative) = self.scan_path(scan_target, None);
        if relative.as_os_str().is_empty() {
            // The target is the root itself: a directory is judged from its parent.
            return split_root(&root)
                .is_some_and(|(parent, name)| dir_exists_beneath(&parent, &name))
                || root.parent().is_none() && root.is_dir();
        }
        dir_exists_beneath(&root, &relative)
    }

    fn index_commit(&self, scan_target: &str) -> Option<String> {
        let (root, relative) = self.scan_path(scan_target, Some("meta.json"));
        let meta: Value = serde_json::from_slice(&read_beneath(&root, &relative)?).ok()?;
        meta.get("lastCommit")?.as_str().map(str::to_string)
    }

    fn head(&self) -> Head {
        use fgos_git::{GitDriver, ResolveRepo};
        // The driver reads; it is only opened when its state root already exists, so a probe writes nothing. A
        // `HEAD` that cannot be read is never a staleness the probe saw.
        let state_root = fgos_holder_lock::state_root().0;
        let Ok(Some(driver)) = GitDriver::new_if_root_exists(&state_root) else {
            return Head::Unresolved;
        };
        match driver.resolve_repo(&self.repo_root, &self.repo_root) {
            Ok(ResolveRepo::Repository(repo)) => match driver.resolve_commit_ref(&repo, "HEAD") {
                Ok(Some(oid)) => Head::Commit(oid.as_str().to_string()),
                _ => Head::Unresolved,
            },
            Ok(ResolveRepo::NotARepository) => Head::NotARepository,
            Err(_) => Head::Unresolved,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One request answered on the machine its session describes.
    fn ask(op: &str, request: &str) -> Value {
        let request: Value = serde_json::from_str(request).unwrap();
        let session = session_of(&request);
        let machine = HostMachine::new(session.path_env.as_deref(), session.herdr_present);
        serve_on(op, &request, &machine)
    }

    #[test]
    fn a_request_that_is_not_the_contract_is_invalid_not_a_decision() {
        for (op, request) in [
            ("explain", r#"{}"#),
            ("explain", r#"{"runner":{}}"#),
            ("explain", r#"{"runner":[],"ask":{}}"#),
            ("dry-bind", r#"{"runner":{}}"#),
            ("bind", r#"{"runner":{}}"#),
            ("ladder", r#"{"runner":{}}"#),
        ] {
            let line = ask(op, request);
            assert_eq!(line["result"], "error", "{op} {request}");
            assert_eq!(line["code"], "invalid-request", "{op} {request}");
        }
    }

    #[test]
    fn a_program_is_found_on_the_given_path_or_by_its_executable_bit() {
        let dir = std::env::temp_dir().join(format!("fgos-seat-binding-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tool = dir.join("agent-tool");
        std::fs::write(&tool, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
            let plain = dir.join("plain");
            std::fs::write(&plain, "x").unwrap();
            std::fs::set_permissions(&plain, std::fs::Permissions::from_mode(0o644)).unwrap();
            assert!(program_present("agent-tool", dir.to_str().unwrap()));
            assert!(program_present(tool.to_str().unwrap(), ""));
            assert!(!program_present(plain.to_str().unwrap(), ""));
            assert!(!program_present(dir.to_str().unwrap(), ""));
        }
        assert!(!program_present("agent-tool", "/nonexistent-directory"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn herdr_presence_is_what_the_request_states_else_what_the_environment_shows() {
        assert!(HostMachine::new(None, Some(true)).herdr_present());
        assert!(!HostMachine::new(None, Some(false)).herdr_present());
        assert_eq!(
            HostMachine::new(None, None).herdr_present(),
            herdr_in_environment()
        );
    }

    #[test]
    fn a_scan_target_of_dot_is_the_root_and_a_dot_prefixed_path_is_beneath_it() {
        let root = std::env::temp_dir().join(format!("fgos-scan-target-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".index")).unwrap();
        std::fs::write(root.join("meta.json"), r#"{"lastCommit":"abc"}"#).unwrap();
        std::fs::write(root.join(".index/meta.json"), r#"{"lastCommit":"def"}"#).unwrap();
        let machine = HostMachine::new(Some(""), None);
        let probe = HostProbe::new(&machine, Some(root.clone()));
        assert!(probe.scan_target_exists("."));
        assert!(probe.scan_target_exists("./.index"));
        assert!(!probe.scan_target_exists(".missing"));
        assert_eq!(probe.index_commit(".").as_deref(), Some("abc"));
        assert_eq!(probe.index_commit("./.index").as_deref(), Some("def"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_dry_bind_takes_a_collaboration_given_or_resolves_a_project_declared_pattern_from_the_unit()
    {
        let mut runner = json!({
            "executors": { "alpha": { "agentType": "alpha", "providerModel": "claude" } },
            "modelPolicies": { "claude": { "nano": "m", "standard": "m", "advanced": "m", "flagship": "m", "frontier": "m" } },
            "capabilities": { "fixture:draft": { "prefer": [{ "executor": "alpha" }] } },
        });
        runner["runner"] = json!({ "patterns": { "custom-solo": { "promise": "single worker draft", "loop": "solo" } } });
        let unit = json!({ "id": "u-custom", "capability": "fixture:draft", "pattern": "custom-solo", "writes": [] });
        let shipped = fgos_config::standard::shipped_runner_catalog();
        let selectors = json!({ "callerString": "custom-solo" });
        let collaboration = fgos_execution::patterns::resolve_collaboration(
            &fgos_execution::patterns::ResolveOptions {
                unit: Some(&unit),
                selectors: Some(&selectors),
                request: None,
                in_case: false,
                reason: None,
                runner_config: Some(&runner),
                shipped: Some(&shipped),
                origins: None,
            },
            &fgos_execution::hosts::CrateTables,
            &fgos_execution::hosts::CrateSeating,
        )
        .expect("the project pattern resolves")
        .to_json();
        let base = json!({ "unit": unit, "runner": runner, "session": { "headless": true } });
        let mut given = base.clone();
        given["collaboration"] = collaboration;
        for request in [given, base] {
            let line = ask("dry-bind", &request.to_string());
            assert_eq!(line["dryBind"]["outcome"], "pass", "{line}");
            let seats = line["dryBind"]["seats"].as_array().unwrap();
            assert_eq!(seats.len(), 1, "{line}");
            assert_eq!(seats[0]["seat"], "producer");
            assert_eq!(seats[0]["executor"], "alpha");
        }
    }
}
