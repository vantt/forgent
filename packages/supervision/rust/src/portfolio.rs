//! The portfolio reader: plan frontmatter and phase table only, pure over text (no filesystem, no
//! Work items). The vocabulary comes from `contracts/plan-vocabulary.v1.json`, the one source the
//! plan-contract script and the Node resolver read too.

use std::sync::OnceLock;

use crate::pending::PendingWiden;
use crate::portfolio_verdict::{portfolio_verdict, EvalRefusal};

use fgos_yaml_doc::{parse, CommentLoss, Profile, Refusal, Segment, Value};

/// One backlog item a refusal names and the rule it broke.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusedItem {
    pub item: String,
    pub rule: String,
}

/// Why the backlog index could not be generated: the prose, whether a committed row itself is invalid
/// (a bad field or a duplicate id, as opposed to an unreadable portfolio), and the structured `{item, rule}` pairs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexError {
    pub detail: String,
    pub row_invalid: bool,
    pub items: Vec<RefusedItem>,
}

impl From<String> for IndexError {
    fn from(detail: String) -> Self {
        Self {
            detail,
            row_invalid: false,
            items: Vec::new(),
        }
    }
}

/// What a plan `source` entry is, as the one owner of backlog id shapes classifies it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BacklogRef {
    /// A freshly minted id (`p-<10 base32>`).
    Minted,
    /// A pre-minting id shape that rows still carry; it names an item file when one exists.
    Legacy,
    /// Starts like a backlog id (`p-`) but is neither minted nor legacy.
    Invalid,
    /// Not a backlog reference (a discussion path or any other source).
    NotBacklog,
}

const VOCABULARY_JSON: &str = include_str!("../../contracts/plan-vocabulary.v1.json");

/// The shared plan vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vocabulary {
    pub statuses: Vec<String>,
    /// The statuses a phase row may carry: the plan statuses plus `parked`.
    pub phase_statuses: Vec<String>,
    pub priorities: Vec<String>,
    pub table_columns: Vec<String>,
    pub head_name_max: usize,
    pub head_name_project_prefix: usize,
    pub head_name_hash_chars: usize,
    /// The `lane` values a plan may carry (`fast`).
    pub lanes: Vec<String>,
    /// The smallness rules of a `lane: fast` plan.
    pub fast_lane: FastLane,
}

/// The smallness rules of a `lane: fast` plan (`fastLane` in the vocabulary): the plan check and the widen door read
/// the same data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FastLane {
    pub max_phases: usize,
    pub max_files: usize,
    pub guarded: Vec<String>,
}

/// The vocabulary embedded in this crate.
pub fn vocabulary() -> &'static Vocabulary {
    static VOCABULARY: OnceLock<Vocabulary> = OnceLock::new();
    VOCABULARY.get_or_init(|| {
        let json: serde_json::Value =
            serde_json::from_str(VOCABULARY_JSON).expect("plan-vocabulary.v1.json is valid JSON");
        let list = |key: &str| -> Vec<String> {
            json[key]
                .as_array()
                .expect("plan-vocabulary.v1.json lists are arrays")
                .iter()
                .map(|v| {
                    v.as_str()
                        .expect("vocabulary entries are strings")
                        .to_string()
                })
                .collect()
        };
        let number = |key: &str| -> usize {
            json["headName"][key]
                .as_u64()
                .expect("headName limits are numbers") as usize
        };
        Vocabulary {
            statuses: list("statuses"),
            phase_statuses: list("phaseStatuses"),
            priorities: list("priorities"),
            table_columns: list("tableColumns"),
            head_name_max: number("max"),
            head_name_project_prefix: number("projectPrefix"),
            head_name_hash_chars: number("hashChars"),
            lanes: list("lanes"),
            fast_lane: FastLane {
                max_phases: json["fastLane"]["maxPhases"]
                    .as_u64()
                    .expect("fastLane.maxPhases is a number") as usize,
                max_files: json["fastLane"]["maxFiles"]
                    .as_u64()
                    .expect("fastLane.maxFiles is a number") as usize,
                guarded: json["fastLane"]["guarded"]
                    .as_array()
                    .expect("fastLane.guarded is an array")
                    .iter()
                    .map(|v| v.as_str().expect("guarded globs are strings").to_owned())
                    .collect(),
            },
        }
    })
}

/// Why a plan text was not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlanRefusal {
    #[error("plan-frontmatter-missing: {0}")]
    FrontmatterMissing(String),
    #[error("plan-status-unknown: {0}")]
    StatusUnknown(String),
    #[error("plan-priority-unknown: {0}")]
    PriorityUnknown(String),
    #[error("plan-frontmatter-entry-invalid: {0}")]
    FrontmatterEntryInvalid(String),
    #[error("plan-host-invalid: {0}")]
    HostInvalid(String),
    #[error("phase-table-missing: {0}")]
    TableMissing(String),
    #[error("phase-table-ambiguous: {0}")]
    TableAmbiguous(String),
    #[error("phase-table-empty: {0}")]
    TableEmpty(String),
    #[error("phase-table-column-missing: {0}")]
    ColumnMissing(String),
    #[error("phase-wave-invalid: {0}")]
    WaveInvalid(String),
    #[error("phase-id-duplicate: {0}")]
    IdDuplicate(String),
}

impl PlanRefusal {
    /// The stable refusal code.
    pub fn code(&self) -> &'static str {
        match self {
            PlanRefusal::FrontmatterMissing(_) => "plan-frontmatter-missing",
            PlanRefusal::StatusUnknown(_) => "plan-status-unknown",
            PlanRefusal::PriorityUnknown(_) => "plan-priority-unknown",
            PlanRefusal::FrontmatterEntryInvalid(_) => "plan-frontmatter-entry-invalid",
            PlanRefusal::HostInvalid(_) => "plan-host-invalid",
            PlanRefusal::TableMissing(_) => "phase-table-missing",
            PlanRefusal::TableAmbiguous(_) => "phase-table-ambiguous",
            PlanRefusal::TableEmpty(_) => "phase-table-empty",
            PlanRefusal::ColumnMissing(_) => "phase-table-column-missing",
            PlanRefusal::WaveInvalid(_) => "phase-wave-invalid",
            PlanRefusal::IdDuplicate(_) => "phase-id-duplicate",
        }
    }
}

/// Why widening a plan's footprint was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WidenRefusal {
    #[error("plan-frontmatter-missing: {0}")]
    FrontmatterMissing(String),
    #[error("plan-not-widenable: status is {0}")]
    NotWidenable(String),
    #[error("criterion-not-found: criterion {0} not found under Acceptance criteria")]
    CriterionNotFound(u32),
    #[error("phase-not-found: phase {0}")]
    PhaseNotFound(String),
    #[error("footprint-entry-invalid: {0}")]
    FootprintEntryInvalid(String),
    #[error("plan-reread-failed: {0}")]
    RereadFailed(String),
    #[error("fast-lane-not-small: {0}")]
    FastLaneNotSmall(String),
    #[error("widen-breaks-plan: {0}")]
    BreaksPlan(String),
    #[error("{0}")]
    DocRefusal(Refusal),
}

