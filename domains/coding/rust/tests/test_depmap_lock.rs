//! The map writer lock across processes: a second writer waits while another process holds `test-deps-map`, and the
//! lock of a holder that died is free at once (the kernel frees it; there is no pid file to judge).
//!
//! The holder is this test binary run again for this one test, with the holding role named in its environment.

use fgos_coding::test::depmap::with_lock;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const HOLD_ENV: &str = "FGOS_CODING_TEST_HOLD_MAP_LOCK";

#[test]
fn a_second_writer_waits_and_a_dead_holders_lock_is_free() {
    if let Ok(main) = std::env::var(HOLD_ENV) {
        let main = PathBuf::from(main);
        let _ = with_lock(&main, 5000, || {
            std::fs::write(main.join("held"), "").unwrap();
            std::thread::sleep(Duration::from_secs(60));
        });
        return;
    }
    let main = fgos_process::test_support::temp_dir()
        .join(format!("fgos-coding-map-lock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&main);
    std::fs::create_dir_all(&main).unwrap();
    let mut holder = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "test_depmap_lock::a_second_writer_waits_and_a_dead_holders_lock_is_free",
            "--nocapture",
        ])
        .env(HOLD_ENV, &main)
        .spawn()
        .unwrap();
    let started = Instant::now();
    while !main.join("held").exists() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the holder never took the lock"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let waited = Instant::now();
    let error = with_lock(&main, 300, || ()).unwrap_err();
    assert!(
        waited.elapsed() >= Duration::from_millis(250),
        "the second writer did not wait"
    );
    assert!(error.starts_with("test-deps-map is held by"), "{error}");
    holder.kill().unwrap();
    holder.wait().unwrap();
    let after = Instant::now();
    assert_eq!(with_lock(&main, 5000, || 7), Ok(7));
    assert!(
        after.elapsed() < Duration::from_secs(4),
        "a dead holder's lock was not free"
    );
    let _ = std::fs::remove_dir_all(&main);
}
