//! Lock holders and the process scan against real processes. The test
//! binary re-executes itself as the lock-holding child (`child_entry`), so
//! `flock` is taken by a process other than the one scanning.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::fs::{self, File, OpenOptions};
use std::os::fd::AsRawFd;
#[cfg(target_os = "linux")]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use fgos_process::facts::{self, Holders};
#[cfg(target_os = "linux")]
use fgos_process::facts::{Scan, ScanFilter};
use fgos_process::ProcId;

const ROLE: &str = "FGOS_PROCESS_TEST_ROLE";
const LOCK_FILE: &str = "FGOS_PROCESS_TEST_LOCK_FILE";
const READY_FILE: &str = "FGOS_PROCESS_TEST_READY_FILE";

/// Re-executed by the parent with `ROLE=flock-holder` (take `flock`, blocking) or `ROLE=flock-contender` (ask for
/// it without waiting and keep the description open whether or not it was granted): write the ready marker, then
/// sleep until killed. Does nothing in an ordinary test run.
#[test]
fn child_entry() {
    let role = std::env::var(ROLE).unwrap_or_default();
    if role != "flock-holder" && role != "flock-contender" {
        return;
    }
    let flags = if role == "flock-holder" {
        libc::LOCK_EX
    } else {
        libc::LOCK_EX | libc::LOCK_NB
    };
    let lock_path = std::env::var(LOCK_FILE).expect("lock file path");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock_path)
        .expect("open lock file");
    // SAFETY: flock on a descriptor this process owns.
    let taken = unsafe { libc::flock(file.as_raw_fd(), flags) };
    assert!(taken == 0 || role == "flock-contender", "flock in child");
    fs::write(
        std::env::var(READY_FILE).expect("ready file path"),
        b"ready",
    )
    .expect("ready marker");
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-process-{tag}-{}-{}",
        std::process::id(),
        nanos()
    ));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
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

fn spawn_flock_holder(lock_path: &Path, ready_path: &Path) -> Child {
    spawn_child("flock-holder", lock_path, ready_path)
}

