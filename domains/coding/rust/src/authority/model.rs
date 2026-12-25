//! Loads every model file into typed rows that follow `contracts/model.v1.json`. A field the schema does not
//! name is refused, and so is a missing file.
//!
//! The model is YAML, read through `fgos-yaml-doc` under the `tool` profile: the shared door decides what the
//! text means, and the typed rows are decoded from its JSON view. This crate is the only reader of the model;
//! Node code asks `fgos coding authority model --json` instead of parsing a model file.

use fgos_yaml_doc::model::Profile;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("model file missing: {0}")]
    Missing(PathBuf),
    #[error("model file unreadable: {path}: {reason}")]
    Unreadable { path: PathBuf, reason: String },
    #[error("model file invalid: {path}: {reason}")]
    Invalid { path: PathBuf, reason: String },
}

/// The rule kinds a layering may name; the schema's `rules` enum lists the same values.
pub const LAYERING_RULE_KINDS: [&str; 3] = ["order-downward", "isolation", "port-wiring"];
/// The sources a layering's values may come from; the schema's `source` enum lists the same values.
pub const LAYERING_SOURCES: [&str; 2] = ["declared", "fromPaths"];

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Exception {
    pub path: String,
    pub reason: String,
    #[serde(flatten)]
    pub layerings: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LayeringValue {
    pub name: String,
    pub meaning: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(default, rename = "sameAs", skip_serializing_if = "Vec::is_empty")]
    pub same_as: Vec<String>,
    #[serde(
        default,
        rename = "distinctFrom",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub distinct_from: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Layering {
    pub id: String,
    pub aliases: Vec<String>,
    pub questions: Vec<String>,
    pub meaning: String,
    pub granularity: String,
    #[serde(rename = "distinctFrom")]
    pub distinct_from: String,
    pub values: Vec<LayeringValue>,
    pub rules: Vec<String>,
    pub source: String,
}

impl Layering {
    pub fn value_names(&self) -> Vec<&str> {
        self.values.iter().map(|v| v.name.as_str()).collect()
    }

    pub fn has_value(&self, value: &str) -> bool {
        self.values.iter().any(|v| v.name == value)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub roots: Vec<String>,
    pub ignore: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Component {
    pub id: String,
    pub canonical: String,
    pub aliases: Vec<String>,
    pub meaning: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub paths: Vec<String>,
    #[serde(default)]
    pub exceptions: Vec<Exception>,
    pub owns: Vec<String>,
    #[serde(rename = "mustNotOwn")]
    pub must_not_own: Vec<String>,
    pub spec: String,
    /// Repo path of the component's decision narrative when it is not its spec.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decisions: Option<String>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(flatten)]
    pub layerings: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum DoorPath {
    Plain(String),
    Reasoned(DoorPathReason),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DoorPathReason {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// How much a door row's debt can hurt: `High` is a live twin or copy that decides a live answer which can
/// disagree, `Medium` a live side that only asks the owner or live named debt that decides nothing differently,
/// `Low` a twin reached only by dead code or a row with no debt and no twin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    High,
    Medium,
    Low,
}

/// One door row. A door has no id of its own: `slug` is its file name without `.yaml`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Door {
    #[serde(skip_deserializing)]
    pub slug: String,
    pub job: String,
    pub kind: String,
    pub severity: Severity,
    pub patterns: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub primitives: Vec<String>,
    pub allowed: Vec<DoorPath>,
    #[serde(default)]
    pub debt: Vec<DoorPath>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, rename = "retiredBy", skip_serializing_if = "Option::is_none")]
    pub retired_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Port {
    pub kind: String,
    pub implementers: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub id: String,
    pub canonical: String,
    pub aliases: Vec<String>,
    pub meaning: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub provider: String,
    pub consumers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guards: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<Port>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub evidence: Vec<String>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Layers {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    pub layerings: Vec<Layering>,
    pub domains: Vec<String>,
    pub coverage: Coverage,
}

impl Layers {
    pub fn layering(&self, id: &str) -> Option<&Layering> {
        self.layerings.iter().find(|l| l.id == id)
    }

    pub fn declared_layerings(&self) -> impl Iterator<Item = &Layering> {
        self.layerings.iter().filter(|l| l.source == "declared")
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub layers: Layers,
    pub components: Vec<Component>,
    pub contracts: Vec<Contract>,
    pub doors: Vec<Door>,
}

/// One rule failure produced by a shared structural or layering check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleViolation {
    pub code: &'static str,
    pub detail: String,
}

impl std::fmt::Display for RuleViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

/// Derives a component's value for a `fromPaths` layering from its declared `paths`.
pub fn derive_from_paths_value(layering: &Layering, paths: &[String]) -> Option<String> {
    if layering.source != "fromPaths" {
        return None;
    }
    let is_domain = paths
        .iter()
        .any(|p| p == "domains" || p.starts_with("domains/"));
    let candidate = if is_domain { "domain" } else { "core" };
    layering.has_value(candidate).then(|| candidate.to_owned())
}

/// All effective layering values for `component`: its declared layerings plus derived `fromPaths` layerings.
pub fn component_layering_values(
    layers: &Layers,
    component: &Component,
) -> BTreeMap<String, String> {
    let mut values = component.layerings.clone();
    for layering in &layers.layerings {
        if let Some(derived) = derive_from_paths_value(layering, &component.paths) {
            values.entry(layering.id.clone()).or_insert(derived);
        }
    }
    values
}

/// Checks that every non-retired component supplies a value for every `declared` layering.
pub fn check_declared_layerings(
    layers: &Layers,
    component: &Component,
) -> Result<(), RuleViolation> {
    if component.status != "retired" {
        for layering in layers.declared_layerings() {
            if !component.layerings.contains_key(&layering.id) {
                return Err(RuleViolation {
                    code: "row-invalid",
                    detail: format!(
                        "component \"{}\" is missing value for declared layering \"{}\"",
                        component.id, layering.id
                    ),
                });
            }
        }
    }
    Ok(())
}

/// Refuses `retired` status on a component row.
pub fn check_not_retired(component: &Component) -> Result<(), RuleViolation> {
    if component.status == "retired" {
        return Err(RuleViolation {
            code: "retired-status",
            detail: format!(
                "component \"{}\" cannot have status \"retired\"; delete the row and add its id to the successor's aliases",
                component.id
            ),
        });
    }
    Ok(())
}

/// Checks every declared `sameAs` value pair on `component`; disagrees if one side matches and the other does not.
pub fn check_same_as(layers: &Layers, component: &Component) -> Vec<RuleViolation> {
    let values = component_layering_values(layers, component);
    let mut violations = Vec::new();
    for layering in &layers.layerings {
        for val in &layering.values {
            for target in &val.same_as {
                let Some((other_layering, other_value)) = target.split_once('.') else {
                    continue;
                };
                let (Some(actual_here), Some(actual_there)) =
                    (values.get(&layering.id), values.get(other_layering))
                else {
                    continue;
                };
                if (actual_here == &val.name) != (actual_there == other_value) {
                    violations.push(RuleViolation {
                        code: "same-as-mismatch",
                        detail: format!(
                            "component \"{}\": sameAs pair {}.{} and {target} disagree ({}=\"{}\", {other_layering}=\"{}\")",
                            component.id, layering.id, val.name, layering.id, actual_here, actual_there
                        ),
                    });
                }
            }
        }
    }
    violations
}

fn value_rank(layering: &Layering, value: &str) -> Option<usize> {
    layering.values.iter().position(|v| v.name == value)
}

fn check_ring_stack_pair(
    ring: &Layering,
    stack: &Layering,
    a: &Component,
    b: &Component,
    edge: &str,
) -> Option<RuleViolation> {
    if a.id == b.id {
        return None;
    }
    let (Some(ring_a), Some(ring_b)) = (
        a.layerings.get("orchestration-ring"),
        b.layerings.get("orchestration-ring"),
    ) else {
        return None;
    };
    if ring_a == "none" || ring_b == "none" {
        return None;
    }
    let (Some(stack_a), Some(stack_b)) = (a.layerings.get("stack"), b.layerings.get("stack"))
    else {
        return None;
    };
    let (Some(ra), Some(rb), Some(sa), Some(sb)) = (
        value_rank(ring, ring_a),
        value_rank(ring, ring_b),
        value_rank(stack, stack_a),
        value_rank(stack, stack_b),
    ) else {
        return None;
    };
    let (above_ring, below_ring) = if ra < rb && sa > sb {
        (a, b)
    } else if rb < ra && sb > sa {
        (b, a)
    } else {
        return None;
    };
    Some(RuleViolation {
        code: "layering-order-conflict",
        detail: format!(
            "orchestration-ring puts \"{}\" ({}) above \"{}\" ({}), while stack puts \"{}\" ({}) below \"{}\" ({}) along {edge}",
            above_ring.id,
            above_ring.layerings["orchestration-ring"],
            below_ring.id,
            below_ring.layerings["orchestration-ring"],
            above_ring.id,
            above_ring.layerings["stack"],
            below_ring.id,
            below_ring.layerings["stack"],
        ),
    })
}

/// Checks `orchestration-ring` against `stack` along every `parent` and contract edge touching `component`.
pub fn check_component_ring_stack_order(
    model: &Model,
    component: &Component,
) -> Vec<RuleViolation> {
    let mut violations: Vec<RuleViolation> = Vec::new();
    let subject = Some(component);
    violations.extend(check_parent_ring_stack_edge(model, subject, component));
    for child in &model.components {
        if child.parent.as_deref() == Some(component.id.as_str()) {
            violations.extend(check_parent_ring_stack_edge(model, subject, child));
        }
    }
    for contract in &model.contracts {
        violations.extend(check_contract_ring_stack_edges(
            model,
            subject,
            contract,
            |consumer, provider| consumer.id == component.id || provider.id == component.id,
        ));
    }
    violations
}

/// Finds a component by id, preferring `subject` (the row being declared) over the stored one.
fn resolve_component<'a>(
    model: &'a Model,
    subject: Option<&'a Component>,
    id: &str,
) -> Option<&'a Component> {
    subject
        .filter(|c| c.id == id)
        .or_else(|| model.components.iter().find(|c| c.id == id))
}

/// Checks one component against its `parent` for `orchestration-ring` versus `stack` order.
fn check_parent_ring_stack_edge<'a>(
    model: &'a Model,
    subject: Option<&'a Component>,
    child: &Component,
) -> Option<RuleViolation> {
    let ring = model.layers.layering("orchestration-ring")?;
    let stack = model.layers.layering("stack")?;
    let parent = resolve_component(model, subject, child.parent.as_deref()?)?;
    check_ring_stack_pair(
        ring,
        stack,
        child,
        parent,
        &format!("parent \"{}\"", parent.id),
    )
}

/// Checks the consumer->provider edges of `contract` that `keep` accepts.
fn check_contract_ring_stack_edges<'a>(
    model: &'a Model,
    subject: Option<&'a Component>,
    contract: &Contract,
    keep: impl Fn(&Component, &Component) -> bool,
) -> Vec<RuleViolation> {
    let (Some(ring), Some(stack)) = (
        model.layers.layering("orchestration-ring"),
        model.layers.layering("stack"),
    ) else {
        return Vec::new();
    };
    let Some(provider) = resolve_component(model, subject, &contract.provider) else {
        return Vec::new();
    };
    let edge = format!("contract \"{}\"", contract.id);
    contract
        .consumers
        .iter()
        .filter_map(|id| resolve_component(model, subject, id))
        .filter(|consumer| keep(consumer, provider))
        .filter_map(|consumer| check_ring_stack_pair(ring, stack, consumer, provider, &edge))
        .collect()
}