impl WidenRefusal {
    /// The stable refusal code.
    pub fn code(&self) -> &'static str {
        match self {
            WidenRefusal::FrontmatterMissing(_) => "plan-frontmatter-missing",
            WidenRefusal::NotWidenable(_) => "plan-not-widenable",
            WidenRefusal::CriterionNotFound(_) => "criterion-not-found",
            WidenRefusal::PhaseNotFound(_) => "phase-not-found",
            WidenRefusal::FootprintEntryInvalid(_) => "footprint-entry-invalid",
            WidenRefusal::RereadFailed(_) => "plan-reread-failed",
            WidenRefusal::FastLaneNotSmall(_) => "fast-lane-not-small",
            WidenRefusal::BreaksPlan(_) => "widen-breaks-plan",
            WidenRefusal::DocRefusal(r) => r.rule,
        }
    }
}

/// The outcome of widening a plan text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Widened {
    /// The edited text of `plan.md`, or `None` when neither copy changed.
    pub text: Option<String>,
    /// The paths added to either the frontmatter or the phase cell.
    pub added: Vec<String>,
    /// The paths that were already covered in frontmatter and listed in the phase cell.
    pub unchanged: Vec<String>,
    /// The first line of the acceptance criterion item.
    pub criterion_text: String,
}

/// One row of a plan's phase table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    pub id: String,
    pub title: String,
    pub depends_on: Vec<String>,
    pub footprint: Vec<String>,
    /// An integer from 1.
    pub wave: u32,
    pub status: String,
    /// The phase file named by a link in the title cell, relative to the plan directory.
    pub file: Option<String>,
    /// Why and by whom a `parked` phase is lifted, read from its phase file (see [`attach_parked`]).
    pub parked: Option<Parked>,
}

/// The `Parked: <reason>; lifts: <q-id | plan dir | persona>` line under a phase file's H1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parked {
    pub reason: String,
    pub lifts: String,
}

/// Reads the park line: the first non-blank line after the H1 must be `Parked: <reason>; lifts: <who>`.
pub fn read_parked(phase_text: &str) -> Option<Parked> {
    let mut lines = phase_text.lines();
    lines.find(|l| l.starts_with("# "))?;
    let line = lines.find(|l| !l.trim().is_empty())?;
    let rest = line.trim().strip_prefix("Parked:")?;
    // Same grammar as the plan contract check: `;`, optional spaces, then `lifts:`.
    let (reason, lifts) = rest.rmatch_indices("lifts:").find_map(|(i, _)| {
        let head = rest[..i].trim_end();
        head.strip_suffix(';')
            .map(|r| (r, &rest[i + "lifts:".len()..]))
    })?;
    let (reason, lifts) = (reason.trim(), lifts.trim());
    (!reason.is_empty() && !lifts.is_empty()).then(|| Parked {
        reason: reason.to_string(),
        lifts: lifts.to_string(),
    })
}

/// Fills `parked` on every `parked` phase whose file `read` can return (given the path relative to the
/// plan directory). A phase without a readable park line keeps `None`.
pub fn attach_parked(plan: &mut Plan, read: &dyn Fn(&str) -> Option<String>) {
    for phase in plan.phases.iter_mut().filter(|p| p.status == "parked") {
        phase.parked = phase
            .file
            .as_deref()
            .and_then(read)
            .and_then(|t| read_parked(&t));
    }
}

/// A plan whose phases not `done`/`withdrawn` are all `parked`: nothing to run until a lifter acts.
pub fn all_parked(plan: &Plan) -> bool {
    let mut left = plan
        .phases
        .iter()
        .filter(|p| !is_ended(&p.status))
        .peekable();
    left.peek().is_some() && left.all(|p| p.status == "parked")
}

/// A plan as the supervisor sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub dir: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub created: String,
    pub blocked_by: Vec<String>,
    pub footprint: Vec<String>,
    pub source: Vec<String>,
    /// The Identity role of the lead running the plan (`lead` frontmatter key); `None` when the
    /// plan does not name one.
    pub lead: Option<String>,
    /// The Identity machine id that runs the plan (`host` frontmatter key); `None` when the plan
    /// names no machine.
    pub host: Option<String>,
    /// The plan's `lane` (`fast` for a fast-lane plan); `None` for a normal plan.
    pub lane: Option<String>,
    pub phases: Vec<Phase>,
}

impl Plan {
    /// Whether the plan is a fast-lane plan (`lane: fast`).
    pub fn is_fast(&self) -> bool {
        self.lane.as_deref() == Some("fast")
    }
}

fn is_ended(status: &str) -> bool {
    status == "done" || status == "withdrawn"
}

/// Reads one plan from the text of its `plan.md`. `dir` is the plan's directory name.
pub fn read_plan(dir: &str, text: &str) -> Result<Plan, PlanRefusal> {
    let (front, body) = split_frontmatter(text)
        .ok_or_else(|| PlanRefusal::FrontmatterMissing(format!("{dir}: no frontmatter block")))?;
    let doc = parse(front.as_bytes(), Profile::Tool, dir)
        .map_err(|e| PlanRefusal::FrontmatterMissing(format!("{dir}: {e:?}")))?;
    let Value::Map(entries) = doc.value() else {
        return Err(PlanRefusal::FrontmatterMissing(format!(
            "{dir}: frontmatter is not a mapping"
        )));
    };
    let get = |key: &str| entries.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let scalar = |key: &str| match get(key) {
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Int(i)) => i.to_string(),
        Some(Value::Float(f)) => f.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    };
    let list = |key: &str| -> Result<Vec<String>, PlanRefusal> {
        match get(key) {
            Some(Value::Seq(items)) => items
                .iter()
                .map(|v| match v {
                    Value::Str(s) => Ok(s.clone()),
                    _ => Err(PlanRefusal::FrontmatterEntryInvalid(format!(
                        "{dir}: {key} holds an entry that is not a string"
                    ))),
                })
                .collect(),
            None | Some(Value::Null) => Ok(Vec::new()),
            Some(_) => Err(PlanRefusal::FrontmatterEntryInvalid(format!(
                "{dir}: {key} is not a list"
            ))),
        }
    };
    let host = Some(scalar("host")).filter(|h| !h.is_empty());
    if let Some(h) = &host {
        if !fgos_identity::machine::valid_machine_id(h) {
            return Err(PlanRefusal::HostInvalid(format!(
                "{dir}: host {h:?} is not a machine id"
            )));
        }
    }
    let vocab = vocabulary();
    let status = scalar("status");
    if !vocab.statuses.contains(&status) {
        return Err(PlanRefusal::StatusUnknown(format!("{dir}: {status:?}")));
    }
    let priority = scalar("priority");
    if !vocab.priorities.contains(&priority) {
        return Err(PlanRefusal::PriorityUnknown(format!("{dir}: {priority:?}")));
    }
    let lane = Some(scalar("lane")).filter(|l| !l.is_empty());
    if let Some(l) = &lane {
        if !vocab.lanes.contains(l) {
            return Err(PlanRefusal::FrontmatterEntryInvalid(format!(
                "{dir}: lane {l:?} is not one of {}",
                vocab.lanes.join(", ")
            )));
        }
    }
    let blocked_by = list("blockedBy")?;
    let footprint = list("footprint")?;
    let source = list("source")?;
    // A plan that has not been promoted (or has ended) carries no admission duty, so its table may
    // still be unwritten or dated; a ready or running plan is read strictly.
    let phases = if status == "ready" || status == "running" {
        read_phase_table(dir, body)?
    } else {
        match read_phase_table(dir, body) {
            Err(PlanRefusal::TableMissing(_)) => Vec::new(),
            other => other?,
        }
    };
    Ok(Plan {
        dir: dir.to_string(),
        title: scalar("title"),
        status,
        priority,
        created: scalar("created"),
        blocked_by,
        footprint,
        source,
        lead: Some(scalar("lead")).filter(|l| !l.is_empty()),
        host,
        lane,
        phases,
    })
}

