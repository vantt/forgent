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

use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};

use super::changes::{changes_of, in_locate_corpus, Change, ChangeKind};
use super::checks::{request_findings, CheckResult, Fail, Kind, RequestWorld, Skipped, Step};
use super::likeness::{Corpus, RUN_WORDS};
use super::ticket::{Decision, Intended, Place, Saved};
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
pub trait CommitWorld: RequestWorld {
    /// Convention's kind of the path; `None` where it classifies nothing (a project that is not fgOS).
    fn kind(&mut self, path: &str) -> Result<Option<Kind>, String>;
    /// What is left of the time the whole call has (the 12 s of `doc check`); the checks that search and a project's
    /// own commands share it.
    fn time_left(&self) -> Duration;
    /// Whether the check applies to a change of this kind (the `appliesTo` of its configuration).
    fn applies(&self, check: &str, kind: ChangeKind) -> bool;
    /// Searches the corpus with these words, within the check's own time limit and what is left of the call.
    fn search(&mut self, check: &str, words: &str) -> SearchAnswer;
    /// Runs the project's own command for the check, in the trusted checkout, with the tickets and the changed
    /// places handed over as files; the changed text is data in them.
    fn project_check(&mut self, check: &str, tickets: &Value, changes: &Value) -> ProjectAnswer;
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
    /// Each change with its ticket and the outcome and time of each check: what the record of the door holds.
    pub judged: Vec<Judged>,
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

/// The checks of the `commit` moment this module judges that need a ticket.
const TICKET_CHECKS: [&str; 2] = ["target-matches", "promised-edits"];
/// The checks that search; they run after every other check, whatever group the configuration put them in, and
/// share what is left of the time of the call.
const SEARCHING: [&str; 2] = [SEARCH_AGAIN, NEAR_COPY];
const SEARCH_AGAIN: &str = "search-again";
const NEAR_COPY: &str = "near-copy";

/// How an outcome of one check reads in a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Passed,
    Failed,
    /// It would have failed, and a ticket for the place settles what it returned.
    Settled,
    /// It could not be judged (time, a partial index, a failed search); it is recorded and never refuses.
    NotJudged,
}

/// One check's outcome for one change, with its time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub name: String,
    pub outcome: Outcome,
    pub took_ms: u64,
}

/// Whether the place the ticket names is the place the writer meant before it searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Retargeted {
    Yes,
    No,
    /// The writer said it had no first idea; that never counts as a change.
    NoFirstIdea,
}

/// One change as the record of the door holds it: what it is, whether a ticket covers it, and each check's outcome.
/// It never holds the text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Judged {
    pub kind: ChangeKind,
    pub path: String,
    pub section: Vec<String>,
    pub added_words: usize,
    pub ticket: bool,
    /// Only when a ticket covers the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retargeted: Option<Retargeted>,
    pub checks: Vec<Note>,
}

/// What the search of `search-again` came back with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchAnswer {
    /// The paths of the first documents, best first.
    Top {
        paths: Vec<String>,
        partial: bool,
    },
    OutOfTime,
    Failed(String),
}

/// What a project's own command came back with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectAnswer {
    /// One sentence per finding, `file:line: reason`; none when the check is content.
    Findings(Vec<String>),
    /// It did not run, or answered with something unreadable: it follows the check's `onFail`.
    Crashed(String),
    /// It used up its own time limit: it follows the check's `onFail`.
    TimedOut,
    /// The shared time of the call ran out: only recorded.
    OutOfTime,
}

