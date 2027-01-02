#![cfg(target_os = "linux")]
//! `fgos workflow start|answer|resume|close|gate` as processes of the built host, in a throwaway project whose one
//! executor is a shell script confined by bwrap. What a case does step by step is owned by the `fgos-workflow` crate;
//! these cases prove what only the host's door decides: flag validation and refusals before any run exists, the
//! detached and foreground advance, the owner's grant against a caller under an agent CLI, and what a start's options
//! reach.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn fresh_dir(prefix: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "{prefix}_{}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

/// A dev release manifest over this checkout's payload, so the host finds the shipped Workflows and agents.
/// Its one content payload is the whole checkout, which the manifest declares no files of, so its digest is that of
/// the empty row list (contract release-manifest section 10).
fn dev_manifest(dir: &Path) -> PathBuf {
    let mut manifest = serde_json::json!({
        "schemaVersion": 2,
        "entries": { "fgos": "target/debug/fgos" },
        "components": { "payload": { "root": ".", "digest": format!("sha256:{:x}", Sha256::digest(b"[]")) } },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": [],
    });
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] =
        serde_json::json!(format!("sha256:{:x}", Sha256::digest(canonical.as_bytes())));
    let path = dir.join("manifest.json");
    fs::write(&path, serde_json::to_string_pretty(&manifest).unwrap()).unwrap();
    path
}

const CONFIG_HEADER: &str = "# @fgos:v1\n\n";

