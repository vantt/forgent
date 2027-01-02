//! `session start`: start the head session of a persona and name, or front the live one (was
//! `src/session-host/head-start.mjs`, `startHeadSession` and `placeHead`).
//!
//! One live head per persona-name: a role a live session holds (Identity) is fronted, never started twice. Otherwise
//! the head's task is resolved and its cage taken from the permission table (`head_cage`) before anything is
//! launched; a planner claims its input on origin, a lead refuses a plan another machine holds at origin's tip, a
//! shaper gets its discussion worktree; then a seat is bound at the persona's tier and the head is launched as a
//! confined supervised attempt with its opening typed visibly, and its placement recorded in the lineage folder. A
//! head that went to sleep is woken by resuming its kept transcript when every condition holds, else fresh with its
//! handoff (`decide_wake`). Identity owns who holds the role: the run supervisor registers it, never this module.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Map, Value};

use fgos_execution_engine::transport_round::session_attempt::{SessionLaunchError, POOL_FULL};
use fgos_session_host::{permissions, placement, rotation::handoff, rotation::handoff_writer};

use super::{check_head_args, head_key, head_role, lineage_of, HeadRefusal};
use crate::wiring::branch_refresh;
use crate::wiring::head_relay::{self, Task};
use crate::wiring::supervision;

/// How long a head session may live before its supervisor ends it, whatever it is doing (7 days).
pub const HEAD_HARD_CEILING_MS: u64 = 7 * 24 * 60 * 60 * 1000;
/// The status line every Claude Code head runs.
pub const STATUS_LINE_COMMAND: &str = "fgos hook session-rotation --event status-line";

/// What `session start` was asked.
#[derive(Debug, Clone, Default)]
pub struct StartArgs {
    pub persona: String,
    pub name: String,
    pub for_question: Option<String>,
    /// The live key of the session whose tab the new one opens next to.
    pub beside: Option<String>,
}

/// What a head's own worktree must hold before the head starts in it.
pub struct Usable<'a> {
    pub role: &'a str,
    /// The discussion the head starts on, relative to the worktree.
    pub file: Option<&'a str>,
    /// The head's granted writes, relative to the worktree.
    pub writes: &'a [String],
}

/// What the start needs from the machine; [`HostStart`] is the real one.
pub trait StartPorts {
    /// Whether a rotation of the lineage holds its lock.
    /// Keeps the talk of the previous head of the lineage, one that ended without a stop included.
    fn recall(&self, _persona: &str, _name: &str) {}
    fn rotation_holds(&self, persona: &str, name: &str) -> bool;
    fn holder(&self, role: &str) -> Result<Option<Value>, HeadRefusal>;
    fn front(&self, key: &str) -> Result<(), String>;
    fn task(&self, persona: &str, name: &str) -> Result<Option<Task>, HeadRefusal>;
    /// The domain a sure model answer names for the item `task` binds (its title and text, as data), `None` for
    /// anything else: an unsure or failed answer, or no model configured.
    fn choose_domain(&self, task: &Task) -> Option<String>;
    /// Records on the row a head opens on the intent word the route table leads there by, when one word does and the
    /// caller may write it.
    fn record_intent(&self, _persona: &str, _name: &str) -> Result<(), HeadRefusal> {
        Ok(())
    }
    /// Takes the claim on origin of the discussion or backlog row a planner or shaper head starts on, and answers the
    /// addresses this call took: none for a claim the head already held.
    fn claim_head(&self, task: &Task, role: &str) -> Result<Vec<String>, HeadRefusal>;
    /// Gives back the claims a start that failed took, on origin and in the record.
    fn give_back(&self, role: &str, addresses: &[String]) -> Result<(), String>;
    /// What the owner's hold says of a new head on `task`: nothing, words the start answers with (its caller may pass
    /// the hold), or the refusal.
    fn held(&self, _task: &Task, _role: &str) -> Result<Option<String>, HeadRefusal> {
        Ok(None)
    }
    /// The claim ref of `plan:<dir>` on origin, `None` when the plan has no claim there.
    fn origin_claim(&self, dir: &str) -> Result<Option<OriginClaim>, String>;
    /// This machine's id and handle.
    fn this_machine(&self) -> Result<(String, String), String>;
    /// Ensures the linked worktree a persona's row declares at `path` on `branch`, and, for a head that runs in it,
    /// that it holds its discussion and the trunk (`usable`). Answers the warnings of a start that goes on.
    fn ensure_worktree(
        &self,
        path: &Path,
        branch: &str,
        usable: Option<&Usable<'_>>,
    ) -> Result<Vec<String>, HeadRefusal>;
    /// Refuses a persona no agent definition names.
    fn pin(&self, persona: &str) -> Result<(), HeadRefusal>;
    /// The path of the lineage's latest handoff, while a successor still awaits its answer; a consumed one is not
    /// handed out again.
    fn handoff(&self, persona: &str, name: &str) -> Option<String>;
    fn runner_config(&self) -> Result<Value, HeadRefusal>;
    /// The rigor the persona's definition names, when it names one.
    fn persona_rigor(&self, persona: &str) -> Option<String>;
    fn bind(
        &self,
        persona: &str,
        key: &str,
        rigor: &str,
        runner: &Value,
    ) -> Result<Value, HeadRefusal>;
    /// The soft rotation threshold of the persona.
    fn soft(&self, persona: &str) -> Result<f64, HeadRefusal>;
    /// The session folder the attempt in `run_dir` kept, when it holds a transcript.
    fn kept_transcript(&self, run_dir: &str) -> Option<String>;
    fn opening(&self, request: &Value) -> Result<String, HeadRefusal>;
    /// Launches the attempt: `{ placement, runDir }`.
    fn launch(&self, request: &Value) -> Result<Value, SessionLaunchError>;
    /// Whether a resumed head still holds its role after the resume window.
    fn resume_held(&self, role: &str) -> bool;
    /// The role-binding refusal (`code`, `why`) the newest run under `key` published.
    fn role_refusal(&self, key: &str) -> Option<(String, String)>;
    /// The first generation whose attempt directory does not exist.
    fn next_gen(&self, persona: &str, name: &str) -> u64;
    fn activation_id(&self) -> Option<String>;
    fn now_ms(&self) -> i64;
}

// ---- pure rules ---------------------------------------------------------------------------------

/// The subject a head's tab shows: its task directory without the date, or the head name.
pub fn subject_of(name: &str, task: Option<&Task>) -> String {
    match task {
        Some(task) => {
            let b = task.dir.as_bytes();
            let dated = b.len() > 12
                && b[..6].iter().all(u8::is_ascii_digit)
                && b[6] == b'-'
                && b[7..11].iter().all(u8::is_ascii_digit)
                && b[11] == b'-';
            if dated {
                task.dir[12..].to_owned()
            } else {
                task.dir.clone()
            }
        }
        None => name.to_owned(),
    }
}

/// A head's declared worktree: `<parent of root>/<root name>-worktrees/<dir>`.
pub fn head_worktree_of(root: &Path, dir: &str) -> PathBuf {
    let parent = root.parent().unwrap_or(root);
    let base = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    parent.join(format!("{base}-worktrees")).join(dir)
}

/// The start request of a head (start-context contract `start-request.v1.json`); `launch` is the head key, which
/// is the run's assignment id.
#[allow(clippy::too_many_arguments)]
pub fn head_start_request(
    persona: &str,
    name: &str,
    launch: &str,
    root: &Path,
    cli: &str,
    handoff: Option<&str>,
    for_question: Option<&str>,
    task: Option<&Task>,
    workflow: Option<&str>,
) -> Value {
    let mut facts = json!({
        "sessionType": "head",
        "persona": persona,
        "project": root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        "agentCli": cli,
        "agentLifecycle": if handoff.is_some() { "rotate" } else { "start" },
    });
    // The bound item's domain, decided at intake; a head with no domain gets no domain fact, never a default.
    if let Some(domain) = task.and_then(|t| t.domain.as_deref()) {
        facts["domain"] = json!(domain);
    }
    let mut payloads = vec![json!({ "kind": "session", "name": name })];
    if let Some(task) = task {
        // A head whose worktree is its discussion's is given the whole directory, not the main file alone.
        let worktree = permissions::head_cage(persona, None)
            .ok()
            .and_then(|cage| cage.worktree);
        let path = match &worktree {
            Some(spec)
                if task.kind == "discussion"
                    && spec.session
                    && spec.branch.starts_with("discussion/") =>
            {
                task.path.trim_end_matches("/DISCUSSION.md")
            }
            _ => &task.path,
        };
        let mut payload = json!({ "kind": "task", "path": path, "itemKind": task.kind });
        if let Some(id) = workflow {
            payload["workflow"] = json!(id);
        }
        payloads.push(payload);
        // Facts only; how to work is the persona's and the skill's to say.
        if let (Some(row), Some(spec)) = (&task.row, &worktree) {
            let (dir, branch) = spec.for_task(&task.dir);
            let mut facts = format!(
                "Backlog row: {row}\nBranch: {branch}\nWorktree: {}",
                head_worktree_of(root, &dir).display()
            );
            if task.kind == "discussion" {
                facts.push_str(&format!("\nDiscussion: {}", task.dir));
            }
            payloads.push(json!({ "kind": "assignment", "text": facts }));
        }
    }
    if let Some(path) = handoff {
        payloads.push(json!({ "kind": "handoff", "path": path }));
    }
    if let Some(id) = for_question {
        payloads.push(json!({ "kind": "for-question", "questionId": id }));
    }
    json!({ "facts": facts, "payloads": payloads, "delivery": "opening", "launch": launch })
}

