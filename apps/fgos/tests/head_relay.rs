//! `fgos internal head-relay` and `fgos internal head-ticket` as processes: the host routes a confined head's relay
//! verbs (`land`, `run`, `ticket`, ...) run on. The argument rules are owned by the vectors of
//! `packages/run-supervisor/contracts/head-request-refusals.v1.json` (`packages/run-supervisor/rust/tests/head_relay.rs`)
//! and the ticket rules by `head_ticket`'s own tests; this file proves the routes between the socket and those rules:
//! the caller comes from a verified envelope only, and a ticket runner runs only a head's own granted ticket.
#![cfg(target_os = "linux")]

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

fn scratch(tag: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-relay-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

/// The attempt directory of a confined lead `head:lead-x` in `project`, with an envelope its supervisor sealed.
fn attempt(root: &Path, project: &Path) -> PathBuf {
    attempt_writing(root, project, &[])
}

/// [`attempt`] for a lead granted the paths `writes`.
fn attempt_writing(root: &Path, project: &Path, writes: &[&str]) -> PathBuf {
    let run_dir = root.join("run");
    fs::create_dir_all(&run_dir).unwrap();
    let mut envelope = json!({
        "v": 3,
        "protocolId": 1,
        "cwd": project,
        "hostBin": fgos_bin(),
        "session": {
            "role": "head:lead-x",
            "persona": "lead",
            "name": "x",
            "writes": writes,
            "requestSocketPath": root.join("s.sock"),
            "projectRoot": project,
        },
    });
    envelope["digest"] = json!(fgos_run_supervisor::envelope::digest(&envelope).unwrap());
    fs::write(run_dir.join("envelope.json"), envelope.to_string()).unwrap();
    run_dir
}

fn relay(run_dir: &Path, cwd: &Path, request: &Value) -> (Output, Value) {
    relay_from(run_dir, cwd, request, &[])
}

/// [`relay`] with the host's variables `vars` (the release it runs from).
fn relay_from(
    run_dir: &Path,
    cwd: &Path,
    request: &Value,
    vars: &[(&str, PathBuf)],
) -> (Output, Value) {
    let mut child = Command::new(fgos_bin())
        .args(["internal", "head-relay", "--protocol", "1", "--run-dir"])
        .arg(run_dir)
        .envs(vars.iter().cloned())
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let line = String::from_utf8_lossy(&out.stdout)
        .lines()
        .last()
        .map(|l| serde_json::from_str(l).unwrap())
        .unwrap_or(Value::Null);
    (out, line)
}

fn ticket_folder(project: &Path) -> PathBuf {
    project.join(".fgos/runtime/head-tickets/lead-x")
}

#[test]
fn the_relay_route_reads_its_caller_from_a_sealed_envelope_only_and_answers_its_own_tickets() {
    let root = scratch("route");
    let project = root.join("project");
    fs::create_dir_all(ticket_folder(&project)).unwrap();
    fs::write(
        ticket_folder(&project).join("t1.json"),
        json!({"id": "t1", "verb": "land", "state": "done", "exit": 0, "argv": ["land", "--json"], "startedAt": "2026-12-14T00:00:00.000Z", "endedAt": "2026-12-14T00:00:01.000Z", "result": {"mainSha": "abc"}}).to_string(),
    )
    .unwrap();
    let run_dir = attempt(&root, &project);

    let (out, line) = relay(
        &run_dir,
        &root,
        &json!({"id": "r1", "verb": "ticket", "args": {"id": "t1"}}),
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{line} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        (line["result"].as_str(), line["data"]["state"].as_str()),
        (Some("done"), Some("done")),
        "{line}"
    );

    let (out, line) = relay(
        &run_dir,
        &root,
        &json!({"id": "r2", "verb": "ticket", "args": {"id": "nope"}}),
    );
    assert_eq!(
        (out.status.code(), line["code"].as_str()),
        (Some(70), Some("ticket-unknown")),
        "{line}"
    );

    // A changed envelope is no caller: the route refuses it before any verb.
    let file = run_dir.join("envelope.json");
    let text = fs::read_to_string(&file)
        .unwrap()
        .replace("lead-x", "lead-y");
    fs::write(&file, text).unwrap();
    let (out, line) = relay(
        &run_dir,
        &root,
        &json!({"id": "r3", "verb": "ticket", "args": {}}),
    );
    assert_eq!(
        (out.status.code(), line["code"].as_str()),
        (Some(70), Some("envelope-invalid")),
        "{line}"
    );
    let _ = fs::remove_dir_all(&root);
}

fn run_ticket(cwd: &Path, file: &Path) -> Output {
    Command::new(fgos_bin())
        .args(["internal", "head-ticket", "--ticket"])
        .arg(file)
        .current_dir(cwd)
        .env("FGOS_STATE_ROOT", cwd.join("state"))
        .output()
        .unwrap()
}

#[test]
fn a_ticket_runner_settles_a_heads_own_granted_ticket_and_refuses_any_other_file() {
    let root = scratch("ticket");
    let project = root.join("project");
    fs::create_dir_all(ticket_folder(&project)).unwrap();
    let ticket = |argv: Value| {
        json!({"id": "t1", "verb": "land", "state": "running", "runner": null, "startedAt": "2026-12-14T00:00:00.000Z",
            "hostBin": "/not/this/host", "argv": argv, "cwd": project})
    };
    // A ticket outside the project's head folders, and one whose argv the lead may not ask for, never run.
    let outside = root.join("t1.json");
    fs::write(
        &outside,
        ticket(json!(["land", "--json", "--paths", "a"])).to_string(),
    )
    .unwrap();
    let out = run_ticket(&project, &outside);
    assert_eq!(out.status.code(), Some(70));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("[ticket-outside-head-tickets]"),
        "{out:?}"
    );
    let file = ticket_folder(&project).join("t1.json");
    fs::write(
        &file,
        ticket(json!(["release", "activate", "--json"])).to_string(),
    )
    .unwrap();
    let out = run_ticket(&project, &file);
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("[ticket-argv-not-granted]"),
        "{out:?}"
    );

    // A granted land outside any repository fails on the host, and the runner settles the ticket with its reason.
    fs::write(
        &file,
        ticket(json!([
            "land",
            "--json",
            "--paths",
            "plans/x/a.md",
            "--message",
            "docs: a"
        ]))
        .to_string(),
    )
    .unwrap();
    let out = run_ticket(&project, &file);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let settled: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(settled["state"], "failed", "{settled}");
    assert!(
        settled["runner"]["pid"].is_u64(),
        "the runner recorded itself: {settled}"
    );
    assert!(
        settled["code"].is_string() && settled["endedAt"].is_string(),
        "{settled}"
    );
    assert!(
        settled["wake"]
            .as_str()
            .is_some_and(|w| w.starts_with("refused:")),
        "no head listens here: {settled}"
    );
    // A settled ticket is never run twice.
    let out = run_ticket(&project, &file);
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("[ticket-settled]"),
        "{out:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// `fgos ticket list` outside a sandbox, through the host's own CLI arm: `role` is FGOS_HEAD_ROLE (`None` unsets
