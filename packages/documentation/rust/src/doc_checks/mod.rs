//! The documentation check: the one checker of links, metadata headers, dead paths, verb references and rule
//! claims (doc-checks spec rule 1). It reads documents through a [`DocTree`] and asks everything else of
//! [`Outside`] (the Convention classification and placement, the commit resolver, the command listing), so a
//! working tree, the Git index and a commit are the same call over a different tree. Nothing here writes.
//!
//! A project without `docs/platform/governance.md` gets the links rule alone: the other rules describe fgOS's own
//! platform documents.

pub mod markdown;
mod rules;

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

pub use rules::{governance_baseline_fields, is_platform_doc, rule_claims, RuleClaim};

/// The governance document whose presence says the project holds fgOS's own platform documents.
pub const GOVERNANCE: &str = "docs/platform/governance.md";

/// The whole call ends within this long: the rules always run, a check that searches gets what is left.
pub const BUDGET: Duration = Duration::from_secs(12);

/// One rule violation: file, line, rule type and message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    #[serde(rename = "type")]
    pub kind: String,
    pub path: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub message: String,
}

/// What Convention says of a document path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub kind: String,
    pub canonical: bool,
    pub metadata_exempt: bool,
}

/// A placement verdict of Convention: a refusal when `block`, a warning otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub path: String,
    pub code: String,
    pub message: String,
    pub block: bool,
}

/// The documents of one source: a working tree, the index or a commit.
pub trait DocTree {
    /// The documentation population: Markdown files, repository-relative, sorted. In an fgOS checkout the platform
    /// documents; elsewhere the files under `docs/`.
    fn files(&self) -> Vec<String>;
    /// Whether a file or a directory exists.
    fn exists(&self, path: &str) -> bool;
    /// The text of a file; a directory reads as empty.
    fn read(&self, path: &str) -> Result<String, String>;
}

/// Everything the rules ask of the world outside the documents.
pub trait Outside {
    /// The classification of every file asked, in one call.
    fn classify(&mut self, files: &[String]) -> Result<BTreeMap<String, Classification>, String>;
    /// Whether a hex token names a commit of the repository.
    fn is_commit(&mut self, token: &str) -> Result<bool, String>;
    /// The placement verdicts for the paths.
    fn placement(&mut self, paths: &[String]) -> Result<Vec<Placement>, String>;
    /// The verbs of the command listing, asked only when a document names one.
    fn verbs(&mut self) -> Result<BTreeSet<String>, String>;
}

/// The time the call has left of [`BUDGET`].
#[derive(Debug, Clone, Copy)]
pub struct Budget {
    started: Instant,
    limit: Duration,
}

impl Budget {
    pub fn new(limit: Duration) -> Self {
        Self {
            started: Instant::now(),
            limit,
        }
    }
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
    pub fn left(&self) -> Duration {
        self.limit.saturating_sub(self.started.elapsed())
    }
    pub fn limit(&self) -> Duration {
        self.limit
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub files: usize,
    pub links: usize,
    pub metadata_exempt: usize,
    pub findings: usize,
    pub old: usize,
}

/// The answer: `findings` refuse; `old` were already in the base version of the same file and do not;
/// `warnings` are placement verdicts without block posture.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    pub counts: Counts,
    pub findings: Vec<Finding>,
    pub old: Vec<Finding>,
    pub warnings: Vec<Finding>,
}

/// A repository-relative path, or an error naming the argument: no absolute path, no `..`.
fn repo_relative(raw: &str) -> Result<String, String> {
    let normalized = markdown::normalize(&raw.replace('\\', "/"));
    let normalized = normalized
        .strip_suffix('/')
        .unwrap_or(&normalized)
        .to_owned();
    if normalized.is_empty()
        || normalized == "."
        || normalized.starts_with('/')
        || normalized == ".."
        || normalized.starts_with("../")
    {
        return Err(format!("not a repository-relative path: {raw}"));
    }
    Ok(normalized)
}

