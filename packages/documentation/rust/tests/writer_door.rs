//! The write door's ticket and the checks of its `write` moment, over a fake world: the ticket reads its locate file
//! with the normalizer attest and handoff use, each of the four checks has a case that passes and one that does not,
//! and the store keeps tickets where a worker and a head can both write.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use fgos_documentation::writer_door::answer::AnswerFacts;
use fgos_documentation::writer_door::checks::{
    judge_write, Fail, Kind, PlanFacts, Step, World, WriteReport,
};
use fgos_documentation::writer_door::store;
use fgos_documentation::writer_door::ticket::{Decision, Intended, Search, Ticket};
use serde_json::{json, Value};

const TARGET: &str = "docs/platform/git/spec.md";

fn search() -> Search {
    Search {
        complete: true,
        state: "ready".into(),
        stale_documents: None,
    }
}

/// The locate file of a grow: the target needs no reason, the other candidate has one.
fn grow_input() -> Value {
    json!({
        "claim": "A worktree with live uncommitted work is never reclaimed.",
        "decision": "grow",
        "target": { "path": TARGET, "section": ["Rules", "Reclaim"] },
        "alsoEdits": [{ "path": "docs/platform/runner/spec.md" }],
        "locate": {
            "query": "worktree reclaim",
            "candidates": [
                { "path": TARGET },
                { "path": "docs/platform/runner/spec.md", "why_not": "states the runner side only" },
                { "path": "docs/platform/a.md", "why_not": "another subject" }
            ],
            "mentions": [
                { "path": "docs/platform/git/old.md", "missedBySearch": true, "handling": "unaffected" }
            ]
        }
    })
}

/// The same ticket aimed at a file the search did not return: the old target now needs a reason like the others.
fn retarget(mut input: Value, path: &str) -> Value {
    input["target"] = json!({ "path": path });
    input["locate"]["candidates"] = json!([
        { "path": TARGET, "why_not": "states another thing" },
        { "path": "docs/platform/runner/spec.md", "why_not": "runner side only" },
        { "path": "docs/platform/a.md", "why_not": "another subject" }
    ]);
    input
}

fn ticket(input: &Value) -> Ticket {
    Ticket::from_input(input, Intended::None, search()).unwrap()
}

/// The answer a writer holds: two parts, the target first in the first, one document the search missed.
fn answer(state: &str, partial: bool, stale: Option<u64>) -> AnswerFacts {
    let mut data = json!({
        "partial": partial,
        "state": state,
        "parts": [
            { "candidates": [
                { "path": TARGET }, { "path": "docs/platform/runner/spec.md" },
                { "path": "docs/platform/a.md" }, { "path": "docs/platform/fourth.md" } ],
              "mentions": [{ "term": "reclaim", "total": 1, "truncated": false, "sections": [
                { "path": "docs/platform/git/old.md", "section": [], "line": 3, "missedBySearch": true } ] }] },
            { "candidates": [{ "path": "docs/platform/runner/spec.md" }] }
        ]
    });
    if let Some(stale) = stale {
        data["staleDocuments"] = json!(stale);
    }
    AnswerFacts::from_value(&json!({ "ok": true, "data": data })).unwrap()
}

#[derive(Default)]
struct Fake {
    files: BTreeMap<String, String>,
    kinds: BTreeMap<String, Kind>,
    blocks: Vec<String>,
    rows: BTreeMap<String, bool>,
    plans: BTreeMap<String, PlanFacts>,
}

impl Fake {
    fn with_target() -> Fake {
        let mut fake = Fake::default();
        fake.files.insert(
            TARGET.into(),
            "# Git\n\n## Rules\n\n### Reclaim\n\ntext\n".into(),
        );
        fake.files
            .insert("docs/platform/git/old.md".into(), "# Old\n".into());
        fake
    }
}

impl World for Fake {
    fn exists(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }
    fn read(&self, path: &str) -> Result<String, String> {
        self.files.get(path).cloned().ok_or("missing".into())
    }
    fn classify(&mut self, path: &str) -> Result<Option<Kind>, String> {
        Ok(self.kinds.get(path).cloned())
    }
    fn placement_blocks(&mut self, _: &str) -> Result<Vec<String>, String> {
        Ok(self.blocks.clone())
    }
    fn row_open(&mut self, id: &str) -> Result<Option<bool>, String> {
        Ok(self.rows.get(id).copied())
    }
    fn plan(&mut self, dir: &str) -> Result<Option<PlanFacts>, String> {
        Ok(self.plans.get(dir).cloned())
    }
}

fn step(name: &str, on_fail: Fail) -> Step {
    Step {
        name: name.into(),
        on_fail,
        project_command: false,
    }
}

fn write_moment() -> Vec<Vec<Step>> {
    vec![vec![
        step("search-complete", Fail::Record),
        step("candidates-reviewed", Fail::Refuse),
        step("target-writable", Fail::Refuse),
        step("new-file-admitted", Fail::Refuse),
    ]]
}

