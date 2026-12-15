//! `fgos questions` as a process: the list over a real store with the Work section from a stubbed Node bridge,
//! the fail-open list when the bridge fails, an unknown `--open`, and an ask / show / answer / ack round trip.
//! The rules behind each verb (shape, ref, who may answer, the fold) are owned by the crate's tests
//! (`packages/questions/rust/tests/`); this file proves the wiring of the binary over them.
#![cfg(target_os = "linux")]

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

/// A release whose legacy payload holds only a doctor bridge that prints `bridge_body` (a Node script body).
fn release_with_bridge(root: &Path, bridge_body: &str) {
    let release = root.join("release");
    fs::create_dir_all(release.join("bin")).unwrap();
    fs::create_dir_all(release.join("src/setup")).unwrap();
    let entry = b"process.exit(0);\n";
    let bridge = bridge_body.as_bytes();
    fs::write(release.join("bin/fgos.mjs"), entry).unwrap();
    fs::write(release.join("src/setup/doctor-bridge.mjs"), bridge).unwrap();
    let file = |path: &str, bytes: &[u8]| {
        serde_json::json!({
            "path": path, "kind": "file", "digest": digest(bytes), "mode": "755", "class": "legacy-node",
        })
    };
    let mut manifest = serde_json::json!({
        "schemaVersion": 1,
        "entries": { "fgos": "target/debug/fgos" },
        "components": { "legacyNode": { "root": ".", "entry": "bin/fgos.mjs", "digest": digest(entry) } },
        "requires": { "node": ">=18" },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": [file("bin/fgos.mjs", entry), file("src/setup/doctor-bridge.mjs", bridge)],
    });
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] = serde_json::json!(digest(canonical.as_bytes()));
    fs::write(
        release.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

/// A bridge that answers the `work-questions` request with one `fgos ask` item. The Work section's open gate comes
/// from Workflow's own read of the case ledgers ([`GATED_CASE`]), never from the bridge.
const BRIDGE_WITH_WORK: &str = r#"
const prefix = '\u001eFGOS-DOCTOR-BRIDGE ';
const line = (body) => process.stdout.write(prefix + JSON.stringify(body) + '\n');
let input = '';
process.stdin.on('data', (chunk) => { input += chunk; });
process.stdin.on('end', () => {
  const request = JSON.parse(input);
  if (request.phase !== 'work-questions') { line({ kind: 'refusal', message: 'unexpected phase ' + request.phase }); return; }
  line({ kind: 'data', data: {
    asks: [{ ref: 'work:tsk-1', title: 'A task', question: 'Which module?', answerDoor: 'fgos answer tsk-1 --text "<answer>"' }],
  } });
  line({ kind: 'end', count: 1 });
});
"#;

/// The ledger of case `case-1`, parked on its `approve` gate: the open gate the Work section lists.
const GATED_CASE: &str = concat!(
    r#"{"seq":1,"ts":"2026-01-01T00:00:00.000Z","type":"workflow.start","payload":{"workflowRunId":"case-1","workflowId":"gated","workflow":{"id":"gated","steps":[{"id":"approve","units":[],"gate":{"mode":"consent","question":"Ship it?"}}]}}}"#,
    "\n",
    r#"{"seq":2,"ts":"2026-01-01T00:00:00.000Z","type":"gate.park","payload":{"stepId":"approve","question":"Ship it?"}}"#,
    "\n",
);

/// A bridge that dies before it answers.
const BRIDGE_THAT_FAILS: &str = "process.stderr.write('bridge broke\\n'); process.exit(3);\n";

/// A decided question whose options reveal the display: the recommended one is not the first the asker wrote, and
/// one label is lettered by hand with a letter that is not the letter of its place on screen.
const QUESTION: &str = r#"{"stage":"planning","headline":"Which store do we use?","blocks":"plan p phase 3","parts":{"what":"choose a store","cause":"two stores exist","options":[{"label":"keep both","does":"d","gain":"g","harm":"h","cost":"c"},{"label":"fold into one","does":"d","gain":"g","harm":"h","cost":"c","recommended":true},{"label":"B. rewrite","does":"d","gain":"g","harm":"h","cost":"c"}],"recommendation":"fold into one","default":"fold into one after two days","scope":{"allows":"one store for this plan","forbids":"changing other plans"}}}"#;

/// A repository with one commit holding `plans/p/plan.md`, a private state root with a machine id, and a release.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: &str, bridge: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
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
        if bridge == BRIDGE_WITH_WORK {
            let case = project.join(".fgos/workflow-runs/case-1");
            fs::create_dir_all(&case).unwrap();
            fs::write(case.join("events.jsonl"), GATED_CASE).unwrap();
        }
        release_with_bridge(&root, bridge);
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
    let scene = Scene::new("blank-default", BRIDGE_WITH_WORK);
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
    // Nothing was stored: the only needs-you count left is the work section's own two rows.
    assert!(
        text(&listed).starts_with("needs you: 2\n"),
        "{}",
        text(&listed)
    );
}

