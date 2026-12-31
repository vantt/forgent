//! The relay verbs of a head's request socket (`head-request.v1.json`): `land`, `supervisor widen`, `run`,
//! `ticket`, `worktree create`, `workflow start`, `workflow gate`, `metrics record`, `supervisor done`,
//! `session finish` and `session hold`. The supervisor already decided the persona may ask for the verb; here each verb re-checks its arguments, because
//! they come from the sandbox, and turns them into the host argv it runs (a long verb as a ticket). Every refusal code is one vector of
//! `head-request-refusals.v1.json`. What the rules need of the world (the caller's plan, what its branch may land,
//! the secretary's run ceilings, a host verb, a ticket) is a port the host fills (`apps/fgos`, `internal head-relay`).

use std::collections::BTreeSet;
use std::path::Path;

use fgos_host_runtime::cli_args::reads_as_flag;
use serde_json::{json, Map, Value};

/// A refused request: a stable code and a plain message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub code: String,
    pub message: String,
}

impl Refusal {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

/// The relay verbs this module answers; every other request verb is not its.
pub const RELAY_VERBS: [&str; 11] = [
    "land",
    "supervisor widen",
    "run",
    "ticket",
    "worktree create",
    "workflow start",
    "workflow gate",
    "metrics record",
    "supervisor done",
    "session finish",
    "session hold",
];

/// Who asks: the envelope's session, never the request.
pub struct Caller<'a> {
    pub persona: &'a str,
    pub role: &'a str,
    /// `session.writes`: the project-relative paths the role may write.
    pub writes: &'a [String],
    pub project_root: &'a Path,
    /// The request id, which is a ticket's id.
    pub id: &'a str,
}

/// The plan a lead belongs to and its effective footprint (pending widens included), as the host answers it.
pub struct CallerPlan {
    pub dir: String,
    pub footprint: Vec<String>,
    /// The most a case of this plan may be opened with; `None` for a plan with no approved frame on record.
    pub frame_ceiling: Option<FrameCeiling>,
}

impl CallerPlan {
    /// A `lane: fast` plan: the one whose frame came from admission, not from an owner's approval.
    fn fast_lane(&self) -> bool {
        self.frame_ceiling
            .as_ref()
            .is_some_and(|ceiling| ceiling.approval.is_none())
    }
}

/// The case frame approved for a plan, as `supervisor footprint` answers it: by admission for a `lane: fast` plan,
/// by the owner's approval question for any other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameCeiling {
    pub dispatches: u64,
    pub mutating_dispatches: u64,
    /// The owner's approval of a normal plan; `None` for the fast lane's frame.
    pub approval: Option<FrameApproval>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameApproval {
    /// The approval question.
    pub question: String,
    /// The rigor floors a case may name.
    pub rigor_floors: Vec<String>,
}

/// The ceilings of a secretary or supervisor run (`secretary.run.*`).
pub struct Ceilings {
    pub max_minutes: u64,
    pub tier: String,
}

/// The plan-file change a head's land would make, judged by `RelayPorts::plan_file_change` before any ticket starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanFileLand<'a> {
    /// A paths land of `paths`: the host and marker rules on every plan file among them, and the footprint rule
    /// too when `footprint` is set (a lead's land).
    Paths {
        paths: &'a [String],
        footprint: bool,
    },
    /// A branch land of `branch`: the marker rule on the plan files the branch changed since its merge base.
    Branch { branch: &'a str },
}

/// What a head's branch may land, as the host reads it: the binding from the head's permission row, the scope from the
/// workflows of the main checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchScope {
    /// The row declares no worktree, so the head lands no branch.
    NoBranch,
    /// Bound to a plan: the branch lands inside the plan's footprint.
    Plan,
    /// Bound to a discussion.
    Discussion(DiscussionScope),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscussionScope {
    /// The branches that are the head's own.
    pub branches: Vec<String>,
    /// The directory names of the head's own discussions.
    pub dirs: Vec<String>,
    /// The head owns a discussion only by its claim (a head on a backlog row): nothing of one is published unless it
    /// holds that claim while it is published.
    pub by_claim: bool,
    /// Set for a head on a backlog row none of whose own discussions on the trunk names that row: its first land.
    pub first: Option<FirstLand>,
    /// The branch may change its own directories.
    pub own: bool,
    /// The project-relative directories under which the branch may make new directories.
    pub new_under: Vec<String>,
    /// The paths the branch changes since its merge base with the target, a rename as both its paths.
    pub changed: Vec<String>,
    /// The directories directly under a `new_under` that are not the branch's to make: the merge base or a tip of the
    /// target known without a fetch (the local branch, the tracking ref) holds them, or another holds their
    /// discussion's claim.
    pub held: BTreeSet<String>,
}

/// What the first land of a head on a row must publish: exactly one new discussion that names the row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FirstLand {
    pub row: String,
    /// The new directories (project-relative) whose discussion names the row under `source`.
    pub naming: Vec<String>,
}

/// What a head that asks to finish still has to do, as the host reads it.
pub struct FinishFacts {
    /// What the head worked on (`plan:<dir>`, `discussion:<id>`) and the state the record holds it in.
    pub artifact: String,
    pub state: String,
    /// Each thing that keeps the session open, a fact that cannot be read included; empty when nothing does.
    pub outstanding: Vec<String>,
}

