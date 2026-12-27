//! The checks of the `write` moment: what the door judges about a ticket before the writer writes. Each one reads the
//! ticket, the locate answer it came from and, through [`World`], the working tree, Convention, the backlog and the
//! plans. The moment's configuration (`docWriterDoor.moments.write`) says which run, in which order and what a
//! failure does; a name that belongs to another moment, or that a project's own command judges, is left out and
//! named in the report.
//!
//! What the checks cannot do: prove the answer was not edited before it was handed in (the answer is the writer's
//! file; the commit checks look at the text itself), or judge by likeness.

use serde::Serialize;

use super::answer::{AnswerFacts, REVIEWED_CANDIDATES};
use super::ticket::{Decision, Ticket};
use crate::doc_checks::markdown::{github_slug, heading_anchor, list_anchors};

/// What a failed check does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Fail {
    Refuse,
    Return,
    Record,
}

/// One check of a group, as the moment's configuration lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub name: String,
    pub on_fail: Fail,
    /// The project's own command judges it, not a built-in.
    pub project_command: bool,
}

/// What Convention says of a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kind {
    pub name: String,
    pub generated: bool,
}

/// A plan as the trusted checkout holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanFacts {
    pub status: String,
    pub footprint: Vec<String>,
}

/// What a request is judged against: the backlog and the plans of the trusted (main) checkout, never of the checkout
/// the writer stands in. The `write` moment and the `commit` moment judge a request through this one door.
pub trait RequestWorld {
    /// Whether the backlog row is open; `None` when there is no such row.
    fn row_open(&mut self, id: &str) -> Result<Option<bool>, String>;
    /// The plan of `plans/<dir>/` in the trusted checkout; `None` when there is none.
    fn plan(&mut self, dir: &str) -> Result<Option<PlanFacts>, String>;
}

/// Everything a check asks of the world outside the ticket.
pub trait World: RequestWorld {
    /// Whether the file exists in the writer's working tree.
    fn exists(&self, path: &str) -> bool;
    fn read(&self, path: &str) -> Result<String, String>;
    /// Convention's kind of the path; `None` where it classifies nothing (a project that is not fgOS).
    fn classify(&mut self, path: &str) -> Result<Option<Kind>, String>;
    /// The sentences of the placement verdicts that block a new file at this path; none where Convention judges
    /// nothing of this project.
    fn placement_blocks(&mut self, path: &str) -> Result<Vec<String>, String>;
}

/// The built-in checks this verb runs.
pub const BUILT_IN: [&str; 4] = [
    "search-complete",
    "candidates-reviewed",
    "target-writable",
    "new-file-admitted",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub name: String,
    pub on_fail: Fail,
    pub passed: bool,
    pub findings: Vec<String>,
    /// How long the check took, in milliseconds.
    pub took_ms: u64,
}

