//! The portfolio verdict: one referee answer over every plan, and the facts builder the planner door shares.
//!
//! [`evaluate_units`] turns units (claims and dependency edges) into the referee's facts: collisions through
//! `fgos-write-scope`, layers, cycles and groups through `fgos-graph`, and the verdict through
//! `fgos-resource-referee`. `fgos resource-check --plan/--units/--portfolio` and live admission all call it, so
//! no second builder exists. [`portfolio_verdict`] builds one unit per plan.
use crate::{park::lift_conditions, portfolio::Plan};
use fgos_work_item::model::lifts::LIFTS_ACCEPTED;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// The claim spaces of the referee contract.
pub const SPACES: [&str; 4] = ["path", "ref", "port", "resource"];

/// The ruleset of the portfolio verdict, as data: the referee floor (cycles, dangling edges, empty and
/// invalid footprints are blocking) plus collisions reported as advice. No layer is declared, so no layer
/// rule applies.
pub const PORTFOLIO_RULESET: &str =
    r#"{"rules":[{"check":"exclusions-reported","class":"advisory"}]}"#;
/// The policy source the portfolio verdict echoes.
pub const PORTFOLIO_POLICY_SOURCE: &str = "portfolio-default";

#[derive(Debug, Clone)]
pub struct Claim {
    pub space: String,
    pub reference: String,
}

#[derive(Debug, Clone)]
pub struct Unit {
    pub id: String,
    pub claims: Option<Vec<Claim>>,
    pub read_only: bool,
    pub depends_on: Vec<String>,
    pub layer: Option<u64>,
}

/// A refusal to evaluate: a stable code and a detail that may quote caller input, so the caller escapes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalRefusal {
    pub code: &'static str,
    pub detail: String,
}

impl Unit {
    /// The node of the referee's facts.
    pub fn node(&self) -> Value {
        let mut node = Map::new();
        node.insert("id".into(), json!(self.id));
        if let Some(claims) = &self.claims {
            node.insert(
                "claims".into(),
                Value::Array(
                    claims
                        .iter()
                        .map(|c| json!({"space": c.space, "ref": c.reference}))
                        .collect(),
                ),
            );
        }
        if self.read_only {
            node.insert("readOnly".into(), json!(true));
        }
        if !self.depends_on.is_empty() {
            node.insert("dependsOn".into(), json!(self.depends_on));
        }
        if let Some(layer) = self.layer {
            node.insert("layer".into(), json!(layer));
        }
        Value::Object(node)
    }

    fn refs_in(&self, space: &str) -> Vec<String> {
        self.claims
            .iter()
            .flatten()
            .filter(|c| c.space == space)
            .map(|c| c.reference.clone())
            .collect()
    }
}

struct Collision {
    a: usize,
    b: usize,
    shared: Vec<String>,
}

struct Collisions {
    pairs: Vec<Collision>,
    problems: Vec<Value>,
    truncated: Option<Value>,
}

