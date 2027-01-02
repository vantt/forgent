//! The host side of a head's relay verbs (`fgos_run_supervisor::head_relay`): the ports its rules ask, and the two
//! internal routes that run them.
//!
//! - `fgos internal head-relay --protocol 1 --run-dir <attemptDir>` (the request on stdin): the route child the run
//!   supervisor starts for `land`, `supervisor widen`, `run`, `ticket`, `worktree create`, `metrics record`
//!   and `supervisor done`. The caller is the attempt's envelope, never the request; it prints one line and exits.
//! - `fgos internal head-ticket --ticket <file>`: the detached runner of a long verb's ticket. It runs this host
//!   (never the ticket's `hostBin`), only for a ticket file inside a head folder of the project the ticket names and
//!   only an argv the permission table grants that head as a policy verb; it settles the ticket and wakes the head.
//!   `--stop-self --wait-pid <pid> --persona <p> --name <n> --project-root <dir> --reason <text> [--worktree <dir>]`
//!   is the detached stop of a head that ends its own session (`supervisor done`, `session finish`): it waits for the
//!   route that started it to exit, stops that head, then removes the named worktree if it is delivered.
//!
//! The caller's plan is read at the trunk tip (a lead or planner head name is the project handle prefix, `-`, and a
//! plan directory prefix, or the exact tagged name of a long directory; `portfolio::head_name` writes it), its
//! footprint from the host's `supervisor footprint`, which joins the pending widens.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fgos_git::{GitDriver, Inspect, PathValue, RefName, RefValue, RepoHandle, TrunkFact};
use fgos_process::spawn::{run_bounded_command, Outcome as BoundedOutcome};
use fgos_run_supervisor::head_relay::{
    relay, BranchScope, Caller, CallerPlan, Ceilings, DiscussionScope, FinishFacts, FirstLand,
    FrameApproval, FrameCeiling, PlanFileLand, Refusal, RelayPorts,
};
use fgos_run_supervisor::head_request_names::{HEAD_TICKET_ENV, HEAD_TICKET_PROGRESS_ENV};
use fgos_run_supervisor::head_ticket;
use fgos_supervision::plan_guard::{self, PlanModel, PlanRules};
use fgos_supervision::portfolio;
use fgos_work_item::model::view::View;
use serde_json::{json, Value};

const EXIT_DONE: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_ERROR: i32 = 70;
const PROTOCOL: u64 = 1;
/// Slightly under the supervisor's 60 s verb bound, so the host's own answer, not a kill, is what the head reads.
const HOST_VERB_TIMEOUT: Duration = Duration::from_secs(55);
/// A reply frame holds 65536 bytes with its own envelope; a host answer over this is refused, never lost.
const HOST_ANSWER_MAX_BYTES: usize = 60_000;
const MAX_REQUEST_BYTES: u64 = 4 * 1024 * 1024;
/// How long a ticket's verb may run, how long its wake may take, and how long a stop waits for its route.
const RUNNER_TIMEOUT: Duration = Duration::from_secs(2 * 60 * 60);
const WAKE_TIMEOUT: Duration = Duration::from_secs(10);
const STOP_WAIT: Duration = Duration::from_secs(15);
const STOP_GRACE: Duration = Duration::from_secs(1);
const SECRETARY_RUN_DEFAULTS: (u64, &str) = (15, "standard");
const MAX_PLAN_BYTES: usize = 4 * 1024 * 1024;

fn refusal(code: &str, message: impl Into<String>) -> Refusal {
    Refusal::new(code, message)
}

fn host_bin() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("fgos"))
}

fn iso_now() -> String {
    fgos_identity::text::iso_utc_now()
}

/// The caller as the attempt envelope names it.
struct Envelope {
    role: String,
    persona: String,
    name: String,
    writes: Vec<String>,
    project_root: PathBuf,
    /// Where the session runs: the project checkout or a linked worktree of it.
    cwd: PathBuf,
    /// The attempt's own unit run id: the key a rotation successor answers under.
    #[cfg_attr(not(unix), allow(dead_code))]
    unit_run_id: String,
}

fn read_envelope(run_dir: &Path) -> Result<Envelope, Refusal> {
    let invalid = |detail: String| refusal("envelope-invalid", detail);
    let envelope = fgos_run_supervisor::envelope::read_verified(&run_dir.join("envelope.json"))
        .map_err(invalid)?;
    if !envelope["session"]["requestSocketPath"].is_string() {
        return Err(invalid("the envelope has no request socket".into()));
    }
    let session = &envelope["session"];
    let cwd = envelope["cwd"].as_str().filter(|c| !c.is_empty());
    let role = session["role"].as_str().filter(|r| !r.is_empty());
    let (Some(3), Some(cwd), Some(role)) = (envelope["v"].as_u64(), cwd, role) else {
        return Err(invalid("the envelope is not a session attempt".into()));
    };
    let project_root = session["projectRoot"]
        .as_str()
        .filter(|p| Path::new(p).is_absolute())
        .unwrap_or(cwd);
    let persona = session["persona"]
        .as_str()
        .map(str::to_string)
        .or_else(|| fgos_session_host::permissions::persona_of_role(role).map(str::to_string))
        .unwrap_or_default();
    Ok(Envelope {
        role: role.to_string(),
        name: session["name"].as_str().unwrap_or_default().to_string(),
        writes: serde_json::from_value(session["writes"].clone()).unwrap_or_default(),
        persona,
        project_root: PathBuf::from(project_root),
        cwd: PathBuf::from(cwd),
        unit_run_id: envelope["unitRunId"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    })
}

/// The ports of one request, in the project of its envelope.
struct HostPorts<'a> {
    envelope: &'a Envelope,
    id: &'a str,
    /// The discussions this request claimed; the ticket of a land carries them to its runner.
    claimed: std::cell::RefCell<BTreeSet<String>>,
    /// The directories the scope of this request admitted as new; the ticket of a land carries them to its runner.
    new_dirs: std::cell::RefCell<BTreeSet<String>>,
}

impl HostPorts<'_> {
    fn root(&self) -> &Path {
        &self.envelope.project_root
    }

    /// [`RelayPorts::host_call`] without the reply bound, for an answer the host reads and does not pass on.
    fn host_data(&self, argv: &[String], input: Option<&str>) -> Result<Value, Refusal> {
        let mut command = std::process::Command::new(host_bin());
        command.args(argv).current_dir(self.root());
        let output =
            match run_bounded_command(command, input.map(str::as_bytes), HOST_VERB_TIMEOUT, |_| ())
            {
                Ok(BoundedOutcome::Exited(output)) => output,
                Ok(BoundedOutcome::TimedOut { .. }) => {
                    return Err(refusal(
                        "host-failed",
                        "the host verb did not answer in time",
                    ))
                }
                Err(e) => return Err(refusal("host-failed", format!("the host did not run: {e}"))),
            };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let line = head_ticket::last_json_object(&stdout);
        if output.status.success() {
            let line = line.ok_or_else(|| {
                refusal(
                    "host-output-unreadable",
                    "the host verb printed no JSON document",
                )
            })?;
            let data = line.get("data").cloned().unwrap_or(line);
            return Ok(data);
        }
        let (code, message) =
            head_ticket::refusal_of(&String::from_utf8_lossy(&output.stderr), line.as_ref());
        Err(refusal(
            code.as_deref().unwrap_or("host-failed"),
            message
                .unwrap_or_else(|| {
                    format!("the host verb ended with exit {:?}", output.status.code())
                })
                .chars()
                .take(500)
                .collect::<String>(),
        ))
    }

    /// The linked worktree the session runs in; `None` for one in the project checkout or in a directory that is gone.
    fn session_worktree(&self) -> Option<&Path> {
        let cwd = self.envelope.cwd.as_path();
        let real = cwd.canonicalize().ok()?;
        (self.root().canonicalize().ok()? != real).then_some(cwd)
    }

    /// The work-item record, which holds the status of every plan and discussion, as one fold of the stream.
    fn record(&self) -> Result<fgos_work_item::model::view::View, String> {
        super::backlog_host::view(self.root(), "head-relay").map_err(|r| r.code.to_string())
    }

    /// The discussion directory of the calling head, read at the tip of `branch` when that is a discussion branch.
    fn discussion_dir(&self, branch: &str) -> Result<String, Refusal> {
        discussion_of_head(
            self.root(),
            &self.envelope.persona,
            &self.envelope.name,
            branch,
        )
    }

    /// The linked worktree the caller's permission row declares.
    fn declared_worktree(&self) -> Option<fgos_session_host::permissions::CageWorktree> {
        // The cage of a lead is asked with a plan directory; only its worktree is read here.
        fgos_session_host::permissions::head_cage(&self.envelope.persona, Some("plan"))
            .ok()?
            .worktree
    }

    /// The scope of a discussion branch: the workflows of the main checkout, what the head's claims say is its own,
    /// and what `branch` changes against the trunk.
    fn discussion_scope(&self, branch: &str) -> Result<DiscussionScope, Refusal> {
        let (persona, name) = (&self.envelope.persona, &self.envelope.name);
        let role = &self.envelope.role;
        let row = opened_row(self.root(), persona, name);
        let claimed = || {
            super::head_claim::discussion_claims(self.root(), role).map_err(|why| {
                refusal(
                    "claim-unreadable",
                    format!("the discussion claims could not be read ({why})"),
                )
            })
        };
        // A head on a row owns what it holds the claim of; its branch is the row's or that of a discussion it owns.
        // Any other head is bound to the one discussion it is named after.
        let (branches, dirs, mut claims) = match &row {
            None => {
                let dir = self.discussion_dir(branch)?;
                (vec![format!("discussion/{dir}")], vec![dir], None)
            }
            Some(row) => {
                let claims = claimed()?;
                let dirs: Vec<String> = discussion_dirs(self.root(), branch)?
                    .into_iter()
                    .filter(|dir| claims.owns(dir))
                    .collect();
                let branches = std::iter::once(row)
                    .chain(&dirs)
                    .map(|own| format!("discussion/{own}"))
                    .collect();
                (branches, dirs, Some(claims))
            }
        };
        let main = fgos_git::main_checkout_root(self.root())
            .ok()
            .flatten()
            .unwrap_or_else(|| self.root().to_path_buf());
        let law = super::workflow_laws::land_scope(&main, crate::active_payload_root, persona);
        let mut scope = DiscussionScope {
            branches,
            by_claim: row.is_some(),
            dirs,
            own: law.own,
            new_under: law.new_under.into_iter().collect(),
            ..Default::default()
        };
        // With no directory to make, the land's own footprint check judges the branch.
        if !scope.branches.iter().any(|own| own == branch)
            || (scope.new_under.is_empty() && row.is_none())
        {
            return Ok(scope);
        }
        let (driver, repo) = open_repo(&main)?;
        let trunk = known_trunk(&driver, &repo)?;
        let head = branch_head(&driver, &repo, branch)?;
        let base = merge_base(&driver, &repo, &trunk[0], &head, branch)?;
        scope.changed = changed_between(&driver, &repo, &base, &head)?;
        let children: BTreeSet<String> = scope
            .changed
            .iter()
            .flat_map(|path| {
                scope.new_under.iter().filter_map(move |parent| {
                    let rest = path.strip_prefix(parent.as_str())?.strip_prefix('/')?;
                    Some(format!("{parent}/{}", rest.split_once('/')?.0))
                })
            })
            .collect();
        if claims.is_none() && !children.is_empty() {
            claims = Some(claimed()?);
        }
        let dir_name = |path: &str| path.rsplit('/').next().unwrap_or(path).to_owned();
        for child in &children {
            let mut on_trunk = false;
            for at in std::iter::once(&base).chain(&trunk) {
                on_trunk = on_trunk || held_at(&driver, &repo, at, child)?;
            }
            // A directory another head made but did not land yet is its own too: its claim says so.
            if on_trunk
                || claims
                    .as_ref()
                    .is_some_and(|claims| claims.held_by_another(&dir_name(child)))
            {
                scope.held.insert(child.clone());
            }
        }
        self.new_dirs
            .borrow_mut()
            .extend(children.difference(&scope.held).cloned());
        let Some(row) = row else {
            return Ok(scope);
        };
        let names_row = |at, path: &str| -> Result<bool, Refusal> {
            let file = format!("{path}/DISCUSSION.md");
            let bytes = blob_bytes(&driver, &repo, at, &file).map_err(|why| {
                refusal(
                    "land-branch-unknown",
                    format!("{file} cannot be read: {why}"),
                )
            })?;
            Ok(bytes.is_some_and(|bytes| {
                super::supervision::sources_of_text(
                    &String::from_utf8_lossy(&bytes),
                    &dir_name(path),
                )
                .contains(&row)
            }))
        };
        // A first land is judged by what the trunk holds: a claim says who works on a directory, not that anything
        // of it was published, so a land that died behind its claim changes nothing here.
        for dir in &scope.dirs {
            let path = format!("{DISCUSSION_ROOT}/{dir}");
            for at in &trunk {
                if held_at(&driver, &repo, at, &path)? && names_row(at, &path)? {
                    return Ok(scope);
                }
            }
        }
        let mut naming = Vec::new();
        for child in &children {
            if !scope.held.contains(child) && names_row(&head, child)? {
                naming.push(child.clone());
            }
        }
        scope.first = Some(FirstLand { row, naming });
        Ok(scope)
    }

    /// A shaper's discussion: its address, its recorded status, and which open questions it may leave behind.
    fn shaper_artifact(&self, outstanding: &mut Vec<String>) -> (String, String, OpenAllowed) {
        let unknown = || {
            (
                "its discussion".to_owned(),
                String::new(),
                OpenAllowed::None,
            )
        };
        let dir = match self.discussion_dir("") {
            Ok(dir) => dir,
            Err(r) => {
                outstanding.push(format!("its discussion cannot be read ({})", r.code));
                return unknown();
            }
        };
        let short = portfolio::discussion_id(&dir).map(|id| format!("discussion:{id}"));
        let long = format!("discussion:{dir}");
        let address = short.clone().unwrap_or_else(|| long.clone());
        let record = match self.record() {
            Ok(record) => record,
            Err(why) => {
                outstanding.push(format!("the record of {address} cannot be read ({why})"));
                return unknown();
            }
        };
        let states: Vec<&str> = short
            .iter()
            .chain([&long])
            .filter_map(|key| record.artifacts.get(key)?.status.as_deref())
            .collect();
        let state = ["settled", "paused"]
            .into_iter()
            .find(|wanted| states.contains(wanted))
            .or_else(|| states.first().copied())
            .unwrap_or("not recorded");
        let allowed = match state {
            "paused" => OpenAllowed::All,
            "settled" => {
                let file = self
                    .root()
                    .join(DISCUSSION_ROOT)
                    .join(&dir)
                    .join("DISCUSSION.md");
                match std::fs::read_to_string(&file) {
                    Ok(text) => OpenAllowed::Listed(handoff_of(&text)),
                    Err(e) => {
                        outstanding.push(format!(
                            "the hand-off block of {address} cannot be read ({e})"
                        ));
                        OpenAllowed::None
                    }
                }
            }
            _ => {
                outstanding.push(format!("{address} is {state}, neither settled nor paused"));
                OpenAllowed::None
            }
        };
        (address, state.to_owned(), allowed)
    }

    /// A planner's plans: every plan at the trunk tip that names its backlog row or discussion in `source` (a
    /// withdrawn one aside), else the plan its own name resolves to.
    fn planner_artifact(&self, outstanding: &mut Vec<String>) -> (String, String) {
        let unknown = || ("its plan".to_owned(), String::new());
        let found = plans_of_planner(self.root(), &self.envelope.persona, &self.envelope.name);
        let (plans, record) = match (found, self.record()) {
            (Ok(plans), Ok(record)) => (plans, record),
            (Err(r), _) => {
                outstanding.push(format!("its plan cannot be read ({})", r.code));
                return unknown();
            }
            (_, Err(why)) => {
                outstanding.push(format!("the record of its plan cannot be read ({why})"));
                return unknown();
            }
        };
        let (mut names, mut states) = (Vec::new(), Vec::new());
        for dir in plans {
            let address = format!("plan:{dir}");
            let state = record
                .artifacts
                .get(&address)
                .and_then(|facts| facts.status.clone())
                .unwrap_or_else(|| "draft".to_owned());
            if state == "withdrawn" {
                continue;
            }
            if state == "draft" {
                outstanding.push(format!("{address} is still draft"));
            }
            names.push(address);
            states.push(state);
        }
        if names.is_empty() {
            outstanding.push("no plan names its discussion or row in source".to_owned());
            return unknown();
        }
        (names.join(", "), states.join(", "))
    }

    /// The questions this role asked that still wait for an answer or an ack.
    fn outstanding_questions(&self, allowed: &OpenAllowed, outstanding: &mut Vec<String>) {
        let argv = ["questions", "--all", "--json"].map(String::from);
        let answer = self.host_data(&argv, None);
        let rows = answer
            .as_ref()
            .ok()
            .and_then(|data| data["questions"].as_array());
        let Some(rows) = rows else {
            let why = answer
                .as_ref()
                .err()
                .map_or("no question list", |r| &r.code);
            outstanding.push(format!("its questions cannot be read ({why})"));
            return;
        };
        outstanding.extend(
            rows.iter()
                .filter_map(|row| question_outstanding(row, &self.envelope.role, allowed)),
        );
    }

    /// The tickets of this role whose verb still runs.
    fn outstanding_tickets(&self, outstanding: &mut Vec<String>) {
        let unreadable = |why: String| format!("its tickets cannot be read ({why})");
        let dir = match head_ticket::ticket_dir(self.root(), &self.envelope.role) {
            Ok(dir) => dir,
            Err(r) => return outstanding.push(unreadable(r.code)),
        };
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => return outstanding.push(unreadable(e.to_string())),
        };
        for entry in entries {
            let name = match entry {
                Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
                Err(e) => return outstanding.push(unreadable(e.to_string())),
            };
            let Some(id) = name.strip_suffix(".json") else {
                continue;
            };
            // Read through the ticket's own door, which judges a runner that is gone as failed.
            match self.read_tickets(Some(id), 0.0) {
                Ok(ticket) if ticket["state"] == "running" => {
                    let verb = ticket["verb"].as_str().unwrap_or_default();
                    outstanding.push(format!("ticket {id} ({verb}) is still running"));
                }
                Ok(_) => {}
                Err(r) => outstanding.push(format!("ticket {id} cannot be read ({})", r.code)),
            }
        }
    }

    /// Work of the session's linked worktree that only it holds: uncommitted changes, commits not in the trunk.
    fn outstanding_worktree(&self, outstanding: &mut Vec<String>) {
        let Some(worktree) = self.session_worktree() else {
            return;
        };
        let at = worktree.display();
        match worktree_work(self.root(), worktree) {
            Ok((dirty, ahead)) => {
                if dirty {
                    outstanding.push(format!("{at} has uncommitted changes"));
                }
                if ahead {
                    outstanding.push(format!("{at} has commits that are not in the trunk"));
                }
            }
            Err(why) => outstanding.push(format!("{at} cannot be read ({why})")),
        }
    }
}

