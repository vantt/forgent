//! `fgos questions` as a process: the list over a real store with the Work section (the open Workflow gates), an
//! unknown `--open`, and an ask / show / answer / ack round trip.
//! The rules behind each verb (shape, ref, who may answer, the fold) are owned by the crate's tests
//! (`packages/questions/rust/tests/`); this file proves the wiring of the binary over them.
#![cfg(target_os = "linux")]

#[path = "support/store_fixture.rs"]
mod store_fixture;

use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

/// The session the calls run as: `FGOS_SESSION_ID` names it.
const SESSION: &str = "00000000-0000-4000-8000-0000000000aa";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// A release with no Node: one content payload over the whole release tree, which declares no files, so its digest
/// is that of the empty row list (contract release-manifest section 10).
fn release(root: &Path) {
    let release = root.join("release");
    fs::create_dir_all(&release).unwrap();
    let mut manifest = serde_json::json!({
        "schemaVersion": 2,
        "entries": { "fgos": "target/debug/fgos" },
        "components": { "payload": { "root": ".", "digest": digest(b"[]") } },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": [],
    });
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] = serde_json::json!(digest(canonical.as_bytes()));
    fs::write(
        release.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

/// The ledger of case `case-1`, parked on its `approve` gate: the open gate the Work section lists.
const GATED_CASE: &str = concat!(
    r#"{"seq":1,"ts":"2026-01-01T00:00:00.000Z","type":"workflow.start","payload":{"workflowRunId":"case-1","workflowId":"gated","workflow":{"id":"gated","steps":[{"id":"approve","units":[],"gate":{"mode":"consent","question":"Ship it?"}}]}}}"#,
    "\n",
    r#"{"seq":2,"ts":"2026-01-01T00:00:00.000Z","type":"gate.park","payload":{"stepId":"approve","question":"Ship it?"}}"#,
    "\n",
);

/// A decided question whose options reveal the display: the recommended one is not the first the asker wrote, and
/// one label is lettered by hand with a letter that is not the letter of its place on screen.
const QUESTION: &str = r#"{"stage":"planning","headline":"Which store do we use?","blocks":"plan p phase 3","parts":{"what":"choose a store","cause":"two stores exist","options":[{"label":"keep both","does":"d","gain":"g","harm":"h","cost":"c"},{"label":"fold into one","does":"d","gain":"g","harm":"h","cost":"c","recommended":true},{"label":"B. rewrite","does":"d","gain":"g","harm":"h","cost":"c"}],"recommendation":"fold into one","default":"fold into one after two days","scope":{"allows":"one store for this plan","forbids":"changing other plans"}}}"#;

/// A repository with one commit holding `plans/p/plan.md`, a private state root with a machine id, and a release.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-questions-verb-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let project = root.join("project");
        fs::create_dir_all(project.join("plans/p")).unwrap();
        git(&root, &["init", "-q", "-b", "work", "project"]);
        git(&project, &["config", "fgos.machineid", "m-test"]);
        fs::write(project.join("plans/p/plan.md"), "plan\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-q", "-m", "init"]);
        // What an initialised project holds before its first append.
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let locks = project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            for dir in [root.join("state"), project.join(".git/fgos"), locks] {
                fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
            }
        }
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        let case = project.join(".fgos/workflow-runs/case-1");
        fs::create_dir_all(&case).unwrap();
        fs::write(case.join("events.jsonl"), GATED_CASE).unwrap();
        release(&root);
        Self { root }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn run(&self, args: &[&str], stdin: &[u8]) -> Output {
        let mut child = Command::new(fgos_bin())
            .current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            .env("FGOS_ACTIVE_RELEASE_PATH", self.root.join("release"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin);
        child.wait_with_output().unwrap()
    }

    /// Asks the standard question; returns its id.
    fn ask(&self) -> String {
        let out = self.run(
            &["questions", "ask", "--ref", "plan:p", "--input", "-"],
            QUESTION.as_bytes(),
        );
        assert!(out.status.success(), "ask: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// Whether this test process runs under an agent CLI, which the owner rule of `answer` refuses.
fn under_an_agent() -> bool {
    let tree = fgos_identity::os_process_tree();
    fgos_identity::resolve::agent_in_ancestry(tree.as_ref(), Some(std::process::id())).is_some()
}

#[test]
fn a_blank_default_is_refused_by_the_ask_door_and_nothing_is_stored() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_blank_default_is_refused_by_the_ask_door_and_nothing_is_stored: running under the fgOS gate");
        return;
    }
    // The shape check refuses a default that says nothing, at every stage, so no question can reach the store with
    // one and the `Default if no answer:` line is never printed empty. The refusal itself, stage by stage, is owned
    // by the crate test `a_blank_default_is_refused_even_where_the_default_is_optional`; this proves the door
    // carries it out to the caller.
    let scene = Scene::new("blank-default");
    let blank = QUESTION.replace("fold into one after two days", "   ");
    let asked = scene.run(
        &["questions", "ask", "--ref", "plan:p", "--input", "-"],
        blank.as_bytes(),
    );
    assert_eq!(asked.status.code(), Some(4), "ask: {asked:?}");
    assert!(
        stderr(&asked).contains("[question-unclear]") && stderr(&asked).contains("parts.default"),
        "{}",
        stderr(&asked)
    );
    let listed = scene.run(&["questions"], b"");
    assert!(listed.status.success(), "list: {listed:?}");
    // Nothing was stored: the only needs-you count left is the work section's own gate.
    assert!(
        text(&listed).starts_with("needs you: 1\n"),
        "{}",
        text(&listed)
    );
}

// The ready door's reading of the line is owned by `backlog_door.rs`; no test there or here reads what the planning skill
// tells a planner to write, or stops a line that door refuses before the owner is asked.
#[test]
fn the_ask_door_takes_each_rigor_word_the_planning_skill_names_and_refuses_a_frame_line_ready_would_refuse(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the_ask_door_takes_each_rigor_word_the_planning_skill_names_and_refuses_a_frame_line_ready_would_refuse: running under the fgOS gate");
        return;
    }
    let skill = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../domains/coding/skills/fgos-coding-planning/SKILL.md"),
    )
    .unwrap();
    let line = skill
        .split('`')
        .find(|code| code.starts_with("Run frame:"))
        .expect("the skill states the frame line");
    let (head, words) = line.split_once("rigorFloor=<").unwrap();
    let words = words.strip_suffix('>').unwrap();
    let framed = |floor: &str| format!("{}rigorFloor={floor}", head.replace("<n>", "2"));

    let scene = Scene::new("frame-line");
    let ask = |stage: &str, allows: &str| {
        let mut question: serde_json::Value = serde_json::from_str(QUESTION).unwrap();
        question["stage"] = stage.into();
        question["parts"]["scope"]["allows"] = allows.into();
        scene.run(
            &["questions", "ask", "--ref", "plan:p", "--input", "-"],
            question.to_string().as_bytes(),
        )
    };
    let twice = format!("{}. {}", framed("low"), framed("low"));
    for bad in [&framed("light"), &twice] {
        let asked = ask("approve-end-state", bad);
        assert_eq!(asked.status.code(), Some(4), "{bad}: {asked:?}");
        let why = stderr(&asked);
        // The refusal states the line exactly as the skill does, so the two name the same words.
        for named in ["[question-unclear]", "parts.scope.allows", line] {
            assert!(why.contains(named), "{bad}: {why}");
        }
    }
    let listed = scene.run(&["questions"], b"");
    assert!(
        text(&listed).starts_with("needs you: 1\n"),
        "nothing was stored: {}",
        text(&listed)
    );

    for word in words.split('|') {
        let asked = ask("approve-end-state", &framed(word));
        assert!(asked.status.success(), "{word}: {asked:?}");
    }
    for (stage, allows) in [
        ("approve-end-state", "ready"),
        ("planning", framed("light").as_str()),
    ] {
        let asked = ask(stage, allows);
        assert!(asked.status.success(), "{stage}, {allows}: {asked:?}");
    }
}

