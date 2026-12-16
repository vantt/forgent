//! The layering rules over dependency edges: what a file's value of a layering is, the three rule kinds
//! (`order-downward`, `isolation`, `port-wiring`), model coverage, and exceptions that change nothing.
//!
//! The rules are pure over edges and a [`Basis`] (how a file reads as a value of the layering, which component
//! owns it, which contracts are ports). [`Judge`] builds the basis from a loaded [`Model`].

use super::edges::Edge;
use super::tree::Tree;
use crate::authority::model::{Component, Contract, Coverage, Layering, Model};
use serde::Serialize;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

pub const ORDER_DOWNWARD: &str = "order-downward";
pub const ISOLATION: &str = "isolation";
pub const PORT_WIRING: &str = "port-wiring";

/// One edge that breaks one rule of one layering.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Violation {
    pub layering: String,
    pub rule: String,
    pub from: String,
    pub from_value: String,
    pub to: String,
    pub to_value: String,
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{}/{}] {} ({}) -> {} ({})",
            self.layering, self.rule, self.from, self.from_value, self.to, self.to_value
        )
    }
}

/// A rule could not be judged: a file carries a value the layering does not list.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error("{file}: {layering} value \"{value}\" is not in the model")]
    ValueNotInModel {
        file: String,
        layering: String,
        value: String,
    },
    #[error("unknown rule kind \"{0}\"")]
    UnknownRule(String),
}

/// What the rules ask about files: the value of the layering a file reads as, the component that owns it, and
/// the contracts whose `port` an implementer may reach.
pub struct Basis<'a> {
    pub value_of: &'a dyn Fn(&str) -> Option<String>,
    pub component_of: &'a dyn Fn(&str) -> Option<String>,
    pub ports: &'a [Contract],
}

impl Basis<'_> {
    /// Whether `from` implements a port declared at `to`: its component is an implementer of a contract whose
    /// `path` covers `to`.
    fn is_implemented_port(&self, from: &str, to: &str) -> bool {
        if self.ports.is_empty() {
            return false;
        }
        let Some(from_component) = (self.component_of)(from) else {
            return false;
        };
        self.ports.iter().any(|contract| {
            contract.port.as_ref().is_some_and(|port| {
                port.implementers.contains(&from_component)
                    && contract
                        .path
                        .as_deref()
                        .is_some_and(|pattern| path_matches(to, pattern))
            })
        })
    }
}

/// `*` matches within one path segment, `**` across segments; a pattern ending in `/` is a directory prefix and
/// any other a single file.
fn path_matches(file: &str, pattern: &str) -> bool {
    if pattern.contains('*') {
        glob(pattern.as_bytes(), file.as_bytes())
    } else if pattern.ends_with('/') {
        file.starts_with(pattern)
    } else {
        file == pattern
    }
}

fn glob(pattern: &[u8], text: &[u8]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some((b'*', rest)) if rest.first() == Some(&b'*') => {
            let rest = &rest[1..];
            (0..=text.len()).any(|at| glob(rest, &text[at..]))
        }
        Some((b'*', rest)) => {
            let reach = text.iter().position(|b| *b == b'/').unwrap_or(text.len());
            (0..=reach).any(|at| glob(rest, &text[at..]))
        }
        Some((byte, rest)) => text.first() == Some(byte) && glob(rest, &text[1..]),
    }
}

fn violation(
    layering: &Layering,
    rule: &str,
    from: &str,
    from_value: &str,
    to: &str,
    to_value: &str,
) -> Violation {
    Violation {
        layering: layering.id.clone(),
        rule: rule.to_owned(),
        from: from.to_owned(),
        from_value: from_value.to_owned(),
        to: to.to_owned(),
        to_value: to_value.to_owned(),
    }
}

