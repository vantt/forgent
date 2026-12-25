//! `fgos hook mailbox-sync`, the detached child of the mailbox hook and the
//! scheduler's `mailbox-sync` job: it seals the clone's open streams and pushes
//! them and ends with status 0 whatever it was pointed at, silent unless the
//! call is malformed or something failed. The hook's schedule is proved with
//! the hook; the Event Store's own sync is proved by the store.
#![cfg(unix)]

use fgos_event_store::{
    append::{append, AppendRequest, EventInput},
    layout::{Layout, StreamId},
    registry::Registry,
};
use fgos_git::{GitDriver, ResolveRepo};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn private_dir(path: &Path) {
    fs::create_dir_all(path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

/// The built binary in `dir`, on this test's own machine state.
fn host(state: &Path, dir: &Path) -> Command {
    let home = state.with_extension("home");
    fs::create_dir_all(&home).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgos"));
    command
        .env("FGOS_STATE_ROOT", state)
        .env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .current_dir(dir);
    command
}

fn child(state: &Path, dir: &Path) -> Output {
    host(state, dir)
        .args(["hook", "mailbox-sync", "--dir"])
        .arg(dir)
        .args(["--remote", "origin"])
        .output()
        .unwrap()
}

/// The argv of the built-in `mailbox-sync` row of `core/config-standard/scheduler.yaml`, run as the
/// scheduler runs it: the host binary for `fgos`, in the project's root.
fn scheduled_job(state: &Path, root: &Path) -> Output {
    let (schemas, _) = fgos_config::schema::Schemas::bundled().unwrap();
    let standard = fgos_config::standard::Standard::bundled(&schemas).unwrap();
    let argv: Vec<String> = standard
        .value()
        .pointer("/scheduler/builtinJobs")
        .and_then(serde_json::Value::as_array)
        .unwrap()
        .iter()
        .find(|row| row["name"] == "mailbox-sync")
        .unwrap()["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(argv[0], "fgos");
    host(state, root).args(&argv[1..]).output().unwrap()
}

/// A clone of a migrated project holding one unsealed mailbox event, with cross-machine mail off.
struct Scene {
    world: PathBuf,
    remote: PathBuf,
    state: PathBuf,
    root: PathBuf,
}

impl Scene {
    fn turn_cross_machine_on(&self) {
        fs::write(
            self.root.join(".fgos/config.json"),
            r#"{"mailbox":{"crossMachine":{"enabled":true}}}"#,
        )
        .unwrap();
    }

    fn pushed(&self) -> String {
        git(&self.remote, &["for-each-ref", "refs/fgos/"])
    }
}

fn scene(name: &str) -> Scene {
    let world = fgos_process::test_support::temp_dir().join(format!(
        "fgos_test_mailbox_sync_child_{name}_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&world);
    private_dir(&world);
    let remote = world.join("remote.git");
    git(&world, &["init", "--bare", "-q", remote.to_str().unwrap()]);
    let state = world.join("state");
    private_dir(&state);
    fs::write(state.join("machine-id"), "alpha-aaaaaa\n").unwrap();

    // A clone of a migrated project: the `.fgos/events` fence is there and the fetch mapping is set.
    let root = world.join("alpha");
    git(
        &world,
        &[
            "clone",
            "-q",
            remote.to_str().unwrap(),
            root.to_str().unwrap(),
        ],
    );
    private_dir(&root);
    fs::create_dir_all(root.join(".fgos")).unwrap();
    fs::write(
        root.join(".fgos/project.json"),
        r#"{"v":1,"projectId":"0123456789abcdef0123456789abcdef","handle":"demo","createdAt":"2026-10-24T00:00:00.000Z"}"#,
    )
    .unwrap();
    let fence = root.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
    )
    .unwrap();
    fs::write(root.join(".fgos/events"), "fence\n").unwrap();
    let driver = GitDriver::new(&world).unwrap();
    let repo = match driver.resolve_repo(&root, &root).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("a clone is a repository"),
    };
    let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
    fs::create_dir_all(layout.root.join("locks")).unwrap();
    for dir in [layout.common_dir.join("fgos"), layout.root.join("locks")] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fgos_git::RepositoryConfig::ensure_fetch_mapping(
        &driver,
        &repo,
        "origin",
        &fgos_git::publication_fetch_mappings("origin").unwrap(),
        "test-mapping-setup",
    )
    .unwrap();

    // One mailbox event, appended and not sealed: nothing can reach the remote until a sync seals it.
    let stream = StreamId::parse("project:mailbox").unwrap();
    let event = EventInput {
        event_type: "mailbox.message-sent".to_owned(),
        schema_version: 1,
        payload: serde_json::json!({ "v": 1, "id": "m1" }),
        ts: "2026-10-29T00:00:00.000Z".to_owned(),
    };
    append(
        &layout,
        &Registry::shipped().unwrap(),
        AppendRequest {
            stream: &stream,
            events: &[event],
            cursor: &Default::default(),
            writer: "test",
            machine: "alpha-aaaaaa",
            held_ranks: &[],
        },
    )
    .unwrap();
    let scene = Scene {
        world,
        remote,
        state,
        root,
    };
    assert_eq!(
        scene.pushed(),
        "",
        "nothing is pushed before the child runs"
    );
    scene
}

#[test]
fn the_sync_child_pushes_an_unsealed_mailbox_event_and_stays_silent() {
    let scene = scene("named");

    // Cross-machine mail is off by default: the child does nothing, whoever started it.
    let out = child(&scene.state, &scene.root);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        scene.pushed(),
        "",
        "a project that did not turn cross-machine mail on pushes nothing"
    );

    scene.turn_cross_machine_on();
    let out = child(&scene.state, &scene.root);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty() && out.stderr.is_empty(),
        "a successful child prints nothing"
    );
    let refs = scene.pushed();
    assert!(
        refs.contains("alpha-aaaaaa"),
        "the sealed mailbox stream reached the remote: {refs:?}"
    );
    let _ = fs::remove_dir_all(&scene.world);
}

/// The wiring between the job table and the child: the test above names the project and the remote
/// by flags, which the job row cannot.
#[test]
fn the_scheduled_sync_job_pushes_an_unsealed_event_from_the_project_root() {
    let scene = scene("job");
    scene.turn_cross_machine_on();
    let out = scheduled_job(&scene.state, &scene.root);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        out.stdout.is_empty() && out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let refs = scene.pushed();
    assert!(
        refs.contains("alpha-aaaaaa"),
        "the sealed mailbox stream reached the remote: {refs:?}"
    );
    let _ = fs::remove_dir_all(&scene.world);
}

/// The pulse only asks whether the job's lock is held, so the job must take it itself.
#[test]
fn a_scheduled_sync_does_no_work_while_another_still_runs() {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};

    let scene = scene("busy");
    scene.turn_cross_machine_on();
    let job = Resource::new(
        "scheduler-job:mailbox-sync",
        scene
            .root
            .join(".fgos/locks/scheduler-job-mailbox-sync.lock"),
    );
    let Acquire::Acquired(running) = acquire(&job, Mode::Ex, Wait::Try, 0) else {
        panic!("the job lock is free");
    };
    let out = scheduled_job(&scene.state, &scene.root);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        out.stdout.is_empty() && out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(scene.pushed(), "", "a second run pushes nothing");
    drop(running);
    scheduled_job(&scene.state, &scene.root);
    assert!(scene.pushed().contains("alpha-aaaaaa"));
    let _ = fs::remove_dir_all(&scene.world);
}

#[test]
fn the_sync_child_ends_with_status_zero_silent_outside_a_repository_and_says_why_on_a_bad_flag() {
    let world: PathBuf = fgos_process::test_support::temp_dir().join(format!(
        "fgos_test_mailbox_sync_child_none_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&world);
    private_dir(&world);
    let state = world.join("state");
    private_dir(&state);
    fs::write(state.join("machine-id"), "alpha-aaaaaa\n").unwrap();
    let plain = world.join("plain");
    private_dir(&plain);
    let out = child(&state, &plain);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
    let out = host(&state, &plain)
        .args(["hook", "mailbox-sync", "--bogus"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "mailbox-sync: expected no arguments, or `--dir <project> --remote <name>`\n"
    );
    let _ = fs::remove_dir_all(&world);
}