/// Checks `orchestration-ring` against `stack` along every consumer->provider edge of `contract`.
pub fn check_contract_ring_stack_order(model: &Model, contract: &Contract) -> Vec<RuleViolation> {
    check_contract_ring_stack_edges(model, None, contract, |_, _| true)
}

/// Checks `orchestration-ring` against `stack` across every `parent` and contract dependency in `model`.
pub fn check_all_ring_stack_orders(model: &Model) -> Vec<RuleViolation> {
    let mut violations: Vec<RuleViolation> = model
        .components
        .iter()
        .filter_map(|c| check_parent_ring_stack_edge(model, None, c))
        .collect();
    for contract in &model.contracts {
        violations.extend(check_contract_ring_stack_order(model, contract));
    }
    violations
}

fn path_under_root(path: &str, root: &str) -> bool {
    let trimmed = root.trim_end_matches('/');
    !trimmed.is_empty() && (path == trimmed || path.starts_with(&format!("{trimmed}/")))
}

fn has_plan_or_backlog_pointer(text: &str) -> bool {
    text.split(|c: char| {
        c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']' | ',' | ';' | '"' | '\'' | '`')
    })
    .map(|tok| tok.trim_end_matches(['.', ':']))
    .any(|tok| {
        tok.strip_prefix("plans/")
            .is_some_and(|rest| !rest.is_empty())
            || tok.strip_prefix("p-").is_some_and(|rest| {
                rest.len() >= 4
                    && rest
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            })
    })
}