fn judge(input: &Value, answer: &AnswerFacts, world: &mut Fake) -> WriteReport {
    judge_write(&ticket(input), answer, &write_moment(), world)
}

fn findings_of(report: &WriteReport, name: &str) -> Vec<String> {
    report
        .groups
        .iter()
        .flatten()
        .find(|c| c.name == name)
        .map(|c| c.findings.clone())
        .unwrap_or_default()
}

#[test]
fn a_ticket_takes_the_locate_file_attest_takes_and_refuses_what_that_normalizer_refuses() {
    let ready = ticket(&grow_input());
    assert_eq!(ready.decision, Decision::Grow);
    assert!(ready.id.starts_with("t-"));
    // The locate part is exactly the normalized file: the grown target has no reason, a mention keeps its handling.
    let value = ready.to_value();
    assert_eq!(value["locate"]["mentions"][0]["handling"], "unaffected");
    assert_eq!(
        value["alsoEdits"][0]["path"],
        "docs/platform/runner/spec.md"
    );
    // The same file with a candidate that has no reason, or a mention with no handling, is refused as attest would.
    let mut no_reason = grow_input();
    no_reason["locate"]["candidates"][1] = json!({ "path": "docs/platform/runner/spec.md" });
    let refusal = Ticket::from_input(&no_reason, Intended::None, search()).unwrap_err();
    assert!(refusal.message.contains("requires why_not"), "{refusal}");
    let mut no_handling = grow_input();
    no_handling["locate"]["mentions"][0]
        .as_object_mut()
        .unwrap()
        .remove("handling");
    let refusal = Ticket::from_input(&no_handling, Intended::None, search()).unwrap_err();
    assert!(refusal.message.contains("requires handling"), "{refusal}");
}

#[test]
fn a_ticket_is_refused_for_a_missing_part_and_the_host_keys_are_not_the_writers_to_set() {
    for (key, what) in [
        ("claim", "claim"),
        ("decision", "decision"),
        ("locate", "locate"),
        ("target", "target"),
    ] {
        let mut input = grow_input();
        input.as_object_mut().unwrap().remove(key);
        let refusal = Ticket::from_input(&input, Intended::None, search()).unwrap_err();
        assert!(refusal.message.contains(what), "{key}: {refusal}");
    }
    let mut moves = grow_input();
    moves["decision"] = json!("move");
    assert!(Ticket::from_input(&moves, Intended::None, search())
        .unwrap_err()
        .message
        .contains("requires from"));
    let mut elsewhere = grow_input();
    elsewhere["from"] = json!({ "path": TARGET });
    assert!(Ticket::from_input(&elsewhere, Intended::None, search())
        .unwrap_err()
        .message
        .contains("only decision move takes from"));
    // `ask` and `no-place` allow no text, so they need no target; the host's own keys are never read from the input.
    let mut ask = grow_input();
    ask["decision"] = json!("ask");
    ask.as_object_mut().unwrap().remove("target");
    ask["locate"]["candidates"][0]["why_not"] = json!("two places fit");
    ask["intended"] = json!({ "path": "docs/forged.md" });
    ask["search"] = json!({ "complete": true });
    let asked = Ticket::from_input(
        &ask,
        Intended::parse("docs/meant.md#Where").unwrap(),
        Search {
            complete: false,
            state: "indexing".into(),
            stale_documents: Some(4),
        },
    )
    .unwrap();
    let value = asked.to_value();
    assert_eq!(
        value["intended"],
        json!({ "path": "docs/meant.md", "section": "Where" })
    );
    assert_eq!(
        value["search"],
        json!({ "complete": false, "state": "indexing", "staleDocuments": 4 })
    );
    assert!(value.get("target").is_none());
}

#[test]
fn the_place_meant_before_the_search_is_read_from_the_flag_and_from_an_answer() {
    assert_eq!(Intended::parse("none").unwrap(), Intended::None);
    assert_eq!(
        Intended::parse("docs/a.md#Sec").unwrap().label(),
        "docs/a.md#Sec"
    );
    assert!(Intended::parse("../a.md").is_err());
    assert!(Intended::parse("docs/a.md#").is_err());
    // An answer that says nothing, or none, is the same: no first idea, never a changed place.
    assert_eq!(Intended::from_answer(&json!({})), Intended::None);
    assert_eq!(
        Intended::from_answer(&json!({ "intended": "none" })),
        Intended::None
    );
    assert_eq!(
        Intended::from_answer(&json!({ "intended": { "path": "docs/a.md" } })),
        Intended::At {
            path: "docs/a.md".into(),
            section: None
        }
    );
}

