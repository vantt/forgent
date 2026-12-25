//! The fast lane: a small backlog row rendered as a one-phase `lane: fast` plan record (spec section 1.2). Pure over
//! the row and the facts the caller read; the verb `fgos supervisor fast-lane` in the host wiring reads the row, the
//! portfolio and the authority model, then lands what [`render`] answers and admits it through the wake door's
//! admission decision ([`crate::wake::ready_plan_hold`]). The plan always lands `ready`; what follows the land (origin
//! check, claim, lead start) is [`finish`], over the ports of [`PostLand`]. The golden fixture of the text is
//! `test/scripts/fixtures/fast-lane-plan/`, the same file the plan check proves.

use crate::portfolio::{vocabulary, Plan};

/// The backlog row the fast lane takes, as the work-item door shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub status: String,
    /// The row's `area` label, printed into the plan; `None` when it names none.
    pub area: Option<String>,
    /// The row's Why: the plan's Outcome.
    pub why: String,
    /// The row's Done when: the plan's first acceptance criterion.
    pub done_when: String,
}

/// The facts the caller read for the plan record: its directory (from the convention door), the day it is created
/// (`YYYY-MM-DD`), the trunk tip it starts from, and this machine's Identity id. The record always says `ready`:
/// `running` and `lead` come from the claim, never from the landed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub dir: String,
    pub created: String,
    pub base: String,
    pub host: String,
}

/// The plan record to land: `plans/<dir>/plan.md` and its one phase file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    pub dir: String,
    pub plan_md: String,
    pub phase_file: String,
    pub phase_md: String,
}

impl Rendered {
    /// The repository paths of the record, the plan file first.
    pub fn paths(&self) -> [String; 2] {
        [
            format!("plans/{}/plan.md", self.dir),
            format!("plans/{}/{}", self.dir, self.phase_file),
        ]
    }
}

/// The name of the one phase file.
pub const PHASE_FILE: &str = "phase-01-fast-lane.md";

/// Why a row is not taken by the fast lane.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FastLaneRefusal {
    #[error("row-not-open: {0}")]
    RowNotOpen(String),
    #[error("row-already-planned: {0}")]
    RowAlreadyPlanned(String),
    #[error("row-area-missing: {0}")]
    RowAreaMissing(String),
    #[error("row-area-unknown: {0}")]
    RowAreaUnknown(String),
    #[error("row-needs-live-proof: {0}")]
    RowNeedsLiveProof(String),
}

impl FastLaneRefusal {
    /// The stable refusal code.
    pub fn code(&self) -> &'static str {
        match self {
            FastLaneRefusal::RowNotOpen(_) => "row-not-open",
            FastLaneRefusal::RowAlreadyPlanned(_) => "row-already-planned",
            FastLaneRefusal::RowAreaMissing(_) => "row-area-missing",
            FastLaneRefusal::RowAreaUnknown(_) => "row-area-unknown",
            FastLaneRefusal::RowNeedsLiveProof(_) => "row-needs-live-proof",
        }
    }
}

/// Whether the fast lane may take `row`: it is `open`, no plan that is not `withdrawn` cites it in `source`, and it
/// names an `area`. The area is a free label the plan text prints (`unplaced` included); only a blank one is refused,
/// so the plan never prints an empty area.
pub fn check(row: &Row, plans: &[Plan]) -> Result<(), FastLaneRefusal> {
    if row.status != "open" {
        return Err(FastLaneRefusal::RowNotOpen(format!(
            "{} is {}",
            row.id, row.status
        )));
    }
    if let Some(plan) = plans
        .iter()
        .find(|p| p.status != "withdrawn" && p.source.iter().any(|s| s == &row.id))
    {
        return Err(FastLaneRefusal::RowAlreadyPlanned(format!(
            "{} is in the source of plan {} ({})",
            row.id, plan.dir, plan.status
        )));
    }
    match &row.area {
        Some(area) if !area.trim().is_empty() => Ok(()),
        _ => Err(FastLaneRefusal::RowAreaMissing(format!(
            "{}: the row names no area",
            row.id
        ))),
    }
}

/// The component authority model as the door reads it: whether a label is one of its rows (a component, a contract
/// or a door slug, the set the plan check's authority-map rule accepts) and the rows nearest to a label.
pub trait AreaModel {
    fn knows(&self, area: &str) -> bool;
    fn nearest(&self, area: &str) -> Vec<String>;
}

/// Refuses `row-area-unknown` when the row's area is not a row of `model`, before any plan is written: the rendered
/// plan prints the area as its authority map, and the plan check holds a plan whose map names a non-row. `None` is a
/// project or release with no readable model: nothing to judge, the plan check stays the judge.
pub fn check_area(row: &Row, model: Option<&dyn AreaModel>) -> Result<(), FastLaneRefusal> {
    let (Some(model), Some(area)) = (model, row.area.as_deref()) else {
        return Ok(());
    };
    let area = area.trim();
    if model.knows(area) {
        return Ok(());
    }
    let nearest = model.nearest(area);
    let hint = if nearest.is_empty() {
        "see `fgos coding authority model`".to_owned()
    } else {
        format!("nearest rows: {}", nearest.join(", "))
    };
    Err(FastLaneRefusal::RowAreaUnknown(format!(
        "{}: area \"{area}\" is not a row of the authority model; {hint}; set the row's area to one of them",
        row.id
    )))
}

