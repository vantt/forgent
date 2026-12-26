//! `session stop`: the end of a head session on purpose (was `src/session-host/head-stop.mjs`).
//!
//! The live head of one persona-name, or the live lead holding a short role `lead:<LANE>`, is ended through its own
//! run supervisor, its pane retired, and `retiredAt` (RFC 3339) written into the lineage's `placement.json`; the
//! head-state source answers `retired` from that field, and the next `session start` replaces the file. A plain pane
//! close is refused while an agent is the pane's foreground (session-host spec section 8.2), so a head ends the way
//! a rotation ends the old head: its supervisor is asked to stop it (`cancel-requested.json`), or, when that
//! supervisor is gone or can no longer answer, the run supervisor's `end_dead_attempt` door ends the attempt for a
//! cause it re-proves. Who may ask is the request route's rule; this is only the effect.
//!
//! `retiredAt` is written first, before anything that can end the caller (a head stopping its own role), and is put
//! back only while nothing was asked of the head. A sleep (`--reason sleep`) needs `--wake-at`, stamps its wake,
//! plan, phase, context fraction and CLI session in that same first write, and writes its handoff before the stop is
//! asked; a handoff that cannot be written puts the record back and ends nothing.

use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use fgos_session_host::placement;
use fgos_session_host::rotation::conversation::Talk;
use fgos_session_host::rotation::handoff_writer::{self, HandoffContent, HandoffWrite};

use super::{check_head_args, head_role, lineage_of, HeadRefusal};

/// What `session stop` was asked.
#[derive(Debug, Clone, Default)]
pub struct StopArgs {
    pub persona: Option<String>,
    pub name: Option<String>,
    /// A lead's short role (`lead:<LANE>`), instead of a persona and name.
    pub role: Option<String>,
    pub reason: Option<String>,
    pub wake_at: Option<String>,
    pub plan: Option<String>,
    pub phase: Option<String>,
}

fn plan_of(root: &Path, persona: &str, name: &str) -> Option<String> {
    crate::wiring::head_relay::plan_of_head(root, persona, name).ok()
}

/// Whether the worktree `name` is one a lead makes for the plan `dir`: `<dir>-plan` or `<dir>-pNN`.
fn plan_worktree(dir: &str, name: &str) -> bool {
    name.strip_prefix(dir)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|rest| {
            rest == "plan"
                || rest
                    .strip_prefix('p')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
}

/// What the stop needs from the machine; [`HostStop`] is the real one.
pub trait StopPorts {
    /// Identity's record of the live holder of `role`, or `None`.
    fn holder(&self, role: &str) -> Result<Option<Value>, HeadRefusal>;
    fn now_ms(&self) -> i64;
    /// `sessionRotation.keep`: how many handoffs a lineage keeps.
    fn keep(&self) -> Result<usize, String>;
    /// The talk with a person, kept for the head that is opened next.
    fn talk(&self, _persona: &str, _name: &str) -> Option<Talk> {
        None
    }
    /// Whether the attempt's run supervisor is not proven dead.
    fn supervisor_alive(&self, run_dir: &Path) -> bool;
    /// The `end_dead_attempt` door's answer for `cause` (`None`: the supervisor is dead).
    fn end_attempt(&self, run_dir: &Path, cause: Option<&str>) -> Value;
    /// Publishes the stop request the attempt's supervisor polls; false when none could be written.
    fn request_stop(&self, run_dir: &Path) -> bool;
    fn closed(&self, run_dir: &Path) -> bool;
    /// How long a requested stop is waited for, and the pause between looks.
    fn close_wait(&self) -> (Duration, Duration);
    /// Whether the plan of the lead or planner `name` is done or withdrawn, so no successor takes the role over.
    /// An answer that cannot be read is `false`: doubt keeps the build.
    fn work_ended(&self, persona: &str, name: &str) -> bool;
    /// Frees the build output of a role that is over: its head build directory and that of its worktrees.
    fn free_builds(&self, role: &str, head: Option<(&str, &str)>, holder: Option<&Value>);
    /// Closes the head's pane.
    fn retire(&self, key: &str, run_dir: Option<&Path>) -> Result<(), String>;
    /// Ends the agent process Identity recorded for the stopped holder, when it is still that exact process: a run
    /// that closed can leave its agent alive and holding the role, so a wake would only front it.
    fn end_cli(&self, holder: &Value);
}

/// The machine's own ports.
pub struct HostStop<'a> {
    pub root: &'a Path,
}