#[test]
fn search_complete_passes_a_ready_answer_and_only_records_a_partial_one_with_its_stale_count() {
    let mut world = Fake::with_target();
    let ready = judge(&grow_input(), &answer("ready", false, None), &mut world);
    assert!(findings_of(&ready, "search-complete").is_empty());
    let partial = judge(
        &grow_input(),
        &answer("indexing", true, Some(7)),
        &mut world,
    );
    let findings = findings_of(&partial, "search-complete");
    assert!(
        findings[0].contains("indexing") && findings[0].contains("7 documents"),
        "{findings:?}"
    );
    // The failure is recorded on the ticket and stops nothing.
    assert!(partial.passed, "{:?}", partial.blocking());
    let facts = answer("indexing", true, Some(7)).search();
    assert!(!facts.complete);
    assert_eq!(facts.stale_documents, Some(7));
}

#[test]
fn candidates_reviewed_wants_the_first_three_of_each_part_and_every_missed_mention_accounted_for() {
    let mut world = Fake::with_target();
    let passes = judge(&grow_input(), &answer("ready", false, None), &mut world);
    assert!(findings_of(&passes, "candidates-reviewed").is_empty());
    // Only the first three of a part count: the fourth candidate needs no reason.
    let mut forgotten = grow_input();
    forgotten["locate"]["candidates"] = json!([{ "path": TARGET }]);
    let report = judge(&forgotten, &answer("ready", false, None), &mut world);
    let findings = findings_of(&report, "candidates-reviewed");
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(findings
        .iter()
        .any(|f| f.contains("docs/platform/runner/spec.md")));
    assert!(findings.iter().any(|f| f.contains("docs/platform/a.md")));
    assert!(!findings.iter().any(|f| f.contains("fourth.md")));
    assert!(!report.passed);
    // A missed mention with no handling in the ticket is refused.
    let mut unhandled = grow_input();
    unhandled["locate"]["mentions"] = json!([]);
    let report = judge(&unhandled, &answer("ready", false, None), &mut world);
    assert!(findings_of(&report, "candidates-reviewed")
        .iter()
        .any(|f| f.contains("docs/platform/git/old.md") && f.contains("missed")));
}

#[test]
fn target_writable_passes_a_section_in_force_and_refuses_history_generated_and_missing_places() {
    let mut world = Fake::with_target();
    let ready = answer("ready", false, None);
    assert!(findings_of(&judge(&grow_input(), &ready, &mut world), "target-writable").is_empty());
    world.kinds.insert(
        TARGET.into(),
        Kind {
            name: "history".into(),
            generated: false,
        },
    );
    assert!(
        findings_of(&judge(&grow_input(), &ready, &mut world), "target-writable")[0]
            .contains("history")
    );
    world.kinds.insert(
        TARGET.into(),
        Kind {
            name: "generated-doc".into(),
            generated: true,
        },
    );
    assert!(
        findings_of(&judge(&grow_input(), &ready, &mut world), "target-writable")[0]
            .contains("generated")
    );
    world.kinds.clear();
    let mut no_section = grow_input();
    no_section["target"]["section"] = json!("Not there");
    assert!(
        findings_of(&judge(&no_section, &ready, &mut world), "target-writable")[0]
            .contains("has no section")
    );
    let gone = retarget(grow_input(), "docs/platform/gone.md");
    assert!(
        findings_of(&judge(&gone, &ready, &mut world), "target-writable")[0]
            .contains("does not exist")
    );
    // A ticket that allows no text names no place to judge.
    let mut ask = retarget(grow_input(), "docs/platform/gone.md");
    ask["decision"] = json!("ask");
    assert!(findings_of(&judge(&ask, &ready, &mut world), "target-writable").is_empty());
}

fn create_input(request: Option<&str>) -> Value {
    let mut input = retarget(grow_input(), "docs/platform/git/new.md");
    input["decision"] = json!("create");
    if let Some(request) = request {
        input["request"] = json!(request);
    }
    input
}

#[test]
fn new_file_admitted_wants_a_request_that_is_an_open_row_or_a_running_plan_naming_the_exact_file() {
    let ready = answer("ready", false, None);
    let mut world = Fake::with_target();
    world.rows.insert("p-open".into(), true);
    world.rows.insert("p-shut".into(), false);
    world.plans.insert(
        "261127-1003-plan".into(),
        PlanFacts {
            status: "running".into(),
            footprint: vec!["docs/platform/git/new.md".into(), "docs/other/**".into()],
        },
    );
    world.plans.insert(
        "261127-1004-draft".into(),
        PlanFacts {
            status: "ready".into(),
            footprint: vec!["docs/platform/git/new.md".into()],
        },
    );
    world.plans.insert(
        "261127-1005-glob".into(),
        PlanFacts {
            status: "running".into(),
            footprint: vec!["docs/platform/**".into()],
        },
    );
    let name = "new-file-admitted";
    assert!(findings_of(
        &judge(&create_input(Some("p-open")), &ready, &mut world),
        name
    )
    .is_empty());
    assert!(findings_of(
        &judge(
            &create_input(Some("plan:261127-1003-plan")),
            &ready,
            &mut world
        ),
        name
    )
    .is_empty());
    for (request, why) in [
        ("p-shut", "closed"),
        ("p-none", "no such backlog row"),
        ("plan:261127-1004-draft", "not running"),
        ("plan:261127-1005-glob", "does not name"),
        ("plan:missing", "no such plan"),
    ] {
        let report = judge(&create_input(Some(request)), &ready, &mut world);
        let findings = findings_of(&report, name);
        assert!(
            findings.iter().any(|f| f.contains(why)),
            "{request}: {findings:?}"
        );
        assert!(!report.passed);
    }
    // Convention refuses the path.
    world.blocks = vec!["docs/platform/git/new.md is not a place Convention admits".into()];
    let report = judge(&create_input(Some("p-open")), &ready, &mut world);
    assert!(findings_of(&report, name)[0].contains("Convention"));
}