/// The plan a retry of the door resumes: the row is `open` and its only live plan is a `lane: fast` plan an earlier
/// call landed and stopped before its lead ran: still `ready`, or `running` with no lead alive (`lead_alive`; the call
/// died between the claim and the start). Any other plan refuses by [`check`].
pub fn resumable<'a>(
    row: &Row,
    plans: &'a [Plan],
    lead_alive: &dyn Fn(&Plan) -> bool,
) -> Option<&'a Plan> {
    let mut live = plans
        .iter()
        .filter(|p| p.status != "withdrawn" && p.source.iter().any(|s| s == &row.id));
    let plan = live.next()?;
    let orphan = plan.status == "ready" || (plan.status == "running" && !lead_alive(plan));
    (row.status == "open" && live.next().is_none() && plan.is_fast() && orphan).then_some(plan)
}

/// What a Done when must not ask for in a fast lane: proof only a live head or an activated release can give (the
/// lead may start no head and runs on the unactivated tree). Matched case-insensitively.
const LIVE_PROOF_MARKERS: [&str; 7] = [
    "activated release",
    "live head",
    "live-proof",
    "live proof",
    "confined supervisor",
    "confined secretary",
    "confined head",
];

/// Refuses `row-needs-live-proof` when the row's Done when needs a live head or an activated release, before any plan.
pub fn check_live_proof(row: &Row) -> Result<(), FastLaneRefusal> {
    let done = row.done_when.to_lowercase();
    match LIVE_PROOF_MARKERS.iter().find(|m| done.contains(**m)) {
        Some(marker) => Err(FastLaneRefusal::RowNeedsLiveProof(format!(
            "{}: the Done when needs \"{marker}\", which a fast-lane lead cannot start or activate; use the full plan path",
            row.id
        ))),
        None => Ok(()),
    }
}

/// The repo-relative file paths the row's Why and Done when name (a token with a directory and an extension, no glob,
/// no URL, none under `plans/`), in first-seen order: the files the lead will have to widen to, as far as the text
/// says. The caller keeps those that exist.
pub fn row_paths(row: &Row) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    let text = format!("{}\n{}", row.why, row.done_when);
    for token in text.split(|c: char| c.is_whitespace() || "`'\"(),;<>[]".contains(c)) {
        let token = token.trim_end_matches(['.', ':']).trim_start_matches("./");
        let last = token.rsplit('/').next().unwrap_or_default();
        let named = token.contains('/')
            && !token.contains("://")
            && !token.contains('*')
            && !token.starts_with(['/', '~'])
            && !token.starts_with("plans/")
            && last.len() > 1
            && last.contains('.')
            && !last.ends_with('.')
            && !last.starts_with('.');
        if named && !paths.iter().any(|p| p == token) {
            paths.push(token.to_owned());
        }
    }
    paths
}

/// The rendered plan's text with `paths` added to its footprint: what the lead's widen would make of it, to be judged
/// by the smallness rules (`plan check --only fast-lane`) before the plan is written.
pub fn probe_plan_md(rendered: &Rendered, paths: &[String]) -> String {
    let own = format!("footprint:\n  - plans/{}/**\n", rendered.dir);
    let extra: String = paths.iter().map(|p| format!("  - {p}\n")).collect();
    rendered.plan_md.replacen(&own, &format!("{own}{extra}"), 1)
}

/// The ports of the sequence after the land. Every refusal is the text the door or the host gave.
pub trait PostLand {
    /// Writes the landed plan `ready` on the work-item record (a no-op for a plan already `ready` there).
    fn set_ready(&self) -> Result<(), String>;
    /// Whether origin holds the landed commit now: `Ok(false)` is "not yet" (a push seen late), `Err` a refusal.
    fn origin_holds(&self) -> Result<bool, String>;
    /// Claims the plan and writes it `running`; a busy record lock answers text containing `lock-busy`.
    fn claim(&self) -> Result<(), String>;
    /// Starts the plan's lead session.
    fn start(&self) -> Result<(), String>;
    /// Gives the claim back and writes the plan `ready` again, so a retry or the wake admits it.
    fn undo_claim(&self) -> Result<(), String>;
    /// Waits `ms` milliseconds between two attempts.
    fn pause(&self, ms: u64);
}

/// How long [`finish`] waits for a push seen late and for a busy record lock, and the pause between attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waits {
    pub origin_ms: u64,
    pub busy_ms: u64,
    pub step_ms: u64,
}

/// How [`finish`] ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finish {
    Admitted,
    /// The plan stays `ready` with no claim; the text names the hold or the refusal code.
    Held(String),
}

