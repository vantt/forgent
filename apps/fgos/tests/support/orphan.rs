//! A call as the owner at a terminal, for the test files that need the owner's own answer.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

/// `bin args` as the owner at a terminal calls it: from an orphaned background subshell of `sh`, so no agent CLI is
/// among its ancestors, whatever runs the tests. `sh` carries the call's environment; `scratch` takes its output.
pub(crate) fn run_orphaned(mut sh: Command, scratch: &Path, bin: &Path, args: &[&str]) -> Output {
    use std::os::unix::process::ExitStatusExt;
    let (out, err, rc) = (
        scratch.join("owner.out"),
        scratch.join("owner.err"),
        scratch.join("owner.rc"),
    );
    for file in [&out, &err, &rc] {
        let _ = fs::remove_file(file);
    }
    let script =
        r#"( sleep 1; "$@" > "$OUT" 2> "$ERR"; echo $? > "$RC" ) < /dev/null > /dev/null 2>&1 &"#;
    let status = sh
        .arg("-c")
        .arg(script)
        .arg("sh")
        .arg(bin)
        .args(args)
        .env("OUT", &out)
        .env("ERR", &err)
        .env("RC", &rc)
        .status()
        .unwrap();
    assert!(status.success());
    let until = Instant::now() + Duration::from_secs(60);
    while !rc.exists() || fs::read_to_string(&rc).unwrap().trim().is_empty() {
        assert!(Instant::now() < until, "the owner's call never finished");
        std::thread::sleep(Duration::from_millis(100));
    }
    let code: i32 = fs::read_to_string(&rc).unwrap().trim().parse().unwrap();
    Output {
        status: std::process::ExitStatus::from_raw(code << 8),
        stdout: fs::read(&out).unwrap(),
        stderr: fs::read(&err).unwrap(),
    }
}
