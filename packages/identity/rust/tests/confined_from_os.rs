//! Confinement is read from the operating system: a real bwrap worker that has no `FGOS_CONFINED` marker is
//! still confined, and an unconfined process is not. This is the one owning proof of `confined_by_os`.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::{Command, Stdio};

const PROBE_ENV: &str = "FGOS_IDENTITY_CONFINED_PROBE";
const REPORT_PREFIX: &str = "confined-by-os=";

/// Runs inside the worker (and, with the variable unset, does nothing): prints what the identity function says.
#[test]
fn worker_probe() {
    if std::env::var_os(PROBE_ENV).is_none() {
        return;
    }
    println!("{REPORT_PREFIX}{:?}", fgos_identity::confined_by_os());
}

fn report_of(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix(REPORT_PREFIX))
        .unwrap_or_else(|| {
            panic!(
                "probe printed no report: stdout={} stderr={}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        })
        .to_string()
}

/// This test binary run as the probe; `wrapper` is a program and its arguments that start it, or empty to run it bare.
fn probe_command(wrapper: &[&str]) -> Command {
    let me = std::env::current_exe().expect("test binary path");
    let mut argv: Vec<std::ffi::OsString> = wrapper.iter().map(Into::into).collect();
    argv.push(me.into_os_string());
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .args(["--exact", "worker_probe", "--nocapture", "--test-threads=1"])
        .env(PROBE_ENV, "1")
        .env_remove("FGOS_CONFINED")
        .stdin(Stdio::null());
    command
}

/// The bwrap that can make a user plus pid namespace here, or `None` after naming why the proof is skipped.
fn usable_bwrap() -> Option<PathBuf> {
    let bwrap = PathBuf::from("/usr/bin/bwrap");
    if !bwrap.is_file() {
        eprintln!("skip: confined-from-os: /usr/bin/bwrap not found");
        return None;
    }
    let probe = Command::new(&bwrap)
        .args([
            "--unshare-user",
            "--unshare-pid",
            "--as-pid-1",
            "--dev-bind",
            "/",
            "/",
            "--proc",
            "/proc",
            "--",
            "/bin/true",
        ])
        .stdin(Stdio::null())
        .output()
        .expect("run bwrap");
    if probe.status.success() {
        return Some(bwrap);
    }
    let uid_map = std::fs::read_to_string("/proc/self/uid_map").unwrap_or_default();
    let identity_map = uid_map.split_whitespace().collect::<Vec<_>>() == ["0", "0", "4294967295"];
    if identity_map {
        panic!(
            "bwrap-pidns probe failed: {}",
            String::from_utf8_lossy(&probe.stderr)
        );
    }
    eprintln!(
        "skip: confined-from-os: bwrap cannot make a pid namespace inside a nested user namespace"
    );
    None
}

#[test]
fn a_bwrap_worker_without_the_marker_is_confined_and_an_unconfined_process_is_not() {
    if !fgos_process::facts::pid_ns().is_initial {
        eprintln!(
            "skip: confined-from-os: this test already runs in a non-initial pid namespace, so it has no unconfined witness"
        );
        return;
    }
    let Some(bwrap) = usable_bwrap() else {
        return;
    };
    let bwrap = bwrap.to_string_lossy().into_owned();

    let outside = probe_command(&[])
        .output()
        .expect("run the probe unconfined");
    assert!(outside.status.success(), "unconfined probe failed");
    assert_eq!(
        report_of(&outside),
        "Some(false)",
        "a process on the machine's own process table is not confined"
    );

    let inside = probe_command(&[
        &bwrap,
        "--unshare-user",
        "--unshare-pid",
        "--as-pid-1",
        "--dev-bind",
        "/",
        "/",
        "--proc",
        "/proc",
        "--",
    ])
    .output()
    .expect("run the probe in bwrap");
    assert!(inside.status.success(), "bwrap worker probe failed");
    assert_eq!(
        report_of(&inside),
        "Some(true)",
        "a bwrap worker that carries no FGOS_CONFINED marker is still confined"
    );
}