/// What the rules ask of the world.
pub trait RelayPorts {
    /// The caller's plan: `plan-not-found` or `plan-ambiguous` when its name resolves to none or several.
    fn plan_of_caller(&self) -> Result<CallerPlan, Refusal>;
    /// What the caller's `branch` may land; `land-branch-not-own` when that branch holds another head's discussion.
    fn land_scope(&self, branch: &str) -> Result<BranchScope, Refusal>;
    /// Takes for the caller the claim of the discussion in directory `dir`, before anything of it is published; a
    /// claim it already holds is kept. `Err` is the claim door's refusal.
    fn claim_discussion(&self, dir: &str) -> Result<(), Refusal>;
    /// Whether the caller owns a discussion only by its claim, so that it claims each one it publishes.
    fn publishes_by_claim(&self) -> bool;
    /// Whether the caller's permission row binds it to a plan.
    fn plan_bound(&self) -> bool;
    fn secretary_ceilings(&self) -> Result<Ceilings, Refusal>;
    /// Whether `dir` is a linked worktree of the caller's project (absolute, not the project checkout).
    fn linked_worktree(&self, dir: &str) -> bool;
    /// Runs one host verb and answers its JSON data, or its refusal by its own code.
    fn host_call(&self, argv: &[String], input: Option<&str>) -> Result<Value, Refusal>;
    /// Writes the ticket of the request (`verb`, `argv`), starts its detached runner and answers `{ticket, state}`.
    fn start_ticket(&self, verb: &str, argv: Vec<String>) -> Result<Value, Refusal>;
    /// `ticket`: the caller's tickets, or ticket `id` (waiting up to `wait_s` seconds while it runs).
    fn read_tickets(&self, id: Option<&str>, wait_s: f64) -> Result<Value, Refusal>;
    /// Starts the detached stop of the caller's own session after this request ends, recording `reason`. Whether the
    /// stop started.
    fn stop_self(&self, reason: &str) -> bool;
    /// Holds the caller's own session against a rotation that can wait, or lets it go (`release`): `{held, until?}`.
    /// Refused `hold-not-conversation` for a persona no hold would keep.
    fn hold_session(&self, release: bool) -> Result<Value, Refusal>;
    /// The caller's artifact and everything that still keeps its session open.
    fn finish_facts(&self) -> FinishFacts;
    /// Whether the land may change the plan files it would change: refused by the guard's own code
    /// (`footprint-change-refused`, `host-change-refused`, `plan-contract-marker-removed`). No default body: a port
    /// that answers nothing would let a head bypass the plan-file guards.
    fn plan_file_change(&self, land: &PlanFileLand<'_>) -> Result<(), Refusal>;
}

/// Where a project keeps its discussions.
const DISCUSSIONS: &str = "plans/discussions";
const COORDINATORS: [&str; 2] = ["secretary", "supervisor"];
const TIERS: [&str; 6] = [
    "nano", "mini", "standard", "advanced", "flagship", "frontier",
];
const RUN_PASSTHROUGH_KEYS: [&str; 5] = ["sync", "plan", "phase", "timeout", "effort"];
/// The keys of a lead's run that become one `--<key> <value>` each, in this order: the unit's shape, then the case it
/// runs in. `--verify` is never one of them: its shell command would run outside the head's cage.
const LEAD_RUN_TEXT_KEYS: [&str; 9] = [
    "provider",
    "capability",
    "worktree",
    "case",
    "activity",
    "route",
    "reason",
    "rigor",
    "pattern",
];
/// The keys that only mean something inside a case.
const CASE_KEYS: [&str; 3] = ["activity", "route", "reason"];
const COORDINATION_KIND_PREFIX: &str = "fgos.coordination.";
const RECORDS_MAX: usize = 10;

pub(crate) fn bad_args(message: impl Into<String>) -> Refusal {
    Refusal::new("bad-args", message)
}

fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

pub(crate) fn exact_keys(args: &Map<String, Value>, allowed: &[&str]) -> Result<(), Refusal> {
    match args.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(key) => Err(bad_args(format!("unknown argument {}", quoted(key)))),
        None => Ok(()),
    }
}

/// A value that becomes one argv token must not read as an option.
fn no_dash(key: &str, value: Option<&Value>) -> Result<(), Refusal> {
    match value.and_then(Value::as_str) {
        Some(text) if text.starts_with('-') => {
            Err(bad_args(format!("{key} must not start with \"-\"")))
        }
        _ => Ok(()),
    }
}

fn string_array(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_string))
        .collect()
}

fn non_empty_str(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// A ref name: a letter or digit, then at most 199 of letters, digits, `.`, `_`, `/` and `-`.
fn is_ref(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && text.len() <= 200
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '-'))
}

fn plain_with(path: &str, empty_or_dot: bool) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(',')
        && !path
            .split('/')
            .any(|seg| seg == ".." || (empty_or_dot && (seg.is_empty() || seg == ".")))
}

/// A project-relative write entry: not empty or absolute, no `\`, `,` or `..` segment.
fn plain_entry(path: &str) -> bool {
    plain_with(path, false)
}

/// [`plain_entry`] with no empty or `.` segment either.
fn plain_relative(path: &str) -> bool {
    plain_with(path, true)
}

fn in_grant(path: &str, writes: &[String]) -> bool {
    plain_relative(path)
        && writes.iter().any(|w| {
            let w = w.trim_end_matches('/');
            path == w || path.starts_with(&format!("{w}/"))
        })
}

fn literal_matches(path: &str, scope: &str) -> bool {
    fgos_write_scope::matches(path.as_bytes(), &[scope.to_string()]).unwrap_or(false)
}

/// Whether footprint entry `f` contains every path the requested write entry `e` can name. A literal `e` is asked of
/// the write-scope matcher; a glob `e` is contained when `f` is the same entry, a plain path above its first glob, or a
/// plain prefix followed by one trailing `**`.
fn entry_within(e: &str, f: &str) -> Result<bool, fgos_write_scope::ScopeError> {
    let e = fgos_write_scope::canonicalize(e)?;
    let f = fgos_write_scope::canonicalize(f)?;
    let es: Vec<&str> = e.split('/').collect();
    if !es.iter().any(|s| s.contains('*')) {
        return Ok(literal_matches(&e, &f));
    }
    if e == f {
        return Ok(true);
    }
    let fs: Vec<&str> = f.split('/').collect();
    let first_glob = fs.iter().position(|s| s.contains('*'));
    let prefix = &fs[..first_glob.unwrap_or(fs.len())];
    let open_ended = match first_glob {
        None => true,
        Some(at) => at == fs.len() - 1 && fs[at] == "**",
    };
    Ok(open_ended && prefix.len() <= es.len() && prefix.iter().zip(&es).all(|(a, b)| a == b))
}

/// The write scope to forward for a requested entry, or `None` when the footprint does not cover it. A literal the
/// footprint covers only as a path (not as a subtree) is replaced by the covering footprint entry, so the run's scope
/// never reaches past the footprint; a `.fgos` literal counts only when the footprint lists it literally.
pub fn scope_for(path: &str, footprint: &[String]) -> Option<String> {
    if !plain_entry(path) {
        return None;
    }
    if path.contains('*') {
        return footprint
            .iter()
            .any(|f| entry_within(path, f).unwrap_or(false))
            .then(|| path.to_string());
    }
    let literal = fgos_write_scope::canonicalize(path).ok()?;
    if literal == ".fgos" || literal.starts_with(".fgos/") {
        return footprint
            .iter()
            .any(|f| {
                fgos_write_scope::matches_including_store(
                    literal.as_bytes(),
                    std::slice::from_ref(f),
                )
                .unwrap_or(false)
            })
            .then(|| path.to_string());
    }
    if footprint
        .iter()
        .any(|f| literal_matches(&literal, f) && literal_matches(&format!("{literal}/x"), f))
    {
        return Some(path.to_string());
    }
    footprint
        .iter()
        .find(|f| literal_matches(&literal, f))
        .cloned()
}