#[test]
fn a_new_file_with_no_request_is_refused_with_the_way_to_ask_and_never_a_new_area_or_split() {
    let ready = answer("ready", false, None);
    let mut world = Fake::with_target();
    let report = judge(&create_input(None), &ready, &mut world);
    let findings = findings_of(&report, "new-file-admitted");
    assert!(
        findings[0].contains("decision ask") && findings[0].contains("lead or head"),
        "{findings:?}"
    );
    for word in ["area", "split", "kind"] {
        assert!(!findings[0].contains(word), "{word}: {}", findings[0]);
    }
    // The same ticket saved as ask writes no file and passes.
    let mut ask = create_input(None);
    ask["decision"] = json!("ask");
    assert!(judge(&ask, &ready, &mut world).passed);
    // A whole-file move to a new path needs a request that names both files; a section move into a file there is not.
    let mut file_move = retarget(grow_input(), "docs/platform/git/moved.md");
    file_move["decision"] = json!("move");
    file_move["from"] = json!({ "path": "docs/platform/git/old.md" });
    assert!(!findings_of(&judge(&file_move, &ready, &mut world), "new-file-admitted").is_empty());
    world.plans.insert(
        "p".into(),
        PlanFacts {
            status: "running".into(),
            footprint: vec![
                "docs/platform/git/old.md".into(),
                "docs/platform/git/moved.md".into(),
            ],
        },
    );
    file_move["request"] = json!("plan:p");
    assert!(findings_of(&judge(&file_move, &ready, &mut world), "new-file-admitted").is_empty());
    let mut section_move = grow_input();
    section_move["decision"] = json!("move");
    section_move["from"] = json!({ "path": "docs/platform/git/old.md", "section": "Old" });
    assert!(findings_of(
        &judge(&section_move, &ready, &mut world),
        "new-file-admitted"
    )
    .is_empty());
}

#[test]
fn a_group_that_failed_stops_the_next_one_and_a_check_of_another_moment_is_named_not_run() {
    let ready = answer("ready", false, None);
    let mut world = Fake::with_target();
    let gone = retarget(grow_input(), "docs/platform/gone.md");
    let groups = vec![
        vec![
            step("target-writable", Fail::Refuse),
            step("links", Fail::Refuse),
        ],
        vec![step("search-complete", Fail::Record)],
    ];
    let report = judge_write(&ticket(&gone), &ready, &groups, &mut world);
    assert_eq!(report.groups.len(), 1, "the second group never ran");
    assert!(!report.passed);
    assert_eq!(report.skipped[0].name, "links");
    let mut command = step("project-check", Fail::Refuse);
    command.project_command = true;
    let report = judge_write(&ticket(&grow_input()), &ready, &[vec![command]], &mut world);
    assert!(report.passed);
    assert_eq!(report.skipped[0].name, "project-check");
}

#[test]
fn tickets_are_kept_in_an_ignored_directory_and_the_old_ones_go_with_the_next_save() {
    let checkout = tempfile::tempdir().unwrap();
    let now = SystemTime::now();
    let first = store::save(checkout.path(), "t-aaaaaaaaaaaa", "{}", now).unwrap();
    assert_eq!(
        std::fs::read_to_string(checkout.path().join(".fgos-doc/.gitignore")).unwrap(),
        "*\n"
    );
    assert!(first.exists());
    // Saving the same id again replaces the file; a ticket is not older than 14 days at once.
    store::save(checkout.path(), "t-aaaaaaaaaaaa", "{\"v\":1}", now).unwrap();
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "{\"v\":1}");
    // A save 15 days later prunes it and keeps the new one.
    let later = now + store::KEEP + Duration::from_secs(24 * 60 * 60);
    let second = store::save(checkout.path(), "t-bbbbbbbbbbbb", "{}", later).unwrap();
    assert!(!first.exists());
    assert!(second.exists());
}

#[cfg(unix)]
#[test]
fn tickets_are_never_written_through_a_symbolic_link() {
    let checkout = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), checkout.path().join(".fgos-doc")).unwrap();
    let error =
        store::save(checkout.path(), "t-cccccccccccc", "{}", SystemTime::now()).unwrap_err();
    assert!(error.to_string().contains("symbolic link"), "{error}");
    assert!(std::fs::read_dir(elsewhere.path())
        .unwrap()
        .next()
        .is_none());
}