/// Which open questions a finishing head may leave: none, all (a paused discussion), or the ones the text names (the
/// hand-off block of a settled one).
enum OpenAllowed {
    None,
    All,
    Listed(String),
}

/// Why the listed question `row` keeps the head of `role` open, or `None`.
fn question_outstanding(row: &Value, role: &str, allowed: &OpenAllowed) -> Option<String> {
    let asked_here = row["asker"]["roles"]
        .as_array()
        .is_some_and(|roles| roles.iter().any(|r| r == role));
    if !asked_here {
        return None;
    }
    let id = row["id"].as_str().unwrap_or("with no id");
    // A defaulted question stays open to its asker until it acks the default.
    let open = match row["state"].as_str() {
        Some("open") => true,
        Some("defaulted") => row["acked"].is_null(),
        Some("answered") => return Some(format!("question {id} is answered but not acked")),
        _ => false,
    };
    let left = match allowed {
        OpenAllowed::All => true,
        OpenAllowed::Listed(handoff) => handoff.contains(id),
        OpenAllowed::None => false,
    };
    (open && !left).then(|| format!("question {id} is open"))
}

/// The text of every `## Hand-off ...` section of a discussion.
fn handoff_of(text: &str) -> String {
    let mut inside = false;
    let mut block = String::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            let heading = heading.to_ascii_lowercase();
            inside = heading.starts_with("hand-off") || heading.starts_with("handoff");
        }
        if inside {
            block.push_str(line);
            block.push('\n');
        }
    }
    block
}

/// Whether the linked worktree has uncommitted changes, and whether it has commits the trunk holds neither as they are
/// nor as equal patches.
fn worktree_work(root: &Path, worktree: &Path) -> Result<(bool, bool), String> {
    let unreadable = |r: Refusal| r.code;
    let (driver, repo) = open_repo(root).map_err(unreadable)?;
    let tip = trunk_tip(&driver, &repo).map_err(unreadable)?;
    let (own, tree) = open_repo(worktree).map_err(unreadable)?;
    let dirty = own
        .has_uncommitted_work(&tree, worktree, repo.trusted_main_root())
        .map_err(|e| e.cause)?;
    let head = own
        .resolve_commit_ref(&tree, "HEAD")
        .map_err(|e| e.cause)?
        .ok_or_else(|| "it has no HEAD commit".to_owned())?;
    let delivered = driver.ancestry(&repo, &head, &tip).map_err(|e| e.cause)?
        || driver
            .unmatched_commit_count(&repo, &tip, &head)
            .map_err(|e| e.cause)?
            == 0;
    Ok((dirty, !delivered))
}

/// The `frameCeiling` of a `supervisor footprint` answer: absent for a plan with none, `None` when it is there but
/// cannot be read.
pub(super) fn frame_ceiling(value: &serde_json::Value) -> Option<Option<FrameCeiling>> {
    if value.is_null() {
        return Some(None);
    }
    let approval = match value.get("question") {
        None => None,
        Some(question) => Some(FrameApproval {
            question: question.as_str()?.to_owned(),
            rigor_floors: value["rigorFloors"]
                .as_array()?
                .iter()
                .map(|r| r.as_str().map(str::to_owned))
                .collect::<Option<_>>()?,
        }),
    };
    Some(Some(FrameCeiling {
        dispatches: value["dispatches"].as_u64()?,
        mutating_dispatches: value["mutatingDispatches"].as_u64()?,
        approval,
    }))
}

impl RelayPorts for HostPorts<'_> {
    fn plan_of_caller(&self) -> Result<CallerPlan, Refusal> {
        let dir = plan_of_head(self.root(), &self.envelope.persona, &self.envelope.name)?;
        let answer = self.host_call(
            &[
                "supervisor".into(),
                "footprint".into(),
                dir.clone(),
                "--json".into(),
            ],
            None,
        )?;
        let footprint: Option<Vec<String>> = answer["footprint"].as_array().and_then(|list| {
            list.iter()
                .map(|e| e.as_str().map(str::to_string))
                .collect()
        });
        match footprint {
            Some(footprint) => Ok(CallerPlan {
                frame_ceiling: frame_ceiling(&answer["frameCeiling"]).ok_or_else(|| {
                    refusal(
                        "host-output-unreadable",
                        format!("the host answered an unreadable frame ceiling for plan {dir}"),
                    )
                })?,
                dir,
                footprint,
            }),
            None => Err(refusal(
                "host-output-unreadable",
                format!("the host answered no footprint for plan {dir}"),
            )),
        }
    }

    fn land_scope(&self, branch: &str) -> Result<BranchScope, Refusal> {
        match self.declared_worktree() {
            None => Ok(BranchScope::NoBranch),
            Some(worktree) if worktree.branch.starts_with("discussion/") => {
                self.discussion_scope(branch).map(BranchScope::Discussion)
            }
            Some(_) => Ok(BranchScope::Plan),
        }
    }

    fn publishes_by_claim(&self) -> bool {
        opened_row(self.root(), &self.envelope.persona, &self.envelope.name).is_some()
    }

    fn claim_discussion(&self, dir: &str) -> Result<(), Refusal> {
        let (persona, role) = (&self.envelope.persona, &self.envelope.role);
        super::head_claim::claim_discussion(self.root(), dir, persona, role)
            .map_err(|(code, detail)| refusal(&code, not_claimed(dir, &detail)))?;
        self.claimed.borrow_mut().insert(dir.to_owned());
        Ok(())
    }

    fn plan_bound(&self) -> bool {
        self.declared_worktree()
            .is_some_and(|worktree| !worktree.branch.starts_with("discussion/"))
    }

    fn secretary_ceilings(&self) -> Result<Ceilings, Refusal> {
        let read = |key: &str| {
            fgos_config::provider::effective_value(self.root(), &format!("secretary.run.{key}"))
                .map_err(|r| refusal("config-unreadable", format!("{r:?}")))
        };
        Ok(Ceilings {
            max_minutes: read("maxMinutes")?
                .and_then(|v| v.as_u64())
                .unwrap_or(SECRETARY_RUN_DEFAULTS.0),
            tier: read("tier")?
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_else(|| SECRETARY_RUN_DEFAULTS.1.to_string()),
        })
    }

    fn linked_worktree(&self, dir: &str) -> bool {
        let dir = Path::new(dir);
        dir.is_absolute()
            && std::path::absolute(dir).ok() != std::path::absolute(self.root()).ok()
            && std::fs::metadata(dir.join(".git")).is_ok_and(|m| m.is_file())
    }

    fn host_call(&self, argv: &[String], input: Option<&str>) -> Result<Value, Refusal> {
        let data = self.host_data(argv, input)?;
        let size = data.to_string().len();
        if size > HOST_ANSWER_MAX_BYTES {
            return Err(refusal(
                "reply-too-large",
                format!("the host verb answered {size} bytes, over the {HOST_ANSWER_MAX_BYTES} one reply carries"),
            ));
        }
        Ok(data)
    }

    fn start_ticket(&self, verb: &str, argv: Vec<String>) -> Result<Value, Refusal> {
        let host = host_bin();
        let (file, mut ticket) = head_ticket::create(
            self.root(),
            &self.envelope.role,
            self.id,
            verb,
            &argv,
            &host.to_string_lossy(),
            &iso_now(),
        )?;
        // The runner of a land takes these claims again: a keeper pass may give one back before it starts.
        // It also looks again, after its refresh, at the directories admitted as new.
        let (claimed, new_dirs) = (self.claimed.borrow(), self.new_dirs.borrow());
        if verb == "land" && !(claimed.is_empty() && new_dirs.is_empty()) {
            ticket["claims"] = json!(*claimed);
            ticket["newDirs"] = json!(*new_dirs);
            head_ticket::write(&file, &ticket, false).map_err(|e| {
                refusal(
                    "verb-failed",
                    format!("the ticket could not be written: {e}"),
                )
            })?;
        }
        start_runner(&file, &ticket, self.root())?;
        Ok(json!({ "ticket": self.id, "state": "running" }))
    }

    fn read_tickets(&self, id: Option<&str>, wait_s: f64) -> Result<Value, Refusal> {
        let dir = head_ticket::ticket_dir(self.root(), &self.envelope.role)?;
        let root = self.root().to_path_buf();
        head_ticket::read(
            &dir,
            id,
            wait_s,
            head_ticket::ROUTE_RESULT_WAIT_MAX_S,
            &|unit| assignment_of(&root, unit),
            &|_| {},
        )
    }

    fn stop_self(&self, reason: &str) -> bool {
        let args: Vec<OsString> = vec![
            "internal".into(),
            "head-ticket".into(),
            "--stop-self".into(),
            "--wait-pid".into(),
            std::process::id().to_string().into(),
            "--persona".into(),
            self.envelope.persona.clone().into(),
            "--name".into(),
            self.envelope.name.clone().into(),
            "--project-root".into(),
            self.root().as_os_str().to_owned(),
            "--reason".into(),
            reason.into(),
        ];
        // What the stop or the freeing of its build output refused is kept beside the head's own lineage.
        let log = super::head_session::lineage_of(
            self.root(),
            &self.envelope.persona,
            &self.envelope.name,
        )
        .ok()
        .filter(|dir| std::fs::create_dir_all(dir).is_ok())
        .map(|dir| dir.join(STOP_SELF_LOG));
        spawn_host_detached(&args, self.root(), log.as_deref()).is_ok()
    }

    fn hold_session(&self, release: bool) -> Result<Value, Refusal> {
        use fgos_session_host::rotation::conversation;
        let (persona, name) = (&self.envelope.persona, &self.envelope.name);
        let config = super::mailbox_config::effective_config(&self.root().join(".fgos"))
            .map_err(|_| refusal("host-failed", "the watcher config cannot be read"))?;
        if !super::conversation::talks(&config, persona) {
            return Err(refusal(
                "hold-not-conversation",
                format!(
                    "{persona} is not in watcher.conversationPersonas, so nothing would hold it"
                ),
            ));
        }
        let lineage = super::head_session::lineage_of(self.root(), persona, name)
            .map_err(|_| refusal("host-failed", "the session's lineage cannot be named"))?;
        let failed = |e: std::io::Error| refusal("host-failed", format!("the hold: {e}"));
        if release {
            conversation::release_hold(&lineage).map_err(failed)?;
            return Ok(json!({ "held": false }));
        }
        let now = fgos_identity::text::iso_utc_secs(&iso_now())
            .and_then(|secs| i64::try_from(secs).ok())
            .ok_or_else(|| refusal("host-failed", "the clock cannot be read"))?
            .saturating_mul(1000);
        let since = conversation::take_hold(&lineage, now).map_err(failed)?;
        let max = config["watcher"]["conversationHoldMaxSec"]
            .as_i64()
            .unwrap_or(0)
            .saturating_mul(1000);
        let until =
            fgos_host_runtime::civil_time::format_unix_millis_rfc3339(since.saturating_add(max), 0)
                .unwrap_or_default();
        Ok(json!({ "held": now - since < max, "until": until }))
    }

    fn finish_facts(&self) -> FinishFacts {
        let mut outstanding = Vec::new();
        let (artifact, state, allowed) = if self.envelope.persona == "shaper" {
            self.shaper_artifact(&mut outstanding)
        } else {
            let (artifact, state) = self.planner_artifact(&mut outstanding);
            (artifact, state, OpenAllowed::None)
        };
        self.outstanding_questions(&allowed, &mut outstanding);
        self.outstanding_tickets(&mut outstanding);
        self.outstanding_worktree(&mut outstanding);
        FinishFacts {
            artifact,
            state,
            outstanding,
        }
    }

    fn plan_file_change(&self, land: &PlanFileLand<'_>) -> Result<(), Refusal> {
        plan_file_change_in(self.root(), land)
    }
}