/// How long a requested stop is waited for before the stop wait is the cause the attempt is ended for.
const CLOSE_WAIT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(100);

impl StopPorts for HostStop<'_> {
    fn holder(&self, role: &str) -> Result<Option<Value>, HeadRefusal> {
        super::identity_holder(role)
    }
    fn talk(&self, persona: &str, name: &str) -> Option<Talk> {
        crate::wiring::conversation::recall(self.root, persona, name)
    }
    fn now_ms(&self) -> i64 {
        super::now_ms()
    }
    fn keep(&self) -> Result<usize, String> {
        let section = super::rotation_section(self.root)?;
        section
            .get("keep")
            .and_then(Value::as_u64)
            .map(|k| k as usize)
            .ok_or_else(|| "sessionRotation.keep is not a count".to_owned())
    }
    fn supervisor_alive(&self, run_dir: &Path) -> bool {
        use crate::wiring::observe_sources::head_state::{HeadFacts, HostHeadFacts};
        HostHeadFacts.supervisor_alive(run_dir)
    }
    fn end_attempt(&self, run_dir: &Path, cause: Option<&str>) -> Value {
        fgos_run_supervisor::controller::scope::end_dead_attempt(run_dir, cause)
    }
    fn request_stop(&self, run_dir: &Path) -> bool {
        fgos_run_supervisor::controller::cancel::request_cancel(run_dir, "session-stop")
    }
    fn closed(&self, run_dir: &Path) -> bool {
        run_dir.join("closed.json").exists()
    }
    fn close_wait(&self) -> (Duration, Duration) {
        (CLOSE_WAIT, POLL)
    }
    fn work_ended(&self, persona: &str, name: &str) -> bool {
        let Some(dir) = plan_of(self.root, persona, name) else {
            return false;
        };
        crate::wiring::backlog_host::view(self.root, "session-stop")
            .ok()
            .and_then(|view| view.artifacts.get(&format!("plan:{dir}"))?.status.clone())
            .is_some_and(|status| matches!(status.as_str(), "done" | "withdrawn"))
    }
    fn free_builds(&self, role: &str, head: Option<(&str, &str)>, holder: Option<&Value>) {
        let main = fgos_git::main_checkout_root(self.root)
            .ok()
            .flatten()
            .unwrap_or_else(|| self.root.to_path_buf());
        let linked = fgos_run_supervisor::head_request::linked_worktree_roots(&main);
        let real = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let cwd = holder
            .and_then(|h| h["clone"].as_str())
            .map(|c| real(Path::new(c)));
        let plan = head
            .filter(|(persona, _)| *persona == "lead")
            .and_then(|(persona, name)| plan_of(self.root, persona, name));
        let own: Vec<std::path::PathBuf> = linked
            .into_iter()
            .filter(|worktree| {
                let name = worktree.file_name().and_then(|n| n.to_str()).unwrap_or("");
                cwd.as_ref().is_some_and(|cwd| *cwd == real(worktree))
                    || plan.as_deref().is_some_and(|dir| plan_worktree(dir, name))
            })
            .collect();
        let dir = fgos_execution_engine::confinement::policy::head_cargo_target_name(role);
        crate::wiring::worktree::free_role_builds(&main, dir.as_deref(), &own);
    }
    fn retire(&self, key: &str, run_dir: Option<&Path>) -> Result<(), String> {
        let placement: fgos_session_host::Placement =
            serde_json::from_value(json!({ "host": "terminal", "key": key }))
                .map_err(|e| e.to_string())?;
        let backend =
            fgos_run_supervisor::terminal_slot::Backend::from_env(run_dir.unwrap_or(Path::new("")));
        let core = backend.core();
        match (fgos_session_host::SessionHost { panes: &core })
            .retire(&placement, fgos_session_host::Retirement::Close)
        {
            fgos_session_host::RetireAnswer::Retired => Ok(()),
            fgos_session_host::RetireAnswer::Refused(r) => Err(super::host_refusal(&r)),
        }
    }
    fn end_cli(&self, holder: &Value) {
        let cli = &holder["ids"]["cliSession"];
        let record = fgos_process::facts::Record {
            pid: cli["pid"]
                .as_u64()
                .and_then(|p| u32::try_from(p).ok())
                .map(fgos_process::ProcId),
            start_time: cli["startTime"].as_str().map(str::to_owned),
            ..Default::default()
        };
        // Identity-checked: a reused pid or an already gone process is left alone.
        let _ = fgos_process::control::signal_record_group(
            &record,
            fgos_process::control::Signal::Term,
        );
    }
}