/// Answers one relay verb for `caller`: its data, or its refusal.
pub fn relay(
    verb: &str,
    args: &Value,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    let Some(args) = args.as_object() else {
        return Err(bad_args("args must be an object"));
    };
    match verb {
        "land" => land(args, caller, ports),
        "supervisor widen" => widen(args, caller, ports),
        "run" => run(args, caller, ports),
        "ticket" => read_ticket(args, ports),
        "worktree create" => worktree_create(args, caller, ports),
        "workflow start" => workflow_start(args, caller, ports),
        "workflow gate" => workflow_gate(args, caller, ports),
        "metrics record" => metrics_record(args, ports),
        "supervisor done" => supervisor_done(args, ports),
        "session finish" => session_finish(args, caller, ports),
        "session hold" => session_hold(args, ports),
        other => Err(Refusal::new(
            "unknown-verb",
            format!("unknown verb {}", quoted(other)),
        )),
    }
}

fn footprint_of(ports: &dyn RelayPorts, what: &str) -> Result<Vec<String>, Refusal> {
    let plan = ports.plan_of_caller()?;
    if plan.footprint.is_empty() {
        return Err(Refusal::new(
            "write-outside-footprint",
            format!(
                "plan {} has no footprint, so {what} has nothing to be held to",
                plan.dir
            ),
        ));
    }
    Ok(plan.footprint)
}

/// The footprint of a discussion branch: the head's own directory, and each directory directly under a `new_under`
/// that the branch makes. Any other directory under a `new_under` is refused by name; a change outside them is left
/// to the land's own footprint check.
fn discussion_footprint(
    branch: &str,
    scope: &DiscussionScope,
    writes: &[String],
) -> Result<Vec<String>, Refusal> {
    if !scope.branches.iter().any(|own| own == branch) {
        return Err(Refusal::new(
            "land-branch-not-own",
            format!(
                "branch {} is not this head's own discussion branch ({})",
                quoted(branch),
                scope.branches.join(", ")
            ),
        ));
    }
    if let Some(entry) = scope.new_under.iter().find(|d| !in_grant(d, writes)) {
        return Err(Refusal::new(
            "land-scope-over-ceiling",
            format!(
                "the workflow lets this branch make directories under {}, outside the paths this role may write",
                quoted(entry)
            ),
        ));
    }
    let own: Vec<String> = scope
        .dirs
        .iter()
        .map(|dir| format!("{DISCUSSIONS}/{dir}"))
        .collect();
    let under = |path: &str, dir: &str| {
        path.strip_prefix(dir)
            .and_then(|rest| rest.strip_prefix('/'))
            .map(str::to_owned)
    };
    let not_own = |what: &str| {
        Refusal::new(
            "land-branch-not-own",
            format!(
                "the branch changes {}, which is neither its own discussion nor a directory it makes",
                quoted(what)
            ),
        )
    };
    let mut footprint = BTreeSet::new();
    if scope.own {
        footprint.extend(own.iter().cloned());
    }
    for path in &scope.changed {
        if scope.own && own.iter().any(|dir| under(path, dir).is_some()) {
            continue;
        }
        let Some((parent, rest)) = scope
            .new_under
            .iter()
            .filter_map(|parent| Some((parent, under(path, parent)?)))
            .max_by_key(|(parent, _)| parent.len())
        else {
            continue;
        };
        // A file directly under the parent makes no directory; a name the footprint would read as a list or a
        // pattern would widen it.
        let child = rest
            .split_once('/')
            .map(|(child, _)| child)
            .ok_or_else(|| not_own(path))?;
        let dir = format!("{parent}/{child}");
        if child.contains([',', '*', '?', '[', ']', '{', '}', '\\']) || scope.held.contains(&dir) {
            return Err(not_own(&dir));
        }
        footprint.insert(dir);
    }
    // Judged after the changed paths: a directory another holds is the cause to name, not the missing first land.
    if let Some(first) = &scope.first {
        match first.naming.as_slice() {
            [_] => {}
            [] => {
                return Err(Refusal::new(
                    "land-row-discussion-missing",
                    format!(
                        "the branch makes no new discussion that names row {} under source",
                        first.row
                    ),
                ))
            }
            many => {
                return Err(Refusal::new(
                    "land-row-discussion-several",
                    format!(
                        "the branch makes {} new discussions that name row {} under source, and only one may: {}",
                        many.len(),
                        first.row,
                        many.join(", ")
                    ),
                ))
            }
        }
    }
    // An empty footprint would hold the land to nothing.
    if footprint.is_empty() {
        return Err(not_own(own.first().map_or(branch, String::as_str)));
    }
    Ok(footprint.into_iter().collect())
}

/// The discussion directory names a branch of a head that owns by claim publishes something of: each own one it
/// changes, and the one its first land makes.
fn published_by_claim(scope: &DiscussionScope) -> BTreeSet<String> {
    let changed = |dir: &&String| {
        let prefix = format!("{DISCUSSIONS}/{dir}/");
        scope.by_claim && scope.changed.iter().any(|path| path.starts_with(&prefix))
    };
    let own = scope.dirs.iter().filter(changed).cloned();
    let made = scope
        .first
        .iter()
        .flat_map(|first| &first.naming)
        .filter_map(|dir| dir.rsplit('/').next().map(str::to_owned));
    own.chain(made).collect()
}

/// The discussion directory of each listed path that holds something of one; a path that names every discussion at
/// once names none to claim, and is refused.
fn discussions_of_paths(paths: &[String]) -> Result<BTreeSet<String>, Refusal> {
    let mut dirs = BTreeSet::new();
    for path in paths {
        let path = path.trim_end_matches('/');
        if format!("{DISCUSSIONS}/").starts_with(&format!("{path}/")) {
            return Err(Refusal::new(
                "land-branch-not-own",
                format!(
                    "{} names every discussion, not only this head's own",
                    quoted(path)
                ),
            ));
        }
        let under = path
            .strip_prefix(DISCUSSIONS)
            .and_then(|rest| rest.strip_prefix('/'));
        if let Some(rest) = under {
            dirs.insert(rest.split('/').next().unwrap_or(rest).to_owned());
        }
    }
    Ok(dirs)
}