/// The plan-file guard of a head's land, judged before any ticket: each plan file the land would change (a file the
/// plan model of a shipped pack covers, `pack_exec::plan_models`) goes to `plan_guard::plan_file_change` with the
/// bytes the trunk tip holds and the bytes the land would commit; the first refusal answers with the guard's own code,
/// and a shipped pack whose manifest is invalid, or two whose plan globs meet, refuse with the pack's own code. A paths land is judged on the changed files of the main checkout
/// its named paths (files, directories or globs) select, as the scoped commit selects them: the host and marker rules,
/// and the footprint rule for a lead. A branch land is judged on the plan files the branch changed since its merge base
/// with the trunk, trunk tip against branch tip, with the marker rule alone, so a marker the trunk added after the
/// branch's base never refuses a branch that did not touch that plan.
fn plan_file_change_in(root: &Path, land: &PlanFileLand<'_>) -> Result<(), Refusal> {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let models = crate::pack_exec::plan_models(&crate::pack_exec::shipped_all())
        .map(|models| crate::pack_exec::guard_models(&models))
        .map_err(|r| refusal(r.code, r.detail))?;
    let (driver, repo) = open_repo(&main)?;
    plan_file_change_at(&driver, &repo, &models, land)
}

/// [`plan_file_change_in`] on an open main checkout. `fgos land` asks the same of every branch land onto the trunk,
/// from its consent port, so a branch landed outside a head frame is held to the same rules.
pub(super) fn plan_file_change_at(
    driver: &GitDriver,
    repo: &RepoHandle,
    models: &[PlanModel],
    land: &PlanFileLand<'_>,
) -> Result<(), Refusal> {
    let main = repo.trusted_main_root().to_path_buf();
    let tip = trunk_tip(driver, repo)?;
    let unreadable = |file: &str, why: String| {
        refusal(
            "plan-not-found",
            format!("{file} cannot be read for the plan-file guard: {why}"),
        )
    };
    let judge_at = |at: &fgos_git::Oid, file: &str, new: Option<&[u8]>, rules: PlanRules| {
        let before = blob_bytes(driver, repo, at, file).map_err(|why| unreadable(file, why))?;
        plan_guard::plan_file_change(models, file, before.as_deref(), new, rules)
            .map_err(|r| refusal(&r.code, r.detail))
    };
    let judge = |file: &str, new: Option<Vec<u8>>, rules: PlanRules| {
        judge_at(&tip, file, new.as_deref(), rules)
    };
    match land {
        PlanFileLand::Paths { paths, footprint } => {
            let rules = PlanRules {
                footprint: *footprint,
                host: true,
                marker: true,
                claim: false,
                lane: true,
            };
            for file in changed_plan_files(driver, repo, models, paths)? {
                let new = match std::fs::read(main.join(&file)) {
                    Ok(bytes) => Some(bytes),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                    Err(e) => return Err(unreadable(&file, e.to_string())),
                };
                judge(&file, new, rules)?;
            }
        }
        PlanFileLand::Branch { branch } => {
            let marker = PlanRules {
                marker: true,
                ..PlanRules::default()
            };
            // The claim lines judge what the branch itself changed (merge base to tip): the trunk may have rendered a
            // claim since the branch was cut.
            let claim = PlanRules {
                claim: true,
                lane: true,
                ..PlanRules::default()
            };
            let head = branch_head(driver, repo, branch)?;
            let base = merge_base(driver, repo, &tip, &head, branch)?;
            for file in changed_between(driver, repo, &base, &head)?
                .into_iter()
                .filter(|path| plan_guard::model_for(models, path).is_some())
            {
                let new =
                    blob_bytes(driver, repo, &head, &file).map_err(|why| unreadable(&file, why))?;
                judge_at(&tip, &file, new.as_deref(), marker)?;
                judge_at(&base, &file, new.as_deref(), claim)?;
            }
        }
    }
    Ok(())
}

fn branch_head(
    driver: &GitDriver,
    repo: &RepoHandle,
    branch: &str,
) -> Result<fgos_git::Oid, Refusal> {
    tip_of(driver, repo, &format!("refs/heads/{branch}")).ok_or_else(|| {
        refusal(
            "land-branch-unknown",
            format!("branch {branch} is not a local branch of this project"),
        )
    })
}

fn merge_base(
    driver: &GitDriver,
    repo: &RepoHandle,
    tip: &fgos_git::Oid,
    head: &fgos_git::Oid,
    branch: &str,
) -> Result<fgos_git::Oid, Refusal> {
    driver
        .compare_commits(repo, tip, head)
        .ok()
        .and_then(|facts| facts["mergeBase"].as_str().map(str::to_owned))
        .and_then(|base| fgos_git::Oid::parse(&base, repo.object_format()).ok())
        .ok_or_else(|| {
            refusal(
                "land-branch-unknown",
                format!("branch {branch} shares no history with the trunk"),
            )
        })
}

/// Whether `revision` has anything at `path`; a path that cannot be read is a refusal, never an absent one.
fn held_at(
    driver: &GitDriver,
    repo: &RepoHandle,
    revision: &fgos_git::Oid,
    path: &str,
) -> Result<bool, Refusal> {
    let unreadable = |why: String| {
        refusal(
            "land-branch-unknown",
            format!("{path} cannot be read: {why}"),
        )
    };
    let read = driver
        .read_paths_at(repo, revision, &[path.as_bytes().to_vec()], MAX_PLAN_BYTES)
        .map_err(|e| unreadable(e.cause))?;
    match read.into_iter().next().map(|r| r.value) {
        Some(PathValue::Absent) => Ok(false),
        Some(PathValue::Error(e)) => Err(unreadable(e.cause)),
        Some(_) => Ok(true),
        None => Err(unreadable("no answer".into())),
    }
}

/// The plan files among the main checkout's changes (staged, unstaged and untracked, deletions included) that the
/// named paths select: a file path, a directory or a glob, matched as the land's scoped commit matches them.
fn changed_plan_files(
    driver: &GitDriver,
    repo: &RepoHandle,
    models: &[PlanModel],
    named: &[String],
) -> Result<Vec<String>, Refusal> {
    let failed = |why: String| {
        refusal(
            "plan-not-found",
            format!("the main checkout's changes cannot be read: {why}"),
        )
    };
    let mut files = Vec::new();
    let mut cursor = None;
    loop {
        let page = driver
            .status(
                repo,
                fgos_git::Untracked::All,
                fgos_git::Submodules::IgnoreDirty,
                fgos_git::Ignored::Excluded,
                cursor,
                4096,
            )
            .map_err(|e| failed(e.cause))?;
        for entry in &page.entries {
            let path = String::from_utf8_lossy(&entry.path).into_owned();
            if plan_guard::model_for(models, &path).is_none() || files.contains(&path) {
                continue;
            }
            if fgos_write_scope::matches(&entry.path, named)
                .map_err(|e| refusal("bad-args", e.to_string()))?
            {
                files.push(path);
            }
        }
        match page.next_cursor {
            Some(next) if !page.complete => cursor = Some(next),
            _ => break,
        }
    }
    Ok(files)
}

/// Every path that differs between two commits, every page.
fn changed_between(
    driver: &GitDriver,
    repo: &RepoHandle,
    before: &fgos_git::Oid,
    after: &fgos_git::Oid,
) -> Result<Vec<String>, Refusal> {
    let mut paths = Vec::new();
    let mut cursor = None;
    loop {
        let page = driver
            .diff(
                repo,
                fgos_git::DiffSides::Objects(before, after),
                &fgos_git::DiffScope::default(),
                cursor,
                4096,
            )
            .map_err(|e| {
                refusal(
                    "plan-not-found",
                    format!("the branch's changes cannot be read: {}", e.cause),
                )
            })?;
        paths.extend(
            page.entries
                .iter()
                .map(|e| String::from_utf8_lossy(&e.path).into_owned()),
        );
        match page.next_cursor {
            Some(next) if !page.complete => cursor = Some(next),
            _ => break,
        }
    }
    Ok(paths)
}

/// The bytes of `path` at `revision`: `None` when it is absent there, an error when it cannot be read as a file.
fn blob_bytes(
    driver: &GitDriver,
    repo: &RepoHandle,
    revision: &fgos_git::Oid,
    path: &str,
) -> Result<Option<Vec<u8>>, String> {
    let read = driver
        .read_paths_at(repo, revision, &[path.as_bytes().to_vec()], MAX_PLAN_BYTES)
        .map_err(|e| e.cause)?;
    match read.into_iter().next().map(|r| r.value) {
        Some(PathValue::Blob(bytes)) => Ok(Some(bytes)),
        Some(PathValue::Absent) | None => Ok(None),
        Some(PathValue::NotABlob(kind)) => Err(format!("it is a {kind:?}, not a file")),
        Some(PathValue::Error(e)) => Err(e.cause),
    }
}

/// Starts this host detached with `args`, in `cwd`, without the dispatch depth marker.
#[cfg(unix)]
fn spawn_host_detached(args: &[OsString], cwd: &Path, log: Option<&Path>) -> std::io::Result<u32> {
    let mut argv = vec![host_bin().into_os_string()];
    argv.extend(args.iter().cloned());
    fgos_process::mapped::spawn_detached(&argv, cwd, &[], &["FGOS_DISPATCH_DEPTH"], log)
}

/// A head's request socket is Unix-only, so no ticket runner is started elsewhere.
#[cfg(not(unix))]
fn spawn_host_detached(
    _args: &[OsString],
    _cwd: &Path,
    _log: Option<&Path>,
) -> std::io::Result<u32> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

/// Starts the runner of a written ticket and puts its process identity on the ticket before the reply, so a runner
/// that dies at once is judged gone; a runner that never started leaves the ticket `failed` (`spawn-failed`).
fn start_runner(file: &Path, ticket: &Value, cwd: &Path) -> Result<(), Refusal> {
    let args: Vec<OsString> = vec![
        "internal".into(),
        "head-ticket".into(),
        "--ticket".into(),
        file.as_os_str().to_owned(),
    ];
    match spawn_host_detached(&args, cwd, None) {
        Ok(pid) => {
            let identity = fgos_process::facts::identity_of(fgos_process::ProcId(pid));
            if let (Some(identity), Some(current)) = (identity, head_ticket::read_file(file)) {
                if current["state"] == "running" && current["runner"].is_null() {
                    let mut current = current;
                    current["runner"] = identity.to_record().to_json();
                    let _ = head_ticket::write(file, &current, false);
                }
            }
            Ok(())
        }
        Err(e) => {
            let mut failed = ticket.clone();
            failed["state"] = json!("failed");
            failed["code"] = json!("spawn-failed");
            failed["endedAt"] = json!(iso_now());
            let _ = head_ticket::write(file, &failed, false);
            Err(refusal(
                "spawn-failed",
                format!(
                    "the runner of ticket {} did not start: {e}",
                    ticket["id"].as_str().unwrap_or_default()
                ),
            ))
        }
    }
}