/// it); the reply is the exit code, stdout and stderr.
fn ticket_cli(
    project: &Path,
    root: &Path,
    role: Option<&str>,
    args: &[&str],
) -> (Option<i32>, String, String) {
    let mut cmd = Command::new(fgos_bin());
    cmd.arg("ticket")
        .args(args)
        .current_dir(project)
        .env("HOME", root.join("home"))
        .env("FGOS_STATE_ROOT", root.join("state"))
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .env_remove("FGOS_HEAD_ROLE");
    if let Some(role) = role {
        cmd.env("FGOS_HEAD_ROLE", role);
    }
    let out = cmd.output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The CLI wiring of `ticket wait` and `ticket list` (moved from test/cli/session-verb.test.mjs when the verb went native): it reads
/// the tickets of the role FGOS_HEAD_ROLE names, refuses a missing role or an unknown ticket as precondition, and
/// takes `--timeout 50` as a separate token, refusing one that is no number as validation; `request result` answers
/// with the new name.
#[test]
fn ticket_reads_the_tickets_of_the_head_role_and_refuses_the_old_name() {
    let root = scratch("cli");
    let project = root.join("project");
    fs::create_dir_all(&project).unwrap();
    let init = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&project)
        .status()
        .unwrap();
    assert!(init.success());
    let role = Some("head:lead-demo");

    let (code, _, err) = ticket_cli(&project, &root, None, &["list"]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("no-head-role"), "{err}");

    let (code, out, err) = ticket_cli(&project, &root, role, &["list", "--json"]);
    assert_eq!(code, Some(0), "{err}");
    let listed: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"));
    let data = listed.get("data").unwrap_or(&listed);
    assert_eq!(data["tickets"], json!([]), "{out}");

    for args in [
        &["wait", "nope1", "--json"][..],
        &["wait", "nope1", "--timeout", "50", "--json"][..],
    ] {
        let (code, _, err) = ticket_cli(&project, &root, role, args);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(err.contains("ticket-unknown"), "{args:?}: {err}");
    }
    let (code, _, err) = ticket_cli(
        &project,
        &root,
        role,
        &["wait", "nope1", "--timeout", "soon"],
    );
    assert_eq!(code, Some(4), "{err}");
    assert!(err.contains("seconds"), "{err}");
    let old = Command::new(fgos_bin())
        .args(["request", "result"])
        .current_dir(&project)
        .env_remove("FGOS_CONFINED")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&old.stderr);
    assert_eq!(old.status.code(), Some(4), "{said}");
    assert!(
        said.starts_with("fgos: `request result` is now: fgos ticket wait"),
        "{said}"
    );
    assert!(!said.contains("unknown verb"), "{said}");
    let _ = fs::remove_dir_all(&root);
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

// The frame vectors fake the plan-file port and the port's own test calls it directly; this is the one wiring proof
// that the relay route hands a head's land to the real port before any ticket starts, and answers with the guard's
// code.
#[test]
fn a_heads_paths_land_that_drops_a_plans_contract_marker_is_refused_by_the_plan_file_guard_before_any_ticket(
) {
    let root = scratch("plan-guard");
    let project = root.join("project");
    let plan = "plans/261216-0000-own/plan.md";
    fs::create_dir_all(project.join("plans/261216-0000-own")).unwrap();
    git(&project, &["init", "-q", "-b", "main"]);
    git(&project, &["config", "user.email", "t@example.com"]);
    git(&project, &["config", "user.name", "t"]);
    let text = |marker: &str| {
        format!(
            "---\n{marker}title: demo\nstatus: running\nfootprint:\n  - src/**\n---\n\n# Demo\n"
        )
    };
    fs::write(project.join(plan), text("contract: plan-v1\n")).unwrap();
    git(&project, &["add", "-A"]);
    git(&project, &["commit", "-qm", "plan"]);
    fs::write(project.join(plan), text("")).unwrap();
    let run_dir = attempt_writing(&root, &project, &["plans"]);
    // The plan model is the one the repository's own coding pack declares, read from a release that ships it.
    let release = crate::pack_release::Scene::with_pack(true, crate::pack_release::OWN_CODING_PACK);

    let (out, line) = relay_from(
        &run_dir,
        &project,
        &json!({"id": "r1", "verb": "land", "args": {"paths": [plan], "message": "drop the marker"}}),
        &release.release_vars(),
    );
    assert_eq!(
        (out.status.code(), line["code"].as_str()),
        (Some(70), Some("plan-contract-marker-removed")),
        "{line} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tickets = fs::read_dir(ticket_folder(&project))
        .map(|dir| dir.count())
        .unwrap_or(0);
    assert_eq!(tickets, 0, "a refused land starts no ticket");
    let _ = fs::remove_dir_all(&root);
}

/// A project on `main` with a minted handle, one discussion, one draft plan naming a backlog row, and a private state
/// root.
fn finishing_project(root: &Path) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let project = root.join("project");
    let state = root.join("state");
    fs::create_dir_all(&state).unwrap();
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
    let discussion = project.join("plans/discussions/ds-abcdefghij-topic");
    fs::create_dir_all(&discussion).unwrap();
    fs::create_dir_all(project.join("plans/261216-0000-own")).unwrap();
    fs::write(discussion.join("DISCUSSION.md"), "# Topic\n").unwrap();
    fs::write(
        project.join("plans/261216-0000-own/plan.md"),
        "---\ntitle: demo\nstatus: draft\nsource:\n  - p-abcdefghij\n---\n",
    )
    .unwrap();
    fs::write(project.join(".gitignore"), ".fgos/runtime/\n.fgos/locks/\n").unwrap();
    git(&project, &["init", "-q", "-b", "main"]);
    git(&project, &["config", "user.email", "t@example.com"]);
    git(&project, &["config", "user.name", "t"]);
    git(&project, &["config", "fgos.machineid", "m-test"]);
    fgos_identity::machine::mint_here(&state).unwrap();
    // The store's lock directory, which an initialised clone already holds.
    for dir in ["", "/fgos", "/fgos/events", "/fgos/events/locks"] {
        let dir = project.join(format!(".git{dir}"));
        fs::create_dir_all(&dir).unwrap();
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    // The activation fence the worktree door asks for, as an initialised project holds it.
    let fence = project.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
    )
    .unwrap();
    let minted = Command::new(fgos_bin())
        .args(["identity", "project", "--init", "--handle", "t"])
        .env("FGOS_STATE_ROOT", &state)
        .current_dir(&project)
        .output()
        .unwrap();
    assert!(minted.status.success(), "{minted:?}");
    git(&project, &["add", "-A"]);
    git(&project, &["commit", "-qm", "seed"]);
    (project, state)
}

/// The attempt directory of the head `<persona>-<name>` whose session runs in `cwd`.
fn head_attempt(root: &Path, project: &Path, cwd: &Path, persona: &str, name: &str) -> PathBuf {
    head_attempt_writing(root, project, cwd, persona, name, &["plans"])
}

/// [`head_attempt`] for a head granted the paths `writes`.
fn head_attempt_writing(
    root: &Path,
    project: &Path,
    cwd: &Path,
    persona: &str,
    name: &str,
    writes: &[&str],
) -> PathBuf {
    let run_dir = root.join(format!("run-{persona}-{name}"));
    fs::create_dir_all(&run_dir).unwrap();
    let mut envelope = json!({
        "v": 3,
        "protocolId": 1,
        "cwd": cwd,
        "hostBin": fgos_bin(),
        "session": {
            "role": format!("head:{persona}-{name}"),
            "persona": persona,
            "name": name,
            "writes": writes,
            "requestSocketPath": root.join("s.sock"),
            "projectRoot": project,
        },
    });
    envelope["digest"] = json!(fgos_run_supervisor::envelope::digest(&envelope).unwrap());
    fs::write(run_dir.join("envelope.json"), envelope.to_string()).unwrap();
    run_dir
}