/// A refused plan needs admission judgement only when its frontmatter identifies it as ready.
/// Old, ended and unreadable documents carry no evidence of admission duty.
pub fn refused_ready_plan(text: &str) -> bool {
    let Some((front, _)) = split_frontmatter(text) else {
        return false;
    };
    let Ok(doc) = parse(front.as_bytes(), Profile::Tool, "plan.md") else {
        return false;
    };
    let Value::Map(entries) = doc.value() else {
        return false;
    };
    entries.iter().any(|(key, value)| {
        key == "status" && matches!(value, Value::Str(status) if status == "ready")
    })
}

/// The text between the opening `---` line and the next `---` line, and what follows.
pub fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut lines = text.split_inclusive('\n');
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let start = text.find('\n')? + 1;
    let mut at = start;
    for line in lines {
        if line.trim_end() == "---" {
            return Some((&text[start..at], &text[at + line.len()..]));
        }
        at += line.len();
    }
    None
}

/// The plan's origin month as `yymm`: the directory's four-digit prefix, else the `yymm` of `created`
/// (`YYYY-MM-DD`). `None` when neither names a month.
fn origin_month(plan: &Plan) -> Option<String> {
    let digits = |s: &str| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit());
    if let Some(prefix) = plan.dir.get(..4).filter(|p| digits(p)) {
        return Some(prefix.to_owned());
    }
    let c = plan.created.as_bytes();
    let ok = c.len() >= 7 && c[4] == b'-' && c[..4].iter().chain(&c[5..7]).all(u8::is_ascii_digit);
    ok.then(|| format!("{}{}", &plan.created[2..4], &plan.created[5..7]))
}

/// Orders plans whose origin month is at or after `origin_floor` (`yymm`) before older ones; within each group by
/// priority, a fast-lane plan before every other plan of the same priority, then `created`, then directory name.
/// `None` applies no floor.
pub fn order(plans: &mut [Plan], origin_floor: Option<&str>) {
    let vocab = vocabulary();
    let rank = |p: &Plan| {
        vocab
            .priorities
            .iter()
            .position(|x| *x == p.priority)
            .unwrap_or(usize::MAX)
    };
    let before_floor = |p: &Plan| {
        origin_floor.is_some_and(|floor| origin_month(p).is_none_or(|m| m.as_str() < floor))
    };
    plans.sort_by(|a, b| {
        before_floor(a)
            .cmp(&before_floor(b))
            .then_with(|| rank(a).cmp(&rank(b)))
            .then_with(|| b.is_fast().cmp(&a.is_fast()))
            .then_with(|| a.created.cmp(&b.created))
            .then_with(|| a.dir.cmp(&b.dir))
    });
}

/// The plan as `plan.md` alone states it: parked phases carry no park line. The same view on both sides of a
/// compare means only a real change to `plan.md` differs.
pub fn without_parked(plan: &Plan) -> Plan {
    let mut bare = plan.clone();
    for phase in &mut bare.phases {
        phase.parked = None;
    }
    bare
}

/// The portfolio verdict admission reads: one referee answer over every plan, or the refusal to compute it.
pub type Verdict = Result<serde_json::Value, EvalRefusal>;

/// One verdict over the portfolio, for admission and the read view; the wake computes it once per wake.
/// `unreadable` names the plan directories that could not be read, kept as read-only nodes.
pub fn admission_verdict(plans: &[Plan], unreadable: &[String]) -> Verdict {
    portfolio_verdict(plans, unreadable, None)
}

/// The code of the first blocking finding of `verdict` that holds `plan`. A blocking finding that names no
/// node (a truncated input) holds every plan: it never reads as accept.
fn blocking_code(verdict: &serde_json::Value, plan: &str) -> Option<String> {
    verdict["findings"]
        .as_array()?
        .iter()
        .filter(|f| f["class"] == "blocking")
        .find(|f| {
            f["nodes"]
                .as_array()
                .is_none_or(|nodes| nodes.is_empty() || nodes.iter().any(|n| n == plan))
        })
        .and_then(|f| f["code"].as_str().map(str::to_owned))
}

/// `plan`'s overlaps with the other plans `keep` accepts, from the collision advice of `verdict`: for each
/// colliding peer, `plan`'s own entries that may overlap an entry of the peer, never the other direction, so the
/// answer does not depend on which of the two comes first in the portfolio. A plan the verdict blocks, and a
/// verdict that could not be computed, yield none; overlap never holds admission.
pub fn plan_overlaps(
    verdict: &Verdict,
    plan: &Plan,
    plans: &[Plan],
    keep: &dyn Fn(&Plan) -> bool,
) -> Vec<(String, Vec<String>)> {
    let Ok(answer) = verdict else {
        return Vec::new();
    };
    if blocking_code(answer, &plan.dir).is_some() {
        return Vec::new();
    }
    let item = |p: &Plan| fgos_write_scope::Item {
        id: p.dir.clone(),
        scopes: p.footprint.clone(),
    };
    answer["collisions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|pair| {
            let sides = [pair["a"].as_str()?, pair["b"].as_str()?];
            let other_dir = match sides {
                [a, b] if a == plan.dir => b,
                [a, b] if b == plan.dir => a,
                _ => return None,
            };
            let other = plans.iter().find(|p| p.dir == other_dir && keep(p))?;
            let found = fgos_write_scope::colliding_pairs(&[item(plan), item(other)]);
            let shared = found.pairs.into_iter().next()?.shared;
            Some((other.dir.clone(), shared))
        })
        .collect()
}

/// Plans a supervisor may start now, in input order: status `ready` and no admission hold under `verdict`.
/// Overlaps are advice only.
pub fn admissible<'a>(
    plans: &'a [Plan],
    done_dirs: &[String],
    machine: &str,
    verdict: &Verdict,
) -> Vec<&'a Plan> {
    plans
        .iter()
        .filter(|p| p.status == "ready" && admission_hold(p, done_dirs, machine, verdict).is_none())
        .collect()
}