/// The worker every seat runs: it writes a done report where its brief asks for one (voting for "full" when the brief
/// declares choices), and writes each file its brief names as `WRITE:<path>` when it is a producer.
const WORKER: &str = r#"#!/bin/sh
prompt="$*"
target=$(printf '%s\n' "$prompt" | grep -o 'Write structured JSON to [^ ]*result-1\.json' | head -n 1 | sed 's/^Write structured JSON to //')
[ -n "$target" ] || exit 0
stance=''
case "$prompt" in *'Declared choices: '*) stance=',"stance":{"choice":"full","confidence":0.9}' ;; esac
case "$target" in
  */producer/*)
    for w in $(printf '%s\n' "$prompt" | grep -o 'WRITE:[^ ]*' | sed 's/^WRITE://'); do
      mkdir -p "$(dirname "$w")"; printf '%s written\n' "$w" > "$w"
    done ;;
esac
dir=$(dirname "$target")
[ -d "$dir/worker-output/outbox" ] && dir="$dir/worker-output/outbox"
mkdir -p "$dir"
printf '# Report\nThe assigned work was carried out and checked in full detail here.\n' > "$dir/report-1.md"
case "$prompt" in
  *'The lead answered:'*) ;;
  *MISSING-PREMISE*)
    printf '{"status":"blocked","summary":"Stopped","blocker":"premise","wrongBrief":{"problem":"the named file is not there","evidence":["ls found nothing"]}}' > "$dir/result-1.json"
    exit 0 ;;
esac
printf '{"status":"done","summary":"Done","assessment":{"verdict":"pass"}%s}' "$stance" > "$dir/result-1.json"
"#;

/// A project with one bwrap-confined executor `test-sh` serving `docs:write`, its own HOME, state root and confinement
/// registry, under the test temp directory; the worker script sits under the cargo target, outside the private `/tmp`
/// a confined launch gets.
struct Project {
    root: PathBuf,
    home: PathBuf,
    state: PathBuf,
    registry: PathBuf,
    manifest: PathBuf,
}

impl Project {
    fn new(prefix: &str) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let root = fresh_dir(&format!("{prefix}_project"));
        let side = fresh_dir(&format!("{prefix}_side"));
        let home = side.join("home");
        let state = side.join("state");
        for dir in [&home.join(".fgos"), &state] {
            fs::create_dir_all(dir).unwrap();
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let git = |args: &[&str]| {
            assert!(Command::new("git")
                .args(args)
                .current_dir(&root)
                .stdout(Stdio::null())
                .status()
                .unwrap()
                .success())
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "wf@test.local"]);
        git(&["config", "user.name", "Workflow Test"]);
        git(&["config", "fgos.machineId", "testbox"]);
        fs::write(root.join("README.md"), "# Workflow test\n").unwrap();
        fs::write(root.join(".gitignore"), ".fgos/\n").unwrap();
        git(&["add", "README.md", ".gitignore"]);
        git(&["commit", "-q", "-m", "initial"]);
        // The human gate door appends to the repository's store, whose lock directory must exist, 0700.
        let locks = root.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [root.join(".git/fgos"), root.join(".git/fgos/events"), locks] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        // The activation fence a writing unit's worktree is created under.
        let fence = root.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        fgos_identity::machine::mint_here(&state).unwrap();
        // A confined launch's /tmp is private to it, so the worker lives where the sandbox sees the host's file.
        let worker_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(side.file_name().expect("side dir has a name"));
        fs::create_dir_all(&worker_dir).unwrap();
        let worker = worker_dir.join("worker.sh");
        fgos_process::test_support::install_script(&worker, WORKER.as_bytes());
        let registry = side.join("confinement-backends.json");
        fs::write(
            &registry,
            r#"{"contract":"confinement-backend-registry.v1","confinementBackends":{"bwrap":{"type":"bwrap","enabled":true,"executable":"/usr/bin/bwrap"}}}"#,
        )
        .unwrap();
        let project = Project {
            manifest: dev_manifest(&side),
            root,
            home,
            state,
            registry,
        };
        project.machine_config(&serde_json::json!({ "runner": { "executors": {
            "test-sh": {
                "kind": "agent", "providerModel": "node", "allowCrossProvider": true,
                "invocations": [{ "id": "cli-default", "via": "cli", "adapter": "cli-spawn",
                    "confinement": { "backend": "bwrap" },
                    "command": worker.to_string_lossy(), "args": ["{prompt}"] }],
            },
        } } }));
        project.project_config(&serde_json::json!({ "runner": {
            "defaultExecutor": "test-sh",
            "defaults": { "tier": "standard" },
            "modelPolicies": { "node": { "standard": "node-std" } },
            "capabilities": { "docs:write": { "prefer": [{ "executor": "test-sh" }], "rigor": "standard", "tier": "standard" } },
            "patterns": { "seatBinding": { "schema": 1 } },
            "loops": { "reviewed": { "maxRounds": 1, "checkersByRigor": { "standard": ["reviewer"] } } },
        } }));
        project
    }

    fn project_config(&self, value: &Value) {
        fs::create_dir_all(self.root.join(".fgos")).unwrap();
        fs::write(
            self.root.join(".fgos/config.yaml"),
            format!(
                "{CONFIG_HEADER}{}\n",
                serde_json::to_string_pretty(value).unwrap()
            ),
        )
        .unwrap();
    }

    fn machine_config(&self, value: &Value) {
        use std::os::unix::fs::PermissionsExt;
        let file = self.home.join(".fgos/config.yaml");
        fs::write(
            &file,
            format!(
                "{CONFIG_HEADER}{}\n",
                serde_json::to_string_pretty(value).unwrap()
            ),
        )
        .unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    }

    /// A project Workflow under `core/workflows/<id>.json`.
    fn workflow(&self, id: &str, definition: Value) {
        let dir = self.root.join("core/workflows");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{id}.json")), definition.to_string()).unwrap();
        compile(&self.root);
    }

    /// The host in the project, as the program of `command` (the host itself unless a wrapper is given).
    fn prepare(&self, command: &mut Command) {
        command
            .current_dir(&self.root)
            .env("HOME", &self.home)
            .env("FGOS_STATE_ROOT", &self.state)
            .env("XDG_STATE_HOME", &self.state)
            .env("FGOS_ACTIVE_RELEASE_PATH", repo_root())
            .env("FGOS_ACTIVE_MANIFEST_PATH", &self.manifest)
            .env("FGOS_CONFINEMENT_BACKEND_REGISTRY_PATH", &self.registry)
            .env("FGOS_SESSION_ID", "workflow-verbs-test")
            .stdin(Stdio::null());
        for key in [
            "FGOS_CASE_ID",
            "FGOS_CASE_RESERVATION",
            "FGOS_HEAD_ROLE",
            "FGOS_CONFINED",
            "FGOS_DISPATCH_DEPTH",
            "FGOS_HEAD_REQUEST_SOCKET",
            "FGOS_PARENT_WRITER_ID",
            "FGOS_STATE_HOME",
            "CLAUDE_CONFIG_DIR",
            "CLAUDE_PROJECT_DIR",
            "HERDR_ENV",
            "HERDR_SOCKET_PATH",
            "HERDR_SESSION",
            "HERDR_PANE_ID",
            "HERDR_TAB_ID",
            "HERDR_WORKSPACE_ID",
        ] {
            command.env_remove(key);
        }
    }

    fn fgos_env(&self, args: &[&str], env: &[(&str, &str)]) -> Answer {
        let mut command = Command::new(fgos_bin());
        self.prepare(&mut command);
        command.args(args);
        for (key, value) in env {
            command.env(key, value);
        }
        Answer::of(command.output().expect("fgos runs"))
    }

    fn fgos(&self, args: &[&str]) -> Answer {
        self.fgos_env(args, &[])
    }

    /// `fgos <args>` from a shell that exits at once, so no agent CLI is among the call's ancestors: the owner.
    fn as_owner(&self, args: &[&str]) -> Answer {
        let dir = fresh_dir("fgos_wf_owner");
        let (out, err, rc) = (dir.join("out"), dir.join("err"), dir.join("rc"));
        let mut shell = Command::new("sh");
        self.prepare(&mut shell);
        shell
            .arg("-c")
            .arg(r#"( sleep 0.5; "$@" > "$OUT" 2> "$ERR"; echo $? > "$RC.tmp"; mv "$RC.tmp" "$RC" ) < /dev/null > /dev/null 2>&1 &"#)
            .arg("sh")
            .arg(fgos_bin())
            .args(args)
            .env("OUT", &out)
            .env("ERR", &err)
            .env("RC", &rc)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        assert!(shell.status().unwrap().success());
        wait_until("the owner's call", Duration::from_secs(60), || rc.exists());
        let answer = Answer {
            code: fs::read_to_string(&rc).unwrap().trim().parse().unwrap(),
            stdout: fs::read_to_string(&out).unwrap(),
            stderr: fs::read_to_string(&err).unwrap(),
        };
        let _ = fs::remove_dir_all(&dir);
        answer
    }

    /// `fgos <args>` as the child of a process the kernel names `claude`.
    fn under_agent(&self, args: &[&str]) -> Answer {
        let dir = fresh_dir("fgos_wf_agent");
        let agent = dir.join("claude");
        fgos_process::test_support::install_executable(
            &fs::canonicalize("/bin/sh").unwrap(),
            &agent,
        );
        let mut shell = Command::new(&agent);
        self.prepare(&mut shell);
        shell
            .arg("-c")
            .arg(r#""$@""#)
            .arg("claude")
            .arg(fgos_bin())
            .args(args);
        let answer = Answer::of(shell.output().unwrap());
        let _ = fs::remove_dir_all(&dir);
        answer
    }

    fn runs_dir(&self) -> PathBuf {
        self.root.join(".fgos/workflow-runs")
    }

    /// The ids of the runs recorded so far.
    fn runs(&self) -> Vec<String> {
        fs::read_dir(self.runs_dir())
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.starts_with("wf-run-"))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn events(&self, id: &str) -> Vec<Value> {
        fs::read_to_string(self.runs_dir().join(id).join("events.jsonl"))
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    fn event_types(&self, id: &str) -> Vec<String> {
        self.events(id)
            .iter()
            .map(|e| e["type"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    fn status(&self, id: &str) -> Value {
        self.fgos(&["workflow", "status", id]).data()
    }

    /// Append `events` (`(type, payload)`) to the case's ledger, each the next `seq`, as fixture data.
    fn append(&self, id: &str, events: &[(&str, Value)]) {
        use std::io::Write;
        let mut seq = self.events(id).len();
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(self.runs_dir().join(id).join("events.jsonl"))
            .unwrap();
        for (kind, payload) in events {
            seq += 1;
            let line = serde_json::json!({ "seq": seq, "ts": "2026-12-15T00:00:00.000Z", "type": kind, "payload": payload });
            writeln!(file, "{line}").unwrap();
        }
    }

    /// Waits until the case's ledger holds an event of `kind`.
    fn wait_for_event(&self, id: &str, kind: &str) {
        wait_until(
            &format!("{kind} on the ledger of {id}"),
            Duration::from_secs(60),
            || self.event_types(id).iter().any(|t| t == kind),
        );
    }

    /// The brief the producer of a Unit run was launched with.
    fn producer_brief(&self, unit_run_id: &str) -> String {
        self.seat_brief(unit_run_id, "producer")
    }

    /// The brief the seat `role` of a Unit run was launched with.
    fn seat_brief(&self, unit_run_id: &str, role: &str) -> String {
        let envelope = json_file(
            &self
                .root
                .join(".fgos/assignments")
                .join(unit_run_id)
                .join(role)
                .join("1/runs/01/envelope.json"),
        );
        envelope["launch"]["args"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .find(|a| a.contains("Write structured JSON to"))
            .expect("the launch carries the brief")
            .to_string()
    }
}

struct Answer {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Answer {
    fn of(output: Output) -> Self {
        Answer {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// The `data` of a call that succeeded.
    fn data(&self) -> Value {
        assert_eq!(
            self.code, 0,
            "stdout:\n{}\nstderr:\n{}",
            self.stdout, self.stderr
        );
        let envelope: Value = serde_json::from_str(self.stdout.trim())
            .unwrap_or_else(|e| panic!("{e}: {}", self.stdout));
        envelope["data"].clone()
    }

    /// The refusal text of a call that failed, whatever its exit.
    fn failed(&self) -> &str {
        assert_ne!(
            self.code, 0,
            "stdout:\n{}\nstderr:\n{}",
            self.stdout, self.stderr
        );
        &self.stderr
    }

    /// The refusal text of a call that was refused with exit `code`.
    fn refused(&self, code: i32) -> &str {
        assert_eq!(
            self.code, code,
            "stdout:\n{}\nstderr:\n{}",
            self.stdout, self.stderr
        );
        &self.stderr
    }
}

fn wait_until(what: &str, limit: Duration, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + limit;
    while !done() {
        assert!(
            Instant::now() < until,
            "{what} did not happen within {limit:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn trivial() -> Value {
    serde_json::json!({ "id": "trivial", "steps": [{ "id": "only" }] })
}

/// A Workflow that parks at a consent gate and completes once it is answered: no unit, no worker.
fn gated() -> Value {
    serde_json::json!({ "id": "gated", "steps": [
        { "id": "step-gate", "gate": { "kind": "human", "question": "Ready to proceed?" } },
        { "id": "step-after", "dependsOn": ["step-gate"] },
    ] })
}

/// One read-only solo unit.
fn one_unit(id: &str) -> Value {
    serde_json::json!({ "id": id, "steps": [{ "id": "s", "units": [{ "id": "u", "template": {
        "capability": "docs:write", "pattern": "solo", "objective": "Read the readme", "writes": [] } }] }] })
}

fn run_id_of(data: &Value) -> String {
    data["workflowRunId"]
        .as_str()
        .expect("a workflowRunId")
        .to_string()
}

/// A generic panel of three members and a synthesizer behind a human gate, so a start with `--seats` parks before
/// any seat runs.
fn seat_base() -> Value {
    let seats: Vec<Value> = (1..=3)
        .map(|i| serde_json::json!({ "seat": format!("member-{i}"), "role": "producer" }))
        .chain(std::iter::once(
            serde_json::json!({ "seat": "synthesizer", "role": "synthesizer" }),
        ))
        .collect();
    serde_json::json!({ "id": "seat-base", "steps": [
        { "id": "go", "gate": { "kind": "human", "question": "Run the panel?" } },
        { "id": "opinions", "dependsOn": ["go"], "units": [{ "id": "panel", "template": {
            "capability": "docs:write", "pattern": "panel", "seats": seats,
            "objective": "Weigh the question", "writes": [] } }] },
    ] })
}

fn persona(name: &str, voice: &str) -> String {
    format!(
        "name: {name}\nversion: 0.1.0\ndescription: Weighs the cash impact of {{objective}} before anything else\nrole: Panelist\npersona:\n  voice: {voice}\n  style: Numbers first\n  archetype: A cautious controller\ndecision_boundary:\n  can_decide:\n    - Whether the cash impact is acceptable\n  must_escalate:\n    - Anything needing board approval\n"
    )
}

/// The project's runner section the fixture starts with.
fn project_runner() -> Value {
    serde_json::json!({ "runner": {
        "defaultExecutor": "test-sh",
        "defaults": { "tier": "standard" },
        "modelPolicies": { "node": { "standard": "node-std" } },
        "capabilities": { "docs:write": { "prefer": [{ "executor": "test-sh" }], "rigor": "standard", "tier": "standard" } },
        "patterns": { "seatBinding": { "schema": 1 } },
        "loops": { "reviewed": { "maxRounds": 1, "checkersByRigor": { "standard": ["reviewer"] } } },
    } })
}

/// Every path under `dir`, sorted.
fn listing(dir: &Path) -> Vec<String> {
    let mut all = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).unwrap().flatten() {
            all.push(entry.path().to_string_lossy().into_owned());
            if entry.file_type().unwrap().is_dir() {
                stack.push(entry.path());
            }
        }
    }
    all.sort();
    all
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

// ---- refusals before any run exists ---------------------------------------------------------------------------

// From units-runner.test.mjs "invalid --timeout or --account" and "effort level outside the canonical ones", through
// the CLI door: each value is refused by name and no run is recorded.
#[test]
fn compile_puts_an_edit_in_force_and_refuses_a_loosening_that_names_no_approved_question() {
    let p = Project::new("wf_compile");
    let file = |text: &str| {
        let dir = p.root.join("core/workflows");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("kept.yaml"), text).unwrap();
    };
    file("id: kept\nmilestones:\n  - id: done\nsteps:\n  - id: s\nmust:\n  - { id: row, guard: milestone-reached, subject: done, reason: r }\n");
    let root = p.root.to_str().unwrap();
    let compile = |more: &[&str]| {
        let mut args = vec!["workflow", "compile", "--dir", root];
        args.extend(more);
        p.fgos(&args)
    };
    assert!(compile(&[]).stdout.contains("wrote core/compiled.json"));
    file("id: kept\nmilestones:\n  - id: done\nsteps:\n  - id: s\n");
    let said = compile(&["--check"]).refused(4).to_owned();
    assert!(
        said.contains("core/compiled.json is behind its source"),
        "{said}"
    );
    let said = compile(&[]).refused(4).to_owned();
    assert!(said.contains("must row \"row\" is removed"), "{said}");
    let said = compile(&["--loosened-by", "q-none"]).refused(4).to_owned();
    assert!(said.contains("q-none"), "{said}");
}

// What a deletion asks is `fgos-workflow`'s proof; only the host knows whether the root is a source checkout.
#[test]
fn compile_asks_about_a_deleted_shipped_workflow_only_where_the_root_is_a_source_checkout() {
    let p = Project::new("wf_compile_source");
    let write = |rel: &str, text: &str| {
        let file = p.root.join(rel);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    let shape = "domains/coding/workflows/shape.yaml";
    write(shape, &fs::read_to_string(repo_root().join(shape)).unwrap());
    write("scripts/fgos-shell-integration.sh", "");
    let root = p.root.to_str().unwrap();
    let compile = || p.fgos(&["workflow", "compile", "--dir", root]);
    assert!(compile()
        .stdout
        .contains("wrote domains/coding/compiled.json"));
    fs::remove_file(p.root.join(shape)).unwrap();

    let said = compile().refused(4).to_owned();
    assert!(
        said.contains("persona \"shaper\" no longer needs the owner"),
        "{said}"
    );
    fs::remove_file(p.root.join("scripts/fgos-shell-integration.sh")).unwrap();
    assert!(compile().stdout.contains("removed coding/shape"));
}

#[test]
fn show_answers_the_one_workflow_in_force_warns_on_an_uncompiled_edit_and_names_the_known_ids() {
    let p = Project::new("wf_show");
    p.workflow(
        "kept",
        serde_json::json!({ "id": "kept", "title": "In force", "steps": [{ "id": "s" }] }),
    );
    let said = p.fgos(&["workflow", "show", "kept"]).stdout;
    assert!(
        said.starts_with("kept — In force\nproject definition: "),
        "{said}"
    );
    assert!(!said.contains("WARNING"), "{said}");
    fs::write(
        p.root.join("core/workflows/kept.json"),
        r#"{ "id": "kept", "title": "Edited", "steps": [{ "id": "s" }] }"#,
    )
    .unwrap();
    let said = p.fgos(&["workflow", "show", "kept"]).stdout;
    assert!(said.starts_with("kept — In force\n"), "{said}");
    assert!(
        said.contains("WARNING: core/workflows/kept.json was edited and not compiled"),
        "{said}"
    );
    // A linked worktree with its own compiled edit still reads the main checkout's form.
    let linked = p.root.with_extension("linked");
    git_in(
        &p.root,
        &["worktree", "add", "-q", linked.to_str().unwrap()],
    );
    fs::create_dir_all(linked.join(".fgos")).unwrap();
    fs::create_dir_all(linked.join("core/workflows")).unwrap();
    fs::write(
        linked.join("core/workflows/kept.json"),
        r#"{ "id": "kept", "title": "Only here", "steps": [{ "id": "s" }] }"#,
    )
    .unwrap();
    compile(&linked);
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgos"));
    p.prepare(&mut command);
    let out = command
        .current_dir(&linked)
        .args(["workflow", "show", "kept"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.starts_with("kept — In force\n"),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let said = p.fgos(&["workflow", "show", "nope"]).refused(4).to_owned();
    assert!(
        said.contains("Known workflows: [") && said.contains("kept"),
        "{said}"
    );
}

/// Puts the workflow files a test wrote under `root` in force.
fn compile(root: &Path) {
    fgos_workflow::definition::compile::compile_fixture(root).expect("the fixture compiles");
}

#[test]
fn start_refuses_a_bad_timeout_effort_or_account_before_any_run_exists() {
    let p = Project::new("wf_bad_options");
    p.workflow("bad-params", one_unit("bad-params"));
    let start = |extra: &[&str]| {
        let mut args = vec!["workflow", "start", "bad-params", "--foreground"];
        args.extend_from_slice(extra);
        p.fgos(&args)
    };
    for (extra, expected) in [
        (&["--timeout", "10h"][..], "at most 4h"),
        (&["--timeout"], "--timeout requires a duration, e.g. 90m or 5400s"),
        (&["--effort", "turbo"], "reasoningEffort \"turbo\""),
        (&["--effort"], "--effort requires a level (low, medium, high, max)"),
        (&["--account", ""], "--account requires pool/account"),
        (&["--account", "  "], "--account requires a non-empty account id"),
        (&["--account", "unknown-acct"], "written pool/account"),
        (
            &["--account", "node/unknown-acct"],
            "account \"node/unknown-acct\" is not configured: pool \"node\" has no account \"unknown-acct\"",
        ),
    ] {
        let refused = start(extra);
        assert!(refused.refused(4).contains(expected), "{extra:?}: {}", refused.stderr);
    }
    assert!(p.runs().is_empty(), "a refused start records no run");
}

// From units-runner.test.mjs "a units file refuses a unit id that cannot name a branch" and the refusing half of
// "--plan/--phase reaches every Unit": a plan that is no plan directory, a bare --phase, a unit's own missing plan.
#[test]
fn start_refuses_a_unit_id_no_branch_can_carry_and_a_plan_that_is_no_plan_directory() {
    let p = Project::new("wf_units_refused");
    let units = |name: &str, list: Value| {
        let file = p.root.join(".fgos").join(name);
        fs::write(&file, serde_json::json!({ "units": list }).to_string()).unwrap();
        file.to_string_lossy().into_owned()
    };
    let start = |file: &str, extra: &[&str]| {
        let mut args = vec!["workflow", "start", "--units", file, "--foreground"];
        args.extend_from_slice(extra);
        p.fgos(&args)
    };
    for id in ["fix login", "fix."] {
        let file = units(
            "bad-id.json",
            serde_json::json!([{ "id": id, "objective": "x", "capability": "docs:write" }]),
        );
        let refused = start(&file, &[]);
        assert!(
            refused.refused(4).contains(&format!("unit id \"{id}\"")),
            "{}",
            refused.stderr
        );
    }
    fs::create_dir_all(p.root.join("plans/261118-0900-run-plan")).unwrap();
    let plain = units(
        "plain.json",
        serde_json::json!([{ "id": "u", "objective": "x", "capability": "docs:write" }]),
    );
    let missing = start(&plain, &["--plan", "plans/261118-0902-missing"]);
    assert!(
        missing
            .refused(4)
            .contains("plan \"plans/261118-0902-missing\" is not an existing plan directory"),
        "{}",
        missing.stderr
    );
    let bare_phase = start(&plain, &["--phase", "3"]);
    assert!(
        bare_phase.refused(4).contains("--phase needs --plan"),
        "{}",
        bare_phase.stderr
    );
    let own_gone = units(
        "own-gone.json",
        serde_json::json!([{ "id": "u", "objective": "x", "capability": "docs:write",
            "plan": { "dir": "plans/261118-0903-gone" } }]),
    );
    let gone = start(&own_gone, &["--plan", "plans/261118-0900-run-plan"]);
    assert!(
        gone.refused(4)
            .contains("plan \"plans/261118-0903-gone\" is not an existing plan directory"),
        "{}",
        gone.stderr
    );
    assert!(p.runs().is_empty(), "a refused start records no run");
}

// From workflow-runner-flow.test.mjs "cross-repo workflows reject plain context paths before recording a run": a
// plain path cannot name a file across two repositories (a run's or a unit's ref, by cwd or by --worktree), while a
// linked worktree of the same repository is no other repository.
#[test]
fn start_refuses_plain_context_paths_across_repositories_but_not_from_a_linked_worktree() {
    let state = Project::new("wf_cross_state");
    let worker = Project::new("wf_cross_worker");
    let template = serde_json::json!({ "capability": "docs:write", "objective": "Read" });
    state.workflow(
        "cross-context",
        serde_json::json!({ "id": "cross-context", "steps": [{ "id": "read", "units": [{ "id": "reader", "template": template }] }] }),
    );
    let mut own = template.clone();
    own["contextRefs"] = serde_json::json!(["README.md"]);
    state.workflow(
        "cross-own",
        serde_json::json!({ "id": "cross-own", "steps": [{ "id": "read", "units": [{ "id": "reader", "template": own }] }] }),
    );
    let dir = state.root.to_string_lossy().into_owned();
    let elsewhere = worker.root.to_string_lossy().into_owned();
    let from = |cwd: &Path, args: &[&str]| {
        let mut command = Command::new(fgos_bin());
        state.prepare(&mut command);
        command.current_dir(cwd).args(args);
        Answer::of(command.output().unwrap())
    };
    let across = "Workflow contextRefs cannot use plain paths across repositories; use unit-run:<id>/<role> or gate-answer:<workflowRunId>/<stepId>";
    for (cwd, args) in [
        (
            &worker.root,
            vec![
                "workflow",
                "start",
                "cross-context",
                "--context-ref",
                "README.md",
                "--dir",
                &dir,
                "--foreground",
            ],
        ),
        (
            &worker.root,
            vec![
                "workflow",
                "start",
                "cross-own",
                "--dir",
                &dir,
                "--foreground",
            ],
        ),
        (
            &state.root,
            vec![
                "workflow",
                "start",
                "cross-context",
                "--context-ref",
                "README.md",
                "--worktree",
                &elsewhere,
                "--foreground",
            ],
        ),
    ] {
        let refused = from(cwd, &args);
        assert!(
            refused.refused(4).contains(across),
            "{args:?}: {}",
            refused.stderr
        );
    }
    assert!(
        state.runs().is_empty(),
        "ambiguous context fails before any run is recorded"
    );

    let linked = state.root.with_file_name(format!(
        "{}-linked",
        state.root.file_name().unwrap().to_string_lossy()
    ));
    git_in(
        &state.root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "context-linked",
            linked.to_str().unwrap(),
        ],
    );
    state.workflow("gated", gated());
    let same = from(
        &linked,
        &[
            "workflow",
            "start",
            "gated",
            "--context-ref",
            "README.md",
            "--dir",
            &dir,
            "--foreground",
        ],
    )
    .data();
    assert_eq!(
        same["status"], "parked",
        "a linked worktree is not another repository: {same}"
    );
}

// From e2e-consumer-noncoding.test.mjs "outside a repository a gated Workflow is refused at start, naming git init":
// a human gate's approval lives in the repository's store, so the start refuses and writes nothing.
#[test]
fn outside_a_repository_a_gated_workflow_is_refused_naming_git_init_and_writes_nothing() {
    let p = Project::new("wf_no_repo");
    fs::remove_dir_all(p.root.join(".git")).unwrap();
    p.workflow("gated", gated());
    let before = listing(&p.root);
    let refused = p.fgos(&["workflow", "start", "gated", "--foreground"]);
    let text = refused.refused(4);
    assert!(
        text.contains("has a human gate")
            && text.contains("git init")
            && text.contains("[store-no-repository]"),
        "{text}"
    );
    assert_eq!(
        listing(&p.root),
        before,
        "the refusal creates no run and no file"
    );
}

// From workflow-runner-seats.test.mjs 275 / 292: a `--seats` persona not found, or repeated, refuses the start by name
// (the not-found one naming the tiers searched) and leaves no run.
#[test]
fn start_with_seats_refuses_an_unknown_persona_and_a_repeated_one_before_any_run() {
    let p = Project::new("wf_seats_refused");
    p.workflow("seat-base", seat_base());
    fs::create_dir_all(p.root.join("fgos/agents")).unwrap();
    fs::write(
        p.root.join("fgos/agents/finance-controller.yaml"),
        persona("finance-controller", "Plain controller voice"),
    )
    .unwrap();
    let start = |seats: &str| {
        p.fgos(&[
            "workflow",
            "start",
            "seat-base",
            "--seats",
            seats,
            "--foreground",
        ])
    };
    let unknown = start("good lens|@nobody-here");
    let text = unknown.refused(4);
    assert!(
        text.contains("persona \"nobody-here\" not found; searched fgos/agents ("),
        "{text}"
    );
    assert!(
        text.contains("core/agents ("),
        "the refusal names the tiers searched: {text}"
    );
    let repeated = start("@finance-controller|@finance-controller");
    assert!(
        repeated.refused(4).contains("seat 2 repeats seat 1"),
        "{}",
        repeated.stderr
    );

    assert!(p.runs().is_empty(), "a refused start records no run");
    assert!(
        !p.root.join(".fgos/assignments").exists(),
        "no seat was opened"
    );
}

// From workflow-runner-seats.test.mjs 198 (its start half): a named persona's text is pinned at start, with its tier,
// source and digest, on the start event and in every later read, whatever happens to the file afterwards.
#[test]
fn start_with_seats_pins_each_named_persona_on_the_run() {
    let p = Project::new("wf_seats_pinned");
    p.workflow("seat-base", seat_base());
    fs::create_dir_all(p.root.join("fgos/agents")).unwrap();
    let text = persona("finance-controller", "Plain controller voice");
    fs::write(p.root.join("fgos/agents/finance-controller.yaml"), &text).unwrap();
    let seats = [
        "cash flow and payback",
        "@finance-controller",
        "@council-assumptions",
    ];
    let state = p
        .fgos(&[
            "workflow",
            "start",
            "seat-base",
            "--seats",
            &seats.join("|"),
            "--request",
            "Which retainer?",
            "--foreground",
        ])
        .data();
    assert_eq!(state["status"], "parked", "{state}");
    let installed =
        fs::read_to_string(repo_root().join("core/agents/council-assumptions.yaml")).unwrap();
    let sha = |t: &str| format!("{:x}", Sha256::digest(t.as_bytes()));
    let expected = serde_json::json!([
        { "seat": "member-2", "name": "finance-controller", "tier": "workspace", "source": "fgos/agents/finance-controller.yaml",
          "identity": "workspace:fgos/agents/finance-controller", "digest": sha(&text), "text": text },
        { "seat": "member-3", "name": "council-assumptions", "tier": "core", "source": "core/agents/council-assumptions.yaml",
          "identity": "core:core/agents/council-assumptions", "digest": sha(&installed), "text": installed },
    ]);
    assert_eq!(state["seats"]["seats"], serde_json::json!(seats));
    assert_eq!(state["seats"]["personas"], expected);
    assert_eq!(
        state["seatsEcho"]["personas"][0]["name"],
        "finance-controller"
    );
    let id = run_id_of(&state);
    assert_eq!(p.events(&id)[0]["payload"]["seats"]["personas"], expected);
    // The file changes after the start: every later read keeps the pinned text.
    fs::write(
        p.root.join("fgos/agents/finance-controller.yaml"),
        persona("finance-controller", "EDITED"),
    )
    .unwrap();
    assert_eq!(p.status(&id)["seats"]["personas"], expected);
    // From workflow-runner-seats.test.mjs 49: a resume refuses other seats and accepts the ones the run started with.
    let other = p.fgos(&[
        "workflow",
        "resume",
        &id,
        "--seats",
        "other one|other two",
        "--foreground",
    ]);
    assert!(
        other
            .refused(4)
            .contains("resume refuses different --seats"),
        "{}",
        other.stderr
    );
    let same = p
        .fgos(&[
            "workflow",
            "resume",
            &id,
            "--seats",
            &seats.join("|"),
            "--foreground",
        ])
        .data();
    assert_eq!(same["status"], "parked", "{same}");
    assert_eq!(same["seats"]["personas"], expected);
}

// From workflow-runner-seats.test.mjs 110 and 121: `--seats` is dry-bound before anything is written; a pool that cannot
// serve a seat refuses the start, and seats that share a provider family are only noted.
#[test]
fn start_with_seats_refuses_an_unservable_pool_and_notes_shared_families() {
    let p = Project::new("wf_seats_preflight");
    p.workflow("seat-base", seat_base());
    let shared = p
        .fgos(&[
            "workflow",
            "start",
            "seat-base",
            "--seats",
            "one lens|two lens",
            "--foreground",
        ])
        .data();
    let warnings = shared["seatsPreflight"]["warnings"]
        .as_array()
        .expect("preflight warnings");
    assert!(
        !warnings.is_empty()
            && warnings.iter().all(|w| w
                .as_str()
                .unwrap()
                .contains("shares a provider family with")),
        "{warnings:?}"
    );
    let runs = p.runs().len();
    // The only executor of the pool has no model at the tier the capability asks for, so no seat can be served.
    let mut config = project_runner();
    config["runner"]["capabilities"]["docs:write"] =
        serde_json::json!({ "prefer": [{ "executor": "test-sh" }], "tier": "frontier" });
    p.project_config(&config);
    let unservable = p.fgos(&[
        "workflow",
        "start",
        "seat-base",
        "--seats",
        "one lens|two lens",
        "--foreground",
    ]);
    assert!(
        unservable
            .refused(4)
            .contains("--seats cannot be served by the current pools, no run was created"),
        "{}",
        unservable.stderr
    );
    assert_eq!(p.runs().len(), runs, "a refused start records no run");
}

// ---- conductor cases, close and gate ----------------------------------------------------------------------------

/// A guide with a diagnostic milestone, two delivery milestones, a consent milestone and both kinds of decision point.
fn conductor() -> Value {
    serde_json::json!({
        "id": "case-fixture", "kind": "guide", "purpose": "exercise the case model",
        "milestones": [
            { "id": "request-received" }, { "id": "plan-ready" },
            { "id": "findings-report", "subject": "what a scout found" },
            { "id": "child-built", "subject": "the tested paths of a child" },
            { "id": "integrated", "subject": "the integrated tree" },
            { "id": "approved", "subject": "the integrated tree as approved" },
        ],
        "activities": [
            { "id": "plan", "entry": ["request-received"], "produces": ["plan-ready"], "effects": "none" },
            { "id": "scout", "entry": ["request-received"], "produces": ["findings-report"], "effects": "none" },
            { "id": "explore", "entry": ["request-received"], "produces": [], "effects": "none" },
            { "id": "build-a", "entry": ["plan-ready"], "produces": ["child-built"], "effects": "writes" },
            { "id": "build-b", "entry": ["plan-ready"], "produces": ["child-built"], "effects": "writes" },
            { "id": "late-rogue", "entry": ["plan-ready"], "produces": [], "effects": "none" },
            { "id": "rogue-write", "entry": ["request-received"], "produces": [], "effects": "writes" },
            { "id": "integrate", "entry": ["child-built"], "produces": ["integrated"], "effects": "writes" },
            { "id": "approve-gate", "entry": ["integrated"], "produces": ["approved"], "effects": "none" },
            { "id": "publish", "entry": ["approved"], "produces": [], "effects": "writes" },
        ],
        "decisions": [
            { "at": "request-received", "should": ["plan"], "reason": "plan before building", "mayInstead": ["scout"] },
            { "at": "plan-ready", "should": ["build-a", "build-b"], "reason": "children build in parallel", "listedRoutesOnly": true },
        ],
        "must": [
            { "id": "child-receipt", "guard": "verify-receipt", "subject": "child-built", "reason": "a worker claim of passing tests is not a receipt" },
            { "id": "integration-receipt", "guard": "verify-receipt", "subject": "integrated", "reason": "tests on a child prove nothing about the integrated tree" },
            { "id": "consent-before-publish", "guard": "human-consent", "subject": "approved", "reason": "approving tree A is not approving tree B" },
            { "id": "no-overlap", "guard": "write-scope-isolation", "reason": "two writers never share a path" },
        ],
        "frameDefaults": { "dispatches": 8, "mutatingDispatches": 4, "fallbackPerSeat": 2, "deviationsBeforeAsk": 2, "rigorFloor": "standard" },
        "closure": ["integrated"],
        "steps": [{ "id": "lifecycle" }],
    })
}

// From case-verbs.test.mjs "a guide with its own activities opens a conductor case" and "a quiet conductor case closes
// and lets go of its worktree": the case opens with no process, its frame narrowed, and binds its worktree; a second
// case cannot bind the same worktree and is closed saying so; closing the quiet case unbinds the worktree.
#[test]
fn a_conductor_case_opens_with_no_process_binds_its_worktree_and_unbinds_it_on_close() {
    let p = Project::new("wf_conductor");
    p.workflow("case-fixture", conductor());
    // No --foreground: a conductor case is opened and answered with no detached process either.
    let state = p
        .fgos(&[
            "workflow",
            "start",
            "case-fixture",
            "--frame",
            "dispatches=4,rigorFloor=high",
        ])
        .data();
    let id = state["caseId"].as_str().unwrap().to_string();
    assert_eq!(state["workflowRunId"], id.as_str());
    assert!(state.get("detached").is_none(), "{state}");
    let case = &state["case"];
    assert_eq!(case["kind"], "conductor");
    assert_eq!(
        [
            &case["frame"]["dispatches"],
            &case["frame"]["mutatingDispatches"],
            &case["frame"]["rigorFloor"]
        ],
        [
            &serde_json::json!(4),
            &serde_json::json!(4),
            &serde_json::json!("high")
        ]
    );
    assert_eq!(case["milestones"]["request-received"]["state"], "achieved");
    let mut eligible: Vec<&str> = case["eligible"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    eligible.sort_unstable();
    assert_eq!(eligible, ["explore", "plan", "rogue-write", "scout"]);
    assert_eq!(
        p.event_types(&id),
        ["workflow.start", "case.opened", "binding"]
    );
    assert!(
        !p.runs_dir().join(&id).join("advance.log").exists(),
        "nothing was started to drive it"
    );

    let second = p.fgos(&["workflow", "start", "case-fixture", "--foreground"]);
    let text = second.failed();
    assert!(
        text.contains("worktree-already-bound") && text.contains("held by case"),
        "{text}"
    );
    let other: Vec<String> = p.runs().into_iter().filter(|r| *r != id).collect();
    assert_eq!(other.len(), 1, "{other:?}");
    assert_eq!(p.event_types(&other[0]).last().unwrap(), "case.closed");

    let closed = p.fgos(&["workflow", "close", &id]).data();
    assert_eq!(closed["closed"], true);
    assert_eq!(closed["unbound"].as_array().unwrap().len(), 1, "{closed}");
    let again = p
        .fgos(&["workflow", "start", "case-fixture", "--foreground"])
        .data();
    assert_eq!(
        again["case"]["kind"], "conductor",
        "the worktree is free again: {again}"
    );
}

// The retrospective is open to a request, not to a done plan: the real `coding/retro` definition (read from the
// compiled file of the coding domain) reaches `compound-learn` at intake, with the one milestone every case starts with.
#[test]
fn a_case_opened_with_a_request_accepts_the_retrospectives_compound_learn() {
    let compiled: Value = serde_json::from_str(
        &fs::read_to_string(repo_root().join("domains/coding/compiled.json")).unwrap(),
    )
    .unwrap();
    let mut retro = compiled["workflows"]["retro"].clone();
    assert_eq!(
        retro["activities"][0]["entry"],
        serde_json::json!(["request-received"]),
        "{retro}"
    );
    retro["id"] = serde_json::json!("retro-fixture");
    let p = Project::new("wf_retro_request");
    p.workflow("retro-fixture", retro);
    let state = p.fgos(&["workflow", "start", "retro-fixture"]).data();
    let case = &state["case"];
    assert_eq!(case["milestones"]["request-received"]["state"], "achieved");
    assert_eq!(
        case["eligible"],
        serde_json::json!(["compound-learn"]),
        "{case}"
    );
}

// The wiring of a plan-scoped check: `start --plan` records the plan and the main commit on `case.opened`, and a later
// start of the same plan takes the passed check over with no `--inherit`, until main changes a file the plan names.
#[test]
fn start_with_a_plan_takes_over_the_plan_check_an_earlier_case_passed() {
    let p = Project::new("wf_plan_check");
    p.workflow(
        "plan-fixture",
        serde_json::json!({
            "id": "plan-fixture", "kind": "guide", "purpose": "one check per plan",
            "milestones": [{ "id": "request-received" }, { "id": "plan-validated" }],
            "activities": [{ "id": "check-plan", "scope": "plan", "entry": ["request-received"], "produces": ["plan-validated"], "effects": "none" }],
            "decisions": [], "must": [], "closure": ["plan-validated"],
            "steps": [{ "id": "lifecycle" }],
        }),
    );
    let plan = p.root.join("plans/261226-1900-p");
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        "---\nstatus: ready\n---\n# p\n\nChange `README.md`.\n",
    )
    .unwrap();
    git_in(&p.root, &["add", "plans"]);
    git_in(&p.root, &["commit", "-q", "-m", "plan"]);
    let start = || {
        p.fgos(&[
            "workflow",
            "start",
            "plan-fixture",
            "--plan",
            "plans/261226-1900-p",
        ])
        .data()
    };
    let first = start();
    let id = first["caseId"].as_str().unwrap().to_string();
    assert_eq!(
        first["case"]["milestones"]["plan-validated"]["state"],
        "unreached"
    );
    // The check passes: its settle, as the case port writes it.
    fgos_workflow::digests::install_authored_content(
        fgos_work_item::render::artifact::authored_content,
    );
    let digest = fgos_workflow::digests::plan_content_digest(&p.root, "261226-1900-p").unwrap();
    let ledger = p.runs_dir().join(&id).join("events.jsonl");
    let mut text = fs::read_to_string(&ledger).unwrap();
    let next = text.lines().count() as u64 + 1;
    for (i, (kind, payload)) in [
        ("reservation", serde_json::json!({ "reservationId": "r1", "activity": "check-plan", "writes": [], "counters": { "dispatches": 1, "mutatingDispatches": 0 } })),
        ("settle", serde_json::json!({ "reservationId": "r1", "activity": "check-plan", "outcome": "pass", "receipts": [], "seatLaunchesUsed": 1, "blind": false,
            "achieved": [{ "milestone": "plan-validated", "subjectDigest": digest, "subjectPlan": "261226-1900-p" }] })),
    ]
    .into_iter()
    .enumerate()
    {
        let line = serde_json::json!({ "seq": next + i as u64, "ts": "2026-12-26T00:00:00.000Z", "type": kind, "payload": payload });
        text.push_str(&format!("{line}\n"));
    }
    fs::write(&ledger, text).unwrap();

    let second = start();
    let milestone = &second["case"]["milestones"]["plan-validated"];
    assert_eq!(milestone["state"], "achieved", "{second}");
    assert_eq!(milestone["inherited"]["fromCase"], id.as_str(), "{second}");

    fs::write(p.root.join("README.md"), "# moved\n").unwrap();
    git_in(&p.root, &["commit", "-q", "-am", "main moves a named file"]);
    let third = start();
    assert_eq!(
        third["case"]["milestones"]["plan-validated"]["state"], "unreached",
        "{third}"
    );
}

// From case-verbs.test.mjs "close: refused while a consent gate is parked".
#[test]
fn close_is_refused_while_a_consent_gate_is_parked() {
    let p = Project::new("wf_close_parked");
    p.workflow("gated", gated());
    let id = run_id_of(
        &p.fgos(&["workflow", "start", "gated", "--foreground"])
            .data(),
    );
    let refused = p.fgos(&["workflow", "close", &id]);
    let text = refused.failed();
    assert!(
        text.contains("[close-refused]") && text.contains("consent-gate-parked:step-gate"),
        "{text}"
    );
    assert_eq!(p.status(&id)["case"]["open"], true);
}

/// The digest of a tree subject none of whose paths holds a file: `sha256:` over the JSON of `[[path, null], ...]`.
fn empty_tree_digest(path: &str) -> String {
    format!(
        "sha256:{:x}",
        Sha256::digest(format!("[[\"{path}\",null]]").as_bytes())
    )
}

/// An open conductor case that planned and built a child with a verify receipt: the gate is what it may run next.
fn built_case(p: &Project) -> String {
    p.workflow("case-fixture", conductor());
    let state = p
        .fgos(&[
            "workflow",
            "start",
            "case-fixture",
            "--request",
            "Ship the change",
            "--frame",
            "dispatches=6,rigorFloor=standard",
        ])
        .data();
    let id = state["caseId"].as_str().unwrap().to_string();
    let built = empty_tree_digest("src/a");
    let settle = |reservation: &str,
                  milestone: &str,
                  digest: &str,
                  receipts: Value,
                  activity: &str| {
        serde_json::json!({ "reservationId": reservation, "outcome": "pass", "receipts": receipts,
            "achieved": [{ "milestone": milestone, "subjectDigest": digest }], "seatLaunchesUsed": 1,
            "activity": activity, "blind": false })
    };
    p.append(&id, &[
        ("reservation", serde_json::json!({ "reservationId": "r-plan", "activity": "plan", "writes": [], "counters": { "dispatches": 1, "mutatingDispatches": 0 } })),
        ("settle", settle("r-plan", "plan-ready", "sha256:plan", serde_json::json!([]), "plan")),
        ("reservation", serde_json::json!({ "reservationId": "r-build", "activity": "build-a", "writes": ["src/a"], "counters": { "dispatches": 1, "mutatingDispatches": 1 } })),
        ("settle", settle("r-build", "child-built", &built, serde_json::json!([{ "kind": "verify", "evaluator": "harness-verify",
            "passed": true, "milestone": "child-built", "subjectDigest": built, "paths": ["src/a"] }]), "build-a")),
    ]);
    id
}

/// Declare the gate command on the fixture's integrate activity, in the registered (main checkout) definition.
fn declare_gate(p: &Project, command: &str) {
    let mut definition = conductor();
    let integrate = definition["activities"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|a| a["id"] == "integrate")
        .unwrap();
    integrate["verify"] = serde_json::json!(command);
    p.workflow("case-fixture", definition);
}

fn gate(p: &Project, id: &str, extra: &[&str]) -> Answer {
    let mut args = vec!["workflow", "gate", id];
    args.extend_from_slice(extra);
    p.fgos(&args)
}

// From case-verbs.test.mjs "gate: with no declared command, no tested paths or no worktree it refuses by name before
// touching the case" and "a case that has not reached the activity entry refuses the gate".
#[test]
fn gate_refuses_by_name_before_touching_the_case() {
    let p = Project::new("wf_gate_refused");
    let id = built_case(&p);
    let before = p.events(&id).len();
    let missing = gate(&p, &id, &["--worktree", ".", "--writes", "README.md"]);
    let text = missing.refused(4);
    assert!(
        text.contains("gate-command-missing") && text.contains("declares none"),
        "{text}"
    );
    declare_gate(&p, "true");
    let no_writes = gate(&p, &id, &["--worktree", "."]);
    assert!(
        no_writes.refused(4).contains("gate-writes-required"),
        "{}",
        no_writes.stderr
    );
    let absent = p.root.join("absent").to_string_lossy().into_owned();
    let no_tree = gate(&p, &id, &["--worktree", &absent, "--writes", "README.md"]);
    assert!(
        no_tree.refused(4).contains("gate-worktree-missing"),
        "{}",
        no_tree.stderr
    );
    assert_eq!(
        p.events(&id).len(),
        before,
        "a refused gate writes nothing to the ledger"
    );

    // A case that never built a child has not reached the gate's entry.
    let fresh = Project::new("wf_gate_entry");
    fresh.workflow("case-fixture", conductor());
    let state = fresh
        .fgos(&[
            "workflow",
            "start",
            "case-fixture",
            "--request",
            "Ship it",
            "--frame",
            "dispatches=6,rigorFloor=standard",
        ])
        .data();
    let case = state["caseId"].as_str().unwrap().to_string();
    declare_gate(&fresh, "true");
    let unmet = gate(&fresh, &case, &["--worktree", ".", "--writes", "README.md"]);
    assert!(
        unmet.failed().contains("entry-milestone-unmet"),
        "{}",
        unmet.stderr
    );
    assert_eq!(
        fresh.status(&case)["case"]["milestones"]["integrated"]["state"],
        "unreached"
    );
}

// From case-verbs.test.mjs "gate: the runner runs the whole-worktree command and a pass settles the integrated receipt,
// recording the command and an output digest" and "a command killed before it reaches an exit is an infrastructure
// failure".
#[test]
fn gate_records_the_command_it_ran_and_a_killed_command_is_an_execution_failure() {
    let p = Project::new("wf_gate_ran");
    let id = built_case(&p);
    declare_gate(&p, "true");
    let before = p.status(&id)["case"]["frameRemaining"]["mutatingDispatches"]
        .as_i64()
        .unwrap();
    let passed = gate(&p, &id, &["--worktree", ".", "--writes", "README.md"]).data();
    assert_eq!(passed["outcome"], "pass", "{passed}");
    let status = p.status(&id);
    assert_eq!(
        status["case"]["milestones"]["integrated"]["state"],
        "achieved"
    );
    assert_eq!(
        status["case"]["frameRemaining"]["mutatingDispatches"]
            .as_i64()
            .unwrap(),
        before - 1
    );
    let settles: Vec<Value> = p
        .events(&id)
        .into_iter()
        .filter(|e| e["type"] == "settle")
        .collect();
    let last = &settles.last().unwrap()["payload"];
    assert_eq!(last["activity"], "integrate");
    assert_eq!(last["seatLaunchesUsed"], 0);
    assert_eq!(last["gate"]["command"], "true");
    assert!(
        last["gate"]["outputDigest"]
            .as_str()
            .unwrap()
            .starts_with("sha256:"),
        "{last}"
    );
    assert!(
        last["receipts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["evaluator"] == "harness-verify"
                && r["milestone"] == "integrated"
                && r["passed"] == true),
        "{last}"
    );
    // A written file edited after the gate reads back as a stale milestone.
    fs::write(p.root.join("README.md"), "# edited after the gate\n").unwrap();
    assert_eq!(
        p.status(&id)["case"]["milestones"]["integrated"]["state"],
        "stale"
    );

    let killed_case = Project::new("wf_gate_killed");
    let id = built_case(&killed_case);
    declare_gate(&killed_case, "exec sh -c 'kill -9 $$'");
    let killed = gate(
        &killed_case,
        &id,
        &["--worktree", ".", "--writes", "README.md"],
    );
    assert_ne!(killed.code, 0);
    let data: Value = serde_json::from_str::<Value>(killed.stdout.trim()).unwrap()["data"].clone();
    assert_eq!(data["outcome"], "execution-failure", "{data}");
    assert_eq!(data["gate"]["status"], Value::Null);
    assert_eq!(data["gate"]["passed"], false);
    assert_eq!(
        killed_case.status(&id)["case"]["milestones"]["integrated"]["state"],
        "unreached"
    );
    let settles: Vec<Value> = killed_case
        .events(&id)
        .into_iter()
        .filter(|e| e["type"] == "settle")
        .collect();
    assert_eq!(
        settles.last().unwrap()["payload"]["outcome"],
        "execution-failure"
    );
}

// ---- answer and resume ------------------------------------------------------------------------------------------

// From case-verbs.test.mjs "answer refuses by name a step that is no gate of the run, and a gate that is not parked"
// and "answer refuses a caller inside a dispatched worker ... and keeps no round"; the owner, outside any worker, then
// answers.
#[test]
fn answer_refuses_an_unknown_step_an_unparked_gate_and_a_dispatched_worker_and_keeps_no_round() {
    let p = Project::new("wf_answer_refused");
    p.workflow("answer-guard", serde_json::json!({ "id": "answer-guard", "steps": [
        { "id": "first", "gate": { "kind": "human", "question": "First?" } },
        { "id": "second", "dependsOn": ["first"], "gate": { "kind": "human", "question": "Second?" } },
    ] }));
    let id = run_id_of(
        &p.fgos(&["workflow", "start", "answer-guard", "--foreground"])
            .data(),
    );
    let answer = |step: &str, env: &[(&str, &str)]| {
        p.fgos_env(
            &[
                "workflow",
                "answer",
                &id,
                "--step",
                step,
                "--answer",
                "yes",
                "--approve",
                "--foreground",
            ],
            env,
        )
    };
    let unknown = answer("nowhere", &[]);
    let text = unknown.failed();
    assert!(
        text.contains("[gate-unknown]") && text.contains("nowhere"),
        "{text}"
    );
    let unparked = answer("second", &[]);
    let text = unparked.failed();
    assert!(
        text.contains("[gate-not-parked]") && text.contains("second"),
        "{text}"
    );
    let worker = answer("first", &[("FGOS_DISPATCH_DEPTH", "1")]);
    let text = worker.failed();
    assert!(
        text.contains("nested-write-from-confined-worker") && text.contains("confined worker"),
        "{text}"
    );
    assert!(
        !p.event_types(&id).iter().any(|t| t == "gate.answer"),
        "no answer reached the ledger"
    );
    assert!(
        !p.runs_dir().join(&id).join("gate-answers").exists(),
        "no round file was made"
    );

    let answered = p
        .as_owner(&[
            "workflow",
            "answer",
            &id,
            "--step",
            "first",
            "--answer",
            "yes",
            "--approve",
            "--foreground",
        ])
        .data();
    assert_eq!(answered["status"], "parked", "{answered}");
    assert_eq!(answered["questions"][0]["stepId"], "second");
}

// From case-verbs.test.mjs "every verb names a case that does not exist case-not-found, and a malformed id
// invalid-case-id", and workflow-runner-resume.test.mjs 202 "resume refuses --timeout and --account before it reads
// the run".
#[test]
fn every_writer_refuses_a_missing_case_by_name_and_a_malformed_id_before_any_path_is_built() {
    let p = Project::new("wf_missing_case");
    let missing = "wf-run-0000-missing";
    for args in [
        vec!["workflow", "close", missing],
        vec!["workflow", "resume", missing, "--foreground"],
        vec!["workflow", "resume", missing],
        vec![
            "workflow", "answer", missing, "--step", "a", "--answer", "yes",
        ],
    ] {
        let refused = p.fgos(&args);
        let text = refused.failed();
        assert!(
            text.contains("[case-not-found]") && text.contains("not found"),
            "{args:?}: {text}"
        );
    }
    for bad in ["../escape", ".bindings", "a/b"] {
        let refused = p.fgos(&["workflow", "status", bad]);
        assert!(
            refused.failed().contains("invalid-case-id"),
            "{bad}: {}",
            refused.stderr
        );
    }
    for (flag, value, expected) in [
        ("--timeout", "2h", "--timeout cannot change a resumed workflow run: it keeps the timeout it was started with"),
        ("--account", "node/acct-cli", "--account cannot change a resumed workflow run: it keeps the account its seats were bound to"),
    ] {
        let refused = p.fgos(&["workflow", "resume", "no-such-run", flag, value]);
        assert!(refused.refused(4).contains(expected), "{}", refused.stderr);
    }
    assert!(!p.runs_dir().exists(), "no refusal built a case directory");
}

// From case-verbs.test.mjs "a resume that finds the case held refuses naming the holder, takes nothing, and leaves the
// lock free when it ends", in the foreground and detached.
#[test]
fn a_resume_that_finds_the_case_held_refuses_naming_the_holder_and_takes_nothing() {
    let p = Project::new("wf_resume_busy");
    p.workflow("gated", gated());
    let id = run_id_of(
        &p.fgos(&["workflow", "start", "gated", "--foreground"])
            .data(),
    );
    let held =
        fgos_workflow::lock::acquire_advance(&p.root, &id, None).expect("the test holds advance");
    for extra in [&["--foreground"][..], &[]] {
        let mut args = vec!["workflow", "resume", id.as_str()];
        args.extend_from_slice(extra);
        let refused = p.fgos(&args);
        let text = refused.failed();
        assert!(
            text.contains("[case-advance-busy]")
                && text.contains(&format!("process {}", std::process::id())),
            "{extra:?}: {text}"
        );
    }
    held.release();
    let free = fgos_workflow::lock::try_acquire_advance(&p.root, &id, None).unwrap();
    assert!(free.is_some(), "no refused resume kept the advance lock");
}

// From workflow-runner-cli.test.mjs "start, status and answer": a run that parks at an input gate reads as parked, and
// `answer --foreground` completes it in the same call.
#[test]
fn a_parked_run_reads_as_parked_and_answer_in_the_foreground_completes_it() {
    let p = Project::new("wf_answer_fg");
    p.workflow("gate-cli", serde_json::json!({ "id": "gate-cli", "steps": [
        { "id": "step-gate", "gate": { "kind": "human", "mode": "input", "question": "Ready to proceed?" } },
        { "id": "step-after", "dependsOn": ["step-gate"] },
    ] }));
    let id = run_id_of(
        &p.fgos(&["workflow", "start", "gate-cli", "--foreground"])
            .data(),
    );
    assert_eq!(p.status(&id)["status"], "parked");
    let answered = p
        .fgos(&[
            "workflow",
            "answer",
            &id,
            "--step",
            "step-gate",
            "--answer",
            "Priority 1,2,3",
            "--foreground",
        ])
        .data();
    assert_eq!(answered["status"], "completed", "{answered}");
}

// From workflow-runner-cli.test.mjs "start returns the run id at once and a detached process finishes the run" and
// case-verbs.test.mjs "the detached advance child leaves progress lines in advance.log and no dump of its result".
#[test]
fn a_start_returns_at_once_and_its_detached_advance_logs_progress_and_no_result() {
    let p = Project::new("wf_detached_start");
    p.workflow("trivial", trivial());
    let started = p.fgos(&["workflow", "start", "trivial"]).data();
    let id = run_id_of(&started);
    assert_eq!(
        started["detached"]["statusCommand"],
        format!("fgos workflow status {id}")
    );
    let log = PathBuf::from(started["detached"]["logPath"].as_str().unwrap());
    assert_eq!(log, p.runs_dir().join(&id).join("advance.log"));
    assert!(
        log.exists(),
        "the detached process log exists from the start"
    );
    p.wait_for_event(&id, "workflow.complete");
    wait_until(
        "the detached advance to end",
        Duration::from_secs(30),
        || p.status(&id)["advance"]["running"] == false,
    );
    let status = p.status(&id);
    assert_eq!(status["status"], "completed");
    let text = fs::read_to_string(&log).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
    let steps: Vec<&&str> = lines.iter().filter(|l| l.contains("step only")).collect();
    assert_eq!(
        steps.len(),
        2,
        "one line as the step starts and one as it ends: {text}"
    );
    assert!(
        steps[0].contains("started") && steps[1].contains("completed"),
        "{text}"
    );
}

// From case-verbs.test.mjs "the detached advance child leaves ... no dump of its result": the log holds the
// progress lines only.
#[test]
fn the_detached_advance_leaves_no_dump_of_its_result_in_its_log() {
    let p = Project::new("wf_detached_quiet");
    p.workflow("trivial", trivial());
    let started = p.fgos(&["workflow", "start", "trivial"]).data();
    let id = run_id_of(&started);
    p.wait_for_event(&id, "workflow.complete");
    wait_until(
        "the detached advance to end",
        Duration::from_secs(30),
        || p.status(&id)["advance"]["running"] == false,
    );
    let text = fs::read_to_string(p.runs_dir().join(&id).join("advance.log")).unwrap();
    assert!(
        text.lines()
            .all(|l| !l.starts_with('{') && !l.starts_with('"')),
        "no result JSON in the log: {text}"
    );
}

// From workflow-runner-cli.test.mjs "resume returns at once and a detached process advances the run once": a recorded
// run that was never advanced is advanced by one detached child, which advances in the foreground and starts no other.
#[test]
fn a_resume_returns_at_once_and_one_detached_advance_completes_the_run_once() {
    let p = Project::new("wf_detached_resume");
    p.workflow("trivial", trivial());
    let done = run_id_of(
        &p.fgos(&["workflow", "start", "trivial", "--foreground"])
            .data(),
    );
    // A run as a start records it before anything advances: its start event alone.
    let id = "wf-run-1-0badc0de";
    let mut start = p.events(&done)[0].clone();
    start["payload"]["workflowRunId"] = serde_json::json!(id);
    fs::create_dir_all(p.runs_dir().join(id)).unwrap();
    fs::write(
        p.runs_dir().join(id).join("events.jsonl"),
        format!("{start}\n"),
    )
    .unwrap();
    let resumed = p.fgos(&["workflow", "resume", id]).data();
    assert_eq!(
        resumed["detached"]["statusCommand"],
        format!("fgos workflow status {id}")
    );
    assert!(resumed["detached"]["pid"].as_u64().unwrap() > 0);
    p.wait_for_event(id, "workflow.complete");
    wait_until(
        "the detached advance to end",
        Duration::from_secs(30),
        || p.status(id)["advance"]["running"] == false,
    );
    assert_eq!(p.status(id)["status"], "completed");
    let completions = p
        .event_types(id)
        .iter()
        .filter(|t| *t == "workflow.complete")
        .count();
    assert_eq!(
        completions, 1,
        "the detached child does not spawn another advance"
    );
}

// From workflow-runner-cli.test.mjs "answer --approve from the owner records the door grant, returns at once and a
// detached process finishes the run" and "answer --approve under an agent CLI is refused by the door and keeps no
// round".
#[test]
fn an_approval_needs_the_owner_and_is_recorded_under_the_door_grant() {
    let p = Project::new("wf_approve");
    p.workflow("gated", gated());
    let id = run_id_of(
        &p.fgos(&["workflow", "start", "gated", "--foreground"])
            .data(),
    );
    let args = [
        "workflow",
        "answer",
        id.as_str(),
        "--step",
        "step-gate",
        "--answer",
        "yes",
        "--approve",
    ];

    let refused = p.under_agent(&args);
    assert!(
        refused.failed().contains("answer-not-owner"),
        "{}",
        refused.stderr
    );
    assert!(
        !p.runs_dir()
            .join(&id)
            .join("gate-answers/step-gate.rounds")
            .exists(),
        "no round was kept"
    );
    assert!(!p.event_types(&id).iter().any(|t| t == "gate.answer"));
    assert_eq!(p.status(&id)["status"], "parked");

    let answered = p.as_owner(&args).data();
    assert_eq!(answered["workflowRunId"], id.as_str());
    assert_eq!(
        answered["detached"]["statusCommand"],
        format!("fgos workflow status {id}")
    );
    let recorded = p
        .events(&id)
        .into_iter()
        .find(|e| e["type"] == "gate.answer")
        .expect("the answer is recorded before the call returns");
    assert!(
        recorded["payload"]["grant"]
            .as_str()
            .unwrap()
            .starts_with("q-"),
        "{recorded}"
    );
    p.wait_for_event(&id, "workflow.complete");
    assert_eq!(p.status(&id)["status"], "completed");
}

/// `HOME/.fgos/private/accounts.yaml` with the account `node/acct-test`, its login store beside the project, and the
/// executor's invocation using it.
fn with_account(p: &Project) {
    let store = fresh_dir("wf_login_store");
    fs::write(store.join("login"), "token\n").unwrap();
    let private = p.home.join(".fgos/private");
    fs::create_dir_all(&private).unwrap();
    fs::write(
        private.join("accounts.yaml"),
        serde_json::json!({ "runner": { "llmAccounts": { "node": { "acct-test": {
            "label": "acct-test", "credentialStore": { "node": store.to_string_lossy() } } } } } })
        .to_string(),
    )
    .unwrap();
    let file = p.home.join(".fgos/config.yaml");
    let text = fs::read_to_string(&file).unwrap();
    let mut config: Value = serde_json::from_str(text.trim_start_matches(CONFIG_HEADER)).unwrap();
    config["runner"]["executors"]["test-sh"]["invocations"][0]["credentialStore"] =
        serde_json::json!({ "use": "node", "homeEnv": "ACCOUNT_HOME", "files": ["login"] });
    p.machine_config(&config);
}

// From workflow-store-ledger.test.mjs 374 and units-runner.test.mjs 593 (its keep half): what a run was started with is
// on its start event and comes back from status, an answer and a resume; a run started with none of them carries none.
#[test]
fn the_options_a_run_started_with_come_back_from_status_an_answer_and_a_resume() {
    let p = Project::new("wf_start_options");
    with_account(&p);
    p.workflow("gated", gated());
    let state = p
        .fgos(&[
            "workflow",
            "start",
            "gated",
            "--request",
            "Which retainer?",
            "--stance-options",
            "incremental|full",
            "--context-ref",
            "README.md",
            "--effort",
            "high",
            "--timeout",
            "90m",
            "--account",
            "node/acct-test",
            "--foreground",
        ])
        .data();
    let id = run_id_of(&state);
    let kept = |s: &Value| {
        serde_json::json!([
            s["request"],
            s["stanceOptions"],
            s["contextRefs"],
            s["effort"],
            s["timeoutMs"],
            s["account"]
        ])
    };
    let expected = serde_json::json!([
        "Which retainer?",
        ["incremental", "full"],
        ["README.md"],
        "high",
        5_400_000,
        "node/acct-test"
    ]);
    assert_eq!(kept(&state), expected);
    assert_eq!(kept(&p.events(&id)[0]["payload"]), expected);
    assert_eq!(kept(&p.status(&id)), expected);
    let answered = p
        .as_owner(&[
            "workflow",
            "answer",
            &id,
            "--step",
            "step-gate",
            "--answer",
            "yes",
            "--approve",
            "--foreground",
        ])
        .data();
    assert_eq!(answered["status"], "completed", "{answered}");
    assert_eq!(kept(&answered), expected);
    let resumed = p.fgos(&["workflow", "resume", &id, "--foreground"]).data();
    assert_eq!(kept(&resumed), expected);

    p.workflow("trivial", trivial());
    let plain = p
        .fgos(&["workflow", "start", "trivial", "--foreground"])
        .data();
    let start = &p.events(&run_id_of(&plain))[0]["payload"];
    assert_eq!(
        [
            &start["request"],
            &start["stanceOptions"],
            &start["contextRefs"]
        ],
        [&Value::Null, &serde_json::json!([]), &serde_json::json!([])]
    );
    for key in ["seats", "effort", "timeoutMs", "account"] {
        assert!(start.get(key).is_none(), "start event: {key}");
        assert!(plain.get(key).is_none(), "projection: {key}");
    }
}

// From workflow-runner-resume.test.mjs 172 "a unit that throws instead of returning fails its step and the workflow
// with the reason recorded": the dependent step never runs.
#[test]
fn a_unit_that_cannot_run_fails_its_step_and_the_run_with_the_reason_and_no_dependent_step_runs() {
    let p = Project::new("wf_unit_throws");
    p.workflow("throw-stops-run", serde_json::json!({ "id": "throw-stops-run", "steps": [
        { "id": "first", "units": [{ "id": "u1", "template": { "capability": "docs:write", "pattern": "no-such-pattern", "objective": "cannot be dispatched" } }] },
        { "id": "second", "dependsOn": ["first"], "units": [{ "id": "u2", "template": { "capability": "docs:write", "pattern": "solo", "objective": "must never start" } }] },
    ] }));
    let state = p.fgos(&["workflow", "start", "throw-stops-run"]).data();
    let id = run_id_of(&state);
    p.wait_for_event(&id, "workflow.fail");
    let state = p.status(&id);
    assert_eq!(state["status"], "failed", "{state}");
    assert_eq!(state["outcome"], "execution-failure");
    assert_eq!(state["steps"]["first"]["status"], "failed");
    let reason = state["steps"]["first"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("unit u1 could not run: ") && reason.contains("no-such-pattern"),
        "{reason}"
    );
    assert_eq!(
        state["steps"]["first"]["units"]["u1"]["outcome"],
        "execution-failure"
    );
    assert_eq!(state["steps"]["second"]["status"], "pending");
    let types = p.event_types(&id);
    let ends: Vec<&String> = types
        .iter()
        .filter(|t| *t == "step.fail" || *t == "workflow.fail")
        .collect();
    assert_eq!(ends, ["step.fail", "workflow.fail"]);
}

// ---- runs that dispatch the stub worker -------------------------------------------------------------------------

fn json_file(path: &Path) -> Value {
    serde_json::from_str(
        &fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
    )
    .unwrap()
}

impl Project {
    fn unit_record(&self, unit_run_id: &str) -> Value {
        json_file(
            &self
                .root
                .join(".fgos/assignments")
                .join(unit_run_id)
                .join("unit.json"),
        )
    }

    fn producer_binding(&self, unit_run_id: &str) -> Value {
        json_file(
            &self
                .root
                .join(".fgos/assignments")
                .join(unit_run_id)
                .join("producer/1/assignment.json"),
        )["binding"]
            .clone()
    }

    fn unit_runs(&self) -> Vec<String> {
        let mut runs: Vec<String> = fs::read_dir(self.root.join(".fgos/assignments"))
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.starts_with("unit-run-"))
                    .collect()
            })
            .unwrap_or_default();
        runs.sort();
        runs
    }
}

// From units-runner.test.mjs 425 "CLI workflow start --units takes --effort, --timeout and --account and reports the
// write branches", 541 "--plan/--phase reaches every Unit that names no plan of its own; a units file plan wins", 593
// (the options reach the Unit) and 248 "a non-ASCII name inside the scope passes", and workflow-runner-cli.test.mjs
// "options reach the actually dispatched prompts" (the request reaches the brief).
#[test]
fn a_units_start_hands_its_options_plan_and_request_to_every_unit_and_reports_its_write_branch() {
    let p = Project::new("wf_units_options");
    with_account(&p);
    // The worker under the name of a CLI fgOS hands a reasoning effort to (`--effort <level>`), so an effort renders.
    let file = p.home.join(".fgos/config.yaml");
    let mut config: Value = serde_json::from_str(
        fs::read_to_string(&file)
            .unwrap()
            .trim_start_matches(CONFIG_HEADER),
    )
    .unwrap();
    let invocation = &mut config["runner"]["executors"]["test-sh"]["invocations"][0];
    let worker = PathBuf::from(invocation["command"].as_str().unwrap());
    let agy = worker.with_file_name("agy-bin").join("agy");
    fs::create_dir_all(agy.parent().unwrap()).unwrap();
    fs::copy(&worker, &agy).unwrap();
    invocation["command"] = serde_json::json!(agy.to_string_lossy());
    p.machine_config(&config);
    for dir in ["plans/261118-0900-run-plan", "plans/261118-0901-own-plan"] {
        fs::create_dir_all(p.root.join(dir)).unwrap();
    }
    let file = p.root.join(".fgos/units.json");
    fs::write(
        &file,
        serde_json::json!({ "units": [
            { "id": "own", "objective": "WRITE:docs/résumé.md", "capability": "docs:write", "writes": ["docs/**"],
              "plan": { "dir": "plans/261118-0901-own-plan", "phase": "2" } },
            { "id": "given", "objective": "Read the readme", "capability": "docs:write" },
        ] })
        .to_string(),
    )
    .unwrap();
    let state = p
        .fgos(&[
            "workflow",
            "start",
            "--units",
            file.to_str().unwrap(),
            "--plan",
            "plans/261118-0900-run-plan",
            "--phase",
            "3",
            "--effort",
            "high",
            "--timeout",
            "90m",
            "--account",
            "node/acct-test",
            "--request",
            "Assess correctness",
            "--foreground",
        ])
        .data();
    assert_eq!(state["status"], "completed", "{}", state["steps"]);
    assert_eq!(
        [&state["effort"], &state["timeoutMs"], &state["account"]],
        [
            &serde_json::json!("high"),
            &serde_json::json!(5_400_000),
            &serde_json::json!("node/acct-test")
        ]
    );
    let branches: Vec<&str> = state["writeBranches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["unitId"].as_str().unwrap())
        .collect();
    assert_eq!(branches, ["own"]);
    let unit = |id: &str| state["steps"][id]["units"][id].clone();
    assert!(
        unit("own").get("outOfScope").is_none(),
        "a non-ASCII name inside the scope passes: {}",
        unit("own")
    );
    let run_of = |id: &str| unit(id)["unitRunId"].as_str().unwrap().to_string();
    assert_eq!(
        p.unit_record(&run_of("own"))["unit"]["plan"],
        serde_json::json!({ "dir": "plans/261118-0901-own-plan", "phase": "2" }),
        "a unit's own plan wins"
    );
    assert_eq!(
        p.unit_record(&run_of("given"))["unit"]["plan"],
        serde_json::json!({ "dir": "plans/261118-0900-run-plan", "phase": "3" })
    );
    for id in ["own", "given"] {
        let binding = p.producer_binding(&run_of(id));
        assert_eq!(
            binding["provenance"]["reasoningEffort"],
            serde_json::json!({ "value": "high", "source": "override:workflow" }),
            "{id}"
        );
        assert_eq!(
            binding["provenance"]["timeoutMs"],
            serde_json::json!({ "value": 5_400_000, "source": "override:workflow" }),
            "{id}"
        );
        assert_eq!(
            binding["account"],
            serde_json::json!({ "pool": "node", "id": "acct-test" }),
            "{id}"
        );
    }
    assert_eq!(
        p.unit_record(&run_of("given"))["overrides"],
        serde_json::json!([{ "reasoningEffort": "high", "timeoutMs": 5_400_000, "account": "node/acct-test", "origin": "workflow" }])
    );
    let branch = unit("own")["branch"].as_str().unwrap().to_string();
    assert_eq!(
        git_in(&p.root, &["show", &format!("{branch}:docs/résumé.md")]),
        "docs/résumé.md written"
    );
    for id in ["own", "given"] {
        assert!(
            p.producer_brief(&run_of(id)).contains("Assess correctness"),
            "the request reaches the brief of {id}"
        );
    }
}

// From e2e-consumer-noncoding.test.mjs "completes on a detached HEAD without origin/HEAD and moves no ref" (with one
// read-only unit, not the whole business-discussion preset) and "a gate-less read-only one completes" outside a
// repository.
#[test]
fn a_read_only_run_completes_on_a_detached_head_and_outside_a_repository_and_moves_nothing() {
    let detached = Project::new("wf_detached_head");
    detached.workflow("read-only", one_unit("read-only"));
    let tip = git_in(&detached.root, &["rev-parse", "main"]);
    git_in(&detached.root, &["checkout", "-q", "--detach", &tip]);
    let state = detached
        .fgos(&["workflow", "start", "read-only", "--foreground"])
        .data();
    assert_eq!(state["status"], "completed", "{}", state["steps"]);
    assert_eq!(git_in(&detached.root, &["rev-parse", "HEAD"]), tip);
    assert_eq!(git_in(&detached.root, &["rev-parse", "main"]), tip);
    let symbolic = Command::new("git")
        .args(["symbolic-ref", "-q", "HEAD"])
        .current_dir(&detached.root)
        .status()
        .unwrap();
    assert!(!symbolic.success(), "HEAD stays detached");

    let outside = Project::new("wf_outside_repo");
    let repo = outside.root.join(".git");
    fs::remove_dir_all(&repo).unwrap();
    outside.workflow("read-only", one_unit("read-only"));
    let state = outside
        .fgos(&["workflow", "start", "read-only", "--foreground"])
        .data();
    assert_eq!(state["status"], "completed", "{}", state["steps"]);
    assert!(!repo.exists(), "nothing creates a repository");
}

// From workflow-runner-resume.test.mjs 19 "a resumed workflow continues the unit run its dead controller started and
// dispatches no settled seat again" and 54 "a running unit whose recorded worktree is gone starts a fresh Unit run".
#[test]
fn a_resume_continues_the_unit_run_a_dead_controller_left_and_replaces_one_whose_worktree_is_gone()
{
    let p = Project::new("wf_resume_continue");
    p.workflow("one", one_unit("one"));
    let id = run_id_of(&p.fgos(&["workflow", "start", "one", "--foreground"]).data());
    let events = p.events(&id);
    let started = events
        .iter()
        .find(|e| e["type"] == "unit.started")
        .expect("the Unit run id is journaled");
    let completed = events
        .iter()
        .find(|e| e["type"] == "unit.complete")
        .unwrap();
    let unit_run = started["payload"]["unitRunId"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(completed["payload"]["unitRunId"], unit_run.as_str());
    assert!(started["seq"].as_u64() < completed["seq"].as_u64());
    let ledger = p.runs_dir().join(&id).join("events.jsonl");
    let complete_seq = completed["seq"].as_u64().unwrap();
    let before_complete = |edit: &dyn Fn(&mut Value)| {
        let lines: Vec<String> = events
            .iter()
            .filter(|e| e["seq"].as_u64().unwrap() < complete_seq)
            .map(|e| {
                let mut e = e.clone();
                edit(&mut e);
                e.to_string()
            })
            .collect();
        format!("{}\n", lines.join("\n"))
    };
    // The controller died after the Unit run settled its seat, before the unit completed.
    fs::write(&ledger, before_complete(&|_| {})).unwrap();
    let attempts = |run: &str| {
        listing(
            &p.root
                .join(".fgos/assignments")
                .join(run)
                .join("producer/1/runs"),
        )
    };
    let attempts_before = attempts(&unit_run);
    let resumed = p.fgos(&["workflow", "resume", &id, "--foreground"]).data();
    assert_eq!(resumed["status"], "completed", "{}", resumed["steps"]);
    assert_eq!(
        resumed["steps"]["s"]["units"]["u"]["unitRunId"],
        unit_run.as_str(),
        "the same Unit run was continued"
    );
    assert_eq!(
        p.unit_runs(),
        std::slice::from_ref(&unit_run),
        "no second Unit run was created"
    );
    assert_eq!(
        attempts(&unit_run),
        attempts_before,
        "the settled seat was not dispatched again"
    );

    // Died again, and the worktree the unit ran in no longer exists.
    let gone = p.root.join("gone-worktree").to_string_lossy().into_owned();
    fs::write(
        &ledger,
        before_complete(&|e| {
            if e["type"] == "unit.scheduled" {
                e["payload"]["worktreePath"] = serde_json::json!(gone);
                e["payload"]["branch"] = serde_json::json!("wf/x/u");
            }
        }),
    )
    .unwrap();
    let fresh = p.fgos(&["workflow", "resume", &id, "--foreground"]).data();
    assert_eq!(
        fresh["status"], "completed",
        "the run carries on: {}",
        fresh["steps"]
    );
    assert_ne!(
        fresh["steps"]["s"]["units"]["u"]["unitRunId"],
        unit_run.as_str(),
        "a fresh Unit run replaced the one that could not be continued"
    );
}

// From workflow-runner-cli.test.mjs "workflow and unit CLI options reach the actually dispatched prompts and drive
// settled stance behavior": `--request` and `--stance-options` reach each member's brief, never the synthesizer's, a
// member's vote settles on its seat, and the Unit run names the case reservation that admitted it.
#[test]
fn a_starts_request_and_stance_options_reach_the_member_briefs_and_the_votes_settle() {
    let p = Project::new("wf_stance");
    let file = p.home.join(".fgos/config.yaml");
    let config: Value = serde_json::from_str(
        fs::read_to_string(&file)
            .unwrap()
            .trim_start_matches(CONFIG_HEADER),
    )
    .unwrap();
    let worker = PathBuf::from(
        config["runner"]["executors"]["test-sh"]["invocations"][0]["command"]
            .as_str()
            .unwrap(),
    );
    // A panel seats each role in another provider family: three executors, three families.
    let families = ["alpha", "beta", "gamma"];
    let mut executors = serde_json::Map::new();
    for name in families {
        let command = worker.with_file_name(format!("{name}-bin"));
        fgos_process::test_support::install_executable(&worker, &command);
        let mut executor = config["runner"]["executors"]["test-sh"].clone();
        executor["providerModel"] = serde_json::json!(name);
        executor["invocations"][0]["command"] = serde_json::json!(command.to_string_lossy());
        executors.insert(name.to_string(), executor);
    }
    p.machine_config(&serde_json::json!({ "runner": { "executors": executors } }));
    let prefer: Vec<Value> = families
        .iter()
        .map(|f| serde_json::json!({ "executor": f }))
        .collect();
    let mut runner = project_runner();
    runner["runner"]["defaultExecutor"] = serde_json::json!("alpha");
    runner["runner"]["capabilities"]["docs:write"]["prefer"] = serde_json::json!(prefer);
    for name in families {
        runner["runner"]["modelPolicies"][name] =
            serde_json::json!({ "standard": format!("{name}-std") });
    }
    p.project_config(&runner);
    let seats = serde_json::json!([
        { "seat": "member-1", "role": "producer" }, { "seat": "member-2", "role": "producer" },
        { "seat": "synthesizer", "role": "synthesizer" },
    ]);
    p.workflow("stance-cli", serde_json::json!({ "id": "stance-cli", "steps": [{ "id": "opinions", "units": [{ "id": "question",
        "template": { "capability": "docs:write", "pattern": "panel", "seats": seats,
            "objective": "Choose incremental or full rebuilding", "writes": [] } }] }] }));
    let state = p
        .fgos(&[
            "workflow",
            "start",
            "stance-cli",
            "--request",
            "Assess correctness",
            "--stance-options",
            "incremental|full",
            "--foreground",
        ])
        .data();
    assert_eq!(state["status"], "completed", "{}", state["steps"]);
    assert_eq!(
        state["stanceOptions"],
        serde_json::json!(["incremental", "full"])
    );
    let unit_run = state["steps"]["opinions"]["units"]["question"]["unitRunId"]
        .as_str()
        .unwrap()
        .to_string();
    let record = p.unit_record(&unit_run);
    let link = &record["workflow"];
    assert_eq!(link["caseId"], state["workflowRunId"]);
    assert_eq!(link["activity"], "opinions");
    assert!(
        link["reservationId"].as_str().unwrap().starts_with("rsv-"),
        "{link}"
    );
    let summary = json_file(
        &p.root
            .join(".fgos/assignments")
            .join(&unit_run)
            .join("unit-summary.json"),
    );
    assert_eq!(&summary["workflow"], link);
    assert_eq!(
        summary["stanceOptions"],
        serde_json::json!(["incremental", "full"])
    );
    for role in ["member-1", "member-2"] {
        let brief = p.seat_brief(&unit_run, role);
        assert!(brief.contains("Assess correctness"), "{role}: {brief}");
        assert!(
            brief.contains(r#"Declared choices: ["incremental","full"]"#),
            "{role}: {brief}"
        );
        let seat = summary["seats"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["seat"] == role)
            .unwrap();
        assert_eq!(
            seat["final"]["stance"],
            serde_json::json!({ "status": "valid", "choice": "full", "confidence": 0.9 }),
            "{role}"
        );
    }
    assert!(!p
        .seat_brief(&unit_run, "synthesizer")
        .contains("Declared choices"));
    let synthesizer = summary["seats"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["role"] == "synthesizer")
        .unwrap();
    assert_eq!(
        synthesizer["final"]["stance"],
        serde_json::json!({ "status": "missing" }),
        "the synthesizer was never asked"
    );
}

/// The host's wiring of the plan check at takeover: `workflow propose --plan` asks the check verb of the pack whose
/// plan model covers the plan (the stub pack of `pack_release.rs`) and puts its verdict into the proposal. What the
/// proposal does with a verdict is owned by `packages/workflow/rust/tests/propose.rs`, the intent the real check reads
/// by `domains/coding/rust/tests/plan_check.rs`.
#[test]
fn propose_asks_the_covering_packs_plan_check_and_carries_its_broken_rules_or_its_intent() {
    let scene = crate::pack_release::Scene::new(true);
    let project = scene.project();
    let put = |rel: &str, text: &str| {
        let file = project.join(rel);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    put("plans/demo/plan.md", "---\ntitle: demo\n---\n# Demo\n");
    put(
        "domains/coding/workflows/deliver.yaml",
        &fs::read_to_string(repo_root().join("domains/coding/workflows/deliver.yaml")).unwrap(),
    );
    put(
        "domains/coding/registry.yaml",
        "workflowFor:\n  \"*\":\n    \"plan:ready\": { should: coding/deliver, reason: r }\n",
    );
    put(
        "slices.json",
        r#"{ "slices": [{ "id": "read", "objective": "Read the demo plan.", "writes": [] }] }"#,
    );
    compile(&project);
    let propose = || {
        let out = scene.host(&[
            "workflow",
            "propose",
            "--slices",
            "slices.json",
            "--plan",
            "plans/demo/plan.md",
            "--json",
        ]);
        let envelope: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|_| panic!("{}", crate::pack_release::stderr(&out)));
        (out.status.code(), envelope["data"].clone())
    };
    let report = |ok: bool, errors: Value, intent: Value| {
        serde_json::json!({ "contract": "fgos.v1", "data": { "ok": ok, "plans": [
            { "dir": "demo", "legacy": false, "ok": ok, "errors": errors, "warnings": [], "intent": intent },
        ] } })
        .to_string()
    };

    scene.answer(
        1,
        &report(
            false,
            serde_json::json!([{ "code": "section-missing", "message": "missing section: non-goals" }]),
            serde_json::json!({ "outcome": "", "nonGoals": "" }),
        ),
    );
    let (code, data) = propose();
    assert_eq!(code, Some(1), "{data}");
    let broken: Vec<&Value> = data["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["code"] == "plan-contract-broken")
        .collect();
    assert_eq!(broken.len(), 1, "{data}");
    assert!(
        broken[0]["detail"]
            .as_str()
            .unwrap()
            .ends_with("breaks its contract: missing section: non-goals"),
        "{data}"
    );
    assert!(data.get("intent").is_none(), "{data}");
    let argv = scene.stub("argv").expect("the pack was asked");
    assert_eq!(&argv[..2], ["plan", "check"], "{argv:?}");
    assert!(
        argv.contains(
            &project
                .join("plans/demo/plan.md")
                .to_string_lossy()
                .into_owned()
        ),
        "{argv:?}"
    );

    let intent = serde_json::json!({ "outcome": "Reach X.", "nonGoals": "- Not Y." });
    scene.answer(0, &report(true, serde_json::json!([]), intent.clone()));
    let (_, data) = propose();
    assert_eq!(data["intent"], intent, "{data}");
    assert!(
        !data["refusals"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["code"] == "plan-contract-broken"),
        "{data}"
    );
}

/// The wiring of a proposal with no `--guide`: every domain's route table is read, and the plan's source row picks the
/// domain. Which table and row win is owned by `packages/workflow/rust/tests/propose.rs`.
#[test]
fn propose_with_no_guide_takes_it_from_the_route_table_of_the_plans_source_row() {
    let p = Project::new("fgos_wf_route");
    let put = |rel: &str, text: &str| {
        let file = p.root.join(rel);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    put(
        "domains/sample/registry.yaml",
        "workflowFor:\n  \"*\":\n    \"plan:ready\": { should: sample/deliver, reason: r }\n",
    );
    put(
        "domains/sample/workflows/deliver.yaml",
        "id: sample/deliver\nsteps:\n  - id: work\n",
    );
    put(
        "slices.json",
        r#"{ "slices": [{ "id": "read", "objective": "Read the demo.", "writes": [] }] }"#,
    );
    compile(&p.root);
    let propose = |plan: &[&str]| {
        let mut args = vec!["workflow", "propose", "--slices", "slices.json", "--json"];
        args.extend(plan);
        p.fgos(&args)
    };
    let refused = propose(&[]);
    let said = refused.refused(4);
    assert!(
        said.contains("(coding, sample)") && said.contains("--guide"),
        "{said}"
    );

    let row = p.home.join("row.json");
    fs::write(
        &row,
        serde_json::json!({ "title": "Demo", "why": "w", "doneWhen": "d", "notes": "n", "area": "workflow" })
            .to_string(),
    )
    .unwrap();
    let added = p
        .fgos(&["backlog", "add", "--input", row.to_str().unwrap(), "--json"])
        .data();
    let item = added["id"].as_str().expect("a row id");
    put(
        "plans/demo/plan.md",
        &format!("---\ntitle: demo\nsource:\n  - {item}\n---\n# Demo\n"),
    );
    let out = propose(&["--plan", "plans/demo/plan.md"]);
    let envelope: Value = serde_json::from_str(&out.stdout)
        .unwrap_or_else(|_| panic!("{}{}", out.stdout, out.stderr));
    assert_eq!(
        envelope["data"]["guide"]["id"], "coding/deliver",
        "{envelope}"
    );
}

// ---- a case conducted for a backlog item ------------------------------------------------------------------------

/// A project with one backlog row, a remote its discussion lands to, and `coding/discover` served by the fixture
/// worker as its judge.
struct Discovery {
    p: Project,
    item: String,
    worker: PathBuf,
}

/// The judge: writes `claim` as its result, after `before` (shell lines run first).
fn judge_script(before: &str, claim: &Value) -> String {
    format!(
        r#"#!/bin/sh
prompt="$*"
target=$(printf '%s\n' "$prompt" | grep -o 'Write structured JSON to [^ ]*result-1\.json' | head -n 1 | sed 's/^Write structured JSON to //')
[ -n "$target" ] || exit 0
{before}
dir=$(dirname "$target")
[ -d "$dir/worker-output/outbox" ] && dir="$dir/worker-output/outbox"
mkdir -p "$dir"
printf '# Report\nThe request was checked against the repository in full detail here.\n' > "$dir/report-1.md"
cat > "$dir/result-1.json" <<'CLAIM'
{claim}
CLAIM
"#
    )
}

fn clear_claim() -> Value {
    serde_json::json!({ "status": "done", "summary": "Clear", "discovery": {
        "verdict": "clear", "summary": "The door exists", "decisions": ["Extend the door"],
        "verify": "cargo test -p door", "evidence": ["src/door.rs:1 - the door"],
        "size": "light", "rigor": "low", "footprint": ["src/door.rs"],
        "valueFacts": "value-facts: effort=S risk=low level=researched evidence=one file, no contract changes" } })
}

impl Discovery {
    fn new(prefix: &str) -> Self {
        let p = Project::new(prefix);
        // A discovery claims its row on origin, and a claim ref is signed with the machine key.
        fgos_identity::signing::mint_key(&p.state).unwrap();
        let machine: Value = serde_json::from_str(
            fs::read_to_string(p.home.join(".fgos/config.yaml"))
                .unwrap()
                .strip_prefix(CONFIG_HEADER)
                .unwrap(),
        )
        .unwrap();
        let worker = PathBuf::from(
            machine["runner"]["executors"]["test-sh"]["invocations"][0]["command"]
                .as_str()
                .unwrap(),
        );
        let mut runner = project_runner();
        runner["runner"]["modelPolicies"]["node"]["advanced"] = serde_json::json!("node-adv");
        for capability in ["coding:discover", "coding:investigate"] {
            runner["runner"]["capabilities"][capability] = serde_json::json!({ "prefer": [{ "executor": "test-sh" }], "rigor": "standard", "tier": "standard" });
        }
        p.project_config(&runner);
        let remote = p.root.parent().unwrap().join(format!(
            "{}-remote.git",
            p.root.file_name().unwrap().to_string_lossy()
        ));
        git_in(
            p.root.parent().unwrap(),
            &[
                "init",
                "-q",
                "--bare",
                "-b",
                "main",
                remote.to_str().unwrap(),
            ],
        );
        git_in(
            &p.root,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        git_in(&p.root, &["push", "-q", "-u", "origin", "main"]);
        git_in(&p.root, &["remote", "set-head", "origin", "-a"]);
        let row = p.home.join("row.json");
        fs::write(
            &row,
            serde_json::json!({ "title": "Open the door from the keeper", "why": "Nobody opens it.",
                "doneWhen": "The door opens alone.", "notes": "fixture", "area": "workflow" })
            .to_string(),
        )
        .unwrap();
        let added = p
            .fgos(&["backlog", "add", "--input", row.to_str().unwrap(), "--json"])
            .data();
        let item = added["id"].as_str().expect("a row id").to_string();
        let d = Discovery { p, item, worker };
        d.judge("", &clear_claim());
        d
    }

    /// Refuses every push of the trunk until the returned file is removed, as another writer's ref lock does. The
    /// claim refs stay writable, so a start still runs and only its land fails.
    fn hold_trunk(&self) -> PathBuf {
        let remote = git_in(&self.p.root, &["remote", "get-url", "origin"]);
        let lock = Path::new(remote.trim()).join("refs/heads/main.lock");
        fs::write(&lock, "").unwrap();
        lock
    }

    fn judge(&self, before: &str, claim: &Value) {
        fgos_process::test_support::install_script(
            &self.worker,
            judge_script(before, claim).as_bytes(),
        );
    }

    fn start(&self, extra: &[&str]) -> Answer {
        self.start_of("coding/discover", extra)
    }

    fn start_of(&self, workflow: &str, extra: &[&str]) -> Answer {
        let mut args = vec![
            "workflow", "start", workflow, "--item", &self.item, "--json",
        ];
        args.extend_from_slice(extra);
        self.p.fgos(&args)
    }

    fn discussions(&self) -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = fs::read_dir(self.p.root.join("plans/discussions"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    fs::read_to_string(e.path().join("DISCUSSION.md")).unwrap_or_default(),
                )
            })
            .collect();
        found.sort();
        found
    }

    fn show(&self, address: &str) -> Value {
        self.p.fgos(&["backlog", "show", address, "--json"]).data()
    }

    /// The one discussion: on the trunk, naming the item, with `status` in the file and on the record.
    fn the_discussion(&self, status: &str) -> String {
        let found = self.discussions();
        assert_eq!(found.len(), 1, "{found:?}");
        let (dir, text) = &found[0];
        assert!(
            text.contains(&format!("status: {status}\n"))
                // As written by discovery (a block list), or by hand in a test's own file.
                && (text.contains(&format!("source:\n  - {}\n", self.item))
                    || text.contains(&format!("source: [{}]\n", self.item))),
            "{text}"
        );
        let path = format!("plans/discussions/{dir}/DISCUSSION.md");
        assert_eq!(
            git_in(&self.p.root, &["show", &format!("main:{path}")]).trim(),
            text.trim()
        );
        let shown = self.show(&format!("discussion:{}", &dir[..13]));
        assert!(shown.to_string().contains(status), "{shown}");
        text.clone()
    }

    /// No owner question was asked and the item's record says nothing about waiting.
    fn asked_nobody(&self) {
        let questions = self.p.fgos(&["questions", "--json"]).data();
        assert!(!questions.to_string().contains("q-"), "{questions}");
        let shown = self.show(&self.item);
        assert!(!shown.to_string().contains("awaiting-human"), "{shown}");
    }
}

#[test]
fn a_clear_verdict_lands_a_settled_discussion_records_effort_and_risk_and_closes_the_case() {
    let d = Discovery::new("wf_item_clear");
    // The judge answers only when its prompt carries the text of its task spec and skill: a confined worker cannot
    // open the release they ship in.
    d.judge(
        r##"case "$prompt" in
*"# task-spec: judge-ambiguity"*"# fgos-coding-discovering"*) ;;
*) exit 0 ;;
esac"##,
        &clear_claim(),
    );
    let answer = d.start(&[]).data();
    assert_eq!(answer["verdict"], "clear", "{answer}");
    assert_eq!(answer["closed"], true, "{answer}");
    assert_eq!(
        answer["recorded"],
        serde_json::json!(["effort", "risk"]),
        "{answer}"
    );
    let text = d.the_discussion("settled");
    for part in [
        "> Extend the door",
        "> cargo test -p door",
        "discussion: settled",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    let shown = d.show(&d.item).to_string();
    for part in [
        "researched: one file, no contract changes",
        "(discovery run",
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    let id = answer["caseId"].as_str().unwrap();
    assert_eq!(d.p.event_types(id).last().unwrap(), "case.closed");
    d.asked_nobody();
}

#[test]
fn an_unclear_verdict_lands_an_open_discussion_with_the_missing_point_and_asks_nobody() {
    let d = Discovery::new("wf_item_unclear");
    d.judge(
        "",
        &serde_json::json!({ "status": "done", "summary": "Unclear", "discovery": {
            "verdict": "unclear", "missing": "Which of the two doors is meant",
            "evidence": ["src/door.rs:1 - two doors"], "effort": "S" } }),
    );
    let answer = d.start(&[]).data();
    assert_eq!(answer["verdict"], "unclear", "{answer}");
    assert_eq!(answer["closed"], true, "{answer}");
    assert!(answer.get("recorded").is_none(), "{answer}");
    let text = d.the_discussion("open");
    for part in [
        "> Which of the two doors is meant",
        "> src/door.rs:1 - two doors",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(!text.contains("discussion: settled"), "{text}");
    d.asked_nobody();
}

#[test]
fn a_judge_with_no_verdict_writes_nothing_and_the_next_start_carries_the_same_case_on() {
    let d = Discovery::new("wf_item_retry");
    d.judge(
        "",
        &serde_json::json!({ "status": "blocked", "summary": "Stopped", "blocker": "two files unread" }),
    );
    let first = d.start(&[]);
    let text = first.failed();
    assert!(text.contains("discovery-unfinished"), "{text}");
    assert!(d.discussions().is_empty());
    let cases = d.p.runs();
    assert_eq!(cases.len(), 1, "{cases:?}");
    assert!(!d
        .p
        .event_types(&cases[0])
        .contains(&"case.closed".to_string()));
    d.judge(
        "",
        &serde_json::json!({ "status": "done", "summary": "No verdict here" }),
    );
    assert!(d.start(&[]).failed().contains("no verdict"));
    d.judge("", &clear_claim());
    let answer = d.start(&[]).data();
    assert_eq!(answer["caseId"], cases[0].as_str(), "{answer}");
    assert_eq!(d.p.runs(), cases, "no second case");
    d.the_discussion("settled");
}

#[test]
fn a_refused_land_keeps_the_verdict_and_the_next_start_writes_it_without_judging_again() {
    let d = Discovery::new("wf_item_land");
    let held = d.hold_trunk();
    let first = d.start(&[]);
    let refused = first.failed();
    assert!(refused.contains("discovery-unfinished"), "{refused}");
    assert!(d.discussions().is_empty());
    let cases = d.p.runs();
    fs::remove_file(held).unwrap();
    d.judge("exit 1", &clear_claim());
    let framed = d.start(&["--frame", "dispatches=2"]);
    let second = framed.failed();
    assert!(second.contains("--frame"), "{second}");
    let answer = d.start(&[]).data();
    assert_eq!(answer["caseId"], cases[0].as_str(), "{answer}");
    assert_eq!(answer["written"], true, "{answer}");
    d.the_discussion("settled");
}

#[test]
fn a_discussion_cut_off_before_its_status_was_recorded_is_finished_by_the_next_start() {
    let d = Discovery::new("wf_item_cut");
    // One real start judges clear and records the facts, then cannot land: the case stays open holding the verdict.
    let held = d.hold_trunk();
    d.start(&[]).failed();
    fs::remove_file(held).unwrap();
    // What a process killed between the land and the status write leaves: the case's file on the trunk, no status.
    let case = d.p.runs()[0].clone();
    let path = "plans/discussions/ds-cccccccccc-cut/DISCUSSION.md";
    fs::create_dir_all(d.p.root.join(path).parent().unwrap()).unwrap();
    fs::write(
        d.p.root.join(path),
        format!(
            "---\nid: ds-cccccccccc\nstatus: settled\nsource: [{}]\ncase: {case}\n---\n",
            d.item
        ),
    )
    .unwrap();
    git_in(&d.p.root, &["add", "-f", path]);
    git_in(&d.p.root, &["commit", "-q", "-m", "docs: the discussion"]);
    git_in(&d.p.root, &["push", "-q", "origin", "main"]);
    let tip = git_in(&d.p.root, &["rev-parse", "main"]);
    // A judge run again would fail the start.
    d.judge("exit 1", &clear_claim());
    let answer = d.start(&[]).data();
    assert_eq!(answer["written"], false, "{answer}");
    assert_eq!(answer["closed"], true, "{answer}");
    // Nothing was left to land, and the verdict came from the case.
    assert_eq!(git_in(&d.p.root, &["rev-parse", "main"]), tip);
    assert_eq!(d.p.runs(), std::slice::from_ref(&case));
    let events = d.p.event_types(&case);
    let judged = events.iter().filter(|e| *e == "settle").count();
    assert_eq!(judged, 1, "the judge ran once in all: {events:?}");
    assert_eq!(events.last().unwrap(), "case.closed");
    d.the_discussion("settled");
    let shown = d.show(&d.item).to_string();
    assert!(
        shown.contains("researched: one file, no contract changes"),
        "{shown}"
    );
}

// No other test gives the record a status while an interrupted write is being finished.
#[test]
fn finishing_an_interrupted_discussion_keeps_the_status_the_record_already_holds() {
    let d = Discovery::new("wf_item_known");
    d.judge(
        "",
        &serde_json::json!({ "status": "done", "summary": "No verdict" }),
    );
    d.start(&[]).failed();
    let case = d.p.runs()[0].clone();
    let path = "plans/discussions/ds-bbbbbbbbbb-known/DISCUSSION.md";
    fs::create_dir_all(d.p.root.join(path).parent().unwrap()).unwrap();
    fs::write(
        d.p.root.join(path),
        format!(
            "---\nid: ds-bbbbbbbbbb\nstatus: open\nsource: [{}]\ncase: {case}\n---\n",
            d.item
        ),
    )
    .unwrap();
    git_in(&d.p.root, &["add", "-f", path]);
    git_in(&d.p.root, &["commit", "-q", "-m", "docs: the discussion"]);
    git_in(&d.p.root, &["push", "-q", "origin", "main"]);
    let go = d.worker.with_file_name("go");
    d.judge(
        &format!("while [ ! -f {} ]; do sleep 0.1; done", go.display()),
        &clear_claim(),
    );
    let mut command = Command::new(fgos_bin());
    d.p.prepare(&mut command);
    let child = command
        .args([
            "workflow",
            "start",
            "coding/discover",
            "--item",
            &d.item,
            "--json",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // The failed start reserved one dispatch; the second reservation is the judge now running.
    wait_until(
        "the judge to be admitted again",
        Duration::from_secs(60),
        || {
            let events = d.p.event_types(&case);
            events.iter().filter(|e| *e == "reservation").count() == 2
        },
    );
    d.p.fgos(&[
        "backlog",
        "set",
        "discussion:ds-bbbbbbbbbb",
        "--status",
        "settled",
        "--json",
    ])
    .data();
    fs::write(&go, "").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let shown = d.show("discussion:ds-bbbbbbbbbb");
    assert_eq!(shown["status"], "settled", "{shown}");
}

#[test]
fn only_a_discussion_its_open_case_is_still_writing_leaves_its_item_to_the_keeper() {
    let d = Discovery::new("wf_item_holds");
    // The seam reads the coding route table and pulls items whose ceiling reaches `plan`.
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding");
    let domain = d.p.root.join("domains/coding");
    fs::create_dir_all(domain.join("workflows")).unwrap();
    for file in ["registry.yaml", "compiled.json"] {
        fs::copy(shipped.join(file), domain.join(file)).unwrap();
    }
    for file in fs::read_dir(shipped.join("workflows")).unwrap().flatten() {
        fs::copy(file.path(), domain.join("workflows").join(file.file_name())).unwrap();
    }
    d.p.fgos(&["backlog", "set", &d.item, "--ceiling", "plan", "--json"])
        .data();
    d.judge(
        "",
        &serde_json::json!({ "status": "done", "summary": "No verdict" }),
    );
    d.start(&[]).failed();
    let case = d.p.runs()[0].clone();
    let dir = d.p.root.join("plans/discussions/ds-eeeeeeeeee-half");
    fs::create_dir_all(&dir).unwrap();
    let written_by = |case_line: &str| {
        fs::write(
            dir.join("DISCUSSION.md"),
            format!(
                "---\nid: ds-eeeeeeeeee\nstatus: open\nsource: [{}]\n{case_line}---\n",
                d.item
            ),
        )
        .unwrap();
    };
    let startable = || {
        let answer = d.p.fgos(&["workflow", "records", "--json"]).data();
        assert!(answer.get("seamUnavailable").is_none(), "{answer}");
        answer["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["item"] == d.item.as_str() && r["step"] == "coding/discover")
    };
    written_by(&format!("case: {case}\n"));
    assert!(startable(), "its open case was cut off while writing it");
    written_by("");
    assert!(!startable(), "no open case wrote it");
    written_by(&format!("case: {case}\n"));
    d.p.fgos(&[
        "backlog",
        "set",
        "discussion:ds-eeeeeeeeee",
        "--status",
        "open",
        "--json",
    ])
    .data();
    assert!(!startable(), "its status is recorded");
}

#[test]
fn a_discussion_opened_after_a_failed_judge_closes_the_open_case() {
    let d = Discovery::new("wf_item_shaped");
    d.judge(
        "",
        &serde_json::json!({ "status": "done", "summary": "No verdict" }),
    );
    d.start(&[]).failed();
    let case = d.p.runs()[0].clone();
    let dir = d.p.root.join("plans/discussions/ds-dddddddddd-theirs");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("DISCUSSION.md"),
        format!(
            "---\nid: ds-dddddddddd\nstatus: open\nsource: [{}]\n---\n",
            d.item
        ),
    )
    .unwrap();
    let answer = d.start(&[]).data();
    assert_eq!(answer["closed"], true, "{answer}");
    assert_eq!(d.p.event_types(&case).last().unwrap(), "case.closed");
}

#[test]
fn a_head_that_needs_the_owner_to_settle_is_refused_before_any_case_or_file() {
    let d = Discovery::new("wf_item_head");
    let answer = d.p.fgos_env(
        &[
            "workflow",
            "start",
            "coding/discover",
            "--item",
            &d.item,
            "--json",
        ],
        &[("FGOS_HEAD_ROLE", "head:planner-demo-x")],
    );
    let text = answer.failed();
    assert!(text.contains("end-state-not-approved"), "{text}");
    assert!(d.p.runs().is_empty());
    assert!(d.discussions().is_empty());
}

#[test]
fn a_case_whose_frame_is_spent_is_closed_and_a_new_one_opened() {
    let d = Discovery::new("wf_item_spent");
    d.judge(
        "",
        &serde_json::json!({ "status": "done", "summary": "No verdict" }),
    );
    d.start(&["--frame", "dispatches=1"]).failed();
    let spent = d.p.runs();
    d.judge("", &clear_claim());
    let answer = d.start(&[]).data();
    assert_ne!(answer["caseId"], spent[0].as_str(), "{answer}");
    assert_eq!(d.p.event_types(&spent[0]).last().unwrap(), "case.closed");
    d.the_discussion("settled");
}

#[test]
fn an_item_that_a_discussion_names_is_answered_with_it_and_nothing_is_opened() {
    let d = Discovery::new("wf_item_has");
    let dir = d.p.root.join("plans/discussions/ds-aaaaaaaaaa-mine");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("DISCUSSION.md"),
        format!(
            "---\nid: ds-aaaaaaaaaa\nstatus: open\nsource: [{}]\n---\n",
            d.item
        ),
    )
    .unwrap();
    let answer = d.start(&[]).data();
    assert_eq!(answer["written"], false, "{answer}");
    assert_eq!(
        answer["discussion"],
        "plans/discussions/ds-aaaaaaaaaa-mine/DISCUSSION.md"
    );
    assert!(d.p.runs().is_empty());
}

#[test]
fn a_running_discovery_is_refused_and_a_discussion_opened_meanwhile_gets_no_second_one() {
    let d = Discovery::new("wf_item_race");
    let go = d.worker.with_file_name("go");
    d.judge(
        &format!("while [ ! -f {} ]; do sleep 0.1; done", go.display()),
        &clear_claim(),
    );
    let mut command = Command::new(fgos_bin());
    d.p.prepare(&mut command);
    let child = command
        .args([
            "workflow",
            "start",
            "coding/discover",
            "--item",
            &d.item,
            "--json",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_until("the judge to be admitted", Duration::from_secs(60), || {
        d.p.runs()
            .iter()
            .any(|id| d.p.event_types(id).contains(&"reservation".to_string()))
    });
    let second = d.start(&[]);
    let text = second.failed();
    assert!(text.contains("discovery-running"), "{text}");
    let dir = d.p.root.join("plans/discussions/ds-bbbbbbbbbb-theirs");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("DISCUSSION.md"),
        format!(
            "---\nid: ds-bbbbbbbbbb\nstatus: open\nsource: [{}]\n---\n",
            d.item
        ),
    )
    .unwrap();
    fs::write(&go, "").unwrap();
    let answer = Answer::of(child.wait_with_output().unwrap()).data();
    assert_eq!(answer["written"], false, "{answer}");
    assert_eq!(
        answer["recorded"],
        serde_json::json!(["effort", "risk"]),
        "{answer}"
    );
    assert_eq!(d.discussions().len(), 1);
}

#[test]
fn a_start_for_an_item_refuses_an_unknown_item_another_workflow_and_a_request_before_any_case() {
    let d = Discovery::new("wf_item_refuse");
    for (args, part) in [
        (
            vec![
                "workflow",
                "start",
                "coding/discover",
                "--item",
                "p-nosuchitem",
            ],
            "unknown-item",
        ),
        (
            vec![
                "workflow",
                "start",
                "coding/retro",
                "--item",
                d.item.as_str(),
            ],
            "item-workflow-not-startable",
        ),
        // A case runner with no round cap: its items keep their hold.
        (
            vec![
                "workflow",
                "start",
                "coding/cleanup",
                "--item",
                d.item.as_str(),
            ],
            "item-workflow-not-startable",
        ),
        (
            vec![
                "workflow",
                "start",
                "coding/discover",
                "--item",
                d.item.as_str(),
                "--worktree",
                ".",
            ],
            "takes no --worktree",
        ),
        (
            vec![
                "workflow",
                "start",
                "coding/discover",
                "--item",
                d.item.as_str(),
                "--request",
                "x",
            ],
            "takes no --request",
        ),
    ] {
        let answer = d.p.fgos(&args);
        let text = answer.failed();
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(d.p.runs().is_empty());
}

fn investigation(status: &str, verdict: &str, fixes: &[&str]) -> Value {
    serde_json::json!({ "status": status, "summary": "Looked", "blocker": "no proof of a cause", "investigation": {
        "verdict": verdict, "reproduction": "open the door twice", "cause": "the lock is kept",
        "evidence": ["src/door.rs:1 - kept"], "fixes": fixes, "missing": "the log of the first opening" } })
}

#[test]
fn a_bug_is_investigated_and_the_verdict_says_whether_its_discussion_is_settled_or_open() {
    for (status, verdict, fixes, ends) in [
        ("done", "rooted", &["release the lock"][..], "settled"),
        (
            "done",
            "rooted",
            &["release the lock", "drop the lock"][..],
            "open",
        ),
        ("blocked", "refuted", &[][..], "open"),
        ("blocked", "inconclusive", &[][..], "open"),
    ] {
        let d = Discovery::new("wf_item_cause");
        d.p.fgos(&["backlog", "set", &d.item, "--work-type", "bug", "--json"])
            .data();
        d.judge("", &investigation(status, verdict, fixes));
        let answer = d.start_of("coding/investigate", &[]).data();
        assert_eq!(answer["verdict"], verdict, "{answer}");
        assert_eq!(answer["closed"], true, "{verdict}: {answer}");
        let text = d.the_discussion(ends);
        for part in [
            "# Investigation:",
            "> open the door twice",
            "> the lock is kept",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert_eq!(
            text.contains("discussion: settled"),
            ends == "settled",
            "{text}"
        );
        let id = answer["caseId"].as_str().unwrap();
        let start = fs::read_to_string(
            d.p.root
                .join(format!(".fgos/workflow-runs/{id}/events.jsonl")),
        )
        .unwrap();
        assert!(start.contains("\"workType\":\"bug\""), "{start}");
        // Only the done report proves the cause.
        let status_of = d.p.fgos(&["workflow", "status", id, "--json"]).data();
        assert_eq!(
            status_of["case"]["milestones"]["cause-proven"]["state"],
            if status == "done" {
                "achieved"
            } else {
                "unreached"
            },
            "{status_of}"
        );
        d.asked_nobody();
    }
}

#[test]
fn an_investigation_with_no_verdict_writes_nothing_and_leaves_its_case_open() {
    let d = Discovery::new("wf_item_no_cause");
    d.judge(
        "",
        &serde_json::json!({ "status": "blocked", "summary": "Stopped", "blocker": "no access" }),
    );
    let first = d.start_of("coding/investigate", &[]);
    let text = first.failed();
    assert!(text.contains("discovery-unfinished"), "{text}");
    assert!(d.discussions().is_empty());
    let case = d.p.runs()[0].clone();
    assert!(!d.p.event_types(&case).contains(&"case.closed".to_string()));
    d.judge("", &investigation("done", "rooted", &["release the lock"]));
    let answer = d.start_of("coding/investigate", &[]).data();
    assert_eq!(answer["caseId"], case.as_str(), "{answer}");
    d.the_discussion("settled");
}

// A sync-only run that starts no worker gives its frame reservation back; a conflicted one spends it, and
// `--resume <id> --abort-sync` takes its open merge off the worktree so the next sync runs.
#[test]
fn a_sync_only_run_spends_no_frame_without_a_worker_and_an_abort_frees_its_conflicted_merge() {
    let p = Project::new("wf_sync_only");
    with_account(&p);
    let mut guide = conductor();
    guide["decisions"][0]["mayInstead"] = serde_json::json!(["scout", "rogue-write"]);
    p.workflow("case-fixture", guide);
    let commit = |dir: &Path, file: &str, content: Option<&str>| {
        match content {
            Some(content) => fs::write(dir.join(file), content).unwrap(),
            None => fs::remove_file(dir.join(file)).unwrap(),
        }
        git_in(dir, &["add", "-A", "--", file]);
        git_in(dir, &["commit", "-q", "-m", file]);
    };
    commit(&p.root, "a.txt", Some("base\n"));
    commit(&p.root, "gone.txt", Some("base\n"));
    let linked = p.root.with_extension("linked");
    let wt = linked.to_str().unwrap();
    git_in(&p.root, &["worktree", "add", "-q", "-b", "side", wt]);
    commit(&p.root, "trunk.txt", Some("from main\n"));
    let id = p
        .fgos(&[
            "workflow",
            "start",
            "case-fixture",
            "--frame",
            "dispatches=3,mutatingDispatches=3",
            "--worktree",
            wt,
        ])
        .data()["caseId"]
        .as_str()
        .unwrap()
        .to_string();
    let sync = |reference: &str| {
        p.fgos(&[
            "run",
            "--sync",
            reference,
            "--writes",
            "a.txt",
            "--capability",
            "docs:write",
            "--worktree",
            wt,
            "--case",
            &id,
            "--activity",
            "rogue-write",
            "--route",
            "may-instead",
            "--reason",
            "sync",
        ])
    };
    let left = || {
        let status = p.fgos(&["workflow", "status", &id]).data();
        let find = |v: &Value| {
            v.pointer("/case/frameRemaining")
                .or_else(|| v.get("frameRemaining"))
                .cloned()
                .unwrap_or_else(|| panic!("no frame in {status}"))
        };
        let frame = find(&status);
        [
            frame["dispatches"].clone(),
            frame["mutatingDispatches"].clone(),
        ]
    };

    let merged = sync("main").data();
    assert_eq!(merged["outcome"], "pass", "{merged}");
    assert_eq!(merged["sync"]["status"], "merged", "{merged}");
    assert_eq!(merged["launches"]["used"], 0, "{merged}");
    let again = sync("main").data();
    assert_eq!(again["sync"]["status"], "up-to-date", "{again}");
    assert_eq!(left(), [serde_json::json!(3), serde_json::json!(3)]);

    commit(&linked, "a.txt", Some("side\n"));
    commit(&linked, "gone.txt", None);
    commit(&p.root, "a.txt", Some("main\n"));
    commit(&p.root, "gone.txt", Some("main\n"));
    let head = git_in(&linked, &["rev-parse", "HEAD"]);
    // The stub worker leaves the markers, so the run ends with the merge still open.
    let answer = sync("main");
    let conflicted =
        serde_json::from_str::<Value>(&answer.stdout).unwrap_or_default()["data"].clone();
    assert_ne!(conflicted["outcome"], "pass", "{conflicted}");
    assert_eq!(conflicted["sync"]["status"], "conflicted", "{conflicted}");
    assert_eq!(left(), [serde_json::json!(2), serde_json::json!(2)]);
    let run = conflicted["unitRunId"].as_str().unwrap();

    git_in(&p.root, &["branch", "clean", "side"]);
    let stuck = sync("main");
    let stuck = format!("{}{}", stuck.stdout, stuck.stderr);
    assert!(stuck.contains("resource-recovery-required"), "{stuck}");

    let elsewhere = p
        .fgos(&[
            "run",
            "--resume",
            run,
            "--abort-sync",
            "--worktree",
            p.root.to_str().unwrap(),
        ])
        .failed()
        .to_owned();
    assert!(
        elsewhere.contains("not in the --worktree named"),
        "{elsewhere}"
    );
    let aborted = p
        .fgos(&["run", "--resume", run, "--abort-sync", "--worktree", wt])
        .data();
    assert_eq!(aborted["sync"]["status"], "aborted", "{aborted}");
    assert_eq!(git_in(&linked, &["rev-parse", "HEAD"]), head);
    assert_eq!(git_in(&linked, &["status", "--porcelain"]), "");
    let resumed = p.fgos(&["run", "--resume", run]).failed().to_owned();
    assert!(resumed.contains("was aborted"), "{resumed}");

    commit(&p.root, "trunk.txt", Some("more\n"));
    git_in(&p.root, &["branch", "later", "main~3"]);
    let next = sync("later").data();
    assert_eq!(next["outcome"], "pass", "{next}");
}

/// The real binary over the stub worker: a wrong brief parks a playbook step for the lead's answer, and stops a
/// direct run that only an answered resume takes up again.
#[test]
fn a_wrong_brief_waits_for_the_lead_s_answer_through_the_park_and_resume_doors() {
    let p = Project::new("wf_wrong_brief");
    let file = p.root.join(".fgos/units.json");
    fs::write(
        &file,
        serde_json::json!({ "units": [
            { "id": "u", "objective": "Read MISSING-PREMISE", "capability": "docs:write" },
        ] })
        .to_string(),
    )
    .unwrap();
    let state = p
        .fgos(&[
            "workflow",
            "start",
            "--units",
            file.to_str().unwrap(),
            "--foreground",
        ])
        .data();
    assert_eq!(state["status"], "parked", "{state}");
    let question = state["questions"][0]["question"].as_str().unwrap();
    assert!(
        question.contains("the named file is not there"),
        "{question}"
    );
    assert_eq!(p.unit_runs().len(), 1, "no retry and no other executor");
    let id = run_id_of(&state);
    let state = p
        .fgos(&[
            "workflow",
            "answer",
            &id,
            "--step",
            "u",
            "--answer",
            "read README.md",
            "--foreground",
        ])
        .data();
    assert_eq!(state["status"], "completed", "{state}");
    assert_eq!(p.unit_runs().len(), 1, "the same unit run went on");

    let first = p.fgos(&[
        "run",
        "Read MISSING-PREMISE",
        "--capability",
        "docs:write",
        "--json",
    ]);
    assert_eq!(first.code, 13, "{}\n{}", first.stdout, first.stderr);
    let run = p
        .unit_runs()
        .into_iter()
        .find(|run| p.unit_record(run)["settlement"]["outcome"] == "blocked")
        .unwrap_or_else(|| panic!("{}", first.stdout));
    let refused = p.fgos(&["run", "--resume", &run]);
    assert_ne!(refused.code, 0);
    assert!(refused.stderr.contains("--reason"), "{}", refused.stderr);
    let resumed = p.fgos(&[
        "run",
        "--resume",
        &run,
        "--reason",
        "read README.md",
        "--json",
    ]);
    assert_eq!(resumed.code, 0, "{}\n{}", resumed.stdout, resumed.stderr);
}
