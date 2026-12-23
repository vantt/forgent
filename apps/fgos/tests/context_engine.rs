//! `fgos internal context-engine <op> --protocol 1` as a process over a temporary project: `compile` writes the
//! compiled set and `check` refuses a bad fixture with a non-zero exit. The rules of the check and the shape of the
//! set are owned by the crate (`packages/agent-context-engine/rust/`); the units here are its contract vectors, and
//! this file proves the wiring of the binary over them.

use std::fs;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fgos_agent_context_engine::outside::{hold, HoldInput};
use fgos_agent_context_engine::set::EffectiveSet;
use fgos_process::test_support::Scratch;
use serde_json::{json, Value};

const PREFIX: &str = "\u{1e}FGOS-CONTEXT-ENGINE ";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn vector(relative: &str) -> Value {
    let path = repo_root()
        .join("packages/agent-context-engine/contracts/vectors")
        .join(relative);
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// Writes a vector's unit as a unit file: its frontmatter, then its body.
fn write_unit(project: &Path, entry: &Value, default_source: &str) {
    let source = entry
        .get("source")
        .and_then(Value::as_str)
        .unwrap_or(default_source);
    let path = project.join(source);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text = format!(
        "---\n{}\n---\n\n{}\n",
        serde_json::to_string_pretty(&entry["unit"]).unwrap(),
        entry["body"].as_str().unwrap()
    );
    fs::write(path, text).unwrap();
}

/// A project with no rule yet. The rule type's profile and pack are constants of the host, not project files.
fn temp_project() -> Scratch {
    let project = Scratch::new("fgos-context-engine-");
    fs::create_dir_all(project.join(".fgos")).unwrap();
    project
}

/// One door call: the exit code and the answer line behind the prefix.
fn door(op: &str, request: &Value) -> (i32, Value) {
    door_with(op, &[], &[], request)
}

/// A door call with more arguments and environment variables.
fn door_with(op: &str, extra: &[&str], env: &[(&str, &Path)], request: &Value) -> (i32, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fgos"))
        .args(["internal", "context-engine", op, "--protocol", "1"])
        .args(extra)
        // A state root inherited from the caller (a release run sets one) outranks FGOS_STATE_HOME and would
        // point the door at the machine's real model; the case's own env alone decides the state folder.
        .env_remove("FGOS_STATE_ROOT")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A door that answers before reading its request (a refusal) may exit before the write lands; its answer
    // line, read below, is what the case asserts, so only a closed pipe is let through here.
    if let Err(error) = writeln!(child.stdin.take().unwrap(), "{request}") {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe, "{error}");
    }
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let line = stdout
        .lines()
        .find_map(|line| line.strip_prefix(PREFIX))
        .unwrap_or_else(|| panic!("no answer line in {stdout:?}"));
    (
        out.status.code().unwrap(),
        serde_json::from_str(line).unwrap(),
    )
}

fn request(project: &Path) -> Value {
    json!({ "root": project, "asOf": "2026-11-26" })
}

#[test]
fn compile_writes_the_verified_set_and_the_index_view_for_a_clean_project() {
    let project = temp_project();
    write_unit(
        &project,
        &vector("valid-unit.json"),
        "core/instructions/example-rule.md",
    );

    let (code, answer) = door("compile", &request(&project));

    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["result"]["ok"], json!(true));
    let bytes = fs::read(project.join(".fgos/instructions/effective/rules.json")).unwrap();
    let set = EffectiveSet::read(&bytes).expect("the written set verifies its digest");
    assert_eq!(set.rules.len(), 1);
    assert_eq!(answer["result"]["digest"], json!(set.digest));
    // The index view is the search space's own, under the project's `.fgos`; the route keeps none itself.
    assert!(project.join(".fgos/runtime").is_dir());
    assert!(!project.join(".fgos/runtime/context-engine").exists());
}