/// `order-downward`: an edge is a violation when the value of `to` stands above the value of `from` in the
/// layering's `values`, unless `from` implements a port declared at `to`. A file with no value is transparent:
/// an edge into it counts as an edge to every valued file it reaches through such files.
pub fn order_downward(
    layering: &Layering,
    edges: &[Edge],
    basis: &Basis,
) -> Result<Vec<Violation>, RuleError> {
    let rank: HashMap<&str, usize> = layering
        .values
        .iter()
        .enumerate()
        .map(|(at, value)| (value.name.as_str(), at))
        .collect();
    let mut outgoing: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in edges {
        outgoing
            .entry(edge.from.as_str())
            .or_default()
            .push(edge.to.as_str());
    }
    let valued_targets = |start: &str| -> Vec<String> {
        let mut found = Vec::new();
        let mut visited: HashSet<&str> = HashSet::new();
        let mut stack = vec![start];
        while let Some(current) = stack.pop() {
            for next in outgoing.get(current).into_iter().flatten() {
                if !visited.insert(next) {
                    continue;
                }
                if (basis.value_of)(next).is_none() {
                    stack.push(next);
                } else {
                    found.push((*next).to_owned());
                }
            }
        }
        found
    };
    let mut expanded: Vec<(&str, String)> = Vec::new();
    for edge in edges {
        if (basis.value_of)(&edge.from).is_none() {
            continue;
        }
        if (basis.value_of)(&edge.to).is_some() {
            expanded.push((edge.from.as_str(), edge.to.clone()));
        } else {
            for target in valued_targets(&edge.to) {
                expanded.push((edge.from.as_str(), target));
            }
        }
    }
    let mut violations = Vec::new();
    for (from, to) in expanded {
        let from_value = (basis.value_of)(from).unwrap_or_default();
        let to_value = (basis.value_of)(&to).unwrap_or_default();
        let missing = |file: &str, value: &str| RuleError::ValueNotInModel {
            file: file.to_owned(),
            layering: layering.id.clone(),
            value: value.to_owned(),
        };
        let from_rank = *rank
            .get(from_value.as_str())
            .ok_or_else(|| missing(from, &from_value))?;
        let to_rank = *rank
            .get(to_value.as_str())
            .ok_or_else(|| missing(&to, &to_value))?;
        if to_rank < from_rank && !basis.is_implemented_port(from, &to) {
            violations.push(violation(
                layering,
                ORDER_DOWNWARD,
                from,
                &from_value,
                &to,
                &to_value,
            ));
        }
    }
    Ok(violations)
}

/// `isolation`: the shared value (the first of `values`, e.g. `core`) may not depend on an isolated unit
/// (`domain:<name>`), and two different isolated units may not touch each other.
pub fn isolation(layering: &Layering, edges: &[Edge], basis: &Basis) -> Vec<Violation> {
    let Some(shared) = layering.values.first().map(|v| v.name.as_str()) else {
        return Vec::new();
    };
    edges
        .iter()
        .filter_map(|edge| {
            let from_value = (basis.value_of)(&edge.from)?;
            let to_value = (basis.value_of)(&edge.to)?;
            let from_shared = from_value == shared;
            let to_shared = to_value == shared;
            ((from_shared && !to_shared) || (!from_shared && !to_shared && from_value != to_value))
                .then(|| {
                    violation(
                        layering,
                        ISOLATION,
                        &edge.from,
                        &from_value,
                        &edge.to,
                        &to_value,
                    )
                })
        })
        .collect()
}

