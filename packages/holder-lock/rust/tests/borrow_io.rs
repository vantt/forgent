//! Real-process acceptance of the synchronous bounded-I/O borrow family.

use crate::common::*;
use fgos_holder_lock::*;
use std::fs;
#[cfg(unix)]
use std::process::Command;
use std::time::{Duration, Instant};

fn held(res: &Resource) -> Handle {
    match acquire(res, Mode::Ex, Wait::Try, 2000) {
        Acquire::Acquired(h) => h,
        other => panic!("{other:?}"),
    }
}
fn bounds(input: Vec<u8>) -> BorrowIo {
    BorrowIo {
        stdin: input,
        stdout_limit: 1024 * 1024,
        stderr_limit: 1024,
        deadline: Instant::now() + Duration::from_secs(10),
    }
}
fn shell(script: &str, dir: &std::path::Path) -> BorrowSpec {
    BorrowSpec {
        argv: vec!["sh".into(), "-c".into(), script.into()],
        cwd: Some(dir.into()),
        ..Default::default()
    }
}
/// A killed process releases its descriptors (which is what the borrow proves) just before it turns zombie, so wait
/// for that, far short of the 30 s a `sleep` nobody killed would last.
#[cfg(unix)]
fn gone(pid: u32) {
    use fgos_process::facts::{observe, Observed};
    let until = Instant::now() + Duration::from_secs(10);
    while !matches!(
        observe(fgos_process::ProcId(pid)),
        Observed::Absent | Observed::Zombie
    ) {
        assert!(Instant::now() < until, "pid {pid} remains live");
        std::thread::sleep(Duration::from_millis(2));
    }
}
#[cfg(unix)]
fn pids_gone(dir: &std::path::Path) {
    for pid in fs::read_to_string(dir.join("pids"))
        .unwrap()
        .split_whitespace()
    {
        gone(pid.parse().unwrap());
    }
}

#[test]
fn child_entry() {
    #[cfg(target_os = "linux")]
    if scm_role() {
        return;
    }
    #[cfg(target_os = "linux")]
    if release_race_role() {
        return;
    }
    crate::common::child_entry()
}

// Real children here are `sh` scripts and, on Windows, the borrow needs the `fgos` binary as
// its helper (see `apps/fgos/tests/windows_borrow.rs`), which this test binary cannot be.
#[cfg(unix)]
#[test]
fn contender_blocks_during_borrow_and_acquires_after_return_and_release() {
    let _serial = serial();
    let dir = temp_dir("io-exclusion");
    let res = resource(&dir, "io");
    let handle = held(&res);
    let ready = dir.join("contender-ready");
    let mut contender = spawn_role("borrow_io::child_entry", "holder", &res.path, &ready, "");
    let start = dir.join("started");
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            run_borrowed_io(
                &handle,
                &shell(
                    "echo started > started; while [ ! -f finish ]; do sleep 0.01; done",
                    &dir,
                ),
                &bounds(vec![]),
                &fgos_holder_lock::HelperExe::current().unwrap(),
            )
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !start.exists() {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(!ready.exists());
        assert!(matches!(
            acquire(&res, Mode::Ex, Wait::Try, 2000),
            Acquire::Held { .. }
        ));
        fs::write(dir.join("finish"), b"").unwrap();
        assert_eq!(worker.join().unwrap().unwrap().outcome.exit, Some(0));
    });
    // The synchronous call lends the handle; ownership stays with the caller.
    assert!(!ready.exists());
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    assert_eq!(wait_ready(&ready, &mut contender), "held");
    kill_and_reap(&mut contender);
    fs::remove_dir_all(dir).unwrap();
}

