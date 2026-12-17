//! The score of an `--all` run: the counts a release scan records, and the comparison with the previous one.
//!
//! A measure is derived from a [`Report`] only; it carries counts, never file lists, so recording one is cheap
//! and two measures compare by number.

use super::rules::{owner_of, Owner};
use super::run::{Report, RuleCount};
use crate::authority::model::Model;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Component whose files no component owns, in the per-component counts.
pub const UNOWNED_COMPONENT: &str = "(unowned)";

/// What one `--all` run measured.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measure {
    pub files: usize,
    pub violations: usize,
    pub unchecked: usize,
    pub exceptions: usize,
    /// Exception lines that change nothing: the file already has that value without them.
    pub exceptions_changing_nothing: usize,
    pub unowned: usize,
    pub ambiguous: usize,
    pub by_rule: Vec<RuleCount>,
    /// Violations by the component that owns the importing file.
    pub by_component: BTreeMap<String, usize>,
}

/// One count that grew between two measures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rise {
    /// `violations`, `unchecked`, `exceptions`, `unowned`, `ambiguous`, `rule <layering>/<rule>` or
    /// `component <id>`.
    pub name: String,
    pub before: usize,
    pub after: usize,
}

impl std::fmt::Display for Rise {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} -> {}", self.name, self.before, self.after)
    }
}

impl Measure {
    /// The measure of an `--all` report over `model`.
    pub fn of(model: &Model, report: &Report) -> Self {
        let mut by_component: BTreeMap<String, usize> = BTreeMap::new();
        for finding in &report.violations {
            let id = match owner_of(&finding.violation.from, &model.components) {
                Owner::One(component) => component.id.clone(),
                _ => UNOWNED_COMPONENT.to_owned(),
            };
            *by_component.entry(id).or_default() += 1;
        }
        Self {
            files: report.counts.files,
            violations: report.counts.violations,
            unchecked: report.counts.unchecked,
            exceptions: report.counts.exceptions,
            exceptions_changing_nothing: report
                .exceptions
                .iter()
                .filter(|line| line.changes_nothing)
                .count(),
            unowned: report.counts.unowned,
            ambiguous: report.counts.ambiguous,
            by_rule: report.counts.by_rule.clone(),
            by_component,
        }
    }

    /// Every count that is higher here than in `previous`, in a fixed order. A rule or component the previous
    /// measure did not list counts from zero.
    pub fn rises_over(&self, previous: &Measure) -> Vec<Rise> {
        let mut rises = Vec::new();
        let mut note = |name: String, before: usize, after: usize| {
            if after > before {
                rises.push(Rise {
                    name,
                    before,
                    after,
                });
            }
        };
        note("violations".into(), previous.violations, self.violations);
        note("unchecked".into(), previous.unchecked, self.unchecked);
        note("exceptions".into(), previous.exceptions, self.exceptions);
        note("unowned".into(), previous.unowned, self.unowned);
        note("ambiguous".into(), previous.ambiguous, self.ambiguous);
        for rule in &self.by_rule {
            let before = previous
                .by_rule
                .iter()
                .find(|r| r.layering == rule.layering && r.rule == rule.rule)
                .map_or(0, |r| r.violations);
            note(
                format!("rule {}/{}", rule.layering, rule.rule),
                before,
                rule.violations,
            );
        }
        for (id, after) in &self.by_component {
            let before = previous.by_component.get(id).copied().unwrap_or(0);
            note(format!("component {id}"), before, *after);
        }
        rises
    }

    /// The `n` components with the most violations, most first, ties by id; components with none are left out.
    pub fn top_components(&self, n: usize) -> Vec<(&str, usize)> {
        let mut ranked: Vec<(&str, usize)> = self
            .by_component
            .iter()
            .map(|(id, count)| (id.as_str(), *count))
            .filter(|(_, count)| *count > 0)
            .collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        ranked.truncate(n);
        ranked
    }
}