/// `port-wiring`: the second value of the layering is the adapter ring (in `hexagon`, `infra`, right inside
/// `entry`, the one value above it that wires an adapter to a port). An adapter may depend on any value below the
/// one that follows it, but reaches that next value (in `hexagon`, `use-case`, where ports are declared) only
/// through a port contract whose `implementers` names its component and whose `path` covers the file (the port
/// and its argument and return types). Every other edge is `order-downward`'s alone, so no edge counts twice.
pub fn port_wiring(layering: &Layering, edges: &[Edge], basis: &Basis) -> Vec<Violation> {
    let (Some(adapter), Some(ports)) = (
        layering.values.get(1).map(|v| v.name.as_str()),
        layering.values.get(2).map(|v| v.name.as_str()),
    ) else {
        return Vec::new();
    };
    edges
        .iter()
        .filter_map(|edge| {
            let from_value = (basis.value_of)(&edge.from)?;
            let to_value = (basis.value_of)(&edge.to)?;
            let breaks = from_value == adapter
                && to_value == ports
                && !basis.is_implemented_port(&edge.from, &edge.to);
            breaks.then(|| {
                violation(
                    layering,
                    PORT_WIRING,
                    &edge.from,
                    &from_value,
                    &edge.to,
                    &to_value,
                )
            })
        })
        .collect()
}

/// The violations of one rule kind of `layering` over `edges`.
pub fn check_rule(
    rule: &str,
    layering: &Layering,
    edges: &[Edge],
    basis: &Basis,
) -> Result<Vec<Violation>, RuleError> {
    match rule {
        ORDER_DOWNWARD => order_downward(layering, edges, basis),
        ISOLATION => Ok(isolation(layering, edges, basis)),
        PORT_WIRING => Ok(port_wiring(layering, edges, basis)),
        other => Err(RuleError::UnknownRule(other.to_owned())),
    }
}

/// Who owns a file: the component whose `paths` entry is the longest prefix of it.
#[derive(Debug, Clone)]
pub enum Owner<'a> {
    None,
    One(&'a Component),
    /// Several components claim the same longest prefix.
    Ambiguous(Vec<&'a str>),
}

impl<'a> Owner<'a> {
    pub fn component(&self) -> Option<&'a Component> {
        match self {
            Owner::One(component) => Some(component),
            _ => None,
        }
    }
}

/// The owner of `file` among `components`: the longest `paths` prefix wins (a path ending in `/` is a
/// directory, any other a single file).
pub fn owner_of<'a>(file: &str, components: &'a [Component]) -> Owner<'a> {
    let mut best: Option<usize> = None;
    let mut candidates: Vec<&'a Component> = Vec::new();
    for component in components {
        for path in &component.paths {
            let hit = if path.ends_with('/') {
                file.starts_with(path.as_str())
            } else {
                file == path
            };
            if !hit {
                continue;
            }
            match best {
                Some(len) if path.len() < len => {}
                Some(len) if path.len() == len => {
                    if !candidates.iter().any(|c| c.id == component.id) {
                        candidates.push(component);
                    }
                }
                _ => {
                    best = Some(path.len());
                    candidates = vec![component];
                }
            }
        }
    }
    match candidates.as_slice() {
        [] => Owner::None,
        [one] => Owner::One(one),
        many => Owner::Ambiguous(many.iter().map(|c| c.id.as_str()).collect()),
    }
}

/// The value of `layering` for `file`: a `fromPaths` layering reads it from the path (`domain:<name>` under
/// `domains/<name>/`, otherwise `core`); a declared one from the longest-prefix exception of the owning
/// component, else the component's own value; `None` when no component owns the file.
pub fn layering_value_for_file(
    file: &str,
    layering: &Layering,
    components: &[Component],
) -> Option<String> {
    if layering.source == "fromPaths" {
        return Some(from_paths_value(file));
    }
    let component = owner_of(file, components).component()?;
    declared_value(file, layering, component)
}

fn from_paths_value(file: &str) -> String {
    match file.strip_prefix("domains/") {
        Some(rest) => match rest.split('/').next().filter(|name| !name.is_empty()) {
            Some(name) => format!("domain:{name}"),
            None => "domain".to_owned(),
        },
        None => "core".to_owned(),
    }
}

