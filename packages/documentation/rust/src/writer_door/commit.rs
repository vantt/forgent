//! The checks of the `commit` moment that need a ticket: what the door judges about a commit that adds a document or a
//! heading (doc-writer-door spec 6.6). `links` is the documentation check's own rules, run by the caller and handed in
//! as findings; `target-matches` and `promised-edits` are judged here over the ticket files of the checkout and the
//! documents of three versions: the commit's own (`after`), `HEAD` (what "new" is measured against) and the default
//! branch at the branch point (what "already on the default branch" and "already on the branch" are measured against).
//!
//! Which ticket judges which change is the rule of the spec: a new file needs the ticket whose `target.path` is that
//! file; a new section of a file the default branch holds needs a ticket for that file and heading, which covers the
//! headings below it; a new section of a file that is not on the default branch yet needs none; a ticket whose target
//! is not in the commit is not looked at. A person's commit is recorded, never refused, for the checks that need a
//! ticket (the person's link and header findings refuse as before, and are not here); a merge runs none of them.
//!
//! What it cannot do: tell an honest rewording of a heading from a new one when both change in one gap (it pairs the
//! changed headings of one level in order), or know that a file moved by `git mv` alone is a move (a moved file is a
//! new file here, and needs its ticket).

use serde::Serialize;

use super::changes::{changes_of, in_locate_corpus, Change, ChangeKind};
use super::checks::{CheckResult, Fail, Kind, PlanFacts, Skipped, Step};
use super::ticket::{Decision, Place, Saved};
use crate::doc_checks::markdown::{
    clickable, github_slug, heading_anchor, list_headings, local_destination, Heading,
};
use crate::doc_checks::DocTree;

/// Whose commit it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Committer {
    /// The commit door named the agent it commits for, or Identity answered a session from the environment.
    Agent(String),
    Person,
}

impl Committer {
    pub fn label(&self) -> String {
        match self {
            Committer::Agent(name) => format!("agent {name}"),
            Committer::Person => "person".to_owned(),
        }
    }
}

/// What the judgement asks of the world outside the documents.
pub trait CommitWorld {
    /// Convention's kind of the path; `None` where it classifies nothing (a project that is not fgOS).
    fn kind(&mut self, path: &str) -> Result<Option<Kind>, String>;
    /// The plan of `plans/<dir>/` in the trusted checkout; `None` when there is none.
    fn plan(&mut self, dir: &str) -> Result<Option<PlanFacts>, String>;
}

/// The commit, as the judgement sees it.
pub struct CommitScene<'a> {
    /// The documents the commit would leave: the staged tree, the working tree or a range's end.
    pub after: &'a dyn DocTree,
    /// What a change is measured against: `HEAD`, or a range's base.
    pub head: &'a dyn DocTree,
    /// The default branch at the branch point; `None` when it is not known, which counts every file as on it.
    pub branch_point: Option<&'a dyn DocTree>,
    /// The paths the commit changes.
    pub paths: &'a [String],
    pub tickets: &'a [Saved],
    pub new_text_words: usize,
    /// `MERGE_HEAD` is set: the checks that need a ticket do not run.
    pub merge: bool,
    pub committer: &'a Committer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommitReport {
    /// No check that blocks failed.
    pub passed: bool,
    pub committer: String,
    pub merge: bool,
    /// What the commit changes, the documents the checks judged.
    pub changes: Vec<Change>,
    pub groups: Vec<Vec<CheckResult>>,
    pub skipped: Vec<Skipped>,
}

impl CommitReport {
    /// The findings that refuse, as sentences, in the order the groups ran.
    pub fn blocking(&self) -> Vec<String> {
        self.groups
            .iter()
            .flatten()
            .filter(|c| c.blocks())
            .flat_map(|c| c.findings.iter().map(|f| format!("{}: {f}", c.name)))
            .collect()
    }

    /// The findings a person's commit only records.
    pub fn recorded(&self) -> Vec<String> {
        self.groups
            .iter()
            .flatten()
            .filter(|c| !c.passed && !c.blocks())
            .flat_map(|c| c.findings.iter().map(|f| format!("{}: {f}", c.name)))
            .collect()
    }
}

/// The checks of the `commit` moment this module judges.
const TICKET_CHECKS: [&str; 2] = ["target-matches", "promised-edits"];
/// The checks that search the corpus; a later step of the door runs them.
const SEARCHING: [&str; 2] = ["search-again", "near-copy"];