#[test]
fn the_list_puts_the_needs_you_count_first_then_the_store_rows_then_the_work_section() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the_list_puts_the_needs_you_count_first_then_the_store_rows_then_the_work_section: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("list", BRIDGE_WITH_WORK);
    let id = scene.ask();

    let out = scene.run(&["questions"], b"");
    assert!(out.status.success(), "list: {out:?}");
    let listed = text(&out);
    let lines: Vec<&str> = listed.lines().collect();
    // One open store question, one open gate and one `fgos ask` item wait for the owner.
    assert_eq!(lines[0], "needs you: 3", "{listed}");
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
    assert_eq!(lines[2], "work (2):", "{listed}");
    assert!(lines[3].contains("workflow:case-1#approve"), "{listed}");
    assert!(lines[4].contains("work:tsk-1"), "{listed}");

    let json = scene.run(&["questions", "--json"], b"");
    assert!(json.status.success(), "json: {json:?}");
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(doc["data"]["needsYou"], 3);
    assert_eq!(doc["data"]["questions"][0]["id"], id.as_str());
    assert_eq!(doc["data"]["questions"][0]["recommended"], "fold into one");
    assert_eq!(
        doc["data"]["work"]["gates"][0]["ref"],
        "workflow:case-1#approve"
    );
    assert_eq!(doc["data"]["work"]["asks"][0]["ref"], "work:tsk-1");

    // A gate park is listed once, as its question: once the human gate door asks about tsk-1, its `fgos ask` item
    // leaves the Work section and the count.
    let gate = scene.run(
        &[
            "questions",
            "ask",
            "--ref",
            "work:tsk-1#validateApprove",
            "--input",
            "-",
        ],
        QUESTION.as_bytes(),
    );
    assert!(gate.status.success(), "gate ask: {gate:?}");
    let out = scene.run(&["questions"], b"");
    let listed = text(&out);
    assert!(listed.starts_with("needs you: 3\n"), "{listed}");
    assert!(listed.contains("work (1):"), "{listed}");
    assert!(!listed.contains("work:tsk-1  "), "{listed}");
    let json = scene.run(&["questions", "--json"], b"");
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(doc["data"]["work"]["asks"], serde_json::json!([]));
}

#[test]
fn a_failing_bridge_leaves_the_store_listed_and_says_why_the_work_is_missing() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_failing_bridge_leaves_the_store_listed_and_says_why_the_work_is_missing: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("failing-bridge", BRIDGE_THAT_FAILS);
    let id = scene.ask();

    let out = scene.run(&["questions"], b"");
    assert_eq!(out.status.code(), Some(0), "fail-open: {out:?}");
    let listed = text(&out);
    assert!(listed.starts_with("needs you: 1\n"), "{listed}");
    assert!(listed.contains(&id), "{listed}");
    assert!(
        listed
            .lines()
            .any(|l| l.starts_with("work-sources: unavailable ")),
        "{listed}"
    );

    let json = scene.run(&["questions", "--json"], b"");
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert!(doc["data"]["work"]["unavailable"].is_string(), "{doc}");
    assert_eq!(doc["data"]["questions"][0]["id"], id.as_str());
}

#[test]
fn the_retired_open_flag_is_an_unknown_flag_and_an_unknown_sub_command_is_refused() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the_retired_open_flag_is_an_unknown_flag_and_an_unknown_sub_command_is_refused: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("unknown", BRIDGE_WITH_WORK);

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
    let scene = Scene::new("round-trip", BRIDGE_WITH_WORK);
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
        // The answer step needs an owner caller: the process tree of this run decides, and the owner rule itself
        // (an agent in the ancestry is refused as `answer-not-owner`) is proved in the crate with a stubbed caller
        // (`store_usecases.rs`), the refusal's exit category in the wiring unit test.
        assert_eq!(answered.status.code(), Some(2), "{answered:?}");
        assert!(
            stderr(&answered).contains("[answer-not-owner]"),
            "{}",
            stderr(&answered)
        );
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