fn declared_value(file: &str, layering: &Layering, component: &Component) -> Option<String> {
    let mut chosen: Option<(usize, &str)> = None;
    for exception in &component.exceptions {
        let Some(value) = exception.layerings.get(&layering.id) else {
            continue;
        };
        let hit = if exception.path.ends_with('/') {
            file.starts_with(exception.path.as_str())
        } else {
            file == exception.path
        };
        if hit && chosen.is_none_or(|(len, _)| exception.path.len() > len) {
            chosen = Some((exception.path.len(), value));
        }
    }
    chosen
        .map(|(_, value)| value.to_owned())
        .or_else(|| component.layerings.get(&layering.id).cloned())
}

/// The files no component owns and the files several components claim.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoverageGaps {
    pub unowned: Vec<String>,
    /// One message per file, naming the claimants.
    pub ambiguous: Vec<String>,
}

/// Every file of `files` must have exactly one owner.
pub fn check_model_coverage(files: &[String], components: &[Component]) -> CoverageGaps {
    let mut gaps = CoverageGaps::default();
    for file in files {
        match owner_of(file, components) {
            Owner::One(_) => {}
            Owner::None => gaps.unowned.push(file.clone()),
            Owner::Ambiguous(ids) => gaps.ambiguous.push(format!(
                "Multiple components claiming same longest prefix for \"{file}\": {}",
                ids.join(", ")
            )),
        }
    }
    gaps
}

/// A claim of the model the code contradicts: a problem `code` and what it says.
pub type ClaimGap = (&'static str, String);

fn under_path(file: &str, path: &str) -> bool {
    if path.ends_with('/') {
        file.starts_with(path)
    } else {
        file == path
    }
}

fn owns_file(component: &Component, file: &str) -> bool {
    component.paths.iter().any(|path| under_path(file, path))
}

/// Status against code: a `live` component needs a covered file under its `paths`, a contract it provides or a
/// door it owns; a `designed` or `planned` one must have no covered file under its `paths`. `files` are the
/// covered files of the tree.
pub fn check_status_claims(files: &[String], model: &Model) -> Vec<ClaimGap> {
    let mut gaps = Vec::new();
    for component in &model.components {
        let code = files.iter().find(|file| owns_file(component, file));
        match (component.status.as_str(), code) {
            ("live", None) => {
                let provides = model.contracts.iter().any(|c| c.provider == component.id);
                let door = model
                    .doors
                    .iter()
                    .any(|d| d.owner.as_deref() == Some(component.id.as_str()));
                if !provides && !door {
                    gaps.push((
                        "status-without-code",
                        format!(
                            "{}: status is live but no covered file lies under its paths and it provides no contract and owns no door",
                            component.id
                        ),
                    ));
                }
            }
            ("designed" | "planned", Some(file)) => gaps.push((
                "code-without-live-status",
                format!(
                    "{}: status is {} but {file} lies under its paths",
                    component.id, component.status
                ),
            )),
            _ => {}
        }
    }
    gaps
}

/// Consumers against code: each consumer of a `live` contract has an edge from a file under its `paths` into
/// a file under the provider's `paths`, or a file under its `paths` that names the contract `path` as text.
/// `listed` are the tracked files of the tree, `edges` its dependency edges.
pub fn check_consumer_claims(
    listed: &[String],
    edges: &[Edge],
    model: &Model,
    tree: &dyn Tree,
) -> Vec<ClaimGap> {
    let mut gaps = Vec::new();
    for contract in model.contracts.iter().filter(|c| c.status == "live") {
        let Some(provider) = model.components.iter().find(|c| c.id == contract.provider) else {
            continue;
        };
        for consumer_id in contract.consumers.iter().filter(|id| **id != provider.id) {
            let Some(consumer) = model.components.iter().find(|c| c.id == *consumer_id) else {
                continue;
            };
            let edge = edges
                .iter()
                .any(|e| owns_file(consumer, &e.from) && owns_file(provider, &e.to));
            let names_path = || {
                contract.path.as_deref().is_some_and(|path| {
                    listed
                        .iter()
                        .filter(|file| owns_file(consumer, file))
                        .any(|file| tree.read(file).is_some_and(|text| text.contains(path)))
                })
            };
            if !edge && !names_path() {
                gaps.push((
                    "consumer-without-edge",
                    format!(
                        "{}: consumer {} has no import or crate dependency into {} and names no contract path",
                        contract.id, consumer.id, provider.id
                    ),
                ));
            }
        }
    }
    gaps
}

/// Whether an exception giving `value` of layering `layering` to `path` changes nothing: the component that
/// owns `path` already gives that value.
pub fn exception_changes_nothing(
    layering: &str,
    path: &str,
    value: &str,
    components: &[Component],
) -> bool {
    owner_of(path, components)
        .component()
        .and_then(|owner| owner.layerings.get(layering))
        .is_some_and(|base| base == value)
}

/// The text naming an exception that changes nothing and must be dropped.
pub fn changes_nothing_text(layering: &str, path: &str, value: &str) -> String {
    format!("[{layering}] {path}: its component already gives {value}, drop it from exceptions")
}

/// Exceptions that give `layering` the value the owning component of their path already gives, as text: such
/// a line changes nothing and must be dropped.
pub fn exceptions_changing_nothing(layering: &Layering, components: &[Component]) -> Vec<String> {
    let mut useless = Vec::new();
    for component in components {
        for exception in &component.exceptions {
            let Some(value) = exception.layerings.get(&layering.id) else {
                continue;
            };
            if exception_changes_nothing(&layering.id, &exception.path, value, components) {
                useless.push(changes_nothing_text(&layering.id, &exception.path, value));
            }
        }
    }
    useless
}

/// Whether `file` lies under a coverage root and outside every ignored path.
pub fn is_covered(file: &str, coverage: &Coverage) -> bool {
    let under = |entry: &String| {
        if entry.ends_with('/') {
            file.starts_with(entry.as_str())
        } else {
            file.starts_with(&format!("{entry}/"))
        }
    };
    coverage.roots.iter().any(under)
        && !coverage.ignore.iter().any(|ignored| {
            if ignored.ends_with('/') {
                file.starts_with(ignored.as_str())
            } else {
                file == ignored
            }
        })
}

/// The rules over a loaded model: owners are memoised, so a whole tree of edges is judged in one pass.
pub struct Judge<'a> {
    model: &'a Model,
    owners: RefCell<HashMap<String, Option<usize>>>,
}

