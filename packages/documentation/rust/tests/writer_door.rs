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