#[test]
fn the_list_puts_the_needs_you_count_first_then_the_store_rows_then_the_work_section() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the_list_puts_the_needs_you_count_first_then_the_store_rows_then_the_work_section: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("list");
    let id = scene.ask();

    let out = scene.run(&["questions"], b"");
    assert!(out.status.success(), "list: {out:?}");
    let listed = text(&out);
    let lines: Vec<&str> = listed.lines().collect();
    // One open store question and one open gate wait for the owner.
    assert_eq!(lines[0], "needs you: 2", "{listed}");
    assert!(lines[1].starts_with(&id), "{listed}");
    for part in [
        "Which store do we use?",
        // The shown label carries the letter of its place on screen: the recommended option is shown first.
        "[recommended: A. fold into one]",
        "blocks: plan p phase 3",
        "age: 0m",
        &format!("answer: fgos questions answer {id} --option A"),
    ] {
        assert!(lines[1].contains(part), "{part} in {}", lines[1]);
    }
    assert_eq!(lines[2], "work (1):", "{listed}");
    assert!(lines[3].contains("workflow:case-1#approve"), "{listed}");

    let json = scene.run(&["questions", "--json"], b"");
    assert!(json.status.success(), "json: {json:?}");
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(doc["data"]["needsYou"], 2);
    assert_eq!(doc["data"]["questions"][0]["id"], id.as_str());
    assert_eq!(doc["data"]["questions"][0]["recommended"], "fold into one");
    assert_eq!(
        doc["data"]["work"]["gates"][0]["ref"],
        "workflow:case-1#approve"
    );
}

