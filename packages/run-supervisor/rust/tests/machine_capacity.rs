//! The machine capacity files and the untrusted project inbox, over real directories.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fgos_holder_lock::{acquire, Acquire, Mode as LockMode, Resource, Wait};
use fgos_process::facts::Hardware;
use fgos_run_supervisor::machine_capacity::{
    append_sample, collect_runs, drop_run, inbox_dir, last_sample, read_level, read_runs,
    record_hardware, seats_held, write_level, CollectReport, LevelRecord, Mode, RunAgents,
    RunPressure, RunRecord, Sample, SeatsHeld, HEAD_POOL, WORKER_POOL,
};

/// A state root and a project with an inbox, removed on drop.
struct Roots {
    base: PathBuf,
    state: PathBuf,
    main: PathBuf,
    inbox: PathBuf,
}

impl Roots {
    fn new(name: &str) -> Self {
        let base = fgos_process::test_support::temp_dir()
            .join(format!("fgos-capacity-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let main = base.join("main");
        let inbox = inbox_dir(&main);
        fs::create_dir_all(&inbox).unwrap();
        Roots {
            state: base.join("state"),
            base,
            main,
            inbox,
        }
    }

    fn collect(&self) -> CollectReport {
        collect_runs(&self.state, &self.main, now()).unwrap()
    }

    fn left(&self) -> usize {
        fs::read_dir(&self.inbox).unwrap().count()
    }
}

impl Drop for Roots {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn run(seconds: f64) -> RunRecord {
    RunRecord {
        seconds,
        cpu_seconds: Some(2000.0),
        pressure: RunPressure {
            disk: Some(12.5),
            memory: None,
            cpu: Some(1.0),
        },
        agents: RunAgents {
            start: Some(3),
            end: None,
        },
        standard: true,
    }
}

#[test]
fn a_dropped_run_is_collected_exactly_once() {
    let roots = Roots::new("once");
    drop_run(&roots.main, &run(714.0)).unwrap();
    assert_eq!(roots.collect().collected, 1);
    assert_eq!(roots.collect(), CollectReport::default());
    assert_eq!(read_runs(&roots.state).unwrap(), vec![run(714.0)]);
    assert_eq!(roots.left(), 0);
}

#[test]
fn invalid_oversized_and_out_of_range_files_are_deleted_and_never_recorded() {
    let roots = Roots::new("bad");
    let huge = format!(
        r#"{{"seconds":1,"standard":true,"pad":"{}"}}"#,
        "x".repeat(17 * 1024)
    );
    for (name, text) in [
        ("huge", huge.as_str()),
        ("json", "not json"),
        ("negative", r#"{"seconds":-1,"standard":true}"#),
        (
            "pressure",
            r#"{"seconds":1,"standard":true,"pressure":{"disk":101}}"#,
        ),
        (
            "agents",
            r#"{"seconds":1,"standard":true,"agents":{"start":99999}}"#,
        ),
        ("cpu", r#"{"seconds":1,"cpuSeconds":-3,"standard":true}"#),
    ] {
        fs::write(roots.inbox.join(name), text).unwrap();
    }
    assert_eq!(roots.collect().rejected, 6);
    assert_eq!(roots.left(), 0);
    assert!(read_runs(&roots.state).unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn links_pipes_and_directories_are_left_and_do_not_use_up_the_pass() {
    let roots = Roots::new("odd");
    let outside = roots.base.join("outside.json");
    fs::write(&outside, serde_json::to_vec(&run(5.0)).unwrap()).unwrap();
    std::os::unix::fs::symlink(&outside, roots.inbox.join("link")).unwrap();
    let pipe = std::ffi::CString::new(roots.inbox.join("pipe").to_str().unwrap()).unwrap();
    // SAFETY: a valid NUL-terminated path.
    assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
    for i in 0..200 {
        fs::create_dir(roots.inbox.join(format!("dir-{i}"))).unwrap();
    }
    drop_run(&roots.main, &run(714.0)).unwrap();
    let report = roots.collect();
    assert_eq!((report.collected, report.skipped), (1, 202));
    assert!(report.notice().unwrap().contains("202"));
    assert_eq!(read_runs(&roots.state).unwrap(), vec![run(714.0)]);
    assert!(outside.exists());
    assert_eq!(roots.left(), 202);
}

#[test]
fn a_pass_takes_two_hundred_files_and_the_machine_keeps_two_thousand_runs() {
    let roots = Roots::new("bounds");
    for i in 0..201 {
        fs::write(roots.inbox.join(format!("bad-{i}")), "x").unwrap();
    }
    assert_eq!(roots.collect().rejected, 200);
    assert_eq!(roots.left(), 1);
    assert_eq!(roots.collect().rejected, 1);

    fs::create_dir_all(roots.state.join("capacity")).unwrap();
    let line = serde_json::to_string(&run(1.0)).unwrap() + "\n";
    fs::write(roots.state.join("capacity/runs.jsonl"), line.repeat(2000)).unwrap();
    drop_run(&roots.main, &run(2.0)).unwrap();
    roots.collect();
    let runs = read_runs(&roots.state).unwrap();
    assert_eq!(runs.len(), 2000);
    assert_eq!(runs.last(), Some(&run(2.0)));
}

#[test]
fn a_temporary_file_is_left_to_its_writer_for_an_hour() {
    let roots = Roots::new("temp");
    let temporary = roots.inbox.join(".durable-file-7-0.tmp");
    fs::write(&temporary, serde_json::to_vec(&run(9.0)).unwrap()).unwrap();
    assert_eq!(roots.collect(), CollectReport::default());
    assert!(temporary.exists());
    let later = collect_runs(&roots.state, &roots.main, now() + 3600).unwrap();
    assert_eq!(later.collected, 1);
}

#[cfg(unix)]
#[test]
fn a_linked_inbox_is_refused() {
    let roots = Roots::new("linked");
    let elsewhere = roots.base.join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    fs::remove_dir(&roots.inbox).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &roots.inbox).unwrap();
    assert!(drop_run(&roots.main, &run(1.0)).is_err());
    assert!(collect_runs(&roots.state, &roots.main, now()).is_err());
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
}

// The linked-inbox proof covers the project side only; this is the machine's own directory.
#[cfg(unix)]
#[test]
fn a_linked_capacity_directory_is_refused_for_every_read_and_write() {
    let roots = Roots::new("linked-capacity");
    let elsewhere = roots.base.join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    let level = r#"{"level":6,"changedAt":1,"measuredAt":1,"unreadableSince":null}"#;
    fs::write(elsewhere.join("level.json"), level).unwrap();
    fs::create_dir(&roots.state).unwrap();
    std::os::unix::fs::symlink(&elsewhere, roots.state.join("capacity")).unwrap();
    drop_run(&roots.main, &run(1.0)).unwrap();
    fs::write(roots.inbox.join("bad"), "x").unwrap();

    assert_eq!(read_level(&roots.state, 1000), None);
    assert!(read_runs(&roots.state).is_err());
    assert!(last_sample(&roots.state).is_err());
    let record = LevelRecord {
        level: 7,
        changed_at: 2,
        measured_at: 2,
        unreadable_since: None,
    };
    assert!(write_level(&roots.state, &record).is_err());
    let sample = Sample {
        at: 1,
        project: "p".into(),
        disk: None,
        memory: None,
        cpu: None,
        memory_available_bytes: None,
        disk_free_bytes: None,
        seats: SeatsHeld {
            lane: None,
            head_seat: None,
        },
    };
    assert!(append_sample(&roots.state, &sample).is_err());
    let hardware = Hardware {
        cores: None,
        cpu_model: None,
        memory_total_bytes: None,
        disk_model: None,
        disk_size_bytes: None,
    };
    assert!(record_hardware(&roots.state, &hardware).is_err());
    assert!(collect_runs(&roots.state, &roots.main, now()).is_err());
    assert_eq!(roots.left(), 2);
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 1);
    assert_eq!(
        fs::read_to_string(elsewhere.join("level.json")).unwrap(),
        level
    );
}

#[test]
fn a_missing_or_broken_level_is_no_level_and_a_long_unreadable_one_is_fixed_but_kept() {
    let roots = Roots::new("level");
    assert_eq!(read_level(&roots.state, 1000), None);
    let mut record = LevelRecord {
        level: 6,
        changed_at: 100,
        measured_at: 400,
        unreadable_since: None,
    };
    write_level(&roots.state, &record).unwrap();
    assert_eq!(
        read_level(&roots.state, 99_000),
        Some((record, Mode::Measured))
    );
    record.unreadable_since = Some(400);
    write_level(&roots.state, &record).unwrap();
    assert_eq!(
        read_level(&roots.state, 999),
        Some((record, Mode::Measured))
    );
    assert_eq!(read_level(&roots.state, 1000), Some((record, Mode::Fixed)));
    let file = roots.state.join("capacity/level.json");
    for broken in [
        "{",
        r#"{"level":0,"changedAt":1,"measuredAt":1,"unreadableSince":null}"#,
    ] {
        fs::write(&file, broken).unwrap();
        assert_eq!(read_level(&roots.state, 1000), None, "{broken}");
    }
}

fn hold(lock_root: &Path, pool: &str, k: u64) -> fgos_holder_lock::Handle {
    fs::create_dir_all(lock_root.join(pool)).unwrap();
    let seat = Resource::new(pool, lock_root.join(pool).join(format!("{k}.lock")));
    match acquire(&seat, LockMode::Ex, Wait::Try, 0) {
        Acquire::Acquired(handle) => handle,
        other => panic!("{other:?}"),
    }
}

#[test]
fn held_seats_are_counted_by_probe_and_an_unreadable_pool_is_unknown() {
    // The names the supervisor's own pool module uses.
    assert_eq!(WORKER_POOL, fgos_run_supervisor::lanes::WORKER_POOL);
    let roots = Roots::new("seats");
    let locks = roots.base.join("locks");
    assert_eq!(
        seats_held(&locks),
        SeatsHeld {
            lane: Some(0),
            head_seat: Some(0)
        }
    );
    let _worker = hold(&locks, WORKER_POOL, 0);
    let _head = hold(&locks, HEAD_POOL, 0);
    drop(hold(&locks, HEAD_POOL, 1));
    fs::write(locks.join(HEAD_POOL).join("0.holder.json"), "{}").unwrap();
    assert_eq!(seats_held(&locks).total(), Some(2));
    // A seat that cannot be opened.
    fs::create_dir(locks.join(HEAD_POOL).join("2.lock")).unwrap();
    assert_eq!(seats_held(&locks).head_seat, None);
    assert_eq!(seats_held(&locks).total(), None);
}