/// The invocation a binding launches, under its executor in `runner`.
fn invocation_of<'a>(binding: &Value, runner: &'a Value) -> Option<&'a Value> {
    let invocations =
        runner["executors"][binding["executor"].as_str()?]["invocations"].as_array()?;
    match binding["invocation"].as_str() {
        Some(id) => invocations.iter().find(|i| i["id"].as_str() == Some(id)),
        None => invocations.first(),
    }
}

/// The provider a binding logs in with (its invocation's `credentialStore.use`); equal providers share a transcript.
pub fn provider_of(binding: &Value, runner: &Value) -> Option<String> {
    invocation_of(binding, runner)?["credentialStore"]["use"]
        .as_str()
        .map(str::to_owned)
}

/// How a slept head wakes.
#[derive(Debug, Clone, PartialEq)]
pub struct Wake {
    /// `resume` or `fresh`.
    pub mode: &'static str,
    pub reason: &'static str,
    /// The session folder and CLI session id a resume seeds from.
    pub seed: Option<(String, String)>,
}

/// Resume when every condition holds (context below `soft`, the same provider, the executor declares
/// `resumeArgs`, the old session id is known, a transcript was kept), else fresh naming the first that failed.
/// `old` is the slept placement record; `old.resumeRefused` marks a resume the CLI already refused.
pub fn decide_wake(
    old: &Value,
    binding: &Value,
    runner: &Value,
    soft: f64,
    kept: &dyn Fn(&str) -> Option<String>,
) -> Wake {
    let fresh = |reason| Wake {
        mode: "fresh",
        reason,
        seed: None,
    };
    if old["resumeRefused"].as_bool() == Some(true) {
        return fresh("resume-refused");
    }
    let Some(fraction) = old["contextFraction"].as_f64().filter(|f| f.is_finite()) else {
        return fresh("context-unmeasured");
    };
    if fraction >= soft {
        return fresh("context-above-soft");
    }
    let (Some(was), Some(now)) = (
        old["provider"].as_str().filter(|p| !p.is_empty()),
        provider_of(binding, runner),
    ) else {
        return fresh("provider-unknown");
    };
    if was != now {
        return fresh("provider-changed");
    }
    if !invocation_of(binding, runner)
        .is_some_and(|i| i["credentialStore"]["resumeArgs"].is_array())
    {
        return fresh("resume-unsupported");
    }
    let Some(session) = old["cliSessionId"].as_str().filter(|s| !s.is_empty()) else {
        return fresh("no-cli-session");
    };
    let Some(from) = old["runDir"]
        .as_str()
        .filter(|d| !d.is_empty())
        .and_then(kept)
    else {
        return fresh("transcript-not-kept");
    };
    Wake {
        mode: "resume",
        reason: "below-soft-same-provider",
        seed: Some((from, session.to_owned())),
    }
}

/// The opening a resumed head is typed: the plan and the worktrees are read again before it continues.
pub fn wake_line(old: &Value) -> String {
    let dir = old["plan"]
        .as_str()
        .filter(|p| !p.is_empty())
        .map(|p| p.trim_end_matches('/').to_owned());
    let phase = match &old["phase"] {
        Value::String(s) if !s.is_empty() => Some(format!("{s:0>2}")),
        Value::Number(n) => Some(format!("{:0>2}", n.to_string())),
        _ => None,
    };
    let reuse = match (&dir, &phase) {
        (Some(dir), Some(phase)) => {
            let base = Path::new(dir)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            format!(" Reuse the worktree {base}-p{phase} if it is listed.")
        }
        _ => String::new(),
    };
    let plan = dir.map_or("your plan".to_owned(), |d| format!("{d}/plan.md"));
    format!("You were asleep and are woken now; your transcript was resumed. Before anything else re-read {plan} and run `git worktree list`.{reuse} Then continue.")
}

/// Whether a binding launches Claude Code (its CLI, family, provider or command), which takes the head settings.
pub fn is_claude_binding(binding: &Value, runner: &Value) -> bool {
    const OTHERS: &[&str] = &["codex", "pi", "agy", "omp", "gemini", "openai"];
    let lower = |v: &Value| v.as_str().unwrap_or_default().to_lowercase();
    for word in [lower(&binding["cli"]), lower(&binding["family"])] {
        if word == "claude" {
            return true;
        }
        if OTHERS.contains(&word.as_str()) {
            return false;
        }
    }
    let executor = binding["executor"].as_str().unwrap_or("claude");
    let exec = &runner["executors"][executor];
    if exec.is_object() {
        let provider = exec["providerModel"]
            .as_str()
            .filter(|s| !s.is_empty())
            .or(exec["provider"].as_str())
            .unwrap_or_default()
            .to_lowercase();
        if provider == "claude" {
            return true;
        }
        if OTHERS.contains(&provider.as_str()) {
            return false;
        }
        let base = |cmd: &Value| {
            cmd.as_str().map(|c| {
                Path::new(c)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default()
            })
        };
        for command in [
            base(&exec["command"]),
            invocation_of(binding, runner).and_then(|i| base(&i["command"])),
        ]
        .into_iter()
        .flatten()
        {
            if command == "claude" {
                return true;
            }
            if ["codex", "pi", "agy"].contains(&command.as_str()) {
                return false;
            }
        }
    }
    executor == "claude"
}

/// `args` with the head's status line set and prompt suggestions off in its `--settings` JSON (added when absent).
pub fn merge_claude_settings(args: &[Value]) -> Vec<Value> {
    let set = |mut settings: Map<String, Value>| {
        settings.insert(
            "statusLine".into(),
            // Redrawn on a timer too: a head waiting on a ticket has no turn to redraw it.
            json!({ "type": "command", "command": STATUS_LINE_COMMAND, "refreshInterval": 15 }),
        );
        settings.insert("promptSuggestionEnabled".into(), json!(false));
        Value::Object(settings).to_string()
    };
    let mut out = args.to_vec();
    let at = out.iter().position(|a| {
        a.as_str()
            .is_some_and(|s| s == "--settings" || s.starts_with("--settings="))
    });
    match at {
        Some(i)
            if out[i]
                .as_str()
                .is_some_and(|s| s.starts_with("--settings=")) =>
        {
            let raw = &out[i].as_str().unwrap_or_default()["--settings=".len()..];
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw) {
                out[i] = json!(format!("--settings={}", set(map)));
            }
        }
        Some(i) if i + 1 < out.len() => {
            let parsed = match &out[i + 1] {
                Value::Object(map) => Some(map.clone()),
                Value::String(raw) => match serde_json::from_str::<Value>(raw) {
                    Ok(Value::Object(map)) => Some(map),
                    _ => None,
                },
                _ => None,
            };
            if let Some(map) = parsed {
                out[i + 1] = json!(set(map));
            }
        }
        Some(_) => {}
        None => {
            out.push(json!("--settings"));
            out.push(json!(set(Map::new())));
        }
    }
    out
}

/// The runner config a Claude Code head is launched with: its invocation's args carry the head settings.
pub fn with_head_settings(runner: &Value, binding: &Value) -> Value {
    if !is_claude_binding(binding, runner) {
        return runner.clone();
    }
    let executor = binding["executor"].as_str().unwrap_or("claude");
    let wanted = binding["invocation"].as_str();
    let Some(invocations) = runner["executors"][executor]["invocations"].as_array() else {
        return runner.clone();
    };
    if invocations.is_empty()
        || wanted.is_some_and(|id| !invocations.iter().any(|i| i["id"].as_str() == Some(id)))
    {
        return runner.clone();
    }
    let mut out = runner.clone();
    if let Some(list) = out["executors"][executor]["invocations"].as_array_mut() {
        for inv in list.iter_mut() {
            if wanted.is_none() || inv["id"].as_str() == wanted {
                let args = inv["args"].as_array().cloned().unwrap_or_default();
                inv["args"] = Value::Array(merge_claude_settings(&args));
            }
        }
    }
    out
}

/// The claim of a plan on origin, as a lead start judges it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginClaim {
    /// The machine that holds the claim.
    pub host: String,
    /// The holder's role (the lead's head role while it runs the plan).
    pub holder: String,
    /// Whether the record shows the plan `running`.
    pub running: bool,
}

// ---- the use case -------------------------------------------------------------------------------

/// A placed head.
#[derive(Debug, Clone)]
pub struct Placed {
    pub gen: u64,
    pub placement: Value,
    pub run_dir: Value,
    pub cli: Option<String>,
    pub provider: Option<String>,
    pub warnings: Vec<String>,
    pub wake: Option<Wake>,
}

/// A lead never starts for a plan another machine holds at origin: `held-lead:<role>@<host>` while it runs there,
/// `held-other-machine:<host>` otherwise. An origin that cannot be read is only a warning.
fn origin_hold(dir: &str, ports: &dyn StartPorts) -> Result<Option<String>, HeadRefusal> {
    let warn = |why: String| {
        Ok(Some(format!(
            "origin-unreadable: the claim of plan:{dir} at origin was not checked ({why})"
        )))
    };
    let claim = match ports.origin_claim(dir) {
        Ok(Some(claim)) => claim,
        Ok(None) => return Ok(None),
        Err(why) => return warn(why),
    };
    let (id, handle) = match ports.this_machine() {
        Ok(me) => me,
        Err(why) => return warn(why),
    };
    if claim.host == id || claim.host == handle {
        return Ok(None);
    }
    let code = if claim.running && !claim.holder.is_empty() {
        format!("held-lead:{}@{}", claim.holder, claim.host)
    } else {
        fgos_work_item::held_other_machine_text(&claim.host)
    };
    Err(HeadRefusal::new(
        code.clone(),
        format!("head:lead was not started: plan {dir} is held ({code})"),
    ))
}