// ---- the `commit` moment: what a change is, and which ticket judges which change ------------------------------

mod commit_moment {
    use super::*;
    use fgos_documentation::doc_checks::DocTree;
    use fgos_documentation::writer_door::changes::{changes_of, in_locate_corpus, ChangeKind};
    use fgos_documentation::writer_door::commit::{
        judge_commit, refusal_message, CommitReport, CommitScene, CommitWorld, Committer,
        MESSAGE_CHARS, MESSAGE_LINES,
    };
    use fgos_documentation::writer_door::ticket::Saved;

    #[derive(Default, Clone)]
    struct Memory(BTreeMap<String, String>);

    impl Memory {
        fn of(files: &[(&str, &str)]) -> Memory {
            Memory(
                files
                    .iter()
                    .map(|(p, t)| ((*p).to_owned(), (*t).to_owned()))
                    .collect(),
            )
        }
    }

    impl DocTree for Memory {
        fn files(&self) -> Vec<String> {
            self.0.keys().cloned().collect()
        }
        fn exists(&self, path: &str) -> bool {
            self.0.contains_key(path)
        }
        fn read(&self, path: &str) -> Result<String, String> {
            self.0.get(path).cloned().ok_or_else(|| "missing".into())
        }
    }

    #[derive(Default)]
    struct Outside {
        generated: Vec<String>,
        plans: BTreeMap<String, PlanFacts>,
    }

    impl CommitWorld for Outside {
        fn kind(&mut self, path: &str) -> Result<Option<Kind>, String> {
            Ok(Some(Kind {
                name: "spec".into(),
                generated: self.generated.iter().any(|g| g == path),
            }))
        }
        fn plan(&mut self, dir: &str) -> Result<Option<PlanFacts>, String> {
            Ok(self.plans.get(dir).cloned())
        }
    }

    const SPEC: &str = "docs/platform/git/spec.md";
    const OLD: &str = "# Git\n\n## Rules\n\nOne rule.\n";

    fn commit_moment() -> Vec<Vec<Step>> {
        vec![vec![
            step("links", Fail::Refuse),
            step("target-matches", Fail::Refuse),
            step("promised-edits", Fail::Refuse),
        ]]
    }

    fn saved(value: Value) -> Saved {
        let mut value = value;
        value["id"] = json!("t-0123456789ab");
        Saved::from_value(&value).unwrap()
    }

    struct Run {
        head: Memory,
        branch: Option<Memory>,
        after: Memory,
        paths: Vec<String>,
        tickets: Vec<Saved>,
        merge: bool,
        committer: Committer,
        links: Vec<String>,
        outside: Outside,
    }

    impl Run {
        fn new(head: &[(&str, &str)], after: &[(&str, &str)]) -> Run {
            let after = Memory::of(after);
            let head = Memory::of(head);
            let paths = after
                .0
                .iter()
                .filter(|(p, t)| head.0.get(*p) != Some(*t))
                .map(|(p, _)| p.clone())
                .collect();
            Run {
                branch: Some(head.clone()),
                head,
                after,
                paths,
                tickets: Vec::new(),
                merge: false,
                committer: Committer::Agent("worker-1".into()),
                links: Vec::new(),
                outside: Outside::default(),
            }
        }
        fn judge(&mut self) -> CommitReport {
            let scene = CommitScene {
                after: &self.after,
                head: &self.head,
                branch_point: self.branch.as_ref().map(|t| t as &dyn DocTree),
                paths: &self.paths,
                tickets: &self.tickets,
                new_text_words: 40,
                merge: self.merge,
                committer: &self.committer,
            };
            judge_commit(&scene, &commit_moment(), &self.links, &mut self.outside)
        }
    }

    fn findings(report: &CommitReport, name: &str) -> Vec<String> {
        report
            .groups
            .iter()
            .flatten()
            .filter(|c| c.name == name)
            .flat_map(|c| c.findings.clone())
            .collect()
    }

    fn many_words(n: usize) -> String {
        vec!["word"; n].join(" ")
    }