/// The refusal is one the host's own sources raise: since an owner is the directory a unit sits in, the host can no
/// longer raise `rule-owner-unknown` (the crate's vectors own it with a fixed registry).
#[test]
fn a_refused_fixture_fails_check_with_its_code_and_compile_writes_nothing() {
    let project = temp_project();
    write_unit(
        &project,
        &vector("refusals/rule-when-value-invalid.json"),
        "core/instructions/example-rule.md",
    );

    let (code, answer) = door("check", &request(&project));

    assert_ne!(code, 0, "{answer}");
    assert_eq!(answer["result"]["ok"], json!(false));
    let codes: Vec<&str> = answer["result"]["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["code"].as_str())
        .collect();
    assert!(codes.contains(&"rule-when-value-invalid"), "{answer}");

    let (code, _) = door("compile", &request(&project));
    assert_ne!(code, 0);
    assert!(!project
        .join(".fgos/instructions/effective/rules.json")
        .exists());
}

#[test]
fn a_protocol_other_than_one_and_an_unknown_op_are_refused_by_name() {
    let project = temp_project();
    let out = Command::new(env!("CARGO_BIN_EXE_fgos"))
        .args(["internal", "context-engine", "check", "--protocol", "2"])
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    let (code, answer) = door("nonsense", &request(&project));
    assert_eq!(code, 2);
    assert_eq!(answer["error"]["code"], json!("usage"));
}

#[test]
fn check_with_paths_searches_those_units_and_is_refused_by_name_without_the_embedding_model() {
    let project = temp_project();
    let mut vector = vector("valid-unit.json");
    write_unit(&project, &vector, "core/instructions/example-rule.md");
    vector["unit"]["id"] = json!("example-rule-copy");
    write_unit(&project, &vector, "core/instructions/example-rule-copy.md");
    // A machine state folder with no model in it, so the answer does not depend on the machine running the test.
    let state = project.join("machine-state");
    fs::create_dir_all(&state).unwrap();
    #[cfg(unix)]
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
    let env = [("FGOS_STATE_HOME", state.as_path())];

    let (code, answer) = door_with(
        "check",
        &["--paths", "core/instructions/example-rule-copy.md"],
        &env,
        &request(&project),
    );

    assert_eq!(code, 1, "{answer}");
    let refusals = answer["result"]["refusals"].as_array().unwrap();
    assert_eq!(refusals.len(), 1, "{answer}");
    assert_eq!(refusals[0]["code"], json!("rule-search-unavailable"));
    assert!(
        refusals[0]["message"]
            .as_str()
            .unwrap()
            .contains("semantic-search-model-fetch"),
        "{answer}"
    );

    // An empty list names no unit: only the structural check runs, and it needs no model.
    let (code, answer) = door_with("check", &["--paths", ""], &env, &request(&project));
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["result"]["advisories"], json!([]));

    // compile never searches.
    let (code, answer) = door_with("compile", &[], &env, &request(&project));
    assert_eq!(code, 0, "{answer}");
}

#[test]
fn paths_belongs_to_check_only() {
    let project = temp_project();
    let (code, answer) = door_with("compile", &["--paths", "x"], &[], &request(&project));
    assert_eq!(code, 2, "{answer}");
    assert_eq!(answer["error"]["code"], json!("usage"));
    // --as and --prompt belong to label only.
    let (code, answer) = door_with("check", &["--as", "owner"], &[], &request(&project));
    assert_eq!(code, 2, "{answer}");
    let (code, answer) = door_with("label", &["--as", "nobody"], &[], &request(&project));
    assert_eq!(code, 2, "{answer}");
}

#[test]
fn label_stores_the_channel_as_writer_refuses_agent_standing_text_and_compile_carries_the_unit() {
    let project = temp_project();
    write_unit(
        &project,
        &vector("valid-unit.json"),
        "core/instructions/example-rule.md",
    );
    let held = vector("outside/held-entry.json");
    hold(
        &project,
        &HoldInput {
            tool: "exampletool",
            unit: "exampletool",
            text: held["text"].as_str().unwrap(),
            digest: held["entry"]["digest"].as_str().unwrap(),
            version: Some("1.2.0"),
            sources: &["AGENTS.md".to_string()],
        },
    )
    .unwrap();
    let digest = held["entry"]["digest"].clone();
    let with = |label: Value| {
        let mut body = request(&project);
        body["unit"] = json!("exampletool/exampletool");
        body["label"] = label;
        body
    };
    let how_to = json!({
        "forDigest": digest, "job": "Run the example tool before editing.", "kind": "how-to",
        "requiresTool": "exampletool", "when": {}, "load": "inline"
    });
    let standing = json!({
        "forDigest": digest, "job": "States the one rule.", "kind": "always-on", "when": {}, "load": "inline"
    });

    let (code, answer) = door_with("label", &[], &[], &with(how_to));
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["result"]["label"]["writer"], json!("agent"));
    let (code, answer) = door_with("label", &[], &[], &with(standing.clone()));
    assert_eq!(code, 1, "{answer}");
    assert_eq!(
        answer["result"]["refusals"][0]["code"],
        json!("outside-label-standing-needs-owner")
    );
    let (code, answer) = door_with("label", &["--as", "owner"], &[], &with(standing));
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["result"]["label"]["writer"], json!("owner"));
    let mut writer_in_body = skill_label(&digest);
    writer_in_body["writer"] = json!("owner");
    let (code, answer) = door_with("label", &[], &[], &with(writer_in_body));
    assert_eq!(code, 1, "{answer}");
    assert_eq!(
        answer["result"]["refusals"][0]["code"],
        json!("outside-label-invalid")
    );

    let (code, answer) = door("compile", &request(&project));
    assert_eq!(code, 0, "{answer}");
    let bytes = fs::read(project.join(".fgos/instructions/effective/rules.json")).unwrap();
    let set = EffectiveSet::read(&bytes).expect("the written set verifies its digest");
    let ids: Vec<&str> = set.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["example-rule", "outside:exampletool/exampletool"]);
    assert_eq!(
        set.rules[1].origin.as_ref().unwrap().job,
        "States the one rule."
    );
}

