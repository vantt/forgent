//! The directory sweep against real children.
#![cfg(target_os = "linux")]

use std::path::Path;

use fgos_process::sweep::{DirSweeper, ProcSweeper};

/// A real child whose working directory is inside the swept directory is stopped; a real child outside it keeps
/// running; the answer names no survivor.
#[test]
fn a_directory_sweep_stops_what_runs_inside_and_spares_what_runs_outside() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-sweep-{}-{nanos}", std::process::id()));
    let inside = root.join("inside");
    let outside = root.join("outside");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    let sleeper = |cwd: &Path| {
        Command::new("sleep")
            .arg("300")
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .expect("spawn sleep")
    };
    let mut within = sleeper(&inside);
    let mut beside = sleeper(&outside);

    let left = ProcSweeper {
        grace: Duration::from_secs(5),
    }
    .stop_inside(&inside);

    assert_eq!(
        left,
        Vec::<u32>::new(),
        "no survivor inside the swept directory"
    );
    let deadline = Instant::now() + Duration::from_secs(10);
    let stopped = loop {
        if let Some(status) = within.try_wait().unwrap() {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "the child inside was not stopped"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(
        stopped.signal().is_some(),
        "stopped by a signal: {stopped:?}"
    );
    assert!(
        beside.try_wait().unwrap().is_none(),
        "the child outside keeps running"
    );
    let _ = beside.kill();
    let _ = beside.wait();
    let _ = std::fs::remove_dir_all(&root);
}
