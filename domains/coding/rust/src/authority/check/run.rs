//! The three ways to run the check, one result shape.
//!
//! `check_all` judges every covered file of one tree; `check_diff` judges the edges a change adds against the
//! tree it started from; `check_plan` judges the placements a plan declares for code that does not exist yet.
//! Reading trees (a directory, a git commit) and the backlog belong to the caller, behind [`Tree`] and
//! [`BacklogRows`].

use super::domain_scope::DomainScopeReader;
use super::edges::{covered_files, read_edges, Edge, EdgeKind, EdgeReader, EdgeSet};
use super::rules::{
    changes_nothing_text, check_model_coverage, check_rule, exception_changes_nothing, is_covered,
    owner_of, Basis, Judge, Owner, RuleError, Violation,
};
use super::tree::Tree;
use crate::authority::model::{
    check_component_ring_stack_order, Component, Exception, Layering, Model,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The directory of shared JavaScript outside the coverage roots whose files are still read for domain
/// coupling: shared code must never name a business domain.
const SHARED_CORE_DIR: &str = "core/";

/// The backlog, asked whether a row exists.
pub trait BacklogRows {
    fn exists(&self, row_id: &str) -> bool;
}

/// One tree and the files it tracks.
pub struct Side<'a> {
    pub tree: &'a dyn Tree,
    pub listed: &'a [String],
}

/// How a violation stands against the change that is being judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// A whole-tree run: the violation exists, nothing says since when.
    Found,
    /// The change adds it; it refuses the change.
    New,
    /// The base tree has it too and the change touches its file; reported only.
    Old,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    #[serde(flatten)]
    pub violation: Violation,
    pub status: Status,
}

/// One `exceptions` line of one component, one layering value of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExceptionLine {
    pub path: String,
    pub layering: String,
    pub value: String,
    pub component: String,
    pub reason: String,
    /// The backlog row the reason names, when it names one.
    pub row: Option<String>,
    /// The owning component already gives this value, so the line should be dropped.
    pub changes_nothing: bool,
}

/// A failure that is not a layering violation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub code: String,
    pub detail: String,
}

