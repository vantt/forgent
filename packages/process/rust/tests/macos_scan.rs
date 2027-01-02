//! The macOS process scan against real processes: a child of this test
//! binary is found with its identity, executable, real working directory,
//! arguments and asked environment name; the scanner is left out unless asked
//! for; pid 1 stays in the list with uid 0 and its failed reads named; and
//! `view_of` of an ended process is `None`.
#![cfg(target_os = "macos")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use fgos_process::facts::{self, Observed, Scan, ScanFilter};
use fgos_process::ProcId;

const ROLE: &str = "FGOS_MACOS_SCAN_TEST_ROLE";
const READY_FILE: &str = "FGOS_MACOS_SCAN_TEST_READY_FILE";
const MARKER_ENV: &str = "FGOS_SCAN_TEST_MARKER";
const OTHER_ENV: &str = "FGOS_SCAN_TEST_OTHER";

/// Re-executed by the parent with `ROLE=scan-target`: write the ready marker
/// and sleep until killed. Does nothing in an ordinary test run.
#[test]
fn child_entry() {
    if std::env::var(ROLE).as_deref() != Ok("scan-target") {
        return;
    }
    fs::write(
        std::env::var(READY_FILE).expect("ready file path"),
        b"ready",
    )
    .expect("ready marker");
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = fgos_process::test_support::temp_dir().join(format!(
            "fgos-macos-scan-{tag}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("scratch dir");
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn wait_for(path: &Path, child: &mut Child) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !path.exists() {
        if let Some(status) = child.try_wait().expect("try_wait") {
            panic!("child exited before it was ready: {status}");
        }
        assert!(Instant::now() < deadline, "child never became ready");
        std::thread::sleep(Duration::from_millis(20));
    }
}

const CHILD_ARGS: [&str; 4] = [
    "--exact",
    "macos_scan::child_entry",
    "--nocapture",
    "--test-threads=1",
];

fn spawn_scan_child(cwd: &Path, ready_path: &Path, marker: &str) -> Child {
    Command::new(std::env::current_exe().expect("test binary"))
        .args(CHILD_ARGS)
        .current_dir(cwd)
        .env(ROLE, "scan-target")
        .env(READY_FILE, ready_path)
        .env(MARKER_ENV, marker)
        .env(OTHER_ENV, "unrequested")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn child")
}

/// The spawned scan target, killed and reaped on drop, so a failed assertion in
/// the test never leaves it running.
struct ScanChild(Child);

impl ScanChild {
    fn spawn(cwd: &Path, ready_path: &Path, marker: &str) -> Self {
        Self(spawn_scan_child(cwd, ready_path, marker))
    }

    fn id(&self) -> u32 {
        self.0.id()
    }

    fn wait_until_ready(&mut self, ready_path: &Path) {
        wait_for(ready_path, &mut self.0);
    }

    fn kill_and_wait(&mut self) {
        // A child that already exited and was reaped makes both calls no-ops.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for ScanChild {
    fn drop(&mut self) {
        self.kill_and_wait();
    }
}

#[test]
fn scan_sees_child_facts_and_pid_1_and_honors_include_self() {
    let scratch = Scratch::new("child");
    let child_cwd = scratch.0.join("work");
    fs::create_dir_all(&child_cwd).expect("child cwd");
    let ready_path = scratch.0.join("ready");
    let marker_val = scratch
        .0
        .join("marker-value")
        .to_string_lossy()
        .into_owned();

    let mut child = ScanChild::spawn(&child_cwd, &ready_path, &marker_val);
    child.wait_until_ready(&ready_path);
    let child_pid = child.id();

    let filter = ScanFilter {
        env_keys: vec![MARKER_ENV.to_string()],
        include_self: false,
    };
    let Scan::Views(views) = facts::scan(&filter) else {
        panic!("macOS must support process scan");
    };

    assert!(
        views.iter().all(|v| v.pid.0 != std::process::id()),
        "include_self=false leaves the scanner out"
    );

    let view = views
        .iter()
        .find(|v| v.pid.0 == child_pid)
        .expect("the child is in the scan");
    let tuple = view.tuple.as_ref().expect("our own child is identified");
    assert_eq!(tuple.pid, view.pid);
    assert_eq!(
        Some(tuple.start_time.clone()),
        facts::identity_of(tuple.pid).map(|t| t.start_time)
    );
    // SAFETY: geteuid has no preconditions.
    let euid = unsafe { libc::geteuid() };
    assert_eq!(view.effective_uid, Some(euid));

    let expected_exe = std::env::current_exe()
        .expect("current exe")
        .canonicalize()
        .expect("canonical exe");
    let actual_exe = view
        .exe
        .as_ref()
        .expect("exe read")
        .canonicalize()
        .expect("canonical child exe");
    assert_eq!(actual_exe, expected_exe);

    let expected_cwd = child_cwd.canonicalize().expect("canonical child cwd");
    assert_eq!(view.cwd.as_deref(), Some(expected_cwd.as_path()));

    let cmdline = view.cmdline.as_ref().expect("cmdline read");
    assert!(!cmdline.is_empty());
    assert_eq!(&cmdline[1..], &CHILD_ARGS);

    assert_eq!(
        view.env_subset.get(MARKER_ENV).map(String::as_str),
        Some(marker_val.as_str())
    );
    assert!(
        !view.env_subset.contains_key(OTHER_ENV),
        "only asked environment names are copied"
    );
    assert!(
        !view.env_subset.contains_key(READY_FILE),
        "unasked environment names are left out"
    );
    assert!(
        view.unreadable.is_empty(),
        "our own child is fully readable: {:?}",
        view.unreadable
    );

    let init = views
        .iter()
        .find(|v| v.pid.0 == 1)
        .expect("pid 1 stays in the list");
    assert_eq!(init.effective_uid, Some(0));
    if euid != 0 {
        assert!(
            !init.unreadable.is_empty(),
            "pid 1 names its failed reads when unprivileged"
        );
        if init.tuple.is_none() {
            assert!(
                init.unreadable.iter().any(|u| u.starts_with("stat: ")),
                "unreadable identity is named: {:?}",
                init.unreadable
            );
        }
        if init.cwd.is_none() {
            assert!(
                init.unreadable.iter().any(|u| u.starts_with("cwd: ")),
                "unreadable cwd is named: {:?}",
                init.unreadable
            );
        }
        if init.cmdline.is_none() {
            assert!(
                init.unreadable.iter().any(|u| u.starts_with("cmdline: ")),
                "unreadable cmdline is named: {:?}",
                init.unreadable
            );
        }
        assert!(
            init.unreadable.iter().any(|u| u.starts_with("environ: ")),
            "unreadable environ is named when env_keys is non-empty: {:?}",
            init.unreadable
        );
        assert!(init.env_subset.is_empty());
    }

    let Scan::Views(with_self) = facts::scan(&ScanFilter {
        env_keys: Vec::new(),
        include_self: true,
    }) else {
        panic!("macOS scan with include_self=true");
    };
    assert!(
        with_self.iter().any(|v| v.pid.0 == std::process::id()),
        "include_self=true lists the scanner"
    );

    let single = facts::view_of(ProcId(child_pid), &filter).expect("live child has view");
    assert_eq!(single.pid.0, child_pid);
    assert_eq!(
        single.env_subset.get(MARKER_ENV).map(String::as_str),
        Some(marker_val.as_str())
    );

    // Reap it before asking the driver, so the process is gone rather than a zombie.
    child.kill_and_wait();
    assert_eq!(
        facts::view_of(ProcId(child_pid), &filter),
        None,
        "view_of an ended process is None"
    );
}

#[test]
fn view_of_a_zombie_is_none() {
    let mut zombie = Command::new("/usr/bin/true").spawn().expect("spawn true");
    let pid = ProcId(zombie.id());
    let deadline = Instant::now() + Duration::from_secs(5);
    while facts::observe(pid) != Observed::Zombie {
        assert!(Instant::now() < deadline, "child never became zombie");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(facts::view_of(pid, &ScanFilter::default()), None);
    assert!(zombie.wait().expect("reap zombie").success());
}
