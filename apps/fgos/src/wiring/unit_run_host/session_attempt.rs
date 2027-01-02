//! A head session's launch through the host: engine `launch_session_attempt` over [`HostSessionDriver`], the
//! host's [`AttemptDriver`] (`launchSessionAttempt`, (retired Node module `src/runner/dispatch/session-attempt.mjs`; last at `85760c6f2`)). Each step is the one
//! a worker attempt takes (`execute_assignment` in engine `assignment_runner`), over the same machine
//! ([`HostExecution`]): open the attempt, take its lock (read-only, no dispatch-cwd lease), publish its intent, lease
//! the account the binding names, renew its login, prepare the seat (a terminal pane typed the opening verbatim) and
//! hand it to the supervisor, waiting only for the binding. A session has no run control, no settle step and no
//! result; the engine decides the order and what a refusal gives back.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fgos_execution::dispatch_policy::launch_pin_of;
use fgos_execution::executor_model::with_default_executor;
use fgos_execution_engine::accounts::SystemHost;
use fgos_execution_engine::assignment_runner::attempt::{
    close_attempt, open_attempt, publish_attempt_intent, Attempt, OpenAttempt,
};
use fgos_execution_engine::assignment_runner::execute::ExecutePorts;
use fgos_execution_engine::assignment_runner::launch::start_and_bind;
use fgos_execution_engine::assignment_runner::lease::{
    lease_account_for_attempt, renew_leased_login, LeaseRequest,
};
use fgos_execution_engine::assignment_runner::seat::{
    prepare_attempt_seat, CommandAsk, PaneAsk, PaneSeat, SeatHooks, SeatInput, SeatPorts,
};
use fgos_execution_engine::assignment_runner::RunnerConfigError;
use fgos_execution_engine::confinement::request::Launch;
use fgos_execution_engine::transport_round::session_attempt::{
    launch_session_attempt, mint_attempt_id, resume_args, seed_private_home, AttemptDriver, Bound,
    HeadGrant, Lease, SessionLaunch, SessionLaunchError, SessionPlacement, SessionSeat,
    SessionSeed, POOL_FULL,
};
use fgos_run_supervisor::controller::error::DispatchError;
use fgos_run_supervisor::controller::launch::{
    acquire_attempt_locks, AttemptHost, AttemptLockRequest, Binding,
};
use fgos_run_supervisor::lanes;
use serde_json::{json, Map, Value};

use super::execution::HostExecution;
use super::terminal::{prepare_pane_here, HerdrRoute, PaneRoute};

/// What `launchSessionAttempt` is given (`placeHead`, `src/session-host/head-start.mjs`), as plain data.
#[derive(Debug, Clone)]
pub struct SessionRequest {
    /// `bind()`'s answer for the seat: executor, invocation, model, tier, effort, account.
    pub binding: Value,
    pub runner_config: Value,
    pub key: String,
    pub role: String,
    pub grant: HeadGrant,
    pub opening: String,
    pub ceiling_ms: u64,
    pub env: BTreeMap<String, String>,
    pub project_root: PathBuf,
    pub workdir: Option<PathBuf>,
    pub beside: Option<String>,
    pub display: Option<Value>,
    /// `opts.providerCapacityRuntimeDir`: the account store the lease is taken from (the machine's own when absent).
    pub runtime_dir: Option<PathBuf>,
    /// A woken head's kept transcript: copied into the new private home, and the executor's `resumeArgs` appended.
    pub seed_session: Option<SessionSeed>,
    /// A head that takes over from one about to end.
    pub replaces: bool,
}

fn text(request: &Value, key: &str) -> Result<String, String> {
    request
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("{key} must be a non-empty string"))
}

fn strings(value: Option<&Value>, key: &str) -> Result<Vec<String>, String> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Err(format!("{key} must be an array of strings"));
    };
    items
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("{key} must be an array of strings"))
        })
        .collect()
}

fn optional<'v>(request: &'v Value, key: &str) -> Option<&'v Value> {
    request.get(key).filter(|v| !v.is_null())
}