/// The admission classifier shared by the read view and the wake door. A plan whose `host` names another
/// machine than `machine` (the admitting machine's Identity id) is held `held-other-machine:<host>`; that
/// machine admits it. A blocking finding of the portfolio verdict naming the plan holds it `held-<code>`
/// (`held-cycle`, `held-dangling-edge`, `held-footprint-empty`, `held-footprint-entry-invalid`); a verdict
/// that could not be computed holds every plan `held-verdict-refused:<code>`, never reading as accept. An
/// unmet dependency is a wait, `held-blocked`; footprint overlap never holds.
pub fn admission_hold(
    plan: &Plan,
    done_dirs: &[String],
    machine: &str,
    verdict: &Verdict,
) -> Option<String> {
    if let Some(host) = plan.host.as_deref().filter(|h| *h != machine) {
        return Some(format!("held-other-machine:{host}"));
    }
    match verdict {
        Err(refusal) => return Some(format!("held-verdict-refused:{}", refusal.code)),
        Ok(answer) => {
            if let Some(code) = blocking_code(answer, &plan.dir) {
                return Some(format!("held-{code}"));
            }
        }
    }
    if !plan.blocked_by.iter().all(|b| done_dirs.contains(b)) {
        return Some("held-blocked".to_owned());
    }
    None
}

/// Where a `running` plan is watched from, by its `host`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placement {
    /// `host` is this machine: watched, a dead lead restarted.
    Here,
    /// `host` is another machine: shown, never counted, started or restarted here.
    Elsewhere(String),
    /// No `host`: this machine's only while its lead is live here.
    Unnamed,
}

pub fn placement(plan: &Plan, machine: &str) -> Placement {
    match plan.host.as_deref() {
        Some(h) if h == machine => Placement::Here,
        Some(h) => Placement::Elsewhere(h.to_owned()),
        None => Placement::Unnamed,
    }
}

/// The plans the keeper may decide for. A running plan on another machine is dropped. A running
/// plan with no `host` whose lead is known not live here is kept without its lead, so the keeper
/// raises it for judgement once instead of restarting it.
pub fn keeper_plans(plans: &[Plan], machine: &str, not_live: &dyn Fn(&str) -> bool) -> Vec<Plan> {
    plans
        .iter()
        .filter_map(|p| {
            if p.status != "running" {
                return Some(p.clone());
            }
            match placement(p, machine) {
                Placement::Here => Some(p.clone()),
                Placement::Elsewhere(_) => None,
                Placement::Unnamed => {
                    let mut p = p.clone();
                    if p.lead.as_deref().is_some_and(not_live) {
                        p.lead = None;
                    }
                    Some(p)
                }
            }
        })
        .collect()
}

/// What the work-item record holds of one plan or discussion: its status and the claim fact.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArtifactFacts {
    pub status: Option<String>,
    pub holder: Option<String>,
    pub host: Option<String>,
}

/// The port to the one work-item door: every supervision reader of a plan's or discussion's status and claim, and
/// its claim and status writes, go through the record. The adapter lives in `apps/fgos` over the door's view and
/// its `claim` and `set` verbs; nothing here keeps a second copy of the claim.
pub trait ArtifactRecord {
    /// Every artifact fact of the record, by address (`plan:<dir>`, `discussion:<id>`).
    fn artifacts(&self) -> Result<std::collections::BTreeMap<String, ArtifactFacts>, String>;
    /// The status of a backlog row (an item of the record); `None` for an unknown row.
    fn item_status(&self, id: &str) -> Result<Option<String>, String>;
    /// `claim <address> --holder <holder> [--claim-base <base>]`. `Err` carries the door's refusal text
    /// (`held-other-machine:<host>`, `held-claimed:<role>`, ...); a refusal records no fact.
    fn claim(&self, address: &str, holder: &str, base: Option<&str>) -> Result<(), String>;
    /// `set <address> --status <status>`.
    fn set_status(&self, address: &str, status: &str) -> Result<(), String>;
}

/// A plan read from its file, with status, lead and host taken from the record. The body (footprint, phases,
/// `blockedBy`) stays the file's. The record is the one authority for readiness: a plan it does not hold, or
/// holds without a status, is never `ready`, whatever its file says.
pub fn plan_on_record(
    mut plan: Plan,
    artifacts: &std::collections::BTreeMap<String, ArtifactFacts>,
) -> Plan {
    let facts = artifacts.get(&format!("plan:{}", plan.dir));
    match facts.and_then(|f| f.status.as_ref()) {
        Some(status) => plan.status = status.clone(),
        None if plan.status == "ready" => plan.status = "draft".to_owned(),
        None => {}
    }
    if let Some(facts) = facts.filter(|f| f.holder.is_some()) {
        plan.lead = facts.holder.clone();
        plan.host = facts.host.clone();
    }
    plan
}

/// What a planner start finds in a settled discussion's frontmatter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlannerClaim {
    /// No machine holds the discussion: write `planner` and `host`.
    Claim,
    /// This machine and this planner name already hold it (a restart or a rotation successor): commit nothing.
    Ours,
    /// Refused, by code: `held-other-machine:<host>` or `held-claimed:<planner>`.
    Refused(String),
}

/// One artifact a planner may start on: the status it must be in, a heading it must carry, and the refusal codes.
/// The single declaration of a planner's source; no other code checks a planner input's readiness.
pub struct PlannerInput {
    pub kind: &'static str,
    pub ready_status: &'static str,
    pub needs_heading: Option<&'static str>,
    pub not_ready: &'static str,
    pub frontmatter_missing: &'static str,
    /// Name used in parse diagnostics.
    pub file: &'static str,
}

pub const DISCUSSION_INPUT: PlannerInput = PlannerInput {
    kind: "discussion",
    ready_status: "settled",
    needs_heading: None,
    not_ready: "discussion-not-settled",
    frontmatter_missing: "discussion-frontmatter-missing",
    file: "DISCUSSION.md",
};

pub const ROW_INPUT: PlannerInput = PlannerInput {
    kind: "backlog",
    ready_status: "proposed",
    needs_heading: Some("Done when"),
    not_ready: "row-not-ready",
    frontmatter_missing: "row-frontmatter-missing",
    file: "backlog row",
};

pub const PLANNER_INPUTS: [PlannerInput; 2] = [DISCUSSION_INPUT, ROW_INPUT];

fn item_frontmatter(text: &str, input: &PlannerInput) -> Result<Vec<(String, Value)>, String> {
    let (front, _) = split_frontmatter(text).ok_or(input.frontmatter_missing)?;
    let doc = parse(front.as_bytes(), Profile::Tool, input.file).map_err(|e| e.to_string())?;
    match doc.value() {
        Value::Map(entries) => Ok(entries.clone()),
        _ => Err(input.frontmatter_missing.to_owned()),
    }
}

fn scalar_of(entries: &[(String, Value)], key: &str) -> Option<String> {
    entries.iter().find_map(|(k, v)| match v {
        Value::Str(s) if k == key && !s.is_empty() => Some(s.clone()),
        _ => None,
    })
}

