//! `fgos hook questions` as a process: two sessions each get only the answers to their own questions, a stop blocks
//! (Claude Code, and Codex through the thread its payload names) and passes when the notice is already in the
//! transcript, the hook writes no file, and a session whose question was acked is told nothing. The rule behind who is
//! told (the session or one of its `head:` roles, rotation included) and the stop cases (`stop_hook_active`, notices
//! already shown) are owned by the module's unit tests; this file proves the wiring of the binary over the view
//! `.fgos/cache/questions.json`, and over the question stream itself (checkpointed, with the view as the fallback).
//! The `post-tool-use` event's wiring is proved here too: an `AskUserQuestion` result answers the asking session's
//! own question once (the payload's session in the bare or the machine-prefixed form, a head included), and every
//! marked answer that is not recorded says so with its refusal code (the route's rule is the questions crate's
//! `answer_from_tool_result` proof).
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SESSION_A: &str = "00000000-0000-4000-8000-0000000000aa";
const SESSION_B: &str = "00000000-0000-4000-8000-0000000000bb";

struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: &str) -> Self {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-questions-hook-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("state")).unwrap();
        fs::create_dir_all(root.join("project/.fgos/cache")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(root.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        Self { root }
    }

    fn view_path(&self) -> PathBuf {
        self.root.join("project/.fgos/cache/questions.json")
    }

    fn write_view(&self, questions: Vec<Value>) {
        fs::write(
            self.view_path(),
            json!({ "v": 1, "questions": questions }).to_string(),
        )
        .unwrap();
    }

    /// The binary run with the session environment of `var` (`FGOS_SESSION_ID` for Claude Code's tool process; a
    /// Codex hook process carries none).
    fn fgos_with(&self, var: Option<(&str, &str)>, args: &[&str]) -> Command {
        let mut command = Command::new(PathBuf::from(env!("CARGO_BIN_EXE_fgos")));
        command
            .current_dir(self.root.join("project"))
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .args(args);
        if let Some((name, value)) = var {
            command.env(name, value);
        }
        command
    }

    fn fgos(&self, session: &str, args: &[&str]) -> Command {
        self.fgos_with(Some(("FGOS_SESSION_ID", session)), args)
    }

    /// The Identity id of the session the environment names (machine id, slash, the environment's id).
    fn identity_of(&self, session: &str) -> String {
        let out = self
            .fgos(session, &["identity", "session", "--json"])
            .output()
            .unwrap();
        assert!(out.status.success(), "identity session: {out:?}");
        let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
        doc["data"]["id"].as_str().unwrap().to_owned()
    }

    fn run(&self, session: &str, event: &str, stdin: &str) -> Output {
        self.spawn(
            self.fgos(session, &["hook", "questions", "--event", event]),
            stdin,
        )
    }

    fn spawn(&self, mut command: Command, stdin: &str) -> Output {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        child.wait_with_output().unwrap()
    }

    /// The files under the project, with their bytes, to prove the hook wrote nothing.
    fn tree(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    out.insert(path.clone(), fs::read(&path).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.root, &mut out);
        out
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn question(id: &str, state: &str, session: &str, handle: &str) -> Value {
    json!({
        "state": state,
        "asked": { "id": id, "ref": { "value": "plan:p", "branch": "work", "commit": "c" },
                   "asker": { "sessionId": session, "handle": handle, "roles": [], "machine": "m-test" } },
        "answer": { "id": id, "option": "A", "by": "owner", "answeredAt": "2026-11-19T00:00:00Z" }
    })
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn each_session_is_told_only_the_answers_to_its_own_questions_and_the_hook_writes_nothing() {
    let scene = Scene::new("prompt");
    let (id_a, id_b) = (scene.identity_of(SESSION_A), scene.identity_of(SESSION_B));
    scene.write_view(vec![
        question("q-a", "answered", &id_a, "miu"),
        question("q-b", "answered", &id_b, "kai"),
        question("q-open", "open", &id_a, "miu"),
    ]);
    let before = scene.tree();

    let a = scene.run(SESSION_A, "user-prompt-submit", "");
    assert!(a.status.success(), "{a:?}");
    assert_eq!(
        out(&a),
        "owner answered q-a (plan:p, asked by miu): A; write it back to plan:p, then: fgos questions ack q-a\n"
    );
    let b = scene.run(SESSION_B, "user-prompt-submit", "");
    assert_eq!(
        out(&b),
        "owner answered q-b (plan:p, asked by kai): A; write it back to plan:p, then: fgos questions ack q-b\n"
    );
    let other = scene.run(
        "00000000-0000-4000-8000-0000000000cc",
        "user-prompt-submit",
        "",
    );
    assert!(other.status.success() && out(&other).is_empty());
    assert_eq!(scene.tree(), before, "the hook wrote a file");
}

#[test]
fn a_stop_blocks_until_the_notice_is_in_the_transcript_and_a_missing_view_prints_nothing() {
    let scene = Scene::new("stop");
    let id_a = scene.identity_of(SESSION_A);
    scene.write_view(vec![question("q-a", "answered", &id_a, "miu")]);
    let transcript = scene.root.join("transcript.jsonl");
    fs::write(&transcript, "{\"type\":\"user\"}\n").unwrap();
    let payload = json!({ "hook_event_name": "Stop", "stop_hook_active": false, "transcript_path": transcript })
        .to_string();
    let before = scene.tree();

    let blocked = scene.run(SESSION_A, "stop", &payload);
    assert!(blocked.status.success(), "{blocked:?}");
    let doc: Value = serde_json::from_str(out(&blocked).trim()).unwrap();
    assert_eq!(doc["decision"], "block");
    assert!(doc["reason"]
        .as_str()
        .unwrap()
        .contains("fgos questions ack q-a"));

    // The notice was shown on the prompt, so the transcript holds its line: the stop passes.
    fs::write(
        &transcript,
        "{\"context\":\"owner answered q-a: write it back, then: fgos questions ack q-a\"}\n",
    )
    .unwrap();
    assert!(out(&scene.run(SESSION_A, "stop", &payload)).is_empty());
    let before = {
        let mut tree = before;
        tree.insert(transcript.clone(), fs::read(&transcript).unwrap());
        tree
    };
    assert_eq!(scene.tree(), before, "the hook wrote a file");

    fs::remove_file(scene.view_path()).unwrap();
    let none = scene.run(SESSION_A, "user-prompt-submit", "");
    assert!(none.status.success() && out(&none).is_empty());
}

#[test]
fn a_codex_stop_names_its_session_in_the_payload_not_in_the_hook_process_environment() {
    let scene = Scene::new("codex");
    let thread = "00000000-0000-4000-8000-0000000000dd";
    let id = {
        let out = scene
            .fgos_with(
                Some(("CODEX_THREAD_ID", thread)),
                &["identity", "session", "--json"],
            )
            .output()
            .unwrap();
        let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
        doc["data"]["id"].as_str().unwrap().to_owned()
    };
    scene.write_view(vec![question("q-c", "answered", &id, "cdx")]);
    let transcript = scene.root.join("transcript.jsonl");
    fs::write(&transcript, "{}\n").unwrap();
    let stop = |session: &str| {
        let payload = json!({ "hook_event_name": "Stop", "session_id": session,
                              "stop_hook_active": false, "transcript_path": transcript })
        .to_string();
        scene.spawn(
            scene.fgos_with(
                None,
                &["hook", "questions", "--cli", "codex", "--event", "stop"],
            ),
            &payload,
        )
    };
    let blocked = stop(thread);
    let doc: Value = serde_json::from_str(out(&blocked).trim()).unwrap();
    assert_eq!(doc["decision"], "block");
    assert!(doc["reason"]
        .as_str()
        .unwrap()
        .contains("fgos questions ack q-c"));
    assert!(out(&stop("00000000-0000-4000-8000-0000000000ee")).is_empty());
}

#[test]
fn after_the_ack_the_session_is_told_nothing() {
    let scene = Scene::new("ack");
    let id_a = scene.identity_of(SESSION_A);
    scene.write_view(vec![question("q-a", "answered", &id_a, "miu")]);
    assert!(!out(&scene.run(SESSION_A, "user-prompt-submit", "")).is_empty());
    // What the verb leaves in the view after `fgos questions ack q-a`.
    scene.write_view(vec![question("q-a", "acked", &id_a, "miu")]);
    assert!(out(&scene.run(SESSION_A, "user-prompt-submit", "")).is_empty());
    assert!(out(&scene.run(SESSION_A, "stop", "{}")).is_empty());
}

#[test]
fn a_defaulted_unacked_question_gives_one_prompt_line_and_blocks_one_stop_until_shown_or_acked() {
    let scene = Scene::new("defaulted");
    let id_a = scene.identity_of(SESSION_A);
    let id_b = scene.identity_of(SESSION_B);
    let defaulted = |id: &str, session: &str, handle: &str| {
        json!({
            "state": "defaulted",
            "asked": {
                "id": id,
                "ref": { "value": "plan:p", "branch": "work", "commit": "c" },
                "asker": { "sessionId": session, "handle": handle, "roles": [], "machine": "m-test" }
            },
            "defaulted": {
                "id": id,
                "at": "2026-11-19T02:00:00Z",
                "default": "keep store A for this plan",
                "deadline": "2026-11-19T02:00:00Z"
            }
        })
    };
    scene.write_view(vec![
        defaulted("q-da", &id_a, "miu"),
        defaulted("q-db", &id_b, "kai"),
    ]);

    let prompt = out(&scene.run(SESSION_A, "user-prompt-submit", ""));
    assert_eq!(
        prompt,
        "default applied for q-da (plan:p, asked by miu): keep store A for this plan; apply it at plan:p, then: fgos questions ack q-da\n"
    );

    let transcript = scene.root.join("transcript.jsonl");
    fs::write(&transcript, "{\"type\":\"user\"}\n").unwrap();
    let payload = json!({
        "hook_event_name": "Stop",
        "stop_hook_active": false,
        "transcript_path": transcript
    })
    .to_string();
    let blocked = out(&scene.run(SESSION_A, "stop", &payload));
    let doc: Value = serde_json::from_str(blocked.trim()).unwrap();
    assert_eq!(doc["decision"], "block");
    let reason = doc["reason"].as_str().unwrap();
    assert!(reason.contains("q-da") && reason.contains("keep store A for this plan"));
    assert!(reason.contains("fgos questions ack q-da"));

    // Once the notice is in the transcript, Stop passes; once acked, prompt and Stop are silent.
    fs::write(&transcript, "{\"context\":\"fgos questions ack q-da\"}\n").unwrap();
    assert!(out(&scene.run(SESSION_A, "stop", &payload)).is_empty());

    scene.write_view(vec![json!({
        "state": "acked",
        "asked": {
            "id": "q-da",
            "ref": { "value": "plan:p", "branch": "work", "commit": "c" },
            "asker": { "sessionId": id_a, "handle": "miu", "roles": [], "machine": "m-test" }
        },
        "defaulted": {
            "id": "q-da",
            "at": "2026-11-19T02:00:00Z",
            "default": "keep store A for this plan",
            "deadline": "2026-11-19T02:00:00Z"
        },
        "acked": { "id": "q-da", "by": "miu", "at": "2026-11-19T02:05:00Z" }
    })]);
    assert!(out(&scene.run(SESSION_A, "user-prompt-submit", "")).is_empty());
    assert!(out(&scene.run(SESSION_A, "stop", &payload)).is_empty());
}

/// The hook over a real repository and its real Event Store stream: heads ask and answer through the host.
mod real_stream {
    use super::*;
    use std::time::Instant;

    fn fgos_bin() -> PathBuf {
        PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
    }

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

    const QUESTION: &str = r#"{"stage":"planning","headline":"Which store do we use?","blocks":"plan p phase 3","parts":{"what":"choose a store","cause":"two stores exist","options":[{"label":"A","does":"d","gain":"g","harm":"h","cost":"c","recommended":true},{"label":"B","does":"d","gain":"g","harm":"h","cost":"c"}],"recommendation":"A","default":"Without an answer the asker keeps store A for this plan","scope":{"allows":"A for this plan","forbids":"changing other plans"}}}"#;

    /// A repository with one commit holding `plans/p/plan.md`, a private state root with a machine id, and heads that
    /// hold roles in Identity, each with the run directory its supervisor would have written.
    struct Scene {
        root: PathBuf,
    }

    impl Scene {
        fn new(tag: &str) -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            // `NEXT` keeps two scenes built with the same tag apart. This file is a `[[test]]` of its own in
            // `Cargo.toml`, not a module joined into `all`, so `module_path!` here is a readable prefix in the
            // directory name and no other module competes for it.
            let root = fgos_process::test_support::temp_dir().join(format!(
                "fgos-questions-head-{}-{tag}-{}-{}",
                module_path!().replace("::", "-"),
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
            Self { root }
        }

        fn project(&self) -> PathBuf {
            self.root.join("project")
        }

        /// Registers a head that holds `role` and writes the run directory of its attempt; returns that directory.
        fn head(&self, role: &str, persona: &str) -> PathBuf {
            let pid = std::process::id();
            let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(pid))
                .unwrap()
                .start_time;
            let attempt = format!("att-{persona}");
            let key = fgos_identity::WriterKey {
                source: "FGOS_SESSION_ID",
                value: &attempt,
            };
            fgos_identity::directory::register_writer(
                &self.root.join("state"),
                None,
                &key,
                &fgos_identity::HeadRef { pid, start_time },
                &[role.to_owned()],
                false,
                None,
            )
            .unwrap();
            let run_dir = self.root.join(format!("run-{persona}"));
            fs::create_dir_all(&run_dir).unwrap();
            let envelope = json!({
                "v": 3,
                "cwd": self.project(),
                "hostBin": fgos_bin(),
                "session": { "role": role, "persona": persona },
            });
            fs::write(run_dir.join("envelope.json"), envelope.to_string()).unwrap();
            run_dir
        }

        fn fgos(&self, args: &[&str], stdin: &[u8]) -> Output {
            self.fgos_with(args, stdin, &[])
        }

        fn fgos_with(&self, args: &[&str], stdin: &[u8], env: &[(&str, &Path)]) -> Output {
            let mut child = Command::new(fgos_bin())
                .current_dir(self.project())
                .env_clear()
                .envs(env.iter().copied())
                .env("HOME", self.root.join("home"))
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("FGOS_STATE_ROOT", self.root.join("state"))
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let _ = child.stdin.take().unwrap().write_all(stdin);
            child.wait_with_output().unwrap()
        }

        /// One head request: the route's exit status and its one answer line.
        fn request(&self, run_dir: &Path, verb: &str, args: Value) -> (i32, Value) {
            let body = json!({ "v": 1, "verb": verb, "args": args }).to_string();
            let out = self.fgos(
                &[
                    "internal",
                    "head-questions",
                    "--run-dir",
                    run_dir.to_str().unwrap(),
                ],
                body.as_bytes(),
            );
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            let line = text.lines().last().unwrap_or_default();
            let value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {out:?}"));
            (out.status.code().unwrap(), value)
        }

        fn ask(&self, run_dir: &Path, extra: Value) -> (i32, Value) {
            let mut args = json!({ "input": serde_json::from_str::<Value>(QUESTION).unwrap(), "ref": "plan:p" });
            for (key, value) in extra.as_object().unwrap() {
                args[key] = value.clone();
            }
            self.request(run_dir, "questions ask", args)
        }
    }

    impl Drop for Scene {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// The recorded `AskUserQuestion` result of `session`, answering the question whose text carries `[id]`.
    fn tool_result(session: &str, id: &str) -> Vec<u8> {
        include_str!("fixtures/ask-user-question-post-tool-use.json")
            .replace("SESSION", session)
            .replace("QID", id)
            .into_bytes()
    }

    #[test]
    fn an_ask_user_question_result_answers_the_asking_sessions_own_question_once() {
        let scene = Scene::new("tool-result");
        let shaper = scene.head("head:shaper-bob", "shaper");
        let _secretary = scene.head("head:secretary-miu", "secretary");
        let (exit, asked) = scene.ask(&shaper, json!({}));
        assert_eq!(exit, 0, "{asked}");
        let id = asked["data"]["id"].as_str().unwrap().to_owned();
        let hook = |as_session: &str, payload_session: &str| {
            scene.fgos_with(
                &["hook", "questions", "--event", "post-tool-use"],
                &tool_result(payload_session, &id),
                &[("FGOS_SESSION_ID", Path::new(as_session))],
            )
        };
        let state = || {
            let out = scene.fgos(&["questions", "show", &id, "--json"], b"");
            let doc: Value =
                serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
            doc["data"]["question"].clone()
        };

        let context = |out: Output| -> String {
            assert!(out.status.success(), "{out:?}");
            let doc: Value =
                serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
            doc["hookSpecificOutput"]["additionalContext"]
                .as_str()
                .unwrap()
                .to_owned()
        };

        // Another session's result, and a payload naming another session than the hook process's own, write
        // nothing and say why.
        for (process, payload, code) in [
            ("att-secretary", "att-secretary", "not-asker"),
            ("att-shaper", "att-secretary", "session-mismatch"),
        ] {
            let said = context(hook(process, payload));
            assert!(
                said.starts_with(&format!("{id} NOT recorded ({code}): "))
                    && said.contains("AskUserQuestion")
                    && !said.contains("fgos questions answer"),
                "{said}"
            );
            assert_eq!(state()["state"], "open");
        }

        // The payload's session with the machine prefix (the bare form is the head's case below).
        let full = state()["asked"]["asker"]["sessionId"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(full.ends_with("/att-shaper"), "{full}");
        assert_eq!(
            context(hook("att-shaper", &full)),
            format!("{id} answered: B")
        );
        let question = state();
        assert_eq!(question["state"], "answered");
        assert_eq!(question["answer"]["option"], "B");
        assert_eq!(question["answer"]["via"], "hook:claude");

        // A second delivery of the same result writes nothing and says the question has its outcome.
        let again = context(hook("att-shaper", "att-shaper"));
        assert!(
            again.starts_with(&format!("{id} NOT recorded (question-not-open): "))
                && again.contains("do not ask the owner again"),
            "{again}"
        );

        // A head bound to its CLI session: its payload names the CLI's id while its process env also carries the
        // attempt id, which is not what the hook may compare against.
        let planner = scene.head("head:planner-x", "planner");
        let pid = std::process::id();
        let gate = fgos_identity::HeadRef {
            pid,
            start_time: fgos_process::facts::identity_of(fgos_process::ProcId(pid))
                .unwrap()
                .start_time,
        };
        fgos_identity::directory::bind_agent_session(
            &scene.root.join("state"),
            None,
            &fgos_identity::WriterKey {
                source: "FGOS_SESSION_ID",
                value: "att-planner",
            },
            &fgos_identity::WriterKey {
                source: "CLAUDE_CODE_SESSION_ID",
                value: "uuid-planner",
            },
            &gate,
            pid,
            None,
        )
        .unwrap();
        let (exit, asked) = scene.ask(&planner, json!({}));
        assert_eq!(exit, 0, "{asked}");
        let head_id = asked["data"]["id"].as_str().unwrap().to_owned();
        let out = scene.fgos_with(
            &["hook", "questions", "--event", "post-tool-use"],
            &tool_result("uuid-planner", &head_id),
            &[
                ("FGOS_SESSION_ID", Path::new("att-planner")),
                ("CLAUDE_CODE_SESSION_ID", Path::new("uuid-planner")),
            ],
        );
        assert_eq!(context(out), format!("{head_id} answered: B"));
    }

    /// Serves `count` head requests on `socket` as a run supervisor does for a `questions click`: each goes to the
    /// host route of `run_dir`, whose answer becomes the reply. The supervisor's own checks are the supervisor's.
    fn serve_clicks(
        scene: &Scene,
        socket: &Path,
        run_dir: &Path,
        count: usize,
        hook: impl FnOnce() -> Output + Send,
    ) -> Output {
        use std::io::Read;
        let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
        std::thread::scope(|scope| {
            let child = scope.spawn(hook);
            for _ in 0..count {
                let (mut stream, _) = listener.accept().unwrap();
                let mut len = [0; 4];
                stream.read_exact(&mut len).unwrap();
                let mut body = vec![0; u32::from_be_bytes(len) as usize];
                stream.read_exact(&mut body).unwrap();
                let frame: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(frame["verb"], "questions click");
                let (_, line) = scene.request(run_dir, "questions click", frame["args"].clone());
                let mut reply = json!({ "type": "REPLY", "id": frame["id"] });
                if line["result"] == "done" {
                    reply["result"] = json!("done");
                    reply["data"] = line["data"].clone();
                } else {
                    reply["result"] = json!("refused");
                    reply["code"] = json!("verb-failed");
                    reply["detail"] = line["code"].clone();
                }
                let reply = reply.to_string();
                stream
                    .write_all(&(reply.len() as u32).to_be_bytes())
                    .unwrap();
                stream.write_all(reply.as_bytes()).unwrap();
            }
            child.join().unwrap()
        })
    }

    #[test]
    fn a_confined_heads_click_is_recorded_through_its_request_socket_and_checked_against_its_transcript(
    ) {
        let scene = Scene::new("forwarded");
        let planner = scene.head("head:planner-x", "planner");
        // The launch declared a session folder, as a Claude head's does.
        let home = scene.root.join("head-home");
        let finalization = planner.join("protected/confinement-finalization");
        fs::create_dir_all(&finalization).unwrap();
        fs::write(
            finalization.join("att-1.json"),
            json!({ "resources": [{ "resourceId": "private-home", "pathRef": home, "sessionDir": "projects" }] })
                .to_string(),
        )
        .unwrap();
        let envelope_path = planner.join("envelope.json");
        let mut envelope: Value =
            serde_json::from_slice(&fs::read(&envelope_path).unwrap()).unwrap();
        envelope["attemptId"] = json!("att-1");
        fs::write(&envelope_path, envelope.to_string()).unwrap();
        let (exit, asked) = scene.ask(&planner, json!({}));
        assert_eq!(exit, 0, "{asked}");
        let id = asked["data"]["id"].as_str().unwrap().to_owned();
        let socket = scene.root.join("r.sock");
        let click = |count: usize| {
            let _ = fs::remove_file(&socket);
            let out = serve_clicks(&scene, &socket, &planner, count, || {
                scene.fgos_with(
                    &["hook", "questions", "--event", "post-tool-use"],
                    &tool_result("uuid-planner", &id),
                    &[
                        ("FGOS_CONFINED", Path::new("1")),
                        ("FGOS_HEAD_REQUEST_SOCKET", &socket),
                    ],
                )
            });
            let doc: Value =
                serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
            doc["hookSpecificOutput"]["additionalContext"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let question = || {
            let out = scene.fgos(&["questions", "show", &id, "--json"], b"");
            serde_json::from_slice::<Value>(&out.stdout).unwrap()["data"]["question"].clone()
        };

        // No prompt in the head's transcript: nothing is written, and the reason is named.
        let said = click(1);
        assert!(
            said.starts_with(&format!("{id} NOT recorded (click-not-in-transcript): ")),
            "{said}"
        );
        assert_eq!(question()["state"], "open");

        // The CLI has written the prompt, not yet its result: the click is recorded as forwarded.
        let transcript = home.join("projects/p/00000000-0000-4000-8000-0000000000cc.jsonl");
        fs::create_dir_all(transcript.parent().unwrap()).unwrap();
        let prompt = json!({ "type": "assistant", "message": { "content": [{
            "type": "tool_use", "id": "toolu_1", "name": "AskUserQuestion",
            "input": { "questions": [{ "question": format!("Which store do we use? [{id}]") }] }
        }] } });
        fs::write(&transcript, format!("{prompt}\n")).unwrap();
        assert_eq!(click(1), format!("{id} answered: B"));
        assert_eq!(question()["answer"]["via"], "hook:claude-forwarded");
        assert_eq!(question()["answer"]["by"], "owner");
    }

    /// The hook's fold freshness rule is owned by the crate's remote-event proof; this proves the real hook
    /// is wired to that fold rather than to an out-of-date view left by a local writer before a sync.
    #[test]
    fn the_receipt_hook_reads_the_stream_even_when_the_local_view_has_no_answer() {
        let scene = Scene::new("hook-fold");
        let shaper = scene.head("head:shaper-bob", "shaper");
        let secretary = scene.head("head:secretary-miu", "secretary");
        let (exit, asked) = scene.ask(&shaper, json!({}));
        assert_eq!(exit, 0, "{asked}");
        let id = asked["data"]["id"].as_str().unwrap();
        let view = scene.project().join(".fgos/cache/questions.json");
        let stale = fs::read(&view).unwrap();
        let (exit, answered) = scene.request(
            &secretary,
            "questions answer",
            json!({ "id": id, "option": "A" }),
        );
        assert_eq!(exit, 0, "{answered}");
        let answered_view = fs::read(&view).unwrap();
        // A sizeable sealed history exercises the checkpoint across fresh hook processes. The store's
        // checkpoint proofs own cursor validation; this boundary proof owns the hook's use of that door.
        {
            use fgos_event_store::{
                append::{append, AppendRequest, EventInput},
                layout::{Layout, StreamId},
                registry::Registry,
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
            let question: Value = serde_json::from_slice(&answered_view).unwrap();
            let mut events = Vec::new();
            for n in 0..1000 {
                let id = format!("q-history{n:04}");
                let mut asked = question["questions"][0]["asked"].clone();
                asked["id"] = json!(id);
                for (event_type, payload) in [
                    ("questions.asked", asked),
                    (
                        "questions.cancelled",
                        json!({ "id": id, "by": "fixture", "reason": "closed", "at": "2026-11-29T00:00:00.000Z" }),
                    ),
                ] {
                    events.push(EventInput {
                        event_type: event_type.into(),
                        schema_version: 1,
                        payload,
                        ts: "2026-11-29T00:00:00.000Z".into(),
                    });
                }
            }
            append(
                &layout,
                &Registry::shipped().unwrap(),
                AppendRequest {
                    stream: &stream,
                    events: &events,
                    cursor: &Default::default(),
                    writer: "fixture",
                    machine: "m-test",
                    held_ranks: &[],
                },
            )
            .unwrap();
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
        fs::write(&view, &stale).unwrap();
        let hook = || {
            scene.fgos_with(
                &["hook", "questions", "--event", "user-prompt-submit"],
                b"",
                &[("FGOS_SESSION_ID", Path::new("att-shaper"))],
            )
        };
        let out = hook();
        assert!(out.status.success(), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(&format!("owner answered {id}")),
            "{out:?}"
        );
        assert_eq!(fs::read(&view).unwrap(), stale);
        let checkpoint = fs::read_dir(scene.root.join("state/cache/questions"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        use std::os::unix::fs::MetadataExt;
        let checkpoint_inode = fs::metadata(&checkpoint).unwrap().ino();
        let checkpoint_bytes = fs::read(&checkpoint).unwrap();
        let cached: Value = serde_json::from_slice(&checkpoint_bytes).unwrap();
        assert_eq!(cached["events"].as_array().unwrap().len(), 2002);
        fs::remove_file(&view).unwrap();
        let started = Instant::now();
        let out = hook();
        eprintln!(
            "checkpointed receipt hook: 2,002 events, {} checkpoint bytes, {:?}",
            checkpoint_bytes.len(),
            started.elapsed()
        );
        assert_eq!(fs::read(&checkpoint).unwrap(), checkpoint_bytes);
        assert_eq!(fs::metadata(&checkpoint).unwrap().ino(), checkpoint_inode,
        "an unchanged sealed history must continue its checkpoint, not replace it after a walk from zero");
        assert!(String::from_utf8_lossy(&out.stdout).contains(id), "{out:?}");
        assert!(!view.exists(), "hook must not rebuild a missing view");

        // An answer that exists only as hot, unsealed local events, read on top of the reused checkpoint.
        let (exit, asked) = scene.ask(&shaper, json!({}));
        assert_eq!(exit, 0, "{asked}");
        let hot_id = asked["data"]["id"].as_str().unwrap().to_owned();
        let (exit, answered) = scene.request(
            &secretary,
            "questions answer",
            json!({ "id": hot_id, "option": "B" }),
        );
        assert_eq!(exit, 0, "{answered}");
        fs::write(&view, &stale).unwrap();
        let out = hook();
        assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(&format!("owner answered {hot_id}")),
            "a hot, unsealed answer must reach the hook on a reused checkpoint: {out:?}"
        );
        assert_eq!(fs::read(&view).unwrap(), stale);

        // A confined head may not be able to open Git or the stream. Preserve the old bounded
        // view path in that case, rather than losing a notice that is already cached.
        fs::write(&view, &answered_view).unwrap();
        fs::write(
            scene.project().join(".git/fgos/events/store.json"),
            b"unreadable store identity",
        )
        .unwrap();
        let out = hook();
        assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains(id), "{out:?}");
        assert_eq!(fs::read(&view).unwrap(), answered_view);
        // The same failure without a usable fallback remains fail-open and silent.
        fs::write(&view, vec![b' '; 4 * 1024 * 1024 + 1]).unwrap();
        let out = hook();
        assert!(
            out.status.success() && out.stderr.is_empty() && out.stdout.is_empty(),
            "{out:?}"
        );
    }
}
