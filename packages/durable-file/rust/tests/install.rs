use fgos_durable_file::{install_once, install_with, FileSystem, Installed};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let path = fgos_process::test_support::temp_dir().join(format!(
            "fgos-durable-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn installs_complete_bytes_and_preserves_first_record() {
    let dir = Dir::new();
    let bytes = vec![42; 1024 * 1024];
    assert_eq!(
        install_once(&dir.0, "record", &bytes).unwrap(),
        Installed::Created
    );
    assert_eq!(
        install_once(&dir.0, "record", b"replacement").unwrap(),
        Installed::AlreadyExists
    );
    assert_eq!(fs::read(dir.0.join("record")).unwrap(), bytes);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    assert_eq!(
        install_once(&dir.0, "empty", b"").unwrap(),
        Installed::Created
    );
}
#[test]
fn concurrent_writers_have_exactly_one_winner() {
    let dir = Dir::new();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(16));
    let workers: Vec<_> = (0..16u8)
        .map(|i| {
            let path = dir.0.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                (i, install_once(&path, "record", &[i; 8192]).unwrap())
            })
        })
        .collect();
    let winners: Vec<_> = workers
        .into_iter()
        .map(|t| t.join().unwrap())
        .filter(|(_, r)| *r == Installed::Created)
        .collect();
    assert_eq!(winners.len(), 1);
    assert_eq!(
        fs::read(dir.0.join("record")).unwrap(),
        vec![winners[0].0; 8192]
    );
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    // A loser installed nothing, so it makes no directory durable.
    struct Steps(std::sync::Mutex<Vec<&'static str>>);
    impl FileSystem for Steps {
        fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
            self.0.lock().unwrap().push(step);
            Ok(())
        }
    }
    let steps = Steps(Default::default());
    assert_eq!(
        install_with(&dir.0, "record", b"late", &steps).unwrap(),
        Installed::AlreadyExists
    );
    assert_eq!(steps.0.lock().unwrap().last(), Some(&"temp-removed"));
}
#[test]
fn rejects_non_literal_names_without_writes() {
    let dir = Dir::new();
    for name in ["", ".", "..", "a/b", "a\\b", "/tmp/no", "a\0b"] {
        let error = install_once(&dir.0, name, b"bad").unwrap_err();
        assert_eq!(error.source.kind(), std::io::ErrorKind::InvalidInput);
        assert!(error.installed.is_none());
    }
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0);
}
#[cfg(unix)]
#[test]
fn existing_symlink_is_not_followed() {
    let dir = Dir::new();
    fs::write(dir.0.join("victim"), b"original").unwrap();
    std::os::unix::fs::symlink("victim", dir.0.join("record")).unwrap();
    assert_eq!(
        install_once(&dir.0, "record", b"changed").unwrap(),
        Installed::AlreadyExists
    );
    assert_eq!(fs::read(dir.0.join("victim")).unwrap(), b"original");
    assert!(fs::symlink_metadata(dir.0.join("record"))
        .unwrap()
        .is_symlink());
}
#[test]
fn missing_parent_reports_no_install() {
    let dir = Dir::new();
    let error = install_once(&dir.0.join("missing"), "record", b"bytes").unwrap_err();
    assert!(error.installed.is_none());
    assert!(error.temporary.is_none());
}