    #[test]
    fn a_new_file_a_new_heading_and_a_grown_place_are_the_three_changes_and_a_rewording_or_a_small_edit_is_none() {
        let new_file = changes_of(SPEC, None, "# A\n\ntext here\n", 40);
        assert_eq!(new_file.len(), 1);
        assert_eq!(new_file[0].kind, ChangeKind::NewFile);

        let with_section = format!("{OLD}\n## Reclaim\n\nA claim.\n");
        let sections = changes_of(SPEC, Some(OLD), &with_section, 40);
        assert_eq!(sections.len(), 1, "{sections:?}");
        assert_eq!(sections[0].kind, ChangeKind::NewSection);
        assert_eq!(sections[0].section, ["Git", "Reclaim"], "the heading path, outermost first");

        // A heading reworded in place is not a new section; one added beside it is.
        let reworded = OLD.replace("## Rules", "## The rules");
        assert!(changes_of(SPEC, Some(OLD), &reworded, 40).is_empty());
        let reworded_and_added = format!("{reworded}\n## Reclaim\n\nA claim.\n");
        let both = changes_of(SPEC, Some(OLD), &reworded_and_added, 40);
        assert_eq!(both.len(), 1, "{both:?}");
        assert_eq!(both[0].section, ["Git", "Reclaim"]);

        // The words added over the words removed, in one hunk, reach the threshold or they do not.
        let grown = format!("# Git\n\n## Rules\n\nOne rule. {}\n", many_words(40));
        let hunk = changes_of(SPEC, Some(OLD), &grown, 40);
        assert_eq!(hunk.len(), 1, "{hunk:?}");
        assert_eq!(hunk[0].kind, ChangeKind::Grown);
        assert_eq!(hunk[0].section, ["Git", "Rules"]);
        let small = format!("# Git\n\n## Rules\n\nOne rule. {}\n", many_words(39));
        assert!(changes_of(SPEC, Some(OLD), &small, 40).is_empty());
        // Two small hunks are two edits, never one grown place.
        let two = format!(
            "# Git\n\nintro {}\n\n## Rules\n\nOne rule.\n\nlast {}\n",
            many_words(30),
            many_words(30)
        );
        assert!(changes_of(SPEC, Some(OLD), &two, 40).is_empty());
    }

    #[test]
    fn only_documents_of_the_locate_corpus_count() {
        assert!(in_locate_corpus("docs/platform/git/spec.md"));
        assert!(!in_locate_corpus("plans/reports/x.md"));
        assert!(!in_locate_corpus("docs/platform/git/data.json"));
        assert!(!in_locate_corpus("src/docs/a.md"));
    }

    #[test]
    fn a_generated_file_is_not_a_change() {
        let mut run = Run::new(&[], &[("docs/decisions/index.md", "# Index\n\nrows\n")]);
        run.outside.generated.push("docs/decisions/index.md".into());
        let report = run.judge();
        assert!(report.changes.is_empty());
        assert!(report.passed);
    }

    #[test]
    fn a_new_file_needs_the_ticket_whose_target_is_that_file() {
        let after = [(SPEC, "# Git\n\ntext\n")];
        let mut run = Run::new(&[], &after);
        let refused = run.judge();
        assert!(!refused.passed);
        assert!(
            findings(&refused, "target-matches")[0].contains("is a new file and no ticket names it"),
            "{:?}",
            refused.blocking()
        );
        // A ticket for another file is not the ticket of this one.
        run.tickets = vec![saved(
            json!({"decision": "create", "target": {"path": "docs/platform/other.md"}}),
        )];
        assert!(!run.judge().passed);
        run.tickets = vec![saved(json!({"decision": "create", "target": {"path": SPEC}}))];
        assert!(run.judge().passed);
    }

    #[test]
    fn a_new_section_of_a_file_on_the_default_branch_needs_a_ticket_for_that_file_and_heading_and_it_covers_the_headings_below() {
        let after = format!("{OLD}\n## Reclaim\n\nA claim.\n\n### Detail\n\nMore.\n");
        let mut run = Run::new(&[(SPEC, OLD)], &[(SPEC, &after)]);
        let report = run.judge();
        // `Reclaim` and `Detail` are two new headings; the first change is the section, its child is another.
        assert!(!report.passed, "{:?}", report.changes);
        run.tickets = vec![saved(json!({
            "decision": "grow", "target": {"path": SPEC, "section": ["Reclaim"]}
        }))];
        assert!(run.judge().passed, "one ticket covers the heading and those below it");
        // A ticket for the file alone names no heading; one for a sibling heading covers nothing here.
        run.tickets = vec![saved(json!({"decision": "grow", "target": {"path": SPEC}}))];
        assert!(!run.judge().passed);
        run.tickets = vec![saved(json!({
            "decision": "grow", "target": {"path": SPEC, "section": ["Rules"]}
        }))];
        assert!(!run.judge().passed);
    }

    #[test]
    fn a_file_that_is_not_on_the_default_branch_needs_no_ticket_for_its_further_sections_and_one_that_is_does() {
        let after = format!("{OLD}\n## Reclaim\n\nA claim.\n");
        let mut run = Run::new(&[(SPEC, OLD)], &[(SPEC, &after)]);
        // Added on this branch: the default branch at the branch point does not hold it.
        run.branch = Some(Memory::default());
        assert!(run.judge().passed);
        // Held by the default branch: the section is new there and needs its ticket.
        run.branch = Some(Memory::of(&[(SPEC, OLD)]));
        assert!(!run.judge().passed);
        // A default branch nobody can name counts every file as on it, so the check is the strict one.
        run.branch = None;
        assert!(!run.judge().passed);
    }

