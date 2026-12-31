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
#[path = "../src/wiring/backlog_checkpoint.rs"]
mod backlog_checkpoint;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_door.rs"]
mod backlog_door;
#[allow(dead_code)]
#[path = "../src/wiring/backlog_host.rs"]
mod backlog_host;
#[allow(dead_code)]
#[path = "../src/wiring/branch_refresh.rs"]
mod branch_refresh;
#[allow(dead_code)]
#[path = "../src/wiring/identity_log.rs"]
mod identity_log;
#[allow(dead_code)]
#[path = "../src/wiring/origin_ref.rs"]
mod origin_ref;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;
#[allow(dead_code)]
#[path = "../src/wiring/presence.rs"]
mod presence;
#[allow(dead_code)]
#[path = "../src/wiring/store_host.rs"]
mod store_host;

#[allow(dead_code)]
#[path = "../src/wiring/session_write_publish.rs"]
mod session_write_publish;
#[path = "../src/wiring/strategic_themes.rs"]
mod strategic_themes;
#[path = "../src/wiring/value_signals.rs"]
mod value_signals;
#[path = "../src/wiring/workflow_laws.rs"]
mod workflow_laws;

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
            let root = fgos_process::test_support::temp_dir()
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
        Scene {
            root,
            project,
            remote,
            other,
            socket,
            stop,
            pump: Some(pump),
        }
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