impl Problem {
    fn new(code: &str, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleCount {
    pub layering: String,
    pub rule: String,
    pub violations: usize,
    pub files: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    /// Covered files read.
    pub files: usize,
    /// Dependency edges read.
    pub edges: usize,
    /// Violations of the tree judged, listed or not.
    pub violations: usize,
    pub new: usize,
    pub old: usize,
    pub unchecked: usize,
    pub exceptions: usize,
    pub unowned: usize,
    pub ambiguous: usize,
    pub by_rule: Vec<RuleCount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub mode: &'static str,
    pub ok: bool,
    pub violations: Vec<Finding>,
    /// Covered files of a source language no reader reads.
    pub unchecked: Vec<String>,
    pub exceptions: Vec<ExceptionLine>,
    pub problems: Vec<Problem>,
    pub counts: Counts,
}

impl Report {
    /// The report as lines for a person or a gate log: a `land-report: exception ...` line for each new valid
    /// exception, then one line per violation and per problem.
    pub fn text(&self) -> String {
        let mut lines = Vec::new();
        if self.mode == "diff" {
            for line in &self.exceptions {
                if let Some(row) = &line.row {
                    lines.push(format!(
                        "land-report: exception {} {}={} ({row})",
                        line.path, line.layering, line.value
                    ));
                }
            }
        }
        for finding in &self.violations {
            let tag = match finding.status {
                Status::Found => "",
                Status::New => " (new)",
                Status::Old => " (old, report only)",
            };
            lines.push(format!("{}{tag}", finding.violation));
        }
        for problem in &self.problems {
            lines.push(format!("[{}] {}", problem.code, problem.detail));
        }
        let verdict = if self.ok { "ok" } else { "refused" };
        lines.push(format!(
            "authority check {}: {verdict}; {} violation(s) ({} new, {} old), {} problem(s), {} covered file(s)",
            self.mode,
            self.counts.violations,
            self.counts.new,
            self.counts.old,
            self.problems.len(),
            self.counts.files,
        ));
        format!("{}\n", lines.join("\n"))
    }
}

/// The edges of one tree: the covered files are read by every reader; the domain-scope reader also reads the
/// shared core directory outside the roots.
pub fn tree_edges(tree: &dyn Tree, listed: &[String], model: &Model) -> (Vec<String>, EdgeSet) {
    let files = covered_files(listed, &model.layers.coverage);
    let mut set = read_edges(tree, &files, &model.layers.domains);
    let mut scope_files = files.clone();
    scope_files.extend(
        listed
            .iter()
            .filter(|f| f.starts_with(SHARED_CORE_DIR) && f.ends_with(".mjs"))
            .cloned(),
    );
    scope_files.sort();
    scope_files.dedup();
    set.domain_scope =
        DomainScopeReader::new(model.layers.domains.clone()).edges(tree, &scope_files);
    (files, set)
}

/// The edges a layering is judged over: the domain-scope edges for a `fromPaths` layering, every code edge
/// otherwise.
fn family(layering: &Layering, set: &EdgeSet) -> Vec<Edge> {
    if layering.source == "fromPaths" {
        set.of(EdgeKind::DomainScope).to_vec()
    } else {
        set.node
            .iter()
            .chain(&set.rust)
            .chain(&set.cargo)
            .cloned()
            .collect()
    }
}

fn judge_all(judge: &Judge, set: &EdgeSet) -> Result<Vec<Violation>, RuleError> {
    let mut found = Vec::new();
    for layering in &judge.model().layers.layerings {
        found.extend(judge.violations(layering, &family(layering, set))?);
    }
    Ok(found)
}

fn by_rule(model: &Model, violations: &[Violation]) -> Vec<RuleCount> {
    let mut counts = Vec::new();
    for layering in &model.layers.layerings {
        for rule in &layering.rules {
            let hits: Vec<&Violation> = violations
                .iter()
                .filter(|v| v.layering == layering.id && &v.rule == rule)
                .collect();
            counts.push(RuleCount {
                layering: layering.id.clone(),
                rule: rule.clone(),
                violations: hits.len(),
                files: hits
                    .iter()
                    .map(|v| v.from.as_str())
                    .collect::<HashSet<_>>()
                    .len(),
            });
        }
    }
    counts
}

fn exception_lines(model: &Model, only: Option<&HashSet<ExceptionKey>>) -> Vec<ExceptionLine> {
    let changes_nothing = |path: &str, layering: &str, value: &str| {
        exception_changes_nothing(layering, path, value, &model.components)
    };
    let mut lines = Vec::new();
    for component in &model.components {
        for exception in &component.exceptions {
            if only.is_some_and(|keys| !keys.contains(&exception_key(exception))) {
                continue;
            }
            let row = reason_rows(&exception.reason).into_iter().next();
            for (layering, value) in &exception.layerings {
                lines.push(ExceptionLine {
                    path: exception.path.clone(),
                    layering: layering.clone(),
                    value: value.clone(),
                    component: component.id.clone(),
                    reason: exception.reason.clone(),
                    row: row.clone(),
                    changes_nothing: changes_nothing(&exception.path, layering, value),
                });
            }
        }
    }
    lines
}

type ExceptionKey = (String, Vec<(String, String)>);

/// What makes an `exceptions` line the same line: its path and the layering values it gives; its reason may
/// be reworded.
fn exception_key(exception: &Exception) -> ExceptionKey {
    (
        exception.path.clone(),
        exception
            .layerings
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    )
}

/// The backlog row ids a reason names: words starting `p-`.
fn reason_rows(reason: &str) -> Vec<String> {
    reason
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .map(|word| word.trim_end_matches('-'))
        .filter(|word| word.len() > 2 && word.starts_with("p-"))
        .map(str::to_owned)
        .collect()
}

/// The problems of the model's claims against one tree: status and contract consumers.
fn claim_problems(
    tree: &dyn Tree,
    listed: &[String],
    files: &[String],
    set: &EdgeSet,
    model: &Model,
) -> Vec<Problem> {
    let edges: Vec<Edge> = set.all().cloned().collect();
    super::rules::check_status_claims(files, model)
        .into_iter()
        .chain(super::rules::check_consumer_claims(
            listed, &edges, model, tree,
        ))
        .map(|(code, detail)| Problem::new(code, detail))
        .collect()
}

fn coverage_problems(gaps: super::rules::CoverageGaps) -> Vec<Problem> {
    gaps.unowned
        .into_iter()
        .map(|file| {
            Problem::new(
                "unowned-file",
                format!("{file}: no component of the model owns it"),
            )
        })
        .chain(
            gaps.ambiguous
                .into_iter()
                .map(|message| Problem::new("ambiguous-owner", message)),
        )
        .collect()
}

/// What a run found, before it is counted into a [`Report`].
#[derive(Default)]
struct Found {
    violations: Vec<Finding>,
    unchecked: Vec<String>,
    exceptions: Vec<ExceptionLine>,
    problems: Vec<Problem>,
    files: usize,
    edges: usize,
    unowned: usize,
    ambiguous: usize,
}

fn finish(mode: &'static str, model: &Model, all_violations: &[Violation], found: Found) -> Report {
    let Found {
        violations,
        unchecked,
        exceptions,
        problems,
        files,
        edges,
        unowned,
        ambiguous,
    } = found;
    let new = violations
        .iter()
        .filter(|f| f.status == Status::New)
        .count();
    let old = violations
        .iter()
        .filter(|f| f.status == Status::Old)
        .count();
    let fails = !problems.is_empty() || (mode != "all" && new > 0);
    Report {
        mode,
        ok: !fails,
        counts: Counts {
            files,
            edges,
            violations: all_violations.len(),
            new,
            old,
            unchecked: unchecked.len(),
            exceptions: exceptions.len(),
            unowned,
            ambiguous,
            by_rule: by_rule(model, all_violations),
        },
        violations,
        unchecked,
        exceptions,
        problems,
    }
}

/// `--all`: every covered file of `side`. Violations and exception lines (each says whether it changes nothing)
/// are reported and counted, they do not fail the run; a file without exactly one owner does.
pub fn check_all(model: &Model, side: &Side) -> Result<Report, RuleError> {
    let judge = Judge::new(model);
    let (files, set) = tree_edges(side.tree, side.listed, model);
    let violations = judge_all(&judge, &set)?;
    let gaps = check_model_coverage(&files, &model.components);
    let counts = (gaps.unowned.len(), gaps.ambiguous.len());
    let mut problems = coverage_problems(gaps);
    problems.extend(claim_problems(side.tree, side.listed, &files, &set, model));
    let edges = set.all().count();
    let findings = violations
        .iter()
        .cloned()
        .map(|violation| Finding {
            violation,
            status: Status::Found,
        })
        .collect();
    Ok(finish(
        "all",
        model,
        &violations,
        Found {
            violations: findings,
            unchecked: set.unchecked,
            exceptions: exception_lines(model, None),
            problems,
            files: files.len(),
            edges,
            unowned: counts.0,
            ambiguous: counts.1,
        },
    ))
}

/// What a change did to the checkout, as git reports it.
pub struct Change<'a> {
    /// Each rename as `(old path, new path)`.
    pub renames: &'a [(String, String)],
    /// Every path the change touches, new paths of renames included.
    pub touched: &'a [String],
}

pub struct DiffInput<'a> {
    pub head_model: &'a Model,
    /// The model at the base, when the base has one; without it every `exceptions` line counts as new.
    pub base_model: Option<&'a Model>,
    pub head: Side<'a>,
    pub base: Side<'a>,
    pub change: Change<'a>,
    pub backlog: &'a dyn BacklogRows,
}