/// Real OS-enforced partial write/EFBIG, isolated from the test harness's limits.
#[cfg(unix)]
#[test]
fn file_size_limit_never_installs_truncated_record() {
    const CHILD_DIR: &str = "FGOS_DURABLE_TEST_CHILD_DIR";
    if let Some(path) = std::env::var_os(CHILD_DIR) {
        let path = PathBuf::from(path);
        let error = install_once(&path, "record", &[7; 8192]).unwrap_err();
        assert_eq!(error.source.raw_os_error(), Some(libc::EFBIG));
        assert!(error.installed.is_none());
        assert!(!path.join("record").exists());
        let temporary = error.temporary.unwrap();
        assert_eq!(fs::metadata(temporary).unwrap().len(), 1024);
        return;
    }
    use std::os::unix::process::CommandExt;
    let dir = Dir::new();
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args([
        "--exact",
        "install::file_size_limit_never_installs_truncated_record",
    ])
    .env(CHILD_DIR, &dir.0);
    unsafe {
        cmd.pre_exec(|| {
            libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
            let limit = libc::rlimit {
                rlim_cur: 1024,
                rlim_max: 1024,
            };
            if libc::setrlimit(libc::RLIMIT_FSIZE, &limit) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let output = cmd.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!dir.0.join("record").exists());
}

#[test]
fn replacement_is_complete_and_does_not_follow_destination_symlink() {
    use fgos_durable_file::replace_durably;
    let dir = Dir::new();
    replace_durably(&dir.0, "hint", b"first").unwrap();
    replace_durably(&dir.0, "hint", b"second").unwrap();
    assert_eq!(fs::read(dir.0.join("hint")).unwrap(), b"second");
    #[cfg(unix)]
    {
        fs::write(dir.0.join("outside"), b"untouched").unwrap();
        fs::remove_file(dir.0.join("hint")).unwrap();
        std::os::unix::fs::symlink(dir.0.join("outside"), dir.0.join("hint")).unwrap();
        replace_durably(&dir.0, "hint", b"new").unwrap();
        assert_eq!(fs::read(dir.0.join("outside")).unwrap(), b"untouched");
        assert_eq!(fs::read(dir.0.join("hint")).unwrap(), b"new");
    }
    assert!(replace_durably(&dir.0, "../escape", b"x")
        .unwrap_err()
        .installed
        .is_none());
}
#[test]
fn replacement_errors_report_effect_at_real_boundaries() {
    use fgos_durable_file::{replace_durably_observed, ReplacePoint};
    for after_rename in [false, true] {
        let dir = Dir::new();
        fs::write(dir.0.join("hint"), b"old").unwrap();
        let err = replace_durably_observed(&dir.0, "hint", b"new", |p| {
            if matches!(
                (after_rename, p),
                (false, ReplacePoint::Synced) | (true, ReplacePoint::Renamed)
            ) {
                Err(std::io::Error::other("observer failure"))
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        assert_eq!(err.installed.is_some(), after_rename);
        let (step, effect) = if after_rename {
            ("name-installed", "installed: created")
        } else {
            ("file-fsync", "installed: none")
        };
        assert_eq!(err.step, step);
        let text = err.to_string();
        assert!(text.contains(step) && text.contains(effect), "{text}");
        assert_eq!(
            fs::read(dir.0.join("hint")).unwrap(),
            if after_rename { b"new" } else { b"old" }
        );
        assert_eq!(err.temporary.is_some(), !after_rename);
    }
}

/// `install_ordered` runs `alongside` while the bytes are synced and its
/// barrier after that, before the name exists; a failure of either leaves
/// no record, only the temporary.
/// Extra directories are synced with the record's directory.
#[test]
fn ordered_install_waits_for_its_barrier_before_the_name_exists() {
    use fgos_durable_file::{install_ordered, sync_directories, FileSystem};
    struct Steps(std::sync::Mutex<Vec<&'static str>>);
    impl FileSystem for Steps {
        fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
            self.0.lock().unwrap().push(step);
            Ok(())
        }
    }
    let dir = Dir::new();
    let other = Dir::new();
    let steps = Steps(Default::default());
    let mut seen_at_barrier = None;
    let target = dir.0.join("record");
    let alongside_ran = std::sync::atomic::AtomicBool::new(false);
    let installed = install_ordered(
        &dir.0,
        "record",
        b"bytes",
        &steps,
        Some(&|| {
            alongside_ran.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }),
        &mut || {
            seen_at_barrier = Some((target.exists(), steps.0.lock().unwrap().clone()));
            Ok(())
        },
        &[&other.0],
    )
    .unwrap();
    assert_eq!(installed, Installed::Created);
    assert!(alongside_ran.load(std::sync::atomic::Ordering::SeqCst));
    let (existed, before) = seen_at_barrier.unwrap();
    assert!(!existed, "the name is installed only after the barrier");
    assert!(before.ends_with(&["file-fsync"]), "{before:?}");
    assert!(steps.0.lock().unwrap().ends_with(&["parent-fsync"]));

    for (name, alongside_fails) in [("second", false), ("third", true)] {
        let refused = install_ordered(
            &dir.0,
            name,
            b"bytes",
            &steps,
            Some(&|| {
                if alongside_fails {
                    Err(std::io::Error::other("alongside refused"))
                } else {
                    Ok(())
                }
            }),
            &mut || {
                if alongside_fails {
                    Ok(())
                } else {
                    Err(std::io::Error::other("barrier refused"))
                }
            },
            &[],
        )
        .unwrap_err();
        assert_eq!(refused.installed, None);
        assert!(!dir.0.join(name).exists());
        assert!(refused.temporary.is_some_and(|t| t.exists()));
    }

    sync_directories(&[&dir.0, &other.0]).unwrap();
    assert!(sync_directories(&[&dir.0, &dir.0.join("missing")]).is_err());
}

#[test]
fn sweep_removes_only_this_crates_temporaries_and_tolerates_a_missing_directory() {
    let dir = Dir::new();
    for name in [".durable-file-123-45.tmp", ".durable-file-1-0.tmp"] {
        fs::write(dir.0.join(name), b"partial").unwrap();
    }
    for name in [
        ".durable-file-not-ours.tmp",
        ".durable-file--5.tmp",
        ".durable-file-1-.tmp",
        ".durable-file-1-2.txt",
        "record",
    ] {
        fs::write(dir.0.join(name), b"keep").unwrap();
    }
    assert_eq!(fgos_durable_file::sweep_stale_temps(&dir.0).unwrap(), 2);
    let mut left: Vec<_> = fs::read_dir(&dir.0)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            ".durable-file--5.tmp",
            ".durable-file-1-.tmp",
            ".durable-file-1-2.txt",
            ".durable-file-not-ours.tmp",
            "record"
        ]
    );
    assert_eq!(
        fgos_durable_file::sweep_stale_temps(&dir.0.join("missing")).unwrap(),
        0
    );
}

#[test]
fn a_sweep_never_fails_when_a_writer_renames_its_temporary_into_place_under_it() {
    // A writer holding a different lock than the sweeper's renames its own temporary away between the
    // sweep's listing and removal; that vanished name is skipped, so every sweep succeeds. The quiet-directory
    // test above cannot observe the race. Many short-lived temporaries make the window hit on nearly every pass.
    let dir = Dir::new();
    let done = std::sync::atomic::AtomicBool::new(false);
    let mut sweeps = 0u32;
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for n in 0..3000 {
                let temp = dir.0.join(format!(".durable-file-9-{n}.tmp"));
                fs::write(&temp, b"x").unwrap();
                // The sweep may delete the temporary first (the writer-side race, not under test); retry then.
                if fs::rename(&temp, dir.0.join(format!("record-{n}"))).is_err() {
                    fs::write(dir.0.join(format!("record-{n}")), b"x").unwrap();
                }
            }
            done.store(true, Ordering::SeqCst);
        });
        while !done.load(Ordering::SeqCst) {
            fgos_durable_file::sweep_stale_temps(&dir.0).unwrap();
            sweeps += 1;
        }
    });
    assert!(sweeps > 0);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 3000);
}