/// Runs the groups of the `commit` moment. Every check of a group runs and its findings are reported together; the
/// next group starts only when the group had no failure that blocks.
pub fn judge_commit(
    scene: &CommitScene<'_>,
    groups: &[Vec<Step>],
    links: &[String],
    world: &mut dyn CommitWorld,
) -> CommitReport {
    let person = *scene.committer == Committer::Person;
    let (changes, unjudged) = collect_changes(scene, world);
    let mut ran: Vec<Vec<CheckResult>> = Vec::new();
    let mut skipped = Vec::new();
    for group in groups {
        let mut results = Vec::new();
        for step in group {
            let skip = |reason: &str| Skipped {
                name: step.name.clone(),
                reason: reason.to_owned(),
            };
            if step.project_command {
                skipped.push(skip(
                    "a project's own command: this verb runs only the built-in checks",
                ));
                continue;
            }
            let name = step.name.as_str();
            let needs_ticket = TICKET_CHECKS.contains(&name) || SEARCHING.contains(&name);
            if needs_ticket && scene.merge {
                skipped.push(skip(
                    "a merge: the checks that need a ticket do not run",
                ));
                continue;
            }
            let findings = match name {
                "links" => links.to_vec(),
                "target-matches" => {
                    let mut findings = unjudged.clone();
                    findings.extend(target_matches(scene, &changes, world));
                    findings
                }
                "promised-edits" => promised_edits(scene),
                n if SEARCHING.contains(&n) => {
                    skipped.push(skip("a check that searches: it is judged by a later step of the door"));
                    continue;
                }
                _ => {
                    skipped.push(skip("a check of the write moment: it judges a ticket, not a commit"));
                    continue;
                }
            };
            // A person's commit needs no ticket: what would be refused is only recorded.
            let on_fail = if person && needs_ticket {
                Fail::Record
            } else {
                step.on_fail
            };
            results.push(CheckResult {
                name: step.name.clone(),
                on_fail,
                passed: findings.is_empty(),
                findings,
            });
        }
        let blocked = results.iter().any(CheckResult::blocks);
        ran.push(results);
        if blocked {
            break;
        }
    }
    let passed = !ran.iter().flatten().any(CheckResult::blocks);
    CommitReport {
        passed,
        committer: scene.committer.label(),
        merge: scene.merge,
        changes,
        groups: ran,
        skipped,
    }
}

fn is_file_in(tree: &dyn DocTree, path: &str) -> bool {
    tree.exists(path) && tree.read(path).is_ok()
}

/// The changes of the commit: the documents of the locate corpus it adds or grows, without generated files. A
/// document that could not be read is named in the second answer.
fn collect_changes(
    scene: &CommitScene<'_>,
    world: &mut dyn CommitWorld,
) -> (Vec<Change>, Vec<String>) {
    let mut out = Vec::new();
    let mut unjudged = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for path in scene.paths {
        if !in_locate_corpus(path) || seen.contains(&path.as_str()) || !scene.after.exists(path) {
            continue;
        }
        seen.push(path);
        let after = match scene.after.read(path) {
            Ok(text) => text,
            Err(e) => {
                unjudged.push(format!("could not read {path}: {e}"));
                continue;
            }
        };
        let before = if is_file_in(scene.head, path) {
            scene.head.read(path).ok()
        } else {
            None
        };
        let found = changes_of(path, before.as_deref(), &after, scene.new_text_words);
        if found.is_empty() {
            continue;
        }
        match world.kind(path) {
            Ok(Some(kind)) if kind.generated => continue,
            Ok(_) => {}
            Err(e) => {
                unjudged.push(format!("could not judge {path}: {e}"));
                continue;
            }
        }
        out.extend(found);
    }
    (out, unjudged)
}

fn on_default_branch(scene: &CommitScene<'_>, path: &str) -> bool {
    scene
        .branch_point
        .is_none_or(|tree| is_file_in(tree, path))
}

/// The heading path of the ticket covers the new heading when it names that heading or one above it.
fn covers(section: &[String], anchors: &[String]) -> bool {
    let wanted: Vec<String> = section.iter().map(|h| heading_anchor(h)).collect();
    if wanted.is_empty() || wanted.len() > anchors.len() {
        return false;
    }
    (wanted.len()..=anchors.len()).any(|end| anchors[end - wanted.len()..end] == wanted[..])
}

fn place_label(path: &str, section: &[String]) -> String {
    match section.last() {
        Some(heading) => format!("{path}#{heading}"),
        None => path.to_owned(),
    }
}

fn find_heading<'a>(headings: &'a [Heading], title: &str) -> Option<usize> {
    let (anchor, slug) = (heading_anchor(title), github_slug(title));
    headings
        .iter()
        .position(|h| h.anchor == anchor || h.github_slug == slug)
}