fn mapped_edges(set: &EdgeSet, renames: &HashMap<&str, &str>) -> EdgeSet {
    let map = |edges: &[Edge]| -> Vec<Edge> {
        edges
            .iter()
            .map(|e| {
                Edge::new(
                    *renames.get(e.from.as_str()).unwrap_or(&e.from.as_str()),
                    *renames.get(e.to.as_str()).unwrap_or(&e.to.as_str()),
                )
            })
            .collect()
    };
    EdgeSet {
        node: map(&set.node),
        rust: map(&set.rust),
        cargo: map(&set.cargo),
        domain_scope: map(&set.domain_scope),
        unchecked: Vec::new(),
    }
}

/// `--diff`: the head tree against the base tree, both judged by the head model. A violation the base does not
/// have (after the renames git reports) is new and refuses the change; one the base has stays old, listed when
/// its file is touched. A new `exceptions` line needs a reason that names an existing backlog row.
pub fn check_diff(input: &DiffInput) -> Result<Report, RuleError> {
    let model = input.head_model;
    let judge = Judge::new(model);
    let (files, head_set) = tree_edges(input.head.tree, input.head.listed, model);
    let head_violations = judge_all(&judge, &head_set)?;

    // The base tree is read through the head model's coverage, so a widened coverage does not turn old code new.
    let (_, base_set) = tree_edges(input.base.tree, input.base.listed, model);
    let renames: HashMap<&str, &str> = input
        .change
        .renames
        .iter()
        .map(|(old, new)| (old.as_str(), new.as_str()))
        .collect();
    let base_violations: HashSet<Violation> =
        judge_all(&judge, &mapped_edges(&base_set, &renames))?
            .into_iter()
            .collect();

    let touched: HashSet<&str> = input.change.touched.iter().map(String::as_str).collect();
    let mut findings = Vec::new();
    for violation in &head_violations {
        if !base_violations.contains(violation) {
            findings.push(Finding {
                violation: violation.clone(),
                status: Status::New,
            });
        } else if touched.contains(violation.from.as_str()) {
            findings.push(Finding {
                violation: violation.clone(),
                status: Status::Old,
            });
        }
    }

    // Files the change adds must each have one owner; old gaps are not this change's.
    let base_listed: HashSet<&str> = input.base.listed.iter().map(String::as_str).collect();
    let added: Vec<String> = files
        .iter()
        .filter(|f| !base_listed.contains(f.as_str()))
        .cloned()
        .collect();
    let gaps = check_model_coverage(&added, &model.components);
    let gap_counts = (gaps.unowned.len(), gaps.ambiguous.len());
    let mut problems = coverage_problems(gaps);

    // A claim the code contradicts is this change's when the base tree did not contradict it already.
    let (base_files, _) = (covered_files(input.base.listed, &model.layers.coverage), ());
    let base_claims: HashSet<String> = claim_problems(
        input.base.tree,
        input.base.listed,
        &base_files,
        &base_set,
        model,
    )
    .into_iter()
    .map(|p| p.detail)
    .collect();
    problems.extend(
        claim_problems(input.head.tree, input.head.listed, &files, &head_set, model)
            .into_iter()
            .filter(|p| !base_claims.contains(&p.detail)),
    );

    let base_keys: HashSet<ExceptionKey> = input
        .base_model
        .map(|m| {
            m.components
                .iter()
                .flat_map(|c| c.exceptions.iter().map(exception_key))
                .collect()
        })
        .unwrap_or_default();
    let new_keys: HashSet<ExceptionKey> = model
        .components
        .iter()
        .flat_map(|c| c.exceptions.iter().map(exception_key))
        .filter(|key| !base_keys.contains(key))
        .collect();
    for component in &model.components {
        for exception in component
            .exceptions
            .iter()
            .filter(|e| new_keys.contains(&exception_key(e)))
        {
            problems.extend(judge_new_exception(&component.id, exception, input.backlog));
        }
    }
    let exceptions = exception_lines(model, Some(&new_keys));
    problems.extend(
        exceptions
            .iter()
            .filter(|line| line.changes_nothing)
            .map(|line| {
                Problem::new(
                    "exception-changes-nothing",
                    changes_nothing_text(&line.layering, &line.path, &line.value),
                )
            }),
    );
    let unchecked: Vec<String> = head_set
        .unchecked
        .iter()
        .filter(|f| touched.contains(f.as_str()))
        .cloned()
        .collect();
    let edges = head_set.all().count();
    Ok(finish(
        "diff",
        model,
        &head_violations,
        Found {
            violations: findings,
            unchecked,
            exceptions,
            problems,
            files: files.len(),
            edges,
            unowned: gap_counts.0,
            ambiguous: gap_counts.1,
        },
    ))
}

