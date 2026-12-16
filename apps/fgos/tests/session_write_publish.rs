//! A confined head's `session write` through the real door: the run supervisor's request socket served from an
//! envelope, filled with the host's own publisher (the paths land, `wiring/session_write_publish.rs`, compiled here
//! from its source), against a real repository with a bare remote. The order of the checks and the reply shapes are
//! owned by `packages/run-supervisor/rust/tests/head_request.rs` with stub ports; this file proves what only the real
//! composition can: the land's fast-forward, scoped commit and non-forced push.
// The land refusal is a large enum owned by the land door; the proofs return it as it is.
#![allow(
    clippy::result_large_err,
    clippy::type_complexity,
    clippy::duplicated_attributes
)]
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/authority_model_dir.rs"]
mod authority_model_dir;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_checkpoint.rs"]
mod backlog_checkpoint;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_door.rs"]
mod backlog_door;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_host.rs"]
mod backlog_host;
#[allow(dead_code)]
#[path = "../src/wiring/event_store_clone.rs"]
mod event_store_clone;
#[allow(dead_code)]
#[path = "../src/wiring/identity_log.rs"]
mod identity_log;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;
#[allow(dead_code)]
#[path = "../src/wiring/session_write_publish.rs"]
mod session_write_publish;

use fgos_run_supervisor::go_channel::read_frame;
use fgos_run_supervisor::head_request::HeadRequests;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const ROLE: &str = "head:secretary-x";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A repository on `trunk` with a bare remote and a second clone, the state root and home of the process, and the
/// head's request socket served from its envelope.
struct Scene {
    root: PathBuf,
    project: PathBuf,
    remote: PathBuf,
    other: PathBuf,
    socket: PathBuf,
    stop: Arc<AtomicBool>,
    pump: Option<std::thread::JoinHandle<()>>,
}

