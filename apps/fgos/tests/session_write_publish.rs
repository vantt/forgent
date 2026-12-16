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

/// A repository on `trunk` with a bare remote and a second clone, the state root and home of the process, the
/// project's land gates, and the head's request socket served from its envelope.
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
        scene.gates("nothing/**", "true");
        scene
    }

    /// The project's one land gate: `run`, only for paths matching `when`.
    fn gates(&self, when: &str, run: &str) {
        fs::write(
            self.project.join(".fgos/config.yaml"),
            format!("land:\n  gates:\n    - run: {run:?}\n      when: [{when:?}]\n"),
        )
        .unwrap();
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

    // 3. The remote moves outside fgos while the land runs: the push is rejected, the commit is undone, and the
    // land starts over from a fresh sync, so the write ends on the remote with no hand push. A remote that moves
    // on every try ends `land-retries-exhausted` with local main not ahead of the remote and the bytes in place; the
    // next write is not refused `write-branch-ahead`.
    let mover = scene.root.join("mover.sh");
    let marker = scene.root.join("moved-once");
    fs::write(
        &mover,
        format!(
            "[ -e {m} ] && exit 0; touch {m}; cd {o} && git pull -q --ff-only origin trunk && echo x > moved-late.md && git add . && git commit -qm late && git push -q origin trunk\n",
            m = marker.display(),
            o = scene.other.display()
        ),
    )
    .unwrap();
    scene.gates("docs/**", &format!("sh {}", mover.display()));
    let reply = scene.write("docs/note.md", "third\n");
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"]["bytes"], 6);
    let commit = reply["data"]["commit"]
        .as_str()
        .expect("published")
        .to_owned();
    assert_eq!(commit, scene.remote_tip(), "{reply}");
    assert!(scene.project.join("moved-late.md").exists());
    assert_eq!(
        git(&scene.project, &["rev-parse", "refs/heads/trunk"]),
        scene.remote_tip(),
        "local main equals the remote tip"
    );
    let tip = scene.remote_tip();
    let reply = scene.write("docs/note.md", "fourth\n");
    assert_eq!(
        reply["result"], "done",
        "a later write is not refused: {reply}"
    );
    assert_ne!(scene.remote_tip(), tip);

    a_publish_settles_the_pending_chain_of_a_killed_writer_then_publishes(&scene);
    a_new_backlog_item_is_created_validated_and_indexed_in_one_commit(&scene);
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
/// validates the item contract and its `<id>-<slug>.md` name, regenerates `plans/backlog.md` and commits both in one
/// published commit; an invalid item, a misnamed one and a nested path publish nothing. (A step of the scene's one
/// scenario.)
fn a_new_backlog_item_is_created_validated_and_indexed_in_one_commit(scene: &Scene) {
    fs::create_dir_all(scene.project.join("plans/backlog")).unwrap();
    let path = "plans/backlog/p-abcdefghi2-first-item.md";
    let reply = scene.write(path, &item_text("p-abcdefghi2", "First item"));
    assert_eq!(reply["result"], "done", "{reply}");
    let commit = reply["data"]["commit"]
        .as_str()
        .expect("published")
        .to_owned();
    assert_eq!(commit, scene.remote_tip(), "the remote holds the commit");
    let mut files: Vec<String> = git(
        &scene.project,
        &["show", "--format=", "--name-only", &commit],
    )
    .lines()
    .map(str::to_owned)
    .collect();
    files.sort();
    assert_eq!(files, ["plans/backlog.md", path]);
    let index = fs::read_to_string(scene.project.join("plans/backlog.md")).unwrap();
    assert!(
        index.contains(
            "[p-abcdefghi2](backlog/p-abcdefghi2-first-item.md) | First item | proposed | P2"
        ),
        "{index}"
    );
    assert_eq!(
        git(&scene.project, &["status", "--porcelain", "--", "plans"]),
        ""
    );

    // A second item joins the same index; replacing the first keeps one row each.
    let second = "plans/backlog/p-bcdefghij2-second.md";
    let reply = scene.write(second, &item_text("p-bcdefghij2", "Second"));
    assert_eq!(reply["result"], "done", "{reply}");
    let index = fs::read_to_string(scene.project.join("plans/backlog.md")).unwrap();
    assert_eq!(index.matches("| [p-").count(), 2, "{index}");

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

    // A duplicate id is refused by the portfolio check and leaves no file behind.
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

    // An untracked stray item file never reaches the committed index.
    fs::write(
        scene.project.join("plans/backlog/p-stray23456-stray.md"),
        item_text("p-stray23456", "Stray"),
    )
    .unwrap();
    let last = scene.write(
        "plans/backlog/p-fghij23456-last.md",
        &item_text("p-fghij23456", "Last"),
    );
    assert_eq!(last["result"], "done", "{last}");
    let commit = last["data"]["commit"].as_str().expect("published");
    let committed = git(
        &scene.project,
        &["show", &format!("{commit}:plans/backlog.md")],
    );
    assert!(committed.contains("p-fghij23456"), "{committed}");
    assert!(!committed.contains("p-stray23456"), "{committed}");
}

// ---- the portfolio checkpoint over the real record ----------------------------------------------------------------
//
// The reverse load, the render, the close of cited items and the owner question, over the work-item crate's real
// `classify` and render functions and the door's real fold; the stream is an in-memory `ItemLog`. What the land does
// with the answer (commits it, settles the pending files) is owned by `packages/supervision/rust/tests/land.rs`.

mod checkpoint {
    use super::backlog_door::{CompiledRegistry, Door, NewRow, SetItem, SystemClock, WriteOpts};
    use super::session_write_publish::{
        checkpoint_close_items, checkpoint_load, checkpoint_settle, owner_question_input,
        CheckpointEnv, OwnerQuestion, RenderLedger, StoreSnapshot,
    };
    use fgos_supervision::land::{
        Checkpoint, CheckpointCaller, CheckpointRequest, ClosingRow, PlanRows, Settlement,
    };
    use fgos_supervision::pending::{PendingFile, PendingFileStore};
    use fgos_work_item::{Caller, CallerInfo, ClaimHolder, ClaimRef, Event, ItemLog, Refusal};
    use std::cell::RefCell;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    const ID: &str = "p-aaaaaaaaaa";
    const PATH: &str = "plans/backlog/p-aaaaaaaaaa-a-row.md";

    #[derive(Clone, Default)]
    struct MemoryLog(Arc<Mutex<Vec<(u64, Event)>>>, Arc<AtomicBool>);

    impl MemoryLog {
        /// While on, every append is refused: a store that cannot be written for a moment.
        fn refuse_appends(&self, on: bool) {
            self.1.store(on, Ordering::SeqCst);
        }
    }

    impl ItemLog for MemoryLog {
        fn append(&self, event: &Event) -> Result<(), Refusal> {
            if self.1.load(Ordering::SeqCst) {
                return Err(Refusal::new("store-unavailable"));
            }
            let mut events = self.0.lock().unwrap();
            let at = events.len() as u64 + 1;
            events.push((at, event.clone()));
            Ok(())
        }
        fn read_since(&self, sequence: u64) -> Result<Vec<(u64, Event)>, Refusal> {
            Ok(self
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|(at, _)| *at > sequence)
                .cloned()
                .collect())
        }
    }

    fn fixture_caller() -> CheckpointCaller {
        CheckpointCaller {
            handle: "fixture".into(),
            roles: vec![],
            machine: "m1".into(),
            is_agent: true,
        }
    }

    struct Who;

    impl Caller for Who {
        fn caller(&self) -> Result<CallerInfo, Refusal> {
            Ok(CallerInfo {
                handle: "sam".into(),
                roles: vec!["lead".into()],
                machine: "m1".into(),
                is_agent: false,
            })
        }
    }

    struct NoClaims;

    impl ClaimRef for NoClaims {
        fn create(&self, _: &str, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
            Err(Refusal::new("claims-unavailable"))
        }
        fn advance(&self, _: &str, _: &str, _: &str) -> Result<ClaimHolder, Refusal> {
            Err(Refusal::new("claims-unavailable"))
        }
        fn read_holder(&self, _: &str) -> Result<Option<ClaimHolder>, Refusal> {
            Ok(None)
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), Refusal> {
            Err(Refusal::new("claims-unavailable"))
        }
    }

    fn scratch(label: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("fgos-checkpoint-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("plans/backlog")).unwrap();
        fs::create_dir_all(dir.join("domains/coding")).unwrap();
        fs::write(
            dir.join("domains/coding/compiled.json"),
            r#"{"registry":{"classification":{"kind":["task"]},"statusLayerB":{}}}"#,
        )
        .unwrap();
        fs::canonicalize(dir).unwrap()
    }

    /// The file a new row is added with: its prose and a frontmatter that names the id (the render fills the rest).
    fn row_file() -> String {
        format!("---\nid: {ID}\ntitle: A row\n---\n\n# Why\n\nbecause\n")
    }

    struct Scene {
        main: PathBuf,
        log: MemoryLog,
        pending: PendingFileStore,
        asked: RefCell<Vec<OwnerQuestion>>,
        committed: RefCell<std::collections::BTreeMap<String, String>>,
    }

    impl Scene {
        fn new(label: &str) -> Self {
            let main = scratch(label);
            let pending = PendingFileStore::under(&main);
            Self {
                main,
                log: MemoryLog::default(),
                pending,
                asked: RefCell::default(),
                committed: RefCell::default(),
            }
        }

        fn with_door<T>(&self, run: impl FnOnce(&Door<'_>, &CheckpointEnv<'_>) -> T) -> T {
            let registry = CompiledRegistry {
                root: self.main.clone(),
            };
            let door = Door {
                log: &self.log,
                caller: &Who,
                registry: &registry,
                clock: &SystemClock,
                claims: &NoClaims,
                pending: &self.pending,
            };
            let ask = |q: &OwnerQuestion| {
                self.asked.borrow_mut().push(q.clone());
                Ok(())
            };
            let env = CheckpointEnv {
                door: &door,
                main: &self.main,
                ask: &ask,
            };
            run(&door, &env)
        }

        fn add_row(&self) {
            self.with_door(|door, _| {
                door.add(
                    &NewRow {
                        id: ID.into(),
                        title: "A row".into(),
                        priority: "P2".into(),
                        area: "supervision".into(),
                        domain: "coding".into(),
                        work_type: "task".into(),
                        path: PATH.into(),
                        prose: row_file(),
                    },
                    &WriteOpts::default(),
                )
                .unwrap();
            });
        }

        /// One land: the checkpoint over `committing`, its files written into the checkout, the pending files
        /// cleared and the ledger recorded, as the publish step does after the push.
        fn land(&self, committing: &[&str]) -> Result<Checkpoint, String> {
            self.land_closing(committing, &[])
        }

        /// [`Scene::land`] for a land whose plan turns done citing `closing` (items the store knows).
        fn land_closing(
            &self,
            committing: &[&str],
            closing: &[String],
        ) -> Result<Checkpoint, String> {
            self.land_closing_between(committing, closing, &|| {})
        }

        /// [`Scene::land_closing`] with `between` run once the files are written and before the settle: what happens
        /// to the store after the checkpoint judged the land and before the publish replays its writes.
        fn land_closing_between(
            &self,
            committing: &[&str],
            closing: &[String],
            between: &dyn Fn(),
        ) -> Result<Checkpoint, String> {
            let pending = self.pending.list().unwrap();
            let closing: Vec<ClosingRow> = closing
                .iter()
                .map(|id| ClosingRow {
                    id: id.clone(),
                    plan: "demo".to_owned(),
                })
                .collect();
            // A land that closes rows judged the plan that cites them.
            let judged: Vec<String> = if closing.is_empty() {
                Vec::new()
            } else {
                vec!["demo".to_owned()]
            };
            let mut all: Vec<String> = committing.iter().map(|s| s.to_string()).collect();
            all.extend(pending.iter().map(|f| f.path.clone()));
            let committed = self.committed.borrow().clone();
            let base = |path: &str| Ok(committed.get(path).cloned());
            let caller = fixture_caller();
            let answer = self.with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &self.main,
                        committing: &all,
                        pending: &pending,
                        closing: &closing,
                        judged: &judged,
                        caller: &caller,
                        base: &base,
                    },
                )
            });
            let answer = answer.map_err(|why| format!("{}: {}", why.code, why.detail))?;
            // The land commits the plan it judged and accepted, whether or not its settle later fails.
            if answer.unclosed.is_none() && !judged.is_empty() {
                if let Ok(plan) = fs::read_to_string(self.main.join("plans/demo/plan.md")) {
                    self.committed
                        .borrow_mut()
                        .insert("plans/demo/plan.md".to_owned(), plan);
                }
            }
            for file in &answer.files {
                let full = self.main.join(&file.path);
                match &file.bytes {
                    Some(bytes) => {
                        fs::create_dir_all(full.parent().unwrap()).unwrap();
                        fs::write(full, bytes).unwrap();
                    }
                    None => {
                        let _ = fs::remove_file(full);
                    }
                }
            }
            between();
            // The publish step's own settle: the deferred store writes, the pending files, the render record.
            self.with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &self.pending,
                    &Settlement {
                        caller: &caller,
                        files: &pending,
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                )
            })?;
            let mut tip = self.committed.borrow_mut();
            for path in &all {
                if let Ok(text) = fs::read_to_string(self.main.join(path)) {
                    tip.insert(path.clone(), text);
                }
            }
            for file in &answer.files {
                match &file.bytes {
                    Some(bytes) => {
                        if let Ok(text) = String::from_utf8(bytes.clone()) {
                            tip.insert(file.path.clone(), text);
                        }
                    }
                    None => {
                        tip.remove(&file.path);
                    }
                }
            }
            Ok(answer)
        }

        fn read(&self, path: &str) -> String {
            fs::read_to_string(self.main.join(path)).unwrap()
        }

        fn write(&self, path: &str, text: &str) {
            let full: &Path = &self.main.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, text).unwrap();
        }

        fn item(&self) -> fgos_work_item::model::item::Item {
            self.with_door(|door, _| door.view().unwrap().items[ID].clone())
        }
    }

    /// The row recorded as delivered, the way the delivering session's own event would be: the door's `set` cannot
    /// reach `delivered` for a caller that holds no item claim, and `done` is reachable only from it.
    fn deliver(scene: &Scene) {
        use fgos_work_item::model::event::{Envelope, StatusSet, Writer};
        let base = scene.with_door(|door, _| door.view().unwrap().version(ID).to_owned());
        scene
            .log
            .append(&Event::StatusSet(StatusSet {
                id: ID.into(),
                status: "delivered".into(),
                status_b: None,
                status_c: None,
                status_category: "active".into(),
                reason: None,
                park_reason: None,
                not_before: None,
                waiting_on: None,
                envelope: Envelope {
                    writer: Writer {
                        kind: Some("person".into()),
                        session_id: None,
                        handle: "sam".into(),
                        roles: vec![],
                        persona: None,
                        pane: None,
                        machine: "m1".into(),
                        author: None,
                        commit: None,
                    },
                    base_version: base,
                    idempotency_key: "deliver".into(),
                    at: "2026-12-10T00:00:00Z".into(),
                },
            }))
            .unwrap();
        // The stage a delivered item holds: the last (here the only) stage of the default workflow.
        scene
            .log
            .append(&Event::StageSet(fgos_work_item::model::event::StageSet {
                id: ID.into(),
                stage: "execute".into(),
                step: None,
                workflow: None,
                workflow_digest: None,
                envelope: Envelope {
                    writer: Writer {
                        kind: Some("person".into()),
                        session_id: None,
                        handle: "sam".into(),
                        roles: vec![],
                        persona: None,
                        pane: None,
                        machine: "m1".into(),
                        author: None,
                        commit: None,
                    },
                    base_version: "deliver".into(),
                    idempotency_key: "deliver-stage".into(),
                    at: "2026-12-10T00:00:00Z".into(),
                },
            }))
            .unwrap();
    }

    /// The row's status set through the door, as a person on this host sets it.
    fn set_status(scene: &Scene, status: &str) {
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    status: Some(status.to_owned()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
    }

    /// A scene whose one row has been added and landed once, so its file is the last render.
    fn rendered_row(label: &str) -> Scene {
        let scene = Scene::new(label);
        scene.add_row();
        scene.land(&[]).unwrap();
        scene
    }

    #[test]
    fn checkpoint_load_renders_a_new_row_from_the_store_and_carries_it() {
        let scene = Scene::new("new-row");
        scene.add_row();
        let answer = scene.land(&[]).unwrap();
        assert!(answer.files.iter().any(|f| f.path == PATH), "{answer:?}");
        let text = scene.read(PATH);
        assert!(text.contains("status: backlog"), "{text}");
        assert!(text.contains("# Why\n\nbecause"), "prose is kept: {text}");
        assert_eq!(answer.rendered.len(), 1);
        assert_eq!(answer.rendered[0].target, ID);
        // The ledger now holds it: a second checkpoint with nothing changed writes no item file.
        let again = scene.land(&[PATH]).unwrap();
        assert!(again.files.iter().all(|f| f.path != PATH), "{again:?}");
        assert!(again.rendered.is_empty());
    }

    #[test]
    fn reverse_load_imports_valid_edit_with_the_commit_writer() {
        let scene = rendered_row("import");
        let edited = scene
            .read(PATH)
            .replace("title: A row", "title: A better row");
        scene.write(PATH, &edited);
        scene.land(&[PATH]).unwrap();
        assert_eq!(scene.item().title, "A better row");
        assert!(scene.asked.borrow().is_empty());
        // The event is attributed to the commit's writer (the request's), not to the landing process.
        let events = scene.log.0.lock().unwrap();
        let last = &events.last().unwrap().1;
        assert_eq!(last.envelope().writer.handle, "fixture");
        drop(events);
        assert!(scene.read(PATH).contains("title: A better row"));
    }

    #[test]
    fn reverse_load_refuses_invalid_edit() {
        let scene = rendered_row("refuse");
        let edited = scene
            .read(PATH)
            .lines()
            .filter(|l| !l.starts_with("title:"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        scene.write(PATH, &edited);
        let events = scene.log.0.lock().unwrap().len();
        let refusal = scene.land(&[PATH]).unwrap_err();
        assert!(
            refusal.starts_with("land-reverse-load-refused"),
            "{refusal}"
        );
        assert!(refusal.contains("title"), "{refusal}");
        assert_eq!(scene.item().title, "A row", "nothing was imported");
        assert_eq!(scene.log.0.lock().unwrap().len(), events);
    }

    #[test]
    fn reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value() {
        let scene = rendered_row("both-sides");
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("the store".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        // The file changed the same field after the render.
        let rendered = scene.read(PATH);
        let edited = rendered.replace("\n---\n", "\nwaitingOn: the file\n---\n");
        scene.write(PATH, &edited);
        // An item-only land has no plan or discussion to file the question under: it is refused by name, nothing asked.
        let refusal = scene.land(&[PATH]).unwrap_err();
        assert!(
            refusal.starts_with("land-question-ref-missing"),
            "{refusal}"
        );
        assert!(scene.asked.borrow().is_empty());
        // Landed with its plan, the question is filed under the plan's ref.
        scene
            .land(&[PATH, "plans/260101-0000-demo/plan.md"])
            .unwrap();
        assert_eq!(scene.asked.borrow()[0].reference, "plan:260101-0000-demo");
        assert_eq!(scene.asked.borrow().len(), 1, "one question");
        assert_eq!(scene.asked.borrow()[0].store_value, "the store");
        assert_eq!(scene.asked.borrow()[0].file_value, "the file");
        assert_eq!(scene.item().waiting_on.as_deref(), Some("the store"));
        assert!(scene.read(PATH).contains("waitingOn: the store"));
        // The same both-sides change met again (a retried land) is not asked twice.
        scene.write(PATH, &edited);
        scene.land(&[PATH]).unwrap();
        assert_eq!(scene.asked.borrow().len(), 1);
        let input = owner_question_input(&scene.asked.borrow()[0]);
        assert_eq!(input["parts"]["options"].as_array().unwrap().len(), 2);
        assert!(input["parts"]["default"].is_string());

        // Discussion ordinals count per discussion, never across all questions on this machine.
        let set_waiting = |text: &str, val: &str| {
            let without: Vec<&str> = text
                .lines()
                .filter(|l| !l.starts_with("waitingOn:"))
                .collect();
            format!("{}\n", without.join("\n"))
                .replace("\n---\n", &format!("\nwaitingOn: {val}\n---\n"))
        };
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store-q1".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let edited_q1 = set_waiting(&scene.read(PATH), "file-q1");
        scene.write(PATH, &edited_q1);
        scene
            .land(&[PATH, "plans/discussions/ds-1111111111-alpha/DISCUSSION.md"])
            .unwrap();
        assert_eq!(
            scene.asked.borrow().last().unwrap().reference,
            "discussion:ds-1111111111-alpha#Q1",
            "first question on alpha starts at #Q1 despite earlier plan question"
        );

        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store-q2".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let edited_q2 = set_waiting(&scene.read(PATH), "file-q2");
        scene.write(PATH, &edited_q2);
        scene
            .land(&[PATH, "plans/discussions/ds-1111111111-alpha/DISCUSSION.md"])
            .unwrap();
        assert_eq!(
            scene.asked.borrow().last().unwrap().reference,
            "discussion:ds-1111111111-alpha#Q2",
            "second question on alpha advances to #Q2"
        );

        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store-beta".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let edited_beta = set_waiting(&scene.read(PATH), "file-beta");
        scene.write(PATH, &edited_beta);
        scene
            .land(&[PATH, "plans/discussions/ds-2222222222-beta/DISCUSSION.md"])
            .unwrap();
        assert_eq!(
            scene.asked.borrow().last().unwrap().reference,
            "discussion:ds-2222222222-beta#Q1",
            "first question on beta starts at #Q1"
        );
    }

    #[test]
    fn checkpoint_renders_changed_items() {
        let scene = rendered_row("changed");
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("a review".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        // The land names a plan file, not the item: the item changed in the store still renders.
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let answer = scene.land(&["plans/demo/plan.md"]).unwrap();
        let item = answer
            .files
            .iter()
            .find(|f| f.path == PATH)
            .expect("item rendered");
        assert!(
            String::from_utf8_lossy(item.bytes.as_ref().unwrap()).contains("waitingOn: a review")
        );
        assert_eq!(answer.rendered.iter().filter(|b| b.target == ID).count(), 1);
        assert_eq!(answer.rendered[0].sha.len(), 40);
    }

    #[test]
    fn checkpoint_renders_artifact_facts() {
        let scene = rendered_row("artifact");
        let plan = "---\nstatus: draft\n---\n\n# Demo\n\n| ID | Title | Depends on | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 01 | one | - | src/** | 1 | pending |\n";
        scene.write("plans/demo/plan.md", plan);
        scene.with_door(|door, _| {
            door.set_artifact("plan:demo", "ready", None, None, &WriteOpts::default())
                .unwrap();
            door.set_artifact(
                "plan:demo#phase-01",
                "done",
                None,
                None,
                &WriteOpts::default(),
            )
            .unwrap();
        });
        scene.land(&["plans/demo/plan.md"]).unwrap();
        let text = scene.read("plans/demo/plan.md");
        assert!(text.contains("status: ready"), "{text}");
        assert!(
            text.contains("| 01 | one | - | src/** | 1 | done |"),
            "{text}"
        );
        // A hand edit of the rendered status is imported like any frontmatter edit.
        scene.write(
            "plans/demo/plan.md",
            &text.replace("status: ready", "status: done"),
        );
        scene.land(&["plans/demo/plan.md"]).unwrap();
        let status =
            scene.with_door(|door, _| door.view().unwrap().artifacts["plan:demo"].status.clone());
        assert_eq!(status.as_deref(), Some("done"));
    }

    #[test]
    fn a_plan_turning_done_closes_the_cited_items_it_knows_through_the_store() {
        let scene = rendered_row("close");
        // An item not yet delivered is refused by the status table, with its code, and nothing is written.
        let ask = |rows: &[&str]| {
            vec![PlanRows {
                plan: "demo".to_owned(),
                rows: rows.iter().map(|id| id.to_string()).collect(),
            }]
        };
        // A backlog row is accepted: a done plan closes it.
        let accepted = scene
            .with_door(|_, env| checkpoint_close_items(env, &StoreSnapshot::default(), &ask(&[ID])))
            .unwrap();
        assert!(accepted[0].refused.is_none(), "{accepted:?}");
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        let snapshot = StoreSnapshot::default();
        let refused = scene
            .with_door(|_, env| checkpoint_close_items(env, &snapshot, &ask(&[ID])))
            .unwrap();
        let refusal = refused[0]
            .refused
            .as_ref()
            .expect("the table refuses the row");
        assert_eq!(refusal.row, ID);
        assert_eq!(refusal.refusal.code, "transition-not-allowed");
        set_status(&scene, "todo");
        deliver(&scene);
        let answered = scene
            .with_door(|_, env| {
                checkpoint_close_items(env, &StoreSnapshot::default(), &ask(&[ID, "p-zzzzzzzzzz"]))
            })
            .unwrap();
        assert_eq!(answered.len(), 1);
        assert_eq!(answered[0].unknown, vec!["p-zzzzzzzzzz".to_owned()]);
        assert!(answered[0].refused.is_none());
        assert_eq!(
            scene.item().status,
            "delivered",
            "the query writes nothing: the close waits for the publish"
        );
        // The checkpoint renders the new status into the file (a closed item's file then sits in the archive), and
        // the store is written once the land is published.
        let events = scene.log.0.lock().unwrap().len();
        scene.land_closing(&[], &[ID.to_owned()]).unwrap();
        assert_eq!(scene.item().status, "done");
        assert!(scene
            .read("plans/backlog-archive/p-aaaaaaaaaa-a-row.md")
            .contains("status: done"));
        // Already closed: nothing more is written.
        let events_after = scene.log.0.lock().unwrap().len();
        assert!(events_after > events);
        scene
            .with_door(|_, env| checkpoint_close_items(env, &StoreSnapshot::default(), &ask(&[ID])))
            .unwrap();
        assert_eq!(scene.log.0.lock().unwrap().len(), events_after);
    }

    const DONE_DEMO: &str = "---\nstatus: done\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n";
    const ARCHIVED: &str = "plans/backlog-archive/p-aaaaaaaaaa-a-row.md";

    #[test]
    fn a_close_that_fails_after_the_publish_is_recovered_by_the_next_land() {
        let scene = rendered_row("close-recovers");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        let failed = scene
            .land_closing_between(&[], &[ID.to_owned()], &|| scene.log.refuse_appends(true))
            .unwrap_err();
        scene.log.refuse_appends(false);
        assert!(failed.contains(&format!("close {ID}")), "{failed}");
        assert_eq!(scene.item().status, "backlog", "the store write failed");
        let ledger = RenderLedger::read(&scene.main).unwrap();
        assert_ne!(
            ledger.renders[ID].path, ARCHIVED,
            "a row whose close failed keeps no record of the render that said done: {:?}",
            ledger.renders[ID]
        );
        // What the failed land published is the tip the next land reads against.
        scene.committed.borrow_mut().remove(PATH);
        scene
            .committed
            .borrow_mut()
            .insert(ARCHIVED.to_owned(), scene.read(ARCHIVED));
        scene.land(&[ARCHIVED]).unwrap();
        assert_eq!(scene.item().status, "done");
    }

    /// What a land that failed in its settle published is the tip the next land reads against: the archived file.
    fn adopt_archived_as_tip(scene: &Scene) {
        scene.committed.borrow_mut().remove(PATH);
        scene
            .committed
            .borrow_mut()
            .insert(ARCHIVED.to_owned(), scene.read(ARCHIVED));
    }

    #[test]
    fn a_row_blocked_between_load_and_settle_keeps_its_value_and_never_stops_a_later_land() {
        let scene = rendered_row("blocked-between-load-and-settle");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        let failed = scene
            .land_closing_between(&[], &[ID.to_owned()], &|| {
                set_status(&scene, "todo");
                set_status(&scene, "blocked");
            })
            .unwrap_err();
        assert!(failed.contains(&format!("close {ID}")), "{failed}");
        assert_eq!(scene.item().status, "blocked");
        adopt_archived_as_tip(&scene);
        // The row's file says done and the table has no way from blocked to done: the next land, whatever it commits,
        // keeps the store's value and names the plan and the row.
        let answer = scene
            .land(&[])
            .expect("a row nobody can close does not stop an unrelated land");
        assert!(
            answer
                .notes
                .iter()
                .any(|note| note.contains("demo") && note.contains(ID)),
            "{:?}",
            answer.notes
        );
        assert_eq!(scene.item().status, "blocked");
        assert!(scene.asked.borrow().is_empty());
        assert!(
            scene.read(ARCHIVED).contains("status: blocked"),
            "the row's file is rendered back from the store: {}",
            scene.read(ARCHIVED)
        );
        scene
            .land(&[])
            .expect("a further unrelated land also succeeds");
        assert_eq!(scene.item().status, "blocked");
        assert!(scene.asked.borrow().is_empty(), "nothing was asked");
    }

    #[test]
    fn a_row_set_todo_after_the_last_render_is_closed_by_the_recovery_of_a_failed_close() {
        let scene = rendered_row("todo-then-failed-close");
        set_status(&scene, "todo");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        scene
            .land_closing_between(&[], &[ID.to_owned()], &|| scene.log.refuse_appends(true))
            .unwrap_err();
        scene.log.refuse_appends(false);
        assert_eq!(scene.item().status, "todo", "the store write failed");
        adopt_archived_as_tip(&scene);
        scene.land(&[ARCHIVED]).unwrap();
        assert_eq!(scene.item().status, "done");
        assert!(
            scene.asked.borrow().is_empty(),
            "done is final: no owner is asked: {:?}",
            scene.asked.borrow()
        );
    }

    #[test]
    fn a_row_set_todo_is_closed_by_the_recovery_of_a_failed_close_when_the_render_ledger_is_empty()
    {
        let scene = rendered_row("todo-then-failed-close-no-ledger");
        set_status(&scene, "todo");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        scene
            .land_closing_between(&[], &[ID.to_owned()], &|| scene.log.refuse_appends(true))
            .unwrap_err();
        scene.log.refuse_appends(false);
        adopt_archived_as_tip(&scene);
        fs::remove_file(scene.main.join(".fgos/cache/work-render.json")).unwrap();
        scene.land(&[ARCHIVED]).unwrap();
        assert_eq!(scene.item().status, "done");
        assert!(
            scene.asked.borrow().is_empty(),
            "done is final: no owner is asked: {:?}",
            scene.asked.borrow()
        );
    }

    #[test]
    fn a_row_that_stops_closing_after_the_land_asked_is_answered_with_its_plan_and_row_and_writes_nothing(
    ) {
        let scene = rendered_row("row-changed-after-ask");
        scene.write("plans/demo/plan.md", DONE_DEMO);
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        let answer = scene
            .land_closing(&[], &[ID.to_owned()])
            .expect("the load answers instead of refusing: the land decides");
        let unclosed = answer
            .unclosed
            .as_ref()
            .expect("the row the table will not close");
        assert_eq!(unclosed.plan, "demo");
        assert_eq!(unclosed.row, ID);
        assert_eq!(unclosed.code, "transition-not-allowed");
        assert!(
            answer.files.is_empty()
                && answer.rendered.is_empty()
                && answer.after_publish.is_empty()
                && answer.notes.is_empty(),
            "an answer that names an unclosed row carries no writes: {answer:?}"
        );
        assert_eq!(scene.item().status, "blocked");
    }

    #[test]
    fn a_plan_the_land_judged_closes_a_row_whose_file_says_done_though_its_own_file_says_running() {
        let scene = rendered_row("judged-plan-closes");
        scene.write(
            "plans/demo/plan.md",
            "---\nstatus: running\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n",
        );
        scene.write(
            PATH,
            &scene.read(PATH).replace("status: backlog", "status: done"),
        );
        let pending = scene.pending.list().unwrap();
        let committing = vec![PATH.to_owned()];
        let caller = fixture_caller();
        let tip = scene.committed.borrow().clone();
        let load = |judged: &[String]| {
            let base = |path: &str| Ok(tip.get(path).cloned());
            scene.with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &committing,
                        pending: &pending,
                        closing: &[],
                        judged,
                        caller: &caller,
                        base: &base,
                    },
                )
            })
        };
        assert!(
            load(&[]).is_err(),
            "no plan the land judged and none done: the hand-set done is refused"
        );
        let answer = load(&["demo".to_owned()]).expect("the judged plan closes the row");
        assert!(
            answer
                .after_publish
                .iter()
                .any(|write| write.contains("SetStatus") && write.contains("demo")),
            "{:?}",
            answer.after_publish
        );
    }

    #[test]
    fn a_hand_set_done_on_a_blocked_row_is_answered_unclosed_with_its_judged_plan_and_writes_nothing(
    ) {
        let scene = rendered_row("judged-plan-hand-set-done-blocked");
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        scene.write(
            "plans/demo/plan.md",
            "---\nstatus: running\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n",
        );
        scene.write(
            PATH,
            &scene.read(PATH).replace("status: backlog", "status: done"),
        );
        let pending = scene.pending.list().unwrap();
        let committing = vec![PATH.to_owned(), "plans/demo/plan.md".to_owned()];
        let caller = fixture_caller();
        let tip = scene.committed.borrow().clone();
        let base = |path: &str| Ok(tip.get(path).cloned());
        let judged = vec!["demo".to_owned()];
        let answer = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &committing,
                        pending: &pending,
                        closing: &[],
                        judged: &judged,
                        caller: &caller,
                        base: &base,
                    },
                )
            })
            .expect("the load answers; the land decides");
        let unclosed = answer
            .unclosed
            .as_ref()
            .expect("the table has no way from blocked to done");
        assert_eq!(unclosed.plan, "demo");
        assert_eq!(unclosed.row, ID);
        assert_eq!(unclosed.code, "transition-not-allowed");
        assert!(
            answer.files.is_empty() && answer.after_publish.is_empty(),
            "{answer:?}"
        );
        assert_eq!(scene.item().status, "blocked");
    }

    #[test]
    fn a_judged_plan_answers_for_a_blocked_row_before_a_plan_already_done_at_the_tip_that_sorts_first(
    ) {
        let scene = rendered_row("judged-plan-before-tip-done");
        set_status(&scene, "todo");
        set_status(&scene, "blocked");
        scene.write(
            "plans/demo/plan.md",
            "---\nstatus: running\nsource:\n  - p-aaaaaaaaaa\n---\n\n# Demo\n",
        );
        scene
            .committed
            .borrow_mut()
            .insert("plans/aaa-first/plan.md".to_owned(), DONE_DEMO.to_owned());
        scene.write("plans/aaa-first/plan.md", DONE_DEMO);
        scene.write(
            PATH,
            &scene.read(PATH).replace("status: backlog", "status: done"),
        );
        let pending = scene.pending.list().unwrap();
        let committing = vec![PATH.to_owned(), "plans/demo/plan.md".to_owned()];
        let caller = fixture_caller();
        let tip = scene.committed.borrow().clone();
        let base = |path: &str| Ok(tip.get(path).cloned());
        let load = |judged: &[String]| {
            scene.with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &committing,
                        pending: &pending,
                        closing: &[],
                        judged,
                        caller: &caller,
                        base: &base,
                    },
                )
            })
        };
        let answer = load(&["demo".to_owned()]).expect("the load answers; the land decides");
        let unclosed = answer
            .unclosed
            .as_ref()
            .expect("the judged plan cannot close a blocked row");
        assert_eq!(unclosed.plan, "demo");
        assert_eq!(unclosed.row, ID);
        assert_eq!(scene.item().status, "blocked");
        let kept = load(&[]).expect("with no judged plan the store keeps its value");
        assert!(kept.unclosed.is_none(), "{kept:?}");
        assert!(
            kept.notes.iter().any(|note| note.contains("aaa-first")),
            "the note names the plan done at the tip: {:?}",
            kept.notes
        );
        assert_eq!(scene.item().status, "blocked");
    }

    #[test]
    fn a_left_over_done_in_a_plan_file_nobody_judged_is_neither_rendered_nor_shown_in_the_index() {
        let scene = rendered_row("left-over-done");
        let plan = "plans/demo/plan.md";
        let ready = format!(
            "---\nstatus: ready\nsource:\n  - {ID}\n---\n\n# Demo\n\n| ID | Title | Depends on | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 01 | one | - | src/** | 1 | pending |\n"
        );
        scene
            .committed
            .borrow_mut()
            .insert(plan.to_owned(), ready.clone());
        // The ready plan was landed and rendered: this machine's record holds the render, and so does the tip.
        let position = scene.with_door(|_, env| env.door.log.read_since(0).unwrap().len() as u64);
        RenderLedger::record(
            &scene.main,
            &[fgos_supervision::land::RenderedBlob {
                target: "plan:demo".to_owned(),
                path: plan.to_owned(),
                sha: fgos_work_item::render::blob_sha(&ready),
                text: ready.clone(),
                version: "v0".to_owned(),
                position,
            }],
        )
        .unwrap();
        // The checkout's file says `done`, which no land committed or judged; the store holds only a phase fact.
        // The reverse load compares the tip's file with the last render, never the checkout's file: the hand-made
        // `done` is not imported, not refused, and the target never reads it.
        scene.write(plan, &ready.replace("status: ready", "status: done"));
        scene.with_door(|door, _| {
            door.set_artifact(
                "plan:demo#phase-01",
                "done",
                None,
                None,
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let answer = scene.land(&[]).unwrap();
        assert!(
            answer.files.iter().all(|f| f.path != plan),
            "a plan nobody judged is not written: {:?}",
            answer.files
        );
        assert!(
            answer.rendered.iter().all(|b| b.target != "plan:demo"),
            "and its render record is left alone"
        );
        let index = answer
            .files
            .iter()
            .find(|f| f.path == "plans/backlog.md")
            .expect("the index is rendered from the store");
        let index = String::from_utf8(index.bytes.clone().unwrap()).unwrap();
        assert!(
            index.contains("[demo](demo/plan.md) (ready)"),
            "the index names the plan by the target tip's status: {index}"
        );
    }

    #[test]
    fn a_done_plan_whose_file_is_the_render_this_machine_recorded_is_not_answered_but_one_without_a_record_is(
    ) {
        let scene = Scene::new("done-plans-answered");
        let plan = "plans/demo/plan.md";
        let done = "---\nstatus: done\n---\n\n# Demo\n";
        scene.write(plan, done);
        scene.with_door(|door, _| {
            door.set_artifact("plan:demo", "done", None, None, &WriteOpts::default())
                .unwrap();
        });
        let answered = |scene: &Scene| {
            scene.with_door(|_, env| {
                super::session_write_publish::checkpoint_done_plans(
                    env,
                    &StoreSnapshot::default(),
                    &scene.main,
                )
                .unwrap()
            })
        };
        assert_eq!(
            answered(&scene),
            vec!["demo".to_owned()],
            "a done file with no matching record is answered"
        );
        RenderLedger::record(
            &scene.main,
            &[fgos_supervision::land::RenderedBlob {
                target: "plan:demo".to_owned(),
                path: plan.to_owned(),
                sha: fgos_work_item::render::blob_sha(done),
                text: done.to_owned(),
                version: "v0".to_owned(),
                position: 0,
            }],
        )
        .unwrap();
        assert!(
            answered(&scene).is_empty(),
            "a done file equal to the recorded render was published"
        );
        scene.write(plan, &format!("{done}\nedited after the render\n"));
        assert_eq!(answered(&scene), vec!["demo".to_owned()]);
    }

    #[test]
    fn a_store_that_is_behind_imports_done_for_a_row_a_done_plan_closed_and_refuses_a_hand_set_done(
    ) {
        let scene = rendered_row("store-behind");
        let by_hand = scene.read(PATH).replace("status: backlog", "status: done");
        scene.write(PATH, &by_hand);
        let refusal = scene.land(&[PATH]).unwrap_err();
        assert!(
            refusal.starts_with("land-reverse-load-refused"),
            "no plan closed the row: {refusal}"
        );
        assert_eq!(scene.item().status, "backlog");
        // A `done` in a plan file nobody committed is no evidence either.
        scene.write("plans/demo/plan.md", DONE_DEMO);
        let dirty = scene.land(&[PATH]).unwrap_err();
        assert!(
            dirty.starts_with("land-reverse-load-refused"),
            "a done plan.md that is not at the target tip closed nothing: {dirty}"
        );
        assert_eq!(scene.item().status, "backlog");
        // The plan that finished it is on the target tip: the same file is now an import, with the plan as the reason.
        scene
            .committed
            .borrow_mut()
            .insert("plans/demo/plan.md".to_owned(), DONE_DEMO.to_owned());
        scene.land(&[PATH]).unwrap();
        assert_eq!(scene.item().status, "done");
        let reason = scene
            .log
            .0
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find_map(|(_, e)| match e {
                Event::StatusSet(s) => s.reason.clone(),
                _ => None,
            });
        assert!(
            reason.is_some_and(|r| r.contains("plan:demo")),
            "the reason names the plan"
        );
    }

    #[test]
    fn a_plan_the_store_calls_done_keeps_its_file_and_render_record_unless_the_land_judged_it() {
        let scene = Scene::new("withheld-plan");
        let plan = "plans/demo/plan.md";
        scene.write(plan, "---\nstatus: ready\n---\n\n# Demo\n");
        let set_status = |status: &str| {
            scene.with_door(|door, _| {
                door.set_artifact("plan:demo", status, None, None, &WriteOpts::default())
                    .unwrap();
            });
        };
        set_status("ready");
        // This land renders `ready` and records it, as the land that first publishes the plan does.
        scene.land(&[plan]).unwrap();
        // The store moves on to `done` after the land asked and before this load.
        set_status("done");
        let pending = scene.pending.list().unwrap();
        let committing = vec![plan.to_owned()];
        let caller = fixture_caller();
        let load = |judged: &[String], tip: &std::collections::BTreeMap<String, String>| {
            let base = |path: &str| Ok(tip.get(path).cloned());
            scene
                .with_door(|_, env| {
                    checkpoint_load(
                        env,
                        &CheckpointRequest {
                            root: &scene.main,
                            committing: &committing,
                            pending: &pending,
                            closing: &[],
                            judged,
                            caller: &caller,
                            base: &base,
                        },
                    )
                })
                .unwrap()
        };
        let tip = scene.committed.borrow().clone();
        let unjudged = load(&[], &tip);
        assert!(
            unjudged.files.iter().all(|f| f.path != plan),
            "a plan nobody judged is not written: {:?}",
            unjudged.files
        );
        assert!(
            unjudged.rendered.iter().all(|b| b.target != "plan:demo"),
            "and its render record is left alone"
        );
        let judged = load(&["demo".to_owned()], &tip);
        let written = judged
            .files
            .iter()
            .find(|f| f.path == plan)
            .expect("a judged plan is rendered");
        assert!(String::from_utf8(written.bytes.clone().unwrap())
            .unwrap()
            .contains("status: done"));
        assert!(judged.rendered.iter().any(|b| b.target == "plan:demo"));
        // A target tip that already says done is rendered whatever this land judged.
        let mut done_tip = tip;
        done_tip.insert(
            plan.to_owned(),
            "---\nstatus: done\n---\n\n# Demo\n".to_owned(),
        );
        let on_tip = load(&[], &done_tip);
        assert!(on_tip.files.iter().any(|f| f.path == plan));
    }

    #[test]
    fn a_closed_item_moves_to_the_archive_with_the_land() {
        let scene = rendered_row("archive");
        deliver(&scene);
        let answer = scene.land_closing(&[], &[ID.to_owned()]).unwrap();
        let archived = "plans/backlog-archive/p-aaaaaaaaaa-a-row.md";
        assert!(answer
            .files
            .iter()
            .any(|f| f.path == PATH && f.bytes.is_none()));
        assert!(answer
            .files
            .iter()
            .any(|f| f.path == archived && f.bytes.is_some()));
        assert!(!scene.main.join(PATH).exists());
        assert!(scene.read(archived).contains("status: done"));
        // The index links the archived file, rendered from the store.
        let index = scene.read("plans/backlog.md");
        assert!(
            index.contains("(backlog-archive/p-aaaaaaaaaa-a-row.md)"),
            "{index}"
        );
        let _ = PendingFile {
            path: String::new(),
            bytes: Vec::new(),
        };
    }

    #[test]
    fn empty_ledger_classifies_hand_edit_already_on_tip_instead_of_overwriting_it() {
        let scene = rendered_row("empty-ledger-tip");
        let ledger_path = scene.main.join(".fgos/cache/work-render.json");
        let tip_text = scene
            .read(PATH)
            .replace("title: A row", "title: Hand edit on tip");
        scene.write(PATH, &tip_text);
        fs::remove_file(&ledger_path).unwrap();

        // Landing a plan (not PATH itself) with an empty ledger must classify PATH on the tip and import it.
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let tip_copy = tip_text.clone();
        let base = |p: &str| {
            if p == PATH {
                Ok(Some(tip_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let caller = fixture_caller();
        let answer = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                )
            })
            .unwrap();
        assert_eq!(
            scene.item().title,
            "Hand edit on tip",
            "valid tip hand edit is imported, never overwritten"
        );

        // An invalid edit already on the tip with an empty ledger must refuse, never overwrite.
        fs::remove_file(&ledger_path).unwrap();
        let invalid_tip = tip_text
            .lines()
            .filter(|l| !l.starts_with("title:"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        scene.write(PATH, &invalid_tip);
        let invalid_copy = invalid_tip.clone();
        let base_invalid = |p: &str| {
            if p == PATH {
                Ok(Some(invalid_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let refused = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_invalid,
                    },
                )
            })
            .unwrap_err();
        assert_eq!(refused.code, "land-reverse-load-refused");

        // Both-sides change already on the tip with an empty ledger asks once and keeps the store's value.
        scene.with_door(|door, _| {
            door.set(
                ID,
                &SetItem {
                    waiting_on: Some("store val".into()),
                    ..SetItem::default()
                },
                &WriteOpts::default(),
            )
            .unwrap();
        });
        let both_tip = tip_text.replace("\n---\n", "\nwaitingOn: tip val\n---\n");
        scene.write(PATH, &both_tip);
        let both_copy = both_tip.clone();
        let base_both = |p: &str| {
            if p == PATH {
                Ok(Some(both_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let answer = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into(), "plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_both,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                )
            })
            .unwrap();
        assert_eq!(scene.asked.borrow().len(), 1);
        assert_eq!(scene.item().waiting_on.as_deref(), Some("store val"));

        // Empty ledger + unrendered store write (`waitingOn: store val` vs tip without `waitingOn`) alongside a
        // valid hand edit on `title`: imports `title` without reverting `waitingOn` or filing a false question.
        fs::remove_file(&ledger_path).unwrap();
        let mixed_tip = tip_text.clone();
        let mixed_commit = tip_text.replace("title: Hand edit on tip", "title: Mixed edit");
        scene.write(PATH, &mixed_commit);
        let mixed_base = |p: &str| {
            if p == PATH {
                Ok(Some(mixed_tip.clone()))
            } else {
                Ok(None)
            }
        };
        let answer = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &mixed_base,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        rendered: &answer.rendered,
                        after_publish: &answer.after_publish,
                    },
                )
            })
            .unwrap();
        assert_eq!(
            scene.asked.borrow().len(),
            1,
            "no false question on unrendered tip field"
        );
        assert_eq!(scene.item().title, "Mixed edit");
        assert_eq!(
            scene.item().waiting_on.as_deref(),
            Some("store val"),
            "importing title must not revert unrendered waitingOn"
        );
    }

    #[test]
    fn failed_settle_with_empty_ledger_does_not_lose_the_import_on_the_next_land() {
        let scene = rendered_row("failed-settle");
        let ledger_path = scene.main.join(".fgos/cache/work-render.json");
        fs::remove_file(&ledger_path).unwrap();
        let original_tip = scene.read(PATH);
        let edited = original_tip.replace("title: A row", "title: Deferred import");
        scene.write(PATH, &edited);

        // Land 1: loads the import into `after_publish`, pushes `edited` to tip, then settle fails (not called).
        let orig_copy = original_tip.clone();
        let base_1 = |p: &str| {
            if p == PATH {
                Ok(Some(orig_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let caller = fixture_caller();
        let land_1 = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_1,
                    },
                )
            })
            .unwrap();
        assert!(!land_1.after_publish.is_empty());
        assert_eq!(scene.item().title, "A row", "nothing written before settle");
        assert!(!ledger_path.exists(), "no ledger entry recorded");

        // Land 2: tip already holds `edited`, ledger is still empty. Next land must still import it.
        let edited_copy = edited.clone();
        let base_2 = |p: &str| {
            if p == PATH {
                Ok(Some(edited_copy.clone()))
            } else {
                Ok(None)
            }
        };
        let land_2 = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &[PATH.into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base_2,
                    },
                )
            })
            .unwrap();
        scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        rendered: &land_2.rendered,
                        after_publish: &land_2.after_publish,
                    },
                )
            })
            .unwrap();
        assert_eq!(
            scene.item().title,
            "Deferred import",
            "deferred import must not be lost after a failed settle"
        );
    }

    #[test]
    fn checkpoint_load_makes_zero_tip_reads_for_unchanged_ledgered_items() {
        let scene = Scene::new("zero-tip-reads");
        const COUNT: usize = 25;
        let mut item_paths = Vec::with_capacity(COUNT);
        for i in 0..COUNT {
            let id = format!("p-item{:06}", i);
            let path = format!("plans/backlog/{id}-row-{i}.md");
            scene.with_door(|door, _| {
                door.add(
                    &NewRow {
                        id: id.clone(),
                        title: format!("Row {i}"),
                        priority: "P2".into(),
                        area: "supervision".into(),
                        domain: "coding".into(),
                        work_type: "task".into(),
                        path: path.clone(),
                        prose: format!("---\nid: {id}\ntitle: Row {i}\n---\n\n# Why\n\nbecause\n"),
                    },
                    &WriteOpts::default(),
                )
                .unwrap();
            });
            item_paths.push(path);
        }
        // Populate the ledger for all 25 items via an initial land.
        scene.land(&[]).unwrap();
        assert_eq!(
            super::session_write_publish::RenderLedger::read(&scene.main)
                .unwrap()
                .renders
                .len(),
            COUNT
        );

        // Land a plan file without touching any of the 25 item files: `base` must not be called
        // for any unchanged ledgered item file.
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let base_calls: RefCell<Vec<String>> = RefCell::default();
        let committed = scene.committed.borrow().clone();
        let base = |path: &str| {
            base_calls.borrow_mut().push(path.to_owned());
            Ok(committed.get(path).cloned())
        };
        let caller = fixture_caller();
        let answer = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                    },
                )
            })
            .unwrap();
        assert!(answer.files.iter().all(|f| !item_paths.contains(&f.path)));
        let calls = base_calls.borrow();
        let item_base_reads: Vec<_> = calls
            .iter()
            .filter(|p| p.starts_with("plans/backlog/"))
            .collect();
        assert!(
            item_base_reads.is_empty(),
            "unchanged ledgered items must cause zero tip reads; got {item_base_reads:?}"
        );
    }

    #[test]
    fn checkpoint_load_refuses_non_not_found_io_errors() {
        let scene = rendered_row("io-error");
        // Put non-UTF-8 bytes into an unrelated backlog item file so `read_to_string` fails with InvalidData.
        let broken = scene.main.join("plans/backlog/p-brokenaaaa-bad.md");
        fs::write(&broken, [0xff, 0xfe, 0x00]).unwrap();
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let base = |_: &str| Ok(None);
        let caller = fixture_caller();
        let refused = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                    },
                )
            })
            .unwrap_err();
        assert_eq!(refused.code, "land-checkpoint-unreadable", "{refused:?}");
    }

    #[test]
    fn corrupt_render_ledger_refuses_load_and_is_not_overwritten_by_settle() {
        let scene = rendered_row("corrupt-ledger");
        let ledger_path = scene.main.join(".fgos/cache/work-render.json");
        fs::write(&ledger_path, b"{corrupt").unwrap();
        scene.write("plans/demo/plan.md", "---\nstatus: draft\n---\n\n# Demo\n");
        let base = |_: &str| Ok(None);
        let caller = fixture_caller();
        let err = scene
            .with_door(|_, env| {
                checkpoint_load(
                    env,
                    &CheckpointRequest {
                        root: &scene.main,
                        committing: &["plans/demo/plan.md".into()],
                        pending: &[],
                        closing: &[],
                        judged: &[],
                        caller: &caller,
                        base: &base,
                    },
                )
            })
            .unwrap_err();
        assert_eq!(err.code, "land-render-ledger-unreadable", "{err:?}");

        let settle_err = scene
            .with_door(|_, env| {
                checkpoint_settle(
                    env,
                    &scene.pending,
                    &Settlement {
                        caller: &caller,
                        files: &[],
                        rendered: &[fgos_supervision::land::RenderedBlob {
                            target: ID.into(),
                            path: PATH.into(),
                            sha: "0".repeat(40),
                            text: "x".into(),
                            version: "v1".into(),
                            position: 1,
                        }],
                        after_publish: &[],
                    },
                )
            })
            .unwrap_err();
        assert!(
            settle_err.contains("corrupt render ledger"),
            "settle must report corrupt ledger: {settle_err}"
        );
        assert_eq!(
            fs::read_to_string(&ledger_path).unwrap(),
            "{corrupt",
            "corrupt ledger must never be overwritten"
        );
    }
}