/// The sequence after the land: record `ready`, stop at `hold` (the admission decision made before the land), wait
/// for origin to hold the landed commit, claim (waiting out a busy lock), start the lead. A refusal at any step
/// leaves the plan `ready` with no claim, so the next call for the row, or the wake, picks it up.
pub fn finish(door: &dyn PostLand, hold: Option<String>, waits: &Waits) -> Finish {
    if let Err(why) = door.set_ready() {
        return Finish::Held(format!("plan-record-refused: {why}"));
    }
    if let Some(hold) = hold {
        return Finish::Held(hold);
    }
    let mut waited = 0;
    loop {
        match door.origin_holds() {
            Ok(true) => break,
            Ok(false) if waited < waits.origin_ms => {
                door.pause(waits.step_ms);
                waited += waits.step_ms.max(1);
            }
            Ok(false) => return Finish::Held("held-origin-not-updated".to_owned()),
            Err(why) => return Finish::Held(format!("origin-unreadable: {why}")),
        }
    }
    let mut waited = 0;
    loop {
        match door.claim() {
            Ok(()) => break,
            Err(why) if why.contains("lock-busy") && waited < waits.busy_ms => {
                door.pause(waits.step_ms);
                waited += waits.step_ms.max(1);
            }
            Err(why) => return Finish::Held(format!("admission-claim-refused:{why}")),
        }
    }
    match door.start() {
        Ok(()) => Finish::Admitted,
        Err(why) => match door.undo_claim() {
            Ok(()) => Finish::Held(format!("start-failed:{why}")),
            Err(undo) => Finish::Held(format!("start-failed:{why}; claim-not-released:{undo}")),
        },
    }
}

/// The one-phase plan record of `row`, `ready`.
pub fn render(row: &Row, facts: &Facts) -> Rendered {
    let id = &row.id;
    let dir = &facts.dir;
    let area = row.area.as_deref().unwrap_or_default();
    let title = escape_yaml_double_quoted(&row.title);
    let plan_md = format!(
        r#"---
contract: plan-v1
title: "{title}"
lane: fast
status: ready
blockedBy: []
base: {base}
host: {host}
source:
  - {id}
footprint:
  - plans/{dir}/**
created: {created}
---

# {heading}

## Outcome

{why}

## Acceptance criteria

1. [core] {done_when}
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `{id}` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for {id} | `{area}` | fast lane: modifies existing code in area `{area}` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row {id}]({PHASE_FILE}) | - | `plans/{dir}/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
"#,
        base = facts.base,
        host = facts.host,
        created = facts.created,
        heading = row.title,
        why = row.why.trim(),
        done_when = one_line(&row.done_when),
    );
    let frame = vocabulary().fast_lane_frame;
    let (dispatches, writing) = (frame.dispatches, frame.mutating_dispatches);
    let phase_md = format!(
        r#"# Phase 1: Execute fast-lane row {id}

## Inputs

- `plans/{dir}/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `{id}` (`fgos backlog show {id} --json`).
- `domains/coding/AGENTS.md` and `domains/coding/skills/fgos-coding-delivering/references/fast-lane.md`.

## Files this phase may write

`plans/{dir}/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show {id} --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen {dir} --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Write the slice list and propose it (`fgos workflow propose`, Per wave step 2), then open ONE case with `--frame dispatches={dispatches},mutatingDispatches={writing}` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, run the proposed plan check first, then one implementation unit in the phase worktree for `{id}`'s Done when. A `blocked` plan check escalates (step 7). Admission to the fast lane approved this frame: ask the owner nothing.
4. The review seat of that `reviewed` unit is the one review. Call a `code-reviewer` subagent only for a part of the branch diff (`git diff origin/main...HEAD`) that no reviewed unit judged; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:{dir}#phase-1 --status done` and the plan `done` with `fgos backlog set plan:{dir} --status done` (the next checkpoint closes `{id}`).
7. Escalate if blocked (a `blocked` plan check, `fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:{dir} --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:{dir} --reason "fast-lane-escalated {id}: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.
"#
    );
    Rendered {
        dir: dir.clone(),
        plan_md,
        phase_file: PHASE_FILE.to_owned(),
        phase_md,
    }
}

/// Escapes `text` for placement inside a double-quoted YAML scalar so backslashes, quotes and control characters
/// survive render and read-back unchanged.
fn escape_yaml_double_quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// A row field folded to one line, so a criterion stays one numbered item.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text under the heading `heading` (any level, outside code fences) of a backlog row's markdown, up to the next
/// heading; `None` when the row has no such heading or it is empty. The row's Why and Done when are read with it.
pub fn row_section(markdown: &str, heading: &str) -> Option<String> {
    let mut fenced = false;
    let mut inside = false;
    let mut lines: Vec<&str> = Vec::new();
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        let title = (!fenced && line.starts_with('#'))
            .then(|| line.trim_start_matches('#').trim())
            .filter(|_| line.trim_start_matches('#').starts_with(' '));
        match title {
            Some(_) if inside => break,
            Some(title) => inside = title.eq_ignore_ascii_case(heading),
            None if inside => lines.push(line),
            None => {}
        }
    }
    let text = lines.join("\n").trim().to_owned();
    (!text.is_empty()).then_some(text)
}