/// Which units collide: `path` claims by the write-scope rule, every other space by exact equality. Read-only
/// units take no part. The answer is cut, and says so, at the pair cap.
fn collide(units: &[Unit]) -> Collisions {
    let mut out = Collisions {
        pairs: Vec::new(),
        problems: Vec::new(),
        truncated: None,
    };
    let index: HashMap<&str, usize> = units
        .iter()
        .enumerate()
        .map(|(i, u)| (u.id.as_str(), i))
        .collect();
    let mut slot: HashMap<(usize, usize), usize> = HashMap::new();
    let mut add = |out: &mut Collisions, a: usize, b: usize, shared: Vec<String>| {
        let key = (a.min(b), a.max(b));
        match slot.get(&key) {
            Some(&at) => {
                for entry in shared {
                    if !out.pairs[at].shared.contains(&entry) {
                        out.pairs[at].shared.push(entry);
                    }
                }
            }
            None => {
                slot.insert(key, out.pairs.len());
                out.pairs.push(Collision {
                    a: key.0,
                    b: key.1,
                    shared,
                });
            }
        }
    };

    let items: Vec<fgos_write_scope::Item> = units
        .iter()
        .filter(|u| !u.read_only)
        .map(|u| fgos_write_scope::Item {
            id: u.id.clone(),
            scopes: u.refs_in("path"),
        })
        .collect();
    let found = fgos_write_scope::colliding_pairs(&items);
    for pair in &found.pairs {
        if let (Some(&a), Some(&b)) = (index.get(pair.a.as_str()), index.get(pair.b.as_str())) {
            add(&mut out, a, b, pair.shared.clone());
        }
    }
    for problem in &found.problems {
        // The referee derives the empty and over-limit findings from the nodes; only an entry that does not
        // canonicalize is passed on, so each fact has one source.
        if problem.code == "entry-invalid" {
            out.problems.push(json!({
                "item": problem.item,
                "code": "entry-invalid",
                "entry": problem.entry,
                "why": problem.why,
            }));
        }
    }
    if let Some(cut) = &found.truncated {
        out.truncated = Some(json!({
            "reason": cut.reason,
            "limit": cut.limit,
            "source": "write-scope",
        }));
    }

    for space in SPACES.iter().filter(|s| **s != "path") {
        let mut holders: Vec<(String, Vec<usize>)> = Vec::new();
        let mut at: HashMap<String, usize> = HashMap::new();
        for (i, unit) in units.iter().enumerate().filter(|(_, u)| !u.read_only) {
            for reference in unit.refs_in(space) {
                let slot = *at.entry(reference.clone()).or_insert_with(|| {
                    holders.push((reference.clone(), Vec::new()));
                    holders.len() - 1
                });
                if !holders[slot].1.contains(&i) {
                    holders[slot].1.push(i);
                }
            }
        }
        for (reference, who) in holders {
            for (n, &a) in who.iter().enumerate() {
                for &b in &who[n + 1..] {
                    if out.pairs.len() >= fgos_write_scope::MAX_PAIRS {
                        out.truncated.get_or_insert(json!({
                            "reason": "pairs-cap",
                            "limit": fgos_write_scope::MAX_PAIRS,
                            "source": "resource-check",
                        }));
                        return out;
                    }
                    add(&mut out, a, b, vec![format!("{space}:{reference}")]);
                }
            }
        }
    }
    out
}

/// The graph document of the units: depends-on edges, and the collisions as exclusion pairs. Every id is replaced
/// by its position in the returned table: the graph package holds one document to its input byte cap, and this
/// document is generated (one exclusion per collision pair), so the cap would otherwise count the length of the
/// caller's ids instead of the size of the input. The package's node, edge and exclusion limits stay in force;
/// `restore_ids` puts the caller's ids back into the answer.
fn graph_input(units: &[Unit], collisions: &Collisions) -> (Value, Vec<String>) {
    let mut table = IdTable::default();
    let nodes: Vec<Value> = units
        .iter()
        .map(|u| json!({"id": table.key(&u.id)}))
        .collect();
    let mut edges: Vec<Value> = Vec::new();
    for u in units {
        for dep in &u.depends_on {
            let (from, to) = (table.key(&u.id), table.key(dep));
            edges.push(json!({"from": from, "to": to, "kind": "depends-on"}));
        }
    }
    let exclusions: Vec<Value> = collisions
        .pairs
        .iter()
        .map(|p| json!({"a": table.key(&units[p.a].id), "b": table.key(&units[p.b].id)}))
        .collect();
    (
        json!({"nodes": nodes, "edges": edges, "exclusions": exclusions}),
        table.ids,
    )
}

#[derive(Default)]
struct IdTable {
    ids: Vec<String>,
    at: HashMap<String, usize>,
}

impl IdTable {
    fn key(&mut self, id: &str) -> String {
        if let Some(n) = self.at.get(id) {
            return n.to_string();
        }
        self.ids.push(id.to_owned());
        self.at.insert(id.to_owned(), self.ids.len() - 1);
        (self.ids.len() - 1).to_string()
    }
}

/// Every string of the graph answer that is a table position becomes the id it stands for.
fn restore_ids(value: Value, table: &[String]) -> Value {
    match value {
        Value::String(s) => match s.parse::<usize>().ok().filter(|n| n.to_string() == s) {
            Some(n) if n < table.len() => Value::String(table[n].clone()),
            _ => Value::String(s),
        },
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| restore_ids(item, table))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, item)| (k, restore_ids(item, table)))
                .collect(),
        ),
        other => other,
    }
}