// ---- end-to-end checkpoint through `publish_within`, `with_backlog_port`, `land` and `StoreItemLog` ----------

mod integration {
    use super::backlog_host::{self, StoreItemLog};
    use super::portfolio::{self, AddCaller, DoorCall, NewBacklogRow};
    use super::session_write_publish::{
        self, publish_within, resolve_checkpoint_caller, resolve_checkpoint_caller_at,
        with_backlog_port, with_backlog_port_as, RenderLedger,
    };
    use super::{git, item_text, ROLE};
    use super::{run_in_child, run_reparented_in_child};
    use fgos_git::{GitDriver, RemoteGrant, ResolveRepo};
    use fgos_supervision::land::{
        land, CheckpointCaller, LandCommand, LandConfig, LandPorts, LandRefusal, ShellRunner,
    };
    use fgos_supervision::pending::{PendingFile, PendingFileStore};
    use fgos_work_item::model::event::{Envelope, Event, StageSet, StatusSet, Writer};
    use fgos_work_item::model::view::View;
    use fgos_work_item::ItemLog;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static OPS: AtomicU64 = AtomicU64::new(0);

    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    struct RepoScene {
        root: PathBuf,
        project: PathBuf,
        remote: PathBuf,
        other: PathBuf,
        state: PathBuf,
    }