/// Decides a planner start from the discussion text. `machine` is this machine's Identity id and `planner` the
/// head name. A discussion with no `host` is claimable; one whose `host` is this machine is ours only for the same
/// planner name (a gone planner's claim is raised, never taken over); another machine's claim is refused.
pub fn planner_claim(
    text: &str,
    planner: &str,
    machine: &str,
    input: &PlannerInput,
) -> PlannerClaim {
    let entries = match item_frontmatter(text, input) {
        Ok(entries) => entries,
        Err(code) => return PlannerClaim::Refused(code),
    };
    match scalar_of(&entries, "host") {
        None => PlannerClaim::Claim,
        Some(host) if host != machine => {
            PlannerClaim::Refused(format!("held-other-machine:{host}"))
        }
        Some(_) => match scalar_of(&entries, "planner") {
            Some(held) if held == planner => PlannerClaim::Ours,
            Some(held) => PlannerClaim::Refused(format!("held-claimed:{held}")),
            None => PlannerClaim::Claim,
        },
    }
}

/// True when the body carries an ATX heading (1 to 6 `#`, a space, then `text`, trailing whitespace ignored)
/// outside fenced code blocks (opened by three backticks or three tildes).
pub fn body_has_heading(body: &str, text: &str) -> bool {
    let mut fence: Option<&str> = None;
    for line in body.lines() {
        let t = line.trim_start();
        let marker = if t.starts_with("```") {
            Some("```")
        } else if t.starts_with("~~~") {
            Some("~~~")
        } else {
            None
        };
        if let Some(m) = marker {
            match fence {
                None => fence = Some(m),
                Some(open) if open == m => fence = None,
                _ => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let hashes = line.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes)
            && line[hashes..].strip_prefix(' ').map(str::trim_end) == Some(text)
        {
            return true;
        }
    }
    false
}

/// Takes the planner claim of `address` through the record: `discussion:<id>` for a settled discussion, and
/// `discussion:<row id>` for a backlog row (the door cites an item by the claimed artifact's own id). The item must
/// be in the input's ready status unless a claim already names it: this machine and planner name hold it (`Ours`);
/// another machine or planner is refused with the door's text. The claim ref is taken before any fact is recorded,
/// so a refusal leaves nothing behind.
pub fn claim_planner_on_record(
    record: &dyn ArtifactRecord,
    address: &str,
    planner: &str,
    machine: &str,
    input: &PlannerInput,
) -> Result<PlannerClaim, String> {
    let artifacts = record.artifacts()?;
    let facts = artifacts.get(address).cloned().unwrap_or_default();
    if let Some(host) = &facts.host {
        let held = facts.holder.clone().unwrap_or_default();
        return Ok(if host != machine {
            PlannerClaim::Refused(format!("held-other-machine:{host}"))
        } else if held == planner {
            PlannerClaim::Ours
        } else {
            PlannerClaim::Refused(format!("held-claimed:{held}"))
        });
    }
    let status = if input.kind == "discussion" {
        facts.status
    } else {
        record.item_status(address.strip_prefix("discussion:").unwrap_or(address))?
    };
    if status.as_deref() != Some(input.ready_status) {
        return Err(input.not_ready.to_owned());
    }
    match record.claim(address, planner, None) {
        Ok(()) => Ok(PlannerClaim::Claim),
        Err(text) if text.starts_with("held-") => Ok(PlannerClaim::Refused(text)),
        Err(other) => Err(other),
    }
}

/// Widens a plan's footprint by one or more paths for a numbered acceptance criterion.
/// Edits both the frontmatter footprint (through the YAML document door) and the phase
/// row's footprint cell, keeping every other byte of `plan.md`.
pub fn widened_text<S: AsRef<str>>(
    text: &str,
    phase_id: &str,
    paths: &[S],
    criterion: u32,
) -> Result<Widened, WidenRefusal> {
    widen_text(text, phase_id, paths, criterion, true)
}

/// The edit of [`widened_text`]. With `recheck` false the widen is one already recorded: it passed the plan
/// status, criterion and phase status checks when it was recorded, so only a phase row that no longer exists
/// refuses it.
fn widen_text<S: AsRef<str>>(
    text: &str,
    phase_id: &str,
    paths: &[S],
    criterion: u32,
    recheck: bool,
) -> Result<Widened, WidenRefusal> {
    let (front, body) = split_frontmatter(text)
        .ok_or_else(|| WidenRefusal::FrontmatterMissing("no frontmatter block".to_owned()))?;
    let mut doc = parse(front.as_bytes(), Profile::Tool, "plan.md")
        .map_err(|e| WidenRefusal::FrontmatterMissing(format!("{e:?}")))?;
    let Value::Map(entries) = doc.value() else {
        return Err(WidenRefusal::FrontmatterMissing(
            "frontmatter is not a mapping".to_owned(),
        ));
    };
    let get = |key: &str| entries.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let status = match get("status") {
        Some(Value::Str(s)) => s.as_str(),
        _ => "",
    };
    if recheck && status != "ready" && status != "running" {
        return Err(WidenRefusal::NotWidenable(status.to_owned()));
    }

    let criterion_text = if recheck {
        find_acceptance_criterion(body, criterion)?
    } else {
        String::new()
    };

    let phases = read_phase_table("plan.md", body)
        .map_err(|e| WidenRefusal::RereadFailed(format!("{phase_id}: {e}")))?;
    let phase = phases
        .iter()
        .find(|p| p.id == phase_id)
        .ok_or_else(|| WidenRefusal::PhaseNotFound(phase_id.to_owned()))?;
    if recheck && (phase.status == "done" || phase.status == "withdrawn") {
        return Err(WidenRefusal::PhaseNotFound(format!(
            "{phase_id} is {}",
            phase.status
        )));
    }

    let mut canon_paths: Vec<String> = Vec::new();
    for p_ref in paths {
        let p = p_ref.as_ref();
        if p.starts_with('-') || p.is_empty() {
            return Err(WidenRefusal::FootprintEntryInvalid(p.to_owned()));
        }
        let canon = fgos_write_scope::canonicalize(p)
            .map_err(|e| WidenRefusal::FootprintEntryInvalid(format!("{p}: {e}")))?;
        if canon.starts_with('-') || canon.is_empty() {
            return Err(WidenRefusal::FootprintEntryInvalid(canon));
        }
        canon_paths.push(canon);
    }

    let current_footprint: Vec<String> = match get("footprint") {
        Some(Value::Seq(items)) => items
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };

    let mut updated_footprint = current_footprint.clone();
    let mut frontmatter_added: Vec<String> = Vec::new();
    for canon in &canon_paths {
        let covered = fgos_write_scope::matches(canon.as_bytes(), &updated_footprint)
            .map_err(|e| WidenRefusal::FootprintEntryInvalid(e.to_string()))?;
        if !covered {
            updated_footprint.push(canon.clone());
            frontmatter_added.push(canon.clone());
        }
    }

    let mut canon_phase_footprint: Vec<String> = Vec::new();
    for existing in &phase.footprint {
        let canon = fgos_write_scope::canonicalize(existing)
            .map_err(|e| WidenRefusal::FootprintEntryInvalid(format!("{existing}: {e}")))?;
        canon_phase_footprint.push(canon);
    }

    let mut phase_added: Vec<String> = Vec::new();
    for canon in &canon_paths {
        if !canon_phase_footprint
            .iter()
            .any(|existing| existing == canon)
            && !phase_added.contains(canon)
        {
            phase_added.push(canon.clone());
        }
    }

    let mut added: Vec<String> = Vec::new();
    let mut unchanged: Vec<String> = Vec::new();
    for canon in &canon_paths {
        if frontmatter_added.contains(canon) || phase_added.contains(canon) {
            if !added.contains(canon) {
                added.push(canon.clone());
            }
        } else if !unchanged.contains(canon) {
            unchanged.push(canon.clone());
        }
    }

    let frontmatter_changed = !frontmatter_added.is_empty();
    let phase_cell_changed = !phase_added.is_empty();

    if !frontmatter_changed && !phase_cell_changed {
        return Ok(Widened {
            text: None,
            added,
            unchanged,
            criterion_text,
        });
    }

    if frontmatter_changed {
        let seq = Value::Seq(
            updated_footprint
                .iter()
                .map(|s| Value::Str(s.clone()))
                .collect(),
        );
        doc.set(
            &[Segment::Key("footprint".to_owned())],
            seq,
            CommentLoss::Refuse,
        )
        .map_err(WidenRefusal::DocRefusal)?;
    }

    let (new_body, _) = if phase_cell_changed {
        update_phase_cell(body, phase_id, &phase_added)?
    } else {
        (body.to_string(), false)
    };

    let new_front_text = if frontmatter_changed {
        String::from_utf8(doc.to_bytes()).map_err(|e| WidenRefusal::RereadFailed(e.to_string()))?
    } else {
        front.to_string()
    };

    let start = text
        .find('\n')
        .ok_or_else(|| WidenRefusal::FrontmatterMissing("no newline".to_owned()))?
        + 1;
    let closing_line_len = text[start + front.len()..]
        .find('\n')
        .map(|idx| idx + 1)
        .unwrap_or(3);
    let closing = &text[start + front.len()..start + front.len() + closing_line_len];
    let full_text = format!(
        "{}{}{}{}",
        &text[..start],
        new_front_text,
        closing,
        new_body
    );

    read_phase_table("plan.md", &new_body)
        .map_err(|e| WidenRefusal::RereadFailed(format!("{phase_id}: {e}")))?;
    read_plan("plan.md", &full_text)
        .map_err(|e| WidenRefusal::RereadFailed(format!("{phase_id}: {e}")))?;

    Ok(Widened {
        text: Some(full_text),
        added,
        unchanged,
        criterion_text,
    })
}

/// What the project root holds at a repo-relative code path, read by the caller so `portfolio` stays pure over
/// text (no filesystem).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    File,
    Dir,
    Missing,
}