#[test]
fn a_question_keeps_the_machine_it_was_asked_on_and_a_gate_names_the_reading_machine() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_question_keeps_the_machine_it_was_asked_on_and_a_gate_names_the_reading_machine: running under the fgOS gate");
        return;
    }
    // The command rule itself is owned by the crate test; this proves the binary hands it the machine names
    // Identity knows and that each line takes its machine from the right place.
    let scene = Scene::new("machine");
    let machine_id = scene.root.join("state/machine-id");
    fs::write(&machine_id, "asker-box-aaaaaa\n").unwrap();

    let command = QUESTION.replacen(r#""does":"d""#, r#""does":"run fgos doctor""#, 1);
    let ask = |input: &str| {
        scene.run(
            &["questions", "ask", "--ref", "plan:p", "--input", "-"],
            input.as_bytes(),
        )
    };
    let refused = ask(&command);
    assert_eq!(refused.status.code(), Some(4), "ask: {refused:?}");
    assert!(
        stderr(&refused).contains("parts.options[0]")
            && stderr(&refused).contains("asker-box-aaaaaa, asker-box"),
        "{}",
        stderr(&refused)
    );
    let asked = ask(&command.replace("run fgos doctor", "on asker-box run fgos doctor"));
    assert!(asked.status.success(), "ask: {asked:?}");
    let id = text(&asked).trim().to_owned();

    fs::write(&machine_id, "reader-box-bbbbbb\n").unwrap();
    let listed = text(&scene.run(&["questions"], b""));
    let line = |start: &str| {
        listed
            .lines()
            .find(|line| line.trim_start().starts_with(start))
            .unwrap_or_else(|| panic!("{start} in {listed}"))
    };
    assert!(line(&id).contains("asked on: asker-box"), "{listed}");
    assert!(
        line("workflow:case-1#approve").contains("on reader-box"),
        "{listed}"
    );
    let shown = text(&scene.run(&["questions", "show", &id], b""));
    assert!(shown.contains(" on asker-box ("), "{shown}");

    let json = scene.run(&["questions", "--json"], b"");
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    let asker = &doc["data"]["questions"][0]["asker"];
    assert_eq!(asker["machine"], "asker-box-aaaaaa");
    assert_eq!(asker["machineHandle"], "asker-box");
    let gate = &doc["data"]["work"]["gates"][0];
    assert_eq!(gate["machine"], "reader-box-bbbbbb");
    assert_eq!(gate["machineHandle"], "reader-box");

    // A pinned machine is a known one. Once its pin cannot be read, this machine's own names still count.
    let state = scene.root.join("state");
    let pinned = "pinned-box-cccccc";
    let pin = fgos_identity::Pin::new(pinned, "key", "fingerprint", "2026-01-01T00:00:00Z");
    fgos_identity::pins::record(&state, &pin).unwrap();
    let on = |machine: &str| {
        command.replace("run fgos doctor", &format!("on {machine} run fgos doctor"))
    };
    let asked = ask(&on("pinned-box"));
    assert!(asked.status.success(), "ask: {asked:?}");

    let pin_file = fgos_identity::pins::directory(&state).join(pinned);
    fs::write(pin_file, "not a pin\n").unwrap();
    let refused = ask(&on("pinned-box"));
    assert_eq!(refused.status.code(), Some(4), "ask: {refused:?}");
    let asked = ask(&on("reader-box"));
    assert!(asked.status.success(), "ask: {asked:?}");
}

