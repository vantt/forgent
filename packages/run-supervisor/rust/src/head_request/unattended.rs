//! A release nobody waits for: the same rule, ports, lock, gate seat and ticket as a head's `release run`, run by the
//! keeper's release job in its own process, so no head has to stay alive for it. It reports only through its return
//! value; nothing is written to the owner.
use super::*;
use fgos_session_host::release::{
    order, run, FailedRun, Order, Outcome as Release, ReleasePorts, RunOptions,
};

/// The role on the gate seat of an unattended run; a head's role always starts `head:`.
pub(super) const ROLE: &str = "keeper";

/// The ticket folder of unattended runs under `.fgos/runtime/head-tickets`.
const FOLDER: &str = "keeper";

/// What a release job runs with.
pub struct Unattended {
    /// The main checkout.
    pub root: PathBuf,
    /// The fgos host that answers the config and lock reads.
    pub host_bin: String,
    /// The environment the recipe argvs inherit.
    pub environment: BTreeMap<String, String>,
    pub lock_root: PathBuf,
    pub log: Box<dyn Fn(&str) + Send + Sync>,
}

/// How a request was served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Served {
    /// The open requests are answered: a release was applied, or there is nothing new to release.
    Done { outcome: &'static str },
    /// Nothing ran to an end and nothing failed: the requests stay open.
    Later { why: &'static str },
    /// The release needs someone: `subject` is the ticket id (`release:<code>:<tip>` when no run was made).
    Failed { subject: String, reason: String },
}

/// Serves an open release request, once. The caller has seen at least one request.
pub fn release_on_request(input: Unattended) -> Result<Served, String> {
    let id = format!(
        "keeper-release-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis())
    );
    let Some(_lock) =
        ReleaseLock::take(&input.root).map_err(|e| format!("the release lock: {e}"))?
    else {
        return Ok(Served::Later {
            why: "release-in-progress",
        });
    };
    let dir = input.root.join(".fgos/runtime/head-tickets").join(FOLDER);
    std::fs::create_dir_all(&dir).map_err(|e| format!("the ticket directory: {e}"))?;
    let file = dir.join(format!("{id}.json"));
    let ports = HostRelease {
        cfg: Arc::new(config(input)),
        request: Request {
            id: id.clone(),
            verb: RELEASE_VERB.to_string(),
            args: json!({}),
        },
        log_file: dir.join(format!("{id}.log")),
        tried: Mutex::new(None),
        seat: std::sync::atomic::AtomicU64::new(0),
    };
    let mut state = ports.state()?;
    // The lock is free, so a run still recorded as running died: its commit counts as failed, never retried blindly.
    if let Some(dead) = state.as_object_mut().and_then(|s| s.remove("running")) {
        if dead["commit"] != state["released"] {
            let ticket = dead["ticket"].as_str().unwrap_or("unknown").to_string();
            let step = state["step"].as_str().map_or(String::new(), |step| {
                format!("; it stopped while {step}, so `release run --rollback` may be needed")
            });
            state["failed"] =
                json!({"commit": dead["commit"], "code": "runner-gone", "ticket": ticket});
            ports.write_state(&state)?;
            return Ok(Served::Failed {
                reason: format!(
                    "release run {ticket} ended runner-gone on commit {}{step}",
                    dead["commit"].as_str().unwrap_or("unknown")
                ),
                subject: ticket,
            });
        }
        ports.write_state(&state)?;
    }
    let failed = state["failed"]["commit"].as_str().map(|commit| FailedRun {
        commit,
        checks: state["failed"]["code"] == "checks-failed",
    });
    let tip = match order(&ports, failed) {
        Order::NothingNew => {
            return Ok(Served::Done {
                outcome: "nothing-new",
            })
        }
        Order::Later(why) => return Ok(Served::Later { why }),
        Order::Unrunnable { code, detail } => {
            let tip = ports.trunk_tip().unwrap_or_default();
            return Ok(Served::Failed {
                subject: format!("release:{code}:{tip}"),
                reason: format!("no release was started ({code}): {detail}"),
            });
        }
        Order::Start { tip } => tip,
    };
    let Some(runner) = fgos_process::facts::self_identity().map(|t| t.to_record().to_json()) else {
        return Err("the job's own process identity is not readable".to_string());
    };
    let mut ticket = json!({
        "id": id, "verb": RELEASE_VERB, "state": "running", "runner": runner,
        "startedAt": utc_now_iso(), "cwd": ports.cfg.cwd,
    });
    write_ticket(&file, &ticket, true).map_err(|e| format!("the ticket was not written: {e}"))?;
    let log = &ports.cfg.log;
    let gate = match ports.take_gate(GateCaller::Run, &file, &ticket) {
        Ok(gate) => gate,
        Err((code, detail)) => {
            ticket["state"] = json!("failed");
            ticket["endedAt"] = json!(utc_now_iso());
            ticket["code"] = json!(code);
            ticket["message"] = json!(loggable_detail(&detail));
            store_final_ticket(&file, &ticket, &**log);
            return Ok(Served::Later { why: code });
        }
    };
    state["running"] = json!({"commit": tip, "ticket": id});
    ports.write_state(&state)?;
    ports.reap_leftovers();
    let report = run(&ports, RunOptions::default());
    drop(gate);

    let result = report.to_value();
    let code = report.outcome.code();
    let answered = matches!(report.outcome, Release::Released | Release::NothingNew);
    ticket["state"] = json!(if answered { "done" } else { "failed" });
    ticket["endedAt"] = json!(utc_now_iso());
    if !answered {
        ticket["code"] = json!(code);
    }
    ticket["result"] = result.clone();
    store_final_ticket(&file, &ticket, &**log);

    let tried = ports
        .tried
        .lock()
        .ok()
        .and_then(|tried| tried.clone())
        .unwrap_or(tip);
    let later = match &report.outcome {
        Release::LandInProgress { .. } => Some("land-in-progress"),
        Release::Failed {
            code: "lock-unreadable",
            ..
        } => Some("lock-unreadable"),
        _ => None,
    };
    let mut state = ports.state()?;
    if let Some(state) = state.as_object_mut() {
        state.remove("running");
    }
    if !answered && later.is_none() {
        state["failed"] = json!({"commit": tried, "code": code, "ticket": id});
    }
    ports.write_state(&state)?;
    Ok(match later {
        Some(why) => Served::Later { why },
        None if answered => Served::Done { outcome: code },
        None => Served::Failed {
            reason: format!(
                "release run {id} ended {code} on commit {tried}: {result}; log {}",
                ports.log_file.display()
            ),
            subject: id,
        },
    })
}

/// The serving configuration of a run with no socket and no head: only what the release ports read is real, and
/// every head-only port refuses.
fn config(input: Unattended) -> Config {
    let none = || PublishRefusal {
        code: "not-a-head".to_string(),
        detail: "an unattended release serves no head".to_string(),
    };
    let no_hold = || HoldError {
        code: "not-a-head".to_string(),
        detail: "an unattended release serves no head".to_string(),
    };
    Config {
        run_dir: input.root.clone(),
        host_bin: input.host_bin,
        request_host_bin: None,
        check_records: Arc::new(crate::route::NoCheckRecords),
        cwd: input.root.clone(),
        worktree: None,
        project_root: input.root,
        env: input.environment,
        lock_root: input.lock_root,
        persona: ROLE.to_string(),
        role: ROLE.to_string(),
        machine_name: "this machine".to_string(),
        writes: Vec::new(),
        verb_timeout: VERB_TIMEOUT,
        busy_wait: BusyWait::real(),
        holds_role: Box::new(move || Err(no_hold())),
        pending_rotation: Box::new(|| Ok(None)),
        registered: Box::new(move || Err(no_hold())),
        take_role: Box::new(move |_| Err(no_hold())),
        bind_session: Box::new(move |_, _| Err(no_hold())),
        caller_under_gate: Box::new(move |_| Err(no_hold())),
        catch_up: Box::new(|_| Ok(())),
        path_clean: Box::new(move |_, _| Err(none())),
        path_oid: Box::new(move |_, _| Err(none())),
        publish_write: Box::new(move |_, _| Err(none())),
        save_commit: Box::new(move |_, _, _| Err(none())),
        log: input.log,
    }
}