impl CheckResult {
    /// A failure that stops the ticket: one that is only recorded does not.
    pub fn blocks(&self) -> bool {
        !self.passed && self.on_fail != Fail::Record
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WriteReport {
    /// No check that blocks failed: the ticket may be saved.
    pub passed: bool,
    pub groups: Vec<Vec<CheckResult>>,
    pub skipped: Vec<Skipped>,
}

impl WriteReport {
    /// The findings that stop the ticket, as sentences, in the order the groups ran.
    pub fn blocking(&self) -> Vec<String> {
        self.groups
            .iter()
            .flatten()
            .filter(|c| c.blocks())
            .flat_map(|c| c.findings.iter().map(|f| format!("{}: {f}", c.name)))
            .collect()
    }
}

/// Runs the groups of the `write` moment over a ticket. Every check of a group runs and its findings are reported
/// together; the next group starts only when the group had no failure that blocks.
pub fn judge_write(
    ticket: &Ticket,
    answer: &AnswerFacts,
    groups: &[Vec<Step>],
    world: &mut dyn World,
) -> WriteReport {
    let mut ran: Vec<Vec<CheckResult>> = Vec::new();
    let mut skipped = Vec::new();
    for group in groups {
        let mut results = Vec::new();
        for step in group {
            if step.project_command {
                skipped.push(Skipped {
                    name: step.name.clone(),
                    reason: "a project's own command: this verb runs only the built-in checks"
                        .into(),
                });
                continue;
            }
            let started = std::time::Instant::now();
            let findings = match step.name.as_str() {
                "search-complete" => search_complete(answer),
                "candidates-reviewed" => candidates_reviewed(ticket, answer),
                "target-writable" => target_writable(ticket, world),
                "new-file-admitted" => new_file_admitted(ticket, world),
                other => {
                    skipped.push(Skipped {
                        name: other.to_owned(),
                        reason: "a check of the commit moment: it judges a commit, not a ticket"
                            .into(),
                    });
                    continue;
                }
            };
            results.push(CheckResult {
                name: step.name.clone(),
                on_fail: step.on_fail,
                passed: findings.is_empty(),
                findings,
                took_ms: started.elapsed().as_millis() as u64,
            });
        }
        let blocked = results.iter().any(CheckResult::blocks);
        ran.push(results);
        if blocked {
            break;
        }
    }
    let passed = !ran.iter().flatten().any(CheckResult::blocks);
    WriteReport {
        passed,
        groups: ran,
        skipped,
    }
}

fn search_complete(answer: &AnswerFacts) -> Vec<String> {
    if answer.complete() {
        return Vec::new();
    }
    let stale = answer.stale_documents.map_or(String::new(), |n| {
        format!("; {n} documents changed since the index was written")
    });
    vec![format!(
        "the search was not complete (state {}, partial {}){stale}",
        answer.state, answer.partial
    )]
}

/// The first candidates of each part and every mention the search missed are in the ticket with a reason or a
/// handling.
fn candidates_reviewed(ticket: &Ticket, answer: &AnswerFacts) -> Vec<String> {
    let mut reasoned: Vec<&str> = ticket
        .locate
        .candidates
        .iter()
        .map(|c| c.path.as_str())
        .collect();
    if matches!(ticket.decision, Decision::Grow | Decision::Move) {
        reasoned.extend(ticket.target.iter().map(|t| t.path.as_str()));
        reasoned.extend(ticket.from.iter().map(|f| f.path.as_str()));
    }
    let handled: Vec<&str> = ticket
        .locate
        .mentions
        .iter()
        .flatten()
        .map(|m| m.path.as_str())
        .collect();
    let mut findings = Vec::new();
    let mut reported: Vec<&str> = Vec::new();
    for (n, top) in answer.top.iter().enumerate() {
        for path in top {
            if !reasoned.contains(&path.as_str()) && !reported.contains(&path.as_str()) {
                reported.push(path);
                findings.push(format!(
                    "{path} is among the first {REVIEWED_CANDIDATES} candidates of part {} and the ticket gives no reason it is not the place",
                    n + 1
                ));
            }
        }
    }
    for missed in &answer.missed {
        if !handled.contains(&missed.path.as_str()) {
            findings.push(format!(
                "{} holds a name of the draft that the search missed and the ticket gives it no handling",
                missed.path
            ));
        }
    }
    findings
}

fn has_heading(text: &str, heading: &str) -> bool {
    let anchor = heading_anchor(heading);
    let slug = github_slug(heading);
    list_anchors(text)
        .iter()
        .any(|a| a.anchor == anchor || a.github_slug == slug)
}

/// The place is in force: it exists, is no history and is not generated.
fn target_writable(ticket: &Ticket, world: &mut dyn World) -> Vec<String> {
    if !ticket.decision.allows_text() {
        return Vec::new();
    }
    let Some(target) = &ticket.target else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    let creates = ticket.decision == Decision::Create;
    let target_exists = world.exists(&target.path);
    match world.classify(&target.path) {
        Ok(Some(kind)) if kind.generated => findings.push(format!(
            "{} is a generated file ({}): it is regenerated from its source, never edited",
            target.path, kind.name
        )),
        Ok(Some(kind)) if kind.name == "history" => findings.push(format!(
            "{} is history, not in force: it is never grown",
            target.path
        )),
        Ok(_) => {}
        Err(e) => findings.push(format!("could not judge {}: {e}", target.path)),
    }
    if creates {
        if target_exists {
            findings.push(format!(
                "{} exists already: a ticket that creates names a file that is not there",
                target.path
            ));
        }
        return findings;
    }
    if !target_exists {
        if !whole_file_move_to_new_file(ticket) {
            findings.push(format!(
                "{} does not exist, so no section of it is in force",
                target.path
            ));
        }
    } else if let Some(heading) = target.section.last() {
        match world.read(&target.path) {
            Ok(text) if !has_heading(&text, heading) => {
                findings.push(format!("{} has no section {heading:?}", target.path))
            }
            Ok(_) => {}
            Err(e) => findings.push(format!("could not read {}: {e}", target.path)),
        }
    }
    if let Some(from) = &ticket.from {
        if !world.exists(&from.path) {
            findings.push(format!(
                "{} does not exist: nothing to move from",
                from.path
            ));
        }
    }
    findings
}

/// A move of a whole file to a path that is not there yet.
fn whole_file_move_to_new_file(ticket: &Ticket) -> bool {
    ticket.decision == Decision::Move
        && ticket
            .from
            .as_ref()
            .zip(ticket.target.as_ref())
            .is_some_and(|(from, target)| from.section.is_empty() && from.path != target.path)
}

/// The paths a request must name: the new file, and for a whole-file move the old one too.
fn requested_paths(ticket: &Ticket) -> Option<Vec<&str>> {
    let target = ticket.target.as_ref()?;
    match ticket.decision {
        Decision::Create => Some(vec![target.path.as_str()]),
        Decision::Move if whole_file_move_to_new_file(ticket) => {
            let from = ticket.from.as_ref()?;
            Some(vec![from.path.as_str(), target.path.as_str()])
        }
        _ => None,
    }
}

const NO_REQUEST: &str = "a new file needs a request: name an open backlog row, or a running plan (plan:<dir>) whose footprint names this exact file, in `request`. With neither, save this ticket with decision ask, write no file, and report it to your lead or head, who opens the row or answers no";

/// A new file: its path passes Convention, and `request` names an open backlog row or a running plan whose
/// footprint names that exact file.
fn new_file_admitted(ticket: &Ticket, world: &mut dyn World) -> Vec<String> {
    let Some(paths) = requested_paths(ticket) else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    if let Some(target) = &ticket.target {
        match world.placement_blocks(&target.path) {
            Ok(blocks) => findings.extend(blocks),
            Err(e) => findings.push(format!("could not judge the path {}: {e}", target.path)),
        }
    }
    findings.extend(request_findings(ticket.request.as_deref(), &paths, world));
    findings
}

/// Whether `request` asks for every one of `paths`: an open backlog row, or a running plan whose footprint names each
/// path exactly. The one judgement of a request, at `write` time over the writer's ticket and at `commit` time over
/// the request alone: the ticket file is the writer's, so what it claims is never taken for the answer.
pub fn request_findings(
    request: Option<&str>,
    paths: &[&str],
    world: &mut (impl RequestWorld + ?Sized),
) -> Vec<String> {
    let Some(request) = request else {
        return vec![NO_REQUEST.into()];
    };
    let mut findings = Vec::new();
    if let Some(dir) = request.strip_prefix("plan:") {
        match world.plan(dir.trim_end_matches('/')) {
            Err(e) => findings.push(format!("could not read plan {dir}: {e}")),
            Ok(None) => findings.push(format!("request {request}: there is no such plan")),
            Ok(Some(plan)) if plan.status != "running" => findings.push(format!(
                "request {request}: the plan is {}, not running",
                plan.status
            )),
            Ok(Some(plan)) => {
                for path in paths {
                    if !plan.footprint.iter().any(|f| f == path) {
                        findings.push(format!(
                            "request {request}: the footprint of the plan does not name {path}"
                        ));
                    }
                }
            }
        }
    } else {
        match world.row_open(request) {
            Err(e) => findings.push(format!("could not read backlog row {request}: {e}")),
            Ok(None) => findings.push(format!("request {request}: there is no such backlog row")),
            Ok(Some(false)) => {
                findings.push(format!("request {request}: the backlog row is closed"))
            }
            Ok(Some(true)) => {}
        }
    }
    findings
}