/// Every rule over one tree. `paths` `None` checks the whole population; a list runs the placement rules on the
/// paths that exist (a deleted one is never read) and the body rules on the documents among them.
pub fn check_documents(
    tree: &dyn DocTree,
    paths: Option<&[String]>,
    outside: &mut dyn Outside,
) -> Result<Report, String> {
    let platform = tree.exists(GOVERNANCE);
    let in_population = |file: &str| {
        if platform {
            is_platform_doc(file)
        } else {
            file.starts_with("docs/") && file.ends_with(".md")
        }
    };
    let present = match paths {
        None => None,
        Some(list) => {
            let mut set = BTreeSet::new();
            for raw in list {
                set.insert(repo_relative(raw)?);
            }
            Some(
                set.into_iter()
                    .filter(|p| tree.exists(p))
                    .collect::<Vec<_>>(),
            )
        }
    };
    let population: Vec<String> = tree
        .files()
        .into_iter()
        .filter(|f| in_population(f))
        .collect();
    let checked: Vec<String> = match &present {
        None => population.clone(),
        Some(list) => list.iter().filter(|f| in_population(f)).cloned().collect(),
    };
    let mut findings = Vec::new();
    let mut warnings = Vec::new();
    if platform {
        if let Some(list) = present.as_ref().filter(|list| !list.is_empty()) {
            for violation in outside.placement(list)? {
                let row = Finding {
                    kind: format!("convention-{}", violation.code),
                    path: violation.path,
                    line: 1,
                    target: None,
                    reason: None,
                    message: violation.message,
                };
                if violation.block {
                    findings.push(row)
                } else {
                    warnings.push(row)
                }
            }
        }
    }
    let (links, judged) = rules::check_links(tree, &checked)?;
    findings.extend(links);
    let mut exempt = 0;
    if platform {
        let baseline = if checked.is_empty() {
            Vec::new()
        } else {
            governance_baseline_fields(&tree.read(GOVERNANCE)?)
        };
        let classified = rules::check_classified(tree, &checked, &baseline, outside)?;
        exempt = classified.metadata_exempt;
        findings.extend(classified.metadata);
        findings.extend(classified.dead);
        findings.extend(classified.verbs);
        let claimed: Vec<String> = population
            .iter()
            .filter(|f| is_platform_doc(f))
            .cloned()
            .collect();
        let report = present
            .as_ref()
            .map(|_| checked.iter().cloned().collect::<BTreeSet<_>>());
        findings.extend(rules::check_rule_claims(tree, &claimed, report.as_ref())?);
    }
    Ok(Report {
        counts: Counts {
            files: checked.len(),
            links: judged,
            metadata_exempt: exempt,
            findings: findings.len(),
            old: 0,
        },
        findings,
        old: Vec::new(),
        warnings,
    })
}

/// [`check_documents`] over `paths` of `tree`, then over the same paths of `base`: a finding that the base
/// version of the same file also has is reported as `old` and does not refuse (the writer did not make it).
pub fn check_scoped(
    tree: &dyn DocTree,
    base: &dyn DocTree,
    paths: &[String],
    outside: &mut dyn Outside,
) -> Result<Report, String> {
    let mut report = check_documents(tree, Some(paths), outside)?;
    if report.findings.is_empty() {
        return Ok(report);
    }
    let before = check_documents(base, Some(paths), outside)?;
    let key = |f: &Finding| (f.kind.clone(), f.path.clone(), f.message.clone());
    let known: BTreeSet<_> = before.findings.iter().map(key).collect();
    let (old, new): (Vec<_>, Vec<_>) = report
        .findings
        .into_iter()
        .partition(|f| known.contains(&key(f)));
    report.findings = new;
    report.old = old;
    report.counts.findings = report.findings.len();
    report.counts.old = report.old.len();
    Ok(report)
}
