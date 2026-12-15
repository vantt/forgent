//! The knowledge registry's verbs as a process: every scenario of `knowledge-verbs-vectors.v1.json` (the write
//! verbs) and `knowledge-reads-vectors.v1.json` (`knowledge status`, `docs-index`, `decision-index`), recorded
//! from the Node CLI, replayed through the binary over a real repository and Event Store. The registry's rules (the
//! fold, the resolver, the lints, the two indexes) are owned by the documentation crate's tests
//! (`packages/documentation/rust/tests/`); this file proves the verbs read their arguments, the repository, the
//! docs tree and the config, and write through the store and into the tree the way the Node arms did.
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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

/// A repository with one commit and an initialised store, a private state root with a machine id, and a folder
/// for the files a call reads.
struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: usize) -> Self {
        let root =
            std::env::temp_dir().join(format!("fgos-knowledge-verbs-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in ["home", "state", "inputs"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let root = fs::canonicalize(root).unwrap();
        let project = root.join("project");
        fs::create_dir_all(&project).unwrap();
        git(&root, &["init", "-q", "-b", "work", "project"]);
        git(&project, &["config", "fgos.machineid", "m-test"]);
        fs::write(project.join("README.md"), "# Test\n").unwrap();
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

    fn inputs(&self) -> String {
        self.root.join("inputs").to_string_lossy().into_owned()
    }

    fn run(&self, args: &[String]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_fgos"))
            .current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", "00000000-0000-4000-8000-0000000000aa")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .arg("--json")
            .output()
            .unwrap()
    }

    fn commit(&self, path: &str, content: &str) {
        let file = self.project().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, content).unwrap();
        git(&self.project(), &["add", "--", path]);
        git(&self.project(), &["commit", "-q", "-m", path]);
    }

    /// An admission work item on the project stream, the kind a handoff names.
    fn work_item(&self, id: &str) {
        self.event("work.add", json!({"id": id, "title": "admission request"}));
    }

    /// One event on the project stream, stamped now, written the way another writer of the stream would.
    fn event(&self, event_type: &str, payload: Value) {
        use fgos_event_store::{
            append::{append, AppendRequest, EventInput},
            cursor::Cursor,
            identity::StoreIdentity,
            layout::{Layout, StreamId},
            read::{read, ReadRequest},
            registry::Registry,
        };
        let state = self.root.join("state");
        let driver = fgos_git::GitDriver::new(&state).unwrap();
        let fgos_git::ResolveRepo::Repository(repo) = driver
            .resolve_repo(&self.project(), &self.project())
            .unwrap()
        else {
            panic!("no repository")
        };
        let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
        let machine = "m-test";
        let stream = StreamId::parse("project").unwrap();
        // A store nobody wrote yet has no identity and nothing to cover: the append below creates it.
        let cover = StoreIdentity::open(&layout, machine).map_or_else(
            |_| Default::default(),
            |identity| {
                read(
                    &driver,
                    &repo,
                    ReadRequest {
                        machine,
                        layout: &layout,
                        origin: &identity.store_id,
                        streams: std::slice::from_ref(&stream),
                        cursor: &Cursor::default(),
                        folded: &[],
                        project: true,
                    },
                )
                .unwrap()
                .cursor
                .cover
                .into_iter()
                .collect()
            },
        );
        append(
            &layout,
            &Registry::shipped().unwrap(),
            AppendRequest {
                stream: &stream,
                events: &[EventInput {
                    event_type: event_type.into(),
                    schema_version: 1,
                    payload,
                    ts: fgos_identity::text::iso_utc_now(),
                }],
                cursor: &cover,
                writer: "test",
                machine,
                held_ranks: &[],
            },
        )
        .unwrap();
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Every timestamp written `<ts>`, as the recording wrote it.
fn masked(value: Value) -> Value {
    match value {
        Value::String(s)
            if s.len() >= 20 && s.as_bytes()[4] == b'-' && s.as_bytes()[10] == b'T' =>
        {
            Value::String("<ts>".into())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(masked).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(k, v)| (k, masked(v))).collect()),
        other => other,
    }
}

/// What the recording kept of an answer: a write's event as type and payload.
fn recorded_shape(data: Value) -> Value {
    let mut data = masked(data);
    if let Some(event) = data.get_mut("event") {
        *event = json!({"type": event["type"], "payload": event["payload"]});
    }
    data
}

const NOT_JSON: &str = "is not valid JSON: ";

#[test]
fn every_recorded_knowledge_call_answers_what_the_node_cli_answered() {
    let scenarios: Vec<Value> = [
        include_str!("../../../packages/documentation/contracts/knowledge-verbs-vectors.v1.json"),
        include_str!("../../../packages/documentation/contracts/knowledge-reads-vectors.v1.json"),
    ]
    .into_iter()
    .flat_map(|vectors| {
        let vectors: Value = serde_json::from_str(vectors).unwrap();
        vectors["scenarios"].as_array().unwrap().clone()
    })
    .collect();
    let mut failures = Vec::new();
    for (index, scenario) in scenarios.iter().enumerate() {
        let scene = Scene::new(index);
        let name = scenario["name"].as_str().unwrap();
        for step in scenario["steps"].as_array().unwrap() {
            if let Some([path, content]) = step["commit"].as_array().map(Vec::as_slice) {
                scene.commit(path.as_str().unwrap(), content.as_str().unwrap());
                continue;
            }
            if let Some([file, content]) = step["input"].as_array().map(Vec::as_slice) {
                fs::write(
                    Path::new(&scene.inputs()).join(file.as_str().unwrap()),
                    content.as_str().unwrap(),
                )
                .unwrap();
                continue;
            }
            if let Some(config) = step.get("config") {
                fs::write(
                    scene.project().join(".fgos/config.json"),
                    config.to_string(),
                )
                .unwrap();
                continue;
            }
            if let Some(id) = step["workItem"].as_str() {
                scene.work_item(id);
                continue;
            }
            if let Some(event) = step.get("event") {
                scene.event(event["type"].as_str().unwrap(), event["payload"].clone());
                continue;
            }
            let args: Vec<String> = step["run"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_str().unwrap().replace("{inputs}", &scene.inputs()))
                .collect();
            let label = format!("{name}: {}", args.join(" "));
            let out = scene.run(&args);
            let expect = &step["expect"];
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            let want_stderr = expect["stderr"]
                .as_str()
                .unwrap()
                .replace("{inputs}", &scene.inputs());
            let same_stderr = match want_stderr.find(NOT_JSON) {
                Some(at) => stderr.starts_with(&want_stderr[..at + NOT_JSON.len()]),
                None => stderr == want_stderr,
            };
            if out.status.code() != expect["exit"].as_i64().map(|c| c as i32) || !same_stderr {
                failures.push(format!(
                    "{label}\n  exit {:?} want {}\n  stderr {stderr:?}\n  want   {want_stderr:?}",
                    out.status.code(),
                    expect["exit"]
                ));
                continue;
            }
            if let Some(want) = expect.get("data").filter(|d| !d.is_null()) {
                let answer: Value = match serde_json::from_slice(&out.stdout) {
                    Ok(answer) => answer,
                    Err(e) => {
                        failures.push(format!(
                            "{label}: stdout is not JSON ({e}): {:?}",
                            String::from_utf8_lossy(&out.stdout)
                        ));
                        continue;
                    }
                };
                let got = recorded_shape(answer["data"].clone());
                if &got != want {
                    failures.push(format!("{label}\n  data {got}\n  want {want}"));
                }
            }
            if let Some([path, want]) = step["file"].as_array().map(Vec::as_slice) {
                let got = fs::read_to_string(scene.project().join(path.as_str().unwrap())).ok();
                if got.as_deref() != want.as_str() {
                    failures.push(format!("{label}\n  {path} holds {got:?}\n  want {want}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// The recorded scenarios name only work items the project stream added, the one kind of request item the Node
/// arms knew. A backlog row lives on another stream, behind the work-item door, so no recording proves the verb
/// resolves one.
#[test]
fn a_handoff_request_naming_a_backlog_row_is_accepted_and_an_unknown_id_is_refused_by_name() {
    let scene = Scene::new(usize::MAX);
    // The coding domain's compiled registry, as a project that keeps its own domains has it: `backlog add`
    // opens its row in that domain.
    let domain = scene.project().join("domains/coding");
    fs::create_dir_all(&domain).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding/compiled.json"),
        domain.join("compiled.json"),
    )
    .unwrap();
    let inputs = PathBuf::from(scene.inputs());
    fs::write(
        inputs.join("row.json"),
        json!({
            "title": "Admission request: reclaim keeps the branch of a merged worktree",
            "why": "No unit carries the claim.",
            "doneWhen": "Admission decided the request.",
            "notes": "Handed off by a retrospective item.",
            "area": "documentation",
            "priority": "P3",
        })
        .to_string(),
    )
    .unwrap();
    fs::write(inputs.join("material.md"), "Drafted text.\n").unwrap();
    fs::write(
        inputs.join("locate.json"),
        r#"{"query":"reclaim keeps the branch","candidates":[]}"#,
    )
    .unwrap();
    let args = |list: &[&str]| -> Vec<String> {
        list.iter()
            .map(|a| a.replace("{inputs}", &scene.inputs()))
            .collect()
    };
    let added = scene.run(&args(&["backlog", "add", "--input", "{inputs}/row.json"]));
    assert!(added.status.success(), "backlog add: {added:?}");
    let added: Value = serde_json::from_slice(&added.stdout).unwrap();
    let row = added["data"]["id"].as_str().expect("the row's id");
    let handoff = |request: &str| {
        scene.run(&args(&[
            "knowledge",
            "handoff",
            "--capture-id",
            "retro-1",
            "--request",
            request,
            "--claim",
            "Reclaim keeps the branch of a merged worktree.",
            "--material-file",
            "{inputs}/material.md",
            "--locate-file",
            "{inputs}/locate.json",
        ]))
    };

    let unknown = handoff("p-no-such-row");
    assert_eq!(unknown.status.code(), Some(4), "{unknown:?}");
    assert_eq!(
        String::from_utf8_lossy(&unknown.stderr),
        "fgos: capture.handoff: request item 'p-no-such-row' is not an existing work item\n"
    );

    let accepted = handoff(row);
    assert!(accepted.status.success(), "handoff: {accepted:?}");
    let accepted: Value = serde_json::from_slice(&accepted.stdout).unwrap();
    assert_eq!(
        accepted["data"],
        json!({"handedOff": true, "captureId": "retro-1", "requestId": row})
    );

    // The stream folds again with the row's handoff in it: a later read still resolves the request item.
    let status = scene.run(&args(&["knowledge", "status"]));
    assert!(status.status.success(), "knowledge status: {status:?}");
}
