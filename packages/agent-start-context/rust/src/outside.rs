//! Placement of held outside units (docs/platform/agent-start-context/spec.md section 3.1): the part of the one
//! selector that decides, for a rule with an `origin`, whether a start gets it inline, as one skill line, or not at
//! all, and the text of each. An fgOS rule is placed by `compose::selects` as before.

use crate::compose::matches;
use crate::ports::{OutsideLoad, Ports, Rule, RuleOrigin};
use crate::request::{StartKind, StartRequest};
use std::collections::BTreeMap;

/// What a start does with one rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    /// An fgOS rule the start places.
    Rule,
    /// A held unit placed as its own text.
    Inline,
    /// A held unit placed as one skill line.
    Skill,
    /// Not placed: no match, a clash, a missing tool, or the start never places it.
    Skipped,
    /// Not placed because the CLI already reads a twin from a source ASC cannot select from.
    Unselectable,
}

impl Placement {
    pub(crate) fn placed(self) -> bool {
        matches!(self, Placement::Rule | Placement::Inline | Placement::Skill)
    }
}

/// The unit name of an outside rule id (`outside:<toolDir>/<unit>`).
fn unit_name(rule: &Rule) -> &str {
    rule.id.rsplit('/').next().unwrap_or(&rule.id)
}

/// Placement of a held unit, by the start kind and the unit's label.
///
/// * `inline`: standing text (empty `when:`) only at the setup projection, which writes it into `AGENTS.md`; any other
///   start places it when its non-empty `when:` matches. The two never overlap, so no CLI reads it twice.
/// * `skill`: one line in `AGENTS.md`, written at setup only. `AGENTS.md` is read by every CLI, so no other start
///   repeats the line.
/// * `off` (a clash unit): placed, inline, only for a hand-opened start with no `persona` fact. The gate is the start
///   kind, never the missing fact: a setup or worker start also carries no persona.
/// * Never placed: an agent file, and, for a start other than setup, a twin the CLI already reads and a missing tool
///   (the setup projection is a tracked file and ignores which tools and which ancestor or account files this
///   machine has).
pub(crate) fn place(
    rule: &Rule,
    origin: &RuleOrigin,
    request: &StartRequest,
    ports: &Ports<'_>,
) -> Placement {
    let kind = request.start_kind();
    let setup = kind == Some(StartKind::Setup);
    let load = match origin.load {
        OutsideLoad::Off => {
            if kind == Some(StartKind::HandOpened) && !request.facts.contains_key("persona") {
                OutsideLoad::Inline
            } else {
                return Placement::Skipped;
            }
        }
        other => other,
    };
    if kind == Some(StartKind::AgentFile) {
        return Placement::Skipped;
    }
    let selected = match (load, setup) {
        (OutsideLoad::Skill, true) => true,
        (OutsideLoad::Inline, true) => rule.when.is_empty(),
        (OutsideLoad::Inline, false) => {
            !rule.when.is_empty() && matches(&rule.when, &request.facts)
        }
        _ => false,
    };
    if !selected {
        return Placement::Skipped;
    }
    // The setup projection writes a tracked, shared `AGENTS.md`: what lands there must not depend on this machine's PATH.
    if let (false, Some(tool), Some(tools)) = (setup, &origin.requires_tool, ports.tools) {
        if !tools.present(tool) {
            return Placement::Skipped;
        }
    }
    // Likewise a twin in an ancestor or account folder is machine state, so the tracked projection never looks for one.
    if !setup && has_twin(rule, origin, request, ports) {
        return Placement::Unselectable;
    }
    match load {
        OutsideLoad::Skill => Placement::Skill,
        _ => Placement::Inline,
    }
}

/// A twin is the same tool and unit name for a known tool, else the same digest (an `unknown:` tool).
fn has_twin(rule: &Rule, origin: &RuleOrigin, request: &StartRequest, ports: &Ports<'_>) -> bool {
    let Some(sources) = ports.twins else {
        return false;
    };
    let unit = unit_name(rule);
    let unknown = origin.tool.starts_with("unknown:");
    sources
        .twins(request.facts.get("agentCli").map(String::as_str))
        .iter()
        .any(|twin| {
            if unknown {
                twin.digest == origin.digest
            } else {
                twin.tool == origin.tool && twin.unit == unit
            }
        })
}

/// The one line of a skill-line placement: the job and where the held text is. `compose` is the only place this
/// format lives.
pub(crate) fn skill_line(origin: &RuleOrigin) -> String {
    format!(
        "- {} (held outside text of {}; read {} when it applies)\n",
        origin.job, origin.tool, origin.held_path
    )
}

/// The text a placed outside unit contributes.
pub(crate) fn text(rule: &Rule, origin: &RuleOrigin, placement: Placement) -> String {
    match placement {
        Placement::Skill => skill_line(origin),
        _ => rule.body.clone(),
    }
}

/// A placed outside unit of a setup start: what the projection writes into `AGENTS.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideBlock {
    /// The rule id, `outside:<toolDir>/<unit>`.
    pub id: String,
    /// `outside:<toolDir>/<unit>`.
    pub source: String,
    pub load: OutsideLoad,
    pub text: String,
    pub bytes: usize,
}

/// What a start did with one held unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitOutcome {
    Inline,
    Skill,
    Skipped,
    Unselectable,
}

impl UnitOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            UnitOutcome::Inline => "inline",
            UnitOutcome::Skill => "skill",
            UnitOutcome::Skipped => "skipped",
            UnitOutcome::Unselectable => "unselectable",
        }
    }
}

/// What one start did with the units of one tool, in bytes (the Observe summary of the start record).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutsideSummary {
    pub tool: String,
    pub inline_bytes: usize,
    pub skill_bytes: usize,
    /// Held text not placed.
    pub skipped_bytes: usize,
    /// Held text not placed because its twin sits in a source the CLI reads and ASC cannot select from.
    pub unselectable_bytes: usize,
    /// The outcome per unit (rule id `outside:<toolDir>/<unit>`), in the set's order.
    pub units: Vec<(String, UnitOutcome)>,
}

/// The summary of a start per tool. `kept` says whether a placed unit's id survived the budget.
pub(crate) fn summarize(
    request: &StartRequest,
    ports: &Ports<'_>,
    kept: &dyn Fn(&str) -> bool,
) -> Vec<OutsideSummary> {
    if request.start_kind() == Some(StartKind::AgentFile) {
        return Vec::new();
    }
    let mut per_tool: BTreeMap<String, OutsideSummary> = BTreeMap::new();
    for rule in ports.rules.rules() {
        let Some(origin) = &rule.origin else {
            continue;
        };
        let row = per_tool
            .entry(origin.tool.clone())
            .or_insert_with(|| OutsideSummary {
                tool: origin.tool.clone(),
                ..OutsideSummary::default()
            });
        let outcome = match place(rule, origin, request, ports) {
            Placement::Inline if kept(&rule.id) => {
                row.inline_bytes += rule.body.len();
                UnitOutcome::Inline
            }
            Placement::Skill if kept(&rule.id) => {
                row.skill_bytes += skill_line(origin).len();
                UnitOutcome::Skill
            }
            Placement::Unselectable => {
                row.unselectable_bytes += rule.body.len();
                UnitOutcome::Unselectable
            }
            _ => {
                row.skipped_bytes += rule.body.len();
                UnitOutcome::Skipped
            }
        };
        row.units.push((rule.id.clone(), outcome));
    }
    per_tool.into_values().collect()
}