/// The shared evaluation for file inputs, live admission and the portfolio; no IO or display escaping.
pub fn evaluate_units(
    units: &[Unit],
    ruleset: &Value,
    policy: &Value,
) -> Result<Value, EvalRefusal> {
    let mut seen = HashMap::new();
    for (i, unit) in units.iter().enumerate() {
        if seen.insert(unit.id.as_str(), i).is_some() {
            return Err(EvalRefusal {
                code: "duplicate-node-id",
                detail: format!("unit {i} repeats an earlier id"),
            });
        }
    }

    let collisions = collide(units);
    let (document, table) = graph_input(units, &collisions);
    let analysis = fgos_graph::analyze_value(&document).map_err(|why| EvalRefusal {
        code: "graph-refused",
        detail: why.to_string(),
    })?;
    let graph = restore_ids(
        serde_json::to_value(&analysis).expect("an analysis is plain data"),
        &table,
    );

    let exclusions: Vec<Value> = collisions
        .pairs
        .iter()
        .map(|p| json!({"a": units[p.a].id, "b": units[p.b].id, "shared": p.shared}))
        .collect();
    let facts = json!({
        "nodes": units.iter().map(Unit::node).collect::<Vec<_>>(),
        "graph": graph,
        "exclusions": exclusions,
        "problems": collisions.problems,
        "truncated": collisions.truncated,
    });
    let verdict =
        fgos_resource_referee::evaluate(&facts, ruleset, Some(policy)).map_err(|why| {
            EvalRefusal {
                code: "referee-refused",
                detail: why.to_string(),
            }
        })?;
    let mut answer = serde_json::to_value(&verdict).expect("a verdict is plain data");

    let object = answer.as_object_mut().expect("a verdict is an object");
    object.insert("collisions".into(), Value::Array(exclusions));
    object.insert("graph".into(), graph);
    Ok(answer)
}

/// The ruleset a plan's phases are judged by when no policy is given: the referee floor (which always runs) plus
/// the declared layers valid. Data, not code.
pub const PLAN_RULESET: &str = r#"{"rules":[{"check":"declared-layers-valid"}]}"#;
/// The policy source the plan check echoes for [`PLAN_RULESET`].
pub const PLAN_POLICY_SOURCE: &str = "shipped-default";

/// The plan ruleset and the identity a verdict echoes for it.
pub fn plan_policy() -> (Value, Value) {
    (
        serde_json::from_str(PLAN_RULESET).expect("the shipped policy is valid JSON"),
        json!({"source": PLAN_POLICY_SOURCE, "sha256": sha256_hex(PLAN_RULESET)}),
    )
}

/// The units of one plan: one per phase, its footprint entries as `path` claims, its wave (if written) as the
/// declared layer. A plan without waves declares no layer, so the graph's layers are its computed waves.
/// A finished phase is still a node (a `dependsOn` on it is not dangling) but claims nothing.
pub fn units_of_phases(plan: &Plan) -> Vec<Unit> {
    plan.phases
        .iter()
        .map(|phase| {
            let ended = phase.status == "done" || phase.status == "withdrawn";
            Unit {
                id: phase.id.clone(),
                claims: if ended {
                    None
                } else {
                    Some(
                        phase
                            .footprint
                            .iter()
                            .map(|entry| Claim {
                                space: "path".into(),
                                reference: entry.clone(),
                            })
                            .collect(),
                    )
                },
                read_only: ended,
                depends_on: phase.depends_on.clone(),
                layer: phase.wave.map(u64::from),
            }
        })
        .collect()
}