fn land(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    exact_keys(args, &["branch", "paths", "message", "note"])?;
    let (branch, paths, message) = (args.get("branch"), args.get("paths"), args.get("message"));
    if branch.is_none() == paths.is_none() {
        return Err(bad_args("exactly one of branch and paths"));
    }
    if message.is_some() && non_empty_str(message).is_none() {
        return Err(bad_args("message must be a non-empty string"));
    }
    no_dash("branch", branch)?;
    no_dash("message", message)?;
    // A note is prose and may open with a list dash; only `--` would be read as a flag instead of the value.
    let note = match args.get("note") {
        None => None,
        Some(note) => Some(
            non_empty_str(Some(note))
                .filter(|n| !reads_as_flag(n) && !n.contains('\0'))
                .ok_or_else(|| {
                    bad_args("note must be a non-empty string that does not start with \"--\"")
                })?,
        ),
    };
    if note.is_some() && branch.is_none() {
        return Err(bad_args("note goes with a branch"));
    }
    for p in paths.and_then(Value::as_array).into_iter().flatten() {
        no_dash("paths", Some(p))?;
    }
    let mut argv: Vec<String> = vec!["land".into(), "--json".into()];
    if let Some(branch) = branch {
        let branch = branch
            .as_str()
            .filter(|b| is_ref(b))
            .ok_or_else(|| bad_args("branch must be a branch name"))?;
        let mut claims = BTreeSet::new();
        let footprint = match ports.land_scope(branch)? {
            BranchScope::NoBranch => {
                return Err(Refusal::new(
                    "land-branch-lead-only",
                    "this head lands no branch: its permission row declares no worktree",
                ))
            }
            BranchScope::Plan => footprint_of(ports, "a branch")?.join(","),
            BranchScope::Discussion(scope) => {
                let footprint = discussion_footprint(branch, &scope, caller.writes)?.join(",");
                claims = published_by_claim(&scope);
                footprint
            }
        };
        ports.plan_file_change(&PlanFileLand::Branch { branch })?;
        // Every refusal of the arguments and the branch is behind: the claim comes before anything is published.
        for dir in &claims {
            ports.claim_discussion(dir)?;
        }
        argv.extend([
            "--branch".into(),
            branch.into(),
            "--footprint".into(),
            footprint,
        ]);
        if let Some(note) = note {
            argv.extend(["--note".into(), note.into()]);
        }
    } else {
        let paths = paths
            .and_then(string_array)
            .filter(|p| !p.is_empty())
            .ok_or_else(|| bad_args("paths must be a non-empty array of strings"))?;
        let message =
            non_empty_str(message).ok_or_else(|| bad_args("message is required with paths"))?;
        if let Some(p) = paths.iter().find(|p| !in_grant(p, caller.writes)) {
            return Err(Refusal::new(
                "path-outside-grant",
                format!("{} lies outside the paths this role may write", quoted(p)),
            ));
        }
        // The plan-file guards run here, before any ticket: land itself reads no plan file.
        ports.plan_file_change(&PlanFileLand::Paths {
            paths: &paths,
            footprint: ports.plan_bound(),
        })?;
        if ports.publishes_by_claim() {
            for dir in discussions_of_paths(&paths)? {
                ports.claim_discussion(&dir)?;
            }
        }
        argv.extend([
            "--paths".into(),
            paths.join(","),
            "--message".into(),
            message.into(),
        ]);
    }
    ports.start_ticket("land", argv)
}

fn widen(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    if caller.persona != "lead" && caller.persona != "supervisor" {
        return Err(Refusal::new(
            "role-mismatch",
            "only a lead or the supervisor widens a plan footprint",
        ));
    }
    exact_keys(
        args,
        &["plan", "phase", "path", "paths", "criterion", "withdraw"],
    )?;
    let withdraw = match args.get("withdraw") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => return Err(bad_args("withdraw must be a boolean")),
    };
    let mut paths: Vec<Value> = Vec::new();
    if let Some(path) = args.get("path") {
        if !path.is_string() {
            return Err(bad_args("path must be a string"));
        }
        paths.push(path.clone());
    }
    if let Some(list) = args.get("paths") {
        let list = list
            .as_array()
            .ok_or_else(|| bad_args("paths must be an array of strings"))?;
        paths.extend(list.iter().cloned());
    }
    let plan = match args.get("plan") {
        None | Some(Value::Null) => return Err(bad_args("plan is required")),
        Some(Value::String(s)) if s.is_empty() => return Err(bad_args("plan is required")),
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return Err(bad_args("plan must be a string")),
    };
    no_dash("plan", args.get("plan"))?;
    let normalized = plan
        .strip_prefix("plans/")
        .unwrap_or(plan)
        .trim_end_matches('/')
        .to_string();
    let mut dir = normalized.clone();
    if caller.persona == "lead" {
        let own = ports.plan_of_caller()?;
        if normalized != own.dir {
            return Err(Refusal::new(
                "plan-not-own",
                format!(
                    "plan {} is not this lead's own plan ({})",
                    quoted(plan),
                    own.dir
                ),
            ));
        }
        dir = own.dir;
    }
    let phase = match args.get("phase") {
        None | Some(Value::Null) => return Err(bad_args("phase is required")),
        Some(Value::String(s)) if s.is_empty() => return Err(bad_args("phase is required")),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(_) => return Err(bad_args("phase must be a string or number")),
    };
    no_dash("phase", Some(&json!(phase)))?;
    if paths.is_empty() {
        return Err(bad_args("at least one path is required"));
    }
    let mut words = Vec::new();
    for p in &paths {
        let text = p
            .as_str()
            .filter(|t| plain_entry(t))
            .ok_or_else(|| bad_args(format!("invalid path entry {p}")))?;
        no_dash("path", Some(p))?;
        words.push(text.to_string());
    }
    if withdraw {
        if !matches!(args.get("criterion"), None | Some(Value::Null)) {
            return Err(bad_args("criterion is not allowed with withdraw"));
        }
        let mut argv: Vec<String> = vec![
            "supervisor".into(),
            "widen".into(),
            dir,
            "--phase".into(),
            phase,
        ];
        for p in words {
            argv.extend(["--path".into(), p]);
        }
        argv.extend(["--withdraw".into(), "--json".into()]);
        return ports.start_ticket("supervisor widen", argv);
    }
    let criterion = match args.get("criterion") {
        None | Some(Value::Null) => return Err(bad_args("criterion is required")),
        Some(Value::String(s)) if s.is_empty() => return Err(bad_args("criterion is required")),
        Some(Value::String(s)) if s.starts_with('-') => {
            return Err(bad_args("criterion must not start with \"-\""))
        }
        Some(Value::String(s)) => s.trim().parse::<f64>().ok(),
        Some(Value::Number(n)) => n.as_f64(),
        Some(_) => None,
    };
    let criterion = criterion
        .filter(|c| c.fract() == 0.0 && *c >= 1.0 && *c <= 9_007_199_254_740_991.0)
        .ok_or_else(|| bad_args("criterion must be a positive integer at least 1"))?;
    let mut argv: Vec<String> = vec![
        "supervisor".into(),
        "widen".into(),
        dir,
        "--phase".into(),
        phase,
    ];
    for p in words {
        argv.extend(["--path".into(), p]);
    }
    argv.extend([
        "--criterion".into(),
        (criterion as u64).to_string(),
        "--json".into(),
    ]);
    ports.start_ticket("supervisor widen", argv)
}