fn spawn_child(role: &str, lock_path: &Path, ready_path: &Path) -> Child {
    Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "holders_multiprocess::child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ROLE, role)
        .env(LOCK_FILE, lock_path)
        .env(READY_FILE, ready_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn child")
}

fn holder_pids(holders: &Holders) -> Vec<u32> {
    match holders {
        Holders::List(holders) => holders.iter().map(|t| t.pid.0).collect(),
        Holders::Unlistable => panic!("this platform must list holders"),
    }
}

#[test]
fn a_child_holding_flock_is_listed_and_disappears_when_it_dies() {
    let dir = temp_dir("holders");
    let lock_path = dir.join("resource.lock");
    let ready_path = dir.join("ready");
    File::create(&lock_path).expect("create lock file");
    let (dev, ino) = facts::file_key(&File::open(&lock_path).unwrap()).expect("file key");

    let mut child = spawn_flock_holder(&lock_path, &ready_path);
    wait_for(&ready_path, &mut child);

    let listed = facts::lock_holders(dev, ino);
    let pids = holder_pids(&listed);
    assert_eq!(
        pids,
        vec![child.id()],
        "exactly the child holds the lock: {listed:?}"
    );
    if let Holders::List(holders) = &listed {
        let tuple = &holders[0];
        assert_eq!(
            Some(tuple.start_time.clone()),
            facts::identity_of(ProcId(child.id())).map(|t| t.start_time)
        );
        assert_eq!(tuple.host, facts::host());
    }

    child.kill().expect("kill child");
    child.wait().expect("reap child");
    assert_eq!(
        holder_pids(&facts::lock_holders(dev, ino)),
        Vec::<u32>::new(),
        "a dead holder is gone from the list"
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_flock_holder_is_listed_by_pid_and_a_refused_contender_is_not() {
    let dir = temp_dir("holders-contender");
    let lock_path = dir.join("resource.lock");
    File::create(&lock_path).expect("create lock file");
    let (dev, ino) = facts::file_key(&File::open(&lock_path).unwrap()).expect("file key");

    let mut holder = spawn_flock_holder(&lock_path, &dir.join("ready-holder"));
    wait_for(&dir.join("ready-holder"), &mut holder);
    // The contender is refused (LOCK_NB) and stays alive with its descriptor open.
    let mut contender = spawn_child("flock-contender", &lock_path, &dir.join("ready-contender"));
    wait_for(&dir.join("ready-contender"), &mut contender);

    let pids = holder_pids(&facts::lock_holders(dev, ino));
    assert!(
        pids.contains(&holder.id()),
        "the holder is listed: {pids:?}"
    );
    assert!(
        !pids.contains(&contender.id()),
        "a refused contender holds nothing: {pids:?}"
    );

    holder.kill().expect("kill holder");
    holder.wait().expect("reap holder");
    assert!(
        !holder_pids(&facts::lock_holders(dev, ino)).contains(&contender.id()),
        "the contender still holds nothing once the holder is gone"
    );
    contender.kill().ok();
    contender.wait().ok();
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn asking_about_many_files_at_once_names_each_files_own_holder() {
    let dir = temp_dir("holders-many");
    let (held, free) = (dir.join("held.lock"), dir.join("free.lock"));
    let key = |path: &std::path::Path| {
        File::create(path).expect("create lock file");
        facts::file_key(&File::open(path).unwrap()).expect("file key")
    };
    let keys = [key(&free), key(&held)];
    let mut child = spawn_flock_holder(&held, &dir.join("ready"));
    wait_for(&dir.join("ready"), &mut child);

    let listed: Vec<Vec<u32>> = facts::lock_holders_many(&keys)
        .iter()
        .map(holder_pids)
        .collect();
    assert_eq!(listed, vec![Vec::new(), vec![child.id()]]);

    child.kill().expect("kill child");
    child.wait().expect("reap child");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn this_process_is_listed_while_it_holds_flock_and_not_after_close() {
    let dir = temp_dir("holders-self");
    let lock_path = dir.join("resource.lock");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&lock_path)
        .unwrap();
    let (dev, ino) = facts::file_key(&file).unwrap();
    // SAFETY: flock on a descriptor this process owns.
    assert_eq!(unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) }, 0);
    // Membership, not equality: a child another test thread forks at this
    // moment shares this description until it execs, and is listed too.
    let me = std::process::id();
    assert!(holder_pids(&facts::lock_holders(dev, ino)).contains(&me));
    drop(file);
    assert!(
        !holder_pids(&facts::lock_holders(dev, ino)).contains(&me),
        "a closed description holds nothing"
    );
    fs::remove_dir_all(&dir).ok();
}

#[cfg(target_os = "linux")]
#[test]
fn scan_sees_a_child_by_its_environment_and_names_what_it_cannot_read() {
    let dir = temp_dir("scan");
    let state_root = dir.join("state-root");
    let mut child = Command::new("sleep")
        .arg("300")
        .env("FGOS_STATE_ROOT", &state_root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .expect("spawn sleep");

    let filter = ScanFilter {
        env_keys: vec!["FGOS_STATE_ROOT".to_string()],
        include_self: false,
    };
    let Scan::Views(views) = facts::scan(&filter) else {
        panic!("Linux must scan");
    };
    let view = views
        .iter()
        .find(|v| v.pid.0 == child.id())
        .expect("the child is in the scan");
    assert_eq!(
        view.tuple.as_ref().map(|t| t.pid),
        Some(view.pid),
        "our own child is identified"
    );
    assert_eq!(
        view.tuple
            .as_ref()
            .and_then(|t| facts::identity_of(t.pid))
            .map(|t| t.start_time),
        view.tuple.as_ref().map(|t| t.start_time.clone())
    );
    assert_eq!(
        view.env_subset.get("FGOS_STATE_ROOT"),
        Some(&state_root.to_string_lossy().into_owned())
    );
    assert_eq!(
        view.cmdline
            .as_ref()
            .and_then(|c| c.first())
            .map(String::as_str),
        Some("sleep")
    );
    assert_eq!(
        view.cwd.as_deref(),
        Some(std::env::current_dir().unwrap().as_path())
    );
    assert!(
        view.unreadable.is_empty(),
        "our own child is fully readable: {:?}",
        view.unreadable
    );
    assert!(
        views.iter().all(|v| v.pid.0 != std::process::id()),
        "include_self=false leaves the scanner out"
    );

    // SAFETY: geteuid reads the effective uid.
    let euid = unsafe { libc::geteuid() };
    let init_uid = fs::metadata("/proc/1").map(|m| m.uid()).ok();
    if euid != 0 && init_uid.is_some_and(|uid| uid != euid) {
        // Another user's process stays in the list, with the reads that
        // failed named, never dropped. (Inside a sandbox whose init is our
        // own user there is nothing unreadable about it; when /proc hides
        // pid 1 entirely, `init_uid` is None and the scan cannot see it.)
        let init = views
            .iter()
            .find(|v| v.pid.0 == 1)
            .expect("pid 1 is listed even though it belongs to another user");
        if init.tuple.is_some() {
            assert!(
                init.unreadable.iter().any(|u| u.starts_with("environ:")),
                "pid 1's environ is unreadable to a non-root scanner: {:?}",
                init.unreadable
            );
        } else {
            assert!(
                init.unreadable.iter().any(|u| u.starts_with("stat:")),
                "an unidentified process names the read that failed: {:?}",
                init.unreadable
            );
        }
        assert!(init.env_subset.is_empty());
    }

    child.kill().ok();
    child.wait().ok();
    fs::remove_dir_all(&dir).ok();
}