fn judge_new_exception(
    component: &str,
    exception: &Exception,
    backlog: &dyn BacklogRows,
) -> Vec<Problem> {
    let subject = format!("{} ({component}): new exceptions line", exception.path);
    if exception.reason.trim().is_empty() {
        return vec![Problem::new(
            "exception-no-reason",
            format!("{subject} has no reason; say why the file departs and name the backlog row that removes it"),
        )];
    }
    let rows = reason_rows(&exception.reason);
    if rows.is_empty() {
        return vec![Problem::new(
            "exception-no-row",
            format!("{subject} names no backlog row (p-...) in its reason; open the row that removes the exception and name it"),
        )];
    }
    if rows.iter().any(|row| backlog.exists(row)) {
        return Vec::new();
    }
    vec![Problem::new(
        "exception-row-unknown",
        format!(
            "{subject} names {} but the backlog has no such row",
            rows.join(", ")
        ),
    )]
}

/// One placement a plan declares for code that does not exist yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PlanRow {
    /// Where the new code will live, repository-relative.
    pub path: String,
    /// The existing component that will own it.
    #[serde(default)]
    pub component: Option<String>,
    /// Values of declared layerings that depart from the component's for this path.
    #[serde(default)]
    pub layerings: BTreeMap<String, String>,
    /// Files the new code is expected to depend on.
    #[serde(default)]
    pub uses: Vec<String>,
}

fn plan_path_problem(path: &str) -> Option<&'static str> {
    (path.is_empty() || path.starts_with('/') || path.split('/').any(|s| s == ".." || s.is_empty()))
        .then_some("a repository-relative path without empty or `..` segments")
}

/// The component a row places its path under, the declared layering values the row gives it, with the rest read
/// from the component.
struct Placements<'a> {
    judge: Judge<'a>,
    rows: HashMap<&'a str, &'a PlanRow>,
}