#[test]
fn the_retired_open_flag_is_an_unknown_flag_and_an_unknown_sub_command_is_refused() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the_retired_open_flag_is_an_unknown_flag_and_an_unknown_sub_command_is_refused: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("unknown");

    let open = scene.run(&["questions", "--open"], b"");
    assert_eq!(open.status.code(), Some(4), "{open:?}");
    assert!(
        stderr(&open).contains("unknown flag \"--open\""),
        "{}",
        stderr(&open)
    );

    let sub = scene.run(&["questions", "frobnicate"], b"");
    assert_eq!(sub.status.code(), Some(4), "{sub:?}");
    assert!(
        stderr(&sub).contains("unknown questions subcommand \"frobnicate\""),
        "{}",
        stderr(&sub)
    );
}

#[test]
fn a_question_is_asked_and_shown_through_the_binary_and_answered_and_acknowledged_when_no_agent_cli_is_an_ancestor(
) {
    let scene = Scene::new("round-trip");
    let id = scene.ask();

    let shown = scene.run(&["questions", "show", &id], b"");
    assert!(shown.status.success(), "show: {shown:?}");
    let shown = text(&shown);
    for part in [
        "What is happening: choose a store",
        "Cause: two stores exist",
        // The options in the order the owner reads them (recommended first), each with the letter of its place; a
        // label the asker lettered by hand is shown with the letter of the place that option holds now.
        "  A. fold into one (recommended): d",
        "  B. keep both: d",
        "  C. rewrite: d",
        "cost: c",
        // The recommendation names the recommended option the way the option list does: the letter of its place on
        // screen, then its own words, never the asker's raw recommendation string beside a lettered option.
        "Recommendation: A. fold into one",
        "Default if no answer: fold into one after two days",
        "Scope of the answer: allows one store for this plan; forbids changing other plans",
    ] {
        assert!(shown.contains(part), "{part} in {shown}");
    }
    let position = |part: &str| {
        shown
            .find(part)
            .unwrap_or_else(|| panic!("{part} in {shown}"))
    };
    assert!(
        position("  A. fold into one (recommended)") < position("  B. keep both")
            && position("  B. keep both") < position("  C. rewrite"),
        "{shown}"
    );
    // The hand letter the asker wrote in front of the last label is replaced by the letter of its place, so it is
    // never doubled (`B. C. rewrite`) and never keeps the place it no longer holds (`B. rewrite` is at C).
    assert!(!shown.contains("B. rewrite"), "{shown}");
    assert!(!shown.contains("C. C."), "{shown}");
    // The recommendation carries the letter too, so the owner never reads two letters for one option.
    assert!(
        !shown.contains("Recommendation: fold into one\n"),
        "{shown}"
    );

    let answered = scene.run(&["questions", "answer", &id, "--option", "A"], b"");
    if under_an_agent() {
        // The process tree of this run decides: an agent in the ancestry is refused by name without the owner's
        // word (`on-word-of-required`, owner answer A to q-bxmxnspogs, 2026-12-20) and records the answer when
        // `--on-word-of` names it. What the event carries (writer, source, route) and the refusals of the other
        // routes are proved in the crate with a stubbed caller (`store_usecases.rs`), the refusal's exit category
        // in the wiring unit test.
        assert_eq!(answered.status.code(), Some(2), "{answered:?}");
        assert!(
            stderr(&answered).contains("[on-word-of-required]"),
            "{}",
            stderr(&answered)
        );
        let named = scene.run(
            &[
                "questions",
                "answer",
                &id,
                "--option",
                "A",
                "--on-word-of",
                "the owner's chat",
            ],
            b"",
        );
        assert!(named.status.success(), "answer on word of: {named:?}");
        return;
    }
    assert!(answered.status.success(), "answer: {answered:?}");
    let again = scene.run(&["questions", "answer", &id, "--option", "B"], b"");
    assert_eq!(again.status.code(), Some(3), "{again:?}");
    assert!(
        stderr(&again).contains("[question-already-answered]"),
        "{}",
        stderr(&again)
    );

    let waiting = scene.run(&["questions", "--answered"], b"");
    assert!(text(&waiting).contains(&id), "{}", text(&waiting));

    let acked = scene.run(&["questions", "ack", &id], b"");
    assert!(acked.status.success(), "ack: {acked:?}");
    let all = scene.run(&["questions", "--all", "--json"], b"");
    let doc: serde_json::Value = serde_json::from_slice(&all.stdout).unwrap();
    assert_eq!(doc["data"]["questions"][0]["state"], "acked");
}