// Real children here are `sh` scripts and, on Windows, the borrow needs the `fgos` binary as
// its helper (see `apps/fgos/tests/windows_borrow.rs`), which this test binary cannot be.
#[cfg(unix)]
#[test]
fn binary_git_hash_object_round_trip_with_hooks_off() {
    let _serial = serial();
    let dir = temp_dir("io-git");
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(&dir)
        .status()
        .unwrap()
        .success());
    let hooks = dir.join("empty-hooks");
    fs::create_dir(&hooks).unwrap();
    let handle = held(&resource(&dir, "io"));
    let input: Vec<u8> = (0..=255).cycle().take(256 * 2048).collect();
    let spec = BorrowSpec {
        argv: vec![
            "git".into(),
            "-c".into(),
            format!("core.hooksPath={}", hooks.display()),
            "hash-object".into(),
            "--stdin".into(),
            "-w".into(),
        ],
        cwd: Some(dir.clone()),
        ..Default::default()
    };
    let out = run_borrowed_io(
        &handle,
        &spec,
        &bounds(input.clone()),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert_eq!(out.outcome.exit, Some(0));
    assert!(out.stderr.is_empty());
    let oid = std::str::from_utf8(&out.stdout).unwrap().trim();
    let read = Command::new("git")
        .args(["cat-file", "blob", oid])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(read.status.success());
    assert_eq!(read.stdout, input);
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

// Real children here are `sh` scripts and, on Windows, the borrow needs the `fgos` binary as
// its helper (see `apps/fgos/tests/windows_borrow.rs`), which this test binary cannot be.
#[cfg(unix)]
#[test]
fn full_duplex_binary_capture_does_not_deadlock() {
    let _serial = serial();
    let dir = temp_dir("io-duplex");
    let handle = held(&resource(&dir, "io"));
    let input: Vec<u8> = (0..=255).cycle().take(512 * 1024).collect();
    let out = run_borrowed_io(
        &handle,
        &shell("cat; printf diagnostic >&2", &dir),
        &bounds(input.clone()),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert_eq!(out.stdout, input);
    assert_eq!(out.stderr, b"diagnostic");
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

// Real children here are `sh` scripts and, on Windows, the borrow needs the `fgos` binary as
// its helper (see `apps/fgos/tests/windows_borrow.rs`), which this test binary cannot be.
#[cfg(unix)]
#[test]
fn overflow_kills_root_and_borrowing_leftovers_before_refusal() {
    let _serial = serial();
    for stream in ["stdout", "stderr"] {
        let dir = temp_dir("io-overflow");
        let handle = held(&resource(&dir, "io"));
        let redirect = if stream == "stderr" { " >&2" } else { "" };
        let script =
            format!("sleep 30 & echo $$ $! > pids; while :; do printf 0123456789{redirect}; done");
        let mut io = bounds(vec![]);
        io.stdout_limit = 32;
        io.stderr_limit = 32;
        let error = run_borrowed_io(
            &handle,
            &shell(&script, &dir),
            &io,
            &fgos_holder_lock::HelperExe::current().unwrap(),
        )
        .unwrap_err();
        assert!(
            matches!(error, BorrowError::OutputLimit(s) if s == stream),
            "{error}"
        );
        assert_eq!(error.to_string(), format!("borrow-output-limit: {stream}"));
        pids_gone(&dir);
        assert!(matches!(
            release(handle),
            fgos_holder_lock::Release::Released { .. }
        ));
        assert!(matches!(
            release(held(&resource(&dir, "io"))),
            fgos_holder_lock::Release::Released { .. }
        ));
        fs::remove_dir_all(dir).unwrap();
    }
}

// Real children here are `sh` scripts and, on Windows, the borrow needs the `fgos` binary as
// its helper (see `apps/fgos/tests/windows_borrow.rs`), which this test binary cannot be.
#[cfg(unix)]
#[test]
fn deadline_kills_and_drains_even_when_child_never_reads_stdin() {
    let _serial = serial();
    let dir = temp_dir("io-deadline");
    let res = resource(&dir, "io");
    let handle = held(&res);
    let mut io = bounds(vec![42; 1024 * 1024]);
    io.deadline = Instant::now() + Duration::from_millis(200);
    let error = run_borrowed_io(
        &handle,
        &shell(
            "echo early; echo late >&2; sleep 30 & echo $$ $! > pids; wait",
            &dir,
        ),
        &io,
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "borrow-deadline: terminated");
    // What the child wrote before the deadline stays with the error.
    let BorrowError::Deadline { stdout, stderr, .. } = &error else {
        panic!("{error}")
    };
    assert_eq!(
        (stdout.as_slice(), stderr.as_slice()),
        (&b"early\n"[..], &b"late\n"[..])
    );
    pids_gone(&dir);
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    assert!(matches!(
        release(held(&res)),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

// Real children here are `sh` scripts and, on Windows, the borrow needs the `fgos` binary as
// its helper (see `apps/fgos/tests/windows_borrow.rs`), which this test binary cannot be.
#[cfg(unix)]
#[test]
fn successful_root_exit_drains_leftovers_and_captures_tail() {
    let _serial = serial();
    let dir = temp_dir("io-tail");
    let handle = held(&resource(&dir, "io"));
    let out = run_borrowed_io(
        &handle,
        &shell(
            "sleep 30 & echo $$ $! > pids; printf tail; printf error >&2",
            &dir,
        ),
        &bounds(vec![]),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert_eq!(out.outcome.exit, Some(0));
    assert!(out.outcome.leftovers_killed > 0);
    assert_eq!(out.stdout, b"tail");
    assert_eq!(out.stderr, b"error");
    pids_gone(&dir);
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

// Why no existing test proves it: every other borrow here pipes or inherits stdio; only this one
// routes a borrowed child's stdout and stderr into files, the form the `lock-hold` helper uses.
#[cfg(unix)]
#[test]
fn borrowed_child_writes_its_stdout_and_stderr_into_the_named_files_on_unix() {
    let _serial = serial();
    let dir = temp_dir("borrow-files");
    let handle = held(&resource(&dir, "files"));
    let (out, err) = (dir.join("out.txt"), dir.join("err.txt"));
    fs::write(&out, "before\n").unwrap();
    let mut spec = shell("echo to-out; echo to-err >&2; cat > stdin-seen", &dir);
    spec.stdio = BorrowStdio::Files {
        out: out.clone(),
        err: err.clone(),
    };
    let outcome = run_borrowed(&handle, &spec, &HelperExe::current().unwrap()).unwrap();
    assert_eq!(outcome.exit, Some(0));
    assert_eq!(fs::read_to_string(&out).unwrap(), "before\nto-out\n");
    assert_eq!(fs::read_to_string(&err).unwrap(), "to-err\n");
    assert_eq!(fs::read_to_string(dir.join("stdin-seen")).unwrap(), "");
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replaced_lock_inode_refuses_old_handle_before_any_child() {
    let _serial = serial();
    let dir = temp_dir("io-replaced");
    let res = resource(&dir, "event-seal");
    let old = held(&res);
    validate(&old).unwrap();
    fs::rename(&res.path, dir.join("original.lock")).unwrap();
    let successor = held(&res);
    validate(&successor).unwrap();
    assert_eq!(
        validate(&old).unwrap_err().to_string(),
        "lock-resource-replaced"
    );
    let spec = shell("touch spawned", &dir);
    assert_eq!(
        run_borrowed_io(
            &old,
            &spec,
            &bounds(vec![]),
            &fgos_holder_lock::HelperExe::current().unwrap()
        )
        .unwrap_err()
        .to_string(),
        "lock-resource-replaced"
    );
    let helper = HelperExe::current().unwrap();
    assert_eq!(
        run_borrowed(&old, &spec, &helper).unwrap_err().to_string(),
        "lock-resource-replaced"
    );
    assert!(!dir.join("spawned").exists());
    assert!(matches!(
        acquire(&res, Mode::Ex, Wait::Try, 2000),
        Acquire::Held { .. }
    ));
    assert!(matches!(
        release(old),
        fgos_holder_lock::Release::Released { .. }
    ));
    validate(&successor).unwrap();
    assert!(matches!(
        release(successor),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

/// Deterministically exposes the real fork-to-exec inheritance window.
#[cfg(target_os = "linux")]
#[test]
fn unrelated_pre_exec_child_survives_borrowed_git() {
    use std::os::unix::process::CommandExt;
    let _serial = serial();
    let dir = temp_dir("pre-exec");
    let handle = held(&resource(&dir, "io"));
    let marker = std::ffi::CString::new(dir.join("ready").to_str().unwrap()).unwrap();
    std::thread::scope(|scope| {
        let unrelated = scope.spawn(|| {
            let mut cmd = Command::new("/usr/bin/true");
            // SAFETY: only async-signal-safe syscalls between fork and exec.
            unsafe {
                cmd.pre_exec(move || {
                    let fd = libc::open(marker.as_ptr(), libc::O_WRONLY | libc::O_CREAT, 0o600);
                    if fd < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    libc::close(fd);
                    libc::usleep(500_000);
                    Ok(())
                });
            }
            cmd.status().unwrap()
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !dir.join("ready").exists() {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        let spec = BorrowSpec {
            argv: vec!["git".into(), "--version".into()],
            ..Default::default()
        };
        let out = run_borrowed_io(
            &handle,
            &spec,
            &bounds(vec![]),
            &fgos_holder_lock::HelperExe::current().unwrap(),
        )
        .unwrap();
        assert_eq!(out.outcome.exit, Some(0));
        assert_eq!(out.outcome.leftovers_killed, 0);
        assert!(unrelated.join().unwrap().success());
    });
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn admission_refuses_escapee_and_borrow_cleanup_kills_it() {
    use std::os::unix::process::CommandExt;
    let _serial = serial();
    let dir = temp_dir("foreign");
    let res = resource(&dir, "io");
    let handle = held(&res);
    let marker = std::ffi::CString::new(dir.join("foreign").to_str().unwrap()).unwrap();
    let lock_fd: i32 = fs::read_dir("/proc/self/fd")
        .unwrap()
        .flatten()
        .find_map(|entry| {
            (fs::read_link(entry.path()).ok()? == res.path)
                .then(|| entry.file_name().to_str().unwrap().parse().unwrap())
        })
        .unwrap();
    let mut cmd = Command::new("/usr/bin/true");
    // Fork an unrelated grandchild before exec, keeping its inherited copy.
    // SAFETY: the child uses only async-signal-safe syscalls, never Rust locks.
    unsafe {
        cmd.pre_exec(move || {
            let pid = libc::fork();
            if pid < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if pid == 0 {
                libc::setsid();
                // Close Command's exec-error pipe too; retain only the lock
                // copy so the parent's spawn can finish independently.
                for fd in 3..65536 {
                    if fd != lock_fd {
                        libc::close(fd);
                    }
                }
                loop {
                    libc::pause();
                }
            }
            let fd = libc::open(marker.as_ptr(), libc::O_WRONLY | libc::O_CREAT, 0o600);
            if fd < 0 {
                libc::kill(pid, libc::SIGKILL);
                return Err(std::io::Error::last_os_error());
            }
            libc::write(
                fd,
                (&pid as *const libc::pid_t).cast(),
                std::mem::size_of_val(&pid),
            );
            libc::close(fd);
            Ok(())
        });
    }
    assert!(cmd.status().unwrap().success());
    let bytes = fs::read(dir.join("foreign")).unwrap();
    let pid = i32::from_ne_bytes(bytes.try_into().unwrap()) as u32;
    struct ForeignGuard(u32);
    impl Drop for ForeignGuard {
        fn drop(&mut self) {
            // SAFETY: test owns this deliberately created process.
            unsafe {
                libc::kill(self.0 as i32, libc::SIGKILL);
            }
        }
    }
    let foreign = ForeignGuard(pid);
    assert!(
        matches!(validate_quiescent(&handle), Err(BorrowError::ForeignHolder { pids }) if pids.contains(&pid))
    );
    let outcome = run_borrowed_io(
        &handle,
        &shell("true", &dir),
        &bounds(vec![]),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert!(outcome.outcome.leftovers_killed > 0);
    assert!(matches!(
        acquire(&res, Mode::Ex, Wait::Try, 2000),
        Acquire::Held { .. }
    ));
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    drop(foreign);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !matches!(
        fgos_process::facts::observe(fgos_process::ProcId(pid)),
        fgos_process::facts::Observed::Absent | fgos_process::facts::Observed::Zombie
    ) {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(matches!(
        release(held(&res)),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn borrowed_grandchild_keeps_fd_and_is_drained() {
    let _serial = serial();
    let dir = temp_dir("grandchild");
    let handle = held(&resource(&dir, "io"));
    let out = run_borrowed_io(
        &handle,
        &shell("sh -c 'sleep 30 & echo $! > grandchild'", &dir),
        &bounds(vec![]),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert_eq!(out.outcome.exit, Some(0));
    assert!(out.outcome.leftovers_killed > 0);
    gone(
        fs::read_to_string(dir.join("grandchild"))
            .unwrap()
            .trim()
            .parse()
            .unwrap(),
    );
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

/// Drains read only processes started since the last proven drain. An
/// escapee of a later borrow (new session and group, reparented away from
/// the borrowed child, still holding the description) starts after that
/// point, so it is still found and killed.
#[cfg(target_os = "linux")]
#[test]
fn setsid_escapee_after_an_earlier_proven_drain_is_still_killed() {
    let _serial = serial();
    let dir = temp_dir("escapee-after-drain");
    let res = resource(&dir, "io");
    let handle = held(&res);
    // A proven drain moves the read floor forward.
    assert_eq!(
        run_borrowed_io(
            &handle,
            &shell("true", &dir),
            &bounds(vec![]),
            &fgos_holder_lock::HelperExe::current().unwrap()
        )
        .unwrap()
        .outcome
        .exit,
        Some(0)
    );
    std::thread::sleep(Duration::from_millis(30));
    let out = run_borrowed_io(
        &handle,
        &shell("setsid sh -c 'echo $$ > escapee; exec sleep 30' & while [ ! -s escapee ]; do sleep 0.01; done", &dir),
        &bounds(vec![]), &fgos_holder_lock::HelperExe::current().unwrap(),
)
    .unwrap();
    assert_eq!(out.outcome.exit, Some(0));
    assert!(out.outcome.leftovers_killed > 0);
    gone(
        fs::read_to_string(dir.join("escapee"))
            .unwrap()
            .trim()
            .parse()
            .unwrap(),
    );
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    assert!(matches!(
        acquire(&res, Mode::Ex, Wait::Try, 2000),
        Acquire::Acquired(_)
    ));
    fs::remove_dir_all(dir).unwrap();
}

/// A check that could not prove the description held by this process alone
/// leaves the read floor where it was: the same leaked holder is found again
/// by a later check, however much later it runs.
#[cfg(target_os = "linux")]
#[test]
fn refused_admission_keeps_finding_the_same_leaked_holder() {
    use std::os::unix::process::CommandExt;
    let _serial = serial();
    let dir = temp_dir("leak-floor");
    let res = resource(&dir, "io");
    let handle = held(&res);
    // Prove the description alone once, so the floor is past acquire.
    validate_quiescent(&handle).unwrap();
    std::thread::sleep(Duration::from_millis(30));
    let marker = std::ffi::CString::new(dir.join("leaked").to_str().unwrap()).unwrap();
    let lock_fd: i32 = fs::read_dir("/proc/self/fd")
        .unwrap()
        .flatten()
        .find_map(|entry| {
            (fs::read_link(entry.path()).ok()? == res.path)
                .then(|| entry.file_name().to_str().unwrap().parse().unwrap())
        })
        .unwrap();
    let mut cmd = Command::new("/usr/bin/true");
    // SAFETY: the child uses only async-signal-safe syscalls, never Rust locks.
    unsafe {
        cmd.pre_exec(move || {
            let pid = libc::fork();
            if pid < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if pid == 0 {
                libc::setsid();
                for fd in 3..65536 {
                    if fd != lock_fd {
                        libc::close(fd);
                    }
                }
                loop {
                    libc::pause();
                }
            }
            let fd = libc::open(marker.as_ptr(), libc::O_WRONLY | libc::O_CREAT, 0o600);
            if fd < 0 {
                libc::kill(pid, libc::SIGKILL);
                return Err(std::io::Error::last_os_error());
            }
            libc::write(
                fd,
                (&pid as *const libc::pid_t).cast(),
                std::mem::size_of_val(&pid),
            );
            libc::close(fd);
            Ok(())
        });
    }
    assert!(cmd.status().unwrap().success());
    let pid = i32::from_ne_bytes(fs::read(dir.join("leaked")).unwrap().try_into().unwrap()) as u32;
    struct Leaked(u32);
    impl Drop for Leaked {
        fn drop(&mut self) {
            // SAFETY: the test owns this deliberately created process.
            unsafe {
                libc::kill(self.0 as i32, libc::SIGKILL);
            }
        }
    }
    let leaked = Leaked(pid);
    for _ in 0..2 {
        assert!(
            matches!(validate_quiescent(&handle), Err(BorrowError::ForeignHolder { pids }) if pids.contains(&pid))
        );
        std::thread::sleep(Duration::from_millis(30));
    }
    drop(leaked);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !matches!(
        fgos_process::facts::observe(fgos_process::ProcId(pid)),
        fgos_process::facts::Observed::Absent | fgos_process::facts::Observed::Zombie
    ) {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(matches!(
        release(handle),
        fgos_holder_lock::Release::Released { .. }
    ));
    fs::remove_dir_all(dir).unwrap();
}

/// The receiver exists before acquire, so neither PID order nor start time
/// can find it. The release table check must trigger the tagged full scan.
#[cfg(target_os = "linux")]
#[test]
fn descriptor_sent_to_a_preexisting_process_is_killed_before_release() {
    recipient_release(false, false, false);
}

#[cfg(target_os = "linux")]
#[test]
fn dropped_handle_kills_preexisting_recipient() {
    recipient_release(true, false, false);
}

#[cfg(target_os = "linux")]
#[test]
fn replaced_resource_still_settles_old_inode() {
    recipient_release(false, true, false);
}

#[cfg(target_os = "linux")]
#[test]
fn nested_pidns_recipient_is_killed_at_release() {
    recipient_release(false, false, true);
}

#[cfg(target_os = "linux")]
#[test]
fn nested_pidns_recipient_is_killed_by_drop() {
    recipient_release(true, false, true);
}

#[cfg(target_os = "linux")]
fn recipient_release(drop_only: bool, replace: bool, nested: bool) {
    recipient_release_in_table(drop_only, replace, nested, false);
}

#[cfg(target_os = "linux")]
#[test]
fn preexisting_recipient_is_killed_even_with_a_multi_page_kernel_lock_table() {
    recipient_release_in_table(false, false, false, true);
}

#[cfg(target_os = "linux")]
fn recipient_release_in_table(drop_only: bool, replace: bool, nested: bool, large: bool) {
    if nested {
        use fgos_process::containment::{select, SelectEnv};
        let driver = select(&SelectEnv::default()).unwrap();
        if driver.name() != "bwrap-pidns" {
            eprintln!(
                "skip: release recipient: no-bwrap-pidns (driver {})",
                driver.name()
            );
            return;
        }
    }
    let _serial = serial();
    let dir = temp_dir("scm-rights");
    let exe = std::env::current_exe().unwrap();
    let mut command = if nested {
        let mut cmd = Command::new("bwrap");
        cmd.args([
            "--ro-bind",
            "/",
            "/",
            "--unshare-pid",
            "--proc",
            "/proc",
            "--bind",
        ])
        .arg(&dir)
        .arg(&dir)
        .arg("--")
        .arg(&exe);
        cmd
    } else {
        Command::new(&exe)
    };
    let mut process = command
        .args(["--exact", "borrow_io::child_entry", "--nocapture"])
        .env("SCM_ROLE", "parent")
        .current_dir(&dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    // The child creates the file before it writes the pid: wait for content.
    while fs::read_to_string(dir.join("ready")).map_or(true, |text| text.is_empty()) {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut pid: u32 = fs::read_to_string(dir.join("ready"))
        .unwrap()
        .parse()
        .unwrap();
    let res = resource(&dir, "io");
    let handle = held(&res);
    let mut fillers = Vec::new();
    if large {
        use std::os::fd::AsRawFd;
        for n in 0..256 {
            let file = fs::File::create(dir.join(format!("filler-{n}"))).unwrap();
            // SAFETY: a live test-owned description, held until after release.
            assert_eq!(
                unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
                0
            );
            fillers.push(file);
        }
    }
    let out = run_borrowed_io(
        &handle,
        &BorrowSpec {
            argv: vec![
                std::env::current_exe().unwrap().to_str().unwrap().into(),
                "--exact".into(),
                "borrow_io::child_entry".into(),
                "--nocapture".into(),
            ],
            env: [("SCM_ROLE".into(), "sender".into())].into(),
            cwd: Some(dir.clone()),
            ..Default::default()
        },
        &bounds(vec![]),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert_eq!(out.outcome.exit, Some(0));
    assert_eq!(out.outcome.leftovers_killed, 0);
    if nested {
        use std::os::unix::fs::MetadataExt;
        let meta = fs::metadata(&res.path).unwrap();
        pid = fgos_process::facts::locked_fds(meta.dev(), meta.ino(), None)
            .unwrap()
            .into_iter()
            .find(|fd| fd.pid.0 != std::process::id())
            .expect("nested recipient's host-visible descriptor")
            .pid
            .0;
    }
    assert!(matches!(
        fgos_process::facts::observe(fgos_process::ProcId(pid)),
        fgos_process::facts::Observed::Live { .. }
    ));
    if replace {
        fs::remove_file(&res.path).unwrap();
        fs::write(&res.path, b"").unwrap();
    }
    if drop_only {
        drop(handle);
    } else {
        assert!(matches!(release(handle), Release::Released { killed } if killed >= 1));
    }
    gone(pid);
    assert!(process.wait().unwrap().success());
    assert!(matches!(
        acquire(&res, Mode::Ex, Wait::Try, 2000),
        Acquire::Acquired(_)
    ));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(target_os = "linux")]
fn scm_role() -> bool {
    use std::io::{Read, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::net::{UnixListener, UnixStream};
    let Ok(role) = std::env::var("SCM_ROLE") else {
        return false;
    };
    if role == "parent" {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "borrow_io::child_entry", "--nocapture"])
            .env("SCM_ROLE", "receiver")
            .spawn()
            .unwrap();
        let status = child.wait().unwrap();
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(status.signal(), Some(libc::SIGKILL));
        return true;
    }
    let mut stream = if role == "receiver" {
        let listener = UnixListener::bind("socket").unwrap();
        fs::write("ready", std::process::id().to_string()).unwrap();
        listener.accept().unwrap().0
    } else {
        UnixStream::connect("socket").unwrap()
    };
    let mut data = *b"x";
    let mut control = [0usize; 8];
    let mut iov = libc::iovec {
        iov_base: data.as_mut_ptr().cast(),
        iov_len: 1,
    };
    // SAFETY: zeroed msghdr, aligned ancillary buffer, live stream and payload.
    unsafe {
        let mut msg: libc::msghdr = std::mem::zeroed();
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        msg.msg_control = control.as_mut_ptr().cast();
        msg.msg_controllen = libc::CMSG_SPACE(std::mem::size_of::<i32>() as u32) as usize;
        if role == "sender" {
            let cmsg = libc::CMSG_FIRSTHDR(&msg);
            (*cmsg).cmsg_level = libc::SOL_SOCKET;
            (*cmsg).cmsg_type = libc::SCM_RIGHTS;
            (*cmsg).cmsg_len = libc::CMSG_LEN(std::mem::size_of::<i32>() as u32) as usize;
            std::ptr::write_unaligned(libc::CMSG_DATA(cmsg).cast::<i32>(), 3);
            assert_eq!(libc::sendmsg(stream.as_raw_fd(), &msg, 0), 1);
            let mut ack = [0];
            stream.read_exact(&mut ack).unwrap();
        } else {
            assert_eq!(
                libc::recvmsg(stream.as_raw_fd(), &mut msg, libc::MSG_CMSG_CLOEXEC),
                1
            );
            let cmsg = libc::CMSG_FIRSTHDR(&msg);
            assert!(!cmsg.is_null());
            assert_eq!((*cmsg).cmsg_type, libc::SCM_RIGHTS);
            let fd = std::ptr::read_unaligned(libc::CMSG_DATA(cmsg).cast::<i32>());
            let _description = std::fs::File::from_raw_fd(fd);
            // A same-type re-lock must preserve the original locker stamp.
            assert_eq!(libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB), 0);
            stream.write_all(b"a").unwrap();
            std::thread::sleep(Duration::from_secs(30));
        }
    }
    true
}

#[cfg(target_os = "linux")]
fn release_race_role() -> bool {
    use std::io::{BufRead, Write};
    let Some(path) = std::env::var_os("RELEASE_RACE") else {
        return false;
    };
    let res = Resource::new("io", path);
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    let mut line = String::new();
    for _ in 0..1000 {
        line.clear();
        input.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "go");
        let deadline = Instant::now() + Duration::from_secs(10);
        let handle = loop {
            match acquire(&res, Mode::Ex, Wait::Try, 2000) {
                Acquire::Acquired(handle) => break handle,
                Acquire::Held { .. } => {
                    assert!(Instant::now() < deadline);
                    std::thread::yield_now();
                }
                other => panic!("{other:?}"),
            }
        };
        writeln!(output, "acquired").unwrap();
        output.flush().unwrap();
        line.clear();
        input.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "release");
        assert_eq!(release(handle), Release::Released { killed: 0 });
        writeln!(output, "released").unwrap();
        output.flush().unwrap();
    }
    true
}

#[cfg(target_os = "linux")]
#[test]
fn thousand_legitimate_contenders_are_never_signalled_at_release() {
    use std::io::{BufRead, BufReader, Write};
    let _serial = serial();
    let dir = temp_dir("release-race");
    let res = resource(&dir, "io");
    // Read protocol markers past the test harness preamble.
    let mut child = Guard(
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "borrow_io::child_entry", "--nocapture"])
            .env("RELEASE_RACE", &res.path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    // libtest prints a preamble; read until each protocol marker.
    let mut marker = |wanted: &str| loop {
        line.clear();
        assert!(output.read_line(&mut line).unwrap() > 0);
        if line.trim().ends_with(wanted) {
            break;
        }
    };
    for _ in 0..1000 {
        let handle = held(&res);
        writeln!(input, "go").unwrap();
        input.flush().unwrap();
        assert_eq!(release(handle), Release::Released { killed: 0 });
        marker("acquired");
        writeln!(input, "release").unwrap();
        input.flush().unwrap();
        marker("released");
    }
    assert!(child.wait().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn same_process_reacquirer_and_its_borrow_survive_release() {
    let _serial = serial();
    let dir = temp_dir("own-reacquire");
    let res = resource(&dir, "io");
    for _ in 0..100 {
        let handle = held(&res);
        let barrier = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            let contender = scope.spawn(|| {
                barrier.wait();
                let deadline = Instant::now() + Duration::from_secs(5);
                let next = loop {
                    if let Acquire::Acquired(next) = acquire(&res, Mode::Ex, Wait::Try, 2000) {
                        break next;
                    }
                    assert!(Instant::now() < deadline);
                    std::thread::yield_now();
                };
                let out = run_borrowed_io(
                    &next,
                    &shell("true", &dir),
                    &bounds(vec![]),
                    &fgos_holder_lock::HelperExe::current().unwrap(),
                )
                .unwrap();
                assert_eq!(out.outcome.exit, Some(0));
                assert_eq!(release(next), Release::Released { killed: 0 });
            });
            barrier.wait();
            assert_eq!(release(handle), Release::Released { killed: 0 });
            contender.join().unwrap();
        });
    }
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn release_waits_or_reports_stuck_without_killing_pre_exec_child_and_shared_plainly_closes() {
    use std::os::unix::process::CommandExt;
    let _serial = serial();
    for (mode, kill_wait, stuck) in [
        (Mode::Ex, 30_000, false),
        (Mode::Sh, 2000, false),
        (Mode::Ex, 10, true),
    ] {
        let dir = temp_dir("release-pre-exec");
        let res = resource(&dir, "io");
        let handle = match acquire(&res, mode, Wait::Try, kill_wait) {
            Acquire::Acquired(h) => h,
            other => panic!("{other:?}"),
        };
        let marker = std::ffi::CString::new(dir.join("ready").to_str().unwrap()).unwrap();
        // The child stays before its exec until this file appears, so how fast this thread runs decides nothing.
        let go = dir.join("go");
        let gate = std::ffi::CString::new(go.to_str().unwrap()).unwrap();
        std::thread::scope(|scope| {
            let child = scope.spawn(|| {
                let mut cmd = Command::new("/usr/bin/true");
                // SAFETY: only async-signal-safe calls before exec.
                unsafe {
                    cmd.pre_exec(move || {
                        let fd = libc::open(marker.as_ptr(), libc::O_WRONLY | libc::O_CREAT, 0o600);
                        if fd < 0 {
                            return Err(std::io::Error::last_os_error());
                        }
                        libc::close(fd);
                        // Bounded, so a failed assertion cannot leave the scope waiting for ever.
                        for _ in 0..60_000 {
                            if libc::access(gate.as_ptr(), libc::F_OK) == 0 {
                                break;
                            }
                            libc::usleep(1_000);
                        }
                        Ok(())
                    });
                }
                cmd.status().unwrap()
            });
            let deadline = Instant::now() + Duration::from_secs(30);
            while !dir.join("ready").exists() {
                assert!(Instant::now() < deadline);
                std::thread::yield_now();
            }
            // An exclusive release waits for the child's copy to close: let the child go once it is waiting.
            let waits = mode == Mode::Ex && !stuck;
            if waits {
                let go = go.clone();
                scope.spawn(move || {
                    std::thread::sleep(Duration::from_millis(200));
                    fs::write(go, "").unwrap();
                });
            }
            let outcome = release(handle);
            if stuck {
                assert!(matches!(outcome, Release::Stuck { killed: 0, pids } if !pids.is_empty()));
            } else {
                assert_eq!(outcome, Release::Released { killed: 0 });
                if mode == Mode::Ex {
                    assert!(matches!(probe(&res).unwrap(), Probe::Free));
                } else {
                    assert!(
                        !child.is_finished(),
                        "shared close should not settle transient copies"
                    );
                }
            }
            fs::write(&go, "").unwrap();
            assert!(child.join().unwrap().success());
        });
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn adopted_direct_child_is_drained_on_borrow_and_release() {
    let _serial = serial();
    // Isolate PR_SET_CHILD_SUBREAPER from the test harness's other processes.
    const ROLE: &str = "FGOS_TEST_ADOPTED_HOLDER";
    if std::env::var_os(ROLE).is_none() {
        assert!(Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "borrow_io::adopted_direct_child_is_drained_on_borrow_and_release",
                "--nocapture"
            ])
            .env(ROLE, "1")
            .status()
            .unwrap()
            .success());
        return;
    }
    // SAFETY: the isolated fixture process adopts only its own descendants.
    assert_eq!(
        unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) },
        0
    );
    for at_release in [false, true] {
        let dir = temp_dir("adopted-holder");
        let res = resource(&dir, "io");
        let handle = held(&res);
        let script = "setsid sh -c 'echo $$ > adopted; exec sleep 30' </dev/null >/dev/null 2>&1 & while [ ! -s adopted ]; do sleep 0.01; done";
        if at_release {
            use std::os::unix::process::CommandExt;
            let lock_fd: i32 = fs::read_dir("/proc/self/fd")
                .unwrap()
                .flatten()
                .find_map(|e| {
                    (fs::read_link(e.path()).ok()? == res.path)
                        .then(|| e.file_name().to_str().unwrap().parse().unwrap())
                })
                .unwrap();
            let mut cmd = Command::new("sh");
            cmd.args(["-c", script]).current_dir(&dir);
            // SAFETY: explicit borrowing of the test-owned held description.
            unsafe {
                cmd.pre_exec(move || {
                    if libc::dup2(lock_fd, 3) < 0 || libc::fcntl(3, libc::F_SETFD, 0) < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
            assert!(cmd.status().unwrap().success());
        } else {
            let out = run_borrowed_io(
                &handle,
                &shell(script, &dir),
                &bounds(vec![]),
                &fgos_holder_lock::HelperExe::current().unwrap(),
            )
            .unwrap();
            assert_eq!(out.outcome.exit, Some(0));
            assert!(out.outcome.leftovers_killed > 0);
        }
        let pid = fs::read_to_string(dir.join("adopted"))
            .unwrap()
            .trim()
            .parse::<u32>()
            .unwrap();
        let result = release(handle);
        // Always clean up our fixture, including a failing release regression.
        // The kernel closes a killed process's descriptors (which is what
        // proves the lock gone) just before it turns zombie, so wait, bounded,
        // for that last step instead of sampling the instant release returns.
        let settle_deadline = Instant::now() + Duration::from_secs(5);
        let state = loop {
            let state = fgos_process::facts::observe(fgos_process::ProcId(pid));
            if !matches!(state, fgos_process::facts::Observed::Live { .. })
                || Instant::now() >= settle_deadline
            {
                break state;
            }
            std::thread::sleep(Duration::from_millis(2));
        };
        unsafe {
            libc::kill(pid as i32, libc::SIGKILL);
            libc::waitpid(pid as i32, std::ptr::null_mut(), 0);
        }
        assert!(matches!(result, Release::Released { .. }), "{result:?}");
        assert!(
            matches!(
                state,
                fgos_process::facts::Observed::Absent | fgos_process::facts::Observed::Zombie
            ),
            "{state:?}"
        );
        assert!(matches!(release(held(&res)), Release::Released { .. }));
        fs::remove_dir_all(dir).unwrap();
    }
}

// Real children here are `sh` scripts and, on Windows, the borrow needs the `fgos` binary as
// its helper (see `apps/fgos/tests/windows_borrow.rs`), which this test binary cannot be.
#[cfg(unix)]
#[test]
fn deadline_reports_cooperative_cleanup_or_forced_residue() {
    let _serial = serial();
    for cooperative in [true, false] {
        let dir = temp_dir("io-term-lock");
        let handle = held(&resource(&dir, "io"));
        let script = format!(
            r#"import os,signal,time
fd=os.open('index.lock',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
def cleanup(sig,frame):
 os.unlink('index.lock')
 os._exit(0)
signal.signal(signal.SIGTERM,{})
open('ready','w').close()
while True: time.sleep(.01)
"#,
            if cooperative {
                "cleanup"
            } else {
                "signal.SIG_IGN"
            }
        );
        let spec = BorrowSpec {
            argv: vec!["python3".into(), "-c".into(), script],
            cwd: Some(dir.clone()),
            ..Default::default()
        };
        let mut io = bounds(vec![]);
        io.deadline = Instant::now() + Duration::from_secs(5);
        let started = Instant::now();
        let error = run_borrowed_io(
            &handle,
            &spec,
            &io,
            &fgos_holder_lock::HelperExe::current().unwrap(),
        )
        .unwrap_err();
        assert!(dir.join("ready").exists(), "handler was not installed");
        let expected = if cooperative {
            Termination::Terminated
        } else {
            Termination::KilledAfterGrace
        };
        assert!(
            matches!(error, BorrowError::Deadline { termination, .. } if termination == expected),
            "{error}"
        );
        assert_eq!(dir.join("index.lock").exists(), !cooperative);
        if !cooperative {
            assert!(started.elapsed() >= Duration::from_secs(8));
        }
        assert!(started.elapsed() < Duration::from_secs(15));
        assert!(matches!(release(handle), Release::Released { .. }));
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn watched_borrow_reports_a_setsid_child_that_dropped_the_borrowed_descriptor() {
    let _serial = serial();
    let dir = temp_dir("io-watched-escape");
    let res = resource(&dir, "io");
    let handle = held(&res);
    let script = "( setsid sleep 30 </dev/null >/dev/null 2>&1 3>&- & echo $! > pids ); sleep 0.1";
    let unwatched = run_borrowed_io(
        &handle,
        &shell(script, &dir),
        &bounds(Vec::new()),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert!(
        unwatched.escaped.is_empty(),
        "an unwatched run reports nothing"
    );
    let survivor_pids = || {
        fs::read_to_string(dir.join("pids"))
            .unwrap()
            .trim()
            .parse::<i32>()
            .unwrap()
    };
    let kill = |pid: i32| unsafe { libc::kill(pid, libc::SIGKILL) };
    kill(survivor_pids());
    let watched = run_borrowed_io_watched(
        &handle,
        &shell(script, &dir),
        &bounds(Vec::new()),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    let pid = survivor_pids();
    kill(pid);
    assert_eq!(watched.escaped, vec![pid as u32]);
    let clean = run_borrowed_io_watched(
        &handle,
        &shell("true", &dir),
        &bounds(Vec::new()),
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert!(
        clean.escaped.is_empty(),
        "a run that leaves nothing behind reports nothing"
    );
}

/// A lock released while a sibling thread forks children is free to an
/// immediate exclusive try: a child forked in the release window must not
/// inherit anything that still holds the lock.
#[cfg(target_os = "linux")]
#[test]
fn released_lock_is_free_while_a_sibling_thread_forks_children() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let _serial = serial();
    let dir = temp_dir("release-while-forking");
    let res = resource(&dir, "fork");
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let forker = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let _ = Command::new("true").status();
            }
        })
    };
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut held_after_release = 0;
    for _ in 0..300 {
        if Instant::now() > deadline {
            break;
        }
        for _ in 0..2 {
            match acquire(&res, Mode::Ex, Wait::Try, 2000) {
                Acquire::Acquired(handle) => {
                    assert!(matches!(release(handle), Release::Released { .. }));
                }
                Acquire::Held { .. } => {
                    held_after_release += 1;
                }
                other => panic!("{other:?}"),
            }
        }
    }
    stop.store(true, Ordering::Relaxed);
    forker.join().unwrap();
    assert_eq!(
        held_after_release, 0,
        "an Ex try right after a release answered Held"
    );
}
