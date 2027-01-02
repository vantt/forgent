//! `fgos coding plan check`: every rule of the plan contract over plan directories written here, with every read
//! outside the plan files answered by a stub port (the referee's own rules are owned by
//! `packages/supervision/rust/tests/portfolio_verdict.rs`, the placement check's by the authority check tests). One
//! case runs the real port against a fake host, one the shared fixture portfolio, and one the built binary.

use fgos_coding::authority::check::{PlanRow, Problem, Violation};
use fgos_coding::authority::QuestionState;
use fgos_coding::plan::port::{
    Collision, HostPort, ModelIds, Placement, PlanPort, Record, RecordClaim, RefereeFinding,
    Verdict,
};
use fgos_coding::plan::rules::{
    resolve_legacy_status, Checker, PlanResult, AUTHORITY_MAP_REQUIRED_FROM,
    BACKLOG_SOURCE_REQUIRED_FROM, FOOTPRINT_REQUIRED_FROM, KEEP_OPEN_REQUIRED_FROM,
    REALITY_CHECK_REQUIRED_FROM, ROW_BY_SOURCE_REQUIRED_FROM, UNATTENDED_RUN_REQUIRED_FROM,
};
use fgos_coding::plan::{run, Answer, Request, Selection};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static ROOTS: AtomicUsize = AtomicUsize::new(0);

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// The port of these cases: each read answers what the case set, and every call is logged.
struct Stub {
    plan: Result<Verdict, String>,
    portfolio: Result<Verdict, String>,
    model: Result<Option<ModelIds>, String>,
    placement: Result<Placement, String>,
    questions: BTreeMap<String, Result<QuestionState, String>>,
    machines: Result<BTreeSet<String>, String>,
    generated: Vec<String>,
    records: BTreeMap<String, Result<Option<Record>, String>>,
    rows: BTreeMap<String, Result<Option<String>, String>>,
    calls: RefCell<Vec<String>>,
    sent: RefCell<Vec<Vec<PlanRow>>>,
}

fn accept() -> Verdict {
    Verdict {
        verdict: "accept".into(),
        findings: vec![],
        collisions: vec![],
    }
}

fn finding(code: &str, nodes: &[&str], evidence: &str, class: &str) -> RefereeFinding {
    RefereeFinding {
        code: code.into(),
        class: class.into(),
        nodes: nodes.iter().map(|n| n.to_string()).collect(),
        evidence: Some(serde_json::Value::String(evidence.into())),
    }
}

fn blocking(code: &str, nodes: &[&str], evidence: &str) -> RefereeFinding {
    finding(code, nodes, evidence, "blocking")
}

fn reject(findings: Vec<RefereeFinding>) -> Verdict {
    Verdict {
        verdict: "reject".into(),
        findings,
        collisions: vec![],
    }
}

impl Default for Stub {
    fn default() -> Self {
        Stub {
            plan: Ok(accept()),
            portfolio: Ok(accept()),
            model: Ok(None),
            placement: Ok(Placement::default()),
            questions: BTreeMap::new(),
            machines: Ok(BTreeSet::new()),
            generated: vec![],
            records: BTreeMap::new(),
            rows: BTreeMap::new(),
            calls: RefCell::new(vec![]),
            sent: RefCell::new(vec![]),
        }
    }
}

impl Stub {
    fn log(&self, call: String) {
        self.calls.borrow_mut().push(call);
    }

    fn called(&self, prefix: &str) -> Vec<String> {
        self.calls
            .borrow()
            .iter()
            .filter(|c| c.starts_with(prefix))
            .cloned()
            .collect()
    }
}

impl PlanPort for Stub {
    fn referee_plan(&self, dir: &Path) -> Result<Verdict, String> {
        self.log(format!(
            "plan {}",
            dir.file_name().unwrap().to_string_lossy()
        ));
        self.plan.clone()
    }
    fn referee_portfolio(
        &self,
        _plans_root: &Path,
        focus: Option<&str>,
    ) -> Result<Verdict, String> {
        self.log(format!("portfolio {}", focus.unwrap_or("*")));
        self.portfolio.clone()
    }
    fn model_ids(&self) -> Result<Option<ModelIds>, String> {
        self.log("model".into());
        self.model.clone()
    }
    fn placement(&self, rows: &[PlanRow]) -> Result<Placement, String> {
        self.log("placement".into());
        self.sent.borrow_mut().push(rows.to_vec());
        self.placement.clone()
    }
    fn question(&self, id: &str) -> Result<QuestionState, String> {
        self.log(format!("question {id}"));
        self.questions
            .get(id)
            .cloned()
            .unwrap_or(Ok(QuestionState::Unknown))
    }
    fn record(&self, name: &str) -> Result<Option<Record>, String> {
        self.log(format!("record {name}"));
        self.records.get(name).cloned().unwrap_or(Ok(None))
    }
    fn row_status(&self, id: &str) -> Result<Option<String>, String> {
        self.log(format!("row {id}"));
        self.rows.get(id).cloned().unwrap_or(Ok(None))
    }
    fn machines(&self) -> Result<BTreeSet<String>, String> {
        self.log("machines".into());
        self.machines.clone()
    }
    fn generated_files(&self) -> Result<Vec<String>, String> {
        self.log("generated".into());
        Ok(self.generated.clone())
    }
}