#[test]
fn list_and_show_print_a_defaulted_question_with_state_defaulted_the_default_taken_and_answer_still_accepted(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: list_and_show_print_a_defaulted_question_with_state_defaulted_the_default_taken_and_answer_still_accepted: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("defaulted-display");
    let id = scene.ask();
    crate::store_fixture::append(
        &scene.root.join("state"),
        &scene.project(),
        "project:questions",
        "fixture",
        vec![(
            "questions.defaulted",
            serde_json::json!({
                "id": id,
                "at": "2026-11-18T12:00:00.000Z",
                "default": "fold into one after two days",
                "deadline": "2026-11-18T12:00:00.000Z"
            }),
        )],
    );

    let listed = scene.run(&["questions", "list", "--all"], b"");
    assert!(listed.status.success(), "list: {listed:?}");
    let list_text = text(&listed);
    let line = list_text
        .lines()
        .find(|line| line.starts_with(&id))
        .unwrap_or_else(|| panic!("missing {id} in {list_text}"));
    for expected in [
        "defaulted",
        "fold into one after two days",
        "answer still accepted",
    ] {
        assert!(line.contains(expected), "{expected} in {line}");
    }

    let list_json = scene.run(&["questions", "list", "--all", "--json"], b"");
    assert!(list_json.status.success(), "list json: {list_json:?}");
    let doc: serde_json::Value = serde_json::from_slice(&list_json.stdout).unwrap();
    let row = &doc["data"]["questions"][0];
    assert_eq!(row["state"], "defaulted");
    assert_eq!(row["defaulted"]["default"], "fold into one after two days");
    assert_eq!(row["answerStillAccepted"], true);

    let shown = scene.run(&["questions", "show", &id], b"");
    assert!(shown.status.success(), "show: {shown:?}");
    let show_output = text(&shown);
    for expected in [
        "state: defaulted",
        "fold into one after two days",
        "answer still accepted",
    ] {
        assert!(
            show_output.contains(expected),
            "{expected} in {show_output}"
        );
    }

    let show_json = scene.run(&["questions", "show", &id, "--json"], b"");
    assert!(show_json.status.success(), "show json: {show_json:?}");
    let doc: serde_json::Value = serde_json::from_slice(&show_json.stdout).unwrap();
    assert_eq!(doc["data"]["question"]["state"], "defaulted");
    assert_eq!(doc["data"]["question"]["answerStillAccepted"], true);
    assert!(doc["data"]["question"]["acked"].is_null());

    // After acking the default, list and show still report state `defaulted` (with `answer still
    // accepted`) until an owner answer arrives, while keeping the ack visible as a separate field.
    let acked = scene.run(&["questions", "ack", &id], b"");
    assert!(acked.status.success(), "ack: {acked:?}");

    let listed_after_ack = scene.run(&["questions", "list", "--all"], b"");
    assert!(
        listed_after_ack.status.success(),
        "list after ack: {listed_after_ack:?}"
    );
    let list_after_text = text(&listed_after_ack);
    let line_after = list_after_text
        .lines()
        .find(|line| line.starts_with(&id))
        .unwrap_or_else(|| panic!("missing {id} in {list_after_text}"));
    for expected in [
        "defaulted",
        "fold into one after two days",
        "acked",
        "answer still accepted",
    ] {
        assert!(line_after.contains(expected), "{expected} in {line_after}");
    }

    let list_json_after = scene.run(&["questions", "list", "--all", "--json"], b"");
    assert!(
        list_json_after.status.success(),
        "list json after ack: {list_json_after:?}"
    );
    let doc: serde_json::Value = serde_json::from_slice(&list_json_after.stdout).unwrap();
    let row = &doc["data"]["questions"][0];
    assert_eq!(row["state"], "defaulted");
    assert_eq!(row["defaulted"]["default"], "fold into one after two days");
    assert_eq!(row["answerStillAccepted"], true);
    assert_eq!(row["acked"]["id"], id);

    let shown_after = scene.run(&["questions", "show", &id], b"");
    assert!(
        shown_after.status.success(),
        "show after ack: {shown_after:?}"
    );
    let show_after_text = text(&shown_after);
    for expected in [
        "state: defaulted",
        "fold into one after two days",
        "answer still accepted",
        "Acknowledged at ",
    ] {
        assert!(
            show_after_text.contains(expected),
            "{expected} in {show_after_text}"
        );
    }

    let show_json_after = scene.run(&["questions", "show", &id, "--json"], b"");
    assert!(
        show_json_after.status.success(),
        "show json after ack: {show_json_after:?}"
    );
    let doc: serde_json::Value = serde_json::from_slice(&show_json_after.stdout).unwrap();
    let q = &doc["data"]["question"];
    assert_eq!(q["state"], "defaulted");
    assert_eq!(q["defaulted"]["default"], "fold into one after two days");
    assert_eq!(q["answerStillAccepted"], true);
    assert_eq!(q["acked"]["id"], id);
}