/// The lines of the section named by `title`: from its heading to the next heading of its level or above.
fn section_text(text: &str, title: &str) -> Option<String> {
    let headings = list_headings(text);
    let at = find_heading(&headings, title)?;
    let lines: Vec<&str> = text.split('\n').collect();
    let end = headings[at + 1..]
        .iter()
        .find(|next| next.level <= headings[at].level)
        .map_or(lines.len(), |next| next.line - 1);
    Some(lines[headings[at].line - 1..end.min(lines.len())].join("\n"))
}

/// The text of a place: a section, or the whole file when it names no heading.
fn place_text(tree: &dyn DocTree, place: &Place) -> Option<String> {
    if !is_file_in(tree, &place.path) {
        return None;
    }
    let text = tree.read(&place.path).ok()?;
    match place.section.last() {
        Some(title) => section_text(&text, title),
        None => Some(text),
    }
}

/// Whether the commit changes the target of a ticket: the file is new or differs, or its section is new or differs.
fn target_changed(scene: &CommitScene<'_>, target: &Place) -> bool {
    scene.paths.iter().any(|p| *p == target.path)
        && place_text(scene.after, target) != place_text(scene.head, target)
}

fn area_of(path: &str) -> String {
    let (root, rest) = match path.strip_prefix("docs/platform/") {
        Some(rest) => ("docs/platform", rest),
        None => ("docs", path.strip_prefix("docs/").unwrap_or(path)),
    };
    match rest.split_once('/') {
        Some((area, _)) => format!("{root}/{area}"),
        None => root.to_owned(),
    }
}

const NO_MOVE_REQUEST: &str = "moving a whole file, or a section into another area, needs a request. Ask your lead or head to open a backlog row with `fgos backlog add --input <file>`, and name in `request` a running plan whose footprint names both the old and the new path (plan:<dir>); with none, move nothing";

/// A move: the new section stands at the target and the old place holds a link to it. A whole file moved, or a
/// move into another area, is refused unless a running plan's footprint names both paths.
fn judge_move(
    scene: &CommitScene<'_>,
    ticket: &Saved,
    world: &mut dyn CommitWorld,
) -> Vec<String> {
    let (Some(target), Some(from)) = (&ticket.target, &ticket.from) else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    let whole_file = from.section.is_empty() && from.path != target.path;
    if whole_file || area_of(&from.path) != area_of(&target.path) {
        let named = match ticket.request.as_deref().and_then(|r| r.strip_prefix("plan:")) {
            Some(dir) => match world.plan(dir.trim_end_matches('/')) {
                Ok(Some(plan)) => {
                    plan.status == "running"
                        && [&from.path, &target.path]
                            .iter()
                            .all(|path| plan.footprint.iter().any(|f| f == *path))
                }
                _ => false,
            },
            None => false,
        };
        if !named {
            findings.push(format!(
                "ticket {} moves {} to {}: {NO_MOVE_REQUEST}",
                ticket.id,
                place_label(&from.path, &from.section),
                place_label(&target.path, &target.section)
            ));
        }
        return findings;
    }
    if place_text(scene.after, target).is_none() {
        findings.push(format!(
            "ticket {} moves a section to {}, which the commit does not leave there",
            ticket.id,
            place_label(&target.path, &target.section)
        ));
        return findings;
    }
    let Some(old) = place_text(scene.after, from) else {
        // The old section is gone altogether: nothing holds a link to the new place.
        findings.push(format!(
            "ticket {} moves a section out of {}: leave a link to {} in the old place",
            ticket.id,
            place_label(&from.path, &from.section),
            place_label(&target.path, &target.section)
        ));
        return findings;
    };
    let wanted_fragment = target.section.last().map(|t| (heading_anchor(t), github_slug(t)));
    let linked = clickable(&old).iter().any(|link| {
        match local_destination(&from.path, &link.target) {
            Ok(Some(destination)) if destination.path == target.path => match &wanted_fragment {
                Some((anchor, slug)) => {
                    destination.fragment.is_empty()
                        || destination.fragment == *anchor
                        || destination.fragment == *slug
                }
                None => true,
            },
            _ => false,
        }
    });
    if !linked {
        findings.push(format!(
            "ticket {} moves a section to {}: the old place {} holds no link to it",
            ticket.id,
            place_label(&target.path, &target.section),
            place_label(&from.path, &from.section)
        ));
    }
    findings
}

const NO_TICKET: &str = "no ticket names it";