/// A CLI session id is `^[A-Za-z0-9_-]{1,128}$` and does not start with `-`, so it can never be read as a CLI flag
/// or carry a path or a space.
fn is_cli_session_id(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Whether `from` is the kept session folder of a run of this project: `<runDir>/protected/session` (what
/// `seat_session_dir` derives), the run directory being `<fgos>/assignments/<assignment>/runs/<run>`, with no parent steps.
fn is_kept_session_dir(fgos_dir: &Path, from: &Path) -> bool {
    use std::path::Component;
    let Ok(rest) = from.strip_prefix(fgos_dir.join("assignments")) else {
        return false;
    };
    let parts: Vec<Component> = rest.components().collect();
    let kept: Vec<&str> = fgos_execution::seat_session::TRANSCRIPT_DIR
        .split('/')
        .collect();
    parts.len() == 3 + kept.len()
        && parts.iter().all(|c| matches!(c, Component::Normal(_)))
        && parts[1].as_os_str() == "runs"
        && parts[3..]
            .iter()
            .zip(&kept)
            .all(|(c, want)| c.as_os_str() == *want)
}

impl SessionRequest {
    /// The request as the `launch-session` op receives it; anything outside it is refused by name.
    pub fn from_json(request: &Value) -> Result<Self, String> {
        const KNOWN: [&str; 15] = [
            "replaces",
            "seedSession",
            "binding",
            "runnerConfig",
            "key",
            "role",
            "grant",
            "opening",
            "ceilingMs",
            "env",
            "projectRoot",
            "workdir",
            "beside",
            "display",
            "opts",
        ];
        let object = request.as_object().ok_or("the request is not an object")?;
        if let Some(unknown) = object.keys().find(|k| !KNOWN.contains(&k.as_str())) {
            return Err(format!("launch-session takes no \"{unknown}\""));
        }
        let binding = request
            .get("binding")
            .filter(|b| b.get("executor").and_then(Value::as_str).is_some())
            .cloned()
            .ok_or("binding must be an object naming its executor")?;
        let runner_config = request
            .get("runnerConfig")
            .filter(|c| c.is_object())
            .cloned()
            .ok_or("runnerConfig must be an object")?;
        let grant = request
            .get("grant")
            .filter(|g| g.is_object())
            .ok_or("grant must be an object")?;
        let flag = |key: &str| -> Result<bool, String> {
            match grant.get(key) {
                None | Some(Value::Null) => Ok(false),
                Some(Value::Bool(b)) => Ok(*b),
                Some(_) => Err(format!("grant.{key} must be a boolean")),
            }
        };
        let transcripts = match grant.get("transcripts") {
            None | Some(Value::Null) => None,
            Some(Value::String(drafts)) => Some(drafts.clone()),
            Some(_) => return Err("grant.transcripts must be a string".into()),
        };
        let worktree = match grant.get("worktree") {
            None | Some(Value::Null) => None,
            Some(Value::String(path)) => Some(path.clone()),
            Some(_) => return Err("grant.worktree must be a string".into()),
        };
        // The grant is the cage size (writes, mailbox, peers, transcripts, worktree, buildTarget); what the persona may ask is the
        // permission table's.
        let grant = HeadGrant {
            writes: strings(grant.get("writes"), "grant.writes")?,
            mailbox: flag("mailbox")?,
            peers: flag("peers")?,
            transcripts,
            worktree,
            build_target: flag("buildTarget")?,
        };
        let opening = request
            .get("opening")
            .and_then(Value::as_str)
            .ok_or("opening must be a string")?
            .to_string();
        let ceiling_ms = request
            .get("ceilingMs")
            .and_then(Value::as_u64)
            .filter(|ms| *ms > 0)
            .ok_or("ceilingMs must be a positive whole number of milliseconds")?;
        let env = match optional(request, "env") {
            None => BTreeMap::new(),
            Some(Value::Object(map)) => map
                .iter()
                .map(|(k, v)| {
                    v.as_str()
                        .map(|v| (k.clone(), v.to_string()))
                        .ok_or_else(|| format!("env.{k} must be a string"))
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err("env must be an object of strings".into()),
        };
        let workdir = match optional(request, "workdir") {
            None => None,
            Some(Value::String(s)) => {
                let p = PathBuf::from(s);
                if !p.is_absolute() {
                    return Err("workdir must be an absolute path".into());
                }
                Some(p)
            }
            Some(_) => return Err("workdir must be a string or null".into()),
        };
        let beside = match optional(request, "beside") {
            None => None,
            Some(Value::String(s)) => Some(s.clone()),
            Some(_) => return Err("beside must be a string or null".into()),
        };
        let display = match optional(request, "display") {
            None => None,
            Some(d) if d.is_object() => Some(d.clone()),
            Some(_) => return Err("display must be an object or null".into()),
        };
        let runtime_dir = match optional(request, "opts") {
            None => None,
            Some(Value::Object(opts)) => {
                if let Some(unknown) = opts.keys().find(|k| *k != "providerCapacityRuntimeDir") {
                    return Err(format!("launch-session takes no opts.{unknown}"));
                }
                match opts.get("providerCapacityRuntimeDir") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(dir)) => Some(PathBuf::from(dir)),
                    Some(_) => {
                        return Err("opts.providerCapacityRuntimeDir must be a string".into())
                    }
                }
            }
            Some(_) => return Err("opts must be an object".into()),
        };
        let replaces = match optional(request, "replaces") {
            None => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => return Err("replaces must be a boolean".into()),
        };
        let project_root = PathBuf::from(text(request, "projectRoot")?);
        // A seed's shape is refused here; whether the folder is a kept transcript and the id a CLI session id is
        // refused `seed-failed` by `launch_session`, the code a woken head falls back to a fresh start on.
        let seed_session = match optional(request, "seedSession") {
            None => None,
            Some(Value::Object(seed)) => {
                let from = seed
                    .get("from")
                    .and_then(Value::as_str)
                    .map(PathBuf::from)
                    .ok_or("seedSession.from must be a string")?;
                let session_id = seed
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .ok_or("seedSession.sessionId must be a string")?
                    .to_string();
                Some(SessionSeed { from, session_id })
            }
            Some(_) => return Err("seedSession must be an object or null".into()),
        };
        Ok(Self {
            binding,
            runner_config,
            key: text(request, "key")?,
            role: text(request, "role")?,
            grant,
            opening,
            ceiling_ms,
            env,
            project_root,
            workdir,
            beside,
            display,
            runtime_dir,
            seed_session,
            replaces,
        })
    }

    /// The working checkout: `workdir` when present, else `project_root`.
    pub fn working_checkout(&self) -> &Path {
        self.workdir.as_deref().unwrap_or(&self.project_root)
    }
}

/// A refusal of a host port, by the code it names (`error` when it names none) with its facts.
fn refusal(error: RunnerConfigError) -> SessionLaunchError {
    let mut out = SessionLaunchError::new(error.code.as_deref().unwrap_or("error"), error.message);
    if let Some(phase) = error.phase {
        out = out.with("phase", json!(phase));
    }
    for (key, value) in error.facts.into_iter() {
        out = out.with(&key, value);
    }
    out
}

fn dispatch_refusal(error: DispatchError) -> SessionLaunchError {
    let mut out = SessionLaunchError::new(&error.code, error.message);
    for (key, value) in *error.detail {
        out = out.with(&key, value);
    }
    out
}

fn not_opened() -> SessionLaunchError {
    SessionLaunchError::new("error", "the session attempt was not opened")
}

/// The seat ports of a session: the host's own, with the pane prepared over `route` (the herdr route of the
/// project when none is given) and its endpoint kept for the supervisor's environment, as Node hands
/// `terminalPrep.endpointEnv` to `startSupervisor`.
struct SessionSeatPorts<'a> {
    exec: &'a HostExecution,
    route: Option<Arc<dyn PaneRoute>>,
    host: SystemHost,
    endpoint_env: RefCell<Map<String, Value>>,
    /// The kept transcript the launch being prepared resumes, set by `prepare_seat` from the seat.
    seed: RefCell<Option<SessionSeed>>,
}

fn seed_refusal(error: SessionLaunchError) -> RunnerConfigError {
    RunnerConfigError::coded(error.message, &error.code)
}

impl SeatPorts for SessionSeatPorts<'_> {
    fn resolve_command(&self, ask: &CommandAsk<'_>) -> Result<Value, RunnerConfigError> {
        let mut resolved = self.exec.resolve_command(ask)?;
        if let Some(seed) = self.seed.borrow().as_ref() {
            let store = resolved
                .get("credentialStore")
                .cloned()
                .unwrap_or(Value::Null);
            let extra = resume_args(&store, &seed.session_id).map_err(seed_refusal)?;
            // The terminal argv is rebuilt from the template when there is one, so both carry the resume.
            for key in ["args", "argsTemplate"] {
                if let Some(Value::Array(args)) = resolved.get_mut(key) {
                    args.extend(extra.iter().map(|arg| json!(arg)));
                }
            }
        }
        Ok(resolved)
    }
    fn prepare_confinement(&self, request: &Value) -> Result<Launch, RunnerConfigError> {
        let launch = self.exec.prepare_confinement(request)?;
        if let Some(seed) = self.seed.borrow().as_ref() {
            seed_private_home(&launch.finalization_descriptor, seed).map_err(seed_refusal)?;
        }
        Ok(launch)
    }
    fn prepare_pane(
        &self,
        attempt: &mut Attempt,
        ask: &PaneAsk<'_>,
    ) -> Result<PaneSeat, RunnerConfigError> {
        let route = self
            .route
            .clone()
            .unwrap_or_else(|| Arc::new(HerdrRoute::of_project(ask.seat.root)));
        let pane = prepare_pane_here(attempt, ask, route, &self.host)?;
        *self.endpoint_env.borrow_mut() = pane.endpoint_env.clone();
        Ok(pane)
    }
    fn controller_writer_id(&self) -> Option<String> {
        self.exec.controller_writer_id()
    }
}