    impl RepoScene {
        fn new(label: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("fgos-ckpt-int-{label}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("home")).unwrap();
            fs::create_dir_all(root.join("state")).unwrap();
            let root = fs::canonicalize(root).unwrap();
            let (project, remote, other, state) = (
                root.join("project"),
                root.join("remote.git"),
                root.join("other"),
                root.join("state"),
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
            fs::write(project.join(".git/info/exclude"), ".fgos/\n").unwrap();
            fs::create_dir_all(project.join("plans/backlog")).unwrap();
            fs::create_dir_all(project.join("plans/backlog-archive")).unwrap();
            fs::write(project.join("plans/backlog.md"), "# Backlog\n").unwrap();
            copy_tree(
                &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains"),
                &project.join("domains"),
            );
            fs::create_dir_all(project.join(".fgos")).unwrap();
            fs::write(
                project.join(".fgos/config.yaml"),
                "land:\n  gates:\n    - run: \"true\"\n",
            )
            .unwrap();
            git(&project, &["add", "."]);
            git(&project, &["commit", "-qm", "base"]);
            git(
                &project,
                &["remote", "add", "origin", remote.to_str().unwrap()],
            );
            git(&project, &["push", "-q", "-u", "origin", "trunk"]);
            git(&project, &["remote", "set-head", "origin", "-a"]);
            let fence = project.join(".fgos/locks/activation.lock");
            fs::create_dir_all(&fence).unwrap();
            fs::write(
                fence.join("TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            for dir in [&state, &project.join(".git")] {
                fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
            }
            let locks = project.join(".git/fgos/events/locks");
            fs::create_dir_all(&locks).unwrap();
            for dir in [".git/fgos", ".git/fgos/events", ".git/fgos/events/locks"] {
                fs::set_permissions(project.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
            }
            git(&root, &["clone", "-q", remote.to_str().unwrap(), "other"]);
            git(&other, &["config", "user.name", "Other"]);
            git(&other, &["config", "user.email", "other@example.invalid"]);
            git(&other, &["config", "fgos.machineid", "m-other"]);
            fs::write(other.join(".git/info/exclude"), ".fgos/\n").unwrap();
            let other_fence = other.join(".fgos/locks/activation.lock");
            fs::create_dir_all(&other_fence).unwrap();
            fs::write(
                other_fence.join("TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            fs::set_permissions(other.join(".git"), fs::Permissions::from_mode(0o700)).unwrap();
            let other_locks = other.join(".git/fgos/events/locks");
            fs::create_dir_all(&other_locks).unwrap();
            for dir in [".git/fgos", ".git/fgos/events", ".git/fgos/events/locks"] {
                fs::set_permissions(other.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
            }

            fgos_identity::machine::mint_here(&state).unwrap();
            std::env::set_var("FGOS_STATE_ROOT", &state);
            std::env::set_var("HOME", root.join("home"));

            Self {
                root,
                project,
                remote,
                other,
                state,
            }
        }

        fn caller(&self) -> AddCaller {
            AddCaller {
                persona: "lead".into(),
                handle: "sam".into(),
                writer: "att-own".into(),
                machine: "m-test".into(),
                is_agent: true,
            }
        }

        fn shipped() -> Result<PathBuf, String> {
            Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        }

        fn add_row(&self, id: &str, title: &str, slug: &str) -> String {
            let path = format!("plans/backlog/{id}-{slug}.md");
            let row = NewBacklogRow {
                id: id.into(),
                title: title.into(),
                priority: "P2".into(),
                area: "supervision".into(),
                path: path.clone(),
                prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
            };
            backlog_host::record_row(&self.project, Self::shipped, &row, &self.caller()).unwrap();
            path
        }

        fn set_item(&self, id: &str, waiting_on: Option<&str>) {
            let call = DoorCall {
                sub: "set".into(),
                positional: vec![id.into()],
                status: None,
                reason: None,
                lifts: None,
                layer_c: None,
                work_type: None,
                ceiling: None,
                goal_rank: None,
                reviewed: None,
                active: None,
                not_before: None,
                waiting_on: waiting_on.map(str::to_owned),
                relations: Vec::new(),
                remove: false,
                base: None,
                key: None,
                ..Default::default()
            };
            backlog_host::run_call(&self.project, Self::shipped, &call, &self.caller()).unwrap();
        }

        fn view(&self) -> View {
            let log = StoreItemLog::open(&self.project, "reader").unwrap();
            View::fold_converging(log.read_since(0).unwrap())
        }

        fn events(&self) -> Vec<Event> {
            let log = StoreItemLog::open(&self.project, "reader").unwrap();
            log.read_since(0)
                .unwrap()
                .into_iter()
                .map(|(_, e)| e)
                .collect()
        }

        fn land_in(
            &self,
            dir: &Path,
            command: &LandCommand,
            writer: &str,
        ) -> Result<fgos_supervision::land::LandOutcome, LandRefusal> {
            self.land_with_port(dir, command, writer, None)
        }

        fn land_in_as(
            &self,
            dir: &Path,
            command: &LandCommand,
            writer: &str,
            caller: CheckpointCaller,
        ) -> Result<fgos_supervision::land::LandOutcome, LandRefusal> {
            self.land_with_port(dir, command, writer, Some(caller))
        }

        fn land_with_port(
            &self,
            dir: &Path,
            command: &LandCommand,
            writer: &str,
            caller: Option<CheckpointCaller>,
        ) -> Result<fgos_supervision::land::LandOutcome, LandRefusal> {
            let driver = GitDriver::new(&self.state).unwrap();
            let repo = match driver.resolve_repo(dir, dir).unwrap() {
                ResolveRepo::Repository(repo) => repo,
                _ => panic!("not a repo"),
            };
            let grant = RemoteGrant {
                name: "origin".into(),
                pinned_url: self.remote.to_string_lossy().into_owned(),
            };
            let next = || format!("op-{}", OPS.fetch_add(1, Ordering::Relaxed));
            let dead = |_: &str| false;
            let config = session_write_publish::land_config_of(&serde_json::json!({
                "land": { "gates": [{"run": fs::read_to_string(dir.join(".fgos/config.yaml")).unwrap().lines().last().unwrap().trim().trim_start_matches("- run: ").trim_matches('"') }] }
            }))
            .unwrap_or_else(|_| {
                let raw = fs::read_to_string(dir.join(".fgos/config.yaml")).unwrap();
                let doc: serde_json::Value = serde_json::from_str("{}").unwrap();
                let _ = doc;
                let run = if raw.contains("\"false\"") { "false" } else { "true" };
                LandConfig {
                    gates: vec![fgos_supervision::land::Gate {
                        run: run.into(),
                        when: Vec::new(),
                    }],
                    regenerate: None,
                }
            });
            let index = |root: &Path, committing: &[String]| {
                portfolio::backlog_index(&driver, &repo, root, committing)
            };
            let exec_land = |port: fgos_supervision::land::BacklogPort<'_>| {
                let ports = LandPorts {
                    git: &driver,
                    repo: &repo,
                    remote: &grant,
                    writer,
                    operation_id: &next,
                    runner: &ShellRunner,
                    writer_is_dead: &dead,
                    log_dir: &dir.join(".fgos/runtime/land"),
                    wait_ms: 30_000,
                    slot_wait_ms: 30_000,
                    backlog_index: Some(port),
                    worktree_removal: None,
                    load_1m: None,
                    capacity: None,
                    consent: None,
                };
                land(command, &config, &ports)
            };
            match caller {
                Some(caller) => with_backlog_port_as(dir, writer, caller, &index, exec_land),
                None => with_backlog_port(dir, writer, &index, exec_land),
            }
        }

        fn remote_tip(&self) -> String {
            git(&self.remote, &["rev-parse", "refs/heads/trunk"])
        }
    }

    impl Drop for RepoScene {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn two_publishes_through_publish_within_listing_the_same_pending_row_never_revert_a_store_fact()
    {
        run_in_child(
            "integration::two_publishes_through_publish_within_listing_the_same_pending_row_never_revert_a_store_fact",
            || {
                let scene = RepoScene::new("two-publishes");
                let row_path = scene.add_row("p-abcdefghij", "First row", "first-row");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                let c1 = publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000)
                    .expect("first publish succeeds");
                assert!(git(&scene.project, &["show", &format!("{c1}:{row_path}")]).contains("status: proposed"));

                // Advance store fact, then re-record the stale pending row so the second publish sees it again.
                scene.set_item("p-abcdefghij", Some("store fact"));
                PendingFileStore::under(&scene.project)
                    .record(&PendingFile {
                        path: row_path.clone(),
                        bytes: b"# Why\n\nstale raw bytes\n".to_vec(),
                    })
                    .unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo v2\n",
                )
                .unwrap();
                let c2 = publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000)
                    .expect("second publish succeeds");
                let committed_row = git(&scene.project, &["show", &format!("{c2}:{row_path}")]);
                assert!(
                    committed_row.contains("waitingOn: store fact"),
                    "second publish commits rendered store fact, never stale raw bytes: {committed_row}"
                );
                assert_eq!(
                    scene.view().items["p-abcdefghij"].waiting_on.as_deref(),
                    Some("store fact"),
                    "store fact must never be reverted"
                );
            },
        );
    }

    #[test]
    fn backlog_add_then_paths_land_of_a_plan_file_with_real_index_lists_the_new_row() {
        run_in_child(
            "integration::backlog_add_then_paths_land_of_a_plan_file_with_real_index_lists_the_new_row",
            || {
                let scene = RepoScene::new("add-then-plan");
                // One pre-store tracked row ensures `checkpoint_index` defers to the real `portfolio::backlog_index`.
                let existing = "plans/backlog/p-aaaaaaaaaa-existing.md";
                fs::write(scene.project.join(existing), item_text("p-aaaaaaaaaa", "Existing")).unwrap();
                git(&scene.project, &["add", existing]);
                git(&scene.project, &["commit", "-qm", "pre-store row"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);

                let new_path = scene.add_row("p-bcdefghijk", "Added via door", "added-via-door");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                let cmd = LandCommand {
                    paths: Some(vec!["plans/demo/plan.md".into()]),
                    message: "plan: add demo".into(),
                    ..LandCommand::default()
                };
                let out = scene.land_in(&scene.project, &cmd, "att-own").unwrap();
                let index = git(&scene.project, &["show", &format!("{}:plans/backlog.md", out.main_sha)]);
                assert!(index.contains("p-aaaaaaaaaa"), "{index}");
                assert!(index.contains("p-bcdefghijk"), "real index must list new row: {index}");
                assert!(git(&scene.project, &["show", &format!("{}:{new_path}", out.main_sha)]).contains("Added via door"));
            },
        );
    }

    #[test]
    fn a_plan_citing_an_archived_item_turns_done_without_refusal_for_store_known_and_unknown() {
        run_in_child(
            "integration::a_plan_citing_an_archived_item_turns_done_without_refusal_for_store_known_and_unknown",
            || {
                let scene = RepoScene::new("archive-cited");
                // 1. Store-unknown archived item (`status: in-flight` -> closed to `done` by file).
                let unknown_path = "plans/backlog-archive/p-2222222222-unknown-arch.md";
                fs::write(
                    scene.project.join(unknown_path),
                    item_text("p-2222222222", "Unknown arch").replace("status: proposed", "status: in-flight"),
                )
                .unwrap();

                // 2. Store-known archived item (`delivered` in store and file -> closed via `checkpoint_close_items`).
                let known_id = "p-bcdefghijk";
                let known_path = "plans/backlog-archive/p-bcdefghijk-known-arch.md";
                scene.add_row(known_id, "Known arch", "known-arch");
                let log = StoreItemLog::open(&scene.project, "sam").unwrap();
                let view = scene.view();
                let base_ver = view.version(known_id).to_owned();
                log.append(&Event::StatusSet(StatusSet {
                    id: known_id.into(),
                    status: "delivered".into(),
                    status_b: None,
                    status_c: None,
                    status_category: "active".into(),
                    reason: None,
                    park_reason: None,
                    not_before: None,
                    waiting_on: None,
                    envelope: Envelope {
                        writer: Writer {
                            kind: Some("person".into()),
                            session_id: None,
                            handle: "sam".into(),
                            roles: vec![],
                            persona: None,
                            pane: None,
                            machine: "m-test".into(),
                            author: None,
                            commit: None,
                        },
                        base_version: base_ver,
                        idempotency_key: "deliver-known".into(),
                        at: "2026-12-10T00:00:00Z".into(),
                    },
                }))
                .unwrap();
                log.append(&Event::StageSet(StageSet {
                    id: known_id.into(),
                    stage: "execute".into(),
                    step: None,
                    workflow: None,
                    workflow_digest: None,
                    envelope: Envelope {
                        writer: Writer {
                            kind: Some("person".into()),
                            session_id: None,
                            handle: "sam".into(),
                            roles: vec![],
                            persona: None,
                            pane: None,
                            machine: "m-test".into(),
                            author: None,
                            commit: None,
                        },
                        base_version: "deliver-known".into(),
                        idempotency_key: "stage-known".into(),
                        at: "2026-12-10T00:00:00Z".into(),
                    },
                }))
                .unwrap();
                let delivered_text =
                    fgos_work_item::render::render_item_over(&scene.view(), known_id, &item_text(known_id, "Known arch"))
                        .unwrap()
                        .text;
                fs::write(scene.project.join(known_path), &delivered_text).unwrap();
                PendingFileStore::under(&scene.project)
                    .clear(&PendingFileStore::under(&scene.project).list().unwrap())
                    .unwrap();

                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                let plan_path = "plans/demo/plan.md";
                fs::write(
                    scene.project.join(plan_path),
                    format!("---\nstatus: running\nsource:\n  - p-2222222222\n  - {known_id}\n---\n\n# Demo\n"),
                )
                .unwrap();
                git(&scene.project, &["add", unknown_path, known_path, plan_path]);
                git(&scene.project, &["commit", "-qm", "archived items and running plan"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);

                // Plan turns `done`.
                fs::write(
                    scene.project.join(plan_path),
                    format!("---\nstatus: done\nsource:\n  - p-2222222222\n  - {known_id}\n---\n\n# Demo\n"),
                )
                .unwrap();
                let cmd = LandCommand {
                    paths: Some(vec![plan_path.into()]),
                    message: "plan: done".into(),
                    ..LandCommand::default()
                };
                let out = scene.land_in(&scene.project, &cmd, "att-own").unwrap();
                assert_eq!(scene.view().items[known_id].status, "done");
                assert!(git(&scene.project, &["show", &format!("{}:{unknown_path}", out.main_sha)]).contains("status: done"));
                assert!(git(&scene.project, &["show", &format!("{}:{known_path}", out.main_sha)]).contains("status: done"));
                let index = git(&scene.project, &["show", &format!("{}:plans/backlog.md", out.main_sha)]);
                assert!(index.contains("(backlog-archive/p-2222222222-unknown-arch.md)"), "{index}");
                assert!(index.contains("(backlog-archive/p-bcdefghijk-known-arch.md)"), "{index}");
            },
        );
    }

    #[test]
    fn a_land_refused_by_its_gate_after_an_import_through_with_backlog_port_leaves_no_import_event()
    {
        run_in_child(
            "integration::a_land_refused_by_its_gate_after_an_import_through_with_backlog_port_leaves_no_import_event",
            || {
                let scene = RepoScene::new("gate-refused");
                let row_path = scene.add_row("p-cdefghijkl", "Before gate", "before-gate");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000).unwrap();
                let events_before = scene.events().len();

                let edited = fs::read_to_string(scene.project.join(&row_path))
                    .unwrap()
                    .replace("title: Before gate", "title: After gate");
                fs::write(scene.project.join(&row_path), &edited).unwrap();
                fs::write(
                    scene.project.join(".fgos/config.yaml"),
                    "land:\n  gates:\n    - run: \"false\"\n",
                )
                .unwrap();
                let cmd = LandCommand {
                    paths: Some(vec![row_path.clone()]),
                    message: "edit row".into(),
                    ..LandCommand::default()
                };
                let err = scene.land_in(&scene.project, &cmd, "att-own").unwrap_err();
                assert_eq!(err.code, "land-gate-failed", "{err}");
                assert_eq!(scene.view().items["p-cdefghijkl"].title, "Before gate");
                assert_eq!(scene.events().len(), events_before, "gate refusal leaves no import event");
            },
        );
    }

    #[test]
    fn with_backlog_port_refuses_store_and_pending_errors() {
        run_in_child(
            "integration::with_backlog_port_refuses_store_and_pending_errors",
            || {
                let scene = RepoScene::new("open-errors");
                let index = |_: &Path, _: &[String]| Ok(String::new());

                // Absent repository turns checkpoint off cleanly.
                let non_repo = scene.root.join("plain-dir");
                fs::create_dir_all(&non_repo).unwrap();
                let ckpt_none = with_backlog_port(&non_repo, "att-own", &index, |port| {
                    Ok(port.checkpoint.is_none())
                })
                .unwrap();
                assert!(ckpt_none);

                // Store open error (untrusted git config) refuses instead of turning checkpoint off.
                git(&scene.project, &["config", "core.sshCommand", "false"]);
                let err =
                    with_backlog_port(&scene.project, "att-own", &index, |_| Ok(())).unwrap_err();
                git(&scene.project, &["config", "--unset", "core.sshCommand"]);
                assert_eq!(err.code, "land-checkpoint-store-unreadable", "{err}");

                // Unreadable pending-files store refuses the land instead of returning empty.
                let row_path = scene.add_row("p-defghijklm", "Pending err", "pending-err");
                let _ = row_path;
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(
                    &scene.project,
                    "plans/demo/plan.md",
                    ROLE,
                    "att-own",
                    30_000,
                )
                .unwrap();
                let pending_dir = scene.project.join(".fgos/runtime/pending-files");
                let _ = fs::remove_dir_all(&pending_dir);
                fs::write(&pending_dir, "not a directory").unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo 2\n",
                )
                .unwrap();
                let cmd = LandCommand {
                    paths: Some(vec!["plans/demo/plan.md".into()]),
                    message: "plan".into(),
                    ..LandCommand::default()
                };
                let err = scene.land_in(&scene.project, &cmd, "att-own").unwrap_err();
                assert_eq!(err.code, "pending-file-unreadable", "{err}");
            },
        );
    }

    // Existing reverse-load proofs cover head/branch edits, not the legacy supervision door's own delta.
    #[test]
    fn supervision_edits_record_claims_only_after_publish_and_still_refuse_hand_edits() {
        run_in_child(
            "integration::supervision_edits_record_claims_only_after_publish_and_still_refuse_hand_edits",
            || {
                let scene = RepoScene::new("supervision-edit");
                scene.add_row("p-efghijklmn", "Initial title", "initial-title");
                let plan = "plans/demo/plan.md";
                let discussion = "plans/discussions/ds-demo-topic/DISCUSSION.md";
                for (path, status) in [(plan, "ready"), (discussion, "settled")] {
                    fs::create_dir_all(scene.project.join(path).parent().unwrap()).unwrap();
                    fs::write(scene.project.join(path), format!("---\nstatus: {status}\n---\n\n# Demo\n")).unwrap();
                    publish_within(&scene.project, path, ROLE, "att-own", 30_000).unwrap();
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec![if path == plan { "plan:demo" } else { "discussion:ds-demo" }.into()],
                        status: Some(status.into()),
                        reason: None, lifts: None, layer_c: None, work_type: None, ceiling: None,
                        goal_rank: None, reviewed: None, active: None, not_before: None, waiting_on: None,
                        relations: Vec::new(), remove: false, base: None, key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &scene.caller()).unwrap();
                }
                // This publish first renders both artifacts, so the claim must work with an existing ledger too.
                fs::write(scene.project.join(plan), "---\nstatus: ready\n---\n\n# Demo 2\n").unwrap();
                publish_within(&scene.project, plan, ROLE, "att-own", 30_000).unwrap();
                let machine = fgos_identity::machine::read(&scene.state).unwrap();
                let caller = AddCaller {
                    machine: machine.clone(),
                    ..scene.caller()
                };
                let door = |sub: &str, address: &str, holder: Option<&str>, status: Option<&str>| {
                    let call = DoorCall {
                        sub: sub.into(),
                        positional: vec![address.into()],
                        holder: holder.map(str::to_owned),
                        status: status.map(str::to_owned),
                        ..Default::default()
                    };
                    backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &caller).unwrap();
                };
                // Admission is the door's claim then its status write: nothing is committed or pushed.
                let tip_before = scene.remote_tip();
                door("claim", "plan:demo", Some("head:lead-demo"), None);
                door("set", "plan:demo", None, Some("running"));
                assert_eq!(scene.remote_tip(), tip_before, "a claim and a status write commit nothing");
                let view = scene.view();
                let admitted = &view.artifacts["plan:demo"];
                assert_eq!(admitted.status.as_deref(), Some("running"));
                assert_eq!(admitted.claim.as_ref().unwrap().holder, "head:lead-demo");
                assert_eq!(admitted.claim.as_ref().unwrap().host, machine);
                door("claim", "discussion:ds-demo", Some("head:planner-demo"), None);
                assert_eq!(scene.view().artifacts["discussion:ds-demo"].claim.as_ref().unwrap().holder, "head:planner-demo");
                // A later normal checkpoint must retain both facts, not strip them as stale frontmatter.
                let claimed = fs::read_to_string(scene.project.join(discussion)).unwrap();
                fs::write(scene.project.join(discussion), format!("{claimed}\nprose\n")).unwrap();
                publish_within(&scene.project, discussion, ROLE, "att-own", 30_000).unwrap();
                let plan_text = fs::read_to_string(scene.project.join(plan)).unwrap();
                assert!(plan_text.contains("status: running"));
                assert!(plan_text.contains("lead: head:lead-demo"));
                assert!(git(&scene.remote, &["show", &format!("trunk:{discussion}")]).contains("planner: head:planner-demo"));
                let claimed = fs::read_to_string(scene.project.join(discussion)).unwrap();
                let hand_edit = claimed.replace(&machine, "foreign-machine");
                fs::write(scene.project.join(discussion), &hand_edit).unwrap();
                let events_before = scene.events().len();
                let refused = publish_within(&scene.project, discussion, "planner", "att-own", 30_000).unwrap_err();
                assert_eq!(refused.refusal.code, "land-reverse-load-refused", "a role name grants no bypass");
                // Even a foreign hand edit already committed on the target tip is checked before a door edit.
                git(&scene.project, &["add", discussion]);
                git(&scene.project, &["commit", "-qm", "hand edit"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);
                let refused = session_write_publish::publish_edit(&scene.project, discussion, "planner", "att-own", 30_000, |original| Ok(Some(format!("{original}\nmore prose\n")))).unwrap_err();
                assert_eq!(refused.code, "land-reverse-load-refused");
                assert_eq!(scene.events().len(), events_before);
                assert_eq!(fs::read_to_string(scene.project.join(discussion)).unwrap(), hand_edit);
            },
        );
    }

    #[test]
    fn publish_within_reverse_load_import_refusal_question_lost_race_and_branch_land() {
        run_in_child(
            "integration::publish_within_reverse_load_import_refusal_question_lost_race_and_branch_land",
            || {
                let scene = RepoScene::new("publish-within-rl");
                let row_path = scene.add_row("p-efghijklmn", "Initial title", "initial-title");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000).unwrap();

                // 1. Valid edit driven through `publish_within`.
                let expected_caller = resolve_checkpoint_caller("att-own");
                let v1 = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    v1.replace("title: Initial title", "title: Edited via publish"),
                )
                .unwrap();
                publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000).unwrap();
                assert_eq!(scene.view().items["p-efghijklmn"].title, "Edited via publish");
                let last_env = scene.events().last().unwrap().envelope().clone();
                assert_eq!(last_env.writer.handle, expected_caller.handle);
                assert_eq!(last_env.writer.machine, expected_caller.machine);

                // 2. Invalid transition (`backlog` -> `done`) passes `check_backlog_item` and is refused by `checkpoint_load`.
                let v2 = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                let tip_before = scene.remote_tip();
                let events_before = scene.events().len();
                fs::write(
                    scene.project.join(&row_path),
                    v2.replace("status: proposed", "status: done"),
                )
                .unwrap();
                let err = publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000)
                    .expect_err("invalid transition refused");
                assert_eq!(err.refusal.code, "land-reverse-load-refused", "{:?}", err.refusal);
                assert_eq!(scene.remote_tip(), tip_before);
                assert_eq!(scene.events().len(), events_before);
                fs::write(scene.project.join(&row_path), &v2).unwrap();

                // 3. Both-sides change driven through `publish_within` keeps the store's value.
                scene.set_item("p-efghijklmn", Some("store wins"));
                fs::write(
                    scene.project.join(&row_path),
                    v2.replace("\n---\n", "\nwaitingOn: file loses\n---\n"),
                )
                .unwrap();
                let err_no_plan = publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000)
                    .expect_err("item-only both-sides has no question ref");
                assert_eq!(err_no_plan.refusal.code, "land-question-ref-missing", "{:?}", err_no_plan.refusal);
                // Re-sync working file with plan: here `publish_within` lands one file, so put plan's `status: draft`
                // both-sides on `plans/demo/plan.md` to drive `publish_within` on a ref-bearing file.
                fs::write(scene.project.join(&row_path), &v2).unwrap();
                let call_plan = DoorCall {
                    sub: "set".into(),
                    positional: vec!["plan:demo".into()],
                    status: Some("ready".into()),
                    reason: None,
                    lifts: None,
                    layer_c: None,
                    work_type: None,
                    ceiling: None,
                    goal_rank: None,
                    reviewed: None,
                    active: None,
                    not_before: None,
                    waiting_on: None,
                    relations: Vec::new(),
                    remove: false,
                    base: None,
                    key: None,
                    ..Default::default()
                };
                backlog_host::run_call(&scene.project, RepoScene::shipped, &call_plan, &scene.caller()).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: withdrawn\n---\n\n# Demo\n",
                )
                .unwrap();
                let c_both = publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000)
                    .expect("both-sides keeps store value");
                assert!(
                    git(&scene.project, &["show", &format!("{c_both}:plans/demo/plan.md")]).contains("status: ready")
                );
                assert_eq!(
                    scene.view().artifacts["plan:demo"].status.as_deref(),
                    Some("ready")
                );

                // 4. Lost race (`Ok(None)`) retries once and records exactly ONE import; permanent lost race writes zero.
                let mover = scene.root.join("mover.sh");
                let marker = scene.root.join("moved-once");
                fs::write(
                    &mover,
                    format!(
                        "[ -e {m} ] && exit 0; touch {m}; cd {o} && git pull -q --ff-only origin trunk && echo x > moved-race.md && git add . && git commit -qm race && git push -q origin trunk\n",
                        m = marker.display(),
                        o = scene.other.display()
                    ),
                )
                .unwrap();
                fs::write(
                    scene.project.join(".fgos/config.yaml"),
                    format!("land:\n  gates:\n    - run: \"sh {}\"\n", mover.display()),
                )
                .unwrap();
                let current_row = git(&scene.project, &["show", &format!("{}:{}", scene.remote_tip(), row_path)]);
                fs::write(
                    scene.project.join(&row_path),
                    format!("{}\n", current_row.replace("title: Edited via publish", "title: After race")),
                )
                .unwrap();
                let before_race_imports = scene
                    .events()
                    .iter()
                    .filter(|e| matches!(e, Event::Imported(_)))
                    .count();
                publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000).unwrap();
                let after_race_imports = scene
                    .events()
                    .iter()
                    .filter(|e| matches!(e, Event::Imported(_)))
                    .count();
                assert_eq!(after_race_imports - before_race_imports, 1, "lost-race retry imports once");
                assert_eq!(scene.view().items["p-efghijklmn"].title, "After race");

                // Permanent lost race writes zero imports and leaves remote/store unchanged.
                let always_mover = scene.root.join("always-mover.sh");
                fs::write(
                    &always_mover,
                    format!(
                        "cd {} && git pull -q --ff-only origin trunk && git commit --allow-empty -qm perm-race && git push -q origin trunk\n",
                        scene.other.display()
                    ),
                )
                .unwrap();
                fs::write(
                    scene.project.join(".fgos/config.yaml"),
                    format!("land:\n  gates:\n    - run: \"sh {}\"\n", always_mover.display()),
                )
                .unwrap();
                git(&scene.project, &["pull", "-q", "--ff-only", "origin", "trunk"]);
                let row_before_perm = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    row_before_perm.replace("title: After race", "title: Never landed"),
                )
                .unwrap();
                let before_perm_imports = scene
                    .events()
                    .iter()
                    .filter(|e| matches!(e, Event::Imported(_)))
                    .count();
                let perm_err = publish_within(&scene.project, &row_path, ROLE, "att-own", 30_000)
                    .expect_err("permanent lost race refuses");
                assert_eq!(perm_err.refusal.code, "land-retries-exhausted", "{:?}", perm_err.refusal);
                assert_eq!(
                    scene
                        .events()
                        .iter()
                        .filter(|e| matches!(e, Event::Imported(_)))
                        .count(),
                    before_perm_imports,
                    "permanent lost race writes zero imports"
                );
                assert_eq!(scene.view().items["p-efghijklmn"].title, "After race");
                fs::write(scene.project.join(&row_path), &row_before_perm).unwrap();

                // 5. Second clone with empty `.fgos/cache` and a foreign-push hand edit already on tip imports it.
                git(&scene.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
                let other_row = fs::read_to_string(scene.other.join(&row_path)).unwrap();
                fs::write(
                    scene.other.join(&row_path),
                    other_row.replace("title: After race", "title: Foreign push on tip"),
                )
                .unwrap();
                git(&scene.other, &["commit", "-qam", "foreign hand edit"]);
                git(&scene.other, &["push", "-q", "origin", "trunk"]);
                // Clear project's `.fgos/cache` (simulating a second clone with empty cache) and sync to tip.
                let _ = fs::remove_dir_all(scene.project.join(".fgos/cache"));
                fs::write(
                    scene.project.join(".fgos/config.yaml"),
                    "land:\n  gates:\n    - run: \"true\"\n",
                )
                .unwrap();
                git(&scene.project, &["pull", "-q", "--ff-only", "origin", "trunk"]);
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: ready\n---\n\n# Demo 3\n",
                )
                .unwrap();
                publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000).unwrap();
                assert_eq!(
                    scene.view().items["p-efghijklmn"].title,
                    "Foreign push on tip",
                    "empty-cache second clone must import tip hand edit"
                );
                assert!(!RenderLedger::read(&scene.project).unwrap().renders.is_empty());

                // 6. Branch land (`land` branch) with `with_backlog_port`: imports valid branch edit and renders store facts.
                git(&scene.project, &["checkout", "-qb", "feat"]);
                let branch_row = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    branch_row.replace("title: Foreign push on tip", "title: Branch edit"),
                )
                .unwrap();
                git(&scene.project, &["commit", "-qam", "branch item edit"]);
                git(&scene.project, &["checkout", "-q", "trunk"]);
                scene.set_item("p-efghijklmn", Some("store in branch land"));
                let out = scene
                    .land_in(
                        &scene.project,
                        &LandCommand {
                            branch: Some("feat".into()),
                            message: "land feat".into(),
                            ..LandCommand::default()
                        },
                        "att-own",
                    )
                    .unwrap();
                assert_eq!(scene.view().items["p-efghijklmn"].title, "Branch edit");
                let landed_row = git(&scene.project, &["show", &format!("{}:{row_path}", out.main_sha)]);
                assert!(landed_row.contains("title: Branch edit"), "{landed_row}");
                assert!(landed_row.contains("waitingOn: store in branch land"), "{landed_row}");
            },
        );
    }

    /// A door call `sub` on `target` (a plan address or a row id), as a lead on this host makes it.
    fn door_call(
        scene: &RepoScene,
        sub: &str,
        target: &str,
        holder: Option<&str>,
        status: Option<&str>,
    ) {
        let caller = AddCaller {
            machine: fgos_identity::machine::read(&scene.state).unwrap(),
            ..scene.caller()
        };
        let call = DoorCall {
            sub: sub.into(),
            positional: vec![target.into()],
            holder: holder.map(str::to_owned),
            status: status.map(str::to_owned),
            ..Default::default()
        };
        backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &caller).unwrap();
    }

    /// A status call for `target` through the door verb, as a lead sets it.
    fn set_status_call(scene: &RepoScene, target: &str, status: &str) {
        door_call(scene, "set", target, None, Some(status));
    }

    /// A plan in `plans/<dir>` that cites `sources`: landed `ready`, claimed and set `running` through the store,
    /// then landed again so the render of `status: running` is on record; `front` is appended to its frontmatter.
    fn running_plan(scene: &RepoScene, dir: &str, sources: &[&str], front: &str) -> String {
        fs::create_dir_all(scene.project.join(format!("plans/{dir}"))).unwrap();
        let plan_path = format!("plans/{dir}/plan.md");
        let address = format!("plan:{dir}");
        let cited: String = sources.iter().map(|id| format!("  - {id}\n")).collect();
        let text =
            |body: &str| format!("---\nstatus: ready\nsource:\n{cited}{front}---\n\n# {body}\n");
        fs::write(scene.project.join(&plan_path), text("Demo")).unwrap();
        publish_within(&scene.project, &plan_path, ROLE, "att-own", 30_000).unwrap();
        set_status_call(scene, &address, "ready");
        door_call(
            scene,
            "claim",
            &address,
            Some(&format!("head:lead-{dir}")),
            None,
        );
        set_status_call(scene, &address, "running");
        // This publish renders the store's `running` and the claim into the file and records the render.
        fs::write(scene.project.join(&plan_path), text("Demo again")).unwrap();
        publish_within(&scene.project, &plan_path, ROLE, "att-own", 30_000).unwrap();
        plan_path
    }

    #[test]
    fn a_plan_the_store_calls_done_closes_its_backlog_and_todo_rows_when_its_own_land_commits() {
        run_in_child(
            "integration::a_plan_the_store_calls_done_closes_its_backlog_and_todo_rows_when_its_own_land_commits",
            || {
                let scene = RepoScene::new("close-cited");
                let (open, queued) = ("p-fghijklmno", "p-fghijklmnp");
                let open_path = scene.add_row(open, "To close", "to-close");
                let queued_path = scene.add_row(queued, "Queued", "queued");
                set_status_call(&scene, queued, "todo");
                assert_eq!(scene.view().items[open].status, "backlog");
                assert_eq!(scene.view().items[queued].status, "todo");
                let plan_path = running_plan(&scene, "demo", &[open, queued], "");
                assert!(scene.project.join(&open_path).exists());
                assert!(scene.project.join(&queued_path).exists());

                // The lead sets the plan done in the store alone: its file still says running.
                set_status_call(&scene, "plan:demo", "done");
                assert!(fs::read_to_string(scene.project.join(&plan_path))
                    .unwrap()
                    .contains("status: running"));
                let out = scene
                    .land_in(
                        &scene.project,
                        &LandCommand {
                            paths: Some(vec![plan_path.clone()]),
                            message: "plan: close cited".into(),
                            ..LandCommand::default()
                        },
                        "att-own",
                    )
                    .unwrap();
                assert!(out.checkpoint_warning.is_none(), "{out:?}");
                for id in [open, queued] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                let reasons: Vec<Option<String>> = scene
                    .events()
                    .iter()
                    .filter_map(|e| match e {
                        Event::StatusSet(s)
                            if s.status == "done" && s.id.starts_with("p-fghijklmn") =>
                        {
                            Some(s.reason.clone())
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(reasons.len(), 2, "{reasons:?}");
                assert!(
                    reasons
                        .iter()
                        .all(|r| r.as_deref().is_some_and(|r| r.contains("plan:demo"))),
                    "{reasons:?}"
                );
                for archived in [
                    "plans/backlog-archive/p-fghijklmno-to-close.md",
                    "plans/backlog-archive/p-fghijklmnp-queued.md",
                ] {
                    let landed = git(&scene.project, &["show", &format!("{}:{archived}", out.main_sha)]);
                    assert!(landed.contains("status: done"), "{archived}: {landed}");
                }
                assert!(!scene.project.join(&open_path).exists());
                assert!(!scene.project.join(&queued_path).exists());
                let plan = git(&scene.project, &["show", &format!("{}:{plan_path}", out.main_sha)]);
                assert!(plan.contains("status: done"), "{plan}");
                let index = git(&scene.project, &["show", &format!("{}:plans/backlog.md", out.main_sha)]);
                assert!(index.contains("(backlog-archive/p-fghijklmno-to-close.md)"), "{index}");
            },
        );
    }

    const OPEN_ROW: &str = "p-fghijklmno";
    const QUEUED_ROW: &str = "p-fghijklmnp";
    const OPEN_ARCHIVED: &str = "plans/backlog-archive/p-fghijklmno-to-close.md";
    const QUEUED_ARCHIVED: &str = "plans/backlog-archive/p-fghijklmnp-queued.md";

    /// A project with a `backlog` row and a `todo` row cited by the running plan `demo` (whose frontmatter also holds
    /// `front`), and a second running plan `other` that cites nothing. The plan paths come back as `(demo, other)`.
    fn two_running_plans(scene: &RepoScene, front: &str) -> (String, String) {
        scene.add_row(OPEN_ROW, "To close", "to-close");
        scene.add_row(QUEUED_ROW, "Queued", "queued");
        set_status_call(scene, QUEUED_ROW, "todo");
        let demo = running_plan(scene, "demo", &[OPEN_ROW, QUEUED_ROW], front);
        let other = running_plan(scene, "other", &[], "");
        (demo, other)
    }

    /// A land of `path` alone, as a lead lands its own plan file.
    fn land_path(
        scene: &RepoScene,
        path: &str,
    ) -> Result<fgos_supervision::land::LandOutcome, LandRefusal> {
        scene.land_in(
            &scene.project,
            &LandCommand {
                paths: Some(vec![path.to_owned()]),
                message: format!("plan: edit {path}"),
                ..LandCommand::default()
            },
            "att-own",
        )
    }

    /// The body of the plan file edited, so a land of it has a change to commit.
    fn touch_plan(scene: &RepoScene, path: &str, label: &str) {
        let text = fs::read_to_string(scene.project.join(path)).unwrap();
        let body = text.lines().last().unwrap().to_owned();
        fs::write(
            scene.project.join(path),
            text.replace(&body, &format!("# {label}")),
        )
        .unwrap();
    }

    fn landed(scene: &RepoScene, sha: &str, path: &str) -> String {
        git(&scene.project, &["show", &format!("{sha}:{path}")])
    }

    #[test]
    fn a_plan_the_store_calls_done_closes_its_rows_when_another_plans_land_renders_it() {
        run_in_child(
            "integration::a_plan_the_store_calls_done_closes_its_rows_when_another_plans_land_renders_it",
            || {
                let scene = RepoScene::new("close-by-other-plan");
                let (_, other) = two_running_plans(&scene, "");
                set_status_call(&scene, "plan:demo", "done");
                touch_plan(&scene, &other, "Other edited");
                let out = land_path(&scene, &other).unwrap();
                assert!(out.checkpoint_warning.is_none(), "{out:?}");
                for id in [OPEN_ROW, QUEUED_ROW] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                for archived in [OPEN_ARCHIVED, QUEUED_ARCHIVED] {
                    assert!(landed(&scene, &out.main_sha, archived).contains("status: done"));
                }
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
                assert!(landed(&scene, &out.main_sha, &other).contains("status: running"));
                let reasons: Vec<Option<String>> = scene
                    .events()
                    .iter()
                    .filter_map(|e| match e {
                        Event::StatusSet(s) if s.status == "done" && s.id.starts_with("p-fghijklmn") => {
                            Some(s.reason.clone())
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(reasons.len(), 2, "{reasons:?}");
                assert!(reasons.iter().all(|r| r.as_deref().is_some_and(|r| r.contains("plan:demo"))));
            },
        );
    }

    #[test]
    fn a_plan_the_store_calls_done_closes_its_rows_when_a_branch_land_renders_it() {
        run_in_child(
            "integration::a_plan_the_store_calls_done_closes_its_rows_when_a_branch_land_renders_it",
            || {
                let scene = RepoScene::new("close-by-branch");
                let (_, other) = two_running_plans(&scene, "");
                set_status_call(&scene, "plan:demo", "done");
                git(&scene.project, &["checkout", "-qb", "feat"]);
                touch_plan(&scene, &other, "Other edited on a branch");
                git(&scene.project, &["commit", "-qam", "edit the other plan"]);
                git(&scene.project, &["checkout", "-q", "trunk"]);
                let out = scene
                    .land_in(
                        &scene.project,
                        &LandCommand {
                            branch: Some("feat".into()),
                            message: "land feat".into(),
                            ..LandCommand::default()
                        },
                        "att-own",
                    )
                    .unwrap();
                assert!(out.checkpoint_warning.is_none(), "{out:?}");
                for id in [OPEN_ROW, QUEUED_ROW] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                for archived in [OPEN_ARCHIVED, QUEUED_ARCHIVED] {
                    assert!(landed(&scene, &out.main_sha, archived).contains("status: done"));
                }
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
            },
        );
    }

    #[test]
    fn a_blocked_row_refuses_its_own_plans_land_and_holds_the_plan_back_in_another_plans_land() {
        run_in_child(
            "integration::a_blocked_row_refuses_its_own_plans_land_and_holds_the_plan_back_in_another_plans_land",
            || {
                let scene = RepoScene::new("blocked-row");
                let (demo, other) = two_running_plans(&scene, "");
                set_status_call(&scene, QUEUED_ROW, "blocked");
                set_status_call(&scene, "plan:demo", "done");

                // The plan's own land is refused by name; nothing lands and the store is untouched.
                let tip = scene.remote_tip();
                let refusal = land_path(&scene, &demo).unwrap_err();
                assert_eq!(refusal.code, "transition-not-allowed", "{refusal}");
                assert!(
                    refusal.detail.contains("demo") && refusal.detail.contains(QUEUED_ROW),
                    "{refusal}"
                );
                assert_eq!(scene.remote_tip(), tip);
                assert_eq!(scene.view().items[OPEN_ROW].status, "backlog");

                // Another plan's land goes on without it: the plan reads running on the target and in the index.
                touch_plan(&scene, &other, "Other edited");
                let out = land_path(&scene, &other).unwrap();
                let warning = out.checkpoint_warning.clone().expect("the held plan is reported");
                assert!(warning.contains("demo") && warning.contains(QUEUED_ROW), "{warning}");
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: running"));
                let index = landed(&scene, &out.main_sha, "plans/backlog.md");
                assert!(index.contains("[demo](demo/plan.md) (running)"), "{index}");
                assert_eq!(scene.view().items[OPEN_ROW].status, "backlog");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "blocked");
                let ledger = RenderLedger::read(&scene.project).unwrap();
                assert!(
                    ledger
                        .renders
                        .get("plan:demo")
                        .is_none_or(|last| !last.text.contains("status: done")),
                    "a held plan keeps its last render record"
                );

                // Once the row can close, the next land renders the plan done and closes both rows.
                set_status_call(&scene, QUEUED_ROW, "todo");
                touch_plan(&scene, &other, "Other edited again");
                let out = land_path(&scene, &other).unwrap();
                assert!(out.checkpoint_warning.is_none(), "{out:?}");
                for id in [OPEN_ROW, QUEUED_ROW] {
                    assert_eq!(scene.view().items[id].status, "done", "{id}");
                }
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
            },
        );
    }

    #[test]
    fn a_row_under_keep_open_is_untouched_when_the_store_alone_calls_its_plan_done() {
        run_in_child(
            "integration::a_row_under_keep_open_is_untouched_when_the_store_alone_calls_its_plan_done",
            || {
                let scene = RepoScene::new("keep-open");
                let (demo, _) =
                    two_running_plans(&scene, &format!("keepOpen:\n  - {QUEUED_ROW}\n"));
                set_status_call(&scene, "plan:demo", "done");
                let out = land_path(&scene, &demo).unwrap();
                assert_eq!(scene.view().items[OPEN_ROW].status, "done");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "todo");
                assert!(landed(&scene, &out.main_sha, OPEN_ARCHIVED).contains("status: done"));
                let kept = "plans/backlog/p-fghijklmnp-queued.md";
                assert!(landed(&scene, &out.main_sha, kept).contains("status: todo"));
                assert!(landed(&scene, &out.main_sha, &demo).contains("status: done"));
            },
        );
    }

    #[test]
    fn a_row_under_keep_open_is_untouched_when_another_plans_land_renders_its_plan_done() {
        run_in_child(
            "integration::a_row_under_keep_open_is_untouched_when_another_plans_land_renders_its_plan_done",
            || {
                let scene = RepoScene::new("keep-open-other-plan");
                let (_, other) =
                    two_running_plans(&scene, &format!("keepOpen:\n  - {QUEUED_ROW}\n"));
                set_status_call(&scene, "plan:demo", "done");
                touch_plan(&scene, &other, "Other edited");
                let out = land_path(&scene, &other).unwrap();
                assert!(out.checkpoint_warning.is_none(), "{out:?}");
                assert_eq!(scene.view().items[OPEN_ROW].status, "done");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "todo");
                assert!(landed(&scene, &out.main_sha, OPEN_ARCHIVED).contains("status: done"));
                let kept = "plans/backlog/p-fghijklmnp-queued.md";
                assert!(landed(&scene, &out.main_sha, kept).contains("status: todo"));
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
            },
        );
    }

    /// A branch `feat` that edits the plan `other` alone, left unlanded, with the checkout back on `trunk`.
    fn branch_editing(scene: &RepoScene, other: &str) {
        git(&scene.project, &["checkout", "-qb", "feat"]);
        touch_plan(scene, other, "Other edited on a branch");
        git(&scene.project, &["commit", "-qam", "edit the other plan"]);
        git(&scene.project, &["checkout", "-q", "trunk"]);
    }

    fn land_feat(scene: &RepoScene) -> Result<fgos_supervision::land::LandOutcome, LandRefusal> {
        scene.land_in(
            &scene.project,
            &LandCommand {
                branch: Some("feat".into()),
                message: "land feat".into(),
                ..LandCommand::default()
            },
            "att-own",
        )
    }

    #[test]
    fn a_row_under_keep_open_is_untouched_when_a_branch_land_renders_its_plan_done() {
        run_in_child(
            "integration::a_row_under_keep_open_is_untouched_when_a_branch_land_renders_its_plan_done",
            || {
                let scene = RepoScene::new("keep-open-branch");
                let (_, other) =
                    two_running_plans(&scene, &format!("keepOpen:\n  - {QUEUED_ROW}\n"));
                set_status_call(&scene, "plan:demo", "done");
                branch_editing(&scene, &other);
                let out = land_feat(&scene).unwrap();
                assert!(out.checkpoint_warning.is_none(), "{out:?}");
                assert_eq!(scene.view().items[OPEN_ROW].status, "done");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "todo");
                assert!(landed(&scene, &out.main_sha, OPEN_ARCHIVED).contains("status: done"));
                let kept = "plans/backlog/p-fghijklmnp-queued.md";
                assert!(landed(&scene, &out.main_sha, kept).contains("status: todo"));
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: done"));
            },
        );
    }

    #[test]
    fn a_branch_land_over_the_real_store_holds_a_plan_whose_row_is_blocked_and_still_lands() {
        run_in_child(
            "integration::a_branch_land_over_the_real_store_holds_a_plan_whose_row_is_blocked_and_still_lands",
            || {
                let scene = RepoScene::new("blocked-row-branch");
                let (_, other) = two_running_plans(&scene, "");
                set_status_call(&scene, QUEUED_ROW, "blocked");
                set_status_call(&scene, "plan:demo", "done");
                branch_editing(&scene, &other);
                let out = land_feat(&scene).expect("another plan's row never stops a branch land");
                let warning = out.checkpoint_warning.clone().expect("the held plan is reported");
                assert!(warning.contains("demo") && warning.contains(QUEUED_ROW), "{warning}");
                assert!(landed(&scene, &out.main_sha, "plans/demo/plan.md").contains("status: running"));
                assert!(landed(&scene, &out.main_sha, &other).contains("Other edited on a branch"));
                assert_eq!(scene.view().items[OPEN_ROW].status, "backlog");
                assert_eq!(scene.view().items[QUEUED_ROW].status, "blocked");
            },
        );
    }

    #[test]
    fn a_concurrent_land_between_publish_and_settle_cannot_revert_the_import() {
        run_in_child(
            "integration::a_concurrent_land_between_publish_and_settle_cannot_revert_the_import",
            || {
                let scene = RepoScene::new("between-publish-and-settle");
                let row_a = scene.add_row("p-ghijklmnop", "Original title", "orig-title");
                let row_close = scene.add_row("p-closeaaaaa", "To close", "to-close");
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::create_dir_all(scene.project.join("plans/other")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: running\nsource:\n  - p-closeaaaaa\n---\n\n# Demo\n",
                )
                .unwrap();
                fs::write(
                    scene.project.join("plans/other/plan.md"),
                    "---\nstatus: draft\n---\n\n# Other\n",
                )
                .unwrap();
                publish_within(
                    &scene.project,
                    "plans/demo/plan.md",
                    ROLE,
                    "att-own",
                    30_000,
                )
                .unwrap();
                publish_within(
                    &scene.project,
                    "plans/other/plan.md",
                    ROLE,
                    "att-own",
                    30_000,
                )
                .unwrap();

                // Advance `row_a` priority in the store (triggers a deferred both-sides question on A),
                // and mark `row_close` `delivered` at the last stage so A's plan turning `done` closes it.
                let call_prio = DoorCall {
                    sub: "set".into(),
                    positional: vec!["p-ghijklmnop".into()],
                    status: None,
                    reason: None,
                    lifts: None,
                    layer_c: None,
                    work_type: None,
                    ceiling: None,
                    goal_rank: None,
                    reviewed: None,
                    active: None,
                    not_before: None,
                    waiting_on: Some("store prio".into()),
                    relations: Vec::new(),
                    remove: false,
                    base: None,
                    key: None,
                    ..Default::default()
                };
                backlog_host::run_call(
                    &scene.project,
                    RepoScene::shipped,
                    &call_prio,
                    &scene.caller(),
                )
                .unwrap();
                {
                    let log = StoreItemLog::open(&scene.project, "att-own").unwrap();
                    let base = scene.view().version("p-closeaaaaa").to_owned();
                    log.append(&Event::StatusSet(StatusSet {
                        id: "p-closeaaaaa".into(),
                        status: "delivered".into(),
                        status_b: None,
                        status_c: None,
                        status_category: "active".into(),
                        reason: None,
                        park_reason: None,
                        not_before: None,
                        waiting_on: None,
                        envelope: Envelope {
                            writer: Writer {
                                kind: Some("person".into()),
                                session_id: None,
                                handle: "sam".into(),
                                roles: vec![],
                                persona: None,
                                pane: None,
                                machine: "m-test".into(),
                                author: None,
                                commit: None,
                            },
                            base_version: base,
                            idempotency_key: "deliver-close".into(),
                            at: "2026-12-10T00:00:00Z".into(),
                        },
                    }))
                    .unwrap();
                    log.append(&Event::StageSet(StageSet {
                        id: "p-closeaaaaa".into(),
                        stage: "execute".into(),
                        step: None,
                        workflow: None,
                        workflow_digest: None,
                        envelope: Envelope {
                            writer: Writer {
                                kind: Some("person".into()),
                                session_id: None,
                                handle: "sam".into(),
                                roles: vec![],
                                persona: None,
                                pane: None,
                                machine: "m-test".into(),
                                author: None,
                                commit: None,
                            },
                            base_version: "deliver-close".into(),
                            idempotency_key: "deliver-close-stage".into(),
                            at: "2026-12-10T00:00:00Z".into(),
                        },
                    }))
                    .unwrap();
                }

                // Branch `topic` makes: (1) a valid hand edit on `row_a` title, (2) a both-sides edit on
                // `row_a` waitingOn, and (3) `plans/demo/plan.md` turning `done` citing `row_close`.
                git(&scene.project, &["checkout", "-qb", "topic"]);
                let row_a_text = fs::read_to_string(scene.project.join(&row_a)).unwrap();
                fs::write(
                    scene.project.join(&row_a),
                    row_a_text
                        .replace("title: Original title", "title: A's import")
                        .replace("\n---\n", "\nwaitingOn: branch edit\n---\n"),
                )
                .unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: done\nsource:\n  - p-closeaaaaa\n---\n\n# Demo\n",
                )
                .unwrap();
                git(&scene.project, &["commit", "-qam", "topic edits"]);
                git(&scene.project, &["checkout", "-q", "trunk"]);

                // Run Land A (branch land) with a settle hook that triggers Land B concurrently while A still
                // holds the merge slot and has NOT yet run `checkpoint_settle`.
                let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
                let b_done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                type LandB = std::thread::JoinHandle<(
                    std::time::Instant,
                    fgos_supervision::land::LandOutcome,
                )>;
                let b_handle: std::sync::Arc<std::sync::Mutex<Option<LandB>>> =
                    std::sync::Arc::default();
                let settle_finished = std::sync::Arc::new(std::sync::Mutex::new(None));

                let driver_a = GitDriver::new(&scene.state).unwrap();
                let repo_a = match driver_a
                    .resolve_repo(&scene.project, &scene.project)
                    .unwrap()
                {
                    ResolveRepo::Repository(r) => r,
                    _ => panic!("not a repo"),
                };
                let grant_a = RemoteGrant {
                    name: "origin".into(),
                    pinned_url: scene.remote.to_string_lossy().into_owned(),
                };
                let next_a = || format!("op-{}", OPS.fetch_add(1, Ordering::Relaxed));
                let dead_a = |_: &str| false;
                let config_a = LandConfig {
                    gates: vec![fgos_supervision::land::Gate {
                        run: "true".into(),
                        when: Vec::new(),
                    }],
                    regenerate: None,
                };
                let index_a = |root: &Path, committing: &[String]| {
                    portfolio::backlog_index(&driver_a, &repo_a, root, committing)
                };
                let log_a = StoreItemLog::open(&scene.project, "att-own").unwrap();
                let registry_a = super::backlog_door::CompiledRegistry {
                    root: scene.project.clone(),
                };
                let pending_a = PendingFileStore::under(&scene.project);
                let asked_a = std::sync::Arc::clone(&asked);
                let ask_a = |q: &super::session_write_publish::OwnerQuestion| {
                    asked_a.lock().unwrap().push(q.clone());
                    Ok(())
                };
                let door_a = super::backlog_door::Door {
                    log: &log_a,
                    caller: &TestCaller("att-own"),
                    registry: &registry_a,
                    clock: &super::backlog_door::SystemClock,
                    claims: &NoClaimsTest,
                    pending: &pending_a,
                };
                let env_a = super::session_write_publish::CheckpointEnv {
                    door: &door_a,
                    main: &scene.project,
                    ask: &ask_a,
                };
                let held_a = || {
                    super::backlog_host::hold_write(&scene.project).map_err(|e| {
                        fgos_supervision::land::CheckpointRefusal {
                            code: e.code,
                            detail: e.detail,
                        }
                    })
                };
                let pending_fn = || {
                    pending_a
                        .list()
                        .map_err(|why| fgos_supervision::land::CheckpointRefusal {
                            code: "pending-file-unreadable".into(),
                            detail: why,
                        })
                };
                let load_a = |req: &fgos_supervision::land::CheckpointRequest<'_>| {
                    let _guard = held_a()?;
                    super::session_write_publish::checkpoint_load(&env_a, req)
                };
                let snapshot_a = super::session_write_publish::StoreSnapshot::default();
                let done_a = |root: &Path| {
                    super::session_write_publish::checkpoint_done_plans(&env_a, &snapshot_a, root)
                };
                let close_a = |plans: &[fgos_supervision::land::PlanRows]| {
                    super::session_write_publish::checkpoint_close_items(&env_a, &snapshot_a, plans)
                };

                // Clone another working directory for Land B so Land B can run concurrently on the same project.
                let project_b = scene.project.clone();
                let remote_b = scene.remote.clone();
                let state_b = scene.state.clone();
                let b_done_flag = std::sync::Arc::clone(&b_done);
                let b_handle_slot = std::sync::Arc::clone(&b_handle);
                let settle_finished_a = std::sync::Arc::clone(&settle_finished);

                let settle_a = |s: &fgos_supervision::land::Settlement<'_>| {
                    // Launch Land B right as A enters settle (before A settles store writes/ledger).
                    let project_b = project_b.clone();
                    let remote_b = remote_b.clone();
                    let state_b = state_b.clone();
                    let b_done_flag = std::sync::Arc::clone(&b_done_flag);
                    let handle = std::thread::spawn(move || {
                        let driver_b = GitDriver::new(&state_b).unwrap();
                        let repo_b = match driver_b.resolve_repo(&project_b, &project_b).unwrap() {
                            ResolveRepo::Repository(r) => r,
                            _ => panic!("not a repo"),
                        };
                        let grant_b = RemoteGrant {
                            name: "origin".into(),
                            pinned_url: remote_b.to_string_lossy().into_owned(),
                        };
                        let next_b = || format!("op-{}", OPS.fetch_add(1, Ordering::Relaxed));
                        let dead_b = |_: &str| false;
                        let config_b = LandConfig {
                            gates: vec![fgos_supervision::land::Gate {
                                run: "true".into(),
                                when: Vec::new(),
                            }],
                            regenerate: None,
                        };
                        let index_b = |root: &Path, committing: &[String]| {
                            portfolio::backlog_index(&driver_b, &repo_b, root, committing)
                        };
                        let out = with_backlog_port(&project_b, "att-own", &index_b, |port_b| {
                            let ports_b = LandPorts {
                                git: &driver_b,
                                repo: &repo_b,
                                remote: &grant_b,
                                writer: "att-own",
                                operation_id: &next_b,
                                runner: &ShellRunner,
                                writer_is_dead: &dead_b,
                                log_dir: &project_b.join(".fgos/runtime/land"),
                                wait_ms: 30_000,
                                slot_wait_ms: 30_000,
                                backlog_index: Some(port_b),
                                worktree_removal: None,
                                load_1m: None,
                                capacity: None,
                                consent: None,
                            };
                            land(
                                &LandCommand {
                                    paths: Some(vec!["plans/other/plan.md".into()]),
                                    message: "land B".into(),
                                    ..LandCommand::default()
                                },
                                &config_b,
                                &ports_b,
                            )
                        })
                        .unwrap();
                        let done_at = std::time::Instant::now();
                        b_done_flag.store(true, Ordering::SeqCst);
                        (done_at, out)
                    });
                    *b_handle_slot.lock().unwrap() = Some(handle);
                    // Wait briefly before running `checkpoint_settle`: Land B must still be blocked on the slot.
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    assert!(
                        !b_done.load(Ordering::SeqCst),
                        "Land B must wait on the merge slot while Land A settles"
                    );
                    let _guard = held_a().map_err(|e| e.detail)?;
                    let res =
                        super::session_write_publish::checkpoint_settle(&env_a, &pending_a, s);
                    *settle_finished_a.lock().unwrap() = Some(std::time::Instant::now());
                    res
                };

                let caller_a = CheckpointCaller {
                    handle: "att-own".into(),
                    roles: Vec::new(),
                    machine: "m-test".into(),
                    is_agent: true,
                };
                let port_a = fgos_supervision::land::BacklogPort {
                    classify: &portfolio::classify_backlog_ref,
                    index: &index_a,
                    checkpoint: Some(fgos_supervision::land::CheckpointPort {
                        caller: &caller_a,
                        pending: &pending_fn,
                        done_plans: &done_a,
                        load: &load_a,
                        close_items: &close_a,
                        settle: &settle_a,
                    }),
                };
                let ports_a = LandPorts {
                    git: &driver_a,
                    repo: &repo_a,
                    remote: &grant_a,
                    writer: "att-own",
                    operation_id: &next_a,
                    runner: &ShellRunner,
                    writer_is_dead: &dead_a,
                    log_dir: &scene.project.join(".fgos/runtime/land"),
                    wait_ms: 30_000,
                    slot_wait_ms: 30_000,
                    backlog_index: Some(port_a),
                    worktree_removal: None,
                    load_1m: None,
                    capacity: None,
                    consent: None,
                };
                // Write Land B's plan change before Land A starts; B commits what is on disk when it takes the slot.
                fs::write(
                    scene.project.join("plans/other/plan.md"),
                    "---\nstatus: draft\n---\n\n# Other B\n",
                )
                .unwrap();
                let out_a = land(
                    &LandCommand {
                        branch: Some("topic".into()),
                        message: "land A".into(),
                        ..LandCommand::default()
                    },
                    &config_a,
                    &ports_a,
                )
                .unwrap();
                assert!(out_a.checkpoint_warning.is_none(), "{out_a:?}");

                let (b_finished, out_b) = b_handle
                    .lock()
                    .unwrap()
                    .take()
                    .expect("Land B spawned")
                    .join()
                    .expect("Land B joined");
                let a_settled = settle_finished.lock().unwrap().expect("A settled");
                assert!(
                    b_finished >= a_settled,
                    "Land B must finish only after Land A finishes settling"
                );
                assert!(
                    git(
                        &scene.project,
                        &["show", &format!("{}:{row_a}", out_b.main_sha)]
                    )
                    .contains("title: A's import"),
                    "concurrent Land B must not revert A's import"
                );
                assert!(
                    git(
                        &scene.project,
                        &["show", &format!("{}:{row_a}", out_b.main_sha)]
                    )
                    .contains("waitingOn: store prio"),
                    "store value must win over both-sides branch edit"
                );
                let archived_close = "plans/backlog-archive/p-closeaaaaa-to-close.md";
                let archived_a = git(
                    &scene.project,
                    &["show", &format!("{}:{archived_close}", out_a.main_sha)],
                );
                let archived_text = git(
                    &scene.project,
                    &["show", &format!("{}:{archived_close}", out_b.main_sha)],
                );
                let store_close = scene.view().items.get("p-closeaaaaa").cloned();
                assert!(
                    archived_text.contains("status: done"),
                    "cited item close and archive move must be settled before Land B reads it; a:\n{archived_a}\nb:\n{archived_text}\nstore: {store_close:?}"
                );
                assert!(
                    !scene.project.join(&row_close).exists(),
                    "archived source path must be removed"
                );
                let view = scene.view();
                assert_eq!(view.items["p-ghijklmnop"].title, "A's import");
                assert_eq!(
                    view.items["p-ghijklmnop"].waiting_on.as_deref(),
                    Some("store prio")
                );
                assert_eq!(view.items["p-closeaaaaa"].status, "done");
                assert_eq!(
                    asked.lock().unwrap().len(),
                    1,
                    "both-sides owner question settled once during A before B runs"
                );
            },
        );
    }

    #[test]
    fn reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent() {
        run_in_child(
            "integration::reverse_load_imports_person_only_transition_for_owner_and_refuses_for_agent",
            || {
                let scene = RepoScene::new("writer-identity");
                let row_path = scene.add_row("p-pausedaaaa", "Paused row", "paused-row");
                for status in ["todo", "paused"] {
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec!["p-pausedaaaa".into()],
                        status: Some(status.into()),
                        reason: None,
                        lifts: None,
                        layer_c: None,
                        work_type: None,
                        ceiling: None,
                        goal_rank: None,
                        reviewed: None,
                        active: None,
                        not_before: None,
                        waiting_on: None,
                        relations: Vec::new(),
                        remove: false,
                        base: None,
                        key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(&scene.project, RepoScene::shipped, &call, &scene.caller())
                        .unwrap();
                }
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(&scene.project, "plans/demo/plan.md", ROLE, "att-own", 30_000)
                    .unwrap();
                assert_eq!(scene.view().items["p-pausedaaaa"].status, "paused");

                // Hand edit paused -> todo (in-flight in markdown frontmatter, person-only in vocabulary).
                let paused_text = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                let edited = paused_text.replace("status: paused", "status: in-flight");
                fs::write(scene.project.join(&row_path), &edited).unwrap();

                // 1. Agent caller injected through the same seam is refused with transition-not-allowed (person-only).
                let agent_caller = CheckpointCaller {
                    handle: "agent@m-test".into(),
                    roles: vec!["lead:P09".into()],
                    machine: "m-test".into(),
                    is_agent: true,
                };
                let err = scene
                    .land_in_as(
                        &scene.project,
                        &LandCommand {
                            paths: Some(vec![row_path.clone()]),
                            message: "agent attempt".into(),
                            ..LandCommand::default()
                        },
                        "att-own",
                        agent_caller,
                    )
                    .expect_err("agent cannot perform person-only transition");
                assert_eq!(err.code, "land-reverse-load-refused", "{err}");
                assert!(
                    err.detail.contains("transition-not-allowed"),
                    "expected person-only transition refusal: {err}"
                );
                assert_eq!(scene.view().items["p-pausedaaaa"].status, "paused");

                // 2. Person caller carried through load and settle imports paused -> todo even when the process
                // environment holds an agent session / unminted state root (never re-resolved at settle).
                std::env::set_var("CLAUDE_CODE_SESSION_ID", "sess-agent-env");
                let empty_state = scene.root.join("empty-state");
                fs::create_dir_all(&empty_state).unwrap();
                fs::set_permissions(&empty_state, fs::Permissions::from_mode(0o700)).unwrap();
                std::env::set_var("FGOS_STATE_ROOT", &empty_state);
                let owner_caller = CheckpointCaller {
                    handle: "owner@m-test".into(),
                    roles: vec!["work:tsk-4f2a7q9zb3".into()],
                    machine: "m-test".into(),
                    is_agent: false,
                };
                let outcome = scene
                    .land_in_as(
                        &scene.project,
                        &LandCommand {
                            paths: Some(vec![row_path.clone()]),
                            message: "owner hand edit".into(),
                            ..LandCommand::default()
                        },
                        "att-own",
                        owner_caller,
                    )
                    .expect("carried person caller must succeed at both load and settle");
                assert!(outcome.checkpoint_warning.is_none(), "{outcome:?}");
                assert_eq!(scene.view().items["p-pausedaaaa"].status, "todo");
                let last_env = scene.events().last().unwrap().envelope().clone();
                assert_eq!(last_env.writer.handle, "owner@m-test");
                assert_eq!(last_env.writer.roles, vec!["work:tsk-4f2a7q9zb3".to_owned()]);
                assert_eq!(last_env.writer.machine, "m-test");
                assert_eq!(last_env.writer.kind.as_deref(), Some("person"));
            },
        );
    }

    #[test]
    fn unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent() {
        run_in_child(
            "integration::unresolvable_caller_and_unreadable_process_table_fail_closed_as_agent",
            || {
                let scene = RepoScene::new("unresolvable-caller");
                let row_path = scene.add_row("p-pausedbbbb", "Paused row", "paused-row-2");
                for status in ["todo", "paused"] {
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec!["p-pausedbbbb".into()],
                        status: Some(status.into()),
                        reason: None,
                        lifts: None,
                        layer_c: None,
                        work_type: None,
                        ceiling: None,
                        goal_rank: None,
                        reviewed: None,
                        active: None,
                        not_before: None,
                        waiting_on: None,
                        relations: Vec::new(),
                        remove: false,
                        base: None,
                        key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(
                        &scene.project,
                        RepoScene::shipped,
                        &call,
                        &scene.caller(),
                    )
                    .unwrap();
                }
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(
                    &scene.project,
                    "plans/demo/plan.md",
                    ROLE,
                    "att-own",
                    30_000,
                )
                .unwrap();

                // When the state root has a minted machine id but IdentityCaller fails (no session key and
                // unreadable pid), the unresolved fallback keeps the machine id and fails closed as agent.
                for var in [
                    "FGOS_SESSION_ID",
                    "CLAUDE_CODE_SESSION_ID",
                    "CODEX_THREAD_ID",
                    "PI_SESSION_ID",
                ] {
                    std::env::remove_var(var);
                }
                let minted_id = fgos_identity::machine_info(&scene.state).unwrap().id;
                let with_minted = resolve_checkpoint_caller_at(&scene.state, u32::MAX, "att-own");
                assert!(with_minted.is_agent);
                assert_eq!(with_minted.handle, "att-own");
                assert_eq!(with_minted.machine, minted_id);

                // Point FGOS_STATE_ROOT to an unminted directory so IdentityCaller cannot resolve the caller.
                let unminted = scene.root.join("unminted-state");
                fs::create_dir_all(&unminted).unwrap();
                fs::set_permissions(&unminted, fs::Permissions::from_mode(0o700)).unwrap();
                let resolved =
                    resolve_checkpoint_caller_at(&unminted, std::process::id(), "att-own");
                assert!(
                    resolved.is_agent,
                    "unresolvable caller must fail closed as agent"
                );
                assert_eq!(resolved.handle, "att-own");
                assert_eq!(resolved.machine, "");

                std::env::set_var("FGOS_STATE_ROOT", &unminted);
                let paused_text = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    paused_text.replace("status: paused", "status: in-flight"),
                )
                .unwrap();
                let err = scene
                    .land_in(
                        &scene.project,
                        &LandCommand {
                            paths: Some(vec![row_path]),
                            message: "unresolvable caller attempt".into(),
                            ..LandCommand::default()
                        },
                        "att-own",
                    )
                    .expect_err("unresolvable caller must be treated as agent and refuse person-only transition");
                assert_eq!(err.code, "land-reverse-load-refused", "{err}");
                assert!(
                    err.detail.contains("transition-not-allowed"),
                    "expected person-only transition refusal: {err}"
                );
                assert_eq!(scene.view().items["p-pausedbbbb"].status, "paused");
            },
        );
    }

    #[test]
    fn lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition() {
        run_reparented_in_child(
            "integration::lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition",
            || {
                assert_eq!(
                    fgos_identity::resolve::agent_in_ancestry(
                        fgos_identity::os_process_tree().as_ref(),
                        Some(std::process::id()),
                    ),
                    None,
                    "reparented child must have no agent CLI ancestor"
                );

                let scene = RepoScene::new("lead-role-no-agent");
                let pid = std::process::id();
                let head = fgos_identity::HeadRef {
                    pid,
                    start_time: fgos_process::facts::identity_of(fgos_process::ProcId(pid))
                        .unwrap()
                        .start_time,
                };
                let key = fgos_identity::WriterKey {
                    source: "FGOS_SESSION_ID",
                    value: "att-lead",
                };
                fgos_identity::directory::register_writer(
                    &scene.state,
                    None,
                    &key,
                    &head,
                    &["lead:P09".to_owned()],
                    false,
                    None,
                )
                .unwrap();
                std::env::set_var("FGOS_SESSION_ID", "att-lead");
                std::env::remove_var("FGOS_HEAD_PERSONA");

                let resolved = resolve_checkpoint_caller("att-lead");
                assert!(
                    resolved.is_agent,
                    "resolved lead: role caller must be agent even with no agent ancestor: {resolved:?}"
                );
                assert_eq!(resolved.roles, vec!["lead:P09".to_owned()]);

                let row_path = scene.add_row("p-pausedcccc", "Paused row", "paused-row-3");
                for status in ["todo", "paused"] {
                    let call = DoorCall {
                        sub: "set".into(),
                        positional: vec!["p-pausedcccc".into()],
                        status: Some(status.into()),
                        reason: None,
                        lifts: None,
                        layer_c: None,
                        work_type: None,
                        ceiling: None,
                        goal_rank: None,
                        reviewed: None,
                        active: None,
                        not_before: None,
                        waiting_on: None,
                        relations: Vec::new(),
                        remove: false,
                        base: None,
                        key: None,
                        ..Default::default()
                    };
                    backlog_host::run_call(
                        &scene.project,
                        RepoScene::shipped,
                        &call,
                        &scene.caller(),
                    )
                    .unwrap();
                }
                fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
                fs::write(
                    scene.project.join("plans/demo/plan.md"),
                    "---\nstatus: draft\n---\n\n# Demo\n",
                )
                .unwrap();
                publish_within(
                    &scene.project,
                    "plans/demo/plan.md",
                    ROLE,
                    "att-lead",
                    30_000,
                )
                .unwrap();

                let paused_text = fs::read_to_string(scene.project.join(&row_path)).unwrap();
                fs::write(
                    scene.project.join(&row_path),
                    paused_text.replace("status: paused", "status: in-flight"),
                )
                .unwrap();
                let err = scene
                    .land_in(
                        &scene.project,
                        &LandCommand {
                            paths: Some(vec![row_path]),
                            message: "lead role hand edit".into(),
                            ..LandCommand::default()
                        },
                        "att-lead",
                    )
                    .expect_err(
                        "lead: role caller must be treated as agent and refuse paused -> in-flight",
                    );
                assert_eq!(err.code, "land-reverse-load-refused", "{err}");
                assert!(
                    err.detail.contains("transition-not-allowed"),
                    "expected person-only transition refusal: {err}"
                );
                assert_eq!(scene.view().items["p-pausedcccc"].status, "paused");
            },
        );
    }

    const UNCLAIMED_PLAN: &str = "plans/demo/plan.md";
    const CLAIMED_TEXT: &str =
        "---\nstatus: ready\nlead: head:lead-x\nhost: machine-x\nbase: abc123\n---\n\n# Demo\n";

    /// Trunk carries a plan with lead/host/base, and the record knows it (a status fact) but holds no claim.
    fn scene_with_plan_the_record_knows_without_a_claim(name: &str) -> RepoScene {
        let scene = RepoScene::new(name);
        fs::create_dir_all(scene.project.join("plans/demo")).unwrap();
        fs::write(scene.project.join(UNCLAIMED_PLAN), CLAIMED_TEXT).unwrap();
        // A branch land runs the checkpoint only where the portfolio's backlog folder exists.
        fs::create_dir_all(scene.project.join("plans/backlog")).unwrap();
        fs::write(scene.project.join("plans/backlog/.gitkeep"), "").unwrap();
        git(
            &scene.project,
            &["add", UNCLAIMED_PLAN, "plans/backlog/.gitkeep"],
        );
        git(&scene.project, &["commit", "-qm", "add plan"]);
        git(&scene.project, &["push", "-q", "origin", "trunk"]);
        let log = StoreItemLog::open(&scene.project, "att-own").unwrap();
        let caller = TestCaller("att-own");
        let registry = super::backlog_door::CompiledRegistry {
            root: scene.project.clone(),
        };
        let pending = PendingFileStore::under(&scene.project);
        let door = super::backlog_door::Door {
            log: &log,
            caller: &caller,
            registry: &registry,
            clock: &super::backlog_door::SystemClock,
            claims: &NoClaimsTest,
            pending: &pending,
        };
        door.set_artifact(
            "plan:demo",
            "ready",
            None,
            None,
            &super::backlog_door::WriteOpts::default(),
        )
        .unwrap();
        scene
    }

    fn land_branch(scene: &RepoScene) -> Result<fgos_supervision::land::LandOutcome, LandRefusal> {
        scene.land_in_as(
            &scene.project,
            &LandCommand {
                branch: Some("feat".into()),
                message: "land feat".into(),
                ..LandCommand::default()
            },
            "att-own",
            CheckpointCaller {
                handle: "att-own".into(),
                roles: vec!["lead:P09".into()],
                machine: "m-test".into(),
                is_agent: true,
            },
        )
    }

    #[test]
    fn branch_land_that_does_not_touch_a_plan_without_a_record_claim_lands_and_keeps_its_claim_lines(
    ) {
        run_in_child(
            "integration::branch_land_that_does_not_touch_a_plan_without_a_record_claim_lands_and_keeps_its_claim_lines",
            || {
                let scene = scene_with_plan_the_record_knows_without_a_claim("unclaimed-plan-untouched");
                git(&scene.project, &["checkout", "-qb", "feat"]);
                // The branch changes another portfolio file, so the land's checkpoint runs, and leaves the demo plan alone.
                fs::create_dir_all(scene.project.join("plans/other")).unwrap();
                fs::write(scene.project.join("plans/other/plan.md"), "---\nstatus: draft\n---\n\n# Other\n").unwrap();
                git(&scene.project, &["add", "plans/other/plan.md"]);
                git(&scene.project, &["commit", "-qm", "another plan"]);
                git(&scene.project, &["checkout", "-q", "trunk"]);
                let out = land_branch(&scene).expect("a land that never touched the plan is not refused");
                let landed = git(&scene.project, &["show", &format!("{}:{UNCLAIMED_PLAN}", out.main_sha)]);
                assert_eq!(landed, CLAIMED_TEXT.trim_end_matches('\n'), "lead/host/base are unchanged on the target");
            },
        );
    }

    #[test]
    fn branch_land_that_changes_the_lead_of_a_plan_without_a_record_claim_is_refused_claim_not_held(
    ) {
        run_in_child(
            "integration::branch_land_that_changes_the_lead_of_a_plan_without_a_record_claim_is_refused_claim_not_held",
            || {
                let scene = scene_with_plan_the_record_knows_without_a_claim("unclaimed-plan-changed");
                git(&scene.project, &["checkout", "-qb", "feat"]);
                fs::write(
                    scene.project.join(UNCLAIMED_PLAN),
                    CLAIMED_TEXT.replace("head:lead-x", "head:lead-y"),
                )
                .unwrap();
                git(&scene.project, &["commit", "-qam", "change lead"]);
                git(&scene.project, &["checkout", "-q", "trunk"]);
                let err = land_branch(&scene).expect_err("a branch that rewrites the lead is refused");
                assert_eq!(err.code, "land-reverse-load-refused", "{err}");
                assert!(err.detail.contains("claim-not-held"), "{err}");
            },
        );
    }

    #[test]
    fn checkpoint_load_refuses_when_question_store_is_unreadable() {
        run_in_child(
            "integration::checkpoint_load_refuses_when_question_store_is_unreadable",
            || {
                let scene = RepoScene::new("bad-qstore");
                let disc_path = "plans/discussions/ds-aaaaaaaaaa-q/DISCUSSION.md";
                fs::create_dir_all(scene.project.join("plans/discussions/ds-aaaaaaaaaa-q"))
                    .unwrap();
                fs::write(
                    scene.project.join(disc_path),
                    "---\nid: ds-aaaaaaaaaa\ntitle: Q\nstatus: open\nsource: []\ncreated: 2026-12-10\n---\n\n# Q\n",
                )
                .unwrap();
                git(&scene.project, &["add", disc_path]);
                git(&scene.project, &["commit", "-qm", "add discussion"]);
                git(&scene.project, &["push", "-q", "origin", "trunk"]);

                // Seed the discussion in the work-item store, render it once, then create a both-sides change.
                let log = StoreItemLog::open(&scene.project, "att-own").unwrap();
                let caller = TestCaller("att-own");
                let registry = super::backlog_door::CompiledRegistry {
                    root: scene.project.clone(),
                };
                let pending = PendingFileStore::under(&scene.project);
                let door = super::backlog_door::Door {
                    log: &log,
                    caller: &caller,
                    registry: &registry,
                    clock: &super::backlog_door::SystemClock,
                    claims: &NoClaimsTest,
                    pending: &pending,
                };
                door.set_artifact(
                    "discussion:ds-aaaaaaaaaa",
                    "open",
                    None,
                    None,
                    &super::backlog_door::WriteOpts::default(),
                )
                .unwrap();
                publish_within(&scene.project, disc_path, ROLE, "att-own", 30_000).unwrap();

                // Both sides change `status`.
                door.set_artifact(
                    "discussion:ds-aaaaaaaaaa",
                    "settled",
                    None,
                    None,
                    &super::backlog_door::WriteOpts::default(),
                )
                .unwrap();
                let current = fs::read_to_string(scene.project.join(disc_path)).unwrap();
                fs::write(
                    scene.project.join(disc_path),
                    current.replace("status: open", "status: paused"),
                )
                .unwrap();

                // Make the `project:questions` stream active log unreadable so reading ordinals fails.
                let q_stream_dir = scene.project.join(".git/fgos/events/project:questions");
                fs::create_dir_all(q_stream_dir.join("active.jsonl")).unwrap();

                let err = publish_within(&scene.project, disc_path, ROLE, "att-own", 30_000)
                    .expect_err(
                        "corrupt question store must refuse instead of reading as 0 questions",
                    );
                assert_eq!(
                    err.refusal.code, "land-question-store-unreadable",
                    "{err:?}"
                );
            },
        );
    }

    struct TestCaller(&'static str);
    impl fgos_work_item::Caller for TestCaller {
        fn caller(&self) -> Result<fgos_work_item::CallerInfo, fgos_work_item::Refusal> {
            Ok(fgos_work_item::CallerInfo {
                handle: self.0.to_owned(),
                roles: Vec::new(),
                machine: String::new(),
                is_agent: true,
            })
        }
    }

    struct NoClaimsTest;
    impl fgos_work_item::ClaimRef for NoClaimsTest {
        fn create(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<fgos_work_item::ClaimHolder, fgos_work_item::Refusal> {
            Err(fgos_work_item::Refusal::new("claims-unavailable"))
        }
        fn advance(
            &self,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<fgos_work_item::ClaimHolder, fgos_work_item::Refusal> {
            Err(fgos_work_item::Refusal::new("claims-unavailable"))
        }
        fn read_holder(
            &self,
            _: &str,
        ) -> Result<Option<fgos_work_item::ClaimHolder>, fgos_work_item::Refusal> {
            Ok(None)
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), fgos_work_item::Refusal> {
            Err(fgos_work_item::Refusal::new("claims-unavailable"))
        }
    }
}