#[test]
fn a_finish_is_refused_naming_what_is_outstanding_and_otherwise_stops_the_head_and_removes_its_delivered_worktree(
) {
    let root = scratch("finish");
    let (project, state) = finishing_project(&root);
    let worktree = root.join("own");
    git(
        &project,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "discussion/ds-abcdefghij-topic",
            worktree.to_str().unwrap(),
        ],
    );
    fs::write(worktree.join("unsaved.md"), "draft\n").unwrap();
    // The link a provisioned worktree carries: neither finish nor the removal after it may count it as work.
    fs::create_dir_all(project.join(".fgos/installation")).unwrap();
    fs::create_dir_all(worktree.join(".fgos")).unwrap();
    std::os::unix::fs::symlink(
        project.join(".fgos/installation"),
        worktree.join(".fgos/installation"),
    )
    .unwrap();
    let vars = [("FGOS_STATE_ROOT", state.clone())];
    let finish = |run_dir: &Path| {
        relay_from(
            run_dir,
            &project,
            &json!({"id": "f1", "verb": "session finish", "args": {}}),
            &vars,
        )
    };

    let tickets = project.join(".fgos/runtime/head-tickets/shaper-topic");
    fs::create_dir_all(&tickets).unwrap();
    let ticket = tickets.join("t1.json");
    let runner = fgos_process::facts::self_identity()
        .unwrap()
        .to_record()
        .to_json();
    fs::write(
        &ticket,
        json!({"id": "t1", "verb": "land", "state": "running", "runner": runner, "argv": ["land", "--json"],
            "startedAt": fgos_identity::text::iso_utc_now()})
        .to_string(),
    )
    .unwrap();

    let shaper = head_attempt(&root, &project, &worktree, "shaper", "topic");
    let (_, line) = finish(&shaper);
    assert_eq!(line["code"], "finish-outstanding", "{line}");
    let message = line["message"].as_str().unwrap();
    for named in [
        "discussion:ds-abcdefghij is not recorded",
        "has uncommitted changes",
        "ticket t1 (land) is still running",
    ] {
        assert!(message.contains(named), "{named}: {message}");
    }
    let planner = head_attempt(&root, &project, &project, "planner", "p-abcdefghij");
    let (_, line) = finish(&planner);
    assert!(
        line["message"]
            .as_str()
            .unwrap_or_default()
            .contains("plan:261216-0000-own is still draft"),
        "{line}"
    );

    fs::remove_file(worktree.join("unsaved.md")).unwrap();
    fs::remove_file(ticket).unwrap();
    let set = Command::new(fgos_bin())
        .args([
            "backlog",
            "set",
            "discussion:ds-abcdefghij",
            "--status",
            "paused",
        ])
        .env("FGOS_STATE_ROOT", &state)
        .current_dir(&project)
        .output()
        .unwrap();
    assert!(set.status.success(), "{set:?}");
    let (out, line) = finish(&shaper);
    assert_eq!(
        line["data"],
        json!({"finished": true, "stopping": true, "line":
            "FINISHED head:shaper-topic: discussion:ds-abcdefghij is paused, nothing outstanding"}),
        "{line} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // The detached stop ends after its log exists; a stop of this role removes neither the worktree nor its branch.
    let log = project.join(".fgos/runtime/session-rotation/shaper-topic/stop-self.log");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !log.exists() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    std::thread::sleep(std::time::Duration::from_secs(5));
    assert!(log.exists() && worktree.join(".git").exists());
    git(
        &project,
        &[
            "rev-parse",
            "-q",
            "--verify",
            "discussion/ds-abcdefghij-topic",
        ],
    );
    let _ = fs::remove_dir_all(&root);
}