/// Seals the question stream of the scene's project, so a read after it has certified history to checkpoint.
fn seal_questions(scene: &Scene) {
    use fgos_event_store::{
        layout::{Layout, StreamId},
        seal::{seal_checkpointed, SealRequest},
    };
    use fgos_git::{GitDriver, ResolveRepo};
    let driver = GitDriver::new(&scene.root.join("state")).unwrap();
    let repo = match driver
        .resolve_repo(&scene.project(), &scene.project())
        .unwrap()
    {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("fixture repository"),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
    let stream = StreamId::parse("project:questions").unwrap();
    seal_checkpointed(
        &driver,
        &repo,
        SealRequest {
            layout: &layout,
            machine: "m-test",
            stream: &stream,
            held_ranks: &[],
            hot_lock_depth: 0,
            opportunistic: false,
        },
        &fgos_event_store::fsio::OsFileSystem,
        None,
    )
    .unwrap();
}

#[test]
fn a_read_after_a_checkpoint_folds_only_the_events_after_it() {
    // A read that walks the sealed history from zero replaces the checkpoint file, one that continues from it
    // leaves the file as it is; so a file that survives later reads (the inode is unchanged) proves they
    // folded only the events after the checkpoint. The store's own rules for what a checkpoint may continue
    // from are owned by the event-store crate; this proves the questions verbs use it.
    let scene = Scene::new("checkpointed", BRIDGE_WITH_WORK);
    let first = scene.ask();
    // A read writes a checkpoint only for history the store has sealed; local-only entries are re-read cheaply.
    seal_questions(&scene);
    let shown = scene.run(&["questions", "show", &first], b"");
    assert!(shown.status.success(), "show: {shown:?}");

    let cache = scene.root.join("state/cache/questions");
    let files: Vec<PathBuf> = fs::read_dir(&cache)
        .unwrap_or_else(|e| panic!("no checkpoint under {cache:?}: {e}"))
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1, "one checkpoint for the clone: {files:?}");
    use std::os::unix::fs::MetadataExt;
    let inode = fs::metadata(&files[0]).unwrap().ino();

    let again = scene.run(&["questions", "show", &first], b"");
    assert!(again.status.success(), "show: {again:?}");
    assert_eq!(fs::metadata(&files[0]).unwrap().ino(), inode);
    // A question written after the checkpoint is read on top of it, and the one before it is still read.
    let second = scene.ask();
    let after = scene.run(&["questions", "show", &second], b"");
    assert!(after.status.success(), "show: {after:?}");
    assert!(text(&after).starts_with(&second), "{}", text(&after));
    let before = scene.run(&["questions", "show", &first], b"");
    assert!(before.status.success(), "show: {before:?}");
    assert!(text(&before).starts_with(&first), "{}", text(&before));
}

#[test]
fn list_and_show_print_a_defaulted_question_with_state_defaulted_the_default_taken_and_answer_still_accepted(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: list_and_show_print_a_defaulted_question_with_state_defaulted_the_default_taken_and_answer_still_accepted: running under the fgOS gate");
        return;
    }
    use fgos_event_store::{
        append::{append, AppendRequest, EventInput},
        layout::{Layout, StreamId},
        registry::Registry,
    };
    use fgos_git::{GitDriver, ResolveRepo};

    let scene = Scene::new("defaulted-display", BRIDGE_WITH_WORK);
    let id = scene.ask();
    let driver = GitDriver::new(&scene.root.join("state")).unwrap();
    let repo = match driver
        .resolve_repo(&scene.project(), &scene.project())
        .unwrap()
    {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("fixture repository"),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
    let stream = StreamId::parse("project:questions").unwrap();
    append(
        &layout,
        &Registry::shipped().unwrap(),
        AppendRequest {
            stream: &stream,
            events: &[EventInput {
                event_type: "questions.defaulted".into(),
                schema_version: 1,
                payload: serde_json::json!({
                    "id": id,
                    "at": "2026-11-18T12:00:00.000Z",
                    "default": "fold into one after two days",
                    "deadline": "2026-11-18T12:00:00.000Z"
                }),
                ts: "2026-11-18T12:00:00.000Z".into(),
            }],
            cursor: &Default::default(),
            writer: "fixture",
            machine: "m-test",
            held_ranks: &[],
        },
    )
    .unwrap();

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