/// The first smallness rule of `fastLane` (vocabulary) a `lane: fast` plan breaks, worded for
/// `fast-lane-not-small: <rule>`; `None` for a plan without `lane: fast` or one that is small. Code paths are the
/// footprint entries outside the plan's own `plans/<dir>/` and outside `generated` (`verify.regenerate.files`); a
/// formatter glob there (`<dir>/**/*.rs`) rewrites hand-written sources, so it exempts none. A code path must name
/// a concrete file (never a glob, an existing directory, or a missing path whose last segment has no dot). The plan
/// check (`scripts/plan-contract-check.mjs`) applies the same rules to the plan file.
pub fn fast_lane_not_small(
    plan: &Plan,
    generated: &[String],
    path_kind: &dyn Fn(&str) -> PathKind,
) -> Option<String> {
    if !plan.is_fast() {
        return None;
    }
    let rules = &vocabulary().fast_lane;
    if plan.phases.len() > rules.max_phases {
        return Some(format!(
            "{} phases (maxPhases is {})",
            plan.phases.len(),
            rules.max_phases
        ));
    }
    let own = format!("plans/{}", plan.dir);
    let generated: Vec<String> = generated
        .iter()
        .filter(|g| !g.ends_with("/**/*.rs"))
        .cloned()
        .collect();
    let matches = |path: &str, scope: &[String]| {
        fgos_write_scope::matches(path.as_bytes(), scope).unwrap_or(false)
    };
    let matches_guarded = |path: &str, scope: &[String]| {
        fgos_write_scope::matches_including_store(path.as_bytes(), scope).unwrap_or(false)
    };
    let mut code = 0;
    for raw in &plan.footprint {
        let entry = match fgos_write_scope::canonicalize(raw) {
            Ok(entry) => entry,
            Err(why) => return Some(format!("{raw} is not a valid footprint entry: {why}")),
        };
        if entry == own || entry.starts_with(&format!("{own}/")) {
            continue;
        }
        if entry == "plans" || entry.starts_with("plans/") {
            return Some(format!("{raw} is a plans/ path outside {own}/"));
        }
        let glob = entry.contains('*');
        if generated.iter().any(|g| g == &entry) || (!glob && matches(&entry, &generated)) {
            continue;
        }
        if glob {
            return Some(format!("{raw} is a glob code path"));
        }
        if matches_guarded(&entry, &rules.guarded) {
            return Some(format!("{raw} matches a guarded path"));
        }
        if raw.trim().ends_with('/') {
            return Some(format!(
                "{raw} is a directory (code paths must name concrete files)"
            ));
        }
        match path_kind(&entry) {
            PathKind::Dir => {
                return Some(format!(
                    "{raw} is a directory (code paths must name concrete files)"
                ));
            }
            PathKind::File => {}
            PathKind::Missing => {
                let last = entry.rsplit('/').next().unwrap_or(&entry);
                if last == "." || last == ".." || !last.contains('.') {
                    return Some(format!(
                        "{raw} has no extension and does not exist (code paths must name concrete files)"
                    ));
                }
            }
        }
        code += 1;
    }
    (code > rules.max_files).then(|| format!("{code} code paths (maxFiles is {})", rules.max_files))
}

/// A plan's effective footprint: the `plan.md` footprint plus the paths of its pending widens that the footprint
/// does not already cover. This is the one place the two are joined; admission overlap, the plans view, the
/// footprint a lead's land and run are held to, and the footprint the phase's land writes back all read it.
pub fn effective_footprint(plan_footprint: &[String], pending: &[PendingWiden]) -> Vec<String> {
    let mut footprint = plan_footprint.to_vec();
    for path in pending.iter().flat_map(|w| &w.paths) {
        let canon = fgos_write_scope::canonicalize(path).unwrap_or_else(|_| path.clone());
        let covered = fgos_write_scope::matches(canon.as_bytes(), &footprint).unwrap_or(false);
        if !covered {
            footprint.push(canon);
        }
    }
    footprint
}

