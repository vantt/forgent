//! compose: validate, select, place, contribute, budget, record.

use crate::outside::{self, OutsideBlock, OutsideSummary, Placement};
use crate::ports::{ContributorError, Ports, Rule, ShippedMerge};
use crate::request::{Refusal, RefusalCode, StartKind, StartRequest};
use std::collections::BTreeMap;
use std::time::Duration;

/// One block of the answer, in the order the agent receives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub id: String,
    /// `rule:<id>`, `payload:<kind>`, `contributor:<id>`, `persona:<id>` or `outside:<toolDir>/<unit>`.
    pub source: String,
    pub text: String,
    pub bytes: usize,
}

/// Why a block was left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropReason {
    OverBudget,
    ContributorFailed,
    ContributorTimeout,
}

impl DropReason {
    pub fn as_str(self) -> &'static str {
        match self {
            DropReason::OverBudget => "over-budget",
            DropReason::ContributorFailed => "contributor-failed",
            DropReason::ContributorTimeout => "contributor-timeout",
        }
    }
}

/// A block left out, with its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dropped {
    pub id: String,
    pub reason: DropReason,
}

/// The answer of compose (contracts/start-context.v1.json).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartContext {
    pub blocks: Vec<Block>,
    pub matched: Vec<String>,
    pub rule_set_digest: String,
    pub record: String,
    pub dropped: Vec<Dropped>,
    /// A setup start only: the held outside units the projection writes into `AGENTS.md`. Empty for every other start.
    pub outside_blocks: Vec<OutsideBlock>,
    /// Per tool, what this start placed, skipped and left to a twin (the Observe summary).
    pub outside: Vec<OutsideSummary>,
}