/// A line insert into a file over the frame cap is committed alone and pushed, whatever the file's size: the request
/// carries the line only.
fn a_line_insert_into_a_file_over_the_frame_cap_lands(scene: &Scene) {
    let big = "row\n".repeat(30_000);
    assert!(big.len() > 65_536);
    let reply = scene.write("docs/note.md", &big);
    assert_eq!(reply["result"], "done", "{reply}");
    let reply = scene.request(json!({"path": "docs/note.md", "line": "newest", "at": "top"}));
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"]["commit"], scene.remote_tip(), "{reply}");
    assert_eq!(
        fs::read_to_string(scene.project.join("docs/note.md")).unwrap(),
        format!("newest\n{big}")
    );
    let reply = scene.request(json!({"path": "docs/note.md", "line": "oldest", "at": "bottom"}));
    assert_eq!(reply["result"], "done", "{reply}");
    assert!(fs::read_to_string(scene.project.join("docs/note.md"))
        .unwrap()
        .ends_with("row\noldest\n"));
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
    a_line_insert_into_a_file_over_the_frame_cap_lands(&scene);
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

// ---- a discussion branch stays current: the shaper's own save and `branch_refresh` ------------------------------

const SHAPER: &str = "head:shaper-topic";
const DOC: &str = "plans/discussions/ds-aaaaaaaaaa-topic/DISCUSSION.md";
const NOTES: &str = "plans/discussions/ds-aaaaaaaaaa-topic/notes.md";
/// Lines far enough apart that an edit of the first and of the last merge without a conflict.
const DOC_TEXT: &str = "# Topic\n\none\ntwo\nthree\nfour\nfive\nsix\nseven\n";

fn shaper_writes() -> Vec<String> {
    vec!["plans/discussions".into(), "plans/backlog/*".into()]
}

/// The scene with the discussion on origin's trunk and the shaper's worktree on its branch.
fn discussion_scene() -> (Scene, PathBuf) {
    let scene = Scene::new();
    write_in(&scene.project, DOC, DOC_TEXT);
    git(&scene.project, &["add", "plans"]);
    git(&scene.project, &["commit", "-qm", "discussion"]);
    git(&scene.project, &["push", "-q", "origin", "trunk"]);
    let tree = scene.root.join("shaper-tree");
    add_worktree(&scene, &tree, "discussion/topic");
    (scene, tree)
}

fn add_worktree(scene: &Scene, tree: &Path, branch: &str) {
    let tree = tree.to_str().unwrap();
    git(
        &scene.project,
        &["worktree", "add", "-q", tree, "-b", branch],
    );
}

fn write_in(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn read_in(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

/// Origin's trunk moved from the other clone: `path` is written, or removed for `None`.
fn trunk_changes(scene: &Scene, path: &str, text: Option<&str>) {
    git(
        &scene.other,
        &["pull", "-q", "--ff-only", "origin", "trunk"],
    );
    match text {
        Some(text) => write_in(&scene.other, path, text),
        None => fs::remove_file(scene.other.join(path)).unwrap(),
    }
    git(&scene.other, &["add", "-A"]);
    git(&scene.other, &["commit", "-qm", "trunk moved"]);
    git(&scene.other, &["push", "-q", "origin", "trunk"]);
}

fn save_by(
    tree: &Path,
    by: (&str, &str),
    writes: Option<&[String]>,
    paths: &[&str],
) -> Result<Value, fgos_run_supervisor::route::PublishRefusal> {
    let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
    let by = fgos_run_supervisor::route::SaveBy {
        writer: by.0,
        role: by.1,
        session_writes: writes,
    };
    (session_write_publish::publisher().save)(tree, &paths, "docs: round", &by)
}

fn save_with_message(
    tree: &Path,
    message: &str,
    paths: &[&str],
) -> Result<Value, fgos_run_supervisor::route::PublishRefusal> {
    let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
    let writes = shaper_writes();
    let by = fgos_run_supervisor::route::SaveBy {
        writer: "att-1",
        role: SHAPER,
        session_writes: Some(&writes),
    };
    (session_write_publish::publisher().save)(tree, &paths, message, &by)
}

fn kept_store(tree: &Path) -> PathBuf {
    PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"])).join("fgos-refresh-kept")
}

fn hook(scene: &Scene, name: &str, body: &str) -> PathBuf {
    let file = scene.project.join(".git/hooks").join(name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    file
}

/// Set in the process a crash test kills: the worktree it works on.
const KILLED_TREE: &str = "FGOS_TEST_KILLED_TREE";

/// Runs `test_name` again as the process to be killed, working on `tree` with this scene's state root.
fn process_to_kill(test_name: &str, tree: &Path) -> std::process::Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(KILLED_TREE, tree)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap()
}

/// A `post-commit` hook that SIGKILLs the process that named itself, once, after a commit `when` accepts.
fn kill_after_commit(scene: &Scene, when: &str) -> PathBuf {
    let pid_file = scene.root.join("kill.pid");
    let pid_file = pid_file.to_str().unwrap();
    hook(
        scene,
        "post-commit",
        &format!("if [ -f '{pid_file}' ] && {when}; then kill -9 \"$(cat '{pid_file}')\"; rm '{pid_file}'; fi"),
    )
}

/// Inside the process to be killed: names itself for that hook.
fn name_for_the_hook(tree: &Path) {
    let pid_file = tree.parent().unwrap().join("kill.pid");
    fs::write(pid_file, std::process::id().to_string()).unwrap();
}

fn assert_killed(mut child: std::process::Child) {
    use std::os::unix::process::ExitStatusExt;
    let status = child.wait().unwrap();
    assert_eq!(status.signal(), Some(9), "not killed: {status}");
}

fn save_as(
    tree: &Path,
    writer: &str,
    paths: &[&str],
) -> Result<Value, fgos_run_supervisor::route::PublishRefusal> {
    save_by(tree, (writer, SHAPER), Some(&shaper_writes()), paths)
}

fn refresh_now(tree: &Path) -> branch_refresh::Refresh {
    let writes = shaper_writes();
    let head = branch_refresh::Head {
        role: SHAPER,
        commit_for: "att-start",
        writes: &writes,
    };
    branch_refresh::refresh(tree, &head, branch_refresh::When::Behind)
}

fn behind_paths(tree: &Path) -> Vec<String> {
    match refresh_now(tree) {
        branch_refresh::Refresh::Behind { paths, .. } => paths,
        other => panic!("not left behind: {other:?}"),
    }
}

fn holds(tree: &Path, commit: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(["merge-base", "--is-ancestor", commit, "HEAD"])
        .status()
        .unwrap()
        .success()
}

fn merging(tree: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(["rev-parse", "-q", "--verify", "MERGE_HEAD"])
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn a_save_merges_the_trunk_only_when_both_changed_a_path_and_touches_no_other_checkout() {
    run_in_child(
        "a_save_merges_the_trunk_only_when_both_changed_a_path_and_touches_no_other_checkout",
        || {
            let (scene, tree) = discussion_scene();
            let second = scene.root.join("second-tree");
            add_worktree(&scene, &second, "other/x");
            fs::write(scene.project.join("docs/other.md"), "dirty in main\n").unwrap();
            let main_head = git(&scene.project, &["rev-parse", "HEAD"]);
            let second_head = git(&second, &["rev-parse", "HEAD"]);

            // The trunk changed something else: the save stands and no merge is made.
            trunk_changes(&scene, "docs/note.md", Some("trunk note\n"));
            write_in(&tree, DOC, &DOC_TEXT.replace("one", "one, round 1"));
            let saved = save_as(&tree, "att-1", &[DOC]).unwrap();
            assert_eq!(saved["refresh"]["state"], "behind", "{saved}");
            assert_eq!(saved["paths"], json!([DOC]), "{saved}");
            assert!(!holds(&tree, &scene.remote_tip()));

            // The trunk changed the discussion too, elsewhere in it: the same save brings the branch up to date.
            trunk_changes(
                &scene,
                DOC,
                Some(&DOC_TEXT.replace("seven", "seven, trunk")),
            );
            write_in(&tree, DOC, &DOC_TEXT.replace("one", "one, round 2"));
            let saved = save_as(&tree, "att-1", &[DOC]).unwrap();
            assert_eq!(saved["refresh"]["state"], "merged", "{saved}");
            assert!(holds(&tree, &scene.remote_tip()));
            let text = read_in(&tree, DOC);
            assert!(
                text.contains("round 2") && text.contains("seven, trunk"),
                "{text}"
            );
            assert_eq!(read_in(&tree, "docs/note.md"), "trunk note\n");
            assert_eq!(git(&tree, &["status", "--porcelain"]), "");

            assert_eq!(git(&scene.project, &["rev-parse", "HEAD"]), main_head);
            assert_eq!(read_in(&scene.project, "docs/other.md"), "dirty in main\n");
            assert_eq!(git(&second, &["rev-parse", "HEAD"]), second_head);
            assert_eq!(git(&second, &["status", "--porcelain"]), "");
        },
    );
}

#[test]
fn a_conflict_in_the_discussion_stays_open_across_a_rotation_until_an_edit_and_a_save_end_it() {
    run_in_child(
        "a_conflict_in_the_discussion_stays_open_across_a_rotation_until_an_edit_and_a_save_end_it",
        || {
            let (scene, tree) = discussion_scene();
            trunk_changes(&scene, DOC, Some(&DOC_TEXT.replace("two", "two, trunk")));
            write_in(&tree, DOC, &DOC_TEXT.replace("two", "two, mine"));
            let saved = save_as(&tree, "att-1", &[DOC]).unwrap();
            assert_eq!(saved["refresh"]["state"], "conflicted", "{saved}");
            assert_eq!(saved["refresh"]["paths"], json!([DOC]), "{saved}");
            assert!(read_in(&tree, DOC).contains("<<<<<<< "));

            // The successor session is another writer of the same role: a start leaves the merge and its markers.
            let open = branch_refresh::Refresh::Conflicted(vec![DOC.to_owned()]);
            assert_eq!(refresh_now(&tree), open);
            let refused = save_as(&tree, "att-2", &[DOC]).unwrap_err();
            assert_eq!(refused.code, "save-conflict-open");
            assert_eq!(refused.detail, DOC);
            assert!(merging(&tree));

            write_in(&tree, DOC, &DOC_TEXT.replace("two", "two, both"));
            write_in(&tree, NOTES, "new\n");
            let saved = save_as(&tree, "att-2", &[DOC, NOTES]).unwrap();
            assert_eq!(saved["merged"]["paths"], json!([DOC]), "{saved}");
            assert_eq!(saved["paths"], json!([NOTES]), "{saved}");
            assert_ne!(saved["commit"], saved["merged"]["commit"], "{saved}");
            assert_eq!(saved["refresh"]["state"], "current", "{saved}");
            assert!(!merging(&tree));
            assert!(holds(&tree, &scene.remote_tip()));
            assert_eq!(git(&tree, &["status", "--porcelain"]), "");
        },
    );
}

#[test]
fn a_conflict_git_wrote_no_marker_for_is_committed_only_when_the_save_names_it() {
    run_in_child(
        "a_conflict_git_wrote_no_marker_for_is_committed_only_when_the_save_names_it",
        || {
            let (scene, tree) = discussion_scene();
            trunk_changes(&scene, DOC, None);
            write_in(&tree, DOC, &DOC_TEXT.replace("two", "two, mine"));
            let saved = save_as(&tree, "att-1", &[DOC]).unwrap();
            assert_eq!(saved["refresh"]["state"], "conflicted", "{saved}");
            write_in(&tree, NOTES, "new\n");
            let refused = save_as(&tree, "att-1", &[NOTES]).unwrap_err();
            assert_eq!(refused.code, "save-conflict-open", "{refused:?}");
            assert_eq!(refused.detail, DOC);
            assert!(merging(&tree));
            let saved = save_as(&tree, "att-1", &[DOC]).unwrap();
            assert!(saved["merged"]["commit"].is_string(), "{saved}");
            assert!(read_in(&tree, DOC).contains("two, mine"));
        },
    );
}

/// The merge a save makes, left uncommitted: the sync under the shaper's role, as a process killed before the commit
/// leaves it.
fn prepare_merge(scene: &Scene, tree: &Path) {
    git(tree, &["fetch", "-q", "origin"]);
    let driver = fgos_git::GitDriver::new(&scene.root.join("state")).unwrap();
    let fgos_git::ResolveRepo::Repository(repo) = driver.resolve_repo(tree, tree).unwrap() else {
        panic!("not a repository");
    };
    let custody = fgos_git::acquire_checkout_custody(&repo, tree).unwrap();
    let tip = git(tree, &["rev-parse", "origin/trunk"]);
    let target = fgos_git::Oid::parse(&tip, repo.object_format()).unwrap();
    let held = vec![fgos_holder_lock::BorrowedHandle::new(&custody).unwrap()];
    driver
        .prepare_sync(&repo, held, &target, "chore: merge", SHAPER, "killed-merge")
        .unwrap();
    assert!(merging(tree));
}

#[test]
fn an_edit_made_after_a_process_died_between_the_merge_and_its_commit_is_kept() {
    run_in_child(
        "an_edit_made_after_a_process_died_between_the_merge_and_its_commit_is_kept",
        || {
            let (scene, tree) = discussion_scene();
            trunk_changes(
                &scene,
                DOC,
                Some(&DOC_TEXT.replace("seven", "seven, trunk")),
            );
            write_in(&tree, DOC, &DOC_TEXT.replace("one", "one, mine"));
            git(&tree, &["commit", "-qam", "round"]);
            prepare_merge(&scene, &tree);
            let edited = read_in(&tree, DOC).replace("three", "three, edited since");
            write_in(&tree, DOC, &edited);

            let saved = save_as(&tree, "att-2", &[DOC]).unwrap();
            assert!(saved["merged"]["commit"].is_string(), "{saved}");
            assert_eq!(saved["paths"], json!([DOC]), "{saved}");
            assert_eq!(read_in(&tree, DOC), edited);
            assert!(!merging(&tree));
            assert_eq!(git(&tree, &["status", "--porcelain"]), "");
        },
    );
}

#[test]
fn a_heads_branch_starts_where_its_discussion_is_even_with_a_stale_trunk_ref_and_else_is_missing_it(
) {
    run_in_child(
        "a_heads_branch_starts_where_its_discussion_is_even_with_a_stale_trunk_ref_and_else_is_missing_it",
        || {
            let scene = Scene::new();
            let base = scene.remote_tip();
            trunk_changes(&scene, DOC, Some(DOC_TEXT));
            // The checkout last saw origin before the discussion reached it.
            assert_eq!(git(&scene.project, &["rev-parse", "origin/trunk"]), base);
            let at = |branch: &str, file: &str| {
                branch_refresh::start_point(&scene.project, branch, Some(file), SHAPER).unwrap()
            };
            match at("discussion/topic", DOC) {
                branch_refresh::Start::At(oid) => assert_eq!(oid.as_str(), scene.remote_tip()),
                branch_refresh::Start::Missing(oid) => panic!("missing at {}", oid.as_str()),
            }
            match at("discussion/none", "plans/discussions/none/DISCUSSION.md") {
                branch_refresh::Start::Missing(oid) => assert_eq!(oid.as_str(), scene.remote_tip()),
                branch_refresh::Start::At(oid) => panic!("started at {}", oid.as_str()),
            }

            // A branch cut before the discussion keeps its own tip, and the start's refresh brings the file.
            git(&scene.project, &["branch", "discussion/old", &base]);
            match at("discussion/old", DOC) {
                branch_refresh::Start::At(oid) => assert_eq!(oid.as_str(), base),
                branch_refresh::Start::Missing(oid) => panic!("missing at {}", oid.as_str()),
            }
            let tree = scene.root.join("old-tree");
            let shown = tree.to_str().unwrap();
            git(&scene.project, &["worktree", "add", "-q", shown, "discussion/old"]);
            refresh_now(&tree);
            assert_eq!(read_in(&tree, DOC), DOC_TEXT);
        },
    );
}

/// Drops the newest journal record of the operation `id`: for a prepared merge that is the record of what the merge
/// did, so what is left is a process that died right after `git merge`.
fn forget_the_merge_record(dir: &Path, id: &str) {
    fn find(dir: &Path, id: &str, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                find(&path, id, out);
            } else if path.to_string_lossy().contains(id)
                && path.extension().is_some_and(|e| e == "json")
            {
                out.push(path);
            }
        }
    }
    let mut records = Vec::new();
    find(&dir.join("fgos"), id, &mut records);
    records.sort();
    let newest = records.pop().expect("the operation has records");
    fs::remove_file(newest).unwrap();
}

#[test]
fn a_merge_no_record_was_written_for_is_aborted_keeping_the_edits_made_since() {
    run_in_child(
        "a_merge_no_record_was_written_for_is_aborted_keeping_the_edits_made_since",
        || {
            let (scene, tree) = discussion_scene();
            let trunk = DOC_TEXT.replace("seven", "seven, trunk");
            trunk_changes(&scene, DOC, Some(&trunk));
            trunk_changes(&scene, "docs/note.md", Some("trunk note\n"));
            write_in(&tree, DOC, &DOC_TEXT.replace("one", "one, mine"));
            git(&tree, &["commit", "-qam", "round"]);
            prepare_merge(&scene, &tree);
            forget_the_merge_record(&scene.project.join(".git"), "killed-merge");
            let edited = read_in(&tree, DOC).replace("three", "three, edited since");
            write_in(&tree, DOC, &edited);

            let saved = save_as(&tree, "att-2", &[DOC]).unwrap();
            assert_eq!(saved["paths"], json!([DOC]), "{saved}");
            assert_eq!(read_in(&tree, DOC), edited);
            assert!(!merging(&tree));
            // The aborted merge is made again, the head's commit included.
            assert_eq!(saved["refresh"]["state"], "merged", "{saved}");
            assert!(holds(&tree, &scene.remote_tip()));
            assert_eq!(git(&tree, &["status", "--porcelain"]), "");
        },
    );
}

#[test]
fn a_conflict_nobody_edited_leaves_nothing_behind_when_its_unrecorded_merge_is_aborted() {
    run_in_child(
        "a_conflict_nobody_edited_leaves_nothing_behind_when_its_unrecorded_merge_is_aborted",
        || {
            let (scene, tree) = discussion_scene();
            trunk_changes(&scene, DOC, Some(&DOC_TEXT.replace("two", "two, trunk")));
            write_in(&tree, DOC, &DOC_TEXT.replace("two", "two, mine"));
            git(&tree, &["commit", "-qam", "round"]);
            prepare_merge(&scene, &tree);
            forget_the_merge_record(&scene.project.join(".git"), "killed-merge");

            // The markers were Git's, not the head's: the merge is made again and is open and recorded.
            let open = branch_refresh::Refresh::Conflicted(vec![DOC.to_owned()]);
            assert_eq!(refresh_now(&tree), open);
            write_in(&tree, DOC, &DOC_TEXT.replace("two", "two, both"));
            let saved = save_as(&tree, "att-2", &[DOC]).unwrap();
            assert!(saved["merged"]["commit"].is_string(), "{saved}");
        },
    );
}

#[test]
fn the_edits_an_interrupted_abort_copied_out_are_put_back_and_a_newer_edit_wins() {
    run_in_child(
        "the_edits_an_interrupted_abort_copied_out_are_put_back_and_a_newer_edit_wins",
        || {
            let (_scene, tree) = discussion_scene();
            write_in(&tree, NOTES, "committed\n");
            git(&tree, &["add", "."]);
            git(&tree, &["commit", "-qm", "notes"]);
            // What a death after the abort and before the restore leaves: the copies, and files back at HEAD.
            let git_dir = git(&tree, &["rev-parse", "--absolute-git-dir"]);
            let store = PathBuf::from(git_dir).join("fgos-refresh-kept");
            write_in(&store, "0", "kept discussion\n");
            write_in(&store, "1", "kept notes\n");
            write_in(&store, "2", "kept note\n");
            let head = git(&tree, &["rev-parse", "HEAD"]);
            let manifest = json!({
                "head": head,
                "paths": [DOC, NOTES, "docs/note.md"],
                "removed": ["docs/other.md"],
            });
            write_in(&store, "manifest.json", &manifest.to_string());
            write_in(&tree, NOTES, "edited since\n");
            // Deleted after the death: the newer deletion wins over the older copy.
            fs::remove_file(tree.join("docs/note.md")).unwrap();

            let outcome = refresh_now(&tree);
            assert_eq!(read_in(&tree, DOC), "kept discussion\n", "{outcome:?}");
            assert_eq!(read_in(&tree, NOTES), "edited since\n");
            assert!(!tree.join("docs/note.md").exists(), "{outcome:?}");
            // A deletion the abort undid is made again.
            assert!(!tree.join("docs/other.md").exists(), "{outcome:?}");
            assert!(!store.exists());
        },
    );
}

#[test]
fn a_refresh_that_cannot_merge_leaves_the_branch_as_it_is_and_says_why_and_the_save_stands() {
    run_in_child(
        "a_refresh_that_cannot_merge_leaves_the_branch_as_it_is_and_says_why_and_the_save_stands",
        || {
            let (scene, tree) = discussion_scene();
            // A conflict outside what the shaper may write: nothing is merged.
            write_in(&tree, "docs/note.md", "branch note\n");
            git(&tree, &["commit", "-qam", "note"]);
            trunk_changes(&scene, "docs/note.md", Some("trunk note\n"));
            let head = git(&tree, &["rev-parse", "HEAD"]);
            assert_eq!(behind_paths(&tree), ["docs/note.md"]);
            assert!(!merging(&tree));
            assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
            git(&tree, &["reset", "-q", "--hard", "HEAD~1"]);

            // An uncommitted file the trunk also changed: nothing is merged and the edit stays.
            write_in(&tree, "docs/note.md", "uncommitted\n");
            assert_eq!(behind_paths(&tree), ["docs/note.md"]);
            assert_eq!(read_in(&tree, "docs/note.md"), "uncommitted\n");
            git(&tree, &["checkout", "-q", "--", "docs/note.md"]);

            // Origin away: the save is made and says the branch is behind.
            fs::rename(&scene.remote, scene.root.join("away.git")).unwrap();
            write_in(&tree, DOC, &DOC_TEXT.replace("one", "one, offline"));
            let saved = save_as(&tree, "att-1", &[DOC]).unwrap();
            assert_eq!(saved["refresh"]["state"], "behind", "{saved}");
            let why = saved["refresh"]["why"].as_str().unwrap();
            assert!(why.contains("origin"), "{saved}");
            assert_eq!(saved["commit"], git(&tree, &["rev-parse", "HEAD"]));
            fs::rename(scene.root.join("away.git"), &scene.remote).unwrap();
        },
    );
}

#[test]
fn a_behind_branch_takes_the_trunks_project_files_and_a_written_worktree_is_left_alone() {
    run_in_child(
        "a_behind_branch_takes_the_trunks_project_files_and_a_written_worktree_is_left_alone",
        || {
            let (scene, tree) = discussion_scene();
            trunk_changes(&scene, ".fgos/config.yaml", Some("a: 1\n"));
            trunk_changes(
                &scene,
                DOC,
                Some(&DOC_TEXT.replace("seven", "seven, trunk")),
            );
            write_in(&tree, DOC, &DOC_TEXT.replace("one", "one, lead"));
            let head = git(&tree, &["rev-parse", "HEAD"]);
            let saved = save_by(&tree, ("att-lead", "head:lead-x"), None, &[DOC]).unwrap();
            assert!(saved.get("refresh").is_none(), "{saved}");
            assert_eq!(git(&tree, &["rev-parse", "HEAD^"]), head);

            let merged = refresh_now(&tree);
            assert!(
                matches!(merged, branch_refresh::Refresh::Merged(_)),
                "{merged:?}"
            );
            assert_eq!(read_in(&tree, ".fgos/config.yaml"), "a: 1\n");
            assert!(holds(&tree, &scene.remote_tip()));
        },
    );
}

#[test]
fn a_merge_one_role_left_open_is_never_continued_or_aborted_from_another_role_or_worktree() {
    run_in_child(
        "a_merge_one_role_left_open_is_never_continued_or_aborted_from_another_role_or_worktree",
        || {
            let (scene, tree) = discussion_scene();
            trunk_changes(&scene, DOC, Some(&DOC_TEXT.replace("two", "two, trunk")));
            write_in(&tree, DOC, &DOC_TEXT.replace("two", "two, mine"));
            let saved = save_as(&tree, "att-1", &[DOC]).unwrap();
            assert_eq!(saved["refresh"]["state"], "conflicted", "{saved}");
            let marked = read_in(&tree, DOC);
            let head = git(&tree, &["rev-parse", "HEAD"]);
            let merge_head = git(&tree, &["rev-parse", "MERGE_HEAD"]);
            let untouched = || {
                assert!(merging(&tree));
                assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
                assert_eq!(git(&tree, &["rev-parse", "MERGE_HEAD"]), merge_head);
                assert_eq!(read_in(&tree, DOC), marked);
            };

            // Another role in this worktree: its start names the operation and its save commits nothing.
            let writes = shaper_writes();
            let other = branch_refresh::Head {
                role: "head:shaper-other",
                commit_for: "att-other",
                writes: &writes,
            };
            match branch_refresh::refresh(&tree, &other, branch_refresh::When::Behind) {
                branch_refresh::Refresh::Behind { why, .. } => {
                    assert!(why.contains(SHAPER), "{why}")
                }
                outcome => panic!("not left alone: {outcome:?}"),
            }
            untouched();
            write_in(&tree, NOTES, "new\n");
            let by = ("att-other", "head:shaper-other");
            save_by(&tree, by, Some(&writes), &[NOTES]).unwrap_err();
            untouched();

            // The same role in another worktree does not see it.
            let second = scene.root.join("second-tree");
            add_worktree(&scene, &second, "discussion/second");
            write_in(&second, NOTES, "elsewhere\n");
            let saved = save_as(&second, "att-1", &[NOTES]).unwrap();
            assert!(saved.get("merged").is_none(), "{saved}");
            untouched();
        },
    );
}

#[test]
fn a_death_after_the_merge_commit_leaves_a_branch_whose_next_merge_still_runs() {
    run_in_child(
        "a_death_after_the_merge_commit_leaves_a_branch_whose_next_merge_still_runs",
        || {
            let (scene, tree) = discussion_scene();
            let first = DOC_TEXT.replace("seven", "seven, trunk");
            trunk_changes(&scene, DOC, Some(&first));
            write_in(&tree, DOC, &DOC_TEXT.replace("one", "one, mine"));
            git(&tree, &["commit", "-qam", "round"]);
            prepare_merge(&scene, &tree);
            git(&tree, &["commit", "-qm", "the merge"]);
            assert!(!merging(&tree));

            assert_eq!(refresh_now(&tree), branch_refresh::Refresh::Current);
            trunk_changes(&scene, "docs/note.md", Some("trunk note\n"));
            let merged = refresh_now(&tree);
            assert!(
                matches!(merged, branch_refresh::Refresh::Merged(_)),
                "{merged:?}"
            );
            assert!(holds(&tree, &scene.remote_tip()));
        },
    );
}

/// Both sides hold notes and the trunk changed them since the branch took them; the branch has a round of its own.
fn notes_the_trunk_changed(scene: &Scene, tree: &Path, extra: &[String]) {
    for path in extra.iter().map(String::as_str).chain([NOTES]) {
        write_in(&scene.project, path, DOC_TEXT);
    }
    git(&scene.project, &["add", "plans"]);
    git(&scene.project, &["commit", "-qm", "notes"]);
    git(&scene.project, &["push", "-q", "origin", "trunk"]);
    git(tree, &["merge", "-q", "--ff-only", "trunk"]);
    trunk_changes(
        scene,
        NOTES,
        Some(&DOC_TEXT.replace("seven", "seven, trunk")),
    );
    write_in(tree, DOC, &DOC_TEXT.replace("one", "one, mine"));
    git(tree, &["commit", "-qam", "round"]);
}

/// The merge a process left open before it recorded it: the next refresh or save aborts it.
fn leave_an_unrecorded_merge(scene: &Scene, tree: &Path) {
    prepare_merge(scene, tree);
    forget_the_merge_record(&scene.project.join(".git"), "killed-merge");
}

#[test]
fn a_file_deleted_after_an_unrecorded_merge_stays_deleted_when_the_merge_is_aborted() {
    run_in_child(
        "a_file_deleted_after_an_unrecorded_merge_stays_deleted_when_the_merge_is_aborted",
        || {
            let (scene, tree) = discussion_scene();
            notes_the_trunk_changed(&scene, &tree, &[]);
            leave_an_unrecorded_merge(&scene, &tree);
            fs::remove_file(tree.join(NOTES)).unwrap();

            // The merge would touch the deletion, so it is not made again.
            assert_eq!(behind_paths(&tree), [NOTES]);
            assert!(!tree.join(NOTES).exists());
            assert!(!merging(&tree));
            assert!(!kept_store(&tree).join("manifest.json").exists());
        },
    );
}

#[test]
fn a_merge_is_not_aborted_while_a_dirty_file_cannot_be_kept_and_the_file_is_named() {
    run_in_child(
        "a_merge_is_not_aborted_while_a_dirty_file_cannot_be_kept_and_the_file_is_named",
        || {
            let (scene, tree) = discussion_scene();
            notes_the_trunk_changed(&scene, &tree, &[]);
            leave_an_unrecorded_merge(&scene, &tree);
            write_in(&tree, NOTES, "edited since\n");
            let file = tree.join(NOTES);
            fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
            let merge_head = git(&tree, &["rev-parse", "MERGE_HEAD"]);

            let outcome = refresh_now(&tree);
            match &outcome {
                branch_refresh::Refresh::Behind { why, .. } => {
                    assert!(why.contains(NOTES), "{why}")
                }
                _ => panic!("not left alone: {outcome:?}"),
            }
            let refused = save_as(&tree, "att-2", &[DOC]).unwrap_err();
            assert!(refused.detail.contains(NOTES), "{refused:?}");
            assert_eq!(git(&tree, &["rev-parse", "MERGE_HEAD"]), merge_head);
            fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
            assert_eq!(read_in(&tree, NOTES), "edited since\n");
        },
    );
}

/// A conflict solved in the discussion and a second new file: the next save concludes the merge and commits it.
fn solved_conflict(scene: &Scene, tree: &Path) {
    trunk_changes(scene, DOC, Some(&DOC_TEXT.replace("two", "two, trunk")));
    write_in(tree, DOC, &DOC_TEXT.replace("two", "two, mine"));
    let saved = save_as(tree, "att-1", &[DOC]).unwrap();
    assert_eq!(saved["refresh"]["state"], "conflicted", "{saved}");
    write_in(tree, DOC, &DOC_TEXT.replace("two", "two, both"));
    write_in(tree, NOTES, "new\n");
}

#[test]
fn a_save_that_can_be_refused_is_refused_before_the_open_merge_is_committed() {
    run_in_child(
        "a_save_that_can_be_refused_is_refused_before_the_open_merge_is_committed",
        || {
            let (scene, tree) = discussion_scene();
            solved_conflict(&scene, &tree);
            let head = git(&tree, &["rev-parse", "HEAD"]);
            for message in ["docs: a\0b", ""] {
                let refused = save_with_message(&tree, message, &[DOC, NOTES]).unwrap_err();
                assert!(refused.detail.contains("message"), "{refused:?}");
            }
            let refused = save_with_message(&tree, "docs: round", &[DOC, "a\\b"]).unwrap_err();
            assert!(refused.detail.contains("backslash"), "{refused:?}");
            assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
            assert!(merging(&tree));
        },
    );
}

#[test]
fn a_second_commit_that_fails_after_the_merge_commit_answers_with_the_merge_commit() {
    run_in_child(
        "a_second_commit_that_fails_after_the_merge_commit_answers_with_the_merge_commit",
        || {
            let (scene, tree) = discussion_scene();
            solved_conflict(&scene, &tree);
            hook(
                &scene,
                "pre-commit",
                "! git diff --cached --name-only | grep -q notes.md",
            );
            let refused = save_as(&tree, "att-1", &[DOC, NOTES]).unwrap_err();
            assert_eq!(refused.code, "save-paths-not-committed", "{refused:?}");
            assert!(!merging(&tree));
            let merge = git(&tree, &["rev-parse", "HEAD"]);
            assert!(refused.detail.contains(&merge), "{refused:?}");
            assert_eq!(read_in(&tree, NOTES), "new\n");
        },
    );
}

#[test]
fn a_death_while_an_abort_copies_the_edits_out_loses_none_of_them() {
    const NAME: &str = "a_death_while_an_abort_copies_the_edits_out_loses_none_of_them";
    run_in_child(NAME, || {
        if let Some(tree) = std::env::var_os(KILLED_TREE) {
            refresh_now(Path::new(&tree));
            return;
        }
        let (scene, tree) = discussion_scene();
        // Enough dirty files that the copying is still running when the first copy appears.
        let extra: Vec<String> = (0..60)
            .map(|n| format!("plans/discussions/ds-aaaaaaaaaa-topic/x{n:02}.md"))
            .collect();
        notes_the_trunk_changed(&scene, &tree, &extra);
        leave_an_unrecorded_merge(&scene, &tree);
        for path in &extra {
            write_in(&tree, path, "edited since\n");
        }
        fs::remove_file(tree.join(NOTES)).unwrap();

        let store = kept_store(&tree);
        let mut child = process_to_kill(NAME, &tree);
        while !store.join("0").exists() {
            assert!(
                child.try_wait().unwrap().is_none(),
                "nothing was copied out"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        child.kill().unwrap();
        assert_killed(child);
        assert!(!store.join("manifest.json").exists(), "killed too late");
        assert!(merging(&tree));

        refresh_now(&tree);
        for path in &extra {
            assert_eq!(read_in(&tree, path), "edited since\n");
        }
        assert!(!tree.join(NOTES).exists());
        assert!(!merging(&tree));
    });
}

#[test]
fn a_death_between_the_merge_commit_and_the_named_paths_is_finished_by_the_next_save() {
    const NAME: &str =
        "a_death_between_the_merge_commit_and_the_named_paths_is_finished_by_the_next_save";
    run_in_child(NAME, || {
        if let Some(tree) = std::env::var_os(KILLED_TREE) {
            let tree = PathBuf::from(tree);
            name_for_the_hook(&tree);
            let _ = save_as(&tree, "att-1", &[DOC, NOTES]);
            return;
        }
        let (scene, tree) = discussion_scene();
        solved_conflict(&scene, &tree);
        let hook = kill_after_commit(&scene, "git rev-parse -q --verify HEAD^2 >/dev/null");
        assert_killed(process_to_kill(NAME, &tree));
        fs::remove_file(hook).unwrap();
        assert!(!merging(&tree));
        assert_eq!(
            git(&tree, &["status", "--porcelain"]),
            format!("?? {NOTES}")
        );
        let merge = git(&tree, &["rev-parse", "HEAD"]);

        write_in(&tree, NOTES, "edited since\n");
        let saved = save_as(&tree, "att-2", &[DOC, NOTES]).unwrap();
        assert_eq!(saved["paths"], json!([NOTES]), "{saved}");
        assert_eq!(git(&tree, &["rev-parse", "HEAD^"]), merge);
        assert!(read_in(&tree, DOC).contains("two, both"));
        assert_eq!(read_in(&tree, NOTES), "edited since\n");
        assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    });
}

#[test]
fn a_death_between_a_saves_commit_and_its_refresh_leaves_the_refresh_to_the_next_save() {
    const NAME: &str =
        "a_death_between_a_saves_commit_and_its_refresh_leaves_the_refresh_to_the_next_save";
    run_in_child(NAME, || {
        if let Some(tree) = std::env::var_os(KILLED_TREE) {
            let tree = PathBuf::from(tree);
            name_for_the_hook(&tree);
            let _ = save_as(&tree, "att-1", &[DOC]);
            return;
        }
        let (scene, tree) = discussion_scene();
        trunk_changes(
            &scene,
            DOC,
            Some(&DOC_TEXT.replace("seven", "seven, trunk")),
        );
        let round = DOC_TEXT.replace("one", "one, round 1");
        write_in(&tree, DOC, &round);
        let before = git(&tree, &["rev-parse", "HEAD"]);
        let hook = kill_after_commit(&scene, "true");
        assert_killed(process_to_kill(NAME, &tree));
        fs::remove_file(hook).unwrap();
        assert_eq!(git(&tree, &["rev-parse", "HEAD^"]), before);
        assert!(!holds(&tree, &scene.remote_tip()));

        write_in(&tree, DOC, &round.replace("three", "three, since"));
        let saved = save_as(&tree, "att-2", &[DOC]).unwrap();
        assert_eq!(saved["refresh"]["state"], "merged", "{saved}");
        let text = read_in(&tree, DOC);
        for part in ["round 1", "three, since", "seven, trunk"] {
            assert!(text.contains(part), "{text}");
        }
        assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    });
}

/// A solved conflict and a `pre-commit` hook running `body`, which does not let its merge commit happen.
fn solved_conflict_under_a_hook(scene: &Scene, tree: &Path, body: &str) -> PathBuf {
    solved_conflict(scene, tree);
    hook(scene, "pre-commit", body)
}

/// HEAD holds the trunk and the head's resolution.
fn assert_resolution_committed(scene: &Scene, tree: &Path) {
    assert!(!merging(tree));
    assert!(holds(tree, &scene.remote_tip()));
    assert!(git(tree, &["show", &format!("HEAD:{DOC}")]).contains("two, both"));
}

#[test]
fn a_solved_conflict_whose_merge_commit_a_hook_refused_is_committed_by_the_next_save() {
    run_in_child(
        "a_solved_conflict_whose_merge_commit_a_hook_refused_is_committed_by_the_next_save",
        || {
            let (scene, tree) = discussion_scene();
            let hook = solved_conflict_under_a_hook(&scene, &tree, "exit 1");
            save_as(&tree, "att-1", &[DOC]).unwrap_err();
            // Refused again while the hook stands: the merge stays open with the resolution.
            save_as(&tree, "att-1", &[DOC]).unwrap_err();
            assert!(merging(&tree));
            assert!(read_in(&tree, DOC).contains("two, both"));
            fs::remove_file(hook).unwrap();

            let saved = save_as(&tree, "att-2", &[DOC]).unwrap();
            assert!(saved["merged"]["commit"].is_string(), "{saved}");
            assert_resolution_committed(&scene, &tree);
        },
    );
}

#[test]
fn a_start_after_a_refused_merge_commit_leaves_the_resolution_in_the_open_merge() {
    run_in_child(
        "a_start_after_a_refused_merge_commit_leaves_the_resolution_in_the_open_merge",
        || {
            let (scene, tree) = discussion_scene();
            let hook = solved_conflict_under_a_hook(&scene, &tree, "exit 1");
            save_as(&tree, "att-1", &[DOC]).unwrap_err();
            fs::remove_file(hook).unwrap();

            let open = branch_refresh::Refresh::Conflicted(vec![DOC.to_owned()]);
            assert_eq!(refresh_now(&tree), open);
            assert!(read_in(&tree, DOC).contains("two, both"));
            save_as(&tree, "att-2", &[DOC]).unwrap();
            assert_resolution_committed(&scene, &tree);
        },
    );
}

#[test]
fn a_death_after_the_resolution_is_staged_and_before_the_merge_commit_loses_no_text() {
    const NAME: &str =
        "a_death_after_the_resolution_is_staged_and_before_the_merge_commit_loses_no_text";
    run_in_child(NAME, || {
        if let Some(tree) = std::env::var_os(KILLED_TREE) {
            let tree = PathBuf::from(tree);
            name_for_the_hook(&tree);
            let _ = save_as(&tree, "att-1", &[DOC]);
            return;
        }
        let (scene, tree) = discussion_scene();
        let pid_file = scene.root.join("kill.pid");
        let body = format!("kill -9 \"$(cat '{}')\"; exit 1", pid_file.display());
        let hook = solved_conflict_under_a_hook(&scene, &tree, &body);
        assert_killed(process_to_kill(NAME, &tree));
        // The orphaned `git commit` holds the index until its hook has failed it.
        let git_dir = git(&tree, &["rev-parse", "--absolute-git-dir"]);
        while Path::new(&git_dir).join("index.lock").exists() {
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::remove_file(hook).unwrap();
        assert!(merging(&tree));

        // Nothing says this commit was refused, so the merge is aborted and made again.
        let saved = save_as(&tree, "att-2", &[DOC]).unwrap();
        let committed = git(&tree, &["show", &format!("HEAD:{DOC}")]);
        assert!(committed.contains("two, both"), "{saved}");
        assert_eq!(saved["refresh"]["state"], "conflicted", "{saved}");
        assert_eq!(saved["refresh"]["paths"], json!([DOC]), "{saved}");
    });
}

#[test]
fn a_failure_after_the_merge_commit_answers_with_that_commit() {
    run_in_child(
        "a_failure_after_the_merge_commit_answers_with_that_commit",
        || {
            let (scene, tree) = discussion_scene();
            solved_conflict(&scene, &tree);
            // The journal cannot take the commit's outcome.
            let journal = scene.project.join(".git/fgos");
            let body = format!(
                "find '{}' -type d -name 'branch-sync-*' -exec chmod a-w {{}} +",
                journal.display()
            );
            hook(&scene, "post-commit", &body);

            let answer = save_as(&tree, "att-1", &[DOC]);
            let writable = Command::new("chmod")
                .args(["-R", "u+w"])
                .arg(&journal)
                .status()
                .unwrap();
            assert!(writable.success());
            let merge = git(&tree, &["rev-parse", "HEAD"]);
            assert_resolution_committed(&scene, &tree);
            // The journal also holds the commit of the named paths back, and the refusal says the merge is made.
            let refused = answer.unwrap_err();
            assert_eq!(refused.code, "save-paths-not-committed", "{refused:?}");
            assert!(refused.detail.contains(&merge), "{refused:?}");
        },
    );
}

#[test]
fn a_staged_edit_and_a_staged_deletion_survive_the_abort_of_a_merge() {
    run_in_child(
        "a_staged_edit_and_a_staged_deletion_survive_the_abort_of_a_merge",
        || {
            let (scene, tree) = discussion_scene();
            let extra: Vec<String> = ["gone", "unindexed"]
                .iter()
                .map(|n| format!("plans/discussions/ds-aaaaaaaaaa-topic/{n}.md"))
                .collect();
            notes_the_trunk_changed(&scene, &tree, &extra);
            leave_an_unrecorded_merge(&scene, &tree);
            write_in(&tree, NOTES, "staged since\n");
            git(&tree, &["add", NOTES]);
            git(&tree, &["rm", "-qf", &extra[0]]);
            git(&tree, &["rm", "-q", "--cached", &extra[1]]);
            write_in(&tree, &extra[1], "kept off the index\n");

            refresh_now(&tree);
            assert!(!merging(&tree));
            assert_eq!(read_in(&tree, NOTES), "staged since\n");
            assert!(!tree.join(&extra[0]).exists());
            assert_eq!(read_in(&tree, &extra[1]), "kept off the index\n");
        },
    );
}

/// A begin asks its caller's authority; this one holds no locks to check.
struct AnyAuthority;
impl fgos_git::wal::PublicationAuthority for AnyAuthority {
    fn validate_publication_borrow(
        &self,
        _: &fgos_git::wal::Intent,
    ) -> fgos_git::wal::WalResult<()> {
        Ok(())
    }
}

// Why no existing test proves it: every other proof of `fetch_trunk` has one fetch at a time; the keeper's
// discoveries start together and each reads origin's trunk.
#[test]
fn a_fetch_of_the_trunk_waits_out_another_writer_of_the_tracking_ref() {
    run_in_child(
        "a_fetch_of_the_trunk_waits_out_another_writer_of_the_tracking_ref",
        || {
            use fgos_git::wal::{Begin, Intent, OperationKind, Outcome, Phase, Tip, Wal};
            let scene = Scene::new();
            scene.move_remote("moved.md");
            let (_, repo) = fgos_git::GitDriver::open_at(&scene.project)
                .unwrap()
                .unwrap();
            let wal = Wal::open(&repo).unwrap();
            let tracking = "refs/remotes/origin/trunk";
            let intent = Intent {
                kind: OperationKind::RemoteFetch {
                    url: scene.remote.to_str().unwrap().to_owned(),
                    refspecs: vec![format!("refs/heads/trunk:{tracking}")],
                    targets: vec![(
                        tracking.to_owned(),
                        Tip::Oid(git(&scene.project, &["rev-parse", tracking])),
                        Tip::Oid(scene.remote_tip()),
                    )],
                },
                request_digest: "a".repeat(64),
                repo_identity: wal.repository_identity().to_owned(),
                resource_set: vec![tracking.to_owned()],
                authority_binding: "another-fetch".to_owned(),
                writer_identity: "another-writer".to_owned(),
                object_format: fgos_git::ObjectFormat::Sha1,
                expected: Tip::Absent,
                next: Tip::Absent,
            };
            let Begin::Created(chain) = wal.begin("held", intent, &AnyAuthority).unwrap() else {
                panic!("the chain is new");
            };
            std::thread::scope(|scope| {
                let fetch = scope.spawn(|| {
                    branch_refresh::fetch_trunk(&scene.project, SHAPER, None)
                        .map(|name| name.as_str().to_owned())
                });
                std::thread::sleep(Duration::from_millis(300));
                let chain = wal.append(&chain, Phase::Prepared).unwrap();
                let chain = wal
                    .append(
                        &chain,
                        Phase::TargetAttempt {
                            prior_target_attempt: None,
                            expected: Tip::Absent,
                            next: Tip::Absent,
                        },
                    )
                    .unwrap();
                wal.append(
                    &chain,
                    Phase::Outcome(Outcome::Transfer {
                        acknowledged: false,
                        unknown: false,
                        observations: vec![],
                        details: vec![],
                    }),
                )
                .unwrap();
                drop(wal);
                assert_eq!(fetch.join().unwrap(), Ok(tracking.to_owned()));
            });
            assert_eq!(
                git(&scene.project, &["rev-parse", "origin/trunk"]),
                scene.remote_tip()
            );
        },
    );
}