/// Checks that `component` owns code under `coverage.roots`, a provided contract, a door,
/// or is `designed`/`planned` with a plan or backlog pointer.
pub fn check_component_owns_something(
    model: &Model,
    component: &Component,
) -> Result<(), RuleViolation> {
    let has_code = if model.layers.coverage.roots.is_empty() {
        !component.paths.is_empty()
    } else {
        component.paths.iter().any(|p| {
            model
                .layers
                .coverage
                .roots
                .iter()
                .any(|root| path_under_root(p, root))
        })
    };
    let has_contract = model.contracts.iter().any(|c| c.provider == component.id);
    let has_door = model
        .doors
        .iter()
        .any(|d| d.owner.as_deref() == Some(component.id.as_str()));
    let has_pointer = matches!(component.status.as_str(), "designed" | "planned")
        && (component
            .reason
            .as_deref()
            .is_some_and(has_plan_or_backlog_pointer)
            || has_plan_or_backlog_pointer(&component.spec));

    if has_code || has_contract || has_door || has_pointer {
        Ok(())
    } else {
        Err(RuleViolation {
            code: "owns-nothing",
            detail: format!(
                "component \"{}\" owns nothing: no path under coverage.roots, no contract it provides, no door, and not designed/planned with a plan or backlog pointer",
                component.id
            ),
        })
    }
}