/// The host half of `session hold`: the caller's own lineage, and only for a persona that talks with a person.
#[cfg(unix)]
#[test]
fn a_hold_is_written_on_the_callers_own_lineage_and_a_persona_that_talks_with_nobody_is_refused() {
    let root = scratch("hold");
    let (project, state) = finishing_project(&root);
    let vars = [("FGOS_STATE_ROOT", state.clone())];
    let ask = |persona: &str, args: Value| {
        let run_dir = head_attempt(&root, &project, &project, persona, "topic");
        let request = json!({"id": "h1", "verb": "session hold", "args": args});
        relay_from(&run_dir, &project, &request, &vars).1
    };
    let file = project.join(".fgos/runtime/session-rotation/shaper-topic/hold.json");
    let held = ask("shaper", json!({}));
    assert_eq!(held["data"]["held"], true, "{held}");
    assert!(file.exists());
    let released = ask("shaper", json!({"release": true}));
    assert_eq!(released["data"]["held"], false, "{released}");
    assert!(!file.exists());
    let refused = ask("lead", json!({}));
    assert!(
        refused.to_string().contains("hold-not-conversation"),
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// The words after `--footprint` of a land ticket's argv.
#[cfg(unix)]
fn footprint_of(ticket: &Value) -> &str {
    let argv = ticket["argv"]
        .as_array()
        .unwrap_or_else(|| panic!("no ticket argv in {ticket}"));
    let at = argv.iter().position(|a| a == "--footprint").unwrap();
    argv[at + 1].as_str().unwrap()
}

fn head_of(at: &Path) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn write_at(at: &Path, path: &str, text: &str) {
    let file = at.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

// The vectors own the footprint rules over facts they state; this is the one proof that the host reads those facts
// from the workflows of the main checkout and from git, and that the land takes the directories they resolve to.
#[cfg(unix)]
#[test]
fn a_discussion_branch_lands_what_the_main_checkouts_workflow_allows_and_the_target_does_not_hold()
{
    let root = scratch("land-scope");
    let (project, state) = finishing_project(&root);
    let release = crate::pack_release::Scene::with_pack(true, crate::pack_release::OWN_CODING_PACK);
    let mut vars = vec![("FGOS_STATE_ROOT", state.clone())];
    vars.extend(release.release_vars());
    let shipped = include_str!("../../../domains/coding/workflows/shape.yaml");
    let declared = "land: { scope: [own, \"new:plans/discussions\"] }";
    assert!(shipped.contains(declared));
    let scope = |words: &str| {
        let text = shipped.replace(declared, &format!("land: {{ scope: [{words}] }}"));
        write_at(&project, "domains/coding/workflows/shape.yaml", &text);
        fgos_workflow::definition::compile::compile_fixture(&project).unwrap();
    };
    scope("own, \"new:plans/discussions\"");
    write_at(
        &project,
        "plans/discussions/ds-bbbbbbbbbb-other/DISCUSSION.md",
        "# Other\n",
    );
    write_at(
        &project,
        "plans/261216-0000-own/plan.md",
        "---\ntitle: demo\nstatus: running\nfootprint:\n  - src/**\n---\n\n## Phases\n\n\
         | id | title | depends-on | footprint | wave | status |\n|---|---|---|---|---|---|\n\
         | 1 | one | - | src/** | 1 | running |\n",
    );
    git(&project, &["add", "-A"]);
    git(&project, &["commit", "-qm", "workflows"]);

    let own = "plans/discussions/ds-abcdefghij-topic";
    let branch = "discussion/ds-abcdefghij-topic";
    let worktree = root.join("own");
    git(
        &project,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            branch,
            worktree.to_str().unwrap(),
        ],
    );
    let commit = |paths: &[&str]| {
        for path in paths {
            write_at(&worktree, path, "# Shaped\n");
        }
        git(&worktree, &["add", "-A"]);
        git(&worktree, &["commit", "-qm", "shape"]);
    };
    commit(&[
        &format!("{own}/DISCUSSION.md"),
        "plans/discussions/ds-cccccccccc-one/DISCUSSION.md",
        "plans/discussions/ds-dddddddddd-two/DISCUSSION.md",
    ]);
    let all =
        format!("{own},plans/discussions/ds-cccccccccc-one,plans/discussions/ds-dddddddddd-two");

    let shaper = head_attempt(&root, &project, &worktree, "shaper", "topic");
    let asked = std::cell::Cell::new(0);
    // The relay's refusal, or the settled ticket of a started land.
    let land = |run_dir: &Path| {
        asked.set(asked.get() + 1);
        let id = format!("l{}", asked.get());
        let request = json!({"id": id, "verb": "land", "args": {"branch": branch}});
        let (out, line) = relay_from(run_dir, &project, &request, &vars);
        if line["result"] != "done" {
            assert!(line["code"].is_string(), "{line} {out:?}");
            return line;
        }
        let run = run_dir.file_name().unwrap().to_string_lossy().into_owned();
        let folder = run.strip_prefix("run-").unwrap();
        let file = project.join(format!(".fgos/runtime/head-tickets/{folder}/{id}.json"));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(90);
        loop {
            let ticket: Value = fs::read_to_string(&file)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default();
            if ticket["state"].is_string() && ticket["state"] != "running" {
                return ticket;
            }
            assert!(std::time::Instant::now() < until, "still running: {ticket}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    };

    // A planner's row declares no worktree.
    let planner = head_attempt(&root, &project, &project, "planner", "topic");
    assert_eq!(land(&planner)["code"], "land-branch-lead-only");

    // A scope over what the role writes refuses, though the branch makes nothing there.
    scope("own, \"new:docs\"");
    assert_eq!(land(&shaper)["code"], "land-scope-over-ceiling");

    // The same binary, another `land`; and an unverified compiled file gives the head's own directory only.
    scope("own");
    assert_eq!(footprint_of(&land(&shaper)), own);
    scope("own, \"new:plans/discussions\"");
    let compiled = project.join("domains/coding/compiled.json");
    let good = fs::read_to_string(&compiled).unwrap();
    fs::write(
        &compiled,
        good.replace("new:plans/discussions", "new:plans"),
    )
    .unwrap();
    assert_eq!(footprint_of(&land(&shaper)), own);
    fs::write(&compiled, &good).unwrap();

    // A branch that also edits a discussion the target holds.
    let shaped = head_of(&worktree);
    commit(&["plans/discussions/ds-bbbbbbbbbb-other/DISCUSSION.md"]);
    let refused = land(&shaper);
    assert_eq!(refused["code"], "land-branch-not-own", "{refused}");
    assert!(
        refused.to_string().contains("ds-bbbbbbbbbb-other"),
        "{refused}"
    );
    git(&worktree, &["reset", "-q", "--hard", &shaped]);

    // A directory made on the target after the branch was cut.
    let before = head_of(&project);
    write_at(
        &project,
        "plans/discussions/ds-cccccccccc-one/NOTES.md",
        "# Theirs\n",
    );
    git(&project, &["add", "-A"]);
    git(&project, &["commit", "-qm", "theirs"]);
    let refused = land(&shaper);
    assert_eq!(refused["code"], "land-branch-not-own", "{refused}");
    assert!(
        refused.to_string().contains("ds-cccccccccc-one"),
        "{refused}"
    );
    git(&project, &["reset", "-q", "--keep", &before]);

    // A directory origin already holds, fetched into a main checkout whose own trunk is behind.
    let origin = root.join("origin.git");
    git(&root, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
    git(
        &project,
        &["remote", "add", "origin", origin.to_str().unwrap()],
    );
    write_at(
        &project,
        "plans/discussions/ds-dddddddddd-two/NOTES.md",
        "# Theirs\n",
    );
    git(&project, &["add", "-A"]);
    git(&project, &["commit", "-qm", "theirs on origin"]);
    git(&project, &["push", "-q", "origin", "main"]);
    git(&project, &["reset", "-q", "--keep", &before]);
    let refused = land(&shaper);
    assert_eq!(refused["code"], "land-branch-not-own", "{refused}");
    assert!(
        refused.to_string().contains("ds-dddddddddd-two"),
        "{refused}"
    );
    // The remote's trunk without that commit again: the lands below run against it.
    git(&project, &["push", "-qf", "origin", "main"]);
    // A land needs the remote's default branch, as a clone records it. Recorded only now: before, the refusal above
    // is judged with the main checkout's own trunk as the trunk, behind what origin holds.
    git(&project, &["remote", "set-head", "origin", "main"]);

    // A lead lands its plan's footprint, as before.
    let lead = head_attempt(&root, &project, &project, "lead", "t-261216");
    assert_eq!(footprint_of(&land(&lead)), "src/**");

    let landed = land(&shaper);
    assert_eq!(footprint_of(&landed), all);
    assert_eq!(landed["state"], "done", "{landed}");
    for dir in ["ds-cccccccccc-one", "ds-dddddddddd-two"] {
        let landed = format!("main:plans/discussions/{dir}/DISCUSSION.md");
        git(&project, &["cat-file", "-e", &landed]);
    }
    let _ = fs::remove_dir_all(&root);
}

// ---- a shaper on a row: land and split, on a real repository with a bare origin ---------------------------------

use crate::head_session::{git as run_git, World, ROW};

const PARENT: &str = "ds-bbbbbbbbbb-topic";
const TWO: &str = "ds-cccccccccc-two";
const THREE: &str = "ds-dddddddddd-three";

fn shaper_role() -> String {
    format!("head:shaper-t-{ROW}")
}

/// A shaper on the row of a world, its session standing in the row's worktree.
struct Shaper {
    world: World,
    tree: PathBuf,
    run_dir: PathBuf,
    asked: std::cell::Cell<u32>,
}

impl Shaper {
    fn open(world: World) -> Self {
        let tree = world.open_row(&shaper_role());
        world.hold("shaper", &shaper_role());
        let run_dir = head_attempt_writing(
            &world.root,
            &world.project,
            &tree,
            "shaper",
            &format!("t-{ROW}"),
            &["plans/discussions", "plans/backlog/*"],
        );
        Self {
            world,
            tree,
            run_dir,
            asked: Default::default(),
        }
    }

    /// Writes each `(path, text)` in the worktree and saves them on the head's branch.
    fn save(&self, files: &[(String, String)]) {
        for (path, text) in files {
            write_at(&self.tree, path, text);
        }
        run_git(&self.tree, &["add", "plans"]);
        run_git(&self.tree, &["commit", "-qm", "shape"]);
    }

    /// The relay's refusal, or the settled ticket of a started land.
    fn land(&self) -> Value {
        self.asked.set(self.asked.get() + 1);
        let id = format!("l{}", self.asked.get());
        let branch = format!("discussion/{ROW}");
        let request = json!({"id": id, "verb": "land", "args": {"branch": branch}});
        let (out, line) = relay_from(
            &self.run_dir,
            &self.world.project,
            &request,
            &self.world.vars("shaper"),
        );
        if line["result"] != "done" {
            assert!(line["code"].is_string(), "{line} {out:?}");
            return line;
        }
        let file = self.world.project.join(format!(
            ".fgos/runtime/head-tickets/shaper-t-{ROW}/{id}.json"
        ));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(90);
        loop {
            let ticket: Value = fs::read_to_string(&file)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default();
            if ticket["state"].is_string() && ticket["state"] != "running" {
                return ticket;
            }
            assert!(std::time::Instant::now() < until, "still running: {ticket}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }

    fn landed(&self) -> Value {
        let ticket = self.land();
        assert_eq!(ticket["state"], "done", "{ticket}");
        ticket
    }

    /// Runs a verb of the shaper's own, which its permission row allows without a question to the owner.
    fn verb(&self, argv: &[&str]) -> Value {
        let words: Vec<String> = argv.iter().map(|word| (*word).to_owned()).collect();
        let verdict = fgos_session_host::permissions::decide("shaper", &words).unwrap();
        assert_eq!(
            verdict.decision,
            fgos_session_host::permissions::Decision::Allow,
            "{argv:?}"
        );
        let answer = self.world.ok("shaper", argv);
        answer.get("data").cloned().unwrap_or(answer)
    }

    /// What origin's claims of `PARENT` say under either address form, empty when there is none. A claim taken once
    /// the main checkout holds the directory stands under the directory's name, one taken before under the id.
    fn parent_claim(&self) -> String {
        self.world.holder("ds-bbbbbbbbbb") + &self.world.holder(PARENT)
    }

    /// What main holds at `path`, `None` when it holds nothing there.
    fn on_main(&self, path: &str) -> Option<String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.world.project)
            .args(["show", &format!("main:{path}")])
            .output()
            .unwrap();
        out.status
            .success()
            .then(|| String::from_utf8(out.stdout).unwrap())
    }
}

/// The keeper's record of `item` as `supervisor records` answers in `world`, `None` when it holds none.
fn keeper_record(world: &World, item: &str) -> Option<Value> {
    let answer = world.ok("as-person", &["supervisor", "records", "--json"]);
    let data = answer.get("data").unwrap_or(&answer);
    data["records"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .find(|record| record["item"] == item)
        .cloned()
}

fn discussion_path(dir: &str) -> String {
    format!("plans/discussions/{dir}/DISCUSSION.md")
}

fn discussion_text(row: &str, body: &str) -> String {
    format!("---\nstatus: open\nsource:\n  - {row}\n---\n\n# Topic\n\n{body}\n")
}

// Criterion 1. Why no existing test proves it: the vectors judge the footprint from facts they state; this is the
// whole of one shaper's split over the host's real doors, up to the children standing ready for their own heads.
#[test]
fn a_shaper_on_a_row_splits_its_discussion_into_three_by_one_land_and_the_keeper_opens_a_child_after_its_ceiling(
) {
    let shaper = Shaper::open(World::with_row("split"));
    let full = discussion_text(ROW, "part one\npart two\npart three");
    shaper.save(&[(discussion_path(PARENT), full.clone())]);
    shaper.landed();
    let role = shaper_role();
    assert!(shaper.world.holder("ds-bbbbbbbbbb").contains(&role));
    assert_eq!(shaper.on_main(&discussion_path(PARENT)), Some(full));

    let mut rows = Vec::new();
    for part in ["two", "three"] {
        let input = shaper.world.root.join(format!("{part}.json"));
        let row = json!({
            "title": format!("Part {part}"), "why": "Too large to settle as one.",
            "doneWhen": "The part is settled.", "notes": "Split.", "area": "platform",
        });
        fs::write(&input, row.to_string()).unwrap();
        let input = input.display().to_string();
        let added = shaper.verb(&["backlog", "add", "--input", &input, "--json"]);
        let id = added["id"].as_str().unwrap_or_else(|| panic!("{added}"));
        shaper.verb(&["backlog", "link", id, "--discovered-from", ROW, "--json"]);
        rows.push(id.to_owned());
    }
    let parts = [
        (
            discussion_path(PARENT),
            discussion_text(
                ROW,
                "part one\nparts two and three: see ds-cccccccccc and ds-dddddddddd",
            ),
        ),
        (discussion_path(TWO), discussion_text(&rows[0], "part two")),
        (
            discussion_path(THREE),
            discussion_text(&rows[1], "part three"),
        ),
    ];
    shaper.save(&parts);
    assert_eq!(shaper.on_main(&discussion_path(TWO)), None);
    let ticket = shaper.landed();
    assert_eq!(
        footprint_of(&ticket),
        format!("plans/discussions/{PARENT},plans/discussions/{TWO},plans/discussions/{THREE}"),
        "one land takes all three"
    );
    for (path, text) in &parts {
        assert_eq!(shaper.on_main(path).as_ref(), Some(text), "{path}");
    }

    // The verbs after the land, each repeated as after a stop.
    let child = "discussion:ds-cccccccccc";
    for _ in 0..2 {
        shaper.verb(&["backlog", "set", child, "--status", "open", "--json"]);
        shaper.verb(&[
            "backlog",
            "link",
            &rows[1],
            "--depends-on",
            &rows[0],
            "--json",
        ]);
    }
    assert_eq!(
        keeper_record(&shaper.world, TWO),
        None,
        "a child without a ceiling stays still"
    );
    for _ in 0..2 {
        shaper.verb(&["backlog", "set", &rows[0], "--ceiling", "plan", "--json"]);
    }
    let opened = keeper_record(&shaper.world, TWO).expect("the child's record");
    let head = opened["needs"]["ref"].as_str().unwrap_or_default();
    assert!(
        head.starts_with("head:shaper-t-") && head != role,
        "{opened}"
    );

    let asked = shaper
        .world
        .ok("as-person", &["questions", "--all", "--json"]);
    let asked = asked.get("data").unwrap_or(&asked);
    assert_eq!(asked["questions"], json!([]), "no question was filed");
    let _ = fs::remove_dir_all(&shaper.world.root);
}

// Why no existing test proves it: the scope tests give the relay a trunk already fetched here; this is a directory
// another clone published that only the runner's own fetch brings.
#[test]
fn a_new_directory_another_clone_published_before_the_lands_fetch_is_not_landed_over() {
    let shaper = Shaper::open(World::with_row("unfetched"));
    let second = shaper.world.clone_world("unfetched-second");
    write_at(
        &second.project,
        &format!("plans/discussions/{TWO}/NOTES.md"),
        "# Theirs\n",
    );
    second.publish("theirs");
    shaper.save(&[(discussion_path(TWO), discussion_text(ROW, "mine"))]);
    let main = head_of(&shaper.world.project);
    let ticket = shaper.land();
    assert_eq!(ticket["state"], "failed", "{ticket}");
    let said = ticket.to_string();
    assert!(said.contains("land-branch-not-own"), "{said}");
    assert!(said.contains(TWO), "{said}");
    assert_eq!(head_of(&shaper.world.project), main);
    assert_eq!(
        head_of(&shaper.world.root.join("origin.git")),
        head_of(&second.project)
    );
    let _ = fs::remove_dir_all(&shaper.world.root);
    let _ = fs::remove_dir_all(&second.root);
}

// Why no existing test proves it: what a head on a row owns is read from claims; a directory naming the row is not.
#[test]
fn two_lands_from_a_head_on_a_row_take_its_claimed_discussion_and_never_another_that_names_the_row()
{
    let world = World::with_row("own");
    world.discussion("ds-eeeeeeeeee-theirs");
    let shaper = Shaper::open(world);
    let own = |body: &str| (discussion_path(PARENT), discussion_text(ROW, body));
    shaper.save(&[own("round one")]);
    shaper.landed();
    shaper.save(&[own("round two")]);
    shaper.landed();
    assert_eq!(
        shaper.on_main(&discussion_path(PARENT)),
        Some(own("round two").1)
    );

    // A directory another head made and claimed but has not landed.
    shaper.world.ok(
        "asker",
        &[
            "internal",
            "claim-head",
            "--discussion",
            "ds-ffffffffff-unlanded",
            "--head",
            "head:shaper-t-other",
            "--json",
        ],
    );
    for theirs in ["ds-eeeeeeeeee-theirs", "ds-ffffffffff-unlanded"] {
        let kept = run_git(&shaper.tree, &["rev-parse", "HEAD"]);
        let main = shaper.on_main(&discussion_path(theirs));
        shaper.save(&[(discussion_path(theirs), discussion_text(ROW, "mine now"))]);
        let refused = shaper.land();
        assert_eq!(
            refused["code"], "land-branch-not-own",
            "{theirs}: {refused}"
        );
        assert_eq!(shaper.on_main(&discussion_path(theirs)), main, "{theirs}");
        run_git(&shaper.tree, &["reset", "-q", "--hard", &kept]);
    }
    let _ = fs::remove_dir_all(&shaper.world.root);
}

// Why no existing test proves it: the finish test binds its head by name; a head on a row has only its claims, which
// the door gives back in the write that pauses the discussion.
#[test]
fn a_finish_of_a_head_on_a_row_judges_the_discussion_it_claimed_also_after_the_claim_is_given_back()
{
    let world = World::with_row("own-finish");
    world.discussion("ds-eeeeeeeeee-theirs");
    let shaper = Shaper::open(world);
    let finish = || {
        let request = json!({"id": "f1", "verb": "session finish", "args": {}});
        let (_, line) = relay_from(
            &shaper.run_dir,
            &shaper.world.project,
            &request,
            &shaper.world.vars("shaper"),
        );
        line.to_string()
    };
    let none = finish();
    assert!(none.contains("discussion-not-found"), "{none}");

    let role = shaper_role();
    let claim = [
        "internal",
        "claim-head",
        "--discussion",
        PARENT,
        "--head",
        &role,
        "--json",
    ];
    shaper.world.ok("shaper", &claim);
    shaper.world.discussion("ds-bbbbbbbbbb-topic");
    let own = finish();
    assert!(own.contains("discussion:ds-bbbbbbbbbb is"), "{own}");

    let paused = [
        "backlog",
        "set",
        "discussion:ds-bbbbbbbbbb",
        "--status",
        "paused",
        "--json",
    ];
    shaper.world.ok("shaper", &paused);
    assert_eq!(shaper.world.holder("ds-bbbbbbbbbb"), "");
    let after = finish();
    assert!(!after.contains("discussion-not-found"), "{after}");
    let finished =
        format!("FINISHED {role}: discussion:ds-bbbbbbbbbb is paused, nothing outstanding");
    assert!(after.contains(&finished), "{after}");
    let _ = fs::remove_dir_all(&shaper.world.root);
}

// Why no existing test proves it: a kill after the claim leaves a claim with nothing published; and only a land
// refreshes the branch inside its ticket.
#[test]
fn a_land_after_a_kill_behind_its_claim_uses_that_claim_and_a_conflicting_trunk_leaves_the_merge_open(
) {
    let shaper = Shaper::open(World::with_row("kill"));
    let own = |body: &str| (discussion_path(PARENT), discussion_text(ROW, body));
    shaper.save(&[own("round one")]);
    let role = shaper_role();
    let claim = [
        "internal",
        "claim-head",
        "--discussion",
        PARENT,
        "--head",
        &role,
        "--json",
    ];
    shaper.world.ok("shaper", &claim);
    shaper.landed();

    // Main changes the same lines; the head's next round meets them inside the land.
    let (path, theirs) = own("main's words");
    write_at(&shaper.world.project, &path, &theirs);
    shaper.world.publish("main moved");
    shaper.save(&[own("round two")]);
    let refused = shaper.land();
    let said = refused.to_string();
    assert!(said.contains("land-branch-conflicted"), "{said}");
    assert!(said.contains(&path), "{said}");
    assert_eq!(shaper.on_main(&path), Some(theirs));
    run_git(&shaper.tree, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]);
    assert!(fs::read_to_string(shaper.tree.join(&path))
        .unwrap()
        .contains("<<<<<<<"));

    write_at(&shaper.tree, &path, &own("both").1);
    run_git(&shaper.tree, &["add", "plans"]);
    run_git(&shaper.tree, &["commit", "-qm", "solved"]);
    shaper.landed();
    assert_eq!(shaper.on_main(&path), Some(own("both").1));
    let _ = fs::remove_dir_all(&shaper.world.root);
}

// Why no existing test proves it: the split test lands while its head still holds the claim; a pause or a settle gives
// the claim back in its own write, and the head's last round lands after it.
#[test]
fn the_last_save_of_a_head_on_a_row_after_a_settle_lands_and_holds_the_discussions_claim() {
    let shaper = Shaper::open(World::with_row("last-save"));
    let own = |body: &str| (discussion_path(PARENT), discussion_text(ROW, body));
    shaper.save(&[own("round one")]);
    shaper.landed();
    let settled = [
        "backlog",
        "set",
        "discussion:ds-bbbbbbbbbb",
        "--status",
        "settled",
        "--json",
    ];
    shaper.world.ok("as-person", &settled);
    assert_eq!(shaper.parent_claim(), "");
    shaper.save(&[own("the settled text")]);
    assert_eq!(shaper.landed()["claims"], json!([PARENT]));
    assert_eq!(
        shaper.on_main(&discussion_path(PARENT)),
        Some(own("the settled text").1)
    );
    assert!(shaper.parent_claim().contains(&shaper_role()));
    let _ = fs::remove_dir_all(&shaper.world.root);
}

// Why no existing test proves it: a head on a row is judged here after its own claim is gone and another machine's
// stands in its place.
#[test]
fn a_discussion_a_head_released_and_another_clone_took_is_not_published_by_that_head() {
    let shaper = Shaper::open(World::with_row("taken"));
    let own = |body: &str| (discussion_path(PARENT), discussion_text(ROW, body));
    shaper.save(&[own("round one")]);
    shaper.landed();
    let paused = [
        "backlog",
        "set",
        "discussion:ds-bbbbbbbbbb",
        "--status",
        "paused",
        "--json",
    ];
    shaper.world.ok("shaper", &paused);
    let second = shaper.world.clone_world("taken-second");
    let theirs = [
        "internal",
        "claim-head",
        "--discussion",
        PARENT,
        "--head",
        "head:shaper-t-other",
        "--json",
    ];
    second.ok("shaper", &theirs);
    shaper.save(&[own("after they took it")]);
    let refused = shaper.land();
    assert_eq!(refused["code"], "land-branch-not-own", "{refused}");
    assert_eq!(
        shaper.on_main(&discussion_path(PARENT)),
        Some(own("round one").1)
    );
    let _ = fs::remove_dir_all(&shaper.world.root);
    let _ = fs::remove_dir_all(&second.root);
}

// Why no existing test proves it: the kill test retries with one directory; a claim a dead land left must not stand
// for a discussion the trunk never got.
#[test]
fn a_retry_after_a_land_died_behind_its_claim_still_takes_one_new_discussion_that_names_the_row() {
    let shaper = Shaper::open(World::with_row("retry"));
    shaper.save(&[(discussion_path(PARENT), discussion_text(ROW, "round one"))]);
    let role = shaper_role();
    let claim = [
        "internal",
        "claim-head",
        "--discussion",
        PARENT,
        "--head",
        &role,
        "--json",
    ];
    shaper.world.ok("shaper", &claim);
    shaper.save(&[(discussion_path(TWO), discussion_text(ROW, "a second one"))]);
    let refused = shaper.land();
    assert_eq!(refused["code"], "land-row-discussion-several", "{refused}");
    assert_eq!(shaper.on_main(&discussion_path(PARENT)), None);
    assert_eq!(shaper.on_main(&discussion_path(TWO)), None);
    let _ = fs::remove_dir_all(&shaper.world.root);
}

// Why no existing test proves it: the route tests hand the router its facts; this is the keeper reading the owner's
// recorded intent off the row and recording the head it would start.
#[test]
fn the_keeper_records_that_a_row_the_owner_wants_discussed_needs_a_shaper_and_no_discovery() {
    let world = World::with_row("intent");
    world.ok_as_owner(&["backlog", "set", ROW, "--intent", "discuss", "--json"]);
    world.ok(
        "as-person",
        &["backlog", "set", ROW, "--ceiling", "plan", "--json"],
    );
    let record = keeper_record(&world, ROW).expect("the row's record");
    assert_eq!(record["needs"]["kind"], "role", "{record}");
    let head = record["needs"]["ref"].as_str().unwrap_or_default();
    assert!(head.starts_with("head:shaper-t-"), "{record}");
    assert!(
        record.to_string().contains("intent"),
        "the record carries the router's reason: {record}"
    );
    assert!(!record.to_string().contains("discover"), "{record}");
    let _ = fs::remove_dir_all(&world.root);
}

// Why no existing test proves it: the form test hands the keeper a claim; this is a second machine reading it from
// the one origin its clone shares.
#[test]
fn a_second_clones_keeper_starts_no_shaper_on_a_discussion_the_first_machine_claims() {
    let shaper = Shaper::open(World::with_row("clones"));
    shaper.save(&[(discussion_path(PARENT), discussion_text(ROW, "round one"))]);
    shaper.landed();
    let second = shaper.world.clone_world("clones-second");
    let row = format!("plans/backlog/{ROW}-a-row.md");
    second.ok("as-person", &["backlog", "import", &row, "--json"]);
    for world in [&shaper.world, &second] {
        world.ok(
            "as-person",
            &["backlog", "set", ROW, "--ceiling", "plan", "--json"],
        );
        world.ok(
            "as-person",
            &[
                "backlog",
                "set",
                "discussion:ds-bbbbbbbbbb",
                "--status",
                "open",
                "--json",
            ],
        );
    }
    let first = keeper_record(&shaper.world, PARENT).expect("the first machine's record");
    assert_eq!(first["needs"]["ref"], shaper_role(), "{first}");
    let other = keeper_record(&second, PARENT).expect("the second machine's record");
    assert!(other["needs"].is_null(), "{other}");
    assert!(other.to_string().contains("held-other-machine"), "{other}");
    let _ = fs::remove_dir_all(&shaper.world.root);
    let _ = fs::remove_dir_all(&second.root);
}

impl Shaper {
    /// The ticket `id` of a land as the relay leaves it, carrying the discussion's claim and naming no runner yet,
    /// after its runner ran.
    fn run_land_ticket(&self, id: &str) -> Value {
        let file = self.world.project.join(format!(
            ".fgos/runtime/head-tickets/shaper-t-{ROW}/{id}.json"
        ));
        let ticket = json!({
            "id": id, "verb": "land", "state": "running", "runner": null,
            "startedAt": "2026-12-29T00:00:00Z", "hostBin": fgos_bin(), "cwd": self.world.project,
            "argv": ["land", "--json", "--branch", format!("discussion/{ROW}"),
                "--footprint", format!("plans/discussions/{PARENT}")],
            "claims": [PARENT],
        });
        fs::write(&file, ticket.to_string()).unwrap();
        Command::new(fgos_bin())
            .args(["internal", "head-ticket", "--ticket"])
            .arg(&file)
            .current_dir(&self.world.project)
            .envs(self.world.vars("shaper"))
            .output()
            .unwrap();
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap()
    }
}

// Why no existing test proves it: the land tests run relay and runner back to back; a keeper pass can give the claim
// back between the two, and another clone can take it then.
#[test]
fn a_lands_runner_takes_the_given_back_claim_again_and_publishes_nothing_when_another_holds_it() {
    let shaper = Shaper::open(World::with_row("runner"));
    let own = |body: &str| (discussion_path(PARENT), discussion_text(ROW, body));
    shaper.save(&[own("round one")]);
    shaper.landed();
    let give_back = [
        "backlog",
        "set",
        "discussion:ds-bbbbbbbbbb",
        "--status",
        "paused",
        "--json",
    ];
    shaper.world.ok("shaper", &give_back);
    assert_eq!(shaper.parent_claim(), "");
    shaper.save(&[own("round two")]);
    let ticket = shaper.run_land_ticket("r1");
    assert_eq!(ticket["state"], "done", "{ticket}");
    assert_eq!(
        shaper.on_main(&discussion_path(PARENT)),
        Some(own("round two").1)
    );
    assert!(shaper.parent_claim().contains(&shaper_role()));

    shaper.world.ok("shaper", &give_back);
    let second = shaper.world.clone_world("runner-second");
    let theirs = [
        "internal",
        "claim-head",
        "--discussion",
        PARENT,
        "--head",
        "head:shaper-t-other",
        "--json",
    ];
    second.ok("shaper", &theirs);
    shaper.save(&[own("after they took it")]);
    let ticket = shaper.run_land_ticket("r2");
    assert_eq!(ticket["state"], "failed", "{ticket}");
    assert!(ticket.to_string().contains("was not claimed"), "{ticket}");
    assert_eq!(
        shaper.on_main(&discussion_path(PARENT)),
        Some(own("round two").1)
    );
    let _ = fs::remove_dir_all(&shaper.world.root);
    let _ = fs::remove_dir_all(&second.root);
}

// Why no existing test proves it: the land tests run a real land, which needs a session outside any seat, and none
// states the refs a land can leave: the local trunk ahead of the tracking ref. Only the refs are judged here, so it
// holds whether or not the land itself may run.
#[test]
fn a_heads_next_land_is_not_refused_for_what_it_landed_while_the_tracking_ref_is_behind_the_local_trunk(
) {
    let shaper = Shaper::open(World::with_row("behind"));
    let own = |body: &str| (discussion_path(PARENT), discussion_text(ROW, body));
    let role = shaper_role();
    let claim = [
        "internal",
        "claim-head",
        "--discussion",
        PARENT,
        "--head",
        &role,
        "--json",
    ];
    shaper.world.ok("shaper", &claim);
    shaper.save(&[
        own("round one"),
        (
            discussion_path(TWO),
            discussion_text("p-bbbbbbbbbb", "a part"),
        ),
    ]);
    // What a land of round one leaves: local main and origin hold it, the tracking ref does not yet.
    let project = &shaper.world.project;
    let before = head_of(project);
    let branch = format!("discussion/{ROW}");
    run_git(
        project,
        &["merge", "-q", "--no-ff", "-m", "landed", &branch],
    );
    run_git(project, &["push", "-q", "origin", "main"]);
    run_git(
        project,
        &["update-ref", "refs/remotes/origin/main", &before],
    );

    shaper.save(&[own("round two")]);
    let ticket = shaper.land();
    assert_eq!(
        footprint_of(&ticket),
        format!("plans/discussions/{PARENT}"),
        "{ticket}"
    );
    assert_eq!(ticket["newDirs"], json!([]), "{ticket}");
    assert_ne!(ticket["code"], "land-branch-not-own", "{ticket}");
    let _ = fs::remove_dir_all(&shaper.world.root);
}

// Why no existing test proves it: every other claim test has the coding domain alone; the claim door asks only the
// discussion's domain whether a persona shapes it.
#[test]
fn another_domains_planner_that_takes_open_discussions_leaves_a_coding_planners_claim_as_it_was() {
    let world = World::with_row("domains");
    let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let second = world.project.join("domains/second");
    fs::create_dir_all(second.join("task-specs")).unwrap();
    for entry in fs::read_dir(payload.join("domains/coding/task-specs")).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            fs::copy(
                entry.path(),
                second.join("task-specs").join(entry.file_name()),
            )
            .unwrap();
        }
    }
    let review = include_str!("../../../domains/coding/workflows/shape.yaml")
        .replace("id: coding/shape", "id: second/review")
        .replace("ref: shaper", "ref: planner");
    write_at(&second, "workflows/review.yaml", &review);
    // Its own registry: the coding one's roles, and a route table that names its own workflow.
    let (roles, _) = include_str!("../../../domains/coding/registry.yaml")
        .split_once("workflowFor:")
        .unwrap();
    let registry = format!(
        "{}workflowFor:\n  \"*\":\n    \"discussion:open\": {{ should: second/review, reason: r }}\n",
        roles.replace("defaultWorkflow: discover", "defaultWorkflow: review")
    );
    write_at(&second, "registry.yaml", &registry);
    fgos_workflow::definition::compile::compile_fixture(&world.project).unwrap();
    let catalog =
        fgos_workflow::definition::workflow_catalog(Some(&world.project), &payload, None).unwrap();
    let held = catalog.iter().find(|entry| entry.id == "second/review");
    assert!(
        held.is_some_and(|entry| entry.refusal.is_none()),
        "{:?}",
        held.map(|entry| &entry.refusal)
    );
    world.discussion(PARENT);
    let settled = [
        "backlog",
        "set",
        "discussion:ds-bbbbbbbbbb",
        "--status",
        "settled",
        "--json",
    ];
    world.ok("as-person", &settled);
    let claim = [
        "internal",
        "claim-head",
        "--discussion",
        PARENT,
        "--head",
        "head:planner-t-topic",
        "--json",
    ];
    assert_eq!(world.ok("asker", &claim)["claim"], "claimed");
    let _ = fs::remove_dir_all(&world.root);
}

// Criteria 12 and 13. Why no existing test proves it: every other discussion here is recorded once main holds it; this
// one is on record from its branch, read by a second machine, approved there and landed once.
#[test]
fn new_discussion_on_record_is_read_by_the_other_machine_approved_on_its_branch_and_finished() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: new_discussion_on_record: running under the fgOS gate");
        return;
    }
    let shaper = Shaper::open(World::with_row("on-record"));
    let path = discussion_path(PARENT);
    let role = shaper_role();
    let second = shaper.world.clone_world("on-record-second");
    // As a real project does: the question view a head writes beside its branch is no work of the branch.
    write_at(&shaper.world.project, ".git/info/exclude", ".fgos/cache/\n");
    shaper.save(&[(path.clone(), discussion_text(ROW, "one criterion"))]);

    let address = format!("discussion:{PARENT}");
    shaper.verb(&["backlog", "set", &address, "--status", "open", "--json"]);
    let source = [
        "backlog",
        "link",
        ROW,
        "--source",
        "discussion:ds-bbbbbbbbbb",
        "--json",
    ];
    shaper.verb(&source);
    shaper.verb(&["backlog", "claim", &address, "--holder", &role, "--json"]);

    shaper.world.sync_record();
    second.sync_record();
    assert!(!second.project.join(&path).exists());
    let read = |id: &str| {
        let shown = second.ok("as-person", &["backlog", "show", id, "--json"]);
        shown.get("data").unwrap_or(&shown).to_string()
    };
    let facts = read("discussion:ds-bbbbbbbbbb");
    assert!(facts.contains(r#""open""#), "{facts}");
    assert!(facts.contains(&role), "{facts}");
    let row = read(ROW);
    assert!(row.contains("discussion:ds-bbbbbbbbbb"), "{row}");

    // The approval is asked on the branch, before main holds the discussion, through the head's own question route.
    let option =
        |label: &str| json!({"label": label, "does": "d", "gain": "g", "harm": "h", "cost": "c"});
    let mut approve = option("Approve");
    approve["recommended"] = json!(true);
    let question = json!({
        "stage": "approve-end-state",
        "headline": "Approve the discussion?",
        "blocks": "the settle",
        "parts": {
            "what": "it is ready",
            "cause": "every point is settled",
            "options": [approve, option("Keep open")],
            "recommendation": "Approve",
            "default": "The discussion stays open.",
            "scope": {"allows": "settling it", "forbids": "anything else"},
        },
    });
    let args = json!({"input": question, "ref": "discussion:topic#Q1"});
    let request = json!({"v": 1, "verb": "questions ask", "args": args}).to_string();
    let run_dir = shaper.run_dir.display().to_string();
    let ask = ["internal", "head-questions", "--run-dir", &run_dir];
    let asked = shaper.world.run_with("shaper", &ask, Some(&request));
    let line: Value = serde_json::from_slice(&asked.stdout).unwrap();
    let id = line["data"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{line}"))
        .to_owned();
    shaper
        .world
        .ok_as_owner(&["questions", "answer", &id, "--option", "A", "--json"]);
    shaper.world.ok("shaper", &["questions", "ack", &id]);
    shaper.landed();
    let settle = [
        "backlog",
        "set",
        "discussion:ds-bbbbbbbbbb",
        "--status",
        "settled",
        "--json",
    ];
    shaper.world.ok("shaper", &settle);

    // No checkpoint ran: the landed, approved discussion is done as it stands.
    let request = json!({"id": "f1", "verb": "session finish", "args": {}});
    let (_, line) = relay_from(
        &shaper.run_dir,
        &shaper.world.project,
        &request,
        &shaper.world.vars("shaper"),
    );
    let finished =
        format!("FINISHED {role}: discussion:ds-bbbbbbbbbb is settled, nothing outstanding");
    assert!(line.to_string().contains(&finished), "{line}");
    let _ = fs::remove_dir_all(&second.root);
    let _ = fs::remove_dir_all(&shaper.world.root);
}