/// The assignment of a run ticket's unit run: whether it exists, is settled, and its outcome once a summary says so.
fn assignment_of(project_root: &Path, unit_run_id: &str) -> Value {
    let fgos_dir = project_root.join(".fgos");
    let facts = fgos_execution::record_facts::unit_run_facts_at(&fgos_dir, unit_run_id).to_json();
    let present = facts["exists"].as_bool().unwrap_or(false);
    let mut view = json!({
        "dir": format!(".fgos/assignments/{unit_run_id}"),
        "present": present,
        "settled": facts["settled"].clone(),
    });
    if present {
        let summary =
            fgos_run_supervisor::assignment_layout::assignment_dir(&fgos_dir, unit_run_id)
                .and_then(|dir| {
                    fgos_execution::record_facts::read_stored_unit_summary(&dir)
                        .ok()
                        .flatten()
                })
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .filter(Value::is_object);
        if let Some(summary) = summary {
            view["outcome"] = summary.get("outcome").cloned().unwrap_or(Value::Null);
            if let Some(at) = summary
                .get("settledAt")
                .filter(|v| !v.is_null() && *v != "")
            {
                view["settledAt"] = at.clone();
            }
        }
    }
    view
}

// ---- the caller's plan and discussion ------------------------------------------------------------------

/// The project handle cut to the head name prefix, without a trailing `-`.
fn handle_prefix(project_root: &Path) -> Option<(String, String)> {
    let (state, _) = fgos_holder_lock::state_root();
    let handle = fgos_identity::project_info(&state, project_root)
        .ok()?
        .handle;
    let prefix: String = handle
        .chars()
        .take(portfolio::vocabulary().head_name_project_prefix)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string();
    Some((handle, prefix))
}

fn open_repo(root: &Path) -> Result<(GitDriver, RepoHandle), Refusal> {
    match GitDriver::open_at(root) {
        Ok(Some(open)) => Ok(open),
        _ => Err(refusal(
            "plan-not-found",
            "the project is not a readable repository",
        )),
    }
}

fn tip_of(driver: &GitDriver, repo: &RepoHandle, name: &str) -> Option<fgos_git::Oid> {
    match driver.resolve_ref(repo, &RefName::parse(name).ok()?).ok()? {
        RefValue::Direct(oid) => Some(oid),
        _ => None,
    }
}

fn trunk_tip(driver: &GitDriver, repo: &RepoHandle) -> Result<fgos_git::Oid, Refusal> {
    let unknown = || {
        refusal(
            "plan-not-found",
            "the trunk of this project is not known, so no plan can be read at its tip",
        )
    };
    match driver.resolve_trunk(repo, None) {
        Ok(TrunkFact::Known { trunk, .. }) => match driver.resolve_ref(repo, &trunk) {
            Ok(RefValue::Direct(oid)) => Ok(oid),
            _ => Err(unknown()),
        },
        _ => Err(unknown()),
    }
}

/// Every tip of the trunk this clone knows without a fetch: the trunk's own ref, its local branch and its tracking
/// ref on origin. A land moves the local branch and can leave the tracking ref behind, so neither alone says what the
/// trunk holds. The first is the newest: a tip that contains the trunk's own ref, else that ref. `Err` when a tip
/// cannot be told.
fn known_trunk(driver: &GitDriver, repo: &RepoHandle) -> Result<Vec<fgos_git::Oid>, Refusal> {
    let unknown = || {
        refusal(
            "plan-not-found",
            "the trunk of this project cannot be read, so nothing is judged against it",
        )
    };
    let Ok(TrunkFact::Known { trunk, .. }) = driver.resolve_trunk(repo, None) else {
        return Err(unknown());
    };
    let mut tips = vec![trunk_tip(driver, repo)?];
    let name = trunk.as_str();
    // Another remote's ref has no local or origin form to read beside it.
    let Some(branch) = name
        .strip_prefix("refs/heads/")
        .or_else(|| name.strip_prefix("refs/remotes/origin/"))
    else {
        return Ok(tips);
    };
    for other in [
        format!("refs/heads/{branch}"),
        format!("refs/remotes/origin/{branch}"),
    ] {
        let other = RefName::parse(&other).map_err(|_| unknown())?;
        match driver.resolve_ref(repo, &other) {
            Ok(RefValue::Absent) => {}
            Ok(RefValue::Direct(oid)) if tips.contains(&oid) => {}
            Ok(RefValue::Direct(oid)) => {
                let contains = driver
                    .compare_commits(repo, &tips[0], &oid)
                    .is_ok_and(|facts| facts["mergeBase"].as_str() == Some(tips[0].as_str()));
                tips.insert(if contains { 0 } else { tips.len() }, oid);
            }
            _ => return Err(unknown()),
        }
    }
    Ok(tips)
}

/// The paths under `prefix` at `tip`, every page.
fn tree_paths(
    driver: &GitDriver,
    repo: &RepoHandle,
    tip: &fgos_git::Oid,
    prefix: &str,
) -> Vec<String> {
    let mut paths = Vec::new();
    let mut cursor = None;
    while let Ok(page) = driver.list_tree(repo, tip, prefix.as_bytes(), cursor, 2_000) {
        paths.extend(
            page.entries
                .iter()
                .map(|e| String::from_utf8_lossy(&e.path).into_owned()),
        );
        match page.next_cursor {
            Some(next) if !page.complete => cursor = Some(next),
            _ => break,
        }
    }
    paths
}

fn blob_at(
    driver: &GitDriver,
    repo: &RepoHandle,
    tip: &fgos_git::Oid,
    path: &str,
) -> Option<String> {
    let read = driver
        .read_paths_at(repo, tip, &[path.as_bytes().to_vec()], MAX_PLAN_BYTES)
        .ok()?;
    match read.into_iter().next()?.value {
        PathValue::Blob(bytes) => String::from_utf8(bytes).ok(),
        _ => None,
    }
}

/// The scalar a frontmatter names under `key` (quotes dropped), empty when it names none.
pub(crate) fn frontmatter_field(text: &str, key: &str) -> String {
    let prefix = format!("{key}:");
    portfolio::split_frontmatter(text)
        .and_then(|(front, _)| {
            front.lines().find_map(|line| {
                line.strip_prefix(prefix.as_str())
                    .map(|v| v.trim().trim_matches(|c| c == '"' || c == '\'').to_string())
            })
        })
        .unwrap_or_default()
}

/// The `status` a plan's frontmatter names (quotes dropped), empty when it names none.
pub fn frontmatter_status(text: &str) -> String {
    frontmatter_field(text, "status")
}

/// The status of plan `dir` as the work-item record holds it. The file's line counts only for a plan the record
/// does not know, and such a plan is never `ready` (`portfolio::plan_on_record`'s rule).
pub(super) fn plan_status(view: &View, dir: &str, text: &str) -> String {
    let recorded = view
        .artifacts
        .get(&format!("plan:{dir}"))
        .and_then(|a| a.status.clone());
    recorded.unwrap_or_else(|| match frontmatter_status(text) {
        file if file == "ready" => "draft".to_owned(),
        file => file,
    })
}

/// The record `plan_status` reads.
fn record_view(root: &Path) -> Result<View, Refusal> {
    super::backlog_host::view(root, "head-task").map_err(|r| {
        refusal(
            "claim-unreadable",
            format!("the work-item record could not be read ({})", r.code),
        )
    })
}

/// The tag rule of `portfolio::head_name`, for a directory too long to stand whole in a head name: when `rest` (the
/// `name` without its project prefix) ends in a tag, the cut directory it carries and the `dirs` whose head name is
/// exactly `name`; `None` when it ends in no tag.
fn tagged_dirs<'n, 'd>(
    handle: &str,
    name: &str,
    rest: &'n str,
    dirs: impl Iterator<Item = &'d String>,
) -> Option<(&'n str, Vec<&'d String>)> {
    let chars = portfolio::vocabulary().head_name_hash_chars;
    let (cut_dir, _) = rest.rsplit_once('-').filter(|(_, tag)| {
        tag.len() == chars
            && tag
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    })?;
    let found = dirs
        .filter(|d| d.starts_with(cut_dir) && portfolio::head_name(handle, d) == name)
        .collect();
    Some((cut_dir, found))
}

/// The plan a lead or planner name resolves to among `plans` (`(dir, status)` at the trunk tip): the one live plan
/// the name prefixes, else the one `done` plan (its land just closed it), else the plan whose tagged head name it is
/// exactly; none is `plan-not-found`, several `plan-ambiguous`.
pub fn resolve_plan(
    handle: &str,
    prefix: &str,
    persona: &str,
    name: &str,
    plans: &[(String, String)],
) -> Result<String, Refusal> {
    if persona != "lead" && persona != "planner" {
        return Err(refusal(
            "plan-not-found",
            format!(
                "persona {} owns no plan (lead and planner do)",
                Value::from(persona)
            ),
        ));
    }
    let rest = name
        .strip_prefix(&format!("{prefix}-"))
        .filter(|r| !r.is_empty())
        .ok_or_else(|| {
            refusal(
                "plan-not-found",
                format!(
                    "{} is not a head name of this project ({prefix}-<plan>)",
                    Value::from(name)
                ),
            )
        })?;
    let ended = |s: &str| s == "done" || s == "withdrawn";
    let pick = |found: Vec<&(String, String)>, key: &str| -> Result<String, Refusal> {
        let mut live: Vec<&(String, String)> =
            found.iter().copied().filter(|(_, s)| !ended(s)).collect();
        if live.is_empty() {
            let closed: Vec<&(String, String)> =
                found.iter().copied().filter(|(_, s)| s == "done").collect();
            if closed.len() == 1 {
                live = closed;
            }
        }
        match live.as_slice() {
            [one] => Ok(one.0.clone()),
            [] => Err(refusal(
                "plan-not-found",
                format!(
                    "no plan that is not done or withdrawn starts with {} at the trunk tip",
                    Value::from(key)
                ),
            )),
            many => Err(refusal(
                "plan-ambiguous",
                format!(
                    "{} plans start with {}: {}",
                    many.len(),
                    Value::from(key),
                    many.iter()
                        .map(|p| p.0.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )),
        }
    };
    let by_prefix: Vec<&(String, String)> =
        plans.iter().filter(|(d, _)| d.starts_with(rest)).collect();
    if by_prefix.iter().any(|(_, s)| !ended(s)) {
        return pick(by_prefix, rest);
    }
    match tagged_dirs(handle, name, rest, plans.iter().map(|(d, _)| d)) {
        Some((cut_dir, dirs)) => pick(
            plans.iter().filter(|(d, _)| dirs.contains(&d)).collect(),
            cut_dir,
        ),
        None => pick(by_prefix, rest),
    }
}

pub(super) fn plan_of_head(root: &Path, persona: &str, name: &str) -> Result<String, Refusal> {
    plan_text_of_head(root, persona, name).map(|(dir, _)| dir)
}

/// The plan a lead or planner name resolves to at the trunk tip, with its `plan.md` text.
fn plan_text_of_head(root: &Path, persona: &str, name: &str) -> Result<(String, String), Refusal> {
    if persona != "lead" && persona != "planner" {
        return resolve_plan("", "", persona, name, &[]).map(|dir| (dir, String::new()));
    }
    let (handle, prefix) = handle_prefix(root).ok_or_else(|| {
        refusal("plan-not-found", "this project has no minted handle (.fgos/project.json), so no head name can be resolved to a plan")
    })?;
    let mut texts = plan_texts(root)?;
    let view = record_view(root)?;
    let plans: Vec<(String, String)> = texts
        .iter()
        .map(|(dir, text)| (dir.clone(), plan_status(&view, dir, text)))
        .collect();
    let dir = resolve_plan(&handle, &prefix, persona, name, &plans)?;
    let text = texts.remove(&dir).unwrap_or_default();
    Ok((dir, text))
}

/// Every `plans/<dir>/plan.md` at the trunk tip, by directory.
fn plan_texts(root: &Path) -> Result<std::collections::BTreeMap<String, String>, Refusal> {
    let (driver, repo) = open_repo(root)?;
    let tip = trunk_tip(&driver, &repo)?;
    let mut texts = std::collections::BTreeMap::new();
    for path in tree_paths(&driver, &repo, &tip, "plans/") {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() == 3 && parts[2] == "plan.md" {
            if let Some(text) = blob_at(&driver, &repo, &tip, &path) {
                texts.insert(parts[1].to_string(), text);
            }
        }
    }
    Ok(texts)
}

/// The plan directories at the trunk tip whose `source` names the planner's backlog row or discussion; for a planner
/// started on a plan itself, that plan.
fn plans_of_planner(root: &Path, persona: &str, name: &str) -> Result<Vec<String>, Refusal> {
    let prefix = handle_prefix(root).map(|(_, p)| p);
    let key = prefix
        .as_deref()
        .and_then(|p| name.strip_prefix(&format!("{p}-")))
        .filter(|k| !k.is_empty())
        .unwrap_or(name);
    // What a `source` entry holds when it names the row or the discussion.
    let (exact, within) = if is_row_key(key) {
        (vec![key.to_owned()], format!("/{key}-"))
    } else {
        match discussion_of_head(root, persona, name, "") {
            Ok(dir) => {
                let mut exact = vec![format!("discussion:{dir}")];
                if let Some(id) = portfolio::discussion_id(&dir) {
                    exact.extend([format!("discussion:{id}"), id]);
                }
                (exact, format!("{DISCUSSION_ROOT}/{dir}/"))
            }
            Err(e) if e.code == "discussion-not-found" => {
                return plan_of_head(root, persona, name).map(|dir| vec![dir]);
            }
            Err(e) => return Err(e),
        }
    };
    let names = |text: &str| {
        plan_guard::frontmatter_entries("plan.md", text.as_bytes())
            .and_then(|entries| plan_guard::string_list(&entries, "source"))
            .is_ok_and(|source| {
                source
                    .iter()
                    .any(|entry| exact.contains(entry) || entry.contains(&within))
            })
    };
    Ok(plan_texts(root)?
        .into_iter()
        .filter(|(_, text)| names(text))
        .map(|(dir, _)| dir)
        .collect())
}

/// What a head works on: a lead's plan, a shaper's or planner's discussion, a planner's backlog row or draft plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// `plan`, `discussion` or `backlog`.
    pub kind: &'static str,
    /// The plan or discussion directory, or the row id.
    pub dir: String,
    /// The project-relative file the head reads.
    pub path: String,
    /// The item's domain, decided at intake; none when it names none.
    pub domain: Option<String>,
    /// The backlog row the head opens on and is named after: its start claims the row, and the discussion with it.
    pub row: Option<String>,
}

fn domain_of(text: &str) -> Option<String> {
    Some(frontmatter_field(text, "domain")).filter(|d| !d.is_empty())
}

/// The task of a head (`None` for a persona that owns none). A lead's plan is read at the trunk tip; a planner's
/// input is its discussion, else its backlog row (`<handle>-p-<id>`), else a draft plan it is shaping; a shaper's is
/// its discussion. A head the workflows open on a row, named after one, gets what `opened_row_task` answers. A refusal
/// carries the code the Node `taskOfHead` used.
pub fn task_of_head(root: &Path, persona: &str, name: &str) -> Result<Option<Task>, Refusal> {
    let plan_task = |(dir, text): (String, String)| Task {
        kind: "plan",
        path: format!("plans/{dir}/plan.md"),
        domain: domain_of(&text),
        dir,
        row: None,
    };
    match persona {
        "lead" => plan_text_of_head(root, persona, name)
            .map(plan_task)
            .map(Some),
        _ => {
            let prefix = handle_prefix(root).map(|(_, p)| p);
            let key = prefix
                .as_deref()
                .and_then(|p| name.strip_prefix(&format!("{p}-")))
                .filter(|k| !k.is_empty())
                .unwrap_or(name);
            if persona == "planner" && is_row_key(key) {
                return backlog_row_task(root, key).map(Some);
            }
            if let Some(row) = opened_row(root, persona, name) {
                return opened_row_task(root, persona, name, &row).map(Some);
            }
            if persona != "planner" && persona != "shaper" {
                return Ok(None);
            }
            match discussion_of_head(root, persona, name, "") {
                Ok(dir) => {
                    let path = format!("{DISCUSSION_ROOT}/{dir}/DISCUSSION.md");
                    let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
                    Ok(Some(discussion_task(dir, &text)))
                }
                Err(e) if persona == "planner" && e.code == "discussion-not-found" => {
                    match plan_text_of_head(root, persona, name) {
                        Ok(found)
                            if plan_status(&record_view(root)?, &found.0, &found.1) == "draft" =>
                        {
                            Ok(Some(plan_task(found)))
                        }
                        Ok(_) => Err(e),
                        Err(p) if p.code == "plan-ambiguous" => Err(p),
                        Err(_) => Err(e),
                    }
                }
                Err(e) => Err(e),
            }
        }
    }
}

fn discussion_task(dir: String, text: &str) -> Task {
    Task {
        kind: "discussion",
        path: format!("{DISCUSSION_ROOT}/{dir}/DISCUSSION.md"),
        domain: domain_of(text),
        dir,
        row: None,
    }
}

/// How the head of `persona` opens on backlog row `row` in the project of `root`; `None` when the workflows say it
/// does not for a row of that domain and work type.
pub(super) fn row_opening(
    root: &Path,
    persona: &str,
    row: &str,
) -> Option<super::workflow_laws::RowOpening> {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    super::workflow_laws::row_opening(&main, crate::active_payload_root, persona, Some(row))
}

/// The backlog row the head of `persona` is named after (`<handle>-p-<id>`) and opens on, `None` for any other head.
pub(super) fn opened_row(root: &Path, persona: &str, name: &str) -> Option<String> {
    let prefix = handle_prefix(root).map(|(_, p)| p);
    let key = prefix
        .as_deref()
        .and_then(|p| name.strip_prefix(&format!("{p}-")))
        .unwrap_or(name);
    (is_row_key(key) && row_opening(root, persona, key).is_some()).then(|| key.to_owned())
}

/// The discussions that name `row` under `source`, with their text: those of the project checkout, then those only
/// `origin` holds.
fn discussions_naming(
    root: &Path,
    row: &str,
    origin: Vec<(String, String)>,
) -> std::collections::BTreeMap<String, String> {
    let local = std::fs::read_dir(root.join(DISCUSSION_ROOT))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let text = std::fs::read_to_string(entry.path().join("DISCUSSION.md")).ok()?;
            Some((entry.file_name().to_string_lossy().into_owned(), text))
        });
    let mut named = std::collections::BTreeMap::new();
    for (dir, text) in local.chain(origin) {
        if super::supervision::sources_of_text(&text, &dir)
            .iter()
            .any(|source| source == row)
        {
            named.entry(dir).or_insert(text);
        }
    }
    named
}