/// Refuses an `exceptions` path that lies under the `paths` of a subcomponent of the same component: the part is
/// then described twice, as its own row and as a departure, and only one of the two may stand.
pub fn check_exceptions_off_subcomponent_paths(
    model: &Model,
    component: &Component,
) -> Result<(), RuleViolation> {
    // The row as the parent of the others, and as a subcomponent of its own parent.
    let parent = component
        .parent
        .as_deref()
        .and_then(|id| model.components.iter().find(|c| c.id == id));
    let pairs = model
        .components
        .iter()
        .filter(|c| c.parent.as_deref() == Some(component.id.as_str()) && c.id != component.id)
        .map(|sub| (component, sub))
        .chain(parent.map(|parent| (parent, component)));
    for (holder, sub) in pairs {
        for exception in &holder.exceptions {
            if let Some(owned) = sub
                .paths
                .iter()
                .find(|p| path_under_root(&exception.path, p))
            {
                return Err(RuleViolation {
                    code: "exception-on-subcomponent-path",
                    detail: format!(
                        "component \"{}\": exception path \"{}\" lies under \"{owned}\", which its subcomponent \"{}\" owns; declare the departure on the subcomponent row instead (spec section 2.2, \"Subcomponent or path exception\")",
                        holder.id, exception.path, sub.id
                    ),
                });
            }
        }
    }
    Ok(())
}

/// One line per `exceptions` path of `component` that holds the `path` of a contract the component provides: the
/// part carries a contract of its own, so it is a split candidate (a warning, never a refusal).
pub fn split_candidate_warnings(model: &Model, component: &Component) -> Vec<String> {
    let mut warnings = Vec::new();
    for exception in &component.exceptions {
        for contract in model
            .contracts
            .iter()
            .filter(|c| c.provider == component.id)
        {
            let Some(path) = contract.path.as_deref() else {
                continue;
            };
            if path_under_root(path, &exception.path) {
                warnings.push(format!(
                    "split-candidate: component \"{}\": exception path \"{}\" holds the path of contract \"{}\" it provides; a part that owns a contract is a subcomponent, so record a backlog row to split it (spec section 2.2)",
                    component.id, exception.path, contract.id
                ));
            }
        }
    }
    warnings
}

/// Checks that a `live` contract's provider component has status `live` or `designed`.
pub fn check_live_contract_provider(
    model: &Model,
    contract: &Contract,
) -> Result<(), RuleViolation> {
    if contract.status != "live" {
        return Ok(());
    }
    let Some(provider) = model.components.iter().find(|c| c.id == contract.provider) else {
        return Ok(());
    };
    if !matches!(provider.status.as_str(), "live" | "designed") {
        return Err(RuleViolation {
            code: "provider-not-ready",
            detail: format!(
                "live contract \"{}\" provider \"{}\" has status \"{}\"; must be live or designed",
                contract.id, contract.provider, provider.status
            ),
        });
    }
    Ok(())
}