    #[test]
    fn an_edit_inside_an_existing_section_needs_no_ticket_and_a_ticket_whose_target_is_not_in_the_commit_is_not_looked_at() {
        let edited = OLD.replace("One rule.", "One rule, said better.");
        let mut run = Run::new(&[(SPEC, OLD)], &[(SPEC, &edited)]);
        assert!(run.judge().passed);
        // A stale ticket for a file this commit does not touch promises an edit nobody made, and is left alone.
        run.tickets = vec![saved(json!({
            "decision": "grow",
            "target": {"path": "docs/platform/runner/spec.md"},
            "alsoEdits": [{"path": "docs/platform/runner/other.md"}]
        }))];
        assert!(run.judge().passed);
    }

    #[test]
    fn a_promised_edit_counts_when_it_is_in_this_commit_or_already_on_the_branch_and_otherwise_is_refused_with_the_way_out() {
        let other = "docs/platform/runner/spec.md";
        let after_spec = format!("{OLD}\n## Reclaim\n\nA claim.\n");
        let ticket = saved(json!({
            "decision": "grow",
            "target": {"path": SPEC, "section": ["Reclaim"]},
            "alsoEdits": [{"path": other, "section": "Notes"}]
        }));
        let head = [(SPEC, OLD), (other, "# Runner\n\n## Notes\n\nold\n")];
        // Neither staged nor on the branch.
        let mut run = Run::new(&head, &[(SPEC, &after_spec), (other, "# Runner\n\n## Notes\n\nold\n")]);
        run.tickets = vec![ticket.clone()];
        let refused = run.judge();
        assert!(!refused.passed);
        let said = &findings(&refused, "promised-edits")[0];
        assert!(said.contains("commit that edit first, or together"), "{said}");
        // Staged with this commit.
        let mut run = Run::new(&head, &[(SPEC, &after_spec), (other, "# Runner\n\n## Notes\n\nnew\n")]);
        run.tickets = vec![ticket.clone()];
        assert!(run.judge().passed);
        // Already on the branch: HEAD holds it, the default branch at the branch point does not.
        let mut run = Run::new(
            &[(SPEC, OLD), (other, "# Runner\n\n## Notes\n\nnew\n")],
            &[(SPEC, &after_spec), (other, "# Runner\n\n## Notes\n\nnew\n")],
        );
        run.branch = Some(Memory::of(&head));
        run.tickets = vec![ticket];
        assert!(run.judge().passed);
    }

    #[test]
    fn a_move_leaves_a_link_in_the_old_place_and_a_whole_file_or_another_area_needs_a_running_plan_naming_both_paths() {
        let old_file = "docs/platform/git/spec.md";
        let new_file = "docs/platform/git/rules.md";
        let head_old = "# Git\n\n## Reclaim\n\nA claim.\n\n## Rest\n\nx\n";
        let head_new = "# Rules\n\n## Rules\n\nhere\n";
        let moved = |link: &str| {
            format!("# Git\n\n## Reclaim\n\n{link}\n\n## Rest\n\nx\n")
        };
        let new_after = "# Rules\n\n## Rules\n\nhere\n\n## Reclaim\n\nA claim.\n";
        let ticket = saved(json!({
            "decision": "move",
            "from": {"path": old_file, "section": ["Reclaim"]},
            "target": {"path": new_file, "section": ["Reclaim"]}
        }));
        let head = [(old_file, head_old), (new_file, head_new)];
        let mut run = Run::new(
            &head,
            &[(old_file, &moved("Moved to [rules](rules.md#reclaim).")), (new_file, new_after)],
        );
        run.tickets = vec![ticket.clone()];
        assert!(run.judge().passed, "{:?}", run.judge().blocking());
        let mut run = Run::new(&head, &[(old_file, &moved("Gone.")), (new_file, new_after)]);
        run.tickets = vec![ticket];
        let refused = run.judge();
        assert!(
            findings(&refused, "target-matches")[0].contains("holds no link to it"),
            "{:?}",
            refused.blocking()
        );

        // A whole file, and a section into another area, are refused with the way to open the request.
        let whole = saved(json!({
            "decision": "move",
            "from": {"path": old_file},
            "target": {"path": "docs/platform/git/moved.md"},
        }));
        let cross = saved(json!({
            "decision": "move",
            "from": {"path": old_file, "section": ["Reclaim"]},
            "target": {"path": "docs/platform/runner/spec.md", "section": ["Reclaim"]},
        }));
        for ticket in [whole.clone(), cross.clone()] {
            let target = ticket.target.clone().unwrap().path;
            let mut run = Run::new(&[(old_file, head_old)], &[(old_file, head_old), (&target, new_after)]);
            run.tickets = vec![ticket];
            let refused = run.judge();
            assert!(!refused.passed);
            assert!(
                findings(&refused, "target-matches").iter().any(|f| f.contains("fgos backlog add")),
                "{:?}",
                refused.blocking()
            );
        }
        // A running plan whose footprint names both paths is the request.
        let with_plan = |ticket: Saved, status: &str, footprint: &[&str]| {
            let mut ticket = ticket;
            ticket.request = Some("plan:260101-0000-x".into());
            let target = ticket.target.clone().unwrap().path;
            let mut run = Run::new(&[(old_file, head_old)], &[(old_file, head_old), (&target, new_after)]);
            run.tickets = vec![ticket];
            run.outside.plans.insert(
                "260101-0000-x".into(),
                PlanFacts {
                    status: status.into(),
                    footprint: footprint.iter().map(|f| (*f).to_owned()).collect(),
                },
            );
            run.judge()
        };
        let both = [old_file, "docs/platform/git/moved.md"];
        assert!(findings(&with_plan(whole.clone(), "running", &both), "target-matches")
            .iter()
            .all(|f| !f.contains("fgos backlog add")));
        assert!(!with_plan(whole.clone(), "running", &[old_file]).passed, "one path is not both");
        assert!(!with_plan(whole, "draft", &both).passed, "a plan that is not running is no request");
    }

