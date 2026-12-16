//! The fast lane: a small backlog row rendered as a one-phase `lane: fast` plan record (spec section 1.2). Pure over
//! the row and the facts the caller read; the verb `fgos supervisor fast-lane` in the host wiring reads the row, the
//! portfolio and the authority model, then lands what [`render`] answers and admits it through the wake door's
//! admission decision ([`crate::wake::ready_plan_hold`]). The golden fixture of the text is
//! `test/scripts/fixtures/fast-lane-plan/`, the same file the plan check proves.

use crate::portfolio::Plan;

/// The backlog row the fast lane takes, as the work-item door shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    /// The component the row names (`area`); `None` when it names none.
    pub area: Option<String>,
    /// The row's Why: the plan's Outcome.
    pub why: String,
    /// The row's Done when: the plan's first acceptance criterion.
    pub done_when: String,
}

/// The facts the caller read for the plan record: its directory (from the convention door), the day it is created
/// (`YYYY-MM-DD`), the trunk tip it starts from, this machine's Identity id, and the lead role when it is admitted
/// (`None` writes the plan `ready`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub dir: String,
    pub created: String,
    pub base: String,
    pub host: String,
    pub lead: Option<String>,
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
    #[error("row-area-not-a-component: {0}")]
    RowAreaNotAComponent(String),
}

impl FastLaneRefusal {
    /// The stable refusal code.
    pub fn code(&self) -> &'static str {
        match self {
            FastLaneRefusal::RowNotOpen(_) => "row-not-open",
            FastLaneRefusal::RowAlreadyPlanned(_) => "row-already-planned",
            FastLaneRefusal::RowAreaNotAComponent(_) => "row-area-not-a-component",
        }
    }
}

/// Whether the fast lane may take `row`: it is `open`, no plan that is not `withdrawn` cites it in `source`, and its
/// `area` is a component of the authority model (`components`).
pub fn check(row: &Row, plans: &[Plan], components: &[String]) -> Result<(), FastLaneRefusal> {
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
        Some(area) if components.iter().any(|c| c == area) => Ok(()),
        Some(area) => Err(FastLaneRefusal::RowAreaNotAComponent(format!(
            "{}: area {area:?} is not a component of the authority model",
            row.id
        ))),
        None => Err(FastLaneRefusal::RowAreaNotAComponent(format!(
            "{}: the row names no area",
            row.id
        ))),
    }
}

/// The one-phase plan record of `row`: `running` with `lead` when `facts.lead` is set, else `ready`.
pub fn render(row: &Row, facts: &Facts) -> Rendered {
    let id = &row.id;
    let dir = &facts.dir;
    let area = row.area.as_deref().unwrap_or_default();
    let (status, lead) = match &facts.lead {
        Some(lead) => ("running", format!("lead: {lead}\n")),
        None => ("ready", String::new()),
    };
    let title = escape_yaml_double_quoted(&row.title);
    let plan_md = format!(
        r#"---
contract: plan-v1
title: "{title}"
lane: fast
status: {status}
priority: {priority}
blockedBy: []
base: {base}
host: {host}
{lead}source:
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
        priority = row.priority,
        base = facts.base,
        host = facts.host,
        created = facts.created,
        heading = row.title,
        why = row.why.trim(),
        done_when = one_line(&row.done_when),
    );
    let phase_md = format!(
        r#"# Phase 1: Execute fast-lane row {id}

## Inputs

- `plans/{dir}/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `{id}` (`fgos backlog show {id} --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

`plans/{dir}/**` initially; widen once with `fgos supervisor widen` to the concrete code and test files needed (at most 6, no globs, no guarded paths).

## Steps

1. Read `fgos backlog show {id} --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen {dir} --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Run one implementation unit in the phase worktree for `{id}`'s Done when.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:{dir}#phase-1 --status done` and the plan `done` with `fgos backlog set plan:{dir} --status done` (the next checkpoint closes `{id}`).
7. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:{dir} --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:{dir} --reason "fast-lane-escalated {id}: <rule>; worktree <path>"`.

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