impl<'a> Placements<'a> {
    /// The component a row names, else the one the model gives the path.
    fn component(&self, file: &str) -> Option<&'a Component> {
        let named = self.rows.get(file).and_then(|row| row.component.as_ref());
        match named {
            Some(id) => self.judge.model().components.iter().find(|c| &c.id == id),
            None => self.judge.component(file),
        }
    }

    fn value(&self, layering: &Layering, file: &str) -> Option<String> {
        if let Some(value) = self
            .rows
            .get(file)
            .and_then(|row| row.layerings.get(&layering.id))
        {
            return Some(value.clone());
        }
        let named = self
            .rows
            .get(file)
            .is_some_and(|row| row.component.is_some());
        if named {
            self.component(file)
                .and_then(|c| c.layerings.get(&layering.id).cloned())
        } else {
            self.judge.value(layering, file)
        }
    }
}

/// `--plan`: the placements of a plan. A layering or value the model does not list, a value that puts
/// `orchestration-ring` against `stack` along the component's edges, a path no component will own, and a
/// declared `uses` edge that breaks a rule all fail.
pub fn check_plan(model: &Model, rows: &[PlanRow]) -> Result<Report, RuleError> {
    let mut problems = Vec::new();
    let mut findings = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    for row in rows {
        if let Some(wanted) = plan_path_problem(&row.path) {
            problems.push(Problem::new(
                "path-invalid",
                format!("\"{}\" is not {wanted}", row.path),
            ));
            continue;
        }
        let component = match &row.component {
            Some(id) => match model.components.iter().find(|c| &c.id == id) {
                Some(component) => Some(component),
                None => {
                    problems.push(Problem::new(
                        "unknown-component",
                        format!("{}: the model has no component \"{id}\"", row.path),
                    ));
                    continue;
                }
            },
            None => None,
        };
        let mut values_ok = true;
        for (id, value) in &row.layerings {
            let Some(layering) = model.layers.layering(id) else {
                problems.push(Problem::new(
                    "unknown-layering",
                    format!("{}: the model has no layering \"{id}\"", row.path),
                ));
                values_ok = false;
                continue;
            };
            if layering.source != "declared" {
                problems.push(Problem::new(
                    "layering-derived",
                    format!(
                        "{}: layering \"{id}\" is read from the path, not declared by a row",
                        row.path
                    ),
                ));
                values_ok = false;
            } else if !layering.has_value(value) {
                problems.push(Problem::new(
                    "unknown-value",
                    format!(
                        "{}: \"{value}\" is not a value of layering \"{id}\" (one of: {})",
                        row.path,
                        layering.value_names().join(", ")
                    ),
                ));
                values_ok = false;
            }
        }
        if values_ok {
            if let Some(component) = component {
                if row.layerings.contains_key("stack")
                    || row.layerings.contains_key("orchestration-ring")
                {
                    let mut subject = component.clone();
                    subject.layerings.extend(row.layerings.clone());
                    for conflict in check_component_ring_stack_order(model, &subject) {
                        problems.push(Problem::new(
                            conflict.code,
                            format!("{}: {}", row.path, conflict.detail),
                        ));
                    }
                }
            }
        }
        if component.is_none()
            && is_covered(&row.path, &model.layers.coverage)
            && !matches!(owner_of(&row.path, &model.components), Owner::One(_))
        {
            problems.push(Problem::new(
                "unowned-file",
                format!(
                    "{}: no component of the model owns it; name the component in `component`",
                    row.path
                ),
            ));
        }
        for used in &row.uses {
            edges.push(Edge::new(row.path.clone(), used.clone()));
        }
    }
    let placements = Placements {
        judge: Judge::new(model),
        rows: rows.iter().map(|r| (r.path.as_str(), r)).collect(),
    };
    let mut all = Vec::new();
    for layering in &model.layers.layerings {
        let value_of = |file: &str| placements.value(layering, file);
        let component_of = |file: &str| placements.component(file).map(|c| c.id.clone());
        let basis = Basis {
            value_of: &value_of,
            component_of: &component_of,
            ports: &model.contracts,
        };
        for rule in &layering.rules {
            all.extend(check_rule(rule, layering, &edges, &basis)?);
        }
    }
    for violation in &all {
        findings.push(Finding {
            violation: violation.clone(),
            status: Status::New,
        });
    }
    Ok(finish(
        "plan",
        model,
        &all,
        Found {
            violations: findings,
            problems,
            files: rows.len(),
            edges: edges.len(),
            ..Found::default()
        },
    ))
}