/// The reason `session finish` stops its own head with: its role is over.
const FINISHED: &str = "finished";

/// Whether the stop ends the role for good. A sleep has a successor, and so does a stop of a head whose work goes on
/// (a restart, a wake); only a finished session and a lead or planner of ended work have none.
fn role_over(args: &StopArgs, head: Option<&(String, String)>, ports: &dyn StopPorts) -> bool {
    match args.reason.as_deref() {
        Some("sleep") => false,
        Some(FINISHED) => true,
        _ => head.is_some_and(|(persona, name)| {
            matches!(persona.as_str(), "lead" | "planner") && ports.work_ended(persona, name)
        }),
    }
}

/// Refusals of the `request-socket-unbound` cause that only say the socket cannot be proven lost: the head is asked
/// and waited for. A missing binding is the same: a live supervisor with no readable binding is asked, as before.
const SOCKET_NOT_LOST: &[&str] = &[
    "request-socket-bound",
    "request-socket-start-window",
    "socket-table-unavailable",
    "no-request-socket",
    "no-binding",
];

/// RFC 3339 with an explicit offset and a real calendar date (no February 30).
pub fn valid_wake_at(value: &str) -> bool {
    let b = value.as_bytes();
    let digits = |r: std::ops::Range<usize>| {
        b.get(r.clone())
            .is_some_and(|s| s.iter().all(u8::is_ascii_digit))
    };
    if b.len() < 20
        || !digits(0..4)
        || b[4] != b'-'
        || !digits(5..7)
        || b[7] != b'-'
        || !digits(8..10)
        || !matches!(b[10], b'T' | b't')
        || !digits(11..13)
        || b[13] != b':'
        || !digits(14..16)
        || b[16] != b':'
        || !digits(17..19)
    {
        return false;
    }
    let mut rest = &value[19..];
    if let Some(fraction) = rest.strip_prefix('.') {
        let n = fraction.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            return false;
        }
        rest = &fraction[n..];
    }
    let offset_ok = match rest.as_bytes() {
        [b'Z' | b'z'] => true,
        [b'+' | b'-', h1, h2, b':', m1, m2]
            if [h1, h2, m1, m2].iter().all(|c| c.is_ascii_digit()) =>
        {
            let n = |a: u8, b: u8| (a - b'0') * 10 + (b - b'0');
            n(*h1, *h2) < 24 && n(*m1, *m2) < 60
        }
        _ => false,
    };
    let n = |r: std::ops::Range<usize>| value[r].parse::<u32>().unwrap_or(99);
    offset_ok
        && n(11..13) < 24
        && n(14..16) < 60
        && n(17..19) < 60
        && fgos_host_runtime::civil_time::parse_date_midnight_millis(&value[..10]).is_some()
}

/// The newest context fraction the lineage's stop trace recorded, or `None`.
fn latest_context_fraction(lineage: &Path) -> Option<f64> {
    let text = std::fs::read_to_string(lineage.join("stop-trace.jsonl")).ok()?;
    text.lines().rev().find_map(|line| {
        serde_json::from_str::<Value>(line)
            .ok()?
            .get("fraction")?
            .as_f64()
            .filter(|f| f.is_finite() && *f >= 0.0)
    })
}