fn target_matches(
    scene: &CommitScene<'_>,
    changes: &[Change],
    world: &mut dyn CommitWorld,
) -> Vec<String> {
    let mut findings = Vec::new();
    for change in changes {
        match change.kind {
            ChangeKind::Grown => {}
            ChangeKind::NewFile => {
                let held = scene
                    .tickets
                    .iter()
                    .any(|t| t.target.as_ref().is_some_and(|p| p.path == change.path));
                if !held {
                    findings.push(format!("{} is a new file and {NO_TICKET}", change.path));
                }
            }
            ChangeKind::NewSection => {
                // A file that is not on the default branch yet is the work of one branch: its sections follow it.
                if !on_default_branch(scene, &change.path) {
                    continue;
                }
                let held = scene.tickets.iter().any(|t| {
                    t.target
                        .as_ref()
                        .is_some_and(|p| p.path == change.path && covers(&p.section, &change.anchors))
                });
                if !held {
                    findings.push(format!(
                        "{} is a new section of {} and {NO_TICKET}",
                        place_label(&change.path, &change.section),
                        change.path
                    ));
                }
            }
        }
    }
    for ticket in scene.tickets {
        let live = ticket.decision == Decision::Move
            && ticket
                .target
                .as_ref()
                .is_some_and(|target| target_changed(scene, target));
        if live {
            findings.extend(judge_move(scene, ticket, world));
        }
    }
    findings
}

fn promised_edits(scene: &CommitScene<'_>) -> Vec<String> {
    let base = scene.branch_point.unwrap_or(scene.head);
    let mut findings = Vec::new();
    for ticket in scene.tickets {
        let Some(target) = ticket.target.as_ref().filter(|t| target_changed(scene, t)) else {
            continue;
        };
        for place in &ticket.also_edits {
            let edited = match place_text(scene.after, place) {
                None => false,
                Some(now) => place_text(base, place).is_none_or(|before| before != now),
            };
            if !edited {
                findings.push(format!(
                    "ticket {} for {} promises an edit of {} and neither this commit nor the branch holds it: commit that edit first, or together with this one",
                    ticket.id,
                    place_label(&target.path, &target.section),
                    place_label(&place.path, &place.section)
                ));
            }
        }
    }
    findings
}

/// The most lines and characters a refusal carries: an agent in an older branch has not read the procedure, and the
/// runner returns a worker only this much of a hook's output.
pub const MESSAGE_LINES: usize = 20;
pub const MESSAGE_CHARS: usize = 2_000;

const PROCEDURE: [&str; 5] = [
    "Write the place down first, then commit again:",
    "  fgos doc locate --draft-file <draft.md> --intend <path>[#<section>] --json > <locate.json>",
    "  fgos doc ticket --input <ticket.json> --answer <locate.json>",
    "  fgos doc check --staged",
    "A ticket names one new file or one new heading (docs/platform/documentation/subcomponents/doc-writer-door/spec.md, 6.5).",
];

fn shorten(line: &str, limit: usize) -> String {
    if line.chars().count() <= limit {
        return line.to_owned();
    }
    let cut: String = line.chars().take(limit.saturating_sub(3)).collect();
    format!("{cut}...")
}

/// What a refused commit tells the agent: the findings that refuse, then the three commands that settle them, in at
/// most [`MESSAGE_LINES`] lines and [`MESSAGE_CHARS`] characters. `None` when no check of this module refuses.
pub fn refusal_message(report: &CommitReport) -> Option<String> {
    let findings = report.blocking();
    if findings.is_empty() {
        return None;
    }
    let header = "doc check refused this commit:";
    let tail: usize = PROCEDURE.iter().map(|l| l.chars().count() + 1).sum();
    let room_lines = MESSAGE_LINES - 1 - PROCEDURE.len() - 1;
    let mut budget = MESSAGE_CHARS
        .saturating_sub(header.chars().count() + 1 + tail + 40);
    let mut shown: Vec<String> = Vec::new();
    for finding in &findings {
        if shown.len() >= room_lines {
            break;
        }
        let line = format!("- {}", shorten(finding, 280));
        let cost = line.chars().count() + 1;
        if cost > budget {
            break;
        }
        budget -= cost;
        shown.push(line);
    }
    let mut lines = vec![header.to_owned()];
    lines.extend(shown.iter().cloned());
    if shown.len() < findings.len() {
        lines.push(format!("(and {} more)", findings.len() - shown.len()));
    }
    lines.extend(PROCEDURE.iter().map(|l| (*l).to_owned()));
    Some(lines.join("\n"))
}