fn push_passthrough(
    argv: &mut Vec<String>,
    args: &Map<String, Value>,
    skip: &[&str],
) -> Result<(), Refusal> {
    for key in RUN_PASSTHROUGH_KEYS {
        if skip.contains(&key) {
            continue;
        }
        let Some(value) = args.get(key) else { continue };
        let text = non_empty_str(Some(value))
            .ok_or_else(|| bad_args(format!("{key} must be a non-empty string")))?;
        no_dash(key, Some(value))?;
        argv.extend([format!("--{key}"), text.to_string()]);
    }
    Ok(())
}

fn whole_number(value: &Value) -> Option<i64> {
    value
        .as_f64()
        .filter(|n| n.fract() == 0.0 && n.abs() < 9e15)
        .map(|n| n as i64)
}

/// The run of a coordinator: one unit built from a prompt, read-only unless it writes into a linked worktree, held to
/// the `secretary.run.*` ceilings (a request may ask for less, never more).
fn coordinator_run_argv(
    args: &Map<String, Value>,
    ports: &dyn RelayPorts,
) -> Result<Vec<String>, Refusal> {
    if args.contains_key("unit") || args.contains_key("units") {
        return Err(Refusal::new(
            "run-one-unit",
            "a secretary run is one unit built from a prompt",
        ));
    }
    let mut allowed = vec!["prompt", "writes", "worktree", "maxMinutes", "tier"];
    allowed.extend(RUN_PASSTHROUGH_KEYS);
    exact_keys(args, &allowed)?;
    let prompt = non_empty_str(args.get("prompt"))
        .ok_or_else(|| bad_args("prompt must be a non-empty string"))?;
    no_dash("prompt", args.get("prompt"))?;
    let ceilings = ports.secretary_ceilings()?;
    let ceiling_exceeded = |message: String| Refusal::new("run-ceiling-exceeded", message);
    let mut asked = args.get("maxMinutes").cloned();
    if let Some(timeout) = args.get("timeout") {
        let minutes = timeout
            .as_str()
            .and_then(|t| t.strip_suffix('m'))
            .filter(|m| !m.is_empty() && m.chars().all(|c| c.is_ascii_digit()))
            .and_then(|m| m.parse::<i64>().ok())
            .ok_or_else(|| bad_args("timeout must be whole minutes such as 30m"))?;
        if asked.is_some() {
            return Err(bad_args(
                "timeout and maxMinutes name the same limit; send one",
            ));
        }
        asked = Some(json!(minutes));
    }
    let minutes = match asked {
        None => ceilings.max_minutes as i64,
        Some(value) => whole_number(&value)
            .filter(|m| *m >= 1)
            .ok_or_else(|| bad_args("maxMinutes must be a whole number of minutes, at least 1"))?,
    };
    if minutes > ceilings.max_minutes as i64 {
        return Err(ceiling_exceeded(format!(
            "{minutes} minutes is over secretary.run.maxMinutes ({})",
            ceilings.max_minutes
        )));
    }
    let tier = match args.get("tier") {
        None => ceilings.tier.clone(),
        Some(t) => t.as_str().unwrap_or_default().to_string(),
    };
    let rank = |t: &str| TIERS.iter().position(|x| *x == t);
    let Some(asked_rank) = rank(&tier) else {
        return Err(bad_args(format!(
            "tier must be one of {}",
            TIERS.join(", ")
        )));
    };
    if rank(&ceilings.tier).is_some_and(|ceiling| asked_rank > ceiling) {
        return Err(ceiling_exceeded(format!(
            "tier {tier} is above secretary.run.tier ({})",
            ceilings.tier
        )));
    }
    let writes = match args.get("writes") {
        None => None,
        Some(w) => Some(
            string_array(w)
                .filter(|w| !w.is_empty())
                .ok_or_else(|| bad_args("writes must be a non-empty array of strings"))?,
        ),
    };
    let worktree = match args.get("worktree") {
        None => None,
        Some(w) => Some(
            non_empty_str(Some(w))
                .ok_or_else(|| bad_args("worktree must be a non-empty string"))?,
        ),
    };
    no_dash("worktree", args.get("worktree"))?;
    for p in writes.iter().flatten() {
        no_dash("writes", Some(&json!(p)))?;
        if !plain_entry(p) {
            return Err(bad_args(format!(
                "{} is not a plain project-relative path",
                quoted(p)
            )));
        }
    }
    if (writes.is_some() || worktree.is_some())
        && !worktree.is_some_and(|w| ports.linked_worktree(w))
    {
        return Err(Refusal::new(
            "writes-need-linked-worktree",
            "a secretary run that writes, or names a worktree, needs worktree to be a linked worktree of this project",
        ));
    }
    let mut argv: Vec<String> = vec![
        "run".into(),
        prompt.into(),
        "--timeout".into(),
        format!("{minutes}m"),
        "--override".into(),
        json!({ "tier": tier }).to_string(),
    ];
    if let Some(writes) = writes {
        argv.extend(["--writes".into(), writes.join(",")]);
    }
    if let Some(worktree) = worktree {
        argv.extend(["--worktree".into(), worktree.into()]);
    }
    push_passthrough(&mut argv, args, &["timeout"])?;
    argv.push("--json".into());
    Ok(argv)
}

