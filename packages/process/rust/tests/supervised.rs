//! Supervised children against real processes: waiting for any of several, outliving a dropped handle, the
//! handles they get, and the facts read about them. The test binary re-executes itself as the child (the test
//! named `child_entry`, selected by `SUPERVISED_ROLE`).

use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fgos_process::facts;
use fgos_process::supervised::{spawn_supervised, wait_any, SupervisedChild, SupervisedSpawn};
use fgos_process::ProcId;

const ROLE: &str = "SUPERVISED_ROLE";
const GO: &str = "SUPERVISED_GO";
const DONE: &str = "SUPERVISED_DONE";

/// The child's side. `wait`: leave once the go file is there, then say what reached it. `home`: print the
/// account home.
#[test]
fn child_entry() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    if role == "home" {
        println!("home={}", facts::account_home().unwrap().display());
        return;
    }
    let go = PathBuf::from(std::env::var_os(GO).unwrap());
    let start = Instant::now();
    while !go.exists() && start.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(5));
    }
    println!(
        "callers_variable={}",
        std::env::var_os("CARGO_MANIFEST_DIR").is_some()
    );
    fs::write(std::env::var_os(DONE).unwrap(), "done").unwrap();
    std::process::exit(7);
}

fn child_args() -> Vec<OsString> {
    vec![
        std::env::current_exe().unwrap().into_os_string(),
        "--exact".into(),
        "supervised::child_entry".into(),
        "--nocapture".into(),
        "--test-threads=1".into(),
    ]
}

/// A child that waits for `<dir>/go-<name>` and writes `<dir>/done-<name>`.
fn waiting_child(dir: &Path, name: &str, output: Option<&File>) -> SupervisedChild {
    let mut vars: Vec<(OsString, OsString)> = vec![
        (ROLE.into(), "wait".into()),
        (GO.into(), dir.join(format!("go-{name}")).into()),
        (DONE.into(), dir.join(format!("done-{name}")).into()),
    ];
    // Windows cannot start every program without it.
    if let Some(root) = std::env::var_os("SystemRoot") {
        vars.push(("SystemRoot".into(), root));
    }
    spawn_supervised(&SupervisedSpawn {
        argv: child_args(),
        cwd: dir.to_path_buf(),
        env: vars,
        output,
        input: false,
    })
    .expect("spawn")
}

fn end(child: &mut SupervisedChild) {
    child.kill().unwrap();
    while child.try_wait().unwrap().is_none() {
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-supervised-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn the_exit_of_any_of_four_children_ends_the_wait_at_once() {
    let dir = temp_dir("any");
    let log = File::create(dir.join("log")).unwrap();
    let mut children: Vec<SupervisedChild> = ["a", "b", "c", "d"]
        .iter()
        .map(|name| waiting_child(&dir, name, (*name == "c").then_some(&log)))
        .collect();

    let mut all: Vec<&mut SupervisedChild> = children.iter_mut().collect();
    let start = Instant::now();
    assert!(!wait_any(&mut all, Duration::from_millis(200)).unwrap());
    assert!(start.elapsed() >= Duration::from_millis(200));

    let go = dir.join("go-c");
    let start = Instant::now();
    let exited = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(100));
            fs::write(&go, "").unwrap();
        });
        wait_any(&mut all, Duration::from_secs(30)).unwrap()
    });
    assert!(exited);
    assert!(
        start.elapsed() < Duration::from_millis(1100),
        "seen {:?} after the wait began, the exit asked for after 100 ms",
        start.elapsed()
    );
    assert_eq!(all[2].try_wait().unwrap().and_then(|s| s.code()), Some(7));
    for index in [0, 1, 3] {
        assert!(all[index].try_wait().unwrap().is_none());
    }
    assert!(
        wait_any(&mut all, Duration::ZERO).unwrap(),
        "a child that exited earlier counts"
    );
    let text = fs::read_to_string(dir.join("log")).unwrap();
    assert!(
        text.contains("callers_variable=false"),
        "the output reaches the sink and the environment is the request's own: {text}"
    );

    for child in &mut children {
        end(child);
        child
            .kill()
            .expect("killing an exited child is not an error");
    }
    fs::remove_dir_all(dir).ok();
}

#[test]
fn an_empty_list_is_a_plain_sleep() {
    let start = Instant::now();
    assert!(!wait_any(&mut [], Duration::from_millis(100)).unwrap());
    assert!(start.elapsed() >= Duration::from_millis(100));
}

#[test]
fn a_child_outlives_its_dropped_handle() {
    let dir = temp_dir("drop");
    drop(waiting_child(&dir, "a", None));
    fs::write(dir.join("go-a"), "").unwrap();
    let start = Instant::now();
    while !dir.join("done-a").exists() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "the child is gone"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    fs::remove_dir_all(dir).ok();
}

#[test]
fn private_memory_and_cpu_time_answer_for_a_live_child() {
    let dir = temp_dir("facts");
    let mut child = waiting_child(&dir, "a", None);
    let pid = ProcId(child.id());
    assert!(facts::private_bytes(pid).is_some_and(|bytes| bytes > 0));
    assert!(facts::cpu_seconds(pid).is_some_and(|seconds| (0.0..60.0).contains(&seconds)));
    let nobody = ProcId(u32::MAX);
    assert_eq!(facts::private_bytes(nobody), None);
    assert_eq!(facts::cpu_seconds(nobody), None);
    end(&mut child);
    fs::remove_dir_all(dir).ok();
}

#[test]
fn the_account_home_does_not_follow_the_environment() {
    let home = facts::account_home().expect("this account has a home");
    let args = child_args();
    let output = std::process::Command::new(&args[0])
        .args(&args[1..])
        .env(ROLE, "home")
        .env("HOME", "/nonexistent/changed")
        .env("USERPROFILE", "C:\\nonexistent\\changed")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains(&format!("home={}\n", home.display())),
        "{text}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_supervised_child_gets_no_handle_beyond_its_three_streams() {
    use std::os::fd::AsRawFd;
    let dir = temp_dir("fds");
    let leaky = File::create(dir.join("leaky")).unwrap();
    // SAFETY: clears close-on-exec on a descriptor this test owns.
    assert_eq!(
        unsafe { libc::fcntl(leaky.as_raw_fd(), libc::F_SETFD, 0) },
        0
    );
    let mut child = spawn_supervised(&SupervisedSpawn {
        argv: vec!["/bin/sleep".into(), "300".into()],
        cwd: dir.clone(),
        env: Vec::new(),
        output: Some(&leaky),
        input: false,
    })
    .expect("spawn");
    std::thread::sleep(Duration::from_millis(50));
    let fds: Vec<u32> = fs::read_dir(format!("/proc/{}/fd", child.id()))
        .unwrap()
        .map(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .parse()
                .unwrap()
        })
        .collect();
    assert!(fds.iter().all(|fd| *fd < 3), "{fds:?}");
    end(&mut child);
    fs::remove_dir_all(dir).ok();
}