    #[test]
    fn a_merge_runs_the_link_findings_and_none_of_the_checks_that_need_a_ticket() {
        let mut run = Run::new(&[], &[(SPEC, "# Git\n\ntext\n")]);
        run.merge = true;
        run.links = vec!["docs/platform/git/spec.md:3: dead link".into()];
        let report = run.judge();
        assert!(!report.passed, "the link rule still refuses");
        assert_eq!(report.blocking().len(), 1);
        assert!(report.skipped.iter().any(|s| s.name == "target-matches" && s.reason.contains("merge")));
        run.links.clear();
        assert!(run.judge().passed, "a new file in a merge needs no ticket");
    }

    #[test]
    fn a_persons_commit_records_what_needs_a_ticket_and_still_refuses_for_a_dead_link() {
        let mut run = Run::new(&[], &[(SPEC, "# Git\n\ntext\n")]);
        run.committer = Committer::Person;
        let report = run.judge();
        assert!(report.passed, "{:?}", report.blocking());
        assert_eq!(report.recorded().len(), 1);
        assert!(report.recorded()[0].contains("is a new file"));
        run.links = vec!["docs/platform/git/spec.md:3: dead link".into()];
        let report = run.judge();
        assert!(!report.passed);
        assert!(report.blocking()[0].starts_with("links:"));
        // The same commit by an agent refuses.
        run.committer = Committer::Agent("worker-1".into());
        run.links.clear();
        assert!(!run.judge().passed);
    }

    #[test]
    fn the_refusal_stands_alone_in_twenty_lines_and_two_thousand_characters_however_many_findings() {
        let files: Vec<(String, String)> = (0..60)
            .map(|n| (format!("docs/platform/area-{n}/{}.md", "very-long-name-".repeat(6)), "# T\n\ntext\n".into()))
            .collect();
        let after: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        let mut run = Run::new(&[], &after);
        let report = run.judge();
        assert_eq!(report.blocking().len(), 60);
        let text = refusal_message(&report).unwrap();
        assert!(text.lines().count() <= MESSAGE_LINES, "{text}");
        assert!(text.chars().count() <= MESSAGE_CHARS, "{} chars", text.chars().count());
        for command in ["fgos doc locate ", "fgos doc ticket ", "fgos doc check "] {
            assert!(text.contains(command), "{command} is in {text}");
        }
        assert!(text.contains("(and "), "the findings left out are counted: {text}");
        // Nothing refuses: nothing to say.
        run.tickets = Vec::new();
        run.committer = Committer::Person;
        assert!(refusal_message(&run.judge()).is_none());
    }

    #[test]
    fn saved_tickets_are_read_back_and_a_file_that_is_no_ticket_is_named_and_never_followed() {
        let checkout = tempfile::tempdir().unwrap();
        assert_eq!(store::load(checkout.path()), (Vec::new(), Vec::new()));
        let tickets = checkout.path().join(".fgos-doc/tickets");
        std::fs::create_dir_all(&tickets).unwrap();
        std::fs::write(
            tickets.join("t-a.json"),
            r#"{"v":1,"id":"t-a","decision":"create","target":{"path":"docs/platform/x.md"},"alsoEdits":[]}"#,
        )
        .unwrap();
        std::fs::write(tickets.join("t-b.json"), "not json").unwrap();
        #[cfg(unix)]
        {
            let elsewhere = checkout.path().join("elsewhere.json");
            std::fs::write(&elsewhere, "{}").unwrap();
            std::os::unix::fs::symlink(&elsewhere, tickets.join("t-c.json")).unwrap();
        }
        let (read, notes) = store::load(checkout.path());
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].id, "t-a");
        assert!(notes.iter().any(|n| n.contains("t-b.json")), "{notes:?}");
        #[cfg(unix)]
        assert!(notes.iter().any(|n| n.contains("t-c.json") && n.contains("not a plain file")), "{notes:?}");
    }
}