impl StartContext {
    /// The text the agent receives: the blocks in order, a blank line between two blocks.
    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .map(|b| b.text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

/// The per-start record handed to the record sink.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartRecord {
    pub facts: BTreeMap<String, String>,
    pub list_facts: BTreeMap<String, Vec<String>>,
    pub delivery: String,
    pub rule_set_digest: String,
    /// The release's shipped set, when it was merged in.
    pub shipped: Option<ShippedMerge>,
    pub matched: Vec<String>,
    /// Block id and bytes, in order.
    pub blocks: Vec<(String, usize)>,
    pub dropped: Vec<Dropped>,
    pub outside: Vec<OutsideSummary>,
}

/// A candidate block with what the budget needs to know about it.
pub(crate) struct Candidate {
    pub(crate) block: Block,
    /// Payloads and laws are never dropped.
    pub(crate) required: bool,
}

/// How a start places this rule, the one selector. A rule with no `when:` is standing: it is in AGENTS.md, which every
/// agent CLI loads, so only the setup projection that writes AGENTS.md places it; every other start places only the
/// rules whose `when:` its facts match, and never repeats a standing rule. A held outside unit (a rule with an
/// `origin`) is placed by `outside::place`: inline, as one skill line, or not at all.
pub(crate) fn selects(
    rule: &crate::ports::Rule,
    request: &StartRequest,
    ports: &Ports<'_>,
) -> Placement {
    if let Some(origin) = &rule.origin {
        return outside::place(rule, origin, request, ports);
    }
    let setup = request.start_kind() == Some(crate::request::StartKind::Setup);
    if (setup || !rule.when.is_empty()) && request.matches(&rule.when) {
        Placement::Rule
    } else {
        Placement::Skipped
    }
}

/// The candidate block of a placed rule: an fgOS rule as `rule:<id>`, a held unit as `outside:<toolDir>/<unit>` (its
/// rule id), always optional for the budget.
pub(crate) fn rule_candidate(rule: &Rule, placement: Placement) -> Candidate {
    match &rule.origin {
        Some(origin) => Candidate {
            block: block(
                &rule.id,
                rule.id.clone(),
                outside::text(rule, origin, placement),
            ),
            required: false,
        },
        None => Candidate {
            block: block(&rule.id, format!("rule:{}", rule.id), rule.body.clone()),
            required: rule.kind == "law",
        },
    }
}

pub(crate) fn block(id: &str, source: String, text: String) -> Block {
    let bytes = text.len();
    Block {
        id: id.to_owned(),
        source,
        text,
        bytes,
    }
}

fn validate(request: &StartRequest, ports: &Ports<'_>) -> Result<(), Refusal> {
    let scalars = request.facts.iter().map(|(k, v)| (k, v.as_str()));
    let listed = request
        .list_facts
        .iter()
        .flat_map(|(k, vs)| vs.iter().map(move |v| (k, v.as_str())));
    for (key, value) in scalars.chain(listed) {
        let Some(value_type) = ports.facts.value_type(key) else {
            return Err(Refusal::new(
                RefusalCode::StartFactUnknown,
                &format!("fact key {key} is not in the when-keys registry"),
            ));
        };
        let allowed = ports.facts.allowed(key);
        let ok = match (value_type, allowed) {
            (_, Some(values)) => values.iter().any(|allowed| allowed == value),
            // A live source with no list leaves the value unchecked, as the agent context engine treats it.
            (_, None) => !value.is_empty(),
        };
        if !ok {
            return Err(Refusal::new(
                RefusalCode::StartFactValueInvalid,
                &format!("fact {key}={value} is not a value its source allows now"),
            ));
        }
    }
    let kind = request.start_kind().ok_or_else(|| {
        Refusal::new(
            RefusalCode::StartFactValueInvalid,
            "sessionType names no start kind",
        )
    })?;
    let missing: Vec<String> = kind
        .required_facts()
        .iter()
        .filter(|key| !request.has_fact(key))
        .cloned()
        .collect();
    if !missing.is_empty() {
        let mut refusal = Refusal::new(
            RefusalCode::StartFactMissing,
            &format!(
                "a {} start must supply {}",
                kind.as_str(),
                missing.join(", ")
            ),
        );
        refusal.missing = missing;
        return Err(refusal);
    }
    Ok(())
}

/// Composes the start text: the matching rules in ACE's order, then the payloads in request order, then the
/// contributors in registration order; optional blocks over the budget are dropped lowest priority first
/// (contributors before rules, later before earlier); payloads and laws are never dropped.
pub fn compose(request: &StartRequest, ports: &Ports<'_>) -> Result<StartContext, Refusal> {
    validate(request, ports)?;

    use crate::request::Delivery;
    let (mut candidates, mut matched) = match (request.delivery, request.start_kind()) {
        (Delivery::Opening, Some(StartKind::Head)) => crate::head::opening(request, ports),
        (Delivery::AgentFile, Some(StartKind::AgentFile)) => {
            crate::agent_file::layout(request, ports)?
        }
        _ => generic(request, ports),
    };

    let mut dropped = Vec::new();
    for (row, contributor) in &ports.contributors {
        if !request.matches(&row.when) {
            continue;
        }
        match contributor.contribute(&request.facts, Duration::from_millis(row.timeout_ms)) {
            Ok(Some(text)) if text.len() <= row.budget_bytes => candidates.push(Candidate {
                block: block(&row.id, format!("contributor:{}", row.id), text),
                required: false,
            }),
            Ok(Some(_)) => dropped.push(Dropped {
                id: row.id.clone(),
                reason: DropReason::OverBudget,
            }),
            Ok(None) => {}
            Err(ContributorError::Timeout) => dropped.push(Dropped {
                id: row.id.clone(),
                reason: DropReason::ContributorTimeout,
            }),
            Err(ContributorError::Failed(_)) => dropped.push(Dropped {
                id: row.id.clone(),
                reason: DropReason::ContributorFailed,
            }),
        }
    }

    if let Some(budget) = ports.budget_bytes {
        let mut total: usize = candidates.iter().map(|c| c.block.bytes).sum();
        // Contributors are placed last, so walking back from the end drops contributors first, then the latest rules.
        let mut index = candidates.len();
        while total > budget && index > 0 {
            index -= 1;
            if candidates[index].required {
                continue;
            }
            let removed = candidates.remove(index);
            total -= removed.block.bytes;
            if removed.block.source.starts_with("rule:")
                || removed.block.source.starts_with("outside:")
            {
                matched.retain(|id| id != &removed.block.id);
            }
            dropped.push(Dropped {
                id: removed.block.id,
                reason: DropReason::OverBudget,
            });
        }
    }

    let blocks: Vec<Block> = candidates.into_iter().map(|c| c.block).collect();
    let outside_blocks = if request.start_kind() == Some(StartKind::Setup) {
        setup_outside_blocks(request, ports)
    } else {
        Vec::new()
    };
    let outside = outside::summarize(request, ports, &|id| {
        outside_blocks.iter().any(|b| b.id == id) || blocks.iter().any(|b| b.id == id)
    });
    let record = StartRecord {
        facts: request.facts.clone(),
        list_facts: request.list_facts.clone(),
        delivery: request.delivery.as_str().to_owned(),
        rule_set_digest: ports.rules.digest().to_owned(),
        shipped: ports.rules.shipped().cloned(),
        matched: matched.clone(),
        blocks: blocks.iter().map(|b| (b.id.clone(), b.bytes)).collect(),
        dropped: dropped.clone(),
        outside: outside.clone(),
    };
    let record_id = ports.record.append(&record);
    Ok(StartContext {
        blocks,
        matched,
        rule_set_digest: ports.rules.digest().to_owned(),
        record: record_id,
        dropped,
        outside_blocks,
        outside,
    })
}

/// Every start but a head's opening: the matching rules in the set's order, then a worker's persona, then the
/// payloads in request order.
fn generic(request: &StartRequest, ports: &Ports<'_>) -> (Vec<Candidate>, Vec<String>) {
    let mut candidates = Vec::new();
    let mut matched = Vec::new();
    let setup = request.start_kind() == Some(StartKind::Setup);
    for rule in ports.rules.rules() {
        // A setup start answers its held units in `outsideBlocks`, not in the blocks.
        if setup && rule.origin.is_some() {
            continue;
        }
        let placement = selects(rule, request, ports);
        if placement.placed() {
            matched.push(rule.id.clone());
            candidates.push(rule_candidate(rule, placement));
        }
    }
    if request.start_kind() == Some(StartKind::Worker) {
        if let (Some(persona), Some(personas)) = (request.facts.get("persona"), ports.personas) {
            let lines = crate::persona::persona_section(persona, &personas.lookup(persona));
            candidates.push(Candidate {
                block: block(
                    persona,
                    format!("persona:{persona}"),
                    lines.join("\n").trim_start().to_owned(),
                ),
                required: true,
            });
        }
    }
    let mut seen = BTreeMap::<&str, usize>::new();
    for payload in &request.payloads {
        let n = seen.entry(payload.kind()).or_insert(0);
        *n += 1;
        let id = if *n == 1 {
            payload.kind().to_owned()
        } else {
            format!("{}-{}", payload.kind(), n)
        };
        candidates.push(Candidate {
            block: block(&id, format!("payload:{}", payload.kind()), payload.text()),
            required: true,
        });
    }
    (candidates, matched)
}

/// The held units a setup start places, in the set's order: inline text and skill lines, rendered here and nowhere
/// else.
fn setup_outside_blocks(request: &StartRequest, ports: &Ports<'_>) -> Vec<OutsideBlock> {
    let mut out = Vec::new();
    for rule in ports.rules.rules() {
        let Some(origin) = &rule.origin else {
            continue;
        };
        let placement = outside::place(rule, origin, request, ports);
        let load = match placement {
            Placement::Inline => crate::ports::OutsideLoad::Inline,
            Placement::Skill => crate::ports::OutsideLoad::Skill,
            _ => continue,
        };
        let text = outside::text(rule, origin, placement);
        out.push(OutsideBlock {
            id: rule.id.clone(),
            source: rule.id.clone(),
            load,
            bytes: text.len(),
            text,
        });
    }
    out
}