/// The host's [`AttemptDriver`]: the attempt it opened and what it took for it.
pub struct HostSessionDriver<'a> {
    exec: &'a HostExecution,
    seat_ports: SessionSeatPorts<'a>,
    request: &'a SessionRequest,
    /// The runner config with its default executor applied (`withDefaultExecutor`).
    cfg: Value,
    pin: Value,
    effective_policy: Value,
    executor_id: String,
    pinned_invocation_id: Option<String>,
    fgos_dir: PathBuf,
    attempt: Option<Attempt>,
    evidence: Option<Value>,
    provider_capacity: Option<Value>,
    envelope: Option<Value>,
}

impl<'a> HostSessionDriver<'a> {
    pub fn new(
        exec: &'a HostExecution,
        request: &'a SessionRequest,
        route: Option<Arc<dyn PaneRoute>>,
    ) -> Self {
        let binding = &request.binding;
        let executor_id = binding
            .get("executor")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let effective_policy = json!({
            "model": binding.get("model"),
            "tier": binding.get("tier"),
            "reasoningEffort": binding.get("reasoningEffort").filter(|e| !e.is_null()),
            "executorId": executor_id,
        });
        Self {
            exec,
            seat_ports: SessionSeatPorts {
                exec,
                route,
                host: SystemHost::new(),
                endpoint_env: RefCell::new(Map::new()),
                seed: RefCell::new(None),
            },
            request,
            cfg: with_default_executor(&request.runner_config),
            pin: launch_pin_of(Some(binding), None),
            effective_policy,
            pinned_invocation_id: binding
                .get("invocation")
                .and_then(Value::as_str)
                .map(str::to_string),
            executor_id,
            fgos_dir: super::machine::fgos_dir(&request.project_root),
            attempt: None,
            evidence: None,
            provider_capacity: None,
            envelope: None,
        }
    }
}