fn run(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    if COORDINATORS.contains(&caller.persona) {
        return ports.start_ticket("run", coordinator_run_argv(args, ports)?);
    }
    if caller.persona == "lead" && args.contains_key("abortSync") {
        return abort_sync(args, caller, ports);
    }
    let mut allowed = vec!["prompt", "writes", "input"];
    allowed.extend(LEAD_RUN_TEXT_KEYS);
    allowed.extend(RUN_PASSTHROUGH_KEYS);
    exact_keys(args, &allowed)?;
    if caller.persona != "lead" {
        return Err(Refusal::new(
            "role-mismatch",
            "only a lead, the secretary or the supervisor runs",
        ));
    }
    // A run with a `sync` and no prompt is sync-only; one with neither has nothing to do.
    if !args.contains_key("prompt") && !args.contains_key("sync") {
        return Err(bad_args("prompt is required unless the run only syncs"));
    }
    for key in std::iter::once("prompt").chain(LEAD_RUN_TEXT_KEYS) {
        if args.contains_key(key) && non_empty_str(args.get(key)).is_none() {
            return Err(bad_args(format!("{key} must be a non-empty string")));
        }
        no_dash(key, args.get(key))?;
    }
    let in_case = args.contains_key("case");
    if in_case && !args.contains_key("activity") {
        return Err(bad_args("activity is required with case"));
    }
    if let Some(key) = CASE_KEYS
        .iter()
        .find(|k| !in_case && args.contains_key(**k))
    {
        return Err(bad_args(format!("{key} needs case")));
    }
    // Every comma-separated input is a plain project-relative file the unit reads from its worktree.
    if let Some(input) = args.get("input") {
        let text = non_empty_str(Some(input))
            .ok_or_else(|| bad_args("input must be a non-empty string"))?;
        if let Some(bad) = text.split(',').find(|p| !plain_relative(p)) {
            return Err(bad_args(format!(
                "input {} is not a plain project-relative path",
                quoted(bad)
            )));
        }
    }
    let writes = match args.get("writes") {
        None => Vec::new(),
        Some(w) => string_array(w).ok_or_else(|| bad_args("writes must be an array of strings"))?,
    };
    for p in &writes {
        no_dash("writes", Some(&json!(p)))?;
    }
    // One harness (OS-D21): a lead's phase work is a case's activity, never a bare run that writes. A fast-lane plan
    // opens no case, so its lead's one writing run outside a case is a sync (no prompt) of its own plan worktree.
    let fast_sync = !writes.is_empty()
        && !in_case
        && args.contains_key("sync")
        && !args.contains_key("prompt")
        && own_plan_worktree(args, caller, ports).is_ok_and(|(worktree, plan)| {
            plan.fast_lane()
                && worktree
                    .trim_end_matches('/')
                    .ends_with(&format!("{}-plan", plan.dir))
        });
    if !writes.is_empty() && !in_case && !fast_sync {
        return Err(Refusal::new(
            "lead-run-outside-case",
            "a lead's run that writes runs inside a workflow case: propose the slices with `fgos workflow propose --slices <file> --plan plans/<dir>/plan.md`, open the case with the `workflow start` line it prints, then run with --case <caseId> --activity <activity>",
        ));
    }
    // The prompt leads: the CLI parser reads a value after `--flag` as that flag's value, so `--json` goes last.
    let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_string);
    let mut argv: Vec<String> = vec!["run".into()];
    argv.extend(text("prompt"));
    let mut plan_dir = None;
    if !writes.is_empty() {
        let plan = ports.plan_of_caller()?;
        let mut scopes: Vec<String> = Vec::new();
        for p in &writes {
            let scope = scope_for(p, &plan.footprint).ok_or_else(|| {
                Refusal::new(
                    "write-outside-footprint",
                    format!(
                        "{} is outside the footprint of plan {}",
                        quoted(p),
                        plan.dir
                    ),
                )
            })?;
            if !scopes.contains(&scope) {
                scopes.push(scope);
            }
        }
        argv.extend(["--writes".into(), scopes.join(",")]);
        plan_dir = Some(format!("plans/{}", plan.dir));
    }
    for key in LEAD_RUN_TEXT_KEYS.into_iter().chain(["input"]) {
        if let Some(value) = text(key) {
            argv.extend([format!("--{key}"), value]);
        }
    }
    push_passthrough(&mut argv, args, &[])?;
    // A run that writes serves the caller's own plan: tag it so metrics group the run by plan; an explicit plan stays.
    if let (false, Some(dir)) = (args.contains_key("plan"), plan_dir) {
        argv.extend(["--plan".into(), dir]);
    }
    argv.push("--json".into());
    ports.start_ticket("run", argv)
}

/// `run --resume <id> --abort-sync --worktree <w>`: aborts the merge one unit run left open in the lead's own plan
/// worktree. The host refuses a unit run of another worktree. A plain resume is not this door's.
fn abort_sync(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    exact_keys(args, &["abortSync", "resume", "worktree"])?;
    if args.get("abortSync") != Some(&Value::Bool(true)) {
        return Err(bad_args("abortSync is true or absent"));
    }
    let id = non_empty_str(args.get("resume"))
        .ok_or_else(|| bad_args("resume is required: the unit run that left the merge open"))?;
    no_dash("resume", args.get("resume"))?;
    let (worktree, _) = own_plan_worktree(args, caller, ports)?;
    let argv = [
        "run",
        "--resume",
        id,
        "--abort-sync",
        "--worktree",
        worktree,
        "--json",
    ];
    ports.start_ticket("run", argv.map(str::to_owned).to_vec())
}

/// The worktree a lead's case runs in: a linked worktree of the project whose last segment is the lead's plan
/// directory name or starts with it and `-` (`<plan dir>-plan`, `<plan dir>-p<NN>`), so a lead opens and gates cases
/// only in its own plan's worktrees.
fn own_plan_worktree<'a>(
    args: &'a Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<(&'a str, CallerPlan), Refusal> {
    if caller.persona != "lead" {
        return Err(Refusal::new(
            "role-mismatch",
            "only a lead opens or gates a case through its socket",
        ));
    }
    let worktree = non_empty_str(args.get("worktree"))
        .ok_or_else(|| bad_args("worktree is required: a case runs in a linked worktree"))?;
    no_dash("worktree", args.get("worktree"))?;
    let plan = ports.plan_of_caller()?;
    let name = worktree
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    let named_for_plan = name == plan.dir || name.starts_with(&format!("{}-", plan.dir));
    if !(named_for_plan && ports.linked_worktree(worktree)) {
        return Err(Refusal::new(
            "worktree-not-own",
            format!(
                "{} is not a linked worktree of this lead's plan {} (<project>-worktrees/{}-plan or {}-p<NN>)",
                quoted(worktree),
                plan.dir,
                plan.dir,
                plan.dir
            ),
        ));
    }
    Ok((worktree, plan))
}