fn is_short_lead_role(role: &str) -> bool {
    role.strip_prefix("lead:").is_some_and(|lane| {
        (1..=64).contains(&lane.len())
            && lane
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}

fn check_plan(plan: &str) -> bool {
    plan.starts_with("plans/")
        && !plan.contains('\\')
        && !plan.chars().any(char::is_whitespace)
        && plan.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

/// Checks the call before anything is read.
pub fn check(args: &StopArgs) -> Result<(), HeadRefusal> {
    let sleeping = args.reason.as_deref() == Some("sleep");
    let wake_ok = args.wake_at.as_deref().is_some_and(valid_wake_at);
    if (sleeping && !wake_ok) || (!sleeping && args.wake_at.is_some()) {
        return Err(HeadRefusal::new(
            "wake-at-invalid",
            "sleep requires --wake-at <RFC 3339>; --wake-at is only valid with --reason sleep",
        ));
    }
    if !sleeping && (args.plan.is_some() || args.phase.is_some()) {
        return Err(HeadRefusal::new(
            "bad-args",
            "--plan and --phase are only valid with --reason sleep",
        ));
    }
    if args.plan.as_deref().is_some_and(|p| !check_plan(p)) {
        return Err(HeadRefusal::new(
            "bad-args",
            "plan must be a project-relative plans directory",
        ));
    }
    if args
        .phase
        .as_deref()
        .is_some_and(|p| p.len() != 2 || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(HeadRefusal::new(
            "bad-args",
            "phase must be two digits (NN)",
        ));
    }
    match (&args.role, &args.persona, &args.name) {
        (Some(role), None, None) if is_short_lead_role(role) => Ok(()),
        (Some(role), None, None) => Err(HeadRefusal::new(
            "bad-role",
            format!(
                "a role stopped by name must be a lead's short role (lead:<LANE>), got {}",
                Value::from(role.as_str())
            ),
        )),
        (Some(_), _, _) => Err(HeadRefusal::new(
            "bad-args",
            "session stop --role <lead:LANE> takes no persona and no --name",
        )),
        (None, Some(persona), Some(name)) => check_head_args(persona, name, None),
        (None, None, _) => Err(HeadRefusal::new(
            "bad-args",
            "session stop requires a persona: fgos session stop <persona> --name <name>",
        )),
        (None, Some(_), None) => Err(HeadRefusal::new(
            "bad-args",
            "session stop requires --name <name>",
        )),
    }
}

/// Stops the head `args` names. Answers `{ stopped: true }`, or `{ stopped: false, reason }` (`not-live`: no live
/// session holds the role; `no-supervisor`: a lead with no lineage run directory, whose pane is never closed plain).
pub fn stop(root: &Path, args: &StopArgs, ports: &dyn StopPorts) -> Result<Value, HeadRefusal> {
    check(args)?;
    let sleeping = args.reason.as_deref() == Some("sleep");
    let role = match &args.role {
        Some(role) => role.clone(),
        None => head_role(
            args.persona.as_deref().unwrap_or_default(),
            args.name.as_deref().unwrap_or_default(),
        ),
    };
    let named = args.persona.clone().zip(args.name.clone());
    let free = |head: Option<&(String, String)>, holder: Option<&Value>| {
        if role_over(args, head, ports) {
            let head = head.map(|(p, n)| (p.as_str(), n.as_str()));
            ports.free_builds(&role, head, holder);
        }
    };
    let Some(holder) = ports.holder(&role)? else {
        // A head that ended by itself still left its build behind.
        free(named.as_ref(), None);
        return Ok(json!({ "stopped": false, "reason": "not-live" }));
    };
    // The lineage: the persona-name named, or the head a short role's Identity record names.
    let head = match (&args.persona, &args.name) {
        (Some(persona), Some(name)) => Some((persona.clone(), name.clone())),
        _ => {
            let ids = &holder["ids"]["head"];
            match (ids["persona"].as_str(), ids["name"].as_str()) {
                (Some(p), Some(n)) if !p.is_empty() && !n.is_empty() => {
                    Some((p.to_owned(), n.to_owned()))
                }
                _ => None,
            }
        }
    };
    let lineage = match &head {
        Some((persona, name)) => Some(lineage_of(root, persona, name)?),
        None => None,
    };
    let record = match &lineage {
        Some(dir) => {
            placement::read(dir).map_err(|e| HeadRefusal::new("stop-not-ended", e.to_string()))?
        }
        None => None,
    };
    let run_dir = record
        .as_ref()
        .and_then(|r| r["runDir"].as_str())
        .filter(|d| !d.is_empty())
        .map(std::path::PathBuf::from);
    let (Some(lineage), Some(record)) = (lineage, record) else {
        let reason = if args.role.is_some() {
            "no-supervisor"
        } else {
            "not-live"
        };
        return Ok(json!({ "stopped": false, "reason": reason }));
    };
    if args.role.is_some() && run_dir.is_none() {
        return Ok(json!({ "stopped": false, "reason": "no-supervisor" }));
    }
    let key = record["placement"]["key"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let now = ports.now_ms();
    let cli_session = holder["ids"]["cliSession"]["id"]
        .as_str()
        .map(str::to_owned);
    let mut stamped = record.clone();
    stamped["retiredAt"] = json!(super::iso(now));
    if let Some(reason) = &args.reason {
        stamped["retiredReason"] = json!(reason.chars().take(200).collect::<String>());
    }
    if sleeping {
        stamped["wakeAt"] = json!(args.wake_at);
        stamped["plan"] = json!(args.plan);
        stamped["phase"] = json!(args.phase);
        stamped["contextFraction"] = json!(latest_context_fraction(&lineage));
        stamped["cliSessionId"] = json!(cli_session);
    }
    let write = |r: &Value| {
        placement::write(&lineage, r).map_err(|e| HeadRefusal::new("stop-not-ended", e.to_string()))
    };
    write(&stamped)?;
    // Only while nothing was asked of the head is the stamp put back: once a stop is asked, it may end at any moment.
    let mut requested = false;
    let outcome = (|| -> Result<(), HeadRefusal> {
        // Read while the session still exists: a head that is switched off leaves its talk behind.
        if let Some((persona, name)) = head.as_ref().filter(|_| !sleeping) {
            ports.talk(persona, name);
        }
        if sleeping {
            let (persona, name) = head.clone().unwrap_or_default();
            write_sleep_handoff(
                root,
                &persona,
                &name,
                cli_session.as_deref().unwrap_or(&key),
                now,
                args,
                ports,
            )
            .map_err(|why| {
                HeadRefusal::new(
                    "handoff-not-written",
                    format!("{role} cannot sleep without its handoff: {why}"),
                )
            })?;
        }
        if let Some(run_dir) = &run_dir {
            end_head(&role, run_dir, ports, &mut requested)?;
        }
        ports.retire(&key, run_dir.as_deref()).map_err(|why| {
            HeadRefusal::new(
                "retire-refused",
                format!("{role} could not be closed: {why}"),
            )
        })?;
        free(head.as_ref(), Some(&holder));
        // Last, because a head stopping its own role ends here.
        if run_dir.is_some() {
            ports.end_cli(&holder);
        }
        Ok(())
    })();
    if let Err(refusal) = outcome {
        if !requested {
            let _ = write(&record);
        }
        return Err(refusal);
    }
    Ok(json!({ "stopped": true }))
}

fn write_sleep_handoff(
    root: &Path,
    persona: &str,
    name: &str,
    session_id: &str,
    now: i64,
    args: &StopArgs,
    ports: &dyn StopPorts,
) -> Result<(), String> {
    let keep = ports.keep()?;
    let portfolio = args
        .plan
        .iter()
        .map(|plan| format!("{plan}/plan.md"))
        .collect();
    handoff_writer::write_handoff(
        &root.join(".fgos"),
        &HandoffWrite {
            persona,
            name,
            session_id,
            rotate: "sleep",
            keep,
            now_ms: now,
            content: HandoffContent {
                portfolio,
                plan: args.plan.clone(),
                phase: args.phase.clone(),
                wake_at: args.wake_at.clone(),
                talk: ports.talk(persona, name),
                ..Default::default()
            },
        },
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

/// Ends the attempt in `run_dir`: through its live supervisor (asked to stop, then waited for), or through the
/// `end_dead_attempt` door for a cause it re-proves. `requested` is set once something may have been signalled.
fn end_head(
    role: &str,
    run_dir: &Path,
    ports: &dyn StopPorts,
    requested: &mut bool,
) -> Result<(), HeadRefusal> {
    if !ports.supervisor_alive(run_dir) {
        return end_through(role, run_dir, ports, requested, None, &[]).map(|_| ());
    }
    // A live supervisor whose request socket is gone can never answer a stop request; the door reads the kernel's
    // bound-socket table (never a connect) and ends the attempt only when it proves the socket unbound.
    if end_through(
        role,
        run_dir,
        ports,
        requested,
        Some("request-socket-unbound"),
        SOCKET_NOT_LOST,
    )?
    .is_none()
    {
        return Ok(());
    }
    if !ports.request_stop(run_dir) {
        return Err(HeadRefusal::new(
            "stop-not-ended",
            format!(
                "{role} could not be asked to stop: no stop request could be written for {}",
                run_dir.display()
            ),
        ));
    }
    *requested = true;
    let (wait, poll) = ports.close_wait();
    let until = std::time::Instant::now() + wait;
    while !ports.closed(run_dir) && std::time::Instant::now() < until {
        std::thread::sleep(poll);
    }
    if !ports.closed(run_dir) {
        // The wait ran out: the door ends the attempt once the request has stood past the stop wait.
        end_through(
            role,
            run_dir,
            ports,
            requested,
            Some("stop-wait-expired"),
            &[],
        )?;
    }
    Ok(())
}

/// Ends the attempt through the door with `cause` named; the door re-proves it. Answers the refusal code when the
/// door ended nothing and the code is one of `fallback`, for the caller to fall back on.
fn end_through(
    role: &str,
    run_dir: &Path,
    ports: &dyn StopPorts,
    requested: &mut bool,
    cause: Option<&str>,
    fallback: &[&str],
) -> Result<Option<String>, HeadRefusal> {
    let not_ended = |why: String| HeadRefusal::new("stop-not-ended", why);
    let answer = ports.end_attempt(run_dir, cause);
    if let Some(refused) = answer.get("refused").filter(|r| !r.is_null()) {
        let code = refused["code"].as_str().unwrap_or("refused").to_owned();
        if fallback.contains(&code.as_str()) {
            return Ok(Some(code));
        }
        // Only `domain-not-ended` signalled the scope and its gate; every other refusal signalled nothing.
        if code == "domain-not-ended" {
            *requested = true;
        }
        return Err(not_ended(format!(
            "{role} could not be ended: {code} ({})",
            refused["message"].as_str().unwrap_or_default()
        )));
    }
    *requested = true;
    let state = answer["adopt"]["state"].as_str().unwrap_or_default();
    if state != "closed" && !ports.closed(run_dir) {
        let why = answer["adopt"]["reason"]
            .as_str()
            .map(|r| format!(" ({r})"))
            .unwrap_or_default();
        return Err(not_ended(format!(
            "{role} did not close: adopt answered {state}{why}"
        )));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn a_wake_instant_needs_an_offset_and_a_real_calendar_date() {
        for good in [
            "2026-12-16T00:00:00Z",
            "2026-12-16t00:00:00.5+07:00",
            "2028-02-29T23:59:59-23:59",
        ] {
            assert!(valid_wake_at(good), "{good}");
        }
        for bad in [
            "2026-12-16T00:00:00",
            "2026-02-30T00:00:00Z",
            "2026-12-16T24:00:00Z",
            "2026-12-16T00:00:00+24:00",
            "2026-12-16T00:00:00.Z",
            "tomorrow",
        ] {
            assert!(!valid_wake_at(bad), "{bad}");
        }
    }

    struct Fake {
        holder: Option<Value>,
        alive: bool,
        answers: RefCell<Vec<Value>>,
        causes: RefCell<Vec<Option<String>>>,
        closed: RefCell<bool>,
        asked: RefCell<bool>,
        retired: RefCell<Vec<String>>,
        cli_ended: RefCell<u32>,
        retire_fails: bool,
        work_ended: bool,
        freed: RefCell<Vec<String>>,
    }

    impl Fake {
        fn new(holder: Option<Value>) -> Self {
            Fake {
                holder,
                alive: true,
                answers: RefCell::new(vec![]),
                causes: RefCell::new(vec![]),
                closed: RefCell::new(false),
                asked: RefCell::new(false),
                retired: RefCell::new(vec![]),
                cli_ended: RefCell::new(0),
                retire_fails: false,
                work_ended: false,
                freed: RefCell::new(vec![]),
            }
        }
    }

    impl StopPorts for Fake {
        fn holder(&self, _: &str) -> Result<Option<Value>, HeadRefusal> {
            Ok(self.holder.clone())
        }
        fn now_ms(&self) -> i64 {
            1_797_296_523_004
        }
        fn keep(&self) -> Result<usize, String> {
            Ok(10)
        }
        fn supervisor_alive(&self, _: &Path) -> bool {
            self.alive
        }
        fn end_attempt(&self, _: &Path, cause: Option<&str>) -> Value {
            self.causes.borrow_mut().push(cause.map(str::to_owned));
            let answer = self.answers.borrow_mut().remove(0);
            if answer.get("adopt").is_some() {
                *self.closed.borrow_mut() = true;
            }
            answer
        }
        fn request_stop(&self, _: &Path) -> bool {
            *self.asked.borrow_mut() = true;
            *self.closed.borrow_mut() = true;
            true
        }
        fn closed(&self, _: &Path) -> bool {
            *self.closed.borrow()
        }
        fn close_wait(&self) -> (Duration, Duration) {
            (Duration::ZERO, Duration::ZERO)
        }
        fn work_ended(&self, _: &str, _: &str) -> bool {
            self.work_ended
        }
        fn free_builds(&self, role: &str, _: Option<(&str, &str)>, _: Option<&Value>) {
            self.freed.borrow_mut().push(role.to_owned());
        }
        fn retire(&self, key: &str, _: Option<&Path>) -> Result<(), String> {
            if self.retire_fails {
                return Err("pane-busy".into());
            }
            self.retired.borrow_mut().push(key.to_owned());
            Ok(())
        }
        fn end_cli(&self, _: &Value) {
            *self.cli_ended.borrow_mut() += 1;
        }
    }

    fn root(tag: &str) -> std::path::PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("head-stop-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn placed(root: &Path, persona: &str, name: &str, run_dir: Option<&str>) -> Value {
        let mut record = json!({"role": head_role(persona, name), "gen": 1, "persona": persona,
            "placement": {"host": "terminal", "key": format!("head-{persona}-{name}-1")}, "startedAt": "2026-12-15T00:00:00.000Z"});
        if let Some(run_dir) = run_dir {
            record["runDir"] = json!(run_dir);
        }
        placement::write(&lineage_of(root, persona, name).unwrap(), &record).unwrap();
        record
    }

    fn args(persona: &str, name: &str) -> StopArgs {
        StopArgs {
            persona: Some(persona.into()),
            name: Some(name.into()),
            ..Default::default()
        }
    }

    // Why no existing test proves it: no stop case asked what becomes of the head's build.
    #[test]
    fn only_a_stop_with_no_successor_frees_the_head_build() {
        let freed = |persona: &str, reason: Option<&str>, work_ended: bool| {
            let root = root(&format!(
                "freed-{persona}-{}-{work_ended}",
                reason.unwrap_or("none")
            ));
            placed(&root, persona, "a", None);
            let mut fake = Fake::new(Some(json!({"id": "s1"})));
            fake.work_ended = work_ended;
            let args = StopArgs {
                reason: reason.map(str::to_owned),
                wake_at: (reason == Some("sleep")).then(|| "2026-12-16T00:00:00Z".to_owned()),
                ..args(persona, "a")
            };
            stop(&root, &args, &fake).unwrap();
            let freed = !fake.freed.borrow().is_empty();
            freed
        };
        assert!(freed("shaper", Some("finished"), false));
        assert!(freed("lead", None, true));
        assert!(freed("planner", Some("idle"), true));
        assert!(!freed("lead", Some("idle with unfinished phases"), false));
        assert!(!freed("supervisor", None, true));
        assert!(!freed("lead", Some("sleep"), true));
    }

    #[test]
    fn only_a_leads_own_plan_worktrees_are_named_by_its_plan() {
        assert!(plan_worktree("261224-2109-x", "261224-2109-x-plan"));
        assert!(plan_worktree("261224-2109-x", "261224-2109-x-p02"));
        assert!(!plan_worktree("261224-2109-x", "261224-2109-x-more-plan"));
        assert!(!plan_worktree("261224-2109-x", "261224-2109-x"));
    }

    #[test]
    fn a_role_no_live_session_holds_answers_not_live_and_writes_nothing() {
        let root = root("not-live");
        let answer = stop(&root, &args("secretary", "miu"), &Fake::new(None)).unwrap();
        assert_eq!(answer, json!({"stopped": false, "reason": "not-live"}));
        assert!(!root.join(".fgos").exists());
    }

    #[test]
    fn a_live_supervisor_is_asked_to_stop_and_the_pane_retired_with_the_stamp_written() {
        let root = root("asked");
        placed(&root, "shaper", "a", Some("/runs/01"));
        let fake = Fake::new(Some(json!({"id": "s1"})));
        fake.answers
            .borrow_mut()
            .push(json!({"refused": {"code": "request-socket-bound", "message": "bound"}}));
        let answer = stop(
            &root,
            &StopArgs {
                reason: Some("done".into()),
                ..args("shaper", "a")
            },
            &fake,
        )
        .unwrap();
        assert_eq!(answer, json!({"stopped": true}));
        assert!(*fake.asked.borrow());
        assert_eq!(
            *fake.causes.borrow(),
            vec![Some("request-socket-unbound".to_owned())]
        );
        assert_eq!(*fake.retired.borrow(), vec!["head-shaper-a-1".to_owned()]);
        let record = placement::read(&lineage_of(&root, "shaper", "a").unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(record["retiredAt"], json!("2026-12-15T01:02:03.004Z"));
        assert_eq!(record["retiredReason"], json!("done"));
        assert_eq!(
            *fake.cli_ended.borrow(),
            1,
            "a stopped head's agent process must not outlive its run and keep the role"
        );
    }

    #[test]
    fn a_gone_supervisor_is_ended_through_the_door_and_a_refusal_that_signalled_nothing_puts_the_record_back(
    ) {
        let root = root("dead");
        let before = placed(&root, "shaper", "b", Some("/runs/02"));
        let mut fake = Fake::new(Some(json!({"id": "s1"})));
        fake.alive = false;
        fake.answers
            .borrow_mut()
            .push(json!({"refused": {"code": "scope-mismatch", "message": "not ours"}}));
        let refused = stop(&root, &args("shaper", "b"), &fake).unwrap_err();
        assert_eq!(refused.code, "stop-not-ended");
        assert_eq!(*fake.causes.borrow(), vec![None]);
        assert_eq!(
            placement::read(&lineage_of(&root, "shaper", "b").unwrap()).unwrap(),
            Some(before)
        );
        fake.answers
            .borrow_mut()
            .push(json!({"adopt": {"state": "closed"}}));
        fake.retire_fails = true;
        let refused = stop(&root, &args("shaper", "b"), &fake).unwrap_err();
        assert_eq!(refused.code, "retire-refused");
        let kept = placement::read(&lineage_of(&root, "shaper", "b").unwrap())
            .unwrap()
            .unwrap();
        assert!(
            kept.get("retiredAt").is_some(),
            "the attempt was ended, so the stamp stays"
        );
    }

    #[test]
    fn a_sleep_stamps_its_wake_and_writes_its_handoff_before_the_stop() {
        let root = root("sleep");
        let lineage = lineage_of(&root, "lead", "p").unwrap();
        placed(&root, "lead", "p", None);
        std::fs::write(
            lineage.join("stop-trace.jsonl"),
            "{\"fraction\":0.3}\n{\"fraction\":0.42}\nnot json\n",
        )
        .unwrap();
        let fake = Fake::new(Some(
            json!({"id": "s1", "ids": {"cliSession": {"id": "cli-123"}}}),
        ));
        let sleep = StopArgs {
            reason: Some("sleep".into()),
            wake_at: Some("2026-12-16T00:00:00Z".into()),
            plan: Some("plans/p".into()),
            phase: Some("03".into()),
            ..args("lead", "p")
        };
        assert_eq!(
            stop(&root, &sleep, &fake).unwrap(),
            json!({"stopped": true})
        );
        let record = placement::read(&lineage).unwrap().unwrap();
        for (key, want) in [
            ("retiredReason", json!("sleep")),
            ("wakeAt", json!("2026-12-16T00:00:00Z")),
            ("plan", json!("plans/p")),
            ("phase", json!("03")),
            ("contextFraction", json!(0.42)),
            ("cliSessionId", json!("cli-123")),
        ] {
            assert_eq!(record[key], want, "{key}");
        }
        let handoff = fgos_session_host::rotation::handoff::read_latest(&lineage)
            .unwrap()
            .unwrap();
        assert_eq!(handoff.file, "261215-0102-cli123.md");
        assert!(handoff.text.contains("- wake at: 2026-12-16T00:00:00Z\n"));
        assert!(handoff.text.contains("- plans/p/plan.md\n"));
    }

    #[test]
    fn a_short_lead_role_stops_the_head_its_record_names_and_one_with_no_run_directory_is_no_supervisor(
    ) {
        let root = root("short");
        placed(&root, "lead", "q", None);
        let fake = Fake::new(Some(
            json!({"id": "s1", "ids": {"head": {"persona": "lead", "name": "q"}}}),
        ));
        let by_role = StopArgs {
            role: Some("lead:Q1".into()),
            ..Default::default()
        };
        assert_eq!(
            stop(&root, &by_role, &fake).unwrap(),
            json!({"stopped": false, "reason": "no-supervisor"})
        );
        let fake = Fake::new(Some(json!({"id": "s1"})));
        assert_eq!(
            stop(&root, &by_role, &fake).unwrap(),
            json!({"stopped": false, "reason": "no-supervisor"})
        );
    }
}