impl AttemptDriver for HostSessionDriver<'_> {
    fn open_attempt(
        &mut self,
        run_dir: &Path,
        run_id: &str,
        attempt_id: &str,
        key: &str,
    ) -> Result<(), SessionLaunchError> {
        let host = self.exec.attempt_host().map_err(refusal)?;
        self.attempt = Some(open_attempt(OpenAttempt {
            run_dir: run_dir.to_path_buf(),
            run_id: run_id.into(),
            attempt_id: attempt_id.into(),
            unit_run_id: key.into(),
            terminal: true,
            cwd: self
                .request
                .working_checkout()
                .to_string_lossy()
                .into_owned(),
            host: Some(host),
            step_env: self.exec.step_env(),
            custody: false,
            lease_runtime_dir: self.request.runtime_dir.clone(),
            session: true,
        }));
        Ok(())
    }

    fn acquire_locks(&mut self) -> Result<(), SessionLaunchError> {
        let attempt = self.attempt.as_mut().ok_or_else(not_opened)?;
        let attempt_str = attempt
            .run_dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let assignment_dir = self.fgos_dir.join("assignments").join(&self.request.key);
        let locks = acquire_attempt_locks(AttemptLockRequest {
            fgos_dir: &self.fgos_dir,
            assignment_dir: &assignment_dir,
            attempt_str: &attempt_str,
            cwd: &self.request.project_root,
            mutating: false,
            custody: None,
            executor_id: Some(&self.executor_id),
            capability: Some("execute"),
        })
        .map_err(dispatch_refusal)?;
        attempt.locks = Some(locks);
        Ok(())
    }

    fn publish_intent(&mut self) -> Result<(), SessionLaunchError> {
        let attempt = self.attempt.as_mut().ok_or_else(not_opened)?;
        publish_attempt_intent(attempt, None)
            .map_err(|e| SessionLaunchError::new("error", format!("the attempt intent: {e}")))
    }

    fn lease_account(&mut self) -> Result<Lease, SessionLaunchError> {
        let attempt = self.attempt.as_mut().ok_or_else(not_opened)?;
        let runtime_dir = self.request.runtime_dir.as_deref();
        let accounts = self.exec.accounts_at(runtime_dir).map_err(refusal)?;
        let leased = lease_account_for_attempt(
            &accounts,
            self.exec.machine(),
            &LeaseRequest {
                cfg: &self.cfg,
                mechanism: Some("out-of-process"),
                effective_policy: &self.effective_policy,
                executor_id: &self.executor_id,
                pinned_invocation_id: self.pinned_invocation_id.as_deref(),
                pin: &self.pin,
                assignments_dir: &self.fgos_dir.join("assignments"),
                assignment_id: &self.request.key,
                run_id: &attempt.run_id,
                run_dir: &attempt.run_dir,
                repo_root: &self.request.project_root,
                run_is_dead: None,
                is_run_worker_alive: None,
                run_key: &self.request.key,
                now_ms: self.exec.now_ms(),
            },
            None,
        )
        .map_err(|e| SessionLaunchError::new("error", format!("the account lease: {e}")))?;
        if let Some(selection) = leased
            .selection
            .as_ref()
            .filter(|s| s.get("status").and_then(Value::as_str) == Some("refused"))
        {
            let field = |key: &str| selection.get(key).and_then(Value::as_str);
            return Ok(Lease::Refused {
                reason: field("reason").unwrap_or_default().to_string(),
                detail: field("detail")
                    .filter(|d| !d.is_empty())
                    .map(str::to_string),
                selection: selection.clone(),
            });
        }
        attempt.lease = leased.selection;
        self.evidence = leased.evidence;
        Ok(Lease::Selected)
    }

    fn renew_leased_login(&mut self, requirement: &Value) -> Result<(), SessionLaunchError> {
        let attempt = self.attempt.as_ref().ok_or_else(not_opened)?;
        self.provider_capacity = attempt.lease.as_ref().map(|selection| {
            renew_leased_login(
                selection,
                self.exec.renewal(),
                &self.cfg,
                &self.executor_id,
                self.pinned_invocation_id.as_deref(),
                requirement.get("mode").and_then(Value::as_str),
                self.request.runtime_dir.as_deref(),
                None,
            )
        });
        Ok(())
    }

    fn ask_seat(&mut self, seat: &SessionSeat) -> Result<(), SessionLaunchError> {
        let Some(persona) = lanes::head_persona_of(&seat.session) else {
            return Ok(());
        };
        let root = &self.request.project_root;
        let settings = self.exec.launch_settings(root).map_err(refusal)?;
        let Some(ceiling) = settings.lanes.ceiling else {
            return Ok(());
        };
        let project = lanes::project_of(root);
        lanes::ask_seat(
            &fgos_holder_lock::lock_root(),
            &fgos_holder_lock::state_root().0,
            &lanes::SeatRequest {
                project: &project,
                kind: persona,
                role: Some(&seat.role),
                attempt_id: &seat.attempt_id,
                ceiling,
                replaces: seat.replaces,
            },
        )
        .map_err(|e| match e {
            lanes::SeatError::Refused { why, .. } => {
                SessionLaunchError::new(POOL_FULL, format!("no seat for {}: {why}", seat.role))
            }
            lanes::SeatError::Unavailable(why) => SessionLaunchError::new("error", why),
        })
    }

    fn prepare_seat(&mut self, seat: &SessionSeat) -> Result<(), SessionLaunchError> {
        *self.seat_ports.seed.borrow_mut() = seat.seed.clone();
        let attempt = self.attempt.as_mut().ok_or_else(not_opened)?;
        let root = &self.request.project_root;
        let settings = self.exec.launch_settings(root).map_err(refusal)?;
        let launch_context = json!({
            "contract": "assignment-launch-context.v1",
            "kind": "session",
            "run": { "runId": seat.run_id, "assignmentId": seat.key, "attempt": 1 },
            "command": { "launchCommandId": seat.attempt_id },
            "session": { "role": seat.role },
        });
        let launch_env: Map<String, Value> = seat
            .launch_env
            .iter()
            .map(|(k, v)| (k.clone(), json!(v)))
            .collect();
        let request_socket = seat.request_socket.to_string_lossy().into_owned();
        let retain = crate::wiring::doctor::terminal::project_retain_failed_pane_ms(root);
        let input = SeatInput {
            cfg: &self.cfg,
            root,
            fgos_dir: &self.fgos_dir,
            executor_id: &self.executor_id,
            effective_policy: &self.effective_policy,
            pinned_invocation_id: self.pinned_invocation_id.as_deref(),
            requested_model: self.pin.get("model").and_then(Value::as_str),
            prompt: "",
            // A session has no round timeout: its ceiling bounds it.
            timeout_ms: 0,
            settings: &settings,
            capability: "execute",
            assignment_launch_context: &launch_context,
            provider_capacity: self.provider_capacity.as_ref(),
            provider_capacity_evidence: self.evidence.as_ref(),
            confinement_requirement: &seat.confinement_requirement,
            repo_root: self.request.working_checkout(),
            context_refs: None,
            dispatch_batch_key: Some(&seat.dispatch_batch_key),
            dispatch_batch_size: None,
            work_label: None,
            launch_env: Some(&launch_env),
            blind: false,
            mutating: false,
            case_context: None,
            session: Some(&seat.session),
            opening: Some(&seat.opening),
            display: seat.display.as_ref(),
            beside: seat.beside.as_deref(),
            ceiling_ms: Some(seat.ceiling_ms),
            request_socket: Some(request_socket.as_str()),
            retain_failed_pane_ms: Some(retain),
            depth: self.exec.dispatch_depth() as u64,
            replaces: seat.replaces,
        };
        let clock = self.exec.clock();
        let seated = prepare_attempt_seat(
            attempt,
            &input,
            &SeatHooks::default(),
            &self.seat_ports,
            &clock,
        )
        .map_err(refusal)?;
        self.envelope = Some(seated.envelope);
        Ok(())
    }

    fn start_and_bind(&mut self) -> Result<Bound, SessionLaunchError> {
        let attempt = self.attempt.as_mut().ok_or_else(not_opened)?;
        let envelope = self
            .envelope
            .as_ref()
            .ok_or_else(|| SessionLaunchError::new("error", "the seat has no envelope"))?;
        let endpoint = self.seat_ports.endpoint_env.borrow().clone();
        // The supervisor outlives this call: its child handle is dropped, never waited on or ended.
        let started = start_and_bind(attempt, envelope, &endpoint, None);
        // A failure after the handover says nothing of the supervisor: the head may still be starting.
        let handed_over = attempt.handed_over;
        let (binding, _supervisor) = started.map_err(|error| {
            let refused = refusal(error);
            match handed_over {
                true => refused.with("launchState", json!("unknown")),
                false => refused,
            }
        })?;
        Ok(match binding {
            Binding::Bound => Bound {
                state: "bound".into(),
                exit: None,
            },
            Binding::Exited { exit, .. } => Bound {
                state: "exited".into(),
                exit: exit.map(i64::from),
            },
            Binding::Unknown => Bound {
                state: "unknown".into(),
                exit: None,
            },
        })
    }

    fn adopt(&mut self, run_dir: &Path) {
        let run_dir = std::path::absolute(run_dir).unwrap_or_else(|_| run_dir.to_path_buf());
        // Adopt names its own failure in what it leaves on disk.
        let _ = self.exec.adopt().adopt(&run_dir);
    }

    fn handed_over(&self) -> bool {
        self.attempt.as_ref().is_some_and(|a| a.handed_over)
    }

    fn lease_selected(&self) -> bool {
        self.attempt
            .as_ref()
            .and_then(|a| a.lease.as_ref())
            .is_some_and(|l| l.get("status").and_then(Value::as_str) == Some("selected"))
    }

    fn release_lease(&mut self, run_id: &str) {
        if let Some(selection) = self.attempt.as_ref().and_then(|a| a.lease.as_ref()) {
            self.exec.give_back().release_provider_lease(
                selection,
                run_id,
                self.request.runtime_dir.as_deref(),
            );
        }
    }

    fn close(&mut self) {
        if let Some(attempt) = self.attempt.as_mut() {
            close_attempt(attempt, self.exec.give_back());
        }
    }
}