// ---- approval on the branch ---------------------------------------------------------------------------------

#[path = "support/orphan.rs"]
mod orphan;

#[path = "support/approval_world.rs"]
mod approval_world;

use approval_world::{said, World};

/// Every case starts calls that need this machine's private store, which the fgOS gate does not give.
fn gated(name: &str) -> bool {
    let confined = fgos_identity::confined_by_os() == Some(true);
    if confined {
        eprintln!("skip: {name}: running under the fgOS gate");
    }
    confined
}

fn assert_refused(out: &Output, parts: &[&str]) {
    assert!(!out.status.success(), "{}", said(out));
    for part in parts {
        assert!(said(out).contains(part), "{part} in {}", said(out));
    }
}

#[test]
fn approved_commit_asked_before_the_land_is_settled_after_one_land_and_a_merge_of_main() {
    if gated("approved_commit_asked_before_the_land") {
        return;
    }
    let world = World::new("land");
    world.record();
    let id = world.approved(&world.tree);
    let allows = world.question(&id)["asked"]["parts"]["scope"]["allows"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        allows.starts_with("settling it\nApproved text: sha256:"),
        "{allows}"
    );
    assert_refused(
        &world.settle(&world.a),
        &["end-state-not-approved", "is not on the trunk"],
    );
    world.trunk_moves();
    // The status line, the marker and the one log line of the approval are all the land adds.
    world.rewrite("status: open", "status: settled");
    world.rewrite("discussion: open", "discussion: settled");
    world.rewrite(
        "- 2026-12-31, round 1.\n",
        &format!("- 2026-12-31, round 1.\n- 2027-01-01, {id}, Approve\n"),
    );
    world.save("record the approval");
    world.land();
    let settled = world.settle(&world.a);
    assert!(settled.status.success(), "{}", said(&settled));
    let shown = world.shown(&world.a);
    let approved = world.question(&id)["asked"]["ref"]["commit"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        shown.contains(&format!("approved {approved}, landed ")),
        "{shown}"
    );
}