/// Refuses retired fields in `layers.yaml` by name and points to their replacement field.
pub fn refuse_old_layers_fields(value: &serde_json::Value) -> Option<String> {
    let map = value.as_object()?;
    for (old, new) in [
        ("layers", "layerings"),
        ("rules", "layerings[].rules"),
        ("tierNames", "layerings (stack values)"),
        ("tierExceptions", "component exceptions"),
    ] {
        if map.contains_key(old) {
            return Some(format!(
                "retired field \"{old}\" in layers.yaml; use \"{new}\""
            ));
        }
    }
    None
}

/// Refuses retired fields on one component JSON row (and its exceptions) by name, pointing to the new field.
pub fn refuse_old_component_fields(value: &serde_json::Value) -> Option<String> {
    let map = value.as_object()?;
    for (old, new) in [("layer", "hexagon"), ("tier", "stack"), ("source", "paths")] {
        if map.contains_key(old) {
            return Some(format!("retired component field \"{old}\"; use \"{new}\""));
        }
    }
    if let Some(exceptions) = map.get("exceptions").and_then(|v| v.as_array()) {
        for exc in exceptions {
            if let Some(exc_map) = exc.as_object() {
                for (old, new) in [("layer", "hexagon"), ("tier", "stack")] {
                    if exc_map.contains_key(old) {
                        return Some(format!("retired exception field \"{old}\"; use \"{new}\""));
                    }
                }
            }
        }
    }
    None
}

fn validate_layering_map(
    layers: &Layers,
    owner: &str,
    map: &BTreeMap<String, String>,
) -> Result<(), String> {
    let declared: BTreeMap<&str, &Layering> = layers
        .declared_layerings()
        .map(|l| (l.id.as_str(), l))
        .collect();
    for (key, val) in map {
        let Some(layering) = declared.get(key.as_str()) else {
            return Err(format!(
                "{owner}: unknown field \"{key}\" (not a declared layering); a new model field lands in two steps, parser first (spec docs/platform/component-authority/spec.md, section 3.3)"
            ));
        };
        if !layering.has_value(val) {
            return Err(format!(
                "{owner}: {key} \"{val}\" is not one of {}",
                layering.value_names().join(", ")
            ));
        }
    }
    Ok(())
}

fn validate_loaded_components(layers: &Layers, components: &[Component]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for layering in &layers.layerings {
        if !ids.insert(layering.id.as_str()) {
            return Err(format!("duplicate layering id \"{}\"", layering.id));
        }
        if !LAYERING_SOURCES.contains(&layering.source.as_str()) {
            return Err(format!(
                "layering \"{}\" invalid source \"{}\"",
                layering.id, layering.source
            ));
        }
        for rule in &layering.rules {
            if !LAYERING_RULE_KINDS.contains(&rule.as_str()) {
                return Err(format!(
                    "layering \"{}\" unknown rule kind \"{rule}\"",
                    layering.id
                ));
            }
        }
    }
    for comp in components {
        let label = format!("component \"{}\"", comp.id);
        if comp.summary.trim().is_empty() {
            return Err(format!("{label}: summary must not be empty"));
        }
        validate_layering_map(layers, &label, &comp.layerings)?;
        for exc in &comp.exceptions {
            let exc_label = format!("{label} exception \"{}\"", exc.path);
            validate_layering_map(layers, &exc_label, &exc.layerings)?;
        }
    }
    Ok(())
}

fn io_error(path: &Path, error: &std::io::Error) -> ModelError {
    if error.kind() == std::io::ErrorKind::NotFound {
        ModelError::Missing(path.to_path_buf())
    } else {
        ModelError::Unreadable {
            path: path.to_path_buf(),
            reason: error.to_string(),
        }
    }
}

fn read_json_value(path: &Path) -> Result<serde_json::Value, ModelError> {
    let text = fs::read_to_string(path).map_err(|error| io_error(path, &error))?;
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    fgos_yaml_doc::document::parse(text.as_bytes(), Profile::Tool, &name)
        .and_then(|document| document.to_json())
        .map_err(|refusal| ModelError::Invalid {
            path: path.to_path_buf(),
            reason: refusal.to_string(),
        })
}

/// Reads one model file: the YAML door decides what the text means (a comment is not part of the value), and
/// the typed row is decoded from the document's JSON view. A refusal keeps the file and the door's rule.
fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, ModelError> {
    let value = read_json_value(path)?;
    serde_json::from_value(value).map_err(|error| ModelError::Invalid {
        path: path.to_path_buf(),
        reason: error.to_string(),
    })
}