/// Validate that `workdir` is a registered linked worktree of `project_root`, not the project root itself.
fn validate_workdir(workdir: &Path, project_root: &Path) -> Result<(), SessionLaunchError> {
    let refuse = || {
        SessionLaunchError::new(
            "workdir-not-linked",
            format!(
                "workdir \"{}\" is not a linked worktree of the project",
                workdir.display()
            ),
        )
        .with("workdir", json!(workdir.display().to_string()))
    };
    let roots = super::machine::git_roots(workdir, false).map_err(|_| refuse())?;
    let workdir_canonical =
        std::fs::canonicalize(workdir).unwrap_or_else(|_| workdir.to_path_buf());
    let workdir_plain = fgos_process::path::plain_path(&workdir_canonical);
    let project_root_canonical =
        std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    let project_root_plain = fgos_process::path::plain_path(&project_root_canonical);
    if !roots.is_linked_worktree
        || roots.worktree_root != workdir_plain
        || roots.main_checkout_root != project_root_plain
    {
        return Err(refuse());
    }
    Ok(())
}

/// `launchSessionAttempt(request)`: start the session attempt of `request.key` on this machine and return once its
/// supervisor bound it. `route` is the pane route (the project's herdr route when `None`).
///
/// A seed the launch cannot resume for is refused `seed-failed` before anything is opened, never `invalid-request`:
/// the caller started the call, so a resume that cannot be seeded falls back to a fresh start with the handoff.
pub fn launch_session(
    request: &SessionRequest,
    attempt_host: AttemptHost,
    route: Option<Arc<dyn PaneRoute>>,
) -> Result<SessionPlacement, SessionLaunchError> {
    if let Some(seed) = &request.seed_session {
        let seed_failed = |why: String| SessionLaunchError::new("seed-failed", why);
        if !is_kept_session_dir(&super::machine::fgos_dir(&request.project_root), &seed.from) {
            return Err(seed_failed(format!(
                "seedSession.from \"{}\" is not a run's kept session folder (<fgos>/assignments/<assignment>/runs/<run>/protected/session)",
                seed.from.display()
            )));
        }
        if !is_cli_session_id(&seed.session_id) {
            return Err(seed_failed(format!(
                "seedSession.sessionId \"{}\" is not a CLI session id matching ^[A-Za-z0-9_-]{{1,128}}$",
                seed.session_id
            )));
        }
    }
    if let Some(workdir) = &request.workdir {
        validate_workdir(workdir, &request.project_root)?;
    }
    let exec = HostExecution::new(attempt_host, &json!({}))
        .map_err(|e| SessionLaunchError::new("error", e))?;
    let now_ms = exec.now_ms().max(0) as u128;
    let attempt_id = mint_attempt_id(now_ms).map_err(|e| {
        SessionLaunchError::new("error", format!("no random bytes for the attempt id: {e}"))
    })?;
    let fgos_dir = super::machine::fgos_dir(&request.project_root);
    let mut driver = HostSessionDriver::new(&exec, request, route);
    launch_session_attempt(
        &mut driver,
        &SessionLaunch {
            key: &request.key,
            role: &request.role,
            grant: &request.grant,
            opening: &request.opening,
            ceiling_ms: request.ceiling_ms,
            env: request.env.clone(),
            fgos_dir: &fgos_dir,
            beside: request.beside.as_deref(),
            display: request.display.clone(),
            attempt_id: &attempt_id,
            seed: request.seed_session.clone(),
            replaces: request.replaces,
        },
    )
}

/// Node's answer of `launchSessionAttempt`: `{ placement: { host, key }, runDir, attemptId }`, or for a refusal
/// `{ refused: { code, message, ...extra } }`, the fields its `SessionLaunchError` carries.
pub fn launched_json(launched: Result<SessionPlacement, SessionLaunchError>) -> Value {
    match launched {
        Ok(placement) => json!({
            "placement": { "host": placement.host, "key": placement.key },
            "runDir": placement.run_dir,
            "attemptId": placement.attempt_id,
        }),
        Err(error) => {
            let mut refused = Map::new();
            for (key, value) in error.extra {
                refused.insert(key, value);
            }
            refused.insert("code".into(), json!(error.code));
            refused.insert("message".into(), json!(error.message));
            json!({ "refused": refused })
        }
    }
}