#[test]
fn approved_commit_refuses_a_changed_criterion_and_free_text_in_the_log_line() {
    if gated("approved_commit_refuses_a_changed_criterion") {
        return;
    }
    let world = World::new("changed");
    world.record();
    let id = world.approved(&world.tree);
    world.rewrite("1. It works.", "1. It half works.");
    world.save("narrow a criterion");
    world.land();
    assert_refused(
        &world.settle(&world.a),
        &[
            "end-state-not-approved",
            "plans/discussions/ds-aaaaaaaaaa-topic/DISCUSSION.md",
            "ask again",
        ],
    );
    world.rewrite("1. It half works.", "1. It works.");
    world.rewrite(
        "- 2026-12-31, round 1.\n",
        &format!("- 2026-12-31, round 1.\n- 2027-01-01, {id}, Approve, but only part 1\n"),
    );
    world.save("a log line with more than the approval");
    git(&world.a.project, &["checkout", BRANCH_OF_TREE, "--", "."]);
    git(&world.a.project, &["commit", "-qm", "land again"]);
    git(&world.a.project, &["push", "-q", "origin", "main"]);
    assert_refused(&world.settle(&world.a), &["differs from what", "ask again"]);
}

const BRANCH_OF_TREE: &str = "discussion/ds-aaaaaaaaaa-topic";

#[test]
fn approved_commit_old_question_is_judged_as_before_and_an_askers_own_line_is_refused() {
    if gated("approved_commit_old_question") {
        return;
    }
    let world = World::new("old");
    world.record();
    let forged = format!("settling it\nApproved text: sha256:{}", "0".repeat(64));
    assert_refused(
        &world.ask_from(&world.tree, &forged),
        &["[question-unclear]", "never by the asker"],
    );
    // Asked from the main checkout, as a question of before this line was: no digest, and no landed text to hold.
    world.land();
    let id = world.approved(&world.a.project);
    assert_eq!(
        world.question(&id)["asked"]["parts"]["scope"]["allows"],
        "settling it"
    );
    world.rewrite("1. It works.", "1. It half works.");
    world.save("change after the approval");
    let settled = world.settle(&world.a);
    assert!(settled.status.success(), "{}", said(&settled));
}

#[test]
fn approved_commit_asks_nothing_of_text_the_branch_has_not_saved() {
    if gated("approved_commit_asks_nothing_of_text_the_branch_has_not_saved") {
        return;
    }
    let world = World::new("unsaved");
    world.rewrite("1. It works.", "1. It half works.");
    assert_refused(
        &world.ask_from(&world.tree, "settling it"),
        &["[ref-invalid]", "DISCUSSION.md is not saved"],
    );
}

#[test]
fn approved_commit_is_settled_from_the_other_machine_that_lacks_the_branch() {
    if gated("approved_commit_is_settled_from_the_other_machine") {
        return;
    }
    let world = World::new("other");
    world.record();
    // Cloned before the land: its main checkout holds no directory of the discussion, and no branch commit.
    let other = world.second();
    world.approved(&world.tree);
    world.land();
    world.sync(&world.a);
    world.sync(&other);
    let settled = world.settle(&other);
    assert!(settled.status.success(), "{}", said(&settled));
    assert!(!other.project.join("plans/discussions").exists());
}

// Why no existing test proves it: the question structs refuse unknown fields, so a release at the branch point loses
// for good any question whose event grew one. These are the fields it reads.
#[test]
fn approved_commit_event_holds_only_the_fields_the_question_structs_of_base_read() {
    if gated("approved_commit_event_holds_only_the_fields") {
        return;
    }
    let world = World::new("structs");
    let id = world.approved(&world.tree);
    let asked = world.question(&id)["asked"].clone();
    let keys = |value: &serde_json::Value| {
        value
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
    };
    let within = |value: &serde_json::Value, base: &[&str]| {
        let base = base.iter().map(|key| (*key).to_owned()).collect();
        assert!(keys(value).is_subset(&base), "{value}");
    };
    within(
        &asked,
        &[
            "id",
            "to",
            "askedAt",
            "asker",
            "stage",
            "ref",
            "headline",
            "blocks",
            "parts",
            "migrated",
            "supersedes",
            "deadline",
            "boundary",
        ],
    );
    within(
        &asked["parts"],
        &[
            "what",
            "cause",
            "options",
            "recommendation",
            "default",
            "scope",
        ],
    );
    within(&asked["parts"]["scope"], &["allows", "forbids"]);
}