/// `workflow start <guide> --request <r> --frame <f> [--inherit <case>] [--plan plans/<dir>] --worktree <w>`: opens a
/// conductor case of the lead's own plan in its worktree; the host is always given that plan. It answers at once (a guide with activities has no process), so it is no ticket.
fn workflow_start(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    exact_keys(
        args,
        &["guide", "request", "frame", "inherit", "plan", "worktree"],
    )?;
    for key in ["guide", "request", "frame", "inherit", "plan"] {
        let required = !matches!(key, "inherit" | "plan");
        if (required || args.contains_key(key)) && non_empty_str(args.get(key)).is_none() {
            return Err(bad_args(format!("{key} must be a non-empty string")));
        }
        no_dash(key, args.get(key))?;
    }
    let (worktree, plan) = own_plan_worktree(args, caller, ports)?;
    let text = |key: &str| args[key].as_str().unwrap_or_default().to_string();
    let own = format!("plans/{}", plan.dir);
    if args.contains_key("plan") && text("plan").trim_end_matches('/') != own {
        return Err(bad_args(format!("plan must be the lead's own plan {own}")));
    }
    if let Some(ceiling) = plan.frame_ceiling {
        within_ceiling(&text("frame"), &ceiling)?;
    }
    let mut argv: Vec<String> = vec![
        "workflow".into(),
        "start".into(),
        text("guide"),
        "--request".into(),
        text("request"),
        "--frame".into(),
        text("frame"),
        "--plan".into(),
        own,
    ];
    if args.contains_key("inherit") {
        argv.extend(["--inherit".into(), text("inherit")]);
    }
    argv.extend(["--worktree".into(), worktree.into(), "--json".into()]);
    ports.host_call(&argv, None)
}

/// The frame of a case under an approved ceiling, read strictly: each of the two counts exactly once, a plain integer
/// not above the ceiling, and under an owner's approval one `rigorFloor` not below the approved one. The workflow parser trims its keys and lets the last duplicate win, so a text with any other character, a
/// repeated key or a form this cannot read is refused with the same code as a count over the ceiling.
fn within_ceiling(frame: &str, ceiling: &FrameCeiling) -> Result<(), Refusal> {
    let refused = |why: String| {
        match &ceiling.approval {
        None => Refusal::new(
            "frame-over-fast-lane",
            format!(
                "a fast-lane plan opens its case with dispatches={} or less and mutatingDispatches={} or less, \
                 each named once: {why}",
                ceiling.dispatches, ceiling.mutating_dispatches
            ),
        ),
        Some(approval) => Refusal::new(
            "frame-over-approved",
            format!(
                "the owner approved ({}) cases of dispatches={} or less and mutatingDispatches={} or less at \
                 rigorFloor {}, each named once; a case that needs more is a new approval question: {why}",
                approval.question,
                ceiling.dispatches,
                ceiling.mutating_dispatches,
                approval.rigor_floors.join("|")
            ),
        ),
    }
    };
    if !frame
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "=,_-".contains(c))
    {
        return Err(refused(
            "the frame holds a space or another character".into(),
        ));
    }
    let once = |key: &str| {
        let values: Vec<&str> = frame
            .split(',')
            .filter_map(|pair| pair.split_once('='))
            .filter(|(k, _)| *k == key)
            .map(|(_, v)| v)
            .collect();
        match values.as_slice() {
            [value] => Ok(*value),
            _ => Err(refused(format!("{key} is named {} times", values.len()))),
        }
    };
    if let Some(approval) = &ceiling.approval {
        let floor = once("rigorFloor")?;
        if !approval.rigor_floors.iter().any(|r| r == floor) {
            return Err(refused(format!("rigorFloor={floor}")));
        }
    }
    for (key, most) in [
        ("dispatches", ceiling.dispatches),
        ("mutatingDispatches", ceiling.mutating_dispatches),
    ] {
        let value = once(key)?;
        let count = value
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| value.parse::<u64>().ok())
            .flatten();
        if !count.is_some_and(|count| count <= most) {
            return Err(refused(format!("{key}={value}")));
        }
    }
    Ok(())
}

/// `workflow gate <case> --worktree <w> --writes <paths>`: the runner's whole-worktree check of a case
/// in the lead's own plan worktree, settled as a receipt. The check may run long, so it is a ticket.
fn workflow_gate(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    exact_keys(args, &["case", "worktree", "writes"])?;
    if non_empty_str(args.get("case")).is_none() {
        return Err(bad_args("case must be a non-empty string"));
    }
    no_dash("case", args.get("case"))?;
    let writes = args
        .get("writes")
        .and_then(string_array)
        .filter(|w| !w.is_empty())
        .ok_or_else(|| bad_args("writes must be a non-empty array of strings"))?;
    if let Some(bad) = writes
        .iter()
        .find(|p| !plain_entry(p) || p.starts_with('-'))
    {
        return Err(bad_args(format!(
            "{} is not a plain project-relative path",
            quoted(bad)
        )));
    }
    let (worktree, _) = own_plan_worktree(args, caller, ports)?;
    let text = |key: &str| args[key].as_str().unwrap_or_default().to_string();
    let argv: Vec<String> = vec![
        "workflow".into(),
        "gate".into(),
        text("case"),
        "--worktree".into(),
        worktree.into(),
        "--writes".into(),
        writes.join(","),
        "--json".into(),
    ];
    ports.start_ticket("workflow gate", argv)
}

fn read_ticket(args: &Map<String, Value>, ports: &dyn RelayPorts) -> Result<Value, Refusal> {
    exact_keys(args, &["id", "wait"])?;
    let wait = match args.get("wait") {
        None => 0.0,
        Some(w) => w
            .as_f64()
            .filter(|w| w.is_finite() && *w >= 0.0)
            .ok_or_else(|| bad_args("wait must be a number of seconds"))?,
    };
    let id = match args.get("id") {
        None => None,
        Some(Value::String(id)) => Some(id.as_str()),
        Some(_) => return Err(bad_args("id must be a string")),
    };
    ports.read_tickets(id, wait)
}