/// The task of a head that opens on backlog row `row`; its start claims the row, and the discussion too when it is
/// bound to one. The claim is asked before the discussions are: a role that holds the row's claim stays where it was
/// bound (the claim records it: the discussion it was bound to, else the bare row), whatever names the row by now and
/// whatever its worktrees hold. A row another holds is refused. A row nobody holds goes to the discussion that names
/// it: the one this role claimed, else the one open or paused (two are `task-ambiguous`), else a settled one, which
/// the claim refuses.
fn opened_row_task(root: &Path, persona: &str, name: &str, row: &str) -> Result<Task, Refusal> {
    use super::head_claim::RowClaim;
    let role = super::head_session::head_role(persona, name);
    let bare = || {
        backlog_row_task(root, row).map(|task| Task {
            row: Some(row.to_owned()),
            ..task
        })
    };
    let bound = |dir: &str, text: &str| Task {
        row: Some(row.to_owned()),
        ..discussion_task(dir.to_owned(), text)
    };
    let unreadable = |why: String| {
        refusal(
            "claim-unreadable",
            format!("who holds row {row} could not be read ({why})"),
        )
    };
    let claim = super::head_claim::row_claim(root, row, &role).map_err(unreadable)?;
    match &claim {
        RowClaim::Ours { .. } | RowClaim::Lapsed { .. } => {
            return match claim.bound_discussion() {
                Some(dir) => {
                    let path = root.join(DISCUSSION_ROOT).join(dir).join("DISCUSSION.md");
                    Ok(bound(
                        dir,
                        &std::fs::read_to_string(path).unwrap_or_default(),
                    ))
                }
                None => bare(),
            };
        }
        RowClaim::Held(code) => {
            let message = format!("{role} was not started: row {row} is held ({code})");
            return Err(refusal(code, message));
        }
        RowClaim::Free => {}
    }
    // Read after the claim: a discovery that lands and releases between the two is then seen.
    let origin =
        super::head_claim::origin_discussions(root, Some(super::branch_refresh::FETCH_BUDGET))
            .map_err(|why| {
                refusal(
                    "discussion-origin-unreadable",
                    format!("origin's discussions could not be read ({why})"),
                )
            })?;
    let mut named = discussions_naming(root, row, origin);
    let view =
        super::backlog_host::view(root, "head-task").map_err(|r| unreadable(r.code.to_string()))?;
    let machine = super::supervision::machine_id().map_err(unreadable)?;
    let (mut own, mut open, mut settled) = (Vec::new(), Vec::new(), Vec::new());
    for dir in named.keys() {
        let short = portfolio::discussion_id(dir).map(|id| format!("discussion:{id}"));
        let long = format!("discussion:{dir}");
        let addresses = || short.iter().chain([&long]);
        if addresses()
            .filter_map(|address| view.claim_of(address))
            .any(|claim| claim.host == machine && claim.holder == role)
        {
            own.push(dir.clone());
        }
        match addresses().find_map(|address| view.artifacts.get(address)?.status.as_deref()) {
            Some("settled") => settled.push(dir.clone()),
            None | Some("open" | "paused") => open.push(dir.clone()),
            Some(_) => {}
        };
    }
    let chosen = [own, open, settled]
        .into_iter()
        .find(|group| !group.is_empty())
        .unwrap_or_default();
    match chosen.as_slice() {
        [] => bare(),
        [dir] => Ok(bound(dir, &named.remove(dir).unwrap_or_default())),
        many => Err(refusal(
            "task-ambiguous",
            format!(
                "{} discussions name row {row}: {}",
                many.len(),
                many.iter()
                    .map(|dir| format!("{DISCUSSION_ROOT}/{dir}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
    }
}

fn is_row_key(key: &str) -> bool {
    key.len() == 12
        && key.starts_with("p-")
        && key[2..]
            .chars()
            .all(|c| c.is_ascii_lowercase() || ('2'..='7').contains(&c))
}

/// The task of a head on row `id`, taken from the work-item record: what it reads is the row's file in the project
/// checkout, else (no file printed on this machine) `fgos backlog show <id>`. A row the record does not know is its
/// file alone.
fn backlog_row_task(root: &Path, id: &str) -> Result<Task, Refusal> {
    let mut view = record_view(root)?;
    let recorded = view.items.remove(id);
    let dir = root.join("plans/backlog");
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| f.starts_with(&format!("{id}-")) && f.ends_with(".md"))
        .collect();
    files.sort();
    let task = |path: String, domain: Option<String>| {
        Ok(Task {
            kind: "backlog",
            dir: id.to_owned(),
            path,
            domain,
            row: None,
        })
    };
    let of_record = recorded
        .as_ref()
        .map(|item| Some(item.domain.clone()).filter(|d| !d.is_empty()));
    match files.as_slice() {
        [] => match of_record {
            Some(domain) => task(format!("fgos backlog show {id}"), domain),
            None => Err(refusal(
                "row-not-found",
                format!("no backlog row {id} in the record or under plans/backlog/"),
            )),
        },
        [one] => {
            let path = format!("plans/backlog/{one}");
            let domain = of_record.flatten().or_else(|| {
                std::fs::read_to_string(root.join(&path))
                    .ok()
                    .as_deref()
                    .and_then(domain_of)
            });
            task(path, domain)
        }
        many => Err(refusal(
            "task-ambiguous",
            format!(
                "{} backlog rows start with {id}: {}",
                many.len(),
                many.iter()
                    .map(|f| format!("plans/backlog/{f}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
    }
}

const DISCUSSION_ROOT: &str = "plans/discussions";

fn topic_of(dir: &str) -> &str {
    // A migrated discussion carries a `ds-<10 base32>-` prefix before its topic.
    match dir.strip_prefix("ds-") {
        Some(rest)
            if rest.len() > 11
                && rest.as_bytes()[10] == b'-'
                && rest[..10]
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || ('2'..='7').contains(&c)) =>
        {
            &rest[11..]
        }
        _ => dir,
    }
}

/// The discussion directories `key` names among `dirs`: an exact directory or topic wins, else every one it prefixes.
fn resolve_name<'a>(key: &str, dirs: &'a [String]) -> Vec<&'a String> {
    if key.is_empty() {
        return Vec::new();
    }
    let found: Vec<&String> = dirs
        .iter()
        .filter(|d| d.starts_with(key) || topic_of(d).starts_with(key))
        .collect();
    let exact: Vec<&String> = found
        .iter()
        .copied()
        .filter(|d| d.as_str() == key || topic_of(d) == key)
        .collect();
    if exact.is_empty() {
        found
    } else {
        exact
    }
}

/// The discussion directories a head name names among `dirs`: those its `key` (the name without the project prefix)
/// resolves to, else the one whose tagged head name it is exactly. `prefix` stands in for the project handle, which
/// `portfolio::head_name` cuts to that same prefix.
fn resolve_head<'a>(
    prefix: Option<&str>,
    name: &str,
    key: &str,
    dirs: &'a [String],
) -> Vec<&'a String> {
    let found = resolve_name(key, dirs);
    if !found.is_empty() {
        return found;
    }
    prefix
        .and_then(|p| tagged_dirs(p, name, key, dirs.iter()))
        .map_or_else(Vec::new, |(_, tagged)| tagged)
}

/// The discussion of a shaper or planner head landing `branch`: read at the tip of a `discussion/<dir>` branch, where
/// only that exact directory resolves and the head's own name must resolve to it too; any other branch reads the
/// project checkout.
pub fn resolve_discussion(
    prefix: Option<&str>,
    persona: &str,
    name: &str,
    branch: &str,
    dirs: &[String],
) -> Result<String, Refusal> {
    if persona != "planner" && persona != "shaper" {
        return Err(refusal(
            "discussion-not-found",
            format!(
                "persona {} owns no discussion (planner and shaper do)",
                Value::from(persona)
            ),
        ));
    }
    let name_key = prefix
        .and_then(|p| name.strip_prefix(&format!("{p}-")))
        .filter(|k| !k.is_empty())
        .unwrap_or(name);
    let branch_dir = branch.strip_prefix("discussion/");
    let ambiguous = |key: &str, hits: &[&String]| {
        refusal(
            "task-ambiguous",
            format!(
                "{} discussions start with {}: {}",
                hits.len(),
                Value::from(key),
                hits.iter()
                    .map(|h| format!("{DISCUSSION_ROOT}/{h}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )
    };
    let key = branch_dir.unwrap_or(name_key);
    let hits: Vec<&String> = match branch_dir {
        Some(dir) => dirs.iter().filter(|d| d.as_str() == dir).collect(),
        None => resolve_head(prefix, name, name_key, dirs),
    };
    match hits.len() {
        0 => {
            return Err(refusal(
                "discussion-not-found",
                format!(
                    "no discussion directory starts with {} under {DISCUSSION_ROOT}",
                    Value::from(key)
                ),
            ))
        }
        1 => {}
        _ => return Err(ambiguous(key, &hits)),
    }
    if branch_dir.is_some() {
        let own = resolve_head(prefix, name, name_key, dirs);
        if own.len() > 1 {
            return Err(ambiguous(name_key, &own));
        }
        if own.first() != hits.first() {
            return Err(refusal(
                "land-branch-not-own",
                format!(
                    "branch {} holds discussion {}, which is not the discussion of head {}",
                    Value::from(branch),
                    hits[0],
                    Value::from(name)
                ),
            ));
        }
    }
    Ok(hits[0].clone())
}

fn discussion_of_head(
    root: &Path,
    persona: &str,
    name: &str,
    branch: &str,
) -> Result<String, Refusal> {
    let prefix = handle_prefix(root).map(|(_, p)| p);
    let dirs = discussion_dirs(root, branch)?;
    // A head named after a row has no name of a discussion: its own is one its claims say, never any that names the
    // row. Of several, the one that names the row.
    if let Some(row) = opened_row(root, persona, name) {
        let role = super::head_session::head_role(persona, name);
        let claims = super::head_claim::discussion_claims(root, &role).map_err(|why| {
            refusal(
                "claim-unreadable",
                format!("the discussion claims could not be read ({why})"),
            )
        })?;
        let mut own: Vec<String> = dirs.into_iter().filter(|dir| claims.owns(dir)).collect();
        if own.len() > 1 {
            let naming = discussions_naming(root, &row, Vec::new());
            let of_row: Vec<String> = own
                .iter()
                .filter(|dir| naming.contains_key(*dir))
                .cloned()
                .collect();
            if !of_row.is_empty() {
                own = of_row;
            }
        }
        return match own.as_slice() {
            [one] => Ok(one.clone()),
            [] => Err(refusal(
                "discussion-not-found",
                format!("{role} holds the claim of no discussion it can read"),
            )),
            many => Err(refusal(
                "task-ambiguous",
                format!(
                    "{role} owns {} discussions: {}",
                    many.len(),
                    many.join(", ")
                ),
            )),
        };
    }
    resolve_discussion(prefix.as_deref(), persona, name, branch, &dirs)
}

/// The discussion directories with a `DISCUSSION.md`, sorted: at the tip of `branch` when it is a discussion branch,
/// else in the project checkout.
fn discussion_dirs(root: &Path, branch: &str) -> Result<Vec<String>, Refusal> {
    let mut dirs: Vec<String> = match branch.strip_prefix("discussion/") {
        Some(_) => {
            let (driver, repo) = open_repo(root)?;
            match tip_of(&driver, &repo, &format!("refs/heads/{branch}")) {
                Some(tip) => tree_paths(&driver, &repo, &tip, &format!("{DISCUSSION_ROOT}/"))
                    .into_iter()
                    .filter_map(|p| {
                        let rel = p.strip_prefix(&format!("{DISCUSSION_ROOT}/"))?.to_string();
                        let (dir, file) = rel.split_once('/')?;
                        (file == "DISCUSSION.md").then(|| dir.to_string())
                    })
                    .collect(),
                None => Vec::new(),
            }
        }
        None => std::fs::read_dir(root.join(DISCUSSION_ROOT))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join("DISCUSSION.md").is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect(),
    };
    dirs.sort();
    dirs.dedup();
    Ok(dirs)
}

// ---- the routes ----------------------------------------------------------------------------------------

fn emit(line: Value) {
    let mut line = line;
    line["v"] = json!(1);
    line["protocol"] = json!(PROTOCOL);
    println!("{line}");
}

fn refused_line(r: &Refusal) -> i32 {
    emit(
        json!({ "result": "error", "code": r.code, "message": r.message.chars().take(500).collect::<String>() }),
    );
    EXIT_ERROR
}

/// The session lineage verbs of a head, run by the use cases of `head_session` in the project of the envelope.
#[cfg(unix)]
impl fgos_run_supervisor::head_request::SessionPorts for HostPorts<'_> {
    fn check_names(&self, persona: &str, name: &str) -> Result<(), Refusal> {
        super::head_session::check_head_args(persona, name, None)
            .map_err(|r| refusal(&r.code, r.message))
    }
    fn claims_item(&self, persona: &str, name: &str) -> bool {
        // A head that opens on a row claims it too; its task is not resolved here, which would read origin.
        opened_row(self.root(), persona, name).is_some()
            || (persona == "planner"
                && task_of_head(self.root(), persona, name)
                    .ok()
                    .flatten()
                    .is_some_and(|t| t.kind == "discussion" || t.kind == "backlog"))
    }
    fn start_ticket(&self, verb: &str, argv: Vec<String>) -> Result<Value, Refusal> {
        RelayPorts::start_ticket(self, verb, argv)
    }
    fn start(
        &self,
        persona: &str,
        name: &str,
        beside: Option<&str>,
        for_question: Option<&str>,
    ) -> Result<Value, Refusal> {
        use super::head_session::start::{start, HostStart, StartArgs};
        let args = StartArgs {
            persona: persona.into(),
            name: name.into(),
            for_question: for_question.map(str::to_owned),
            beside: beside.map(str::to_owned),
        };
        start(self.root(), &args, &HostStart { root: self.root() })
            .map_err(|r| refusal(&r.code, r.message))
    }
    fn rotate(&self, args: &Value) -> Result<Value, Refusal> {
        use super::head_session::rotate::{request_rotation, HostRotate};
        request_rotation(self.root(), args, &HostRotate { root: self.root() })
            .map_err(|r| refusal(&r.code, r.message))
    }
    fn answered(&self, args: &Value) -> Result<Value, Refusal> {
        use super::head_session::rotate::{mark_answered, Answer, HostRotate};
        let text = |k: &str| args[k].as_str().unwrap_or_default().to_owned();
        let answer = Answer {
            persona: text("persona"),
            name: text("name"),
            key: self.envelope.unit_run_id.clone(),
            session_id: text("sessionId"),
            rotation_id: text("rotationId"),
            message: text("message"),
        };
        mark_answered(self.root(), &answer, &HostRotate { root: self.root() })
            .map_err(|r| refusal(&r.code, r.message))
    }
    fn stop(&self, args: &Value) -> Result<Value, Refusal> {
        use super::head_session::stop::{check, stop, HostStop, StopArgs};
        let text = |k: &str| args[k].as_str().map(str::to_owned);
        let args = StopArgs {
            persona: text("persona"),
            name: text("name"),
            role: None,
            reason: text("reason"),
            wake_at: text("wakeAt"),
            plan: text("plan"),
            phase: text("phase"),
        };
        let refused = |r: super::head_session::HeadRefusal| refusal(&r.code, r.message);
        check(&args).map_err(refused)?;
        stop(self.root(), &args, &HostStop { root: self.root() }).map_err(refused)
    }
    fn is_plan_head(&self, persona: &str, name: &str) -> bool {
        // A project without a handle has no plan heads; the other rules still apply.
        (persona == "lead" || persona == "planner")
            && handle_prefix(self.root()).is_some_and(|(_, prefix)| {
                name.len() > prefix.len() + 1 && name.starts_with(&format!("{prefix}-"))
            })
    }
    fn asker_answered(&self, role: &str) -> Result<bool, Refusal> {
        let rows = self.host_call(
            &["questions".into(), "--answered".into(), "--json".into()],
            None,
        )?;
        let list = rows
            .as_array()
            .cloned()
            .or_else(|| rows["questions"].as_array().cloned())
            .unwrap_or_default();
        Ok(list.iter().any(|q| {
            q["asker"]["roles"]
                .as_array()
                .is_some_and(|r| r.iter().any(|x| x == role))
        }))
    }
}

/// `internal head-relay [--protocol 1] --run-dir <dir>`.
pub fn main(args: &[String]) -> i32 {
    let run_dir = match args {
        [p, one, flag, dir]
            if p == "--protocol" && one == "1" && flag == "--run-dir" && !dir.is_empty() =>
        {
            PathBuf::from(dir)
        }
        [flag, dir] if flag == "--run-dir" && !dir.is_empty() => PathBuf::from(dir),
        _ => {
            eprintln!("usage: fgos internal head-relay --protocol 1 --run-dir <attemptDir>");
            return EXIT_USAGE;
        }
    };
    let mut text = String::new();
    if std::io::stdin()
        .take(MAX_REQUEST_BYTES + 1)
        .read_to_string(&mut text)
        .is_err()
        || text.len() as u64 > MAX_REQUEST_BYTES
    {
        return refused_line(&refusal(
            "bad-frame",
            "the request is not readable or over the size limit",
        ));
    }
    let request: Value = match serde_json::from_str(&text) {
        Ok(request) => request,
        Err(e) => return refused_line(&refusal("bad-frame", e.to_string())),
    };
    let envelope = match read_envelope(&run_dir) {
        Ok(envelope) => envelope,
        Err(r) => return refused_line(&r),
    };
    let id = request["id"].as_str().unwrap_or_default().to_string();
    let ports = HostPorts {
        envelope: &envelope,
        id: &id,
        claimed: Default::default(),
        new_dirs: Default::default(),
    };
    let caller = Caller {
        persona: &envelope.persona,
        role: &envelope.role,
        writes: &envelope.writes,
        project_root: &envelope.project_root,
        id: &id,
    };
    let verb = request["verb"].as_str().unwrap_or_default();
    #[cfg(unix)]
    let answer = if fgos_run_supervisor::head_request::SESSION_VERBS.contains(&verb) {
        fgos_run_supervisor::head_request::session(verb, &request["args"], &caller, &ports)
    } else {
        relay(verb, &request["args"], &caller, &ports)
    };
    #[cfg(not(unix))]
    let answer = relay(verb, &request["args"], &caller, &ports);
    match answer {
        Ok(data) => {
            emit(json!({ "result": "done", "data": data }));
            EXIT_DONE
        }
        Err(r) => refused_line(&r),
    }
}

/// Whether the head of `role` may ask for `argv` as a policy verb: its persona's row allows it and is not a
/// forwarded one (a ticket only ever runs a verb the request route itself built).
fn persona_allows(role: &str, argv: &[String]) -> bool {
    use fgos_session_host::permissions::{decide, persona_of_role, Decision, Policy};
    persona_of_role(role)
        .and_then(|persona| decide(persona, argv))
        .and_then(|verdict| verdict.rule.map(|rule| (verdict.decision, rule.policy)))
        .is_some_and(|(decision, policy)| decision == Decision::Allow && policy != Policy::Forward)
}

/// The variables a wake must not carry: the mailbox refuses a send to the caller's own session.
fn wake_scrubbed() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = fgos_identity::resolve::ENV_ORDER.to_vec();
    if let Ok(launcher) = fgos_identity::launcher_env("wake", None) {
        names.extend(launcher.unset);
    }
    names.sort_unstable();
    names.dedup();
    names
}

fn not_claimed(dir: &str, detail: &str) -> String {
    format!("discussion {dir} was not claimed, so nothing was landed: {detail}")
}

/// Takes again each claim the ticket of a land carries: one the head still holds is kept. `Some((code, message))` when
/// one cannot be taken, or the ticket could not be made to name its runner: the land does not run.
fn claim_again(root: &Path, folder: &str, ticket: &Value, named: bool) -> Option<(String, String)> {
    let dirs: Vec<String> = serde_json::from_value(ticket["claims"].clone()).unwrap_or_default();
    let first = dirs.first()?;
    let role = format!("head:{folder}");
    let refused = |code: &str, detail: &str| Some((code.to_owned(), not_claimed(first, detail)));
    if !named {
        return refused("ticket-write-failed", "the ticket does not name its runner");
    }
    let Some(persona) = fgos_session_host::permissions::persona_of_role(&role) else {
        return refused("role-mismatch", "the ticket's folder is no head's");
    };
    let _lock = match super::head_claim::claim_lock(root, &role) {
        Ok(lock) => lock,
        Err(why) => return refused("claim-unreadable", &why),
    };
    dirs.iter().find_map(|dir| {
        super::head_claim::claim_discussion(root, dir, persona, &role)
            .err()
            .map(|(code, detail)| (code, not_claimed(dir, &detail)))
    })
}

/// Brings the branch of a `land --branch` ticket up to the trunk before the land, for a head whose permission row
/// declares a worktree of its own, in the worktree that has the branch checked out. `Some((code, message))` when the
/// merge is left open with conflicts: the land does not run. Any other outcome is left to the land to judge.
fn land_refresh(root: &Path, folder: &str, argv: &[String]) -> Option<(String, String)> {
    if argv.first().map(String::as_str) != Some("land") {
        return None;
    }
    let branch = argv.get(argv.iter().position(|a| a == "--branch")? + 1)?;
    let role = format!("head:{folder}");
    let persona = fgos_session_host::permissions::persona_of_role(&role)?;
    let cage = fgos_session_host::permissions::head_cage(persona, None).ok()?;
    if !cage.worktree.is_some_and(|worktree| worktree.session) {
        return None;
    }
    let worktree = worktree_on(root, branch)?;
    let head = super::branch_refresh::Head {
        role: &role,
        commit_for: &role,
        writes: &cage.writes,
    };
    match super::branch_refresh::refresh(&worktree, &head, super::branch_refresh::When::Behind) {
        super::branch_refresh::Refresh::Conflicted(paths) => Some((
            "land-branch-conflicted".to_owned(),
            format!(
                "nothing was landed: the trunk is merged into {branch} with conflicts in {}; solve them, save, and land again",
                paths.join(", ")
            ),
        )),
        _ => None,
    }
}

/// The relay admitted the ticket's new directories without a fetch; the refresh may have brought a newer trunk. A
/// `Some((code, message))` when a tip of the trunk now known holds one of them, or cannot be read: the land does not
/// run.
fn new_dir_taken(root: &Path, ticket: &Value) -> Option<(String, String)> {
    let dirs: Vec<String> = serde_json::from_value(ticket["newDirs"].clone()).unwrap_or_default();
    if dirs.is_empty() {
        return None;
    }
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let trunk = open_repo(&main).and_then(|(driver, repo)| {
        let tips = known_trunk(&driver, &repo)?;
        Ok((driver, repo, tips))
    });
    let taken = match &trunk {
        Err(_) => dirs.first(),
        Ok((driver, repo, tips)) => dirs.iter().find(|dir| {
            tips.iter()
                .any(|at| held_at(driver, repo, at, dir).unwrap_or(true))
        }),
    }?;
    Some((
        "land-branch-not-own".to_owned(),
        format!("nothing was landed: the trunk now holds {taken}, or cannot be read, so the branch does not make it"),
    ))
}

/// The linked worktree of the project at `root` that has `branch` checked out.
fn worktree_on(root: &Path, branch: &str) -> Option<PathBuf> {
    let (driver, repo) = open_repo(root).ok()?;
    let wanted = format!("refs/heads/{branch}");
    let mut cursor = None;
    loop {
        let page = driver.list_worktrees(&repo, cursor, 4096).ok()?;
        for row in page.entries.into_iter().filter(|row| !row.bare) {
            if row.branch.as_ref().is_some_and(|b| b.as_str() == wanted) {
                return Some(PathBuf::from(super::head_session::start::os_string_of(
                    row.path,
                )));
            }
        }
        if page.complete {
            return None;
        }
        cursor = page.next_cursor;
    }
}

fn run_ticket(file: &Path) -> i32 {
    let (ticket, file) = match head_ticket::admit(file, &persona_allows) {
        Ok(admitted) => admitted,
        Err(r) => {
            eprintln!("fgos: {} [{}]", r.message, r.code);
            return EXIT_ERROR;
        }
    };
    let runner =
        fgos_process::facts::self_identity().map_or(Value::Null, |t| t.to_record().to_json());
    let mut running = ticket.clone();
    running["runner"] = runner.clone();
    let named = head_ticket::write(&file, &running, false);
    let dir = file.parent().unwrap_or(Path::new("."));
    let folder = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let id = ticket["id"].as_str().unwrap_or_default();
    let progress_file = dir.join(format!("{id}.progress"));
    let argv: Vec<String> = serde_json::from_value(ticket["argv"].clone()).unwrap_or_default();
    let cwd = PathBuf::from(ticket["cwd"].as_str().unwrap_or("."));
    let mut command = std::process::Command::new(host_bin());
    command
        .args(&argv)
        .current_dir(&cwd)
        .env_remove("FGOS_DISPATCH_DEPTH")
        .env(HEAD_TICKET_ENV, format!("{folder}/{id}"))
        .env(HEAD_TICKET_PROGRESS_ENV, &progress_file);
    // Claims first, once the ticket names this live runner, so no keeper pass gives one back from here to the end.
    let refused = claim_again(&cwd, &folder, &ticket, named.is_ok() && !runner.is_null())
        .or_else(|| land_refresh(&cwd, &folder, &argv))
        .or_else(|| new_dir_taken(&cwd, &ticket));
    let (exit, stdout, stderr, spawn_error) = match refused {
        Some((code, message)) => (
            Some(EXIT_ERROR),
            json!({ "code": code, "message": message }).to_string(),
            String::new(),
            None,
        ),
        None => match run_bounded_command(command, None, RUNNER_TIMEOUT, |_| ()) {
            Ok(BoundedOutcome::Exited(out)) => (
                out.status.code(),
                String::from_utf8_lossy(&out.stdout).into_owned(),
                String::from_utf8_lossy(&out.stderr).into_owned(),
                None,
            ),
            Ok(BoundedOutcome::TimedOut { .. }) => (
                None,
                String::new(),
                String::new(),
                Some("the verb outlived the runner's limit".to_string()),
            ),
            Err(e) => (
                None,
                String::new(),
                String::new(),
                Some(format!("the host did not run: {e}")),
            ),
        },
    };
    let progress = head_ticket::read_file(&progress_file);
    let mut done = head_ticket::settle(
        &running,
        &runner,
        exit,
        &stdout,
        &stderr,
        spawn_error.as_deref(),
        progress.as_ref(),
        &iso_now(),
    );
    if let Err(e) = head_ticket::write(&file, &done, false) {
        eprintln!("fgos: the settled ticket could not be written: {e} [ticket-write-failed]");
        return EXIT_ERROR;
    }
    let _ = std::fs::remove_file(&progress_file);
    let mut wake = std::process::Command::new(host_bin());
    wake.args([
        "mailbox",
        "send",
        "--wake",
        "--to",
        &format!("head:{folder}"),
        "--",
    ])
    .arg(head_ticket::wake_line(&done))
    .current_dir(&cwd);
    for name in wake_scrubbed() {
        wake.env_remove(name);
    }
    let refused = match run_bounded_command(wake, None, WAKE_TIMEOUT, |_| ()) {
        Ok(BoundedOutcome::Exited(out)) if out.status.success() => None,
        Ok(BoundedOutcome::Exited(out)) => Some(format!(
            "refused:{}",
            out.status.code().map_or("signal".into(), |c| c.to_string())
        )),
        Ok(BoundedOutcome::TimedOut { .. }) => Some("refused:timeout".into()),
        Err(e) => Some(format!("refused:{}", e.kind())),
    };
    if let Some(refused) = refused {
        done["wake"] = json!(refused);
        let _ = head_ticket::write(&file, &done, false);
    }
    EXIT_DONE
}

/// The file in a head's lineage directory that keeps what its detached stop could not do.
const STOP_SELF_LOG: &str = "stop-self.log";

fn stop_self(flags: &[String]) -> i32 {
    let value = |name: &str| {
        flags
            .iter()
            .position(|f| f == name)
            .and_then(|at| flags.get(at + 1))
            .filter(|v| !v.is_empty())
    };
    let (Some(persona), Some(name), Some(root), Some(reason)) = (
        value("--persona"),
        value("--name"),
        value("--project-root"),
        value("--reason"),
    ) else {
        return EXIT_USAGE;
    };
    let watched = value("--wait-pid")
        .and_then(|p| p.parse::<u32>().ok())
        .and_then(|pid| fgos_process::facts::identity_of(fgos_process::ProcId(pid)));
    if let Some(watched) = watched {
        let record = watched.to_record();
        let until = std::time::Instant::now() + STOP_WAIT;
        while fgos_process::facts::judge_here(&record) != fgos_process::facts::Verdict::Dead
            && std::time::Instant::now() < until
        {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    std::thread::sleep(STOP_GRACE);
    let mut command = std::process::Command::new(host_bin());
    command
        .args([
            "session", "stop", persona, "--name", name, "--reason", reason, "--json",
        ])
        .current_dir(root)
        .env_remove("FGOS_CONFINED");
    match run_bounded_command(command, None, HOST_VERB_TIMEOUT, |_| ()) {
        Ok(BoundedOutcome::Exited(out)) if out.status.success() => {
            eprint!("{}", String::from_utf8_lossy(&out.stderr));
            EXIT_DONE
        }
        Ok(BoundedOutcome::Exited(out)) => {
            eprintln!(
                "session stop of {persona}-{name} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
            EXIT_ERROR
        }
        _ => EXIT_ERROR,
    }
}

/// `internal head-ticket --ticket <file>` | `--stop-self ...`.
pub fn ticket_main(args: &[String]) -> i32 {
    match args {
        [flag, file] if flag == "--ticket" && !file.is_empty() => run_ticket(Path::new(file)),
        [flag, rest @ ..] if flag == "--stop-self" => stop_self(rest),
        _ => {
            eprintln!("usage: fgos internal head-ticket --ticket <file>");
            EXIT_USAGE
        }
    }
}

// ---- `fgos ticket list`, unconfined ---------------------------------------------------------------------

use crate::routing::Call;
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome,
};
use std::borrow::Cow;
use std::future::Future;
use std::pin::Pin;

pub const OPERATION_ID: &str = "run-supervisor.ticket";

/// The sub-commands of `fgos ticket`.
pub const TICKET_SUBCOMMANDS: &[&str] = &["wait", "list"];

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("run-supervisor"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("run-supervisor.ticket.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("run-supervisor.ticket.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// One `fgos ticket wait <id>` or `fgos ticket list` outside a sandbox: the tickets of the role FGOS_HEAD_ROLE names,
/// in the checkout the caller stands in. A confined head's call never gets here: it goes to its socket.
#[derive(Debug, Clone, PartialEq)]
pub struct TicketRead {
    pub cwd: PathBuf,
    pub role: Option<String>,
    /// `None` lists.
    pub id: Option<String>,
    pub wait: f64,
    pub json: bool,
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// Reads a call of `ticket` (`args[0]` is the verb).
pub fn project_ticket(args: &[OsString]) -> Result<TicketRead, CategorisedRefusal> {
    let call = Call::new(args);
    let mut words = call.arguments().into_iter();
    let usage = || validation("fgos ticket wait <id> [--timeout <seconds>] | fgos ticket list");
    let (id, wait) = match call.sub_word() {
        Some("list") => (None, 0.0),
        Some("wait") => {
            let id = words.next().ok_or_else(usage)?;
            let wait = match call.value("timeout").map_err(validation)? {
                None => head_ticket::RESULT_WAIT_MAX_S,
                Some(text) => text
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|w| w.is_finite() && *w >= 0.0)
                    .ok_or_else(|| validation("ticket wait --timeout takes a number of seconds"))?,
            };
            (Some(id), wait)
        }
        _ => return Err(usage()),
    };
    Ok(TicketRead {
        cwd: std::env::current_dir()
            .map_err(|e| validation(format!("the current directory cannot be read: {e}")))?,
        role: std::env::var("FGOS_HEAD_ROLE")
            .ok()
            .filter(|r| !r.is_empty()),
        id,
        wait,
        json: args.iter().any(|a| a == "--json"),
    })
}

fn answer_ticket(request: &TicketRead) -> Result<Value, CategorisedRefusal> {
    let precondition = |code: &str, message: &str| {
        CategorisedRefusal::new("precondition", format!("{code}: {message}"))
    };
    let role = request.role.as_deref().ok_or_else(|| {
        precondition(
            "no-head-role",
            "ticket reads the tickets of a head role; FGOS_HEAD_ROLE names none here",
        )
    })?;
    let root = fgos_git::invocation_root::resolve_invocation_root(
        &fgos_git::invocation_root::RootRequest {
            cwd: &request.cwd,
            dir: None,
            policy: fgos_git::invocation_root::RootPolicy::CallerTree,
            home: None,
        },
    )
    .map_err(|r| validation(r.message))?
    .root;
    let refused = |r: Refusal| {
        let category = if r.code == "bad-args" || r.code == "bad-role" {
            "validation"
        } else {
            "precondition"
        };
        CategorisedRefusal::new(category, format!("{}: {}", r.code, r.message))
    };
    let dir = head_ticket::ticket_dir(&root, role).map_err(refused)?;
    head_ticket::read(
        &dir,
        request.id.as_deref(),
        request.wait,
        head_ticket::RESULT_WAIT_MAX_S,
        &|unit| assignment_of(&root, unit),
        &|_| {},
    )
    .map_err(refused)
}

pub struct TicketProvider {
    descriptor: ProviderDescriptor,
}

impl TicketProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for TicketProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for TicketProvider {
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
            let request = request.input.downcast_ref::<TicketRead>().ok_or_else(|| {
                ProviderError::SemanticValidation("input is not TicketRead".into())
            })?;
            let contract = DESCRIPTOR.outcome_contract.clone();
            Ok(match answer_ticket(request) {
                Ok(data) => {
                    let (text, exit) = head_ticket::answer_of(&data);
                    let text = (!request.json).then_some(text);
                    let answer = fgos_host_runtime::VerbAnswer { data, exit, text };
                    ProviderOutcome::completed(contract, Box::new(answer))
                }
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    fn plan_text(footprint: &str, marked: bool) -> String {
        let marker = if marked { "contract: plan-v1\n" } else { "" };
        format!("---\n{marker}title: demo\nstatus: running\nfootprint:\n  - {footprint}\n---\n\n# Demo\n")
    }

    // No other test resolves a head name against a trunk whose plan files contradict the record.
    #[cfg(unix)]
    #[test]
    fn a_lead_or_planner_name_finds_its_plan_by_the_recorded_status_whatever_the_files_say() {
        let Some(machines) = crate::wiring::record_fixture::machines(
            module_path!(),
            "a_lead_or_planner_name_finds_its_plan_by_the_recorded_status_whatever_the_files_say",
        ) else {
            return;
        };
        let root = &machines.project;
        std::fs::create_dir_all(root.join(".fgos")).unwrap();
        std::fs::write(
            root.join(".fgos/project.json"),
            "{\"v\":1,\"projectId\":\"0123456789abcdef0123456789abcdef\",\"handle\":\"demo\",\"createdAt\":\"2026-01-01T00:00:00Z\"}\n",
        )
        .unwrap();
        for (dir, file) in [
            ("tidy-old", "running"),
            ("tidy-new", "done"),
            ("sweep", "running"),
        ] {
            std::fs::create_dir_all(root.join("plans").join(dir)).unwrap();
            std::fs::write(
                root.join(format!("plans/{dir}/plan.md")),
                format!("---\nstatus: {file}\n---\n"),
            )
            .unwrap();
        }
        git(root, &["add", "-f", "plans", ".fgos/project.json"]);
        git(root, &["commit", "-qm", "plans"]);
        git(root, &["push", "-q", "origin", "main"]);
        machines.record_status(root, "plan:tidy-old", "done");
        machines.record_status(root, "plan:tidy-new", "running");
        machines.record_status(root, "plan:sweep", "draft");

        let prefix = handle_prefix(root).expect("a project handle").1;
        let found = |persona: &str, plan: &str| {
            task_of_head(root, persona, &format!("{prefix}-{plan}"))
                .map(|task| task.map(|task| task.dir))
                .map_err(|refused| refused.code)
        };

        assert_eq!(found("lead", "tidy"), Ok(Some("tidy-new".to_owned())));
        assert_eq!(found("planner", "sweep"), Ok(Some("sweep".to_owned())));
    }

    // No other test opens a head on a row of which this checkout holds no file.
    #[cfg(unix)]
    #[test]
    fn a_head_on_a_row_with_no_file_is_told_to_show_the_row_of_the_record() {
        let Some(machines) = crate::wiring::record_fixture::machines(
            module_path!(),
            "a_head_on_a_row_with_no_file_is_told_to_show_the_row_of_the_record",
        ) else {
            return;
        };
        machines.add_row("p-abcdefghij", "Ship the newsletter");

        let task = backlog_row_task(&machines.project, "p-abcdefghij").unwrap();

        assert_eq!(task.path, "fgos backlog show p-abcdefghij");
        assert_eq!(
            backlog_row_task(&machines.project, "p-bbbbbbbbbb")
                .map(|task| task.path)
                .map_err(|refused| refused.code),
            Err("row-not-found".into())
        );
    }

    // No other test reaches the port: the frame vectors fake it and the guard's tests read bytes only. It owns the
    // port's wiring: which changed plan files a paths land's named paths select, and which files a branch land changed
    // since its merge base, each read against the trunk tip (the marker) or the merge base (the claim lines).
    #[test]
    #[cfg(unix)]
    fn the_plan_file_port_judges_the_plan_files_a_land_would_change_against_the_trunk_tip() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-plan-file-port-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let root = std::fs::canonicalize(root).unwrap();
        let state = root.join("state");
        std::fs::create_dir_all(&state).unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let root = root.join("project");
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "user.email", "t@example.com"]);
        git(&root, &["config", "user.name", "t"]);
        let (own, other) = (
            "plans/261216-0000-own/plan.md",
            "plans/261216-0001-other/plan.md",
        );
        for file in [own, other] {
            std::fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        }
        std::fs::write(root.join(own), plan_text("src/**", true)).unwrap();
        std::fs::write(root.join(other), plan_text("docs/**", false)).unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "plans"]);
        let base = git(&root, &["rev-parse", "HEAD"]);
        // Its own state root: other tests of this process point FGOS_STATE_ROOT at scratch they remove.
        let driver = GitDriver::new(&state).unwrap();
        let repo = match driver.resolve_repo(&root, &root).unwrap() {
            fgos_git::ResolveRepo::Repository(repo) => repo,
            fgos_git::ResolveRepo::NotARepository => panic!("a repository"),
        };
        // The plan model the repository's own coding pack declares.
        let coding = fgos_host_runtime::packs::parse(
            include_str!("../../../../domains/coding/pack.yaml"),
            "coding",
            &["head", "lead"],
        )
        .unwrap();
        let models =
            crate::pack_exec::guard_models(&[("coding".into(), coding.plan_model.unwrap())]);
        let plan_file_change_in =
            |_: &Path, land: &PlanFileLand<'_>| plan_file_change_at(&driver, &repo, &models, land);

        // A lead's paths land, its plan named through the directory, that widens the footprint is refused.
        std::fs::write(root.join(own), plan_text("src/**\n  - lib/**", true)).unwrap();
        let dir = vec!["plans/261216-0000-own".to_owned()];
        let lead = PlanFileLand::Paths {
            paths: &dir,
            footprint: true,
        };
        let refused = plan_file_change_in(&root, &lead).unwrap_err();
        assert_eq!(
            refused.code, "footprint-change-refused",
            "{}",
            refused.message
        );
        // The same change by a head held to the host and marker rules only passes, as does a land not selecting it.
        let head = PlanFileLand::Paths {
            paths: &dir,
            footprint: false,
        };
        assert!(plan_file_change_in(&root, &head).is_ok());
        let docs = vec!["docs/**".to_owned()];
        assert!(plan_file_change_in(
            &root,
            &PlanFileLand::Paths {
                paths: &docs,
                footprint: true
            }
        )
        .is_ok());
        // Dropping the marker through a glob is refused for any head.
        std::fs::write(root.join(own), plan_text("src/**", false)).unwrap();
        let glob = vec!["plans/*/plan.md".to_owned()];
        let refused = plan_file_change_in(
            &root,
            &PlanFileLand::Paths {
                paths: &glob,
                footprint: false,
            },
        )
        .unwrap_err();
        assert_eq!(
            refused.code, "plan-contract-marker-removed",
            "{}",
            refused.message
        );
        git(&root, &["checkout", "-q", "--", own]);

        // A branch that drops its own plan's marker is refused; one that leaves the plan files alone passes, even
        // after the trunk marked another plan the branch never touched.
        git(&root, &["checkout", "-q", "-b", "drops", &base]);
        std::fs::write(root.join(own), plan_text("src/**", false)).unwrap();
        git(&root, &["commit", "-qam", "drop the marker"]);
        // A branch that writes a claim line into a plan is refused; one that edits a plan's body passes though the trunk
        // rendered a claim into that plan after the branch was cut.
        git(&root, &["checkout", "-q", "-b", "claims", &base]);
        std::fs::write(
            root.join(other),
            plan_text("docs/**", true).replace("status: running", "status: running\nlead: lead:S9"),
        )
        .unwrap();
        git(&root, &["commit", "-qam", "claim the other plan"]);
        git(&root, &["checkout", "-q", "-b", "body", &base]);
        std::fs::write(
            root.join(own),
            format!("{}\nMore.\n", plan_text("src/**", true)),
        )
        .unwrap();
        git(&root, &["commit", "-qam", "edit the body"]);
        git(&root, &["checkout", "-q", "main"]);
        std::fs::write(
            root.join(own),
            plan_text("src/**", true).replace("status: running", "status: running\nlead: lead:S1"),
        )
        .unwrap();
        git(&root, &["commit", "-qam", "render the claim"]);
        git(&root, &["checkout", "-q", "-b", "elsewhere", &base]);
        std::fs::write(root.join("note.md"), "note\n").unwrap();
        git(&root, &["add", "note.md"]);
        git(&root, &["commit", "-qm", "note"]);
        git(&root, &["checkout", "-q", "main"]);
        std::fs::write(root.join(other), plan_text("docs/**", true)).unwrap();
        git(&root, &["commit", "-qam", "mark the other plan"]);
        let refused =
            plan_file_change_in(&root, &PlanFileLand::Branch { branch: "drops" }).unwrap_err();
        assert_eq!(
            refused.code, "plan-contract-marker-removed",
            "{}",
            refused.message
        );
        assert!(plan_file_change_in(
            &root,
            &PlanFileLand::Branch {
                branch: "elsewhere"
            }
        )
        .is_ok());
        let claimed =
            plan_file_change_in(&root, &PlanFileLand::Branch { branch: "claims" }).unwrap_err();
        assert_eq!(claimed.code, "claim-not-held", "{}", claimed.message);
        assert!(plan_file_change_in(&root, &PlanFileLand::Branch { branch: "body" }).is_ok());
        let unknown =
            plan_file_change_in(&root, &PlanFileLand::Branch { branch: "nope" }).unwrap_err();
        assert_eq!(unknown.code, "land-branch-unknown");
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    fn plans(rows: &[(&str, &str)]) -> Vec<(String, String)> {
        rows.iter()
            .map(|(d, s)| (d.to_string(), s.to_string()))
            .collect()
    }

    #[test]
    fn a_head_name_resolves_to_the_one_live_plan_it_prefixes_or_the_plan_it_just_closed() {
        let rows = plans(&[
            ("261124-1026-harden", "running"),
            ("261124-1027-other", "ready"),
            ("261125-0000-old", "done"),
        ]);
        assert_eq!(
            resolve_plan("proj", "proj", "lead", "proj-261124-1026", &rows).unwrap(),
            "261124-1026-harden"
        );
        assert_eq!(
            resolve_plan("proj", "proj", "lead", "proj-261124", &rows)
                .unwrap_err()
                .code,
            "plan-ambiguous"
        );
        assert_eq!(
            resolve_plan("proj", "proj", "lead", "proj-261125", &rows).unwrap(),
            "261125-0000-old"
        );
        assert_eq!(
            resolve_plan("proj", "proj", "lead", "proj-9", &rows)
                .unwrap_err()
                .code,
            "plan-not-found"
        );
        assert_eq!(
            resolve_plan("proj", "proj", "lead", "other-261124", &rows)
                .unwrap_err()
                .code,
            "plan-not-found"
        );
        assert_eq!(
            resolve_plan("proj", "proj", "shaper", "proj-261124", &rows)
                .unwrap_err()
                .code,
            "plan-not-found"
        );
        let long =
            "261124-1026-a-very-long-plan-directory-name-that-the-head-name-limit-cuts-short";
        let tagged = portfolio::head_name("proj", long);
        assert_eq!(
            resolve_plan(
                "proj",
                "proj",
                "lead",
                &tagged,
                &plans(&[(long, "running")])
            )
            .unwrap(),
            long
        );
    }

    #[test]
    fn a_long_discussion_resolves_from_its_tagged_head_name_for_a_planner_and_a_shaper() {
        let long = "ds-q6kga54hr6-discover-p-abcdefghij";
        let twin = "ds-q6kga54hr6-discover-p-zzzzzzzzzz";
        let dirs = vec![long.to_string(), twin.to_string()];
        let tagged = portfolio::head_name("forgent", long);
        assert!(!tagged.ends_with(long), "the name is cut: {tagged}");
        let branch = format!("discussion/{long}");
        for persona in ["planner", "shaper"] {
            for branch in ["", branch.as_str()] {
                assert_eq!(
                    resolve_discussion(Some("forgent"), persona, &tagged, branch, &dirs).unwrap(),
                    long,
                    "{persona} on {branch:?}"
                );
            }
            let other = format!("discussion/{twin}");
            assert_eq!(
                resolve_discussion(Some("forgent"), persona, &tagged, &other, &dirs)
                    .unwrap_err()
                    .code,
                "land-branch-not-own"
            );
            assert_eq!(
                resolve_discussion(Some("forgent"), persona, &tagged, "", &dirs[1..])
                    .unwrap_err()
                    .code,
                "discussion-not-found"
            );
        }
    }

    #[test]
    fn a_shaper_branch_resolves_only_its_own_discussion() {
        let dirs = vec![
            "ds-aaaaaaaaaa-topic".to_string(),
            "ds-bbbbbbbbbb-other".to_string(),
        ];
        let own = resolve_discussion(
            Some("proj"),
            "shaper",
            "proj-topic",
            "discussion/ds-aaaaaaaaaa-topic",
            &dirs,
        );
        assert_eq!(own.unwrap(), "ds-aaaaaaaaaa-topic");
        let other = resolve_discussion(
            Some("proj"),
            "shaper",
            "proj-topic",
            "discussion/ds-bbbbbbbbbb-other",
            &dirs,
        );
        assert_eq!(other.unwrap_err().code, "land-branch-not-own");
        let missing = resolve_discussion(
            Some("proj"),
            "shaper",
            "proj-topic",
            "discussion/ds-cccccccccc-x",
            &dirs,
        );
        assert_eq!(missing.unwrap_err().code, "discussion-not-found");
        assert_eq!(
            resolve_discussion(None, "lead", "x", "b", &dirs)
                .unwrap_err()
                .code,
            "discussion-not-found"
        );
    }

    #[test]
    fn a_ticket_runs_only_a_policy_verb_the_heads_persona_is_granted() {
        let land: Vec<String> = ["land", "--json", "--branch", "b"]
            .map(String::from)
            .to_vec();
        assert!(persona_allows("head:lead-proj-p", &land));
        assert!(!persona_allows(
            "head:planner-proj-p",
            &["run".to_string(), "x".to_string()]
        ));
        assert!(!persona_allows(
            "head:lead-proj-p",
            &[
                "backlog".to_string(),
                "query".to_string(),
                "ready".to_string()
            ]
        ));
        assert!(!persona_allows("lead-proj-p", &land));
    }
}

#[cfg(test)]
mod finish_tests {
    use super::*;

    #[test]
    fn a_question_keeps_its_asker_open_until_acked_unless_the_discussion_may_leave_it_open() {
        let discussion =
            "## Hand-off to the planner\n- open: q-listed\n## Decisions\n- q-elsewhere\n";
        let listed = || OpenAllowed::Listed(handoff_of(discussion));
        let row = |id: &str, state: &str, acked: Value| json!({ "id": id, "state": state, "acked": acked, "asker": { "roles": ["head:shaper-a"] } });
        let blocks = |row: &Value, allowed: OpenAllowed| {
            question_outstanding(row, "head:shaper-a", &allowed).is_some()
        };
        for state in ["open", "defaulted"] {
            assert!(blocks(
                &row("q-listed", state, Value::Null),
                OpenAllowed::None
            ));
            assert!(!blocks(&row("q-listed", state, Value::Null), listed()));
            assert!(blocks(&row("q-elsewhere", state, Value::Null), listed()));
            assert!(!blocks(
                &row("q-elsewhere", state, Value::Null),
                OpenAllowed::All
            ));
        }
        assert!(blocks(
            &row("q-listed", "answered", Value::Null),
            OpenAllowed::All
        ));
        for done in ["acked", "cancelled"] {
            assert!(!blocks(&row("q-x", done, Value::Null), OpenAllowed::None));
        }
        assert!(!blocks(
            &row("q-x", "defaulted", json!({ "by": "a" })),
            OpenAllowed::None
        ));
        assert_eq!(
            question_outstanding(
                &row("q-x", "open", Value::Null),
                "head:shaper-b",
                &OpenAllowed::None
            ),
            None
        );
    }
}