/// The rigor `workflow` declares for what its runner does itself: that of the first operation an activity performs
/// with no unit, so no worker is given it.
fn runner_rigor(workflow: &Value) -> Option<String> {
    let own: Vec<&str> = workflow["guide"]["activities"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|activity| activity["unit"].is_null())
        .filter_map(|activity| activity["operation"].as_str())
        .collect();
    workflow["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|step| {
            let operations = step["operations"].as_array().into_iter().flatten();
            operations.map(move |operation| (step, operation))
        })
        .filter(|(step, operation)| {
            let name = format!(
                "{}/{}",
                step["id"].as_str().unwrap_or_default(),
                operation["id"].as_str().unwrap_or_default()
            );
            own.contains(&name.as_str())
        })
        .find_map(|(_, operation)| operation["policy"]["rigor"].as_str())
        .map(str::to_owned)
}

/// The workflow the head of `persona` runs for `task`, and the rigor that workflow declares for the head's own
/// operations (`runner_rigor`). The router answers it from the artifact and status of the bound file (a plan's `lane`
/// is read as its work type, so a lane can have rows of its own; a running plan is still inside the workflow that took
/// it `ready`), and for a bare row from the row's work type and the owner's recorded intent. No domain, no readable
/// table or no route `persona` runs names none: the opening then says nothing about a workflow and the head's first
/// step finds it.
fn workflow_of(root: &Path, persona: &str, task: &Task) -> Option<(String, Option<String>)> {
    let domain = task.domain.as_deref()?;
    let facts = if task.kind == "backlog" {
        let view = crate::wiring::backlog_host::view(root, "head-workflow").ok();
        let row = view.as_ref().and_then(|view| view.items.get(&task.dir));
        let mut facts = fgos_workflow::records::ItemFacts {
            item: task.dir.clone(),
            work_type: row.map(|row| row.work_type.clone()).unwrap_or_default(),
            artifact: "item".to_owned(),
            status: "init".to_owned(),
            ceiling: row.and_then(|row| row.ceiling.clone()),
            intent: row.and_then(supervision::owner_intent),
            missing_input: None,
        };
        supervision::fill_intent_input(root, &task.dir, &mut facts);
        facts
    } else {
        let text = std::fs::read_to_string(root.join(&task.path)).ok()?;
        // The status is the record's; the file's counts only for an artifact the record does not know.
        let view = crate::wiring::backlog_host::view(root, "head-workflow").ok()?;
        let status = if task.kind == "discussion" {
            let short = crate::wiring::portfolio::discussion_id(&task.dir)
                .map(|id| format!("discussion:{id}"));
            short
                .into_iter()
                .chain([format!("discussion:{}", task.dir)])
                .find_map(|address| view.artifacts.get(&address)?.status.clone())
                .unwrap_or_else(|| head_relay::frontmatter_status(&text))
        } else {
            head_relay::plan_status(&view, &task.dir, &text)
        };
        fgos_workflow::records::ItemFacts {
            item: task.dir.clone(),
            work_type: head_relay::frontmatter_field(&text, "lane"),
            artifact: task.kind.to_owned(),
            status: if status == "running" {
                "ready".to_owned()
            } else {
                status
            },
            ..Default::default()
        }
    };
    let (routes, catalog) = supervision::domain_routes(root, domain).ok()?;
    let id = fgos_workflow::records::workflow_run_by(&facts, &routes, &catalog, persona)?;
    let workflow = &catalog.iter().find(|entry| entry.id == id)?.workflow;
    Some((id.to_owned(), runner_rigor(workflow)))
}

/// What the domain choice reads of `task`: its file's title and body, or, for a row no file of this checkout holds
/// (`path` is then the command that shows it), the title the record holds.
fn domain_input(root: &Path, task: &Task) -> Option<Value> {
    let Ok(text) = std::fs::read_to_string(root.join(&task.path)) else {
        if task.kind != "backlog" {
            return None;
        }
        let view = crate::wiring::backlog_host::view(root, "head-domain").ok()?;
        let title = &view.items.get(&task.dir)?.title;
        return Some(json!({"title": title, "description": ""}));
    };
    let title = head_relay::frontmatter_field(&text, "title");
    let body =
        crate::wiring::portfolio::split_frontmatter(&text).map_or(text.as_str(), |(_, body)| body);
    Some(json!({"title": title, "description": body}))
}

/// The start request's `grant`: the cage's writes, mailbox and peers, and `transcripts` (the drafts name) only for a
/// cage that reads the project's transcripts.
fn grant_of(cage: &permissions::Cage, worktree: Option<&Path>) -> Value {
    let mut grant = json!({ "writes": cage.writes, "mailbox": cage.mailbox, "peers": cage.peers });
    if let Some(worktree) = worktree {
        grant["worktree"] = json!(worktree.display().to_string());
    }
    if cage.build_target {
        grant["buildTarget"] = json!(true);
    }
    if let Some(drafts) = &cage.transcripts {
        grant["transcripts"] = json!(drafts);
    }
    grant
}

/// The refusal of a head whose worktree would not hold its discussion: nothing is started.
fn discussion_missing(usable: &Usable<'_>, looked: &str) -> HeadRefusal {
    let file = usable.file.unwrap_or_default();
    HeadRefusal::new(
        "head-discussion-missing",
        format!(
            "{} was not started: {file} is not in commit {looked}",
            usable.role
        ),
    )
}

/// Binds a seat and launches the head as a confined supervised attempt: the one launch path of a head, with no
/// check of who holds the role and no record of where it went. `gen` is the lineage's generation (absent: the
/// first unused one); `wake_from` the slept placement record a wake reads.
pub fn place_head(
    root: &Path,
    args: &StartArgs,
    gen: Option<u64>,
    wake_from: Option<&Value>,
    replaces: bool,
    ports: &dyn StartPorts,
) -> Result<Placed, HeadRefusal> {
    // A rotation gives nothing back: it starts no new work, so a failed one adds no claim per try.
    let mut claimed = Claimed::default();
    place_claiming(root, args, gen, wake_from, replaces, ports, &mut claimed)
}

/// What a placing took, and whether a head may come of it although it failed: what [`give_back`] judges.
#[derive(Default)]
struct Claimed {
    claims: Vec<String>,
    may_be_starting: bool,
}