impl Scene {
    fn new() -> Self {
        let root = fs::canonicalize({
            let root = std::env::temp_dir()
                .join(format!("fgos-session-write-publish-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("home")).unwrap();
            fs::create_dir_all(root.join("state")).unwrap();
            root
        })
        .unwrap();
        let (project, remote, other) = (
            root.join("project"),
            root.join("remote.git"),
            root.join("other"),
        );
        git(
            &root,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=trunk",
                "remote.git",
            ],
        );
        git(&root, &["init", "-q", "--initial-branch=trunk", "project"]);
        git(&project, &["config", "user.name", "Fixture"]);
        git(
            &project,
            &["config", "user.email", "fixture@example.invalid"],
        );
        git(&project, &["config", "fgos.machineid", "m-test"]);
        fs::create_dir_all(project.join("docs")).unwrap();
        fs::create_dir_all(project.join("plans")).unwrap();
        fs::write(project.join("plans/backlog.md"), "old\n").unwrap();
        fs::write(project.join("docs/note.md"), "old\n").unwrap();
        fs::write(project.join("docs/other.md"), "keep\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-qm", "base"]);
        git(
            &project,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        git(&project, &["push", "-q", "-u", "origin", "trunk"]);
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        for dir in [root.join("state"), project.join(".git")] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        git(&root, &["clone", "-q", remote.to_str().unwrap(), "other"]);
        git(&other, &["config", "user.name", "Other"]);
        git(&other, &["config", "user.email", "other@example.invalid"]);
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        // The host's own state root and home, as its supervisor process reads them.
        std::env::set_var("FGOS_STATE_ROOT", root.join("state"));
        std::env::set_var("HOME", root.join("home"));

        let pid = std::process::id();
        let head = fgos_identity::HeadRef {
            pid,
            start_time: fgos_process::facts::identity_of(fgos_process::ProcId(pid))
                .unwrap()
                .start_time,
        };
        let key = fgos_identity::WriterKey {
            source: "FGOS_SESSION_ID",
            value: "att-own",
        };
        fgos_identity::directory::register_writer(
            &root.join("state"),
            None,
            &key,
            &head,
            &[ROLE.to_owned()],
            false,
            None,
        )
        .unwrap();
        let run_dir = root.join("run");
        fs::create_dir_all(&run_dir).unwrap();
        let socket = root.join("req.sock");
        let envelope = json!({
            "hostBin": "/bin/false",
            "cwd": project,
            "identity": {"writerId": "att-own"},
            "session": {"role": ROLE, "verbs": ["session write"], "writes": ["docs/note.md", "plans/backlog/*"],
                        "requestSocketPath": socket},
            "steps": [{"stepId": "finalize-home", "env": {}}]
        });
        let (path, server) = HeadRequests::from_envelope(
            &envelope,
            &run_dir,
            &root.join("state"),
            &session_write_publish::publisher(),
        )
        .unwrap()
        .expect("a socket");
        server.set_gate(head);
        let listener = UnixListener::bind(&path).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let pump = std::thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                server.poll(&listener);
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        let scene = Scene {
            root,
            project,
            remote,
            other,
            socket,
            stop,
            pump: Some(pump),
        };
        scene
    }

    /// One `session write` request over the socket.
    fn write(&self, path: &str, content: &str) -> Value {
        self.request(json!({"path": path, "content": content}))
    }

    /// A `session write` that names the blob id of the content its writer read.
    fn write_based(&self, path: &str, content: &str, base: &str) -> Value {
        self.request(json!({"path": path, "content": content, "base": base}))
    }

    fn request(&self, args: Value) -> Value {
        let body = serde_json::to_vec(
            &json!({"type": "REQUEST", "id": "w1", "verb": "session write", "args": args}),
        )
        .unwrap();
        let mut stream = UnixStream::connect(&self.socket).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(120)))
            .unwrap();
        stream
            .write_all(&(body.len() as u32).to_be_bytes())
            .unwrap();
        stream.write_all(&body).unwrap();
        read_frame(&mut stream).expect("a REPLY frame")
    }

    fn remote_tip(&self) -> String {
        git(&self.remote, &["rev-parse", "refs/heads/trunk"])
    }

    /// The remote's trunk moved from the other clone.
    fn move_remote(&self, file: &str) {
        git(&self.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
        fs::write(self.other.join(file), "moved\n").unwrap();
        git(&self.other, &["add", "."]);
        git(&self.other, &["commit", "-qm", "moved"]);
        git(&self.other, &["push", "-q", "origin", "trunk"]);
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(pump) = self.pump.take() {
            let _ = pump.join();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct RestorePermissions {
    path: PathBuf,
    permissions: fs::Permissions,
}

impl Drop for RestorePermissions {
    fn drop(&mut self) {
        fs::set_permissions(&self.path, self.permissions.clone()).unwrap();
    }
}

/// A fresh supervisor process must probe Git even when its prepared state-root directory is read-only.
/// The existing scene cannot prove this: the Git floor is cached once per process, and another test can warm it.
#[test]
fn a_write_with_a_read_only_prepared_state_root_probes_git_and_publishes() {
    const CHILD: &str = "FGOS_TEST_READ_ONLY_PUBLISH";
    if std::env::var_os(CHILD).is_none() {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "a_write_with_a_read_only_prepared_state_root_probes_git_and_publishes",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        return;
    }
    let scene = Scene::new();
    let state = scene.root.join("state");
    fgos_git::GitDriver::new(&state).unwrap(); // Prepare hooks, but do not warm the floor verdict.
    fs::create_dir_all(state.join("locks")).unwrap();
    let restore = RestorePermissions {
        path: state.clone(),
        permissions: fs::metadata(&state).unwrap().permissions(),
    };
    fs::set_permissions(&state, fs::Permissions::from_mode(0o500)).unwrap();
    // Prove the fallback is needed, while state/locks remains writable for publication.
    assert_eq!(
        fs::create_dir(state.join("scratch-denied"))
            .unwrap_err()
            .raw_os_error(),
        Some(libc::EACCES)
    );
    fs::write(state.join("locks/writable"), "lock storage is writable").unwrap();
    assert!(
        !state.join("git-floor-verdict.json").exists(),
        "a cold persistent cache"
    );
    let reply = scene.write("docs/note.md", "published with a cold floor\n");
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"]["commit"], scene.remote_tip());
    assert!(
        !state.join("git-floor-verdict.json").exists(),
        "temp scratch is process-only"
    );
    drop(restore);
}

/// Holds the project's merge slot for `refs/heads/trunk`, as a running land does through its gates, for `hold`.
/// Returns the act's result with the instant the slot was released and the instant the act returned.
fn with_merge_slot_held<T>(
    scene: &Scene,
    hold: Duration,
    act: impl FnOnce() -> T,
) -> (T, std::time::Instant, std::time::Instant) {
    use std::sync::mpsc::channel;
    use std::time::Instant;
    let (held_tx, held_rx) = channel();
    std::thread::scope(|scope| {
        let holder = scope.spawn(|| {
            let (driver, repo) = fgos_git::GitDriver::open_at(&scene.project)
                .unwrap()
                .expect("the scene is a repository");
            let dest = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
            let slot = driver.acquire_merge_slot(&repo, &dest, 5_000).unwrap();
            held_tx.send(()).unwrap();
            std::thread::sleep(hold);
            let released = Instant::now();
            drop(slot);
            released
        });
        held_rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the helper took the merge slot");
        let result = act();
        let returned = Instant::now();
        (result, holder.join().unwrap(), returned)
    })
}

/// A catch-up through the real publisher whose merge slot another land holds for longer than the old five-second wait
/// waits for it and succeeds once it is released, so a write is not refused for contention that ends inside the land
/// door's busy ceiling. Runs in its own process: the scene sets process-wide
/// state, so a second scene in the same binary would race the first.
#[test]
fn a_catch_up_whose_merge_slot_is_held_briefly_waits_and_succeeds_once_it_is_released() {
    const CHILD: &str = "FGOS_TEST_CATCH_UP_SLOT_WAIT";
    if std::env::var_os(CHILD).is_none() {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "a_catch_up_whose_merge_slot_is_held_briefly_waits_and_succeeds_once_it_is_released",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        return;
    }
    let scene = Scene::new();
    scene.move_remote("waited-for.md");
    // A head's session write answers busy after its short wait, long before the land door's ceiling, so the
    // head's ticket (not an inline wait its client would give up on) owns the long wait.
    let (head, released, returned) =
        with_merge_slot_held(&scene, Duration::from_millis(7_000), || {
            (session_write_publish::publisher().catch_up)(&scene.project, "att-own")
        });
    assert!(head.is_err(), "the head's catch-up answers busy");
    assert!(
        returned < released,
        "the head's catch-up did not wait out a slot held past its short wait"
    );
    // The backlog-add publisher waits the land door's busy ceiling and succeeds once the slot is released.
    let (result, released, returned) =
        with_merge_slot_held(&scene, Duration::from_millis(6_000), || {
            (session_write_publish::publisher_waiting(fgos_holder_lock::BUSY_CEILING_MS).catch_up)(
                &scene.project,
                "att-own",
            )
        });
    result.expect("the catch-up waits for the held slot instead of answering busy");
    assert!(
        returned >= released,
        "the catch-up returned while the merge slot was held"
    );
    assert!(
        scene.project.join("waited-for.md").exists(),
        "the main checkout caught up after the wait"
    );
    assert_eq!(
        git(&scene.project, &["rev-parse", "HEAD"]),
        scene.remote_tip()
    );
}

#[test]
fn land_config_reads_gates_with_and_without_when_and_a_regenerate() {
    let config = json!({"land": {
        "gates": [{"run": "true"}, {"run": "make", "when": ["docs/**"]}],
        "regenerate": {"run": "gen", "files": ["a.json"]},
    }});
    let read = session_write_publish::land_config_of(&config).unwrap();
    assert_eq!(read.gates.len(), 2);
    assert!(read.gates[0].when.is_empty());
    assert_eq!(read.gates[1].when, vec!["docs/**".to_owned()]);
    assert_eq!(read.regenerate.unwrap().files, vec!["a.json".to_owned()]);
    assert!(
        session_write_publish::land_config_of(&json!({"land": {"gates": [{"when": []}]}})).is_err()
    );
}

/// A write based on a blob a newer remote commit replaced is refused and the newer content survives; the current
/// blob id is accepted. (A step of the scene's one scenario: the scene holds process-wide state, so only one runs.)
fn a_stale_base_is_refused_and_the_current_one_written(scene: &Scene) {
    let read = git(&scene.project, &["hash-object", "docs/note.md"]);

    // A newer row lands on the remote after the writer read the file.
    git(
        &scene.other,
        &["pull", "-q", "--ff-only", "origin", "trunk"],
    );
    fs::write(scene.other.join("docs/note.md"), "old\nnewer row\n").unwrap();
    git(&scene.other, &["commit", "-qam", "newer row"]);
    git(&scene.other, &["push", "-q", "origin", "trunk"]);
    let tip = scene.remote_tip();

    let reply = scene.write_based("docs/note.md", "stale edit\n", &read);
    assert_eq!(reply["code"], "write-base-stale", "{reply}");
    assert_eq!(
        fs::read_to_string(scene.project.join("docs/note.md")).unwrap(),
        "old\nnewer row\n"
    );
    assert_eq!(scene.remote_tip(), tip, "nothing was published");

    // Re-read, same edit on the new content: the current blob id is accepted.
    let current = git(&scene.project, &["hash-object", "docs/note.md"]);
    let reply = scene.write_based("docs/note.md", "old\nnewer row\nmine\n", &current);
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"]["commit"], scene.remote_tip());
}

/// Holds the project's worktree-admin lock, as another live Git writer does, until dropped.
fn hold_worktree_admin(scene: &Scene) -> fgos_holder_lock::LockScope<'static> {
    let mut holder = fgos_holder_lock::LockScope::seeded(vec![]).unwrap();
    let params = std::collections::BTreeMap::from([(
        "fgosDir".to_string(),
        scene.project.join(".fgos").to_string_lossy().into_owned(),
    )]);
    holder
        .acquire("worktree-admin", &params, fgos_holder_lock::Wait::Ms(0))
        .unwrap();
    holder
}

/// One publisher attempt against a held worktree-admin lock refuses before the target moves.
/// The socket's head_request proof now owns retry scheduling; this owns the real Git boundary.
fn a_held_worktree_admin_is_waited_out_or_answered_busy(scene: &Scene) {
    use fgos_run_supervisor::route::CatchUpRefusal;
    let before = git(&scene.project, &["rev-parse", "HEAD"]);

    scene.move_remote("busy-never.md");
    let holder = hold_worktree_admin(scene);
    let publisher = session_write_publish::publisher();
    let result = (publisher.catch_up)(&scene.project, "att-own");
    let Err(CatchUpRefusal::Busy { code, .. }) = result else {
        panic!("not Busy: {result:?}");
    };
    assert_eq!(code, "worktree-admin-held");
    assert_eq!(git(&scene.project, &["rev-parse", "HEAD"]), before);

    drop(holder);
    (publisher.catch_up)(&scene.project, "att-own")
        .expect("the next attempt catches up once the lock is released");
    assert_eq!(
        git(&scene.project, &["rev-parse", "HEAD"]),
        scene.remote_tip()
    );
    assert!(scene.project.join("busy-never.md").exists());
}

/// A write whose publish cannot take the merge slot within its wait is refused `merge-slot-busy`, and the route puts
/// the file back, so the next write through the same route is not refused `write-path-dirty`. Another land takes the
/// slot only once the write has installed its content, because the write's own catch-up needs the slot first, and
/// keeps it until the write is refused.
fn a_write_refused_for_a_held_merge_slot_leaves_the_path_free_for_the_next_write(scene: &Scene) {
    let before = git(&scene.project, &["rev-parse", "HEAD"]);
    use std::sync::mpsc::channel;
    let (release_tx, release_rx) = channel::<()>();
    let (first, after_first, second) = std::thread::scope(|scope| {
        let holder = scope.spawn(move || {
            let installed = scene.project.join("docs/note.md");
            // The catch-up needs the slot before the content is installed, so the slot can only be taken once the
            // content is there; spin, never sleep, so the holder is in before the publish asks.
            while fs::read_to_string(&installed).unwrap_or_default() != "busy write\n" {
                std::hint::spin_loop();
            }
            let (driver, repo) = fgos_git::GitDriver::open_at(&scene.project)
                .unwrap()
                .expect("the scene is a repository");
            let dest = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
            let slot = driver.acquire_merge_slot(&repo, &dest, 5_000).unwrap();
            release_rx.recv().unwrap();
            drop(slot);
        });
        let first = scene.write("docs/note.md", "busy write\n");
        release_tx.send(()).unwrap();
        holder.join().unwrap();
        let after_first = git(&scene.project, &["rev-parse", "HEAD"]);
        let second = scene.write("docs/note.md", "second write\n");
        (first, after_first, second)
    });
    assert_eq!(
        first["data"]["publish"]["refusal"], "merge-slot-busy",
        "{first}"
    );
    assert_eq!(after_first, before, "the busy publish committed nothing");
    assert_eq!(second["result"], "done", "{second}");
    assert_ne!(second["code"], "write-path-dirty", "{second}");
    assert_eq!(second["data"]["commit"], scene.remote_tip());
}

/// The socket's real publisher must expose both opening boundaries; stub-port tests cannot prove these causes.
fn git_open_refusals_name_the_step_and_underlying_code(scene: &Scene) {
    let before = scene.remote_tip();
    fgos_git::GitDriver::new(&scene.root.join("state")).unwrap();
    let hooks = scene.root.join("state/git-empty-hooks/foreign");
    fs::set_permissions(hooks.parent().unwrap(), fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(&hooks, "not empty").unwrap();
    let driver = scene.write("docs/note.md", "must not be written\n");
    fs::remove_file(&hooks).unwrap();
    fs::set_permissions(hooks.parent().unwrap(), fs::Permissions::from_mode(0o500)).unwrap();
    assert_eq!(driver["result"], "refused", "{driver}");
    let detail = driver["detail"].as_str().unwrap();
    assert!(
        detail.contains("write-git-unavailable: driver: refused:"),
        "{driver}"
    );
    assert!(detail.contains("trusted-hooks-not-empty"), "{driver}");

    git(&scene.project, &["config", "core.sshCommand", "false"]);
    let resolve = scene.write("docs/note.md", "must not be written\n");
    git(&scene.project, &["config", "--unset", "core.sshCommand"]);
    assert_eq!(resolve["result"], "refused", "{resolve}");
    let detail = resolve["detail"].as_str().unwrap();
    assert!(
        detail.contains("write-git-unavailable: resolve-repo: refused:"),
        "{resolve}"
    );
    assert!(
        detail.contains("repository-config-untrusted: core.sshcommand"),
        "{resolve}"
    );
    assert_eq!(scene.remote_tip(), before);
    assert_eq!(
        fs::read_to_string(scene.project.join("docs/note.md")).unwrap(),
        "old\n"
    );
}

fn run_in_child(test_name: &str, body: impl FnOnce()) {
    const CHILD: &str = "FGOS_TEST_CHILD_PROCESS";
    if std::env::var_os(CHILD).as_deref() == Some(std::ffi::OsStr::new(test_name)) {
        body();
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, test_name)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "child test {test_name} failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_reparented_in_child(test_name: &str, body: impl FnOnce()) {
    const CHILD: &str = "FGOS_TEST_CHILD_PROCESS";
    if std::env::var_os(CHILD).as_deref() == Some(std::ffi::OsStr::new(test_name)) {
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while fgos_identity::resolve::agent_in_ancestry(
            fgos_identity::os_process_tree().as_ref(),
            Some(std::process::id()),
        )
        .is_some()
        {
            assert!(
                std::time::Instant::now() < until,
                "reparented child test {test_name} still has an agent ancestor after 10 seconds"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        body();
        return;
    }
    let dir = std::env::temp_dir().join(format!("fgos-swp-reparent-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let out = dir.join("stdout");
    let err = dir.join("stderr");
    let rc = dir.join("rc");
    let script = r#"( "$@" > "$OUT" 2> "$ERR"; echo $? > "$RC" ) </dev/null >/dev/null 2>&1 &"#;
    let status = Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg("sh")
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, test_name)
        .env_remove("FGOS_HEAD_PERSONA")
        .env_remove("FGOS_SESSION_ID")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .env_remove("CODEX_THREAD_ID")
        .env_remove("PI_SESSION_ID")
        .env_remove("FGOS_STATE_ROOT")
        .env_remove("FGOS_STATE_HOME")
        .env("OUT", &out)
        .env("ERR", &err)
        .env("RC", &rc)
        .status()
        .unwrap();
    assert!(status.success(), "reparent launcher failed: {status}");
    let until = std::time::Instant::now() + Duration::from_secs(60);
    while !rc.exists() {
        assert!(
            std::time::Instant::now() < until,
            "reparented child test {test_name} did not finish"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let code: i32 = fs::read_to_string(&rc).unwrap().trim().parse().unwrap();
    let stdout = fs::read_to_string(&out).unwrap_or_default();
    let stderr = fs::read_to_string(&err).unwrap_or_default();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        code, 0,
        "reparented child test {test_name} failed (exit {code}):\n{stdout}\n{stderr}"
    );
}

#[test]
fn a_secretary_heads_write_is_fast_forwarded_committed_alone_pushed_and_never_forced_or_silently_lost(
) {
    run_in_child(
        "a_secretary_heads_write_is_fast_forwarded_committed_alone_pushed_and_never_forced_or_silently_lost",
        || {
            let scene = Scene::new();
    git_open_refusals_name_the_step_and_underlying_code(&scene);
    a_stale_base_is_refused_and_the_current_one_written(&scene);
    a_held_worktree_admin_is_waited_out_or_answered_busy(&scene);
    a_write_refused_for_a_held_merge_slot_leaves_the_path_free_for_the_next_write(&scene);

    // 1. Published: the main checkout first catches up to the remote tip, only the written path is committed (the
    // other dirty path stays out), the subject names the head role, and the remote then holds the commit.
    scene.move_remote("moved-first.md");
    fs::write(scene.project.join("docs/other.md"), "dirty elsewhere\n").unwrap();
    let reply = scene.write("docs/note.md", "new\n");
    assert_eq!(reply["result"], "done", "{reply}");
    let commit = reply["data"]["commit"]
        .as_str()
        .unwrap_or_else(|| panic!("no commit: {reply}"))
        .to_owned();
    assert_eq!(reply["data"]["path"], "docs/note.md");
    assert_eq!(reply["data"]["bytes"], 4);
    assert_eq!(commit, scene.remote_tip(), "the remote holds the commit");
    assert_eq!(
        git(&scene.project, &["log", "-1", "--format=%s", &commit]),
        format!("docs({ROLE}): write docs/note.md")
    );
    assert_eq!(
        git(
            &scene.project,
            &["show", "--format=", "--name-only", &commit]
        ),
        "docs/note.md"
    );
    assert!(
        scene.project.join("moved-first.md").exists(),
        "the main checkout caught up to the remote tip first"
    );
    assert_eq!(
        fs::read_to_string(scene.project.join("docs/other.md")).unwrap(),
        "dirty elsewhere\n"
    );
    git(&scene.project, &["checkout", "--", "docs/other.md"]);

    // 2. A path with an uncommitted change is refused and nothing is written.
    fs::write(scene.project.join("docs/note.md"), "edited by hand\n").unwrap();
    let before = scene.remote_tip();
    let reply = scene.write("docs/note.md", "newer\n");
    assert_eq!(reply["result"], "refused", "{reply}");
    assert_eq!(reply["code"], "write-path-dirty");
    assert_eq!(
        fs::read_to_string(scene.project.join("docs/note.md")).unwrap(),
        "edited by hand\n"
    );
    assert_eq!(scene.remote_tip(), before);
    git(&scene.project, &["checkout", "--", "docs/note.md"]);

    // A remote that moves while the land runs is the land door's to retry: `fgos-land`'s own proofs
    // (`a_paths_land_whose_push_is_rejected_undoes_its_commit_and_lands_on_the_retry` and the retries-exhausted
    // case) own it; a write runs no gate of its own to move it from here.

    a_publish_settles_the_pending_chain_of_a_killed_writer_then_publishes(&scene);
    a_new_backlog_item_is_created_validated_and_published_alone(&scene);
        },
    );
}

/// The child half of the dead-writer proof: a real process that begins a land as its own writer on the scene's
/// repository and state root, leaves the pending chain, then waits to be killed. Does nothing unless the parent
/// started it.
#[test]
fn dead_writer_child_begins_a_land_and_waits() {
    use fgos_git::{wal, GitDriver, LandRequest, ResolveRepo};
    let Some(root) = std::env::var_os("FGOS_TEST_DEAD_WRITER_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let driver = GitDriver::new(&root.join("state")).unwrap();
    let project = root.join("project");
    let repo = match driver.resolve_repo(&project, &project).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("not a repository"),
    };
    let request = LandRequest {
        source: std::env::var("FGOS_TEST_DEAD_WRITER_SOURCE").unwrap(),
        target: std::env::var("FGOS_TEST_DEAD_WRITER_TARGET").unwrap(),
        destination: "refs/heads/trunk".into(),
        message: "left by a killed writer".into(),
        squash: false,
        footprint: Some(vec![]),
        subtree: None,
        files: vec![],
    };
    // The writer is a session Identity holds, whose agent head is this very process.
    let pid = std::process::id();
    let head = fgos_identity::HeadRef {
        pid,
        start_time: fgos_process::facts::identity_of(fgos_process::ProcId(pid))
            .unwrap()
            .start_time,
    };
    let key = fgos_identity::WriterKey {
        source: "FGOS_SESSION_ID",
        value: "att-killed",
    };
    let writer = fgos_identity::directory::register_writer(
        &root.join("state"),
        None,
        &key,
        &head,
        &[],
        false,
        None,
    )
    .unwrap()
    .id;
    let _session = driver
        .prepare_land(
            &repo,
            vec![],
            &request,
            &writer,
            "killed-land",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    fs::write(root.join("child-began"), "").unwrap();
    std::thread::sleep(Duration::from_secs(600));
}

/// A publish whose land meets the pending chain of a writer killed mid-land settles that chain through Identity's
/// proof (the killed writer's Identity session row, judged dead), then publishes, with no privileged verb.
fn a_publish_settles_the_pending_chain_of_a_killed_writer_then_publishes(scene: &Scene) {
    git(&scene.project, &["checkout", "-qb", "left"]);
    fs::write(scene.project.join("left.md"), "left\n").unwrap();
    git(&scene.project, &["add", "left.md"]);
    git(&scene.project, &["commit", "-qm", "left"]);
    git(&scene.project, &["checkout", "-q", "trunk"]);
    struct KillOnDrop(std::process::Child);
    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "dead_writer_child_begins_a_land_and_waits",
            "--nocapture",
        ])
        .env("FGOS_TEST_DEAD_WRITER_ROOT", &scene.root)
        .env(
            "FGOS_TEST_DEAD_WRITER_SOURCE",
            git(&scene.project, &["rev-parse", "refs/heads/left"]),
        )
        .env(
            "FGOS_TEST_DEAD_WRITER_TARGET",
            git(&scene.project, &["rev-parse", "refs/heads/trunk"]),
        )
        .spawn()
        .unwrap();
    let mut child = KillOnDrop(child);
    let began = scene.root.join("child-began");
    for _ in 0..600 {
        if began.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        began.exists(),
        "the writer began its land (child: {:?})",
        child.0.try_wait()
    );

    // Killed and reaped, the writer is proven gone; the remote has moved, so the publish's catch-up must settle the
    // dead writer's chain before the write can land.
    child.0.kill().unwrap();
    child.0.wait().unwrap();
    let before = scene.remote_tip();
    scene.move_remote("moved-after-kill.md");
    let moved = scene.remote_tip();
    assert_ne!(moved, before);
    let reply = scene.write("docs/note.md", "after the dead writer\n");
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"]["commit"], scene.remote_tip().as_str());
    assert_ne!(scene.remote_tip(), moved);
    assert!(scene.project.join("moved-after-kill.md").exists());
    assert_eq!(
        fs::read_to_string(scene.project.join("docs/note.md")).unwrap(),
        "after the dead writer\n"
    );
}

/// A backlog item's text: the frontmatter contract and the three body sections.
fn item_text(id: &str, title: &str) -> String {
    let fence = concat!("-", "-", "-");
    format!(
        "{fence}\nid: {id}\ntitle: {title}\nstatus: proposed\npriority: P2\narea: general\ncreated: 2026-11-21\n{fence}\n\n# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n"
    )
}

/// A head's `session write` of a file that does not exist yet beneath `plans/backlog/*` creates it atomically,
/// validates the item contract, its `<id>-<slug>.md` name and that no other tracked file holds its id, and publishes
/// the file alone (the index is the next `fgos backlog checkpoint`'s render); an invalid item, a misnamed one, a
/// duplicate id and a nested path publish nothing. (A step of the scene's one scenario.)
fn a_new_backlog_item_is_created_validated_and_published_alone(scene: &Scene) {
    fs::create_dir_all(scene.project.join("plans/backlog")).unwrap();
    let path = "plans/backlog/p-abcdefghi2-first-item.md";
    let reply = scene.write(path, &item_text("p-abcdefghi2", "First item"));
    assert_eq!(reply["result"], "done", "{reply}");
    let commit = reply["data"]["commit"]
        .as_str()
        .expect("published")
        .to_owned();
    assert_eq!(commit, scene.remote_tip(), "the remote holds the commit");
    let files: Vec<String> = git(
        &scene.project,
        &["show", "--format=", "--name-only", &commit],
    )
    .lines()
    .map(str::to_owned)
    .collect();
    assert_eq!(files, [path], "the write publishes its file alone");
    assert_eq!(
        git(&scene.project, &["status", "--porcelain", "--", "plans"]),
        ""
    );

    let second = "plans/backlog/p-bcdefghij2-second.md";
    let reply = scene.write(second, &item_text("p-bcdefghij2", "Second"));
    assert_eq!(reply["result"], "done", "{reply}");

    // Refused: the item contract, the file name, a nested path. Nothing is published.
    let tip = scene.remote_tip();
    let broken = scene.write(
        "plans/backlog/p-cdefghij23-broken.md",
        "no frontmatter at all\n",
    );
    assert_eq!(
        broken["data"]["publish"]["refusal"], "write-item-invalid",
        "{broken}"
    );
    let misnamed = scene.write(
        "plans/backlog/wrong-name.md",
        &item_text("p-defghij234", "Misnamed"),
    );
    assert_eq!(
        misnamed["data"]["publish"]["refusal"], "write-item-invalid",
        "{misnamed}"
    );
    let nested = scene.write("plans/backlog/sub/p-efghij2345-deep.md", "x\n");
    assert_eq!(nested["code"], "path-not-granted", "{nested}");
    assert_eq!(scene.remote_tip(), tip, "nothing was published");

    // A refused new item leaves no file, so the same path retried with valid content is published.
    assert!(!scene
        .project
        .join("plans/backlog/p-cdefghij23-broken.md")
        .exists());
    assert!(!scene.project.join("plans/backlog/wrong-name.md").exists());
    let retry = scene.write(
        "plans/backlog/p-cdefghij23-broken.md",
        &item_text("p-cdefghij23", "Fixed"),
    );
    assert_eq!(retry["result"], "done", "{retry}");
    assert!(retry["data"]["commit"].is_string(), "{retry}");

    // A duplicate id is refused before the land and leaves no file behind.
    let tip = scene.remote_tip();
    let dup = scene.write(
        "plans/backlog/p-cdefghij23-again.md",
        &item_text("p-cdefghij23", "Again"),
    );
    assert_eq!(
        dup["data"]["publish"]["refusal"], "write-item-invalid",
        "{dup}"
    );
    assert!(!scene
        .project
        .join("plans/backlog/p-cdefghij23-again.md")
        .exists());
    assert_eq!(scene.remote_tip(), tip);
}