/// The outcome of applying pending widens to a plan text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingApplied {
    /// The plan text with every applicable widen written into the frontmatter and the phase row.
    pub text: String,
    /// The widens whose paths are now in `text` (they are settled once the text is published).
    pub applied: Vec<PendingWiden>,
    /// The widens `text` cannot take any more (the phase row is gone, the text is unreadable): each with the
    /// refusal code. They are settled with the rest, because they can never apply.
    pub dropped: Vec<(PendingWiden, &'static str)>,
}

/// Writes the pending widens of one plan into its text, oldest first, through the same edit a direct widen makes.
/// A recorded widen is applied without re-checking the plan or phase status, so it survives the land that marks
/// its phase done; only a widen whose phase row is gone is dropped.
pub fn text_with_pending(text: &str, pending: &[PendingWiden]) -> PendingApplied {
    let mut current = text.to_owned();
    let mut applied = Vec::new();
    let mut dropped = Vec::new();
    for widen in pending {
        match widen_text(&current, &widen.phase, &widen.paths, widen.criterion, false) {
            Ok(widened) => {
                if let Some(next) = widened.text {
                    current = next;
                }
                applied.push(widen.clone());
            }
            Err(why) => dropped.push((widen.clone(), why.code())),
        }
    }
    PendingApplied {
        text: current,
        applied,
        dropped,
    }
}

fn find_acceptance_criterion(body: &str, criterion: u32) -> Result<String, WidenRefusal> {
    let mut in_criteria = false;
    let mut criteria_heading_level = 0;
    let mut found_item = false;
    let marker_dot = format!("{criterion}.");
    let marker_paren = format!("{criterion})");

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|c| *c == '#').count();
            let heading_text = trimmed[level..].trim().to_lowercase();
            if heading_text.starts_with("acceptance criteria") {
                in_criteria = true;
                criteria_heading_level = level;
                continue;
            } else if in_criteria && level <= criteria_heading_level {
                break;
            }
        }
        if in_criteria {
            if found_item {
                let content = trimmed;
                if !content.is_empty() && !content.starts_with('#') {
                    return Ok(content.to_string());
                }
            } else {
                let item_line = line.trim_start();
                if let Some(rest) = item_line
                    .strip_prefix(&marker_dot)
                    .or_else(|| item_line.strip_prefix(&marker_paren))
                {
                    let first_line = rest.trim();
                    if !first_line.is_empty() {
                        return Ok(first_line.to_string());
                    }
                    found_item = true;
                }
            }
        }
    }
    Err(WidenRefusal::CriterionNotFound(criterion))
}

fn update_phase_cell(
    body: &str,
    phase_id: &str,
    to_add: &[String],
) -> Result<(String, bool), WidenRefusal> {
    if to_add.is_empty() {
        return Ok((body.to_string(), false));
    }
    let raw_lines: Vec<&str> = body.split_inclusive('\n').collect();

    let mut tables: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < raw_lines.len() {
        if !raw_lines[i].trim_start().starts_with('|') {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < raw_lines.len() && raw_lines[j].trim_start().starts_with('|') {
            j += 1;
        }
        if header_of(raw_lines[i]).iter().any(|h| h == "footprint") {
            tables.push((i, j));
        }
        i = j;
    }
    let (i, j) = match tables.as_slice() {
        [one] => *one,
        _ => {
            return Err(WidenRefusal::RereadFailed(format!(
                "{phase_id}: table missing or ambiguous"
            )))
        }
    };
    let header = header_of(raw_lines[i]);
    let footprint_col = header
        .iter()
        .position(|h| h == "footprint")
        .ok_or_else(|| WidenRefusal::RereadFailed("column footprint missing".to_owned()))?;
    let id_col = header
        .iter()
        .position(|h| h == "id")
        .ok_or_else(|| WidenRefusal::RereadFailed("column id missing".to_owned()))?;

    let mut target_row_idx = None;
    for (row_idx, raw_line) in raw_lines.iter().enumerate().take(j).skip(i + 2) {
        let row_cells = cells(raw_line);
        if let Some(id_cell) = row_cells.get(id_col) {
            if plain(id_cell) == phase_id {
                target_row_idx = Some(row_idx);
                break;
            }
        }
    }

    let Some(row_idx) = target_row_idx else {
        return Err(WidenRefusal::PhaseNotFound(phase_id.to_owned()));
    };

    let line = raw_lines[row_idx];
    let mut pipes = Vec::new();
    let mut chars = line.char_indices().peekable();
    while let Some((idx, c)) = chars.next() {
        if c == '\\'
            && chars
                .peek()
                .map(|(_, next_c)| *next_c == '|')
                .unwrap_or(false)
        {
            chars.next();
        } else if c == '|' {
            pipes.push(idx);
        }
    }

    if pipes.len() <= footprint_col + 1 {
        return Err(WidenRefusal::RereadFailed(format!(
            "{phase_id}: invalid table row formatting"
        )));
    }

    let cell_start = pipes[footprint_col] + 1;
    let cell_end = pipes[footprint_col + 1];
    let cell_raw = &line[cell_start..cell_end];
    let cell_trimmed = cell_raw.trim();

    let backticked_add: Vec<String> = to_add.iter().map(|p| format!("`{p}`")).collect();
    let add_str = backticked_add.join(", ");

    let new_cell = if cell_trimmed.is_empty()
        || cell_trimmed == "-"
        || cell_trimmed == "—"
        || cell_trimmed.eq_ignore_ascii_case("none")
        || cell_trimmed.eq_ignore_ascii_case("n/a")
    {
        format!(" {add_str} ")
    } else {
        let trimmed_end = cell_raw.trim_end();
        format!("{trimmed_end}, {add_str} ")
    };

    let new_line = format!("{}{}{}", &line[..cell_start], new_cell, &line[cell_end..]);
    let mut result = String::new();
    for (idx, l) in raw_lines.iter().enumerate() {
        if idx == row_idx {
            result.push_str(&new_line);
        } else {
            result.push_str(l);
        }
    }
    Ok((result, true))
}

fn cut(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((at, _)) => &text[..at],
        None => text,
    }
}

/// A short stable tag of `text`: the low `chars` hex digits of its FNV-1a 32-bit hash. The Node resolver
/// (`head-plan.mjs`) computes the same tag, so a name resolves back to the plan that wrote it.
pub fn name_tag(text: &str, chars: usize) -> String {
    let hash = text.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    let hex = format!("{hash:08x}");
    hex[hex.len() - chars.min(hex.len())..].to_string()
}

/// The head name of a lead or planner: the project handle cut to the prefix limit (trailing `-`
/// trimmed), `-`, and the plan or discussion directory. A directory that fits the name limit is
/// kept whole; a longer one is cut short enough to leave room for `-` and its tag, so two
/// directories that share their first characters still get different names.
pub fn head_name(project_handle: &str, dir: &str) -> String {
    let vocab = vocabulary();
    let prefix = cut(project_handle, vocab.head_name_project_prefix).trim_end_matches('-');
    let room = vocab
        .head_name_max
        .saturating_sub(prefix.chars().count() + 1);
    if dir.chars().count() <= room {
        return format!("{prefix}-{dir}");
    }
    let tag = name_tag(dir, vocab.head_name_hash_chars);
    let keep = room.saturating_sub(tag.chars().count() + 1);
    format!("{prefix}-{}-{tag}", cut(dir, keep).trim_end_matches('-'))
}