fn worktree_create(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    exact_keys(args, &["path", "branch", "base"])?;
    if caller.persona != "lead" {
        return Err(Refusal::new(
            "role-mismatch",
            "only a lead creates worktrees",
        ));
    }
    let path = non_empty_str(args.get("path"))
        .filter(|p| !p.starts_with('-'))
        .ok_or_else(|| bad_args("path must be a path"))?;
    let branch = args
        .get("branch")
        .and_then(Value::as_str)
        .filter(|b| is_ref(b))
        .ok_or_else(|| bad_args("branch is required: a detached worktree is not this door's"))?;
    let base = match args.get("base") {
        None => None,
        Some(b) => Some(
            b.as_str()
                .filter(|b| is_ref(b))
                .ok_or_else(|| bad_args("base must be a ref"))?,
        ),
    };
    if !path.starts_with('/') {
        return Err(bad_args(
            "path must be absolute, in the sibling worktrees directory of the project (<project dir>-worktrees/<plan dir>-p<NN>)",
        ));
    }
    if lexically_inside(Path::new(path), caller.project_root) {
        return Err(bad_args(
            "path must be outside the project root (it holds the sandbox writes of the head)",
        ));
    }
    let mut argv: Vec<String> = vec![
        "worktree".into(),
        "create".into(),
        path.into(),
        "--branch".into(),
        branch.into(),
    ];
    if let Some(base) = base {
        argv.extend(["--base".into(), base.into()]);
    }
    argv.push("--json".into());
    match ports.host_call(&argv, None) {
        Ok(answer) if answer.as_object().is_some_and(|o| !o.is_empty()) => Ok(answer),
        Ok(_) => Ok(json!({ "created": true })),
        Err(mut refused) => {
            if refused.code == "host-failed" {
                refused.code = "worktree-create-failed".into();
            }
            Err(refused)
        }
    }
}

/// Whether `path`, resolved lexically (`.` and `..` folded), is `root` or below it.
fn lexically_inside(path: &Path, root: &Path) -> bool {
    use std::path::Component;
    let fold = |p: &Path| {
        let mut out: Vec<std::ffi::OsString> = Vec::new();
        for c in p.components() {
            match c {
                Component::ParentDir => {
                    out.pop();
                }
                Component::Normal(n) => out.push(n.to_os_string()),
                _ => {}
            }
        }
        out
    };
    let (p, r) = (fold(path), fold(root));
    p.len() >= r.len() && p[..r.len()] == r[..]
}

fn metrics_record(args: &Map<String, Value>, ports: &dyn RelayPorts) -> Result<Value, Refusal> {
    exact_keys(args, &["records"])?;
    let records = args
        .get("records")
        .and_then(Value::as_array)
        .filter(|r| (1..=RECORDS_MAX).contains(&r.len()))
        .ok_or_else(|| bad_args(format!("records must be 1 to {RECORDS_MAX} record objects")))?;
    for record in records {
        if !record.is_object() {
            return Err(bad_args("every record must be an object"));
        }
        if !record["kind"]
            .as_str()
            .is_some_and(|k| k.starts_with(COORDINATION_KIND_PREFIX))
        {
            return Err(Refusal::new(
                "kind-not-allowed",
                format!(
                    "this door records {COORDINATION_KIND_PREFIX}* kinds only, got {}",
                    record["kind"]
                ),
            ));
        }
    }
    let argv: Vec<String> = ["metrics", "record", "--json", "-"]
        .map(String::from)
        .to_vec();
    ports.host_call(&argv, Some(&Value::Array(records.clone()).to_string()))
}

fn supervisor_done(args: &Map<String, Value>, ports: &dyn RelayPorts) -> Result<Value, Refusal> {
    exact_keys(args, &[])?;
    let argv: Vec<String> = ["supervisor", "done", "--json"].map(String::from).to_vec();
    let mut data = ports.host_call(&argv, None)?;
    // The caller ends its own session after this request has answered (the stop waits for the route to exit).
    if data["done"] == true && ports.stop_self("supervisor-done") {
        data["stopping"] = json!(true);
    }
    Ok(data)
}

/// `session hold [--release]`: a head keeps, or lets go of, its own session. The caller names no session.
fn session_hold(args: &Map<String, Value>, ports: &dyn RelayPorts) -> Result<Value, Refusal> {
    exact_keys(args, &["release"])?;
    let release = match args.get("release") {
        None => false,
        Some(Value::Bool(release)) => *release,
        Some(_) => return Err(bad_args("release must be true or false")),
    };
    ports.hold_session(release)
}

/// `session finish`: a planner or shaper ends its own session, and only its own, when nothing is outstanding.
fn session_finish(
    args: &Map<String, Value>,
    caller: &Caller,
    ports: &dyn RelayPorts,
) -> Result<Value, Refusal> {
    exact_keys(args, &[])?;
    if !matches!(caller.persona, "planner" | "shaper") {
        return Err(Refusal::new(
            "role-mismatch",
            "only a planner or a shaper finishes its own session",
        ));
    }
    let facts = ports.finish_facts();
    if !facts.outstanding.is_empty() {
        return Err(Refusal::new(
            "finish-outstanding",
            format!("outstanding: {}", facts.outstanding.join("; ")),
        ));
    }
    let line = format!(
        "FINISHED {}: {} is {}, nothing outstanding",
        caller.role, facts.artifact, facts.state
    );
    let stopping = ports.stop_self("finished");
    Ok(json!({ "finished": true, "line": line, "stopping": stopping }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grant_holds_a_plain_path_at_or_below_it_and_nothing_that_climbs() {
        let writes = vec!["plans/p".to_string(), "docs/x.md".to_string()];
        assert!(in_grant("plans/p/a.md", &writes) && in_grant("docs/x.md", &writes));
        for bad in [
            "plans/p/../../x",
            "plans/pp/a",
            "/plans/p/a",
            "plans/p//a",
            "plans/p/./a",
            "a,b",
        ] {
            assert!(!in_grant(bad, &writes), "{bad}");
        }
    }

    #[test]
    fn a_path_inside_the_project_root_is_found_lexically() {
        let root = Path::new("/w/proj");
        assert!(lexically_inside(Path::new("/w/proj/x"), root));
        assert!(lexically_inside(Path::new("/w/other/../proj"), root));
        assert!(!lexically_inside(Path::new("/w/proj-worktrees/x"), root));
    }
}