/// [`place_head`], saying in `claimed` what it took.
fn place_claiming(
    root: &Path,
    args: &StartArgs,
    gen: Option<u64>,
    wake_from: Option<&Value>,
    replaces: bool,
    ports: &dyn StartPorts,
    claimed: &mut Claimed,
) -> Result<Placed, HeadRefusal> {
    let (persona, name) = (args.persona.as_str(), args.name.as_str());
    check_head_args(persona, name, args.for_question.as_deref())?;
    let role = head_role(persona, name);
    let generation = gen.unwrap_or_else(|| ports.next_gen(persona, name));
    let key = head_key(persona, name, generation);
    // The task and the cage are resolved before anything is launched or recorded; a lead writes only its plan.
    let mut task = ports.task(persona, name).map_err(|r| {
        if persona == "lead" {
            HeadRefusal::new("grant-invalid", r.message)
        } else {
            r
        }
    })?;
    let lead_dir = (persona == "lead")
        .then(|| task.as_ref().map(|t| t.dir.as_str()))
        .flatten();
    let cage = permissions::head_cage(persona, lead_dir)
        .map_err(|r| HeadRefusal::new("grant-invalid", r.to_string()))?;
    // A start, not a rotation or a wake: what the owner asked for is recorded before anything is taken.
    if gen.is_none() && wake_from.is_none() {
        ports.record_intent(persona, name)?;
    }
    // The claim on origin comes before the worktree and the session, so a refused start leaves nothing behind.
    let claimed_kinds: &[&str] = match persona {
        "planner" => &["discussion", "backlog"],
        "shaper" => &["discussion"],
        _ => &[],
    };
    let claims = |t: &&Task| t.row.is_some() || claimed_kinds.contains(&t.kind);
    if let Some(task) = task.as_ref().filter(claims) {
        match ports.claim_head(task, &role) {
            // A shaper that settled its discussion gave the claim back; its rotation and its wake still start.
            Err(refused)
                if persona == "shaper"
                    && refused.code == "discussion-not-open"
                    && (gen.is_some() || wake_from.is_some()) => {}
            taken => claimed.claims.extend(taken?),
        }
    }
    let mut warnings = Vec::new();
    if persona == "lead" && wake_from.is_none() && gen.is_none() {
        if let Some(task) = &task {
            warnings.extend(origin_hold(&task.dir, ports)?);
        }
    }
    // The worktree the persona's row declares for its task: the head runs in it, or writes it from the project. A head
    // that only writes it still starts without it, saying why.
    let mut workdir = None;
    let mut written = None;
    if let (Some(spec), Some(task)) = (&cage.worktree, &task) {
        let (dir, branch) = spec.for_task(&task.dir);
        let path = head_worktree_of(root, &dir);
        // Only a head's own worktree is made usable: a written one (a lead's plan branch) is left to its owner.
        let usable = spec.session.then(|| Usable {
            role: &role,
            file: (task.kind == "discussion").then_some(task.path.as_str()),
            writes: &cage.writes,
        });
        match ports.ensure_worktree(&path, &branch, usable.as_ref()) {
            Ok(said) => {
                warnings.extend(said);
                if spec.session {
                    workdir = Some(path);
                } else {
                    written = Some(path);
                }
            }
            Err(refused) if spec.session => return Err(refused),
            Err(refused) => warnings.push(format!("{}: {}", refused.code, refused.message)),
        }
    }
    // The sandbox binds only a directory that exists, and a project may hold none of the files yet: make each
    // directory a one-level `<dir>/*` grant names, where the head runs, and each directory a head that opens on a row
    // may write.
    let head_root = workdir.as_deref().unwrap_or(root);
    let opens_row = task.as_ref().is_some_and(|t| t.row.is_some());
    let one_level = cage.writes.iter().filter_map(|w| w.strip_suffix("/*"));
    let whole = cage
        .writes
        .iter()
        .map(String::as_str)
        .filter(|w| opens_row && !w.contains('*'));
    for dir in one_level.chain(whole) {
        std::fs::create_dir_all(head_root.join(dir))
            .map_err(|e| HeadRefusal::new("grant-invalid", format!("{dir}: {e}")))?;
    }
    ports.pin(persona)?;
    let handoff = ports.handoff(persona, name);
    let runner = ports.runner_config()?;
    // An item with no domain gets one only from a sure model answer; any other answer leaves it without.
    if let Some(task) = task.as_mut().filter(|t| t.domain.is_none()) {
        task.domain = ports.choose_domain(task);
    }
    // The seat's rigor: what the head's workflow declares for it, else what its persona names, else `standard`.
    let (workflow, declared) = match task.as_ref().and_then(|t| workflow_of(root, persona, t)) {
        Some((id, rigor)) => (Some(id), rigor),
        None => (None, None),
    };
    let rigor = declared
        .or_else(|| ports.persona_rigor(persona))
        .unwrap_or_else(|| "standard".to_owned());
    let binding = ports.bind(persona, &key, &rigor, &runner)?;
    let cli = binding["cli"].as_str().map(str::to_owned);
    let start_request = head_start_request(
        persona,
        name,
        &key,
        root,
        cli.as_deref().unwrap_or("claude"),
        handoff.as_deref(),
        args.for_question.as_deref(),
        task.as_ref(),
        workflow.as_deref(),
    );
    let wake = match wake_from {
        Some(old) => Some(decide_wake(
            old,
            &binding,
            &runner,
            ports.soft(persona)?,
            &|d| ports.kept_transcript(d),
        )),
        None => None,
    };
    let resuming = wake.as_ref().is_some_and(|w| w.mode == "resume");
    let opening = match (resuming, wake_from) {
        (true, Some(old)) => wake_line(old),
        _ => ports.opening(&start_request)?,
    };
    let env = json!({
        // The sandbox binds every launch's own directory at /tmp, so /tmp is the head's own scratch.
        "TMPDIR": "/tmp",
        "FGOS_HEAD_ROLE": role,
        "FGOS_HEAD_PROJECT_ROOT": root.display().to_string(),
        "FGOS_HEAD_PERSONA": persona,
        "FGOS_HEAD_NAME": name,
        "FGOS_HEAD_GEN": generation.to_string(),
    });
    let mut request = json!({
        "binding": binding,
        "runnerConfig": with_head_settings(&runner, &binding),
        "key": key,
        "role": role,
        "grant": grant_of(&cage, written.as_deref()),
        "opening": opening,
        "ceilingMs": HEAD_HARD_CEILING_MS,
        "env": env,
        "projectRoot": root.display().to_string(),
        "beside": args.beside,
        "display": { "role": persona, "title": subject_of(name, task.as_ref()) },
    });
    if replaces {
        request["replaces"] = json!(true);
    }
    if let Some(dir) = &workdir {
        request["workdir"] = json!(dir.display().to_string());
    }
    if let Some((from, session)) = wake
        .as_ref()
        .and_then(|w| w.seed.clone())
        .filter(|_| resuming)
    {
        request["seedSession"] = json!({ "from": from, "sessionId": session });
    }
    // A resume is tried once; when it cannot start, the same call starts fresh with the handoff (next generation).
    let fall_back = |claimed: &mut Claimed| {
        let mut refused = wake_from.cloned().unwrap_or_else(|| json!({}));
        refused["resumeRefused"] = json!(true);
        place_claiming(root, args, None, Some(&refused), replaces, ports, claimed)
    };
    let launched = match ports.launch(&request) {
        Ok(launched) => launched,
        Err(e) => {
            // A full pool is not a failed resume: nothing is started again and the slept record stays.
            let refused_by_role = ports.role_refusal(&key);
            if e.code == POOL_FULL || refused_by_role.as_ref().is_some_and(|r| r.0 == POOL_FULL) {
                let why = refused_by_role.map_or(e.message, |r| r.1);
                return Err(HeadRefusal::new(
                    POOL_FULL,
                    format!("{role} was not started: {why}"),
                ));
            }
            let state = e.extra.get("launchState").and_then(Value::as_str);
            let exited = e.code == "launch-unknown" && state == Some("exited");
            if resuming && (e.code == "seed-failed" || e.code == "resume-unsupported" || exited) {
                return fall_back(claimed);
            }
            // A launch handed over whose end is not proven, or a key another start of this role is using.
            claimed.may_be_starting = e.code == "head-key-used"
                || (refused_by_role.is_none() && state.is_some_and(|s| s != "exited"));
            if let Some((code, why)) = refused_by_role {
                return Err(HeadRefusal::new(
                    code,
                    format!("{role} was not started: {why}"),
                ));
            }
            return Err(HeadRefusal::new(
                "start-refused",
                format!("{role} was not started: {}", e.message),
            ));
        }
    };
    if resuming && !ports.resume_held(&role) {
        return fall_back(claimed);
    }
    Ok(Placed {
        gen: generation,
        placement: launched["placement"].clone(),
        run_dir: launched["runDir"].clone(),
        provider: provider_of(&binding, &runner),
        cli,
        warnings,
        wake,
    })
}

/// The refusal of a start that failed, after giving back what that start claimed, so a terminal host that is broken
/// does not keep work from other machines. Every claim stays while a session of the role lives, may still be
/// starting, or cannot be judged: a claim given back under a living head is the worse mistake. A give back that
/// fails is said beside the start's own error.
fn give_back(
    lineage: &Path,
    role: &str,
    claimed: &Claimed,
    ports: &dyn StartPorts,
    mut refused: HeadRefusal,
) -> HeadRefusal {
    if claimed.claims.is_empty()
        || claimed.may_be_starting
        || !matches!(ports.holder(role), Ok(None))
        || super::placement_may_be_pending(lineage)
    {
        return refused;
    }
    if let Err(why) = ports.give_back(role, &claimed.claims) {
        refused
            .message
            .push_str(&format!("; its claim was not given back ({why})"));
    }
    refused
}

/// The lock one start of a head holds from before its claim until it ends, its give back included. Without it a
/// second start of the role reads the claim as its own and comes up under a claim the first one then gives back.
pub(super) fn start_lock(
    root: &Path,
    persona: &str,
    name: &str,
) -> Result<fgos_holder_lock::Handle, HeadRefusal> {
    use fgos_holder_lock::{Acquire, Mode, Resource, Wait};
    let locks = root.join(".fgos").join("locks");
    std::fs::create_dir_all(&locks)
        .map_err(|e| HeadRefusal::new("start-refused", format!("{}: {e}", locks.display())))?;
    let lock = Resource::new(
        "session-start",
        locks.join(format!("session-start--{persona}-{name}.lock")),
    );
    match fgos_holder_lock::acquire(&lock, Mode::Ex, Wait::Try, 1_000) {
        Acquire::Acquired(held) => Ok(held),
        _ => Err(HeadRefusal::new(
            "start-in-progress",
            format!(
                "another start of {persona}-{name} holds its lock; start it again when that ends"
            ),
        )),
    }
}

/// Starts the head `args` names, or fronts the live one. Answers `{ already: true, role, key, fronted: true }` for a
/// role a live session holds, else `{ already: false, role, key, placement, runDir, cli }` (with `warnings` and
/// `wake` when there are any).
pub fn start(root: &Path, args: &StartArgs, ports: &dyn StartPorts) -> Result<Value, HeadRefusal> {
    let (persona, name) = (args.persona.as_str(), args.name.as_str());
    check_head_args(persona, name, args.for_question.as_deref())?;
    let role = head_role(persona, name);
    if ports.rotation_holds(persona, name) {
        return Err(HeadRefusal::new(
            "rotation-in-progress",
            format!("a rotation of {persona}-{name} holds its lock; start nothing until it ends"),
        ));
    }
    let lineage = lineage_of(root, persona, name)?;
    let _one_start = start_lock(root, persona, name)?;
    if let Some(holder) = ports.holder(&role)? {
        // One live head per persona-name: its slot key is in its Identity record (the `terminal` group its
        // supervisor wrote), so the head that holds the role is the one fronted.
        let Some(key) = holder["ids"]["terminal"]["key"]
            .as_str()
            .filter(|k| !k.is_empty())
        else {
            return Err(HeadRefusal::new(
                "placement-unknown",
                format!("{role} is live but its Identity record names no terminal slot (a head started before its supervisor recorded one); front it by hand"),
            ));
        };
        ports.front(key).map_err(|why| {
            HeadRefusal::new(
                "front-refused",
                format!("{role} is live but could not be fronted: {why}"),
            )
        })?;
        return Ok(json!({ "already": true, "role": role, "key": key, "fronted": true }));
    }
    // A head that went to sleep is woken: its record is read before the new one replaces it.
    let old =
        placement::read(&lineage).map_err(|e| HeadRefusal::new("start-refused", e.to_string()))?;
    let wake_from = old.filter(|o| o["retiredReason"].as_str() == Some("sleep"));
    // A start by hand opens a new entry only for a head that carries a piece of work and whose claim does not stand
    // yet; a wake carries a claimed one on.
    let mut held = None;
    if wake_from.is_none() && matches!(persona, "lead" | "planner" | "shaper") {
        // A task that cannot be read is judged by the placing below, in its own words.
        if let Ok(Some(task)) = ports.task(persona, name) {
            held = ports.held(&task, &role)?;
        }
    }
    ports.recall(persona, name);
    let mut claimed = Claimed::default();
    let mut placed = place_claiming(
        root,
        args,
        None,
        wake_from.as_ref(),
        false,
        ports,
        &mut claimed,
    )
    .map_err(|refused| give_back(&lineage, &role, &claimed, ports, refused))?;
    placed.warnings.extend(held);
    let mut record = json!({
        "role": role, "gen": placed.gen, "placement": placed.placement, "runDir": placed.run_dir,
        "persona": persona, "startedAt": super::iso(ports.now_ms()),
    });
    if let Some(id) = ports.activation_id() {
        record["activationId"] = json!(id);
    }
    if let Some(provider) = &placed.provider {
        record["provider"] = json!(provider);
    }
    let wake = placed
        .wake
        .as_ref()
        .map(|w| json!({ "mode": w.mode, "reason": w.reason }));
    if let Some(wake) = &wake {
        record["wake"] = wake.clone();
    }
    placement::write(&lineage, &record)
        .map_err(|e| HeadRefusal::new("start-refused", e.to_string()))?;
    let mut answer = json!({
        "already": false, "role": role, "key": placed.placement["key"], "placement": placed.placement,
        "runDir": placed.run_dir, "cli": placed.cli,
    });
    if !placed.warnings.is_empty() {
        answer["warnings"] = json!(placed.warnings);
    }
    if let Some(wake) = wake {
        answer["wake"] = wake;
    }
    Ok(answer)
}