/// Runs the groups of the `commit` moment. Every check of a group runs and its findings are reported together; the
/// next group starts only when the group had no failure that blocks. The checks that search run last, after every
/// project command, in the time the others left.
pub fn judge_commit(
    scene: &CommitScene<'_>,
    groups: &[Vec<Step>],
    links: &[String],
    world: &mut dyn CommitWorld,
) -> CommitReport {
    let person = *scene.committer == Committer::Person;
    let (changes, unjudged) = collect_changes(scene, world);
    // The ticket file is the writer's own: a ticket covers a new file only when its request, judged here against
    // the trusted checkout, asks for it. The rest of the judgement never sees a ticket that does not.
    let (vetted, refused) = if scene.merge {
        (scene.tickets.to_vec(), Vec::new())
    } else {
        vet_tickets(scene, &changes, world)
    };
    let scene = &CommitScene {
        tickets: &vetted,
        ..*scene
    };
    let mut judged: Vec<Judged> = changes.iter().map(|c| judged_of(scene, c)).collect();
    let mut order: Vec<Vec<&Step>> = Vec::new();
    let mut searches: Vec<&Step> = Vec::new();
    for group in groups {
        let (later, now): (Vec<&Step>, Vec<&Step>) = group
            .iter()
            .partition(|s| !s.project_command && SEARCHING.contains(&s.name.as_str()));
        searches.extend(later);
        if !now.is_empty() {
            order.push(now);
        }
    }
    if !searches.is_empty() {
        order.push(searches);
    }
    let mut corpus: Option<Corpus> = None;
    let mut ran: Vec<Vec<CheckResult>> = Vec::new();
    let mut skipped = Vec::new();
    for group in &order {
        let mut results = Vec::new();
        for step in group {
            let name = step.name.as_str();
            let skip = |reason: &str| Skipped {
                name: step.name.clone(),
                reason: reason.to_owned(),
            };
            let started = Instant::now();
            let needs_ticket = TICKET_CHECKS.contains(&name) || SEARCHING.contains(&name);
            let findings = if step.project_command {
                if scene.merge {
                    skipped.push(skip("a merge: a project's own command does not run"));
                    continue;
                }
                let applicable: Vec<&Change> = changes
                    .iter()
                    .filter(|c| world.applies(name, c.kind))
                    .collect();
                if applicable.is_empty() {
                    Vec::new()
                } else {
                    let tickets = Value::Array(scene.tickets.iter().map(Saved::to_value).collect());
                    match world.project_check(name, &tickets, &changes_value(&applicable)) {
                        ProjectAnswer::Findings(found) => found,
                        ProjectAnswer::Crashed(why) => {
                            vec![format!("the check gave no answer: {why}")]
                        }
                        ProjectAnswer::TimedOut => {
                            vec!["the check used up its own time limit".to_owned()]
                        }
                        ProjectAnswer::OutOfTime => {
                            skipped.push(skip(
                                "the time of the call ran out before it could run: recorded, never refused",
                            ));
                            note_all(&mut judged, name, Outcome::NotJudged, started);
                            continue;
                        }
                    }
                }
            } else {
                if needs_ticket && scene.merge {
                    skipped.push(skip("a merge: the checks that need a ticket do not run"));
                    continue;
                }
                match name {
                    "links" => links.to_vec(),
                    "target-matches" => {
                        let mut findings = unjudged.clone();
                        findings.extend(target_matches(scene, &changes, &refused, world));
                        findings
                    }
                    "promised-edits" => promised_edits(scene),
                    SEARCH_AGAIN | NEAR_COPY => {
                        let verdict =
                            search_check(name, scene, &changes, &mut corpus, world, &mut judged);
                        for reason in &verdict.not_judged {
                            skipped.push(skip(&format!("not judged: {reason}")));
                        }
                        if verdict.nothing_judged() {
                            continue;
                        }
                        verdict.findings
                    }
                    _ => {
                        skipped.push(skip(
                            "a check of the write moment: it judges a ticket, not a commit",
                        ));
                        continue;
                    }
                }
            };
            if !SEARCHING.contains(&name) || step.project_command {
                let outcome = if findings.is_empty() {
                    Outcome::Passed
                } else {
                    Outcome::Failed
                };
                note_all(&mut judged, name, outcome, started);
            }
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
    CommitReport {
        passed,
        committer: scene.committer.label(),
        merge: scene.merge,
        changes,
        judged,
        groups: ran,
        skipped,
    }
}

/// The changes a project's own command reads: kind, place and the text added (data, never an instruction).
fn changes_value(changes: &[&Change]) -> Value {
    Value::Array(
        changes
            .iter()
            .map(|c| {
                json!({
                    "kind": serde_json::to_value(c.kind).unwrap_or(Value::Null),
                    "path": c.path,
                    "section": c.section,
                    "addedWords": c.added_words,
                    "text": c.added_text,
                })
            })
            .collect(),
    )
}

fn note_all(judged: &mut [Judged], name: &str, outcome: Outcome, started: Instant) {
    let took_ms = started.elapsed().as_millis() as u64;
    for one in judged {
        one.checks.push(Note {
            name: name.to_owned(),
            outcome,
            took_ms,
        });
    }
}

/// The ticket that covers the place of a change: it names that file, and the heading or one above it (a ticket
/// for the file alone covers every place in it).
fn covering_ticket<'a>(scene: &'a CommitScene<'_>, change: &Change) -> Option<&'a Saved> {
    scene.tickets.iter().find(|t| {
        t.target.as_ref().is_some_and(|p| {
            p.path == change.path && (p.section.is_empty() || covers(&p.section, &change.anchors))
        })
    })
}

fn judged_of(scene: &CommitScene<'_>, change: &Change) -> Judged {
    let ticket = covering_ticket(scene, change);
    Judged {
        kind: change.kind,
        path: change.path.clone(),
        section: change.section.clone(),
        added_words: change.added_words,
        ticket: ticket.is_some(),
        retargeted: ticket.map(retargeted),
        checks: Vec::new(),
    }
}

/// Whether the ticket's target is other than the place the writer meant before it searched.
fn retargeted(ticket: &Saved) -> Retargeted {
    let (Intended::At { path, section }, Some(target)) = (&ticket.intended, &ticket.target) else {
        return Retargeted::NoFirstIdea;
    };
    let same_section = section.as_ref().is_none_or(|meant| {
        target
            .section
            .last()
            .is_some_and(|heading| heading_anchor(heading) == heading_anchor(meant))
    });
    if *path == target.path && same_section {
        Retargeted::No
    } else {
        Retargeted::Yes
    }
}

/// What one of the two checks that search found over all the changes it applies to.
#[derive(Default)]
struct Verdict {
    findings: Vec<String>,
    /// The distinct reasons a change could not be judged.
    not_judged: Vec<String>,
    judged_any: bool,
}

impl Verdict {
    /// No change was judged and at least one could not be: the check leaves no result, only its reason.
    fn nothing_judged(&self) -> bool {
        !self.judged_any && !self.not_judged.is_empty()
    }
}

fn search_check(
    name: &str,
    scene: &CommitScene<'_>,
    changes: &[Change],
    corpus: &mut Option<Corpus>,
    world: &mut dyn CommitWorld,
    judged: &mut [Judged],
) -> Verdict {
    let mut verdict = Verdict::default();
    for (change, record) in changes.iter().zip(judged.iter_mut()) {
        if !world.applies(name, change.kind) {
            continue;
        }
        let started = Instant::now();
        let (outcome, finding, reason) = if world.time_left().is_zero() {
            (
                Outcome::NotJudged,
                None,
                Some("the time of the call ran out".to_owned()),
            )
        } else {
            let corpus = corpus.get_or_insert_with(|| Corpus::read(scene.after));
            if name == SEARCH_AGAIN {
                search_again(scene, change, corpus, world)
            } else {
                near_copy(scene, change, corpus, world)
            }
        };
        record.checks.push(Note {
            name: name.to_owned(),
            outcome,
            took_ms: started.elapsed().as_millis() as u64,
        });
        match (outcome, reason) {
            (Outcome::NotJudged, Some(reason)) => {
                if !verdict.not_judged.contains(&reason) {
                    verdict.not_judged.push(reason);
                }
            }
            _ => verdict.judged_any = true,
        }
        verdict.findings.extend(finding);
    }
    verdict
}

type OneJudgement = (Outcome, Option<String>, Option<String>);

/// Asks the search with the most distinctive words of the added text. The place is fine when the search returns
/// the document that was edited; otherwise a ticket for the place settles it.
fn search_again(
    scene: &CommitScene<'_>,
    change: &Change,
    corpus: &Corpus,
    world: &mut dyn CommitWorld,
) -> OneJudgement {
    let words = corpus.distinctive(&change.added_text);
    if words.is_empty() {
        return (
            Outcome::NotJudged,
            None,
            Some("the added text has no word that tells it apart".to_owned()),
        );
    }
    match world.search(SEARCH_AGAIN, &words.join(" ")) {
        SearchAnswer::Top { partial: true, .. } => (
            Outcome::NotJudged,
            None,
            Some("the index is partial".to_owned()),
        ),
        SearchAnswer::Top { paths, .. } if paths.contains(&change.path) => {
            (Outcome::Passed, None, None)
        }
        SearchAnswer::Top { .. } if covering_ticket(scene, change).is_some() => {
            (Outcome::Settled, None, None)
        }
        SearchAnswer::Top { paths, .. } => {
            let first: Vec<&str> = paths.iter().take(3).map(String::as_str).collect();
            let returned = if first.is_empty() {
                "no document".to_owned()
            } else {
                first.join(", ")
            };
            (
                Outcome::Failed,
                Some(format!(
                    "{} adds text whose own words the search does not find there: it returns {returned}. Grow the place the search returns, or move the text; if this place is the right one, save a ticket for it (fgos doc ticket) that says why",
                    place_label(&change.path, &change.section)
                )),
                None,
            )
        }
        SearchAnswer::OutOfTime => (
            Outcome::NotJudged,
            None,
            Some("the search ran out of time".to_owned()),
        ),
        SearchAnswer::Failed(why) => (
            Outcome::NotJudged,
            None,
            Some(format!("the search failed: {why}")),
        ),
    }
}

/// Half or more of the 8-word runs of the added text stand in one other document that is not generated.
fn near_copy(
    scene: &CommitScene<'_>,
    change: &Change,
    corpus: &Corpus,
    world: &mut dyn CommitWorld,
) -> OneJudgement {
    let runs = Corpus::runs_of(&change.added_text);
    if runs.is_empty() {
        return (Outcome::Passed, None, None);
    }
    let Some(shares) = corpus.shares(&runs, &change.path, || !world.time_left().is_zero()) else {
        return (
            Outcome::NotJudged,
            None,
            Some("the time of the call ran out".to_owned()),
        );
    };
    for (path, share) in shares.into_iter().filter(|(_, share)| share.is_copy()) {
        if matches!(world.kind(&path), Ok(Some(kind)) if kind.generated) {
            continue;
        }
        if covering_ticket(scene, change).is_some() {
            return (Outcome::Settled, None, None);
        }
        return (
            Outcome::Failed,
            Some(format!(
                "{} adds text of which {}% (runs of {RUN_WORDS} words) already stands in {path}. Grow that place instead; if this place is the right one, save a ticket for it (fgos doc ticket) that says why",
                place_label(&change.path, &change.section),
                share.percent()
            )),
            None,
        );
    }
    (Outcome::Passed, None, None)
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
    scene.branch_point.is_none_or(|tree| is_file_in(tree, path))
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
fn judge_move(scene: &CommitScene<'_>, ticket: &Saved, world: &mut dyn CommitWorld) -> Vec<String> {
    let (Some(target), Some(from)) = (&ticket.target, &ticket.from) else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    let whole_file = from.section.is_empty() && from.path != target.path;
    if whole_file || area_of(&from.path) != area_of(&target.path) {
        let named = match ticket
            .request
            .as_deref()
            .and_then(|r| r.strip_prefix("plan:"))
        {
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
    let wanted_fragment = target
        .section
        .last()
        .map(|t| (heading_anchor(t), github_slug(t)));
    let linked =
        clickable(&old)
            .iter()
            .any(|link| match local_destination(&from.path, &link.target) {
                Ok(Some(destination)) if destination.path == target.path => {
                    match &wanted_fragment {
                        Some((anchor, slug)) => {
                            destination.fragment.is_empty()
                                || destination.fragment == *anchor
                                || destination.fragment == *slug
                        }
                        None => true,
                    }
                }
                _ => false,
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

/// The paths the request of a ticket must name for the new file `path` it targets: that file, and for a whole-file
/// move the old one too.
fn requested_for(ticket: &Saved, path: &str) -> Vec<String> {
    let mut paths = vec![path.to_owned()];
    if let Some(from) = ticket.from.as_ref().filter(|from| {
        ticket.decision == Decision::Move && from.section.is_empty() && from.path != path
    }) {
        paths.insert(0, from.path.clone());
    }
    paths
}

/// What each ticket that targets a new file of this commit is worth, judged again from its request alone (the
/// creation checks of `fgos doc ticket` ran in the writer's hands and cannot be trusted at commit). A ticket whose
/// request does not satisfy them is left out, and its reasons come back with the path of the file, for
/// `target-matches` to say.
fn vet_tickets(
    scene: &CommitScene<'_>,
    changes: &[Change],
    world: &mut dyn CommitWorld,
) -> (Vec<Saved>, Vec<(String, String)>) {
    let mut kept = Vec::new();
    let mut refused = Vec::new();
    for ticket in scene.tickets {
        let mut reasons: Vec<(String, String)> = Vec::new();
        for change in changes.iter().filter(|c| c.kind == ChangeKind::NewFile) {
            if !ticket
                .target
                .as_ref()
                .is_some_and(|p| p.path == change.path)
            {
                continue;
            }
            let found = if ticket.decision.allows_text() {
                let owned = requested_for(ticket, &change.path);
                let paths: Vec<&str> = owned.iter().map(String::as_str).collect();
                request_findings(ticket.request.as_deref(), &paths, world)
            } else {
                vec![format!(
                    "decision {} allows no new text",
                    ticket.decision.as_str()
                )]
            };
            reasons.extend(found.into_iter().map(|f| {
                (
                    change.path.clone(),
                    format!("ticket {} does not cover {}: {f}", ticket.id, change.path),
                )
            }));
        }
        if reasons.is_empty() {
            kept.push(ticket.clone());
        } else {
            refused.extend(reasons);
        }
    }
    (kept, refused)
}

fn target_matches(
    scene: &CommitScene<'_>,
    changes: &[Change],
    refused: &[(String, String)],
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
                    let why: Vec<&str> = refused
                        .iter()
                        .filter(|(path, _)| *path == change.path)
                        .map(|(_, reason)| reason.as_str())
                        .collect();
                    if why.is_empty() {
                        findings.push(format!("{} is a new file and {NO_TICKET}", change.path));
                    } else {
                        findings.extend(why.into_iter().map(str::to_owned));
                    }
                }
            }
            ChangeKind::NewSection => {
                // A file that is not on the default branch yet is the work of one branch: its sections follow it.
                if !on_default_branch(scene, &change.path) {
                    continue;
                }
                let held = scene.tickets.iter().any(|t| {
                    t.target.as_ref().is_some_and(|p| {
                        p.path == change.path && covers(&p.section, &change.anchors)
                    })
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
    let mut budget = MESSAGE_CHARS.saturating_sub(header.chars().count() + 1 + tail + 40);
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