/// The name of the project's supervisor head: the project handle cut to the name limit.
pub fn supervisor_name(project_handle: &str) -> String {
    cut(project_handle, vocabulary().head_name_max).to_string()
}

/// Pairs of plan directories, neither `done` nor `withdrawn`, whose head names are equal or one a
/// prefix of the other, so a name could not be resolved back to one plan.
pub fn collisions(plans: &[Plan], project_handle: &str) -> Vec<(String, String)> {
    let live: Vec<(&Plan, String)> = plans
        .iter()
        .filter(|p| !is_ended(&p.status))
        .map(|p| (p, head_name(project_handle, &p.dir)))
        .collect();
    let mut found = Vec::new();
    for (i, (a, na)) in live.iter().enumerate() {
        for (b, nb) in &live[i + 1..] {
            if na.starts_with(nb.as_str()) || nb.starts_with(na.as_str()) {
                found.push((a.dir.clone(), b.dir.clone()));
            }
        }
    }
    found
}

// ---- phase table -------------------------------------------------------------------------------

fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            cell.push('\\');
            cell.push('|');
            chars.next();
        } else if c == '|' {
            out.push(cell.trim().to_string());
            cell.clear();
        } else {
            cell.push(c);
        }
    }
    out.push(cell.trim().to_string());
    out
}

/// One footprint entry with only whole-entry markdown unwrapped: backticks around the whole entry,
/// or a link whose text is the whole entry. Characters inside a code span are never touched.
fn unwrap_entry(entry: &str) -> String {
    let mut s = entry.trim();
    loop {
        if s.len() >= 2
            && s.starts_with('`')
            && s.ends_with('`')
            && !s[1..s.len() - 1].contains('`')
        {
            return s[1..s.len() - 1].trim().to_string();
        }
        let link = s.strip_prefix('[').and_then(|r| {
            let close = r.find("](")?;
            let url = r[close + 2..].strip_suffix(')')?;
            (!r[..close].contains('[') && !url.contains(')')).then(|| &r[..close])
        });
        match link {
            Some(text) => s = text.trim(),
            None => return s.to_string(),
        }
    }
}

/// The target of the first markdown link in a cell.
fn link_target(cell: &str) -> Option<String> {
    let after = &cell[cell.find("](")? + 2..];
    let target = after[..after.find(')')?].trim();
    (!target.is_empty()).then(|| target.to_string())
}

/// A cell without markdown links (`[text](url)` becomes `text`) and backticks; every `*` stays.
fn keep_stars(cell: &str) -> String {
    let mut out = String::new();
    let mut rest = cell;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        match after.find("](").and_then(|close| {
            after[close + 2..]
                .find(')')
                .map(|end| (close, close + 2 + end))
        }) {
            Some((close, end)) if !after[..close].contains('[') => {
                out.push_str(&rest[..open]);
                out.push_str(&after[..close]);
                rest = &after[end + 1..];
            }
            _ => {
                out.push_str(&rest[..=open]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.retain(|c| c != '`');
    out.trim().to_string()
}

/// A cell without markdown links, backticks and asterisks.
fn plain(cell: &str) -> String {
    let mut out = keep_stars(cell);
    out.retain(|c| c != '*');
    out.trim().to_string()
}

fn id_list(cell: &str) -> Vec<String> {
    plain(cell)
        .split([',', ';'])
        .map(|s| s.trim().to_string())
        .filter(|s| {
            !s.is_empty() && !matches!(s.to_lowercase().as_str(), "-" | "none" | "—" | "n/a")
        })
        .collect()
}

fn path_list(cell: &str) -> Vec<String> {
    cell.replace("<br>", ",")
        .replace("<br/>", ",")
        .replace("<br />", ",")
        .split(',')
        .map(unwrap_entry)
        .filter(|s| !s.is_empty())
        .collect()
}

/// The rows of the one markdown table whose header names a footprint column; anything but exactly
/// one such table, with every column and a sound row, is refused by name.
fn read_phase_table(dir: &str, body: &str) -> Result<Vec<Phase>, PlanRefusal> {
    let lines: Vec<&str> = body.lines().collect();
    let mut tables: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !lines[i].trim_start().starts_with('|') {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && lines[j].trim_start().starts_with('|') {
            j += 1;
        }
        if header_of(lines[i]).iter().any(|h| h == "footprint") {
            tables.push((i, j));
        }
        i = j;
    }
    let (i, j) = match tables.as_slice() {
        [] => {
            return Err(PlanRefusal::TableMissing(format!(
                "{dir}: no table has a footprint column"
            )))
        }
        [one] => *one,
        more => {
            return Err(PlanRefusal::TableAmbiguous(format!(
                "{dir}: {} tables have a footprint column",
                more.len()
            )))
        }
    };
    let header = header_of(lines[i]);
    if let Some(name) = vocabulary()
        .table_columns
        .iter()
        .find(|c| !header.contains(c))
    {
        return Err(PlanRefusal::ColumnMissing(format!("{dir}: column {name}")));
    }
    let rows: Vec<Vec<String>> = lines[i + 1..j].iter().skip(1).map(|l| cells(l)).collect();
    if rows.is_empty() {
        return Err(PlanRefusal::TableEmpty(format!(
            "{dir}: the table has no rows"
        )));
    }
    let at = |name: &str| header.iter().position(|h| h == name);
    let cell = |row: &[String], name: &str| {
        at(name)
            .and_then(|n| row.get(n))
            .cloned()
            .unwrap_or_default()
    };
    let mut phases: Vec<Phase> = Vec::new();
    for row in &rows {
        let id = plain(&cell(row, "id"));
        if phases.iter().any(|p| p.id == id) {
            return Err(PlanRefusal::IdDuplicate(format!("{dir}: phase {id:?}")));
        }
        let wave_text = plain(&cell(row, "wave"));
        let wave = match wave_text.parse::<u32>() {
            Ok(w) if w >= 1 => w,
            _ => {
                return Err(PlanRefusal::WaveInvalid(format!(
                    "{dir}: phase {id:?} wave {wave_text:?}"
                )))
            }
        };
        phases.push(Phase {
            id,
            title: plain(&cell(row, "title")),
            depends_on: id_list(&cell(row, "dependson")),
            footprint: path_list(&cell(row, "footprint")),
            wave,
            status: plain(&cell(row, "status")).to_lowercase(),
            file: link_target(&cell(row, "title")),
            parked: None,
        });
    }
    Ok(phases)
}

fn header_of(line: &str) -> Vec<String> {
    cells(line)
        .iter()
        .map(|h| {
            h.to_lowercase()
                .chars()
                .filter(|c| c.is_ascii_lowercase())
                .collect()
        })
        .collect()
}