// ---- the machine's ports ------------------------------------------------------------------------

/// The machine's own ports.
pub struct HostStart<'a> {
    pub root: &'a Path,
}

/// A head's claim waits for the merge slot up to the land door's busy ceiling (15 min) per git step.
const CLAIM_HEAD_TIMEOUT: Duration = Duration::from_secs(16 * 60);
/// How long a resumed launch is watched for the CLI exiting on a session it refused.
const RESUME_WINDOW: Duration = Duration::from_secs(6);
const RESUME_POLL: Duration = Duration::from_millis(500);

impl HostStart<'_> {
    fn fgos_dir(&self) -> PathBuf {
        self.root.join(".fgos")
    }

    /// Runs this host binary with `args` in the project, bounded by `timeout`: `(exit code, stdout, stderr)`.
    fn host(&self, args: &[&str], timeout: Duration) -> Result<(i32, String, String), String> {
        let exe =
            std::env::current_exe().map_err(|e| format!("the host binary cannot be named: {e}"))?;
        let mut command = std::process::Command::new(exe);
        command
            .args(args)
            .current_dir(self.root)
            .stdin(std::process::Stdio::null());
        match fgos_process::spawn::run_bounded_command(command, None, timeout, |_| ()) {
            Ok(fgos_process::spawn::Outcome::Exited(output)) => Ok((
                output.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&output.stdout).into_owned(),
                String::from_utf8_lossy(&output.stderr).into_owned(),
            )),
            Ok(fgos_process::spawn::Outcome::TimedOut { .. }) => {
                Err(format!("did not finish within {} s", timeout.as_secs()))
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// Brings the head's own worktree up to the trunk and checks it holds the discussion; a worktree made by this
    /// start that still lacks it is removed again.
    fn make_usable(
        &self,
        path: &Path,
        usable: Option<&Usable<'_>>,
        created: bool,
    ) -> Result<Vec<String>, HeadRefusal> {
        let Some(usable) = usable else {
            return Ok(Vec::new());
        };
        let head = branch_refresh::Head {
            role: usable.role,
            commit_for: usable.role,
            writes: usable.writes,
        };
        let outcome = branch_refresh::refresh(path, &head, branch_refresh::When::Behind);
        if usable.file.is_some_and(|file| !path.join(file).is_file()) {
            let looked = fgos_git::GitDriver::head_commit_at(path)
                .ok()
                .flatten()
                .unwrap_or_default();
            if created {
                let shown = path.display().to_string();
                // Its trunk is the ref the new worktree's tip is delivered to: it holds no work of its own.
                let _ = self.host(
                    &["worktree", "remove", &shown, "--delivered-to", &looked],
                    Duration::from_secs(120),
                );
            }
            return Err(discussion_missing(usable, &looked));
        }
        Ok(outcome.warning().into_iter().collect())
    }

    /// Makes `<worktree>/.fgos/installation` a link to the project's, so the project hooks answer from inside the
    /// worktree. A link to the same target is kept; anything else there is refused.
    fn link_installation(&self, worktree: &Path) -> Result<(), HeadRefusal> {
        use fgos_host_runtime::activation::installation_root;
        let target = installation_root(self.root);
        if !target.exists() {
            return Ok(());
        }
        let link = installation_root(worktree);
        let canonical = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        match std::fs::symlink_metadata(&link) {
            Ok(meta) if meta.file_type().is_symlink() && canonical(&link) == canonical(&target) => {
                Ok(())
            }
            Ok(_) => Err(HeadRefusal::new(
                "head-worktree-installation-conflict",
                format!(
                    "{} exists and is not a link to {}; it was not replaced",
                    link.display(),
                    target.display()
                ),
            )),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let made = link
                    .parent()
                    .map_or(Ok(()), std::fs::create_dir_all)
                    .and_then(|()| make_link(&target, &link));
                made.map_err(|e| {
                    HeadRefusal::new("head-worktree-failed", format!("{}: {e}", link.display()))
                })
            }
            Err(e) => Err(HeadRefusal::new(
                "head-worktree-failed",
                format!("{}: {e}", link.display()),
            )),
        }
    }
}