impl<'a> Judge<'a> {
    pub fn new(model: &'a Model) -> Self {
        Self {
            model,
            owners: RefCell::new(HashMap::new()),
        }
    }

    pub fn model(&self) -> &'a Model {
        self.model
    }

    fn owner_index(&self, file: &str) -> Option<usize> {
        if let Some(found) = self.owners.borrow().get(file) {
            return *found;
        }
        let owner = owner_of(file, &self.model.components)
            .component()
            .and_then(|c| self.model.components.iter().position(|x| x.id == c.id));
        self.owners.borrow_mut().insert(file.to_owned(), owner);
        owner
    }

    /// The component that owns `file`, when exactly one does.
    pub fn component(&self, file: &str) -> Option<&'a Component> {
        self.owner_index(file).map(|at| &self.model.components[at])
    }

    /// The value of `layering` for `file`.
    pub fn value(&self, layering: &Layering, file: &str) -> Option<String> {
        if layering.source == "fromPaths" {
            return Some(from_paths_value(file));
        }
        declared_value(file, layering, self.component(file)?)
    }

    /// Every rule of `layering` over `edges`.
    pub fn violations(
        &self,
        layering: &Layering,
        edges: &[Edge],
    ) -> Result<Vec<Violation>, RuleError> {
        let value_of = |file: &str| self.value(layering, file);
        let component_of = |file: &str| self.component(file).map(|c| c.id.clone());
        let basis = Basis {
            value_of: &value_of,
            component_of: &component_of,
            ports: &self.model.contracts,
        };
        let mut found = Vec::new();
        for rule in &layering.rules {
            found.extend(check_rule(rule, layering, edges, &basis)?);
        }
        Ok(found)
    }
}