/// A scratch project; its plans live under `<root>/plans`. Dropping it removes the directory, so a test run
/// leaves nothing in the temp directory.
struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn project() -> Scratch {
    let root = fgos_process::test_support::temp_dir().join(format!(
        "fgos-coding-plan-check-{}-{}",
        std::process::id(),
        ROOTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("plans")).unwrap();
    Scratch(fs::canonicalize(root).unwrap())
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Writes plan `name` and answers its directory.
fn add(root: &Path, name: &str, text: &str) -> PathBuf {
    let dir = root.join("plans").join(name);
    write(&dir.join("plan.md"), text);
    dir
}

const SECTIONS: &str = "## Outcome\nx\n## Acceptance criteria\nx\n## Non-goals\nx\n## Owner questions\nnone\n## Risks and rollback\nx\n";
const ROWS: [&str; 2] = [
    "| 1 | a | - | `src/a/` | 1 | ready |",
    "| 2 | b | - | `src/b/` | 1 | ready |",
];

fn table(rows: &[&str]) -> String {
    format!(
        "## Phases\n\n| id | title | depends-on | footprint | wave | status |\n|---|---|---|---|---|---|\n{}\n\n",
        rows.join("\n")
    )
}

/// A plan that passes every rule; `fm` overrides or (with `None`) drops frontmatter keys.
fn plan_with(fm: &[(&str, Option<&str>)], rows: &[&str], tail: &str) -> String {
    let mut meta: Vec<(String, String)> = [
        ("contract", "plan-v1"),
        ("title", "T"),
        ("status", "ready"),
        ("priority", "P2"),
        ("blockedBy", "[]"),
        ("footprint", "[src/a/, src/b/]"),
        ("base", SHA),
        ("source", "[DISCUSSION.md]"),
        ("created", "2026-11-17"),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    for (key, value) in fm {
        meta.retain(|(k, _)| k != key);
        if let Some(value) = value {
            meta.push((key.to_string(), value.to_string()));
        }
    }
    let lines: Vec<String> = meta.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    format!(
        "---\n{}\n---\n\n# T\n\n{tail}{}",
        lines.join("\n"),
        table(rows)
    )
}

fn plan(fm: &[(&str, Option<&str>)]) -> String {
    plan_with(fm, &ROWS, SECTIONS)
}

fn messages(notes: &[fgos_coding::plan::rules::Note]) -> Vec<String> {
    notes.iter().map(|n| n.message.clone()).collect()
}

/// The errors of one plan checked alone with `stub`.
fn errors_with(stub: &Stub, text: &str) -> Vec<String> {
    let root = project();
    let dir = add(&root, "p", text);
    messages(
        &Checker::new(stub, root.to_path_buf())
            .check_plan_dir(&dir, None)
            .errors,
    )
}

fn errors_of(text: &str) -> Vec<String> {
    errors_with(&Stub::default(), text)
}

fn check(stub: &Stub, dir: &Path) -> PlanResult {
    Checker::new(stub, dir.parent().unwrap().parent().unwrap().to_path_buf())
        .check_plan_dir(dir, None)
}

fn has(errors: &[String], needle: &str) -> bool {
    errors.iter().any(|e| e.contains(needle))
}

#[test]
fn a_plan_with_every_key_section_and_a_phase_table_passes() {
    let root = project();
    let dir = add(&root, "good", &plan(&[]));
    let result = check(&Stub::default(), &dir);
    assert_eq!(messages(&result.errors), Vec::<String>::new());
    assert!(!result.legacy);
}

#[test]
fn a_draft_created_on_or_after_the_footprint_day_needs_a_footprint_and_an_older_one_is_exempt() {
    let draft = |created: &str, footprint: Option<&str>| {
        plan_with(
            &[
                ("status", Some("draft")),
                ("created", Some(created)),
                ("footprint", footprint),
                ("base", None),
                ("source", Some("[DISCUSSION.md, p-abcdef2345]")),
            ],
            &["| 1 | a | - | `src/a/` | 1 | draft |"],
            SECTIONS,
        )
    };
    let footprint = |text: String| -> Vec<String> {
        errors_of(&text)
            .into_iter()
            .filter(|e| e.starts_with("footprint"))
            .collect()
    };
    assert_eq!(
        footprint(draft(FOOTPRINT_REQUIRED_FROM, None)),
        vec![format!("footprint is required at every status for a plan created on or after {FOOTPRINT_REQUIRED_FROM}")]
    );
    assert_eq!(
        footprint(draft(FOOTPRINT_REQUIRED_FROM, Some("[]"))).len(),
        1
    );
    assert!(footprint(draft(FOOTPRINT_REQUIRED_FROM, Some("[src/a/]"))).is_empty());
    assert!(footprint(draft("2026-11-30", None)).is_empty());
}

#[test]
fn a_done_plan_whose_closing_report_names_a_source_row_as_debt_lists_it_in_keep_open() {
    let row = "p-abcdef2345";
    let other = "p-bcdefg2345";
    let done = |created: &str, keep_open: Option<&str>| {
        plan_with(
            &[
                ("status", Some("done")),
                ("created", Some(created)),
                ("source", Some(&format!("[DISCUSSION.md, {row}]"))),
                ("keepOpen", keep_open),
            ],
            &["| 1 | a | - | `src/a/` | 1 | done |"],
            SECTIONS,
        )
    };
    let report = format!("# Closing\n\n## Rows\n\n- {row} done\n\n## Named debt\n\n- Criterion 5: leftover ({row}).\n- unrelated {other}\n\n## Additions\n\n- {row}\n");
    let root = project();
    let cases = [
        (
            "unlisted",
            done(KEEP_OPEN_REQUIRED_FROM, None),
            Some(("lead-closing-report.md", report.clone())),
        ),
        (
            "listed",
            done(KEEP_OPEN_REQUIRED_FROM, Some(&format!("[{row}]"))),
            Some(("lead-closing-report.md", report.clone())),
        ),
        (
            "older",
            done("2026-12-08", None),
            Some(("lead-closing-report.md", report.clone())),
        ),
        (
            "outside-source",
            done(KEEP_OPEN_REQUIRED_FROM, None),
            Some(("closing.md", format!("## Named debt\n\n- {other}\n"))),
        ),
        (
            "no-closing-report",
            done(KEEP_OPEN_REQUIRED_FROM, None),
            None,
        ),
        (
            "no-heading",
            done(KEEP_OPEN_REQUIRED_FROM, None),
            Some(("closing.md", format!("# Closing\n\n- {row}\n"))),
        ),
    ];
    for (name, text, report) in &cases {
        let dir = add(&root, name, text);
        if let Some((file, body)) = report {
            write(&dir.join("reports").join(file), body);
        }
    }
    let stub = Stub::default();
    let errors = |name: &str| messages(&check(&stub, &root.join("plans").join(name)).errors);
    assert_eq!(
        errors("unlisted"),
        vec![format!("reports/lead-closing-report.md names source row {row} under Named debt, but keepOpen does not list it")]
    );
    for name in [
        "listed",
        "older",
        "outside-source",
        "no-closing-report",
        "no-heading",
    ] {
        assert!(errors(name).is_empty(), "{name}: {:?}", errors(name));
    }
}

#[test]
fn a_missing_key_and_a_missing_section_are_each_named() {
    let errors = errors_of(&plan_with(&[("source", None)], &ROWS, "## Outcome\nx\n"));
    assert!(errors.iter().any(|e| e.starts_with("source must be")));
    assert!(errors.contains(&"missing section: acceptance criteria".to_owned()));
}

#[test]
fn a_plan_created_on_or_after_the_cutoff_cites_a_backlog_id_and_an_older_one_is_exempt() {
    let with = |created: &str, source: &str| {
        errors_of(&plan(&[
            ("created", Some(created)),
            ("source", Some(source)),
        ]))
    };
    assert!(with("2026-11-21", "[DISCUSSION.md]").is_empty());
    assert!(has(
        &with(BACKLOG_SOURCE_REQUIRED_FROM, "[DISCUSSION.md]"),
        "source must cite at least one backlog id"
    ));
    assert!(has(
        &with(BACKLOG_SOURCE_REQUIRED_FROM, "[DISCUSSION.md, p-1]"),
        "source must cite at least one backlog id"
    ));
    assert!(with(
        BACKLOG_SOURCE_REQUIRED_FROM,
        "[DISCUSSION.md, p-abcdef2345]"
    )
    .is_empty());
}

#[test]
fn a_footprint_row_file_must_be_in_source_and_an_older_plan_only_warns() {
    let stub = Stub::default();
    let run = |created: &str, status: &str, source: &str| {
        let dir = project();
        let path = add(
            &dir,
            "p",
            &plan(&[
                ("created", Some(created)),
                ("status", Some(status)),
                ("source", Some(source)),
                (
                    "footprint",
                    Some("[plans/backlog/p-abcdef2345-x.md, src/a/]"),
                ),
            ]),
        );
        let result = check(&stub, &path);
        (messages(&result.errors), messages(&result.warnings))
    };
    let held = "a plan holds a row only through source";
    let (errors, _) = run(
        ROW_BY_SOURCE_REQUIRED_FROM,
        "draft",
        "[DISCUSSION.md, p-bcdefg2345]",
    );
    assert!(has(&errors, held));
    let (errors, _) = run(
        ROW_BY_SOURCE_REQUIRED_FROM,
        "draft",
        "[DISCUSSION.md, p-abcdef2345]",
    );
    assert!(!has(&errors, held));
    let (errors, warnings) = run("2026-12-19", "running", "[DISCUSSION.md]");
    assert!(!has(&errors, held));
    assert!(has(&warnings, held));
    let (errors, warnings) = run(ROW_BY_SOURCE_REQUIRED_FROM, "done", "[DISCUSSION.md]");
    assert!(!has(&errors, held) && !has(&warnings, held));
}

#[test]
fn a_legacy_status_is_refused_with_the_contract_value_to_write_and_its_first_word_is_read() {
    assert_eq!(resolve_legacy_status("partial"), Some("draft"));
    assert_eq!(
        resolve_legacy_status("deferred until later"),
        Some("withdrawn")
    );
    assert_eq!(resolve_legacy_status("partial (phase 1)"), Some("draft"));
    assert_eq!(resolve_legacy_status("constructor"), None);
    let errors = errors_of(&plan(&[("status", Some("in-progress"))]));
    assert!(errors
        .iter()
        .any(|e| e.contains("\"in-progress\"") && e.contains("write \"running\"")));
    let errors = errors_of(&plan(&[("status", Some("constructor"))]));
    assert!(errors
        .iter()
        .any(|e| e.contains("\"constructor\"") && !e.contains("write")));
    assert!(has(
        &errors_of(&plan(&[("status", Some("parked"))])),
        "status \"parked\" is not one of"
    ));
}

#[test]
fn footprint_and_base_are_required_once_a_plan_is_ready() {
    let errors = errors_of(&plan(&[("footprint", None), ("base", None)]));
    assert!(errors.contains(&"footprint is required when status is ready".to_owned()));
    assert!(errors.contains(&"base is required when status is ready".to_owned()));
    assert!(errors_of(&plan(&[
        ("status", Some("draft")),
        ("footprint", None),
        ("base", None)
    ]))
    .is_empty());
}

#[test]
fn a_list_key_that_is_not_a_list_is_refused_by_name() {
    assert!(errors_of(&plan(&[("blockedBy", Some("some-plan"))]))
        .contains(&"blockedBy must be a list of plan directory names".to_owned()));
    assert!(errors_of(&plan(&[("footprint", Some("src/a/"))]))
        .contains(&"footprint must be a list of repo-relative paths or globs".to_owned()));
}

#[test]
fn a_lead_line_the_record_does_not_answer_is_an_identity_role() {
    assert!(has(
        &errors_of(&plan(&[("lead", Some("not a role"))])),
        "lead must be an Identity role"
    ));
    assert!(errors_of(&plan(&[
        ("status", Some("running")),
        ("lead", Some("lead:S6A"))
    ]))
    .is_empty());
}

fn record(status: &str, claim: Option<Option<&str>>) -> Record {
    Record {
        status: Some(status.to_owned()),
        claim: claim.map(|base| RecordClaim {
            holder: "head:lead-x".to_owned(),
            base: base.map(str::to_owned),
        }),
    }
}

/// A stub whose record holds `record` for plan `p`.
fn recorded(record: Record) -> Stub {
    Stub {
        records: BTreeMap::from([("p".to_owned(), Ok(Some(record)))]),
        ..Stub::default()
    }
}

#[test]
fn record_holder_lets_a_running_plan_with_no_lead_line_pass() {
    // The file still says draft and names no lead and no base: the record holds all three.
    let text = plan(&[("status", Some("draft")), ("base", None)]);
    let stub = recorded(record("running", Some(Some(SHA))));
    assert_eq!(errors_with(&stub, &text), Vec::<String>::new());
    // Nor does a plan the record does not know need the line.
    assert!(errors_of(&plan(&[("status", Some("running"))])).is_empty());
}

#[test]
fn record_holder_decides_over_the_files_lines_and_a_running_plan_with_no_claim_is_an_error() {
    // A stale lead line is not read, and the claim's base is judged instead of the file's.
    let stale = plan(&[("lead", Some("not a role"))]);
    let stub = recorded(record("running", Some(Some("short"))));
    assert_eq!(
        errors_with(&stub, &stale),
        vec!["base must be a full 40-character commit sha".to_owned()]
    );
    let errors = errors_with(&recorded(record("running", None)), &plan(&[]));
    assert!(
        has(&errors, "running but holds no claim"),
        "no claim is named: {errors:?}"
    );
    // A ready plan needs no claim, and its file's base line still counts.
    assert!(errors_with(&recorded(record("ready", None)), &plan(&[])).is_empty());
    // Nor a base line: the handover to ready ended the claim, and the base is a fact of the next one.
    let unbased = plan(&[("base", None)]);
    assert_eq!(
        errors_with(&recorded(record("ready", None)), &unbased),
        Vec::<String>::new()
    );
    // Judged as ready before the handover, the plan still needs the claim's base.
    let root = project();
    let dir = add(&root, "p", &unbased);
    let stub = recorded(record("draft", Some(None)));
    let judged = Checker::new(&stub, root.to_path_buf()).check_plan_dir(&dir, Some("ready"));
    assert_eq!(
        messages(&judged.errors),
        vec!["base is required when status is ready".to_owned()]
    );
}

#[test]
fn record_holder_leaves_as_ready_its_meaning_and_fails_by_name_when_the_host_cannot_answer() {
    let root = project();
    let dir = add(&root, "p", &plan(&[("status", Some("draft"))]));
    let stub = recorded(record("running", None));
    let judged = Checker::new(&stub, root.to_path_buf()).check_plan_dir(&dir, Some("ready"));
    assert_eq!(judged.status.as_deref(), Some("ready"));
    assert_eq!(messages(&judged.errors), Vec::<String>::new());

    let silent = Stub {
        records: BTreeMap::from([("p".to_owned(), Err("no store".to_owned()))]),
        ..Stub::default()
    };
    assert_eq!(
        errors_with(&silent, &plan(&[])),
        vec!["cannot read plan:p from the record: no store".to_owned()]
    );
}

#[test]
fn record_holder_is_asked_by_all_only_for_plans_whose_file_states_no_ended_status() {
    let root = project();
    add(&root, "live", &plan(&[]));
    add(&root, "old", &plan(&[("status", Some("withdrawn"))]));
    add(&root, "over", &plan(&[("status", Some("done"))]));
    let stub = Stub::default();
    Checker::new(&stub, root.to_path_buf()).check_all(&root.join("plans"));
    assert_eq!(stub.called("record "), vec!["record live".to_owned()]);
}

#[cfg(unix)]
#[test]
fn record_holder_reads_the_hosts_record_an_unknown_item_as_none_and_a_failure_by_name() {
    let root = project();
    let host = root.join("fake-host.sh");
    let shown = serde_json::json!({"contract": "fgos.v1", "data": {"address": "plan:known", "status": "running", "claim": {"holder": "head:lead-x", "host": "h", "base": SHA}}});
    fgos_process::test_support::install_script(
        &host,
        format!(
            "#!/bin/sh\ncase \"$3\" in\nplan:known) printf '%s' '{shown}';;\nplan:new) echo 'backlog: unknown-item' >&2; exit 1;;\n*) echo 'store-open-failed' >&2; exit 1;;\nesac\n"
        )
        .as_bytes(),
    );
    let port = HostPort::new(Ok(host), root.clone(), root.clone());
    let names = ["known", "new", "broken"].map(str::to_owned);
    let records = port.records(&names);
    assert_eq!(
        records["known"],
        Ok(Some(record("running", Some(Some(SHA)))))
    );
    assert_eq!(records["new"], Ok(None));
    assert_eq!(
        port.row_status("p-aaaaaaaaaa"),
        Err("fgos backlog show p-aaaaaaaaaa gave no answer: store-open-failed".to_owned())
    );
    assert_eq!(
        records["broken"],
        Err("fgos backlog show plan:broken gave no answer: store-open-failed".to_owned())
    );
}

#[test]
fn a_host_is_a_machine_id_and_one_identity_does_not_know_is_a_warning_while_an_unreadable_identity_warns_once(
) {
    let root = project();
    let none = add(&root, "none", &plan(&[]));
    let known = add(&root, "known", &plan(&[("host", Some("fg-known-abc123"))]));
    let unknown = add(
        &root,
        "unknown",
        &plan(&[("host", Some("fg-other-xyz789"))]),
    );
    let bad = add(&root, "bad", &plan(&[("host", Some("Not_A_Machine"))]));
    let draft = add(
        &root,
        "draft",
        &plan(&[("status", Some("draft")), ("host", Some("fg-other-xyz789"))]),
    );
    let stub = Stub {
        machines: Ok(["fg-known-abc123".to_owned()].into()),
        ..Stub::default()
    };
    let checker = Checker::new(&stub, root.clone());
    let of = |dir: &Path| checker.check_plan_dir(dir, None);
    assert!(
        of(&none).warnings.is_empty()
            && of(&known).warnings.is_empty()
            && of(&known).errors.is_empty()
    );
    let unknown_result = of(&unknown);
    assert!(unknown_result.errors.is_empty());
    assert!(messages(&unknown_result.warnings)
        .iter()
        .any(|w| w.contains("fg-other-xyz789") && w.contains("Identity knows")));
    assert!(has(
        &messages(&of(&bad).errors),
        "host must be an Identity machine id"
    ));
    assert!(of(&draft).warnings.is_empty());
    assert_eq!(
        stub.called("machines").len(),
        1,
        "Identity is read once per run"
    );

    let unreadable = Stub {
        machines: Err("identity unreadable".into()),
        ..Stub::default()
    };
    let checker = Checker::new(&unreadable, root.to_path_buf());
    let first = checker.check_plan_dir(&unknown, None).warnings.len();
    let second = checker.check_plan_dir(&unknown, None).warnings.len();
    assert_eq!(
        first + second,
        1,
        "an unreadable Identity warns once and goes on"
    );
    assert_eq!(unreadable.called("machines").len(), 1);
}

#[test]
fn the_phases_are_judged_by_the_referee_unless_they_are_history_or_the_table_is_already_refused() {
    let rows = [
        "| 1 | a | - | `src/a/` | 1 | ready |",
        "| 2 | b | - | `src/a/file.mjs` | 1 | ready |",
    ];
    let stub = Stub {
        plan: Ok(reject(vec![
            blocking("exclusion-in-one-layer", &["1", "2"], "shared src/a/"),
            finding("declared-layer-order", &["2"], "x", "advisory"),
        ])),
        ..Stub::default()
    };
    assert_eq!(
        errors_with(&stub, &plan_with(&[], &rows, SECTIONS)),
        vec!["phases: exclusion-in-one-layer (1, 2): shared src/a/"]
    );
    assert_eq!(stub.called("plan").len(), 1);
    let done_rows: Vec<String> = rows.iter().map(|r| r.replace("ready", "done")).collect();
    let done_rows: Vec<&str> = done_rows.iter().map(String::as_str).collect();
    assert!(errors_with(&stub, &plan_with(&[], &done_rows, SECTIONS)).is_empty());
    assert!(errors_with(
        &stub,
        &plan_with(&[("status", Some("done"))], &rows, SECTIONS)
    )
    .is_empty());
    let zero_wave = errors_with(
        &stub,
        &plan_with(&[], &["| 1 | a | - | `src/a/` | 0 | ready |"], SECTIONS),
    );
    assert!(zero_wave.contains(&"phase 1: wave must be an integer from 1".to_owned()));
    assert_eq!(
        stub.called("plan").len(),
        1,
        "history and a refused table are never sent"
    );

    let bare = Stub {
        plan: Ok(reject(vec![])),
        ..Stub::default()
    };
    assert!(errors_with(&bare, &plan_with(&[], &rows, SECTIONS))
        .contains(&"phases: the referee rejected without naming a finding".to_owned()));
    let down = Stub {
        plan: Err("Rust host binary unavailable".into()),
        ..Stub::default()
    };
    assert!(errors_with(&down, &plan_with(&[], &rows, SECTIONS))
        .contains(&"cannot judge the phases: Rust host binary unavailable".to_owned()));
}

#[test]
fn an_invalid_footprint_entry_fails_a_ready_or_running_plan_only() {
    let stub = Stub {
        plan: Ok(reject(vec![blocking(
            "footprint-entry-invalid",
            &["1"],
            "../outside",
        )])),
        ..Stub::default()
    };
    let phases = |errors: Vec<String>| -> Vec<String> {
        errors
            .into_iter()
            .filter(|e| e.starts_with("phases:"))
            .collect()
    };
    for status in ["ready", "running"] {
        let text = plan_with(
            &[("status", Some(status)), ("lead", Some("lead:S6A"))],
            &["| 1 | a | - | `../outside` | 1 | ready |"],
            SECTIONS,
        );
        assert_eq!(
            phases(errors_with(&stub, &text)),
            vec!["phases: footprint-entry-invalid (1): ../outside"],
            "{status}"
        );
    }
    let draft = plan_with(
        &[("status", Some("draft"))],
        &["| 1 | a | - | `../outside` | 1 | draft |"],
        SECTIONS,
    );
    assert!(phases(errors_with(&stub, &draft)).is_empty());
    let both = Stub {
        plan: Ok(reject(vec![
            blocking("footprint-entry-invalid", &["1"], "x"),
            blocking("exclusion-in-one-layer", &["1", "2"], "shared"),
        ])),
        ..Stub::default()
    };
    assert_eq!(
        phases(errors_with(&both, &draft)),
        vec!["phases: exclusion-in-one-layer (1, 2): shared"]
    );
}

#[test]
fn a_table_without_waves_is_sent_to_the_referee_and_a_mixed_one_fails_by_the_referees_layer_missing(
) {
    let stub = Stub::default();
    let no_column = plan(&[])
        .replace("| wave ", "")
        .replace("| 1 | ready |", "| ready |");
    assert_eq!(errors_with(&stub, &no_column), Vec::<String>::new());
    let empty = plan_with(
        &[],
        &[
            "| 1 | a | - | `src/a/` |  | ready |",
            "| 2 | b | - | `src/b/` |  | ready |",
        ],
        SECTIONS,
    );
    assert_eq!(errors_with(&stub, &empty), Vec::<String>::new());
    assert_eq!(
        stub.called("plan").len(),
        2,
        "both tables are judged by the referee"
    );
    let mixed = Stub {
        plan: Ok(reject(vec![blocking(
            "layer-missing",
            &["2"],
            "other units declare layers; this one does not",
        )])),
        ..Stub::default()
    };
    let text = plan_with(
        &[],
        &[
            "| 1 | a | - | `src/a/` | 1 | ready |",
            "| 2 | b | - | `src/b/` |  | ready |",
        ],
        SECTIONS,
    );
    assert_eq!(
        errors_with(&mixed, &text),
        vec!["phases: layer-missing (2): other units declare layers; this one does not"]
    );
}

#[test]
fn a_malformed_phase_table_is_refused_at_every_status_and_a_missing_one_only_when_ready_or_running()
{
    assert!(has(
        &errors_of(&plan(&[]).replace("| status ", "")),
        "phase table lacks columns: status"
    ));
    assert!(errors_of(&plan_with(
        &[],
        &[
            "| 1 | t | - |  | 1 | ready |",
            "| 2 | t | - | `src/b/` | 1 | ready |"
        ],
        SECTIONS
    ))
    .contains(&"phase 1: footprint is empty".to_owned()));
    let draft =
        |rows: &[&str], tail: &str| errors_of(&plan_with(&[("status", Some("draft"))], rows, tail));
    assert!(draft(
        &[
            "| 1 | t | - | `a/` | 1 | draft |",
            "| 1 | u | - | `b/` | 2 | draft |"
        ],
        SECTIONS
    )
    .contains(&"phase id 1 appears twice".to_owned()));
    for wave in ["0", "1.5", "x", "-1"] {
        assert!(
            draft(
                &[&format!("| 1 | t | - | `a/` | {wave} | draft |")],
                SECTIONS
            )
            .contains(&"phase 1: wave must be an integer from 1".to_owned()),
            "{wave:?}"
        );
    }
    assert!(draft(&["| 1 | t | 9 | `a/` | 1 | draft |"], SECTIONS)
        .contains(&"phase 1: depends on unknown phase 9".to_owned()));
    assert!(draft(&[], SECTIONS).contains(&"phase table has no rows".to_owned()));
    let second = format!("{SECTIONS}\n| id | footprint |\n|---|---|\n| 1 | a/ |\n");
    assert!(draft(&["| 1 | t | - | `a/` | 1 | draft |"], &second)
        .iter()
        .any(|e| e.starts_with("2 tables have a footprint column")));
    let no_table = |status: &str| {
        let text = plan_with(
            &[("status", Some(status)), ("lead", Some("lead:S6A"))],
            &[],
            SECTIONS,
        );
        errors_of(&text[..text.find("## Phases").unwrap()])
    };
    assert!(!no_table("draft").contains(&"no phase table with a footprint column".to_owned()));
    assert!(no_table("ready").contains(&"no phase table with a footprint column".to_owned()));
    assert!(no_table("running").contains(&"no phase table with a footprint column".to_owned()));
}

#[test]
fn a_phase_file_with_more_than_eight_numbered_steps_warns_unless_fenced_or_history() {
    let warnings = |file: &str, status: &str, row_status: &str| {
        let root = project();
        let rows = [
            format!("| 1 | [a](phase-01.md) | - | `src/a/` | 1 | {row_status} |"),
            ROWS[1].to_owned(),
        ];
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let dir = add(
            &root,
            "p",
            &plan_with(&[("status", Some(status))], &rows, SECTIONS),
        );
        write(&dir.join("phase-01.md"), file);
        let result = check(&Stub::default(), &dir);
        (messages(&result.errors), messages(&result.warnings))
    };
    let steps = |n: usize| {
        let list: Vec<String> = (1..=n)
            .map(|i| format!("{i}. step\n   1. nested"))
            .collect();
        format!(
            "# Phase 1\n\n## Steps\n{}\n\n## Verify\n1. x\n",
            list.join("\n")
        )
    };
    assert_eq!(warnings(&steps(8), "ready", "ready"), (vec![], vec![]));
    let (errors, nine) = warnings(&steps(9), "ready", "ready");
    assert!(errors.is_empty());
    assert!(nine
        .iter()
        .any(|w| w.contains("phase-01.md") && w.contains("9 numbered steps")));
    let fenced = format!(
        "# Phase 1\n\n## Steps\n1. a\n```\n{}\n```\n2. b\n",
        (1..=9)
            .map(|i| format!("{i}. in fence"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(warnings(&fenced, "ready", "ready").1.is_empty());
    assert!(warnings(&steps(9), "done", "done").1.is_empty());
    assert!(warnings(&steps(9), "ready", "done").1.is_empty());
    assert!(warnings(&steps(9), "ready", "withdrawn").1.is_empty());
}

#[test]
fn a_ready_plan_citing_a_row_the_record_calls_done_is_flagged_by_the_row_id_whatever_the_row_files_say(
) {
    let (done, open, broken) = ("p-aaaaaaaaaa", "p-bbbbbbbbbb", "p-cccccccccc");
    let stub = Stub {
        rows: BTreeMap::from([
            (done.to_owned(), Ok(Some("done".to_owned()))),
            (open.to_owned(), Ok(Some("proposed".to_owned()))),
            (broken.to_owned(), Err("no store".to_owned())),
        ]),
        ..Stub::default()
    };
    let root = project();
    let cites = add(
        &root,
        "cites",
        &plan(&[("source", Some(&format!("[{open}, {done}, {broken}]")))]),
    );
    let running = add(
        &root,
        "running",
        &plan(&[
            ("status", Some("running")),
            ("lead", Some("lead:S6A")),
            ("source", Some(&format!("[{done}]"))),
        ]),
    );
    // Every printed file states the opposite of the record.
    write(
        &root.join(format!("plans/backlog/{done}-row.md")),
        "---\nid: p-aaaaaaaaaa\nstatus: proposed\n---\n",
    );
    write(
        &root.join(format!("plans/backlog/{open}-row.md")),
        "---\nid: p-bbbbbbbbbb\nstatus: done\n---\n",
    );
    let errors = messages(&check(&stub, &cites).errors);
    assert_eq!(
        errors
            .iter()
            .filter(|e| e.contains("already done"))
            .cloned()
            .collect::<Vec<_>>(),
        vec![format!(
            "source cites backlog row {done}, which is already done"
        )]
    );
    assert!(has(
        &errors,
        &format!("cannot read row {broken} from the record: no store")
    ));
    assert!(!has(
        &messages(&check(&stub, &running).errors),
        "already done"
    ));
}

#[test]
fn a_plan_judged_as_ready_meets_the_ready_rules_though_its_file_says_draft() {
    let root = project();
    let text = plan_with(
        &[
            ("status", Some("draft")),
            ("base", None),
            ("created", Some(UNATTENDED_RUN_REQUIRED_FROM)),
            ("source", Some("[p-abcdef2345]")),
        ],
        &ROWS,
        SECTIONS,
    );
    let dir = add(&root, "p", &text);
    let stub = Stub::default();
    let checker = Checker::new(&stub, root.to_path_buf());
    assert!(checker.check_plan_dir(&dir, None).errors.is_empty());
    let ready = messages(&checker.check_plan_dir(&dir, Some("ready")).errors);
    assert!(
        ready.contains(&"base is required when status is ready".to_owned()),
        "{ready:?}"
    );
    assert!(ready.contains(&"missing section: unattended run".to_owned()));
}

// The portfolio: one referee call per named plan, or one for --all.

fn run_paths(stub: &Stub, dirs: &[&Path]) -> Answer {
    let root = dirs[0].parent().unwrap().parent().unwrap().to_path_buf();
    run(
        &Request {
            root,
            selection: Selection::Paths(dirs.iter().map(|d| d.to_path_buf()).collect()),
            as_status: None,
            only_fast_lane: false,
            input: None,
        },
        stub,
    )
    .unwrap()
}

fn run_all(stub: &Stub, root: &Path) -> Answer {
    run(
        &Request {
            root: root.to_path_buf(),
            selection: Selection::All,
            as_status: None,
            only_fast_lane: false,
            input: None,
        },
        stub,
    )
    .unwrap()
}

fn text_lines(answer: &Answer) -> Vec<String> {
    answer.text.lines().map(str::to_owned).collect()
}

#[test]
fn several_named_plans_are_each_checked_and_one_failing_fails_the_run() {
    let root = project();
    let good1 = add(
        &root,
        "good1",
        &plan_with(&[("footprint", Some("[src/a/]"))], &[ROWS[0]], SECTIONS),
    );
    let good2 = add(
        &root,
        "good2",
        &plan_with(&[("footprint", Some("[src/b/]"))], &[ROWS[1]], SECTIONS),
    );
    let bad = add(
        &root,
        "bad",
        &plan_with(&[("source", None)], &[ROWS[0]], SECTIONS),
    );
    let stub = Stub::default();
    let both = run_paths(&stub, &[&good1, &good2]);
    assert_eq!(
        (both.exit, text_lines(&both)),
        (0, vec!["ok good1".to_owned(), "ok good2".to_owned()])
    );
    assert_eq!(
        stub.called("portfolio"),
        vec!["portfolio good1", "portfolio good2"]
    );
    let mixed = run_paths(&stub, &[&good1, &bad]);
    assert_eq!(mixed.exit, 1);
    assert!(text_lines(&mixed).contains(&"ok good1".to_owned()));
    assert!(text_lines(&mixed)
        .iter()
        .any(|l| l.starts_with("ERROR bad: source must be")));
    assert_eq!(mixed.data["ok"], false);
    assert_eq!(mixed.data["plans"][1]["dir"], "bad");
    assert_eq!(mixed.data["plans"][1]["errors"][0]["code"], "frontmatter");
}

/// No other test reads the intent: it is what `workflow propose` puts into the frame the owner approves.
#[test]
fn each_plan_answers_its_outcome_and_non_goals_text_as_its_intent() {
    let root = project();
    let sections = "## Outcome\n\nReach X.\n\n- and Y\n\n```\n# not a heading\n```\n\n## Acceptance criteria\nx\n## Non-goals\n\n- Z\n## Owner questions\nnone\n## Risks and rollback\nx\n";
    let full = add(&root, "full", &plan_with(&[], &ROWS, sections));
    let answer = run_paths(&Stub::default(), &[&full]);
    assert_eq!(
        answer.data["plans"][0]["intent"],
        serde_json::json!({ "outcome": "Reach X.\n\n- and Y\n\n```\n# not a heading\n```", "nonGoals": "- Z" })
    );
    let without = SECTIONS.replace("## Outcome\nx\n", "");
    let bare = add(&root, "bare", &plan_with(&[], &ROWS, &without));
    let answer = run_paths(&Stub::default(), &[&bare]);
    assert_eq!(
        answer.data["plans"][0]["intent"],
        serde_json::json!({ "outcome": "", "nonGoals": "x" })
    );
}

#[test]
fn a_named_plan_fails_on_a_finding_that_names_it_or_no_plan_and_another_plans_finding_or_an_overlap_is_a_warning(
) {
    let root = project();
    let one = add(&root, "one", &plan(&[]));
    let two = add(&root, "two", &plan(&[]));
    let overlap = Stub {
        portfolio: Ok(Verdict {
            verdict: "accept-with-advice".into(),
            findings: vec![finding(
                "exclusion-reported",
                &["one", "two"],
                "x",
                "advisory",
            )],
            collisions: vec![Collision {
                a: "one".into(),
                b: "two".into(),
                shared: vec!["src/a/".into(), "docs/shared.md".into()],
            }],
        }),
        ..Stub::default()
    };
    for (checked, dir, other) in [("one", &one, "two"), ("two", &two, "one")] {
        let answer = run_paths(&overlap, &[dir]);
        assert_eq!(answer.exit, 0);
        assert_eq!(text_lines(&answer), vec![format!("WARN {checked}: footprint overlaps another active plan {other} on src/a/, docs/shared.md"), format!("ok {checked}")]);
    }
    let names_one = Stub {
        portfolio: Ok(reject(vec![blocking(
            "dangling-edge",
            &["two"],
            "blockedBy names no plan",
        )])),
        ..Stub::default()
    };
    let answer = run_paths(&names_one, &[&one]);
    assert_eq!((answer.exit, text_lines(&answer)), (0, vec!["WARN one: another plan's finding, not this plan's: plans: dangling-edge (two): blockedBy names no plan".to_owned(), "ok one".to_owned()]));
    let answer = run_paths(&names_one, &[&two]);
    assert_eq!(
        (answer.exit, text_lines(&answer)),
        (
            1,
            vec!["ERROR two: plans: dangling-edge (two): blockedBy names no plan".to_owned()]
        )
    );
    let nameless = Stub {
        portfolio: Ok(reject(vec![blocking("cycle", &[], "no plan named")])),
        ..Stub::default()
    };
    assert_eq!(
        text_lines(&run_paths(&nameless, &[&one])),
        vec!["ERROR one: plans: cycle: no plan named"]
    );
    let down = Stub {
        portfolio: Err("Rust host binary unavailable".into()),
        ..Stub::default()
    };
    assert_eq!(
        text_lines(&run_paths(&down, &[&one])),
        vec!["ERROR one: cannot judge the plans together: Rust host binary unavailable"]
    );
    assert!(run_all(&down, &root)
        .text
        .contains("ERROR cannot judge the plans together: Rust host binary unavailable"));
}

#[test]
fn all_reads_one_verdict_whose_blocking_findings_fail_the_plans_they_name_and_whose_nameless_finding_fails_the_run(
) {
    let root = project();
    for name in ["a", "b", "c", "d", "one", "two"] {
        add(
            &root,
            name,
            &plan(&[
                ("lead", Some("lead:S6A")),
                (
                    "blockedBy",
                    Some(if name == "c" { "[missing-plan]" } else { "[]" }),
                ),
            ]),
        );
    }
    let stub = Stub {
        portfolio: Ok(Verdict {
            verdict: "reject".into(),
            findings: vec![
                blocking("cycle", &["a", "b"], "a -> b -> a"),
                blocking("dangling-edge", &["c"], "blockedBy names no plan"),
                blocking("footprint-empty", &["d"], "no footprint"),
                finding(
                    "exclusion-reported",
                    &["one", "two"],
                    "shared src/x/",
                    "advisory",
                ),
                blocking("cycle", &[], "no plan named"),
            ],
            collisions: vec![Collision {
                a: "one".into(),
                b: "two".into(),
                shared: vec!["src/x/".into()],
            }],
        }),
        ..Stub::default()
    };
    let answer = run_all(&stub, &root);
    assert_eq!(stub.called("portfolio"), vec!["portfolio *"]);
    let errors = |n: usize| {
        answer.data["plans"][n]["errors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["message"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(answer.data["plans"][0]["dir"], "a");
    assert_eq!(errors(0), vec!["plans: cycle (a, b): a -> b -> a"]);
    assert_eq!(errors(1), vec!["plans: cycle (a, b): a -> b -> a"]);
    assert_eq!(
        errors(2),
        vec!["plans: dangling-edge (c): blockedBy names no plan"],
        "a dangling blockedBy is the referee's alone"
    );
    assert_eq!(errors(3), vec!["plans: footprint-empty (d): no footprint"]);
    assert!(errors(4).is_empty());
    assert_eq!(
        answer.data["errors"][0]["message"],
        "plans: cycle: no plan named"
    );
    assert_eq!(answer.exit, 1);
    assert!(text_lines(&answer).contains(&"ERROR a: plans: cycle (a, b): a -> b -> a".to_owned()));
    assert!(text_lines(&answer).contains(&"WARN active plans one and two share src/x/".to_owned()));
    let clean = Stub {
        portfolio: Ok(Verdict {
            collisions: vec![Collision {
                a: "one".into(),
                b: "two".into(),
                shared: vec!["src/x/".into(), "docs/y.md".into()],
            }],
            ..accept()
        }),
        ..Stub::default()
    };
    let fine = run_all(&clean, &root);
    assert_eq!(fine.exit, 0);
    assert_eq!(
        text_lines(&fine)
            .iter()
            .filter(|l| l.starts_with("WARN"))
            .cloned()
            .collect::<Vec<_>>(),
        vec!["WARN active plans one and two share src/x/, docs/y.md"]
    );
}

#[test]
fn the_shared_fixture_portfolio_attributes_the_referees_findings_to_the_plans_it_names() {
    // The referee's answer for this fixture is what packages/supervision/rust/tests/portfolio_verdict.rs asserts.
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packages/supervision/rust/tests/fixtures/portfolio");
    let stub = Stub {
        portfolio: Ok(Verdict {
            verdict: "reject".into(),
            findings: vec![
                blocking(
                    "cycle",
                    &["cycle-a", "cycle-b"],
                    "cycle-a -> cycle-b -> cycle-a",
                ),
                blocking("dangling-edge", &["dangling"], "blockedBy names no plan"),
                finding(
                    "exclusion-reported",
                    &["overlap-one", "overlap-two"],
                    "src/shared/",
                    "advisory",
                ),
            ],
            collisions: vec![Collision {
                a: "overlap-one".into(),
                b: "overlap-two".into(),
                shared: vec!["src/shared/".into()],
            }],
        }),
        ..Stub::default()
    };
    let answer = run_all(&stub, &fixture);
    let plan = |name: &str| {
        answer.data["plans"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["dir"] == name)
            .cloned()
            .unwrap()
    };
    let plans_errors = |name: &str| {
        plan(name)["errors"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["message"].as_str().unwrap().starts_with("plans:"))
            .count()
    };
    assert_eq!(
        answer.data["plans"].as_array().unwrap().len(),
        7,
        "every fixture plan is read"
    );
    assert_eq!(plans_errors("dangling"), 1);
    assert_eq!(plans_errors("cycle-a"), 1);
    assert_eq!(plans_errors("after-finished"), 0);
    assert_eq!(plans_errors("finished"), 0);
    assert!(answer
        .text
        .contains("WARN active plans overlap-one and overlap-two share src/shared/"));
}

#[test]
fn a_legacy_plan_fails_only_on_a_legacy_or_missing_status_and_a_named_one_warns_on_the_missing_marker(
) {
    let root = project();
    let pending = add(
        &root,
        "pending",
        "---\ntitle: Old\nstatus: pending\n---\n# Old\n",
    );
    let missing = add(&root, "missing", "---\ntitle: Old\n---\n# Old\n");
    let draft = add(
        &root,
        "draft",
        "---\ntitle: Old\nstatus: draft\n---\n# Old\n",
    );
    let stub = Stub::default();
    let one = |dir: &Path| run_paths(&stub, &[dir]);
    let answer = one(&pending);
    assert_eq!(answer.exit, 1);
    assert!(
        answer
            .text
            .contains("ERROR pending: status \"pending\" is not one of")
            && answer.text.contains("write \"draft\"")
    );
    assert!(answer
        .text
        .contains("WARN pending: legacy plan: no `contract: plan-v1` marker"));
    assert!(one(&missing)
        .text
        .contains("ERROR missing: status is missing; write \"draft\""));
    let answer = one(&draft);
    assert_eq!(answer.exit, 0);
    assert!(
        answer
            .text
            .contains("WARN draft: legacy plan: no `contract: plan-v1` marker")
            && answer.text.contains("ok draft")
    );
    assert!(
        stub.called("portfolio").is_empty(),
        "a legacy plan is not a contract node"
    );

    let all = project();
    add(&all, "old", "---\ntitle: Old\nstatus: draft\n---\n# Old\n");
    add(&all, "good", &plan(&[]));
    let answer = run_all(&stub, &all);
    assert_eq!(answer.exit, 0);
    assert!(answer.text.contains("legacy 1") && answer.text.contains("draft 1"));
    assert!(!answer.text.contains("WARN"));
    add(
        &all,
        "older",
        "---\ntitle: Old\nstatus: pending\n---\n# Old\n",
    );
    assert_eq!(run_all(&stub, &all).exit, 1);
}

#[test]
fn a_frontmatter_that_is_not_valid_yaml_is_legacy_unless_the_plan_claims_the_contract() {
    let root = project();
    let old = add(&root, "old", "---\ntitle: a: b: c\nstatus: [oops\n---\n");
    let mine = add(
        &root,
        "mine",
        "---\ncontract: plan-v1\ntitle: a: b: c\nstatus: [oops\n---\n",
    );
    let stub = Stub::default();
    let old = check(&stub, &old);
    let mine = check(&stub, &mine);
    assert!(old.legacy && old.unparseable);
    assert!(!mine.legacy);
    assert!(mine.errors[0]
        .message
        .starts_with("frontmatter is not valid YAML"));
}

// The Authority map: the model and the placement check answer through the port.

const NEW: [(&str, Option<&str>); 2] = [
    ("created", Some(AUTHORITY_MAP_REQUIRED_FROM)),
    ("source", Some("[DISCUSSION.md, p-abcdef2345]")),
];

fn model_stub() -> Stub {
    let components: BTreeSet<String> =
        ["durable-file".to_owned(), "component-authority".to_owned()].into();
    let all = components
        .iter()
        .cloned()
        .chain(["CTR001".to_owned(), "yaml-parser-loads".to_owned()])
        .collect();
    Stub {
        model: Ok(Some(ModelIds { components, all })),
        ..Stub::default()
    }
}

fn with_map(status: &str, rows: &[&str]) -> String {
    let map = format!(
        "## Authority map\n\n| New thing | Model row | Note |\n|---|---|---|\n{}\n\n",
        rows.join("\n")
    );
    let mut fm = NEW.to_vec();
    fm.push(("status", Some(status)));
    plan_with(&fm, &ROWS, &format!("{SECTIONS}{map}"))
}

fn new_plan(status: &str) -> String {
    let mut fm = NEW.to_vec();
    fm.push(("status", Some(status)));
    if status == "running" {
        fm.push(("lead", Some("lead:S6A")));
    }
    plan(&fm)
}

#[test]
fn a_draft_or_ready_plan_has_an_authority_map_whose_rows_name_the_model_or_a_declare_line() {
    let stub = model_stub();
    for status in ["draft", "ready"] {
        assert!(
            errors_with(&stub, &new_plan(status))
                .contains(&"missing section: authority map".to_owned()),
            "{status}"
        );
    }
    assert!(errors_with(
        &stub,
        &with_map("ready", &["| a new lock | `durable-file` | reuse |"])
    )
    .is_empty());
    let errors = errors_with(
        &stub,
        &with_map(
            "ready",
            &[
                "| x | `durable-file` | ok |",
                "| y | `no-such-row` | |",
                "| z | `declare: component billing` | |",
                "| w | `declare: widget billing` | |",
                "| v | | |",
            ],
        ),
    );
    assert!(errors
        .iter()
        .any(|e| e.contains("\"no-such-row\"") && e.contains("not a row of the model")));
    assert!(has(&errors, "\"declare: widget billing\""));
    assert!(has(&errors, "the row for \"v\" names no model row"));
    assert_eq!(
        errors
            .iter()
            .filter(|e| e.starts_with("authority map"))
            .count(),
        3
    );
    assert!(errors_with(
        &stub,
        &with_map(
            "draft",
            &[
                "| a | `component-authority` | |",
                "| b | CTR001, yaml-parser-loads | |"
            ]
        )
    )
    .is_empty());
}

#[test]
fn an_overlap_line_in_the_authority_map_names_a_survivor() {
    let stub = model_stub();
    assert!(has(
        &errors_with(
            &stub,
            &with_map(
                "ready",
                &["| hash | `durable-file` | overlaps the old writer |"]
            )
        ),
        "an overlap names no survivor"
    ));
    assert!(errors_with(&stub, &with_map("ready", &["| hash | `durable-file` | overlaps the old writer; survivor: durable-file; retired: src/a.mjs |"])).is_empty());
    let prose = with_map(
        "ready",
        &["| hash | `durable-file` | no overlap with existing rows |"],
    )
    .replace("## Phases", "This overlaps nothing.\n\n## Phases");
    assert!(errors_with(&stub, &prose).is_empty());
}

#[test]
fn an_authority_map_row_with_an_at_note_is_sent_to_the_placement_check_with_its_layerings_and_uses()
{
    let stub = model_stub();
    let text = with_map("ready", &[
        "| a new lock | `durable-file` | at: src/lock/new.mjs; uses: src/util/a.mjs, src/util/b.mjs |",
        "| a new part | `declare: component billing` | at: src/billing/index.mjs; stack=app, hexagon=core |",
        "| plain | `durable-file` | reuse |",
    ]);
    assert!(errors_with(&stub, &text).is_empty());
    let row = |path: &str, component: &str| PlanRow {
        path: path.into(),
        component: Some(component.into()),
        ..PlanRow::default()
    };
    let mut lock = row("src/lock/new.mjs", "durable-file");
    lock.uses = vec!["src/util/a.mjs".into(), "src/util/b.mjs".into()];
    let mut part = row("src/billing/index.mjs", "billing");
    part.layerings = [
        ("stack".to_owned(), "app".to_owned()),
        ("hexagon".to_owned(), "core".to_owned()),
    ]
    .into();
    assert_eq!(*stub.sent.borrow(), vec![vec![lock, part]]);

    let quiet = model_stub();
    assert!(errors_with(
        &quiet,
        &with_map("ready", &["| a | `durable-file` | reuse |"])
    )
    .is_empty());
    assert!(
        quiet.called("placement").is_empty(),
        "no at: note, no placement check"
    );
}

#[test]
fn each_placement_refusal_fails_the_plan_naming_its_row_and_a_placement_check_that_cannot_answer_is_an_error(
) {
    let text = with_map(
        "ready",
        &["| a new lock | `durable-file` | at: src/outside/new.mjs; uses: src/x.mjs |"],
    );
    let refused = Stub {
        placement: Ok(Placement {
            violations: vec![Violation {
                layering: "stack".into(),
                rule: "order_downward".into(),
                from: "src/outside/new.mjs".into(),
                from_value: "a".into(),
                to: "src/x.mjs".into(),
                to_value: "b".into(),
            }],
            problems: vec![
                Problem {
                    code: "unowned-file".into(),
                    detail: "src/outside/new.mjs".into(),
                },
                Problem {
                    code: "layering-order-conflict".into(),
                    detail: "billing: ring against stack".into(),
                },
            ],
        }),
        ..model_stub()
    };
    let errors = errors_with(&refused, &text);
    assert_eq!(
        errors
            .iter()
            .filter(|e| e.starts_with("authority map row \"a new lock\" (at: src/outside/new.mjs)"))
            .count(),
        3
    );
    assert!(
        has(&errors, "[stack/order_downward]")
            && has(&errors, "[unowned-file]")
            && has(&errors, "[layering-order-conflict]")
    );
    let down = Stub {
        placement: Err("boom".into()),
        ..model_stub()
    };
    assert!(errors_with(
        &down,
        &with_map("ready", &["| a | `durable-file` | at: src/a.mjs |"])
    )
    .contains(&"cannot check the authority placement: boom".to_owned()));
}

#[test]
fn the_authority_map_rule_skips_other_statuses_older_plans_and_a_project_without_a_model_and_fails_on_an_unreadable_model(
) {
    let stub = model_stub();
    for status in ["running", "done", "withdrawn"] {
        assert!(errors_with(&stub, &new_plan(status)).is_empty(), "{status}");
    }
    let older = plan(&[
        ("created", Some("2026-11-23")),
        ("source", Some("[p-abcdef2345]")),
    ]);
    assert!(errors_with(&stub, &older).is_empty());
    assert!(
        errors_of(&new_plan("ready")).is_empty(),
        "no model: skipped"
    );
    let down = Stub {
        model: Err("Rust host binary unavailable".into()),
        ..Stub::default()
    };
    assert!(errors_with(&down, &new_plan("draft"))
        .iter()
        .any(|e| e.starts_with("cannot read the authority model: Rust host binary unavailable")));
    assert!(errors_with(&down, &new_plan("running")).is_empty());
}

// The Unattended run section of a ready plan.

const ACCEPTANCE: &str =
    "## Acceptance criteria\n1. [core] a thing\n   continuation line\n2. [debt-ok] another\n";
const HOST_TABLE: &str = "| step | argv | executor |\n|---|---|---|\n| full gate | fgos release check --worktree <path> | lead |\n";
const BEYOND_ROW: &str = "| item | question |\n|---|---|\n| a grant | q-abc123 |\n";

fn unattended(host: &str, beyond: &str) -> String {
    format!("## Unattended run\n\n### Host steps\n{host}\n### Cleanup\nStanding rule.\n\n### Beyond the rule\n{beyond}\n\n### Split\nOne.\n")
}

fn ready_plan(acceptance: &str, section: &str) -> String {
    let tail = SECTIONS.replace("## Acceptance criteria\nx\n", acceptance) + section;
    plan_with(
        &[
            ("status", Some("ready")),
            ("created", Some(UNATTENDED_RUN_REQUIRED_FROM)),
            ("source", Some("[DISCUSSION.md, p-abcdef2345]")),
        ],
        &ROWS,
        &tail,
    )
}

fn answered(states: &[(&str, Result<QuestionState, String>)]) -> Stub {
    Stub {
        questions: states
            .iter()
            .map(|(id, s)| (id.to_string(), s.clone()))
            .collect(),
        ..Stub::default()
    }
}

#[test]
fn a_complete_ready_plan_with_the_unattended_run_section_passes_and_an_older_one_needs_none() {
    assert!(errors_of(&ready_plan(ACCEPTANCE, &unattended(HOST_TABLE, "None."))).is_empty());
    let stub = answered(&[("q-abc123", Ok(QuestionState::Answered))]);
    assert!(errors_with(
        &stub,
        &ready_plan(ACCEPTANCE, &unattended(HOST_TABLE, BEYOND_ROW))
    )
    .is_empty());
    assert!(errors_of(&plan(&[
        ("created", Some("2026-11-27")),
        ("source", Some("[p-abcdef2345]"))
    ]))
    .is_empty());
    let draft = plan(&[
        ("status", Some("draft")),
        ("created", Some(UNATTENDED_RUN_REQUIRED_FROM)),
        ("source", Some("[p-abcdef2345]")),
    ]);
    assert!(!errors_of(&draft).contains(&"missing section: unattended run".to_owned()));
}

#[test]
fn the_unattended_run_section_is_the_heading_of_exactly_that_name_outside_a_fence() {
    assert!(errors_of(&ready_plan(ACCEPTANCE, ""))
        .contains(&"missing section: unattended run".to_owned()));
    let template = "### The Unattended run section (fixed here)\n\n```markdown\n## Unattended run\n\n### Host steps\nnot a real one\n```\n\n";
    assert!(errors_of(&ready_plan(
        ACCEPTANCE,
        &format!("{template}{}", unattended(HOST_TABLE, "None."))
    ))
    .is_empty());
    let fenced = format!("```markdown\n{}```\n", unattended(HOST_TABLE, "None."));
    assert!(errors_of(&ready_plan(ACCEPTANCE, &fenced))
        .contains(&"missing section: unattended run".to_owned()));
}

#[test]
fn a_host_step_names_an_fgos_argv_and_an_executor() {
    let errors = errors_of(&ready_plan(
        ACCEPTANCE,
        &unattended(
            "| step | argv | executor |\n|---|---|---|\n| gate | npm test | lead |\n",
            "None.",
        ),
    ));
    assert!(has(
        &errors,
        "host step \"gate\" has no argv starting with \"fgos \""
    ));
    let errors = errors_of(&ready_plan(
        ACCEPTANCE,
        &unattended(
            "| step | argv | executor |\n|---|---|---|\n| gate | fgos release check | |\n",
            "None.",
        ),
    ));
    assert!(has(&errors, "host step \"gate\" has no executor"));
    let errors = errors_of(&ready_plan(ACCEPTANCE, &unattended("Some prose.", "None.")));
    assert!(has(&errors, "Host steps is neither `None.` nor a table"));
}

#[test]
fn every_acceptance_criterion_is_marked_and_a_live_proof_one_is_core_with_an_owner() {
    let errors = errors_of(&ready_plan(
        "## Acceptance criteria\n1. [core] fine\n2. unmarked one\n",
        &unattended(HOST_TABLE, "None."),
    ));
    assert_eq!(
        errors
            .iter()
            .filter(|e| e.contains("not marked [core] or [debt-ok]"))
            .count(),
        1
    );
    assert!(has(&errors, "unmarked one"));
    let one = |line: &str| {
        errors_of(&ready_plan(
            &format!("## Acceptance criteria\n1. {line}\n"),
            &unattended(HOST_TABLE, "None."),
        ))
    };
    assert!(one("[core][live-proof: secretary] doctor re-measured live").is_empty());
    for bad in [
        "[core][live-proof] no owner",
        "[core][live-proof: ] blank owner",
        "[debt-ok][live-proof: secretary] wrong base mark",
    ] {
        assert_eq!(
            one(bad)
                .iter()
                .filter(|e| e.contains("live-proof criterion must be"))
                .count(),
            1,
            "{bad}"
        );
    }
}

#[test]
fn a_beyond_the_rule_row_names_an_answered_question_and_fails_closed_when_the_store_cannot_be_read()
{
    let section = |beyond: &str| ready_plan(ACCEPTANCE, &unattended(HOST_TABLE, beyond));
    assert!(has(
        &errors_of(&section(
            "| item | question |\n|---|---|\n| a grant | none yet |\n"
        )),
        "beyond-the-rule item \"a grant\" names no q- question id"
    ));
    assert!(has(
        &errors_of(&section("Maybe later.")),
        "Beyond the rule is neither `None.` nor a table"
    ));
    let open = answered(&[("q-abc123", Ok(QuestionState::Open))]);
    assert!(errors_with(&open, &section(BEYOND_ROW))
        .iter()
        .any(|e| e.contains("q-abc123") && e.contains("is not answered (open)")));
    assert!(has(
        &errors_of(&section(BEYOND_ROW)),
        "unknown to the question store"
    ));
    let down = answered(&[("q-abc123", Err("host down".into()))]);
    assert!(
        errors_with(&down, &section(BEYOND_ROW))
            .iter()
            .any(|e| e.contains("q-abc123")
                && e.contains("cannot read the question store: host down"))
    );
}

// The Reality check section of a ready plan.

const READER: &str = "Reader: a fresh agent that did not write the plan,\nby reading the code.\n";
const WORST: &str = "**Worst case:** one seat waits.\n";
const UNCHECKED: &str = "Not checked: None.\n";
const FINDINGS: &str = "| finding | disposition |\n|---|---|\n| a gap | accepted: phase 1 closes it |\n| a doubt | rejected: the test shows it |\n| a wish | deferred: backlog |\n";

fn checked_plan(extra: &[(&str, Option<&str>)], section: &str) -> String {
    let tail = SECTIONS.replace("## Acceptance criteria\nx\n", ACCEPTANCE)
        + &unattended(HOST_TABLE, "None.")
        + section;
    let mut fm = vec![
        ("created", Some(REALITY_CHECK_REQUIRED_FROM)),
        ("source", Some("[DISCUSSION.md, p-abcdef2345]")),
    ];
    fm.extend_from_slice(extra);
    plan_with(&fm, &ROWS, &tail)
}

fn section(parts: &[&str]) -> String {
    format!("## Reality check\n\n{}", parts.join("\n"))
}

#[test]
fn a_ready_plan_with_a_complete_reality_check_passes_with_findings_or_none() {
    for findings in [FINDINGS, "None.\n", "`None.` The reader found nothing.\n"] {
        let text = checked_plan(&[], &section(&[READER, WORST, UNCHECKED, findings]));
        assert_eq!(errors_of(&text), Vec::<String>::new(), "{findings}");
    }
}

#[test]
fn each_missing_part_of_a_reality_check_fails_the_ready_plan_by_name() {
    let without = |parts: &[&str]| errors_of(&checked_plan(&[], &section(parts)));
    assert_eq!(
        errors_of(&checked_plan(&[], "")),
        vec!["reality check: missing section \"Reality check\""]
    );
    for (errors, needle) in [
        (
            without(&[WORST, UNCHECKED, FINDINGS]),
            "no \"Reader:\" line",
        ),
        (
            without(&["Reader:\n", WORST, UNCHECKED, FINDINGS]),
            "no \"Reader:\" line",
        ),
        (
            without(&[READER, UNCHECKED, FINDINGS]),
            "no \"Worst case:\" line",
        ),
        (
            without(&[READER, WORST, FINDINGS]),
            "no \"Not checked:\" line",
        ),
        (
            without(&[READER, WORST, UNCHECKED]),
            "neither `None.` nor a table",
        ),
        (
            without(&[
                READER,
                WORST,
                UNCHECKED,
                "| finding | disposition |\n|---|---|\n| a gap | will fix |\n",
            ]),
            "finding \"a gap\" has no disposition",
        ),
        (
            without(&[
                READER,
                WORST,
                UNCHECKED,
                "| finding | disposition |\n|---|---|\n| a gap | accepted: |\n",
            ]),
            "finding \"a gap\" has no disposition",
        ),
    ] {
        assert_eq!(errors.len(), 1, "{needle}: {errors:?}");
        assert!(has(&errors, needle), "{needle}: {errors:?}");
    }
}

#[test]
fn a_fast_an_older_and_a_draft_plan_are_not_asked_for_a_reality_check() {
    let asked =
        |fm: &[(&str, Option<&str>)]| has(&errors_of(&checked_plan(fm, "")), "reality check");
    assert!(asked(&[]));
    assert!(!asked(&[("lane", Some("fast"))]));
    assert!(!asked(&[("created", Some("2026-12-22"))]));
    assert!(!asked(&[("status", Some("draft"))]));
}

// The fast lane.

fn fast_fixture() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan/fast-lane-plan/plan.md"),
    )
    .unwrap()
}

/// A scratch project holding `packages/` (a directory), `LICENSE` and `Makefile` (files with no extension).
fn fast_project() -> Scratch {
    let root = project();
    fs::create_dir_all(root.join("packages")).unwrap();
    fs::create_dir_all(root.join("dir.with.dot")).unwrap();
    write(&root.join("LICENSE"), "x\n");
    write(&root.join("Makefile"), "all:\n");
    root
}

fn fast_errors(text: &str) -> Vec<String> {
    let root = fast_project();
    let dir = add(&root, "fast-lane-plan", text);
    let stub = Stub {
        generated: vec![
            "AGENTS.md".into(),
            ".agents/skills/**".into(),
            "packages/**/*.rs".into(),
        ],
        ..Stub::default()
    };
    let result = Checker::new(&stub, root.to_path_buf()).check_plan_dir(&dir, None);
    result
        .errors
        .iter()
        .filter(|n| n.code == "fast-lane-not-small")
        .map(|n| n.message.clone())
        .collect()
}

fn widened(extra: &str) -> String {
    fast_fixture().replace(
        "  - plans/fast-lane-plan/**",
        &format!("  - plans/fast-lane-plan/**\n{extra}"),
    )
}

#[test]
fn the_golden_fast_lane_fixture_passes_and_an_unknown_lane_is_refused_at_any_status() {
    let root = project();
    let dir = add(&root, "fast-lane-plan", &fast_fixture());
    write(
        &dir.join("phase-01-fast-lane.md"),
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/plan/fast-lane-plan/phase-01-fast-lane.md"),
        )
        .unwrap(),
    );
    let stub = Stub {
        machines: Ok(["fg-server-sqs7es".to_owned()].into()),
        ..Stub::default()
    };
    let result = Checker::new(&stub, root.to_path_buf()).check_plan_dir(&dir, None);
    assert_eq!(
        (messages(&result.errors), messages(&result.warnings)),
        (vec![], vec![])
    );
    for status in ["draft", "ready", "running"] {
        let text = plan_with(
            &[
                ("status", Some(status)),
                ("lead", Some("lead:S6A")),
                ("lane", Some("turbo")),
            ],
            &[ROWS[0]],
            SECTIONS,
        );
        assert!(
            errors_of(&text)
                .iter()
                .any(|e| e.starts_with("lane \"turbo\" is not one of")),
            "{status}"
        );
    }
}

#[test]
fn a_fast_plan_breaks_each_smallness_rule_by_name_and_reports_every_broken_rule() {
    let six = "  - AGENTS.md\n  - .agents/skills/fgos-run/SKILL.md\n  - src/a.mjs\n  - src/b.mjs\n  - src/c.mjs\n  - src/d.mjs\n  - src/e.mjs\n  - src/f.mjs";
    assert!(
        fast_errors(&widened(six)).is_empty(),
        "six code paths plus the own directory and generated files pass"
    );
    let two_phases = fast_fixture().replace(
        "| 1 | [Execute fast-lane row p-abcdef2345](phase-01-fast-lane.md) | - | `plans/fast-lane-plan/**` | 1 | ready |",
        "| 1 | [Execute fast-lane row p-abcdef2345](phase-01-fast-lane.md) | - | `plans/fast-lane-plan/**` | 1 | ready |\n| 2 | second | 1 | `src/b.mjs` | 2 | ready |",
    );
    assert_eq!(fast_errors(&two_phases), vec!["2 phases (maxPhases is 1)"]);
    let seven_rs = (1..=7)
        .map(|i| format!("  - packages/a/{i}.rs"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        fast_errors(&widened(&seven_rs)),
        vec!["7 code paths (maxFiles is 6)"],
        "a formatter glob exempts no Rust file"
    );
    assert_eq!(
        fast_errors(&widened("  - src/**")),
        vec!["src/** is a glob code path"]
    );
    for guarded in [
        "packages/supervision/contracts/plan-vocabulary.v1.json",
        "packages/execution/engine/src/confinement/policy.rs",
        ".fgos/config.yaml",
        ".fgos//config.yaml",
        "./ .fgos/config.yaml",
        "core//instructions/x.md",
        "./ core/instructions/x.md",
    ] {
        assert!(
            fast_errors(&widened(&format!("  - {guarded}")))
                .iter()
                .any(|e| e.contains("guarded")),
            "{guarded}"
        );
    }
    for other in [
        "plans/other-plan/plan.md",
        "plans//other-plan/plan.md",
        "./ plans/other-plan/plan.md",
    ] {
        assert!(
            fast_errors(&widened(&format!("  - {other}")))
                .iter()
                .any(|e| e.contains("plans/ path outside")),
            "{other}"
        );
    }
    let declare = fast_fixture().replace(
        "| fix for p-abcdef2345 | `supervision` | fast lane: modifies existing code in area `supervision` |",
        "| new component | `declare: component billing` | new |",
    );
    assert!(fast_errors(&declare)
        .iter()
        .any(|e| e.contains("declare: component billing")));
    let beyond = fast_fixture().replace(
        "### Beyond the rule\nNone.",
        "### Beyond the rule\n| item | question |\n|---|---|\n| a grant | q-abc123 |",
    );
    assert!(fast_errors(&beyond)
        .iter()
        .any(|e| e.contains("Beyond the rule")));
    for (entry, why) in [
        ("packages", "concrete files"),
        ("./ packages", "concrete files"),
        ("src/a.mjs/", "concrete files"),
        ("../outside.rs", "not a valid footprint entry"),
        ("src/missing_dir", "concrete files"),
        ("dir.with.dot", "concrete files"),
    ] {
        assert!(
            fast_errors(&widened(&format!("  - {entry}")))
                .iter()
                .any(|e| e.contains(why)),
            "{entry}"
        );
    }
    assert!(
        fast_errors(&widened("  - LICENSE\n  - Makefile")).is_empty(),
        "an existing file with no extension is concrete"
    );
    let many = fast_errors(&widened("  - src/**\n  - .fgos/config.yaml")).len();
    assert_eq!(many, 2, "every broken rule is reported");
    for variant in [
        two_phases,
        widened(&seven_rs),
        widened("  - src/**"),
        widened("  - packages"),
        declare,
        beyond,
    ] {
        assert!(
            fast_errors(&variant.replace("lane: fast\n", "")).is_empty(),
            "a plan without lane is never judged by the fast-lane rules"
        );
    }
}

#[test]
fn only_fast_lane_judges_the_text_it_is_given_with_no_host_call() {
    let root = fast_project();
    let dir = root.join("plans/fast-lane-plan");
    fs::create_dir_all(&dir).unwrap();
    let stub = Stub::default();
    let answer = run(
        &Request {
            root: root.clone(),
            selection: Selection::Paths(vec![dir.clone()]),
            as_status: None,
            only_fast_lane: true,
            input: Some(widened("  - src/**")),
        },
        &stub,
    )
    .unwrap();
    assert_eq!(answer.exit, 1);
    assert_eq!(
        answer.data["plans"][0]["errors"][0]["code"],
        "fast-lane-not-small"
    );
    assert_eq!(
        answer.data["plans"][0]["errors"][0]["message"],
        "src/** is a glob code path"
    );
    assert_eq!(
        answer.text,
        "ERROR fast-lane-plan: fast-lane-not-small: src/** is a glob code path\n"
    );
    assert_eq!(
        *stub.calls.borrow(),
        vec!["generated"],
        "the config read is in process; no referee, model, question or Identity read"
    );
}

// --diff: the plan files a branch changed.

fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_diff(stub: &Stub, root: &Path, base: &str) -> Result<Answer, String> {
    run(
        &Request {
            root: root.to_path_buf(),
            selection: Selection::Diff(base.into()),
            as_status: None,
            only_fast_lane: false,
            input: None,
        },
        stub,
    )
    .map_err(|r| format!("{}: {}", r.code, r.detail))
}

#[test]
fn diff_with_no_plan_file_in_the_change_exits_zero_and_starts_no_child_process() {
    let root = project();
    add(&root, "kept", &plan(&[("source", None)]));
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    git(&root, &["checkout", "-q", "-b", "work"]);
    write(&root.join("src/a.rs"), "fn a() {}\n");
    write(
        &root.join("plans/kept/reports/notes.md"),
        "a report is not a plan file\n",
    );
    let stub = Stub::default();
    let answer = run_diff(&stub, &root, "main").unwrap();
    assert_eq!(answer.exit, 0);
    assert_eq!(answer.data["plans"], serde_json::json!([]));
    assert!(
        stub.calls.borrow().is_empty(),
        "no port read, so no host process"
    );

    write(&root.join("plans/kept/phase-01-x.md"), "# Phase\n");
    let answer = run_diff(&stub, &root, "main").unwrap();
    assert_eq!(answer.exit, 1, "a changed phase file judges its plan");
    assert_eq!(answer.data["plans"][0]["dir"], "kept");
    assert!(run_diff(&stub, &root, "no-such-base")
        .unwrap_err()
        .starts_with("plan-base-unresolvable"));
}

// The real port against a fake host, and the built binary.

#[cfg(unix)]
#[test]
fn the_host_port_runs_resource_check_reads_a_reject_from_a_non_zero_exit_and_refuses_an_answer_with_no_verdict(
) {
    let root = project();
    let one = add(&root, "one", &plan(&[]));
    let host = root.join("fake-host.sh");
    let calls = root.join("calls.txt");
    let body = serde_json::json!({"contract": "fgos.v1", "data": {"verdict": "reject", "findings": [{"code": "cycle", "class": "blocking", "nodes": ["one"], "evidence": "loop"}]}});
    fgos_process::test_support::install_script(
        &host,
        format!(
            "#!/bin/sh\necho \"$* | $PWD\" >> '{}'\nif [ -e '{}' ]; then echo 'resource-check: usage: nope' >&2; exit 2; fi\nprintf '%s' '{body}'\nexit 3\n",
            calls.display(),
            root.join("silent").display()
        )
        .as_bytes(),
    );
    let port = HostPort::new(Ok(host), root.clone(), root.clone());
    let answer = port
        .referee_portfolio(&root.join("plans"), Some("one"))
        .unwrap();
    assert_eq!(answer.verdict, "reject");
    assert_eq!(answer.findings[0].nodes, vec!["one"]);
    port.referee_plan(&one).unwrap();
    let logged = fs::read_to_string(&calls).unwrap();
    assert_eq!(
        logged.lines().collect::<Vec<_>>(),
        vec![
            format!(
                "resource-check --portfolio --plan one --json | {}",
                root.display()
            ),
            format!(
                "resource-check --plan {} --json | {}",
                one.display(),
                root.display()
            ),
        ]
    );
    write(&root.join("silent"), "");
    let refused = port
        .referee_portfolio(&root.join("plans"), None)
        .unwrap_err();
    assert!(
        refused.contains("gave no answer (exit 2): resource-check: usage: nope"),
        "{refused}"
    );
    assert!(port
        .referee_portfolio(&root, None)
        .unwrap_err()
        .contains("named plans"));
    let missing = HostPort::new(
        Err("host-missing: no host".into()),
        root.clone(),
        root.clone(),
    );
    assert_eq!(
        missing.referee_plan(&one).unwrap_err(),
        "host-missing: no host"
    );
}

#[test]
fn the_verb_refuses_a_call_that_names_no_plan_or_more_than_one_way_to_choose_plans() {
    let root = project();
    let dir = add(&root, "p", &plan(&[]));
    let status = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
            .args(["plan", "check"])
            .args(args)
            .arg("--dir")
            .arg(root.as_path())
            .output()
            .unwrap()
            .status
            .code()
    };
    let validation = Some(fgos_host_runtime::exit_codes::validation());
    let dir = dir.to_string_lossy();
    assert_eq!(status(&[]), validation);
    assert_eq!(status(&["--all", "--diff", "main"]), validation);
    assert_eq!(status(&[&dir, "--all"]), validation);
    assert_eq!(status(&["--all", "--as", "ready"]), validation);
    assert_eq!(status(&[&dir, "--as", "parked"]), validation);
    assert_eq!(status(&[&dir, "--only", "phases"]), validation);
    assert_eq!(status(&[&dir, "--input", "-"]), validation);
    assert_eq!(status(&[&dir, "--bogus"]), validation);
    assert_eq!(
        status(&["plans/none"]),
        Some(fgos_host_runtime::exit_codes::precondition()),
        "plan-not-found"
    );
}