impl Model {
    /// Loads the model at `dir`, or answers `None` when `dir` is not a directory: a project that has no model
    /// has no authority to ask. A directory that exists but is missing a file is still refused.
    pub fn load_dir_if_present(dir: &Path) -> Result<Option<Self>, ModelError> {
        if !dir.is_dir() {
            return Ok(None);
        }
        Self::load_dir(dir).map(Some)
    }

    /// Loads a model from its directory: `layers.yaml`, `components.yaml`, `contracts.yaml` and
    /// `doors/*.yaml`. Doors are ordered by file name. A `decision-kinds.yaml` file is refused by name:
    /// each component is its own decision scope and names its narrative home in `decisions`.
    pub fn load_dir(dir: &Path) -> Result<Self, ModelError> {
        let layers_path = dir.join("layers.yaml");
        let layers_value = read_json_value(&layers_path)?;
        if let Some(reason) = refuse_old_layers_fields(&layers_value) {
            return Err(ModelError::Invalid {
                path: layers_path,
                reason,
            });
        }
        let layers: Layers =
            serde_json::from_value(layers_value).map_err(|error| ModelError::Invalid {
                path: layers_path.clone(),
                reason: error.to_string(),
            })?;

        let components_path = dir.join("components.yaml");
        let components_value = read_json_value(&components_path)?;
        if let Some(items) = components_value.as_array() {
            for item in items {
                if let Some(reason) = refuse_old_component_fields(item) {
                    return Err(ModelError::Invalid {
                        path: components_path,
                        reason,
                    });
                }
            }
        }
        let components: Vec<Component> =
            serde_json::from_value(components_value).map_err(|error| ModelError::Invalid {
                path: components_path.clone(),
                reason: error.to_string(),
            })?;
        if let Err(reason) = validate_loaded_components(&layers, &components) {
            return Err(ModelError::Invalid {
                path: components_path,
                reason,
            });
        }

        let retired_kinds_path = dir.join("decision-kinds.yaml");
        let leftover_is_empty = retired_kinds_path.exists()
            && read_json_value(&retired_kinds_path)?
                .as_array()
                .is_some_and(Vec::is_empty);
        if retired_kinds_path.exists() && !leftover_is_empty {
            return Err(ModelError::Invalid {
                path: retired_kinds_path,
                reason: "decision-kinds.yaml is retired: each component is its own decision scope; move aliases onto the component's `aliases` and a narrative home that is not its spec into the component's `decisions` field".to_string(),
            });
        }
        let contracts = read(&dir.join("contracts.yaml"))?;
        let doors_dir = dir.join("doors");
        let entries = fs::read_dir(&doors_dir).map_err(|error| io_error(&doors_dir, &error))?;
        let mut files: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
            .collect();
        files.sort();
        let mut doors = Vec::with_capacity(files.len());
        for file in files {
            let mut door: Door = read(&file)?;
            door.slug = file
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default();
            doors.push(door);
        }
        Ok(Self {
            layers,
            components,
            contracts,
            doors,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, name: &str, text: &str) {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn valid_model(dir: &Path) {
        write(
            dir,
            "layers.yaml",
            r#"layerings:
  - id: hexagon
    aliases: []
    questions:
      - Where does code sit?
      - Who declares a port?
    meaning: Ports and adapters role.
    granularity: component with path exceptions
    distinctFrom: stack
    values:
      - name: kernel
        meaning: pure shared core
      - name: infra
        meaning: external adapter
    rules:
      - order-downward
    source: declared
  - id: stack
    aliases: []
    questions:
      - Which tier is built on which?
      - What can it import?
    meaning: Capability stack.
    granularity: component with path exceptions
    distinctFrom: hexagon
    values:
      - name: T2-workspace
        meaning: workspace
      - name: T0-native
        meaning: leaf
    rules:
      - order-downward
    source: declared
domains: []
coverage:
  roots:
    - src/
  ignore: []
"#,
        );
        write(
            dir,
            "components.yaml",
            r#"- id: a
  canonical: a
  aliases: []
  meaning: m
  summary: Summarizes component a in one sentence.
  hexagon: kernel
  stack: T0-native
  paths: []
  exceptions:
    - path: src/a.mjs
      stack: T2-workspace
      reason: moves down later
  owns: []
  mustNotOwn: []
  spec: s
  status: live
"#,
        );
        write(dir, "contracts.yaml", "[]\n");
        write(
            dir,
            "doors/one.yaml",
            r#"job: j
kind: door
severity: low
patterns: []
allowed:
  - x
"#,
        );
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ca-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_model_directory_with_a_decision_kinds_file_is_refused_by_name() {
        let dir = scratch("retired-decision-kinds");
        valid_model(&dir);
        write(&dir, "decision-kinds.yaml", "- slug: old\n");
        let error = Model::load_dir(&dir).unwrap_err().to_string();
        assert!(error.contains("decision-kinds.yaml"), "{error}");
        assert!(error.contains("decisions"), "{error}");
    }

    #[test]
    fn an_empty_leftover_decision_kinds_file_is_ignored() {
        let dir = scratch("empty-decision-kinds");
        valid_model(&dir);
        write(&dir, "decision-kinds.yaml", "[]\n");
        Model::load_dir(&dir).unwrap();
    }

    #[test]
    fn a_valid_model_loads_with_door_slugs_from_file_names() {
        let dir = scratch("valid");
        valid_model(&dir);
        let model = Model::load_dir(&dir).unwrap();
        assert_eq!(model.components.len(), 1);
        assert_eq!(
            model.components[0]
                .layerings
                .get("hexagon")
                .map(String::as_str),
            Some("kernel")
        );
        assert_eq!(
            model.components[0]
                .layerings
                .get("stack")
                .map(String::as_str),
            Some("T0-native")
        );
        let exception = &model.components[0].exceptions[0];
        assert_eq!(exception.path, "src/a.mjs");
        assert_eq!(
            exception.layerings.get("stack").map(String::as_str),
            Some("T2-workspace")
        );
        assert_eq!(exception.reason, "moves down later");
        assert_eq!(model.doors[0].slug, "one");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_comment_in_a_model_file_is_ignored() {
        let dir = scratch("comment");
        valid_model(&dir);
        write(
            &dir,
            "doors/one.yaml",
            r#"# the door that proves a note does not change the row
job: j  # inline notes too
kind: door
severity: low
patterns: []
allowed:
  # a note between items
  - x
"#,
        );
        let model = Model::load_dir(&dir).unwrap();
        assert_eq!(model.doors[0].job, "j");
        match &model.doors[0].allowed[0] {
            DoorPath::Plain(path) => assert_eq!(path, "x"),
            DoorPath::Reasoned(other) => panic!("unexpected reasoned path {other:?}"),
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_component_may_name_its_decisions_home() {
        let row = serde_json::json!({
            "id": "c", "canonical": "c", "aliases": [], "meaning": "m", "summary": "s",
            "hexagon": "kernel", "stack": "T0-native", "orchestration-ring": "none",
            "paths": [], "owns": [], "mustNotOwn": [], "spec": "s", "status": "live",
            "decisions": "docs/x/decisions/"
        });
        let component: Component = serde_json::from_value(row).unwrap();
        assert_eq!(component.decisions.as_deref(), Some("docs/x/decisions/"));
        assert!(!component.layerings.contains_key("decisions"));
    }

    #[test]
    fn an_unknown_field_is_refused() {
        let dir = scratch("unknown");
        valid_model(&dir);
        write(
            &dir,
            "doors/one.yaml",
            "job: j\nkind: door\nseverity: low\npatterns: []\nallowed: []\nsurprise: 1\n",
        );
        let error = Model::load_dir(&dir).unwrap_err();
        assert!(matches!(error, ModelError::Invalid { .. }), "{error}");
        assert!(error.to_string().contains("surprise"), "{error}");

        // A component field no layering declares is refused, and the refusal points to the two-step order.
        write(
            &dir,
            "doors/one.yaml",
            "job: j\nkind: door\nseverity: low\npatterns: []\nallowed: []\n",
        );
        let text = fs::read_to_string(dir.join("components.yaml")).unwrap();
        write(
            &dir,
            "components.yaml",
            &text.replacen("  status:", "  surprise: x\n  status:", 1),
        );
        let error = Model::load_dir(&dir).unwrap_err().to_string();
        assert!(error.contains("surprise"), "{error}");
        assert!(
            error.contains("docs/platform/component-authority/spec.md")
                && error.contains("section 3.3"),
            "{error}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unknown_field_inside_a_layering_is_refused() {
        let dir = scratch("layering-unknown");
        valid_model(&dir);
        write(
            &dir,
            "layers.yaml",
            r#"layerings:
  - id: hexagon
    aliases: []
    questions:
      - q
    meaning: m
    granularity: g
    distinctFrom: d
    values:
      - name: kernel
        meaning: k
    rules: []
    source: declared
    surprise: 1
domains: []
coverage:
  roots: []
  ignore: []
"#,
        );
        let error = Model::load_dir(&dir).unwrap_err();
        assert!(matches!(error, ModelError::Invalid { .. }), "{error}");
        assert!(error.to_string().contains("surprise"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn retired_fields_are_refused_naming_their_replacements() {
        for (old, new, layers_text, comp_text) in [
            (
                "layers",
                "layerings",
                "layers:\n  - kernel\nrules: []\ndomains: []\ntierNames: {}\n",
                None,
            ),
            (
                "tierNames",
                "layerings",
                "layerings: []\ndomains: []\ncoverage:\n  roots: []\n  ignore: []\ntierNames: {}\n",
                None,
            ),
            (
                "tierExceptions",
                "exceptions",
                "layerings: []\ndomains: []\ncoverage:\n  roots: []\n  ignore: []\ntierExceptions: []\n",
                None,
            ),
            (
                "layer",
                "hexagon",
                "",
                Some("- id: a\n  canonical: a\n  aliases: []\n  meaning: m\n  summary: s\n  layer: kernel\n  paths: []\n  owns: []\n  mustNotOwn: []\n  spec: s\n  status: live\n"),
            ),
            (
                "tier",
                "stack",
                "",
                Some("- id: a\n  canonical: a\n  aliases: []\n  meaning: m\n  summary: s\n  tier: 0\n  paths: []\n  owns: []\n  mustNotOwn: []\n  spec: s\n  status: live\n"),
            ),
            (
                "source",
                "paths",
                "",
                Some("- id: a\n  canonical: a\n  aliases: []\n  meaning: m\n  summary: s\n  paths: []\n  owns: []\n  mustNotOwn: []\n  spec: s\n  source: []\n  status: live\n"),
            ),
        ] {
            let dir = scratch(&format!("retired-{old}"));
            valid_model(&dir);
            if let Some(comp) = comp_text {
                write(&dir, "components.yaml", comp);
            } else {
                write(&dir, "layers.yaml", layers_text);
            }
            let error = Model::load_dir(&dir).unwrap_err();
            assert!(matches!(error, ModelError::Invalid { .. }), "{old}: {error}");
            let msg = error.to_string();
            assert!(msg.contains(old) && msg.contains(new), "{old} -> {new}: {msg}");
            let _ = fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn a_yaml_refusal_keeps_the_file_and_the_doors_rule() {
        let dir = scratch("yaml-refusal");
        valid_model(&dir);
        write(&dir, "contracts.yaml", "id: [unclosed\n");
        let error = Model::load_dir(&dir).unwrap_err();
        let ModelError::Invalid { path, reason } = &error else {
            panic!("{error}");
        };
        assert!(path.ends_with("contracts.yaml"), "{error}");
        assert!(reason.contains("syntax-error"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_file_is_refused() {
        let dir = scratch("missing");
        valid_model(&dir);
        fs::remove_file(dir.join("contracts.yaml")).unwrap();
        let error = Model::load_dir(&dir).unwrap_err();
        assert!(matches!(error, ModelError::Missing(_)), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_component_without_summary_or_with_empty_summary_is_refused() {
        let dir = scratch("missing-summary");
        valid_model(&dir);
        write(
            &dir,
            "components.yaml",
            "- id: a\n  canonical: a\n  aliases: []\n  meaning: m\n  hexagon: kernel\n  stack: T0-native\n  paths: []\n  owns: []\n  mustNotOwn: []\n  spec: s\n  status: live\n",
        );
        let error = Model::load_dir(&dir).unwrap_err();
        assert!(matches!(error, ModelError::Invalid { .. }), "{error}");
        assert!(error.to_string().contains("summary"), "{error}");

        write(
            &dir,
            "components.yaml",
            "- id: a\n  canonical: a\n  aliases: []\n  meaning: m\n  summary: \"   \"\n  hexagon: kernel\n  stack: T0-native\n  paths: []\n  owns: []\n  mustNotOwn: []\n  spec: s\n  status: live\n",
        );
        let error = Model::load_dir(&dir).unwrap_err();
        assert!(matches!(error, ModelError::Invalid { .. }), "{error}");
        assert!(error.to_string().contains("summary"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }
}