fn skill_label(digest: &Value) -> Value {
    json!({
        "forDigest": digest, "job": "Run the example tool.", "kind": "how-to",
        "requiresTool": "exampletool", "when": {}, "load": "skill"
    })
}

#[test]
fn label_prompt_quotes_the_held_unit_and_names_why_the_search_could_not_run() {
    let project = temp_project();
    write_unit(
        &project,
        &vector("valid-unit.json"),
        "core/instructions/example-rule.md",
    );
    let held = vector("outside/held-entry.json");
    hold(
        &project,
        &HoldInput {
            tool: "exampletool",
            unit: "exampletool",
            text: held["text"].as_str().unwrap(),
            digest: held["entry"]["digest"].as_str().unwrap(),
            version: None,
            sources: &["AGENTS.md".to_string()],
        },
    )
    .unwrap();
    // A machine state folder with no model in it: the candidates cannot be searched and the prompt says so.
    let state = project.join("machine-state");
    fs::create_dir_all(&state).unwrap();
    #[cfg(unix)]
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
    let env = [("FGOS_STATE_HOME", state.as_path())];

    let (code, answer) = door_with(
        "label",
        &["--prompt", "exampletool/exampletool"],
        &env,
        &request(&project),
    );

    assert_eq!(code, 0, "{answer}");
    let prompt = answer["result"]["prompt"].as_str().unwrap();
    assert!(
        prompt.contains("Run the example tool before editing."),
        "{prompt}"
    );
    assert!(prompt.contains("cannot run"), "{prompt}");
    let (code, answer) = door_with(
        "label",
        &["--prompt", "exampletool/missing"],
        &env,
        &request(&project),
    );
    assert_eq!(code, 1, "{answer}");
}

/// A main checkout holding one rule unit and one held outside unit, committed, with a linked worktree that the
/// worktree door stripped: no `.fgos` of its own but the `runtime/` folder a command created there.
fn main_and_stripped_worktree() -> (Scratch, PathBuf, PathBuf) {
    let base = Scratch::new("fgos-context-engine-wt-");
    let main = base.join("main");
    let wt = base.join("wt");
    fs::create_dir_all(main.join(".fgos")).unwrap();
    write_unit(
        &main,
        &vector("valid-unit.json"),
        "core/instructions/example-rule.md",
    );
    let held = vector("outside/held-entry.json");
    hold(
        &main,
        &HoldInput {
            tool: "exampletool",
            unit: "exampletool",
            text: held["text"].as_str().unwrap(),
            digest: held["entry"]["digest"].as_str().unwrap(),
            version: None,
            sources: &["AGENTS.md".to_string()],
        },
    )
    .unwrap();
    let git = |args: &[&str], cwd: &Path| {
        let out = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .current_dir(cwd)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q", "-b", "main"], &main);
    git(&["add", "-f", "."], &main);
    git(&["commit", "-q", "-m", "init"], &main);
    // Git does not take the verbatim `\\?\` spelling a canonical Windows path has.
    let plain_wt = fgos_process::path::plain_path(&wt);
    git(
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "wt",
            plain_wt.to_str().unwrap(),
        ],
        &main,
    );
    fs::remove_dir_all(wt.join(".fgos")).unwrap();
    fs::create_dir_all(wt.join(".fgos/runtime")).unwrap();
    (base, main, wt)
}

#[test]
fn compile_in_a_stripped_linked_worktree_carries_the_outside_units_its_main_checkout_holds() {
    // The worktree door strips the tracked `.fgos/instructions/outside/`; a compile that read no held store there
    // dropped every outside rule, and with it the `Outside tools` section of the AGENTS.md rendered from the set
    // (row p-aho4qjp3fl). No other test compiles from a worktree.
    let (_base, main, wt) = main_and_stripped_worktree();

    let (code, from_main) = door("compile", &request(&main));
    assert_eq!(code, 0, "{from_main}");
    let (code, from_wt) = door("compile", &request(&wt));

    assert_eq!(code, 0, "{from_wt}");
    assert_eq!(from_main["result"]["rules"], json!(2), "{from_main}");
    assert_eq!(from_wt["result"]["rules"], from_main["result"]["rules"]);
    assert_eq!(from_wt["result"]["digest"], from_main["result"]["digest"]);
}

#[test]
fn a_check_run_twice_in_a_stripped_linked_worktree_counts_the_rules_main_counts_both_times() {
    // The first run creates `.fgos/runtime/...` in the worktree; the second must not read it as the worktree's own
    // project (row p-arszphqjdi). The model-directory door owns the same rule for the authority verbs.
    let (_base, main, wt) = main_and_stripped_worktree();

    let (code, in_main) = door("check", &request(&main));
    assert_eq!(code, 0, "{in_main}");
    for run in ["first", "second"] {
        let (code, in_wt) = door("check", &request(&wt));
        assert_eq!(code, 0, "{run}: {in_wt}");
        assert_eq!(
            in_wt["result"]["rules"], in_main["result"]["rules"],
            "{run}: {in_wt}"
        );
    }
}