/// A symbolic link at `link` to `target`; links are made only on unix.
#[cfg(unix)]
fn make_link(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

/// Refused where a link needs a privilege a plain account lacks.
#[cfg(not(unix))]
fn make_link(_target: &Path, _link: &Path) -> std::io::Result<()> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

/// The OS string of a path git printed as raw bytes.
#[cfg(unix)]
pub(crate) fn os_string_of(bytes: Vec<u8>) -> std::ffi::OsString {
    std::os::unix::ffi::OsStringExt::from_vec(bytes)
}

/// The OS string of a path git printed as raw bytes; a path off Windows' UTF-8 view is read lossily.
#[cfg(not(unix))]
pub(crate) fn os_string_of(bytes: Vec<u8>) -> std::ffi::OsString {
    String::from_utf8_lossy(&bytes).into_owned().into()
}

impl StartPorts for HostStart<'_> {
    fn recall(&self, persona: &str, name: &str) {
        let _ = crate::wiring::conversation::recall(self.root, persona, name);
    }
    fn rotation_holds(&self, persona: &str, name: &str) -> bool {
        let lock = self
            .fgos_dir()
            .join("locks")
            .join(format!("session-rotation--{persona}-{name}.lock"));
        // A probe that cannot be made proves no rotation; the executor takes the lock itself before it acts.
        matches!(
            fgos_holder_lock::probe(&fgos_holder_lock::Resource::new("session-rotation", lock)),
            Ok(fgos_holder_lock::Probe::Held)
        )
    }
    fn holder(&self, role: &str) -> Result<Option<Value>, HeadRefusal> {
        super::identity_holder(role)
    }
    fn front(&self, key: &str) -> Result<(), String> {
        let placement: fgos_session_host::Placement =
            serde_json::from_value(json!({ "host": "terminal", "key": key }))
                .map_err(|e| e.to_string())?;
        let backend = fgos_run_supervisor::terminal_slot::Backend::from_env(Path::new(""));
        let core = backend.core();
        match (fgos_session_host::SessionHost { panes: &core }).front(&placement) {
            fgos_session_host::FrontAnswer::Fronted => Ok(()),
            fgos_session_host::FrontAnswer::Refused(r) => Err(super::host_refusal(&r)),
        }
    }
    fn task(&self, persona: &str, name: &str) -> Result<Option<Task>, HeadRefusal> {
        crate::wiring::head_relay::task_of_head(self.root, persona, name)
            .map_err(|r| HeadRefusal::new(r.code, r.message))
    }
    fn choose_domain(&self, task: &Task) -> Option<String> {
        crate::wiring::choose::sure_domain(self.root, domain_input(self.root, task)?)
    }
    fn held(&self, task: &Task, role: &str) -> Result<Option<String>, HeadRefusal> {
        let kind = match task.kind {
            "plan" => "plan",
            _ => "discussion",
        };
        // A caller Identity cannot tell is judged as any agent: a hold that covers the task refuses it.
        let (persona, is_agent) = crate::wiring::portfolio::resolve_caller()
            .map_or(("agent".to_owned(), true), |c| (c.persona, c.is_agent));
        let address = format!("{kind}:{}", task.dir);
        crate::wiring::allocator::holds::by_hand(self.root, &address, role, &persona, is_agent)
            .map_err(|why| {
                HeadRefusal::new("held-by-hold", format!("{role} was not started: {why}"))
            })
    }
    fn record_intent(&self, persona: &str, name: &str) -> Result<(), HeadRefusal> {
        let Some(row) = head_relay::opened_row(self.root, persona, name) else {
            return Ok(());
        };
        let Some(word) = head_relay::row_opening(self.root, persona, &row)
            .and_then(|opening| opening.word().map(str::to_owned))
        else {
            return Ok(());
        };
        let refused = |r: crate::wiring::portfolio::AddRefusal| HeadRefusal::new(r.code, r.detail);
        let caller = crate::wiring::portfolio::resolve_caller().map_err(refused)?;
        let call = crate::wiring::portfolio::DoorCall {
            sub: "set".to_owned(),
            positional: vec![row],
            intent: Some(word),
            ..Default::default()
        };
        // Who may write an intent is the door's rule; a caller it refuses opens the head and records nothing.
        match crate::wiring::backlog_host::run_call(
            self.root,
            crate::active_payload_root,
            &call,
            &caller,
        ) {
            Err(r) if r.code != "intent-owner-only" => Err(refused(r)),
            _ => Ok(()),
        }
    }
    fn give_back(&self, role: &str, addresses: &[String]) -> Result<(), String> {
        crate::wiring::head_claim::give_back_start(self.root, role, addresses)
    }
    fn claim_head(&self, task: &Task, role: &str) -> Result<Vec<String>, HeadRefusal> {
        let flag = if task.kind == "backlog" {
            "--row"
        } else {
            "--discussion"
        };
        let persona = fgos_supervision::portfolio::claim_persona(role).unwrap_or("planner");
        let unavailable = |why: String| {
            HeadRefusal::new(
                format!("{persona}-claim-unavailable"),
                format!("the {persona} claim did not run: {why}"),
            )
        };
        let mut args = vec!["internal", "claim-head", flag, &task.dir];
        // A head bound to a discussion of the row it opened on holds the row too: both or neither.
        if task.kind == "discussion" {
            if let Some(row) = &task.row {
                args.extend(["--row", row]);
            }
        }
        args.extend(["--head", role, "--json"]);
        let (status, stdout, _) = self.host(&args, CLAIM_HEAD_TIMEOUT).map_err(unavailable)?;
        let answer: Value = stdout
            .trim()
            .lines()
            .last()
            .and_then(|l| serde_json::from_str(l).ok())
            .unwrap_or(Value::Null);
        if status == 0 && matches!(answer["claim"].as_str(), Some("claimed" | "ours")) {
            let taken = answer["taken"].as_array().into_iter().flatten();
            return Ok(taken.filter_map(Value::as_str).map(str::to_owned).collect());
        }
        let fallback = format!("{persona}-claim-failed");
        let code = answer["code"]
            .as_str()
            .filter(|c| !c.is_empty())
            .unwrap_or(&fallback);
        let what = if task.kind == "backlog" {
            "row"
        } else {
            "discussion"
        };
        let detail = answer["detail"]
            .as_str()
            .filter(|d| !d.is_empty())
            .map(|d| {
                format!(
                    ": {}",
                    handoff_writer::redact_text(d)
                        .chars()
                        .take(500)
                        .collect::<String>()
                )
            })
            .unwrap_or_default();
        Err(HeadRefusal::new(
            code,
            format!(
                "{role} was not started: the {what} {} was not claimed ({code}){detail}",
                task.dir
            ),
        ))
    }
    fn origin_claim(&self, dir: &str) -> Result<Option<OriginClaim>, String> {
        use fgos_work_item::ClaimRef;
        let (id, _) = self.this_machine()?;
        let (state, _) = fgos_holder_lock::state_root();
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let address = format!("plan:{dir}");
        let held = crate::wiring::backlog_door::GitClaims::open(self.root, &state, &id, &writer)
            .and_then(|claims| claims.read_holder(&address))
            .map_err(|r| crate::wiring::backlog_door::refusal_text(&r))?;
        let running = crate::wiring::backlog_host::view(self.root, "session-start")
            .ok()
            .and_then(|v| v.artifacts.get(&address).and_then(|a| a.status.clone()))
            .is_some_and(|status| status == "running");
        Ok(held.map(|held| OriginClaim {
            host: held.host,
            holder: held.holder,
            running,
        }))
    }
    fn this_machine(&self) -> Result<(String, String), String> {
        let (state, _) = fgos_holder_lock::state_root();
        fgos_identity::current::machine_info(&state)
            .map(|m| (m.id, m.handle))
            .map_err(|r| format!("{}: {}", r.reason, r.detail))
    }
    fn ensure_worktree(
        &self,
        path: &Path,
        branch: &str,
        usable: Option<&Usable<'_>>,
    ) -> Result<Vec<String>, HeadRefusal> {
        let failed = |why: String| HeadRefusal::new("head-worktree-failed", why);
        let (driver, repo) = fgos_git::GitDriver::open_at(self.root)
            .ok()
            .flatten()
            .ok_or_else(|| failed("the project is not a readable repository".into()))?;
        let canonical = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let want = canonical(path);
        let mut cursor = None;
        loop {
            let page = driver
                .list_worktrees(&repo, cursor, 4096)
                .map_err(|e| failed(format!("the worktrees cannot be listed: {e:?}")))?;
            for row in page.entries.into_iter().filter(|r| !r.bare) {
                if canonical(&PathBuf::from(os_string_of(row.path))) == want {
                    let have = row
                        .branch
                        .as_ref()
                        .and_then(|b| b.as_str().strip_prefix("refs/heads/").map(str::to_owned));
                    if have.as_deref() != Some(branch) {
                        return Err(HeadRefusal::new(
                            "head-worktree-mismatch",
                            format!(
                                "{} is a worktree on {}, not on {branch}",
                                path.display(),
                                have.unwrap_or_else(|| "a detached head".into())
                            ),
                        ));
                    }
                    self.link_installation(path)?;
                    return self.make_usable(path, usable, false);
                }
            }
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        // A branch that exists is checked out at its tip; a new one starts at what origin holds of it, else the trunk.
        let tip = |name: String| match fgos_git::RefName::parse(&name)
            .ok()
            .and_then(|name| driver.resolve_ref(&repo, &name).ok())
        {
            Some(fgos_git::RefValue::Direct(oid)) => Some(oid.as_str().to_owned()),
            _ => None,
        };
        let held = tip(format!("refs/heads/{branch}"))
            .or_else(|| tip(format!("refs/remotes/origin/{branch}")));
        // A head's own worktree starts where its discussion is: the trunk is fetched first, so a discussion that only
        // just reached origin is there.
        let base = match (usable, held) {
            (Some(usable), _) => {
                match branch_refresh::start_point(self.root, branch, usable.file, usable.role)
                    .map_err(|why| failed(format!("{}: {}", why.code, why.detail)))?
                {
                    branch_refresh::Start::At(oid) => oid.as_str().to_owned(),
                    branch_refresh::Start::Missing(looked) => {
                        return Err(discussion_missing(usable, looked.as_str()))
                    }
                }
            }
            (None, Some(oid)) => oid,
            (None, None) => match driver.resolve_trunk(&repo, None) {
                Ok(fgos_git::TrunkFact::Known { trunk, .. }) => trunk.as_str().to_owned(),
                _ => {
                    return Err(failed(
                        "the trunk of this project is not known, so the worktree has no base"
                            .into(),
                    ))
                }
            },
        };
        // The worktree door canonicalizes the destination's parent, so it must exist; only that directory is made.
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| failed(format!("{}: {e}", parent.display())))?;
        }
        let shown = path.display().to_string();
        let (status, stdout, stderr) = self
            .host(
                &[
                    "worktree", "create", &shown, "--branch", branch, "--base", &base, "--json",
                ],
                Duration::from_secs(120),
            )
            .map_err(|why| failed(format!("the worktree {shown} was not created: {why}")))?;
        if status != 0 {
            let said: String = format!("{stdout}{stderr}")
                .trim()
                .chars()
                .take(300)
                .collect();
            return Err(failed(format!(
                "the worktree {shown} was not created: {said}"
            )));
        }
        self.link_installation(path)?;
        self.make_usable(path, usable, true)
    }
    fn pin(&self, persona: &str) -> Result<(), HeadRefusal> {
        let install = crate::active_payload_root()
            .map_err(|why| HeadRefusal::new("persona-not-found", why))?;
        crate::wiring::unit_run_host::persona::check_agent_definition(persona, self.root, &install)
            .map_err(|why| HeadRefusal::new("persona-not-found", why))
    }
    fn handoff(&self, persona: &str, name: &str) -> Option<String> {
        let lineage = handoff::lineage_dir(&self.fgos_dir(), persona, name).ok()?;
        // The pending rotation's successor is the generation about to start, or one that started and has not
        // answered yet.
        let next = StartPorts::next_gen(self, persona, name);
        let awaited = [next, next.saturating_sub(1)]
            .into_iter()
            .any(|gen| handoff::awaits_answer(&lineage, gen).unwrap_or(false));
        if !awaited {
            return None;
        }
        handoff::read_latest(&lineage)
            .ok()
            .flatten()
            .map(|latest| latest.path.display().to_string())
    }
    fn runner_config(&self) -> Result<Value, HeadRefusal> {
        crate::wiring::unit_run_host::machine::load_runner_config(self.root).map_err(|e| {
            HeadRefusal::new(
                e.code
                    .clone()
                    .unwrap_or_else(|| "runner-config-invalid".into()),
                e.message,
            )
        })
    }
    fn persona_rigor(&self, persona: &str) -> Option<String> {
        let install = crate::active_payload_root().ok()?;
        crate::wiring::unit_run_host::persona::persona_rigor(persona, self.root, &install)
    }
    fn bind(
        &self,
        persona: &str,
        key: &str,
        rigor: &str,
        runner: &Value,
    ) -> Result<Value, HeadRefusal> {
        let ask = json!({
            "unit": { "id": key, "capability": "execute", "rigor": rigor, "writes": [] },
            "seat": "producer", "role": "producer", "persona": persona, "readOnly": true, "raiseAuthorized": false,
        });
        // A head lives in a pane: the seat is asked for with herdr present, its pane invocation, never its headless one.
        let session = json!({ "headless": false, "herdrPresent": true, "postureAtLaunch": true });
        let binding =
            crate::wiring::unit_run_host::accounts::bind_head(&ask, runner, &session, None)
                .map_err(|e| {
                    HeadRefusal::new(e.code.unwrap_or_else(|| "head-refused".into()), e.message)
                })?;
        if let Some(refused) = binding.get("refused").filter(|r| !r.is_null()) {
            let text = |k: &str| refused[k].as_str().unwrap_or_default().to_owned();
            let fix = refused["fix"]
                .as_str()
                .map(|f| format!("; {f}"))
                .unwrap_or_default();
            return Err(HeadRefusal::new(
                "bind-refused",
                format!(
                    "no seat can serve persona \"{persona}\": {}: {}{fix}",
                    text("reason"),
                    text("detail")
                ),
            ));
        }
        Ok(binding)
    }
    fn soft(&self, persona: &str) -> Result<f64, HeadRefusal> {
        let invalid = |why: String| HeadRefusal::new("start-refused", why);
        let section = super::rotation_section(self.root).map_err(invalid)?;
        fgos_session_host::rotation::decide::RotationConfig::from_section(&section)
            .and_then(|c| c.thresholds_for(persona))
            .map(|t| t.soft)
            .map_err(|e| invalid(e.to_string()))
    }
    fn kept_transcript(&self, run_dir: &str) -> Option<String> {
        let dir = fgos_execution::seat_session::seat_session_dir(Path::new(run_dir), None)?;
        let kept = std::fs::read_dir(&dir).ok()?.next().is_some();
        kept.then(|| dir.display().to_string())
    }
    fn opening(&self, request: &Value) -> Result<String, HeadRefusal> {
        let root = self.root.display().to_string();
        let args: Vec<String> = ["compose", "--protocol", "1", "--root", &root]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let (_, line) = crate::wiring::start_context::run(&args, &format!("{request}\n"));
        if let Some(refusal) = line.get("refusal").filter(|r| !r.is_null()) {
            return Err(HeadRefusal::new(
                "START_CONTEXT_REFUSED",
                format!(
                    "The start is refused: {}: {}",
                    refusal["code"].as_str().unwrap_or_default(),
                    refusal["message"].as_str().unwrap_or_default()
                ),
            ));
        }
        let Some(blocks) = line["result"]["blocks"].as_array() else {
            return Err(HeadRefusal::new(
                "START_CONTEXT_FAILED",
                format!(
                    "The start-context composer failed: {}",
                    line.get("error").unwrap_or(&line)
                ),
            ));
        };
        Ok(blocks
            .iter()
            .map(|b| b["text"].as_str().unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n\n"))
    }
    fn launch(&self, request: &Value) -> Result<Value, SessionLaunchError> {
        use crate::wiring::unit_run_host::session_attempt::{launch_session, SessionRequest};
        let request = SessionRequest::from_json(request)
            .map_err(|why| SessionLaunchError::new("error", why))?;
        let host = crate::wiring::execution_routes::attempt_host()
            .map_err(|why| SessionLaunchError::new("error", why))?;
        launch_session(&request, host, None).map(|placed| {
            json!({ "placement": { "host": placed.host, "key": placed.key }, "runDir": placed.run_dir })
        })
    }
    fn resume_held(&self, role: &str) -> bool {
        let until = std::time::Instant::now() + RESUME_WINDOW;
        loop {
            if !matches!(super::identity_holder(role), Ok(Some(_))) {
                return false;
            }
            if std::time::Instant::now() >= until {
                return true;
            }
            std::thread::sleep(RESUME_POLL);
        }
    }
    fn role_refusal(&self, key: &str) -> Option<(String, String)> {
        let runs = self.fgos_dir().join("assignments").join(key).join("runs");
        let mut attempts: Vec<String> = std::fs::read_dir(&runs)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        attempts.sort();
        // Only the newest run is read: it is the launch that just failed.
        let note: Value = serde_json::from_str(
            &std::fs::read_to_string(runs.join(attempts.last()?).join("start-refused.json"))
                .ok()?,
        )
        .ok()?;
        let code = note["code"].as_str()?;
        matches!(code, "head-role-not-bound" | "head-role-held" | POOL_FULL).then(|| {
            (
                code.to_owned(),
                note["why"].as_str().unwrap_or_default().to_owned(),
            )
        })
    }
    fn next_gen(&self, persona: &str, name: &str) -> u64 {
        let assignments = self.fgos_dir().join("assignments");
        (1..)
            .find(|gen| !assignments.join(head_key(persona, name, *gen)).exists())
            .unwrap_or(1)
    }
    fn activation_id(&self) -> Option<String> {
        fgos_host_runtime::activation::ready_activation(self.root)?["activationId"]
            .as_str()
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
    }
    fn now_ms(&self) -> i64 {
        super::now_ms()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use crate::wiring::record_fixture;

    fn runner(resume: bool) -> Value {
        let mut store = json!({ "use": "anthropic" });
        if resume {
            store["resumeArgs"] = json!(["--resume", "{sessionId}"]);
        }
        json!({ "executors": { "claude": { "invocations": [
            { "id": "pane", "command": "claude", "args": ["--x"], "credentialStore": store }
        ] } } })
    }

    #[test]
    fn a_slept_head_resumes_only_when_every_condition_holds_and_names_the_first_that_failed() {
        let binding = json!({ "executor": "claude", "invocation": "pane" });
        let old = json!({ "contextFraction": 0.2, "provider": "anthropic", "cliSessionId": "s1", "runDir": "/r/01" });
        let kept = |_: &str| Some("/r/01/session".to_owned());
        let none = |_: &str| None;
        let wake = |old: &Value, resume: bool, kept: &dyn Fn(&str) -> Option<String>| {
            decide_wake(old, &binding, &runner(resume), 0.5, kept)
        };
        assert_eq!(
            wake(&old, true, &kept),
            Wake {
                mode: "resume",
                reason: "below-soft-same-provider",
                seed: Some(("/r/01/session".into(), "s1".into()))
            }
        );
        let with = |key: &str, value: Value| {
            let mut o = old.clone();
            o[key] = value;
            o
        };
        for (old, resume, kept, reason) in [
            (
                with("resumeRefused", json!(true)),
                true,
                &kept as &dyn Fn(&str) -> Option<String>,
                "resume-refused",
            ),
            (
                with("contextFraction", Value::Null),
                true,
                &kept,
                "context-unmeasured",
            ),
            (
                with("contextFraction", json!(0.5)),
                true,
                &kept,
                "context-above-soft",
            ),
            (
                with("provider", Value::Null),
                true,
                &kept,
                "provider-unknown",
            ),
            (
                with("provider", json!("openai")),
                true,
                &kept,
                "provider-changed",
            ),
            (old.clone(), false, &kept, "resume-unsupported"),
            (
                with("cliSessionId", json!("")),
                true,
                &kept,
                "no-cli-session",
            ),
            (old.clone(), true, &none, "transcript-not-kept"),
        ] {
            assert_eq!(
                wake(&old, resume, kept),
                Wake {
                    mode: "fresh",
                    reason,
                    seed: None
                }
            );
        }
    }

    #[test]
    fn a_resumed_head_is_told_to_reread_its_plan_and_reuse_its_phase_worktree() {
        assert_eq!(
            wake_line(&json!({ "plan": "plans/261124-x/", "phase": "3" })),
            "You were asleep and are woken now; your transcript was resumed. Before anything else re-read plans/261124-x/plan.md and run `git worktree list`. Reuse the worktree 261124-x-p03 if it is listed. Then continue."
        );
        assert!(wake_line(&json!({})).contains("re-read your plan and"));
    }

    #[test]
    fn a_claude_head_gets_the_status_line_and_no_prompt_suggestions_and_another_cli_is_left_alone()
    {
        let merged = merge_claude_settings(&[json!("--settings"), json!("{\"a\":1}")]);
        let settings: Value = serde_json::from_str(merged[1].as_str().unwrap()).unwrap();
        assert_eq!(
            settings,
            json!({ "a": 1, "statusLine": { "type": "command", "command": STATUS_LINE_COMMAND, "refreshInterval": 15 }, "promptSuggestionEnabled": false })
        );
        let appended = merge_claude_settings(&[json!("--x")]);
        assert_eq!(appended.len(), 3);
        let inline = merge_claude_settings(&[json!("--settings={\"b\":2}")]);
        assert!(inline[0]
            .as_str()
            .unwrap()
            .starts_with("--settings={\"b\":2,\"statusLine\""));
        let binding = json!({ "executor": "claude", "invocation": "pane" });
        let out = with_head_settings(&runner(true), &binding);
        assert_eq!(
            out["executors"]["claude"]["invocations"][0]["args"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        let codex = json!({ "executor": "claude", "invocation": "pane", "cli": "codex" });
        assert_eq!(with_head_settings(&runner(true), &codex), runner(true));
    }

    #[test]
    fn the_tab_subject_drops_the_date_of_a_dated_directory_and_a_head_without_a_task_shows_its_name(
    ) {
        let task = |dir: &str| Task {
            kind: "plan",
            dir: dir.into(),
            path: String::new(),
            domain: None,
            row: None,
        };
        assert_eq!(subject_of("n", Some(&task("261124-1026-harden"))), "harden");
        assert_eq!(
            subject_of("n", Some(&task("ds-aaaaaaaaaa-x"))),
            "ds-aaaaaaaaaa-x"
        );
        assert_eq!(subject_of("miu", None), "miu");
        assert_eq!(
            head_worktree_of(Path::new("/w/proj"), "d"),
            PathBuf::from("/w/proj-worktrees/d")
        );
    }

    // Wiring proof of the cage into the start request (which persona carries `transcripts` is the permission
    // table's proof): a cage with a drafts name puts it in the grant, a cage without one leaves the key out.
    #[test]
    fn the_start_grant_carries_the_cages_transcripts_drafts_only_when_it_has_one() {
        let grant = |persona: &str| grant_of(&permissions::head_cage(persona, None).unwrap(), None);
        assert_eq!(
            grant("coach"),
            json!({ "writes": ["plans/reports"], "mailbox": false, "peers": false, "transcripts": "coach" })
        );
        assert_eq!(
            grant("planner"),
            json!({ "writes": ["plans"], "mailbox": false, "peers": false })
        );
    }

    /// The coding domain of this repository inside `project`.
    fn with_coding_domain(project: &Path) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding");
        let domain = project.join("domains/coding");
        std::fs::create_dir_all(domain.join("workflows")).unwrap();
        std::fs::copy(source.join("registry.yaml"), domain.join("registry.yaml")).unwrap();
        std::fs::copy(source.join("compiled.json"), domain.join("compiled.json")).unwrap();
        for file in std::fs::read_dir(source.join("workflows")).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), domain.join("workflows").join(file.file_name())).unwrap();
        }
    }

    /// `plan.md` of plan `d` with the frontmatter `front` but a status that is not `recorded`.
    #[cfg(unix)]
    fn wrong_status_file(root: &Path, front: &str, recorded: &str) {
        let wrong = if recorded == "done" { "ready" } else { "done" };
        let front = front.replace(&format!("status: {recorded}"), &format!("status: {wrong}"));
        std::fs::write(root.join("plans/d/plan.md"), format!("---\n{front}\n---\n")).unwrap();
    }

    // Why no existing test proves it: the tests beside it name single bindings; this is every head a direct start can
    // be against every state the record holds of its bound artifact, whatever the file says, when nobody recorded
    // an intent.
    #[cfg(unix)]
    #[test]
    fn a_direct_start_names_the_workflow_of_the_bound_artifacts_state_or_none() {
        let Some(machines) = record_fixture::machines(
            module_path!(),
            "a_direct_start_names_the_workflow_of_the_bound_artifacts_state_or_none",
        ) else {
            return;
        };
        let root = machines.project.clone();
        with_coding_domain(&root);
        std::fs::create_dir_all(root.join("plans/d")).unwrap();
        let states = [
            ("backlog", ""),
            ("discussion", "status: open"),
            ("discussion", "status: settled"),
            ("discussion", "status: paused"),
            ("plan", "status: draft"),
            ("plan", "status: ready"),
            ("plan", "status: running"),
            ("plan", "status: ready\nlane: fast"),
            ("plan", "status: done"),
        ];
        let named = |persona: &str| -> Vec<Option<String>> {
            states
                .iter()
                .map(|(kind, front)| {
                    if let Some(status) = front.strip_prefix("status: ") {
                        let status = status.lines().next().unwrap();
                        machines.record_status(&root, &format!("{kind}:d"), status);
                        wrong_status_file(&root, front, status);
                    }
                    let task = Task {
                        kind,
                        dir: "d".into(),
                        path: "plans/d/plan.md".into(),
                        domain: Some("coding".into()),
                        row: None,
                    };
                    workflow_of(&root, persona, &task).map(|(id, _)| id)
                })
                .collect()
        };
        let at = |found: &[(usize, &str)]| -> Vec<Option<String>> {
            let mut all = vec![None; states.len()];
            for (index, id) in found {
                all[*index] = Some((*id).to_owned());
            }
            all
        };
        assert_eq!(named("planner"), at(&[(2, "coding/plan")]));
        assert_eq!(named("shaper"), at(&[(1, "coding/shape")]));
        assert_eq!(
            named("lead"),
            at(&[
                (5, "coding/deliver"),
                (6, "coding/deliver"),
                (7, "coding/fix-fast")
            ])
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_bound_plan_with_a_route_names_its_workflow_to_the_head_that_runs_it() {
        let Some(machines) = record_fixture::machines(
            module_path!(),
            "a_bound_plan_with_a_route_names_its_workflow_to_the_head_that_runs_it",
        ) else {
            return;
        };
        let root = machines.project.clone();
        with_coding_domain(&root);
        std::fs::create_dir_all(root.join("plans/d")).unwrap();
        machines.record_status(&root, "plan:d", "running");
        wrong_status_file(&root, "status: running", "running");
        let task = Task {
            kind: "plan",
            dir: "d".into(),
            path: "plans/d/plan.md".into(),
            domain: Some("coding".into()),
            row: None,
        };

        assert_eq!(
            workflow_of(&root, "lead", &task),
            Some(("coding/deliver".to_owned(), None)),
            "a delivery declares no rigor for its lead"
        );
        assert_eq!(
            workflow_of(&root, "planner", &task),
            None,
            "the lead runs it, not a planner"
        );
        let request = head_start_request(
            "lead",
            "a",
            "head-lead-a-1",
            &root,
            "claude",
            None,
            None,
            Some(&task),
            Some("coding/deliver"),
        );
        assert_eq!(request["payloads"][1]["workflow"], "coding/deliver");
        machines.record_status(&root, "plan:d", "ready");
        wrong_status_file(&root, "lane: fast\nstatus: ready", "ready");
        assert_eq!(
            workflow_of(&root, "lead", &task),
            Some(("coding/fix-fast".to_owned(), Some("low".to_owned()))),
            "the fast lane has its own workflow, which declares its lead's rigor"
        );
    }

    // No other test starts a head on a row no file of this checkout holds.
    #[cfg(unix)]
    #[test]
    fn the_domain_choice_of_a_row_with_no_file_reads_its_title_from_the_record() {
        let Some(machines) = record_fixture::machines(
            module_path!(),
            "the_domain_choice_of_a_row_with_no_file_reads_its_title_from_the_record",
        ) else {
            return;
        };
        machines.add_row("tsk-9ab", "Ship the newsletter");
        let task = Task {
            kind: "backlog",
            dir: "tsk-9ab".into(),
            path: "fgos backlog show tsk-9ab".into(),
            domain: None,
            row: None,
        };

        assert_eq!(
            domain_input(&machines.project, &task),
            Some(json!({"title": "Ship the newsletter", "description": ""}))
        );
    }

    #[test]
    fn the_start_request_names_the_task_handoff_question_and_domain() {
        let task = Task {
            kind: "discussion",
            dir: "d".into(),
            path: "plans/discussions/d/DISCUSSION.md".into(),
            domain: Some("coding".into()),
            row: None,
        };
        let request = head_start_request(
            "shaper",
            "a",
            "head-shaper-a-2",
            Path::new("/w/proj"),
            "claude",
            Some("/h.md"),
            Some("q1"),
            Some(&task),
            None,
        );
        assert_eq!(
            request,
            json!({
                "facts": { "sessionType": "head", "persona": "shaper", "project": "proj", "agentCli": "claude", "agentLifecycle": "rotate", "domain": "coding" },
                "payloads": [
                    { "kind": "session", "name": "a" },
                    { "kind": "task", "path": "plans/discussions/d", "itemKind": "discussion" },
                    { "kind": "handoff", "path": "/h.md" },
                    { "kind": "for-question", "questionId": "q1" },
                ],
                "delivery": "opening",
                "launch": "head-shaper-a-2",
            })
        );
    }

    // Why no existing test proves it: what a head that opened on a row is told is new, and no launch is needed to see it.
    #[test]
    fn a_head_that_opened_on_a_row_is_told_the_row_its_branch_worktree_and_any_discussion_only() {
        let row = "p-aaaaaaaaaa";
        let said = |kind, dir: &str, row: Option<&str>| {
            let task = Task {
                kind,
                dir: dir.into(),
                path: "plans/x".into(),
                domain: None,
                row: row.map(str::to_owned),
            };
            head_start_request(
                "shaper",
                "t-p-aaaaaaaaaa",
                "k",
                Path::new("/w/proj"),
                "claude",
                None,
                None,
                Some(&task),
                None,
            )["payloads"][2]["text"]
                .clone()
        };
        assert_eq!(
            said("backlog", row, Some(row)),
            "Backlog row: p-aaaaaaaaaa\nBranch: discussion/p-aaaaaaaaaa\nWorktree: /w/proj-worktrees/p-aaaaaaaaaa"
        );
        assert_eq!(
            said("discussion", "ds-aaaaaaaaaa-d", Some(row)),
            "Backlog row: p-aaaaaaaaaa\nBranch: discussion/ds-aaaaaaaaaa-d\nWorktree: /w/proj-worktrees/ds-aaaaaaaaaa-d\nDiscussion: ds-aaaaaaaaaa-d"
        );
        assert_eq!(said("discussion", "ds-aaaaaaaaaa-d", None), Value::Null);
    }

    #[test]
    fn a_head_start_carries_the_lineages_handoff_only_while_a_successor_awaits_its_answer() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-handoff-awaited-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let lineage = root.join(".fgos/runtime/session-rotation/planner-a");
        std::fs::create_dir_all(&lineage).unwrap();
        std::fs::write(lineage.join("261220-1500-abcd1234.md"), "handoff").unwrap();
        std::fs::write(
            lineage.join("latest.json"),
            r#"{"file":"261220-1500-abcd1234.md","rotate":"soft"}"#,
        )
        .unwrap();
        std::fs::write(lineage.join("rotation.json"), r#"{"gen":1}"#).unwrap();
        let ports = HostStart { root: &root };
        let lifecycle = |handoff: Option<&str>| {
            head_start_request(
                "planner",
                "a",
                "head-planner-a-1",
                &root,
                "claude",
                handoff,
                None,
                None,
                None,
            )["facts"]["agentLifecycle"]
                .clone()
        };

        let pending = ports.handoff("planner", "a");
        assert!(pending.is_some(), "a successor still awaits it");
        assert_eq!(lifecycle(pending.as_deref()), "rotate");

        std::fs::write(lineage.join("answered.json"), r#"{"gen":1}"#).unwrap();
        let consumed = ports.handoff("planner", "a");
        assert_eq!(consumed, None, "the successor answered: it is consumed");
        assert_eq!(lifecycle(consumed.as_deref()), "start");
        let _ = std::fs::remove_dir_all(&root);
    }
}