/// The blocking findings of one plan's phases, with the collisions the same evaluation found.
fn blocking_findings(plan: &Plan) -> Result<(Vec<Value>, Vec<Value>), EvalRefusal> {
    let (ruleset, policy) = plan_policy();
    let answer = evaluate_units(&units_of_phases(plan), &ruleset, &policy)?;
    let findings = answer["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["class"] == "blocking")
        .cloned()
        .collect();
    let collisions = answer["collisions"].as_array().cloned().unwrap_or_default();
    Ok((findings, collisions))
}

/// The blocking findings `after` has and `before` did not, one sentence each, naming the phases and the paths they
/// share. A plan already broken elsewhere is not counted against a change that adds nothing to the break.
pub fn new_blocking_findings(before: &Plan, after: &Plan) -> Result<Vec<String>, EvalRefusal> {
    let (old, _) = blocking_findings(before)?;
    let (now, collisions) = blocking_findings(after)?;
    Ok(now
        .iter()
        .filter(|f| !old.contains(f))
        .map(|finding| {
            let nodes: Vec<&str> = finding["nodes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let mut shared: Vec<&str> = collisions
                .iter()
                .filter(|c| {
                    nodes.iter().any(|n| c["a"] == *n) && nodes.iter().any(|n| c["b"] == *n)
                })
                .flat_map(|c| c["shared"].as_array().into_iter().flatten())
                .filter_map(Value::as_str)
                .collect();
            shared.dedup();
            let code = finding["code"].as_str().unwrap_or("blocking-finding");
            let mut text = format!("{code}: phases {}", nodes.join(", "));
            if !shared.is_empty() {
                text.push_str(&format!(" share {}", shared.join(", ")));
            }
            text
        })
        .collect())
}

/// One unit per plan. Only `ready` and `running` plans claim their footprint; every other plan is a read-only
/// node, so a `blockedBy` naming a finished plan is not dangling. No layer is declared.
fn unit_of_plan(plan: &Plan) -> Unit {
    let claiming = plan.status == "ready" || plan.status == "running";
    Unit {
        id: plan.dir.clone(),
        claims: Some(if claiming {
            plan.footprint
                .iter()
                .map(|entry| Claim {
                    space: "path".into(),
                    reference: entry.clone(),
                })
                .collect()
        } else {
            Vec::new()
        }),
        read_only: !claiming,
        depends_on: plan.blocked_by.clone(),
        layer: None,
    }
}

/// A plan directory whose `plan.md` could not be read: a read-only node, so a `blockedBy` naming it is not
/// dangling and it claims nothing.
fn unit_of_unreadable(dir: &str) -> Unit {
    Unit {
        id: dir.to_owned(),
        claims: Some(Vec::new()),
        read_only: true,
        depends_on: Vec::new(),
        layer: None,
    }
}

/// The referee's verdict over every plan of `plans` (and the directories in `unreadable`, kept as read-only
/// nodes). With `focus`, only the findings naming that plan stay, plus every finding that names no node (a
/// truncated input must never read as accept), and the verdict is derived again from them. A focus naming
/// neither a plan nor an unreadable directory is refused `plan-not-found`.
pub fn portfolio_verdict(
    plans: &[Plan],
    unreadable: &[String],
    focus: Option<&str>,
) -> Result<Value, EvalRefusal> {
    if let Some(plan) = focus {
        if !plans.iter().any(|p| p.dir == plan) && !unreadable.iter().any(|d| d == plan) {
            return Err(EvalRefusal {
                code: "plan-not-found",
                detail: format!("{plan}: no plan directory with that name"),
            });
        }
    }
    let units: Vec<Unit> = plans
        .iter()
        .map(unit_of_plan)
        .chain(
            unreadable
                .iter()
                .filter(|d| !plans.iter().any(|p| &p.dir == *d))
                .map(|d| unit_of_unreadable(d)),
        )
        .collect();
    let ruleset: Value =
        serde_json::from_str(PORTFOLIO_RULESET).expect("the ruleset is valid JSON");
    let policy =
        json!({"source": PORTFOLIO_POLICY_SOURCE, "sha256": sha256_hex(PORTFOLIO_RULESET)});
    let mut answer = evaluate_units(&units, &ruleset, &policy)?;
    hold_unwatched_parks(&mut answer, plans);
    if let Some(plan) = focus {
        let object = answer.as_object_mut().expect("a verdict is an object");
        if let Some(Value::Array(findings)) = object.get_mut("findings") {
            findings.retain(|f| {
                f["nodes"]
                    .as_array()
                    .is_none_or(|nodes| nodes.is_empty() || nodes.iter().any(|n| n == plan))
            });
            let kind = fgos_resource_referee::derive_kind(
                findings.iter().any(|f| f["class"] == "blocking"),
                !findings.is_empty(),
            );
            object.insert(
                "verdict".into(),
                serde_json::to_value(kind).expect("a verdict kind is plain data"),
            );
        }
        if let Some(Value::Array(pairs)) = object.get_mut("collisions") {
            pairs.retain(|p| p["a"] == plan || p["b"] == plan);
        }
    }
    Ok(answer)
}

/// A parked phase of an unfinished plan whose park line names nothing the keeper can check holds its plan: nobody
/// would be woken when the wait is over. A phase with no readable park line is the plan contract's finding.
fn hold_unwatched_parks(answer: &mut Value, plans: &[Plan]) {
    let mut added = Vec::new();
    for plan in plans
        .iter()
        .filter(|p| !matches!(p.status.as_str(), "done" | "withdrawn"))
    {
        for phase in plan.phases.iter().filter(|p| p.status == "parked") {
            let Some(parked) = &phase.parked else {
                continue;
            };
            if lift_conditions(&parked.lifts).is_none() {
                added.push(json!({
                    "code": "parked-lifts-not-checkable",
                    "class": "blocking",
                    "check": "door",
                    "nodes": [plan.dir],
                    "evidence": format!(
                        "phase {}: `lifts: {}` is free text; write {LIFTS_ACCEPTED}",
                        phase.id, parked.lifts
                    ),
                }));
            }
        }
    }
    if added.is_empty() {
        return;
    }
    if let Some(Value::Array(findings)) = answer.get_mut("findings") {
        findings.extend(added);
        answer["verdict"] = json!("reject");
    }
}

fn sha256_hex(text: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portfolio::Phase;

    fn phase(id: &str, footprint: &[&str], wave: u32, status: &str) -> Phase {
        Phase {
            id: id.into(),
            title: id.into(),
            depends_on: Vec::new(),
            footprint: footprint.iter().map(|f| (*f).to_owned()).collect(),
            wave: Some(wave),
            status: status.into(),
            file: None,
            parked: None,
        }
    }

    fn plan(phases: Vec<Phase>) -> Plan {
        Plan {
            dir: "p".into(),
            title: "p".into(),
            status: "running".into(),
            priority: "P1".into(),
            created: "2026-12-16".into(),
            blocked_by: Vec::new(),
            footprint: Vec::new(),
            source: Vec::new(),
            lead: None,
            host: None,
            prefer_host: None,
            lane: None,
            phases,
        }
    }

    #[test]
    fn a_finding_the_plan_already_had_is_not_reported() {
        let broken = plan(vec![
            phase("1", &["lib/a.rs"], 1, "draft"),
            phase("2", &["lib/a.rs"], 1, "draft"),
        ]);
        let wider = plan(vec![
            phase("1", &["lib/a.rs", "lib/b.rs"], 1, "draft"),
            phase("2", &["lib/a.rs"], 1, "draft"),
        ]);
        assert!(new_blocking_findings(&broken, &wider).unwrap().is_empty());
    }

    #[test]
    fn a_path_in_two_unfinished_phases_of_one_wave_is_a_new_finding_naming_both() {
        let before = plan(vec![
            phase("1", &["lib/a.rs"], 1, "draft"),
            phase("2", &["lib/b.rs"], 1, "draft"),
        ]);
        let after = plan(vec![
            phase("1", &["lib/a.rs"], 1, "draft"),
            phase("2", &["lib/b.rs", "lib/a.rs"], 1, "draft"),
        ]);
        let found = new_blocking_findings(&before, &after).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("exclusion-in-one-layer")
                && found[0].contains("1, 2")
                && found[0].contains("lib/a.rs"),
            "{found:?}"
        );
    }

    #[test]
    fn a_finished_phase_never_collides() {
        let before = plan(vec![
            phase("1", &["lib/a.rs"], 1, "done"),
            phase("2", &["lib/b.rs"], 1, "draft"),
        ]);
        let after = plan(vec![
            phase("1", &["lib/a.rs"], 1, "done"),
            phase("2", &["lib/b.rs", "lib/a.rs"], 1, "draft"),
        ]);
        assert!(new_blocking_findings(&before, &after).unwrap().is_empty());
    }
}
