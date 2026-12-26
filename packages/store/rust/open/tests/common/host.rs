//! A clone with an activated release whose host is this test program, so that the operations only that host may run
//! are run, and can be killed, in a process of their own.

use super::{append, push, setup, state_of, write_to};
use fgos_store_core::declaration::Declarations;
use fgos_store_open::{convert, revert_conversion, ConvertStep, RevertStep, Setup};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::{Command, Output},
    thread,
    time::Duration,
};

const ACTION: &str = "FGOS_TEST_STORE_ACTION";
const DIR: &str = "FGOS_TEST_STORE_DIR";
const STOP: &str = "FGOS_TEST_STORE_STOP";

fn hex() -> String {
    "a".repeat(64)
}

pub fn activate(dir: &Path) -> PathBuf {
    let bin = state_of(dir).join(format!("releases/sha256-{}/bin", hex()));
    fs::create_dir_all(&bin).unwrap();
    let host = bin.join(format!("fgos{}", std::env::consts::EXE_SUFFIX));
    if !host.exists() {
        let this = std::env::current_exe().unwrap();
        if fs::hard_link(&this, &host).is_err() {
            fs::copy(&this, &host).unwrap();
        }
    }
    let installation = dir.join(".fgos/installation");
    fs::create_dir_all(&installation).unwrap();
    fs::write(
        installation.join("activation.json"),
        format!(
            r#"{{"status":"ready","artifactDigest":"sha256:{}"}}"#,
            hex()
        ),
    )
    .unwrap();
    host
}

/// Runs `action` (`convert` or `revert`) in the activated host, which dies when it reaches `stop`.
pub fn run(dir: &Path, action: &str, stop: Option<&str>) -> Output {
    let host = activate(dir);
    let mut command = Command::new(host);
    command
        .args(["host_process", "--exact", "--nocapture", "--test-threads=1"])
        .env(ACTION, action)
        .env(DIR, dir)
        .env(STOP, stop.unwrap_or(""))
        .env("FGOS_STATE_HOME", state_of(dir));
    for _ in 0..50 {
        match command.output() {
            // A copy of the program may still be open for writing in a child of another test.
            Err(e) if e.kind() == ErrorKind::ExecutableFileBusy => {
                thread::sleep(Duration::from_millis(20))
            }
            output => return output.unwrap(),
        }
    }
    panic!("the host stayed busy")
}

/// The line the host answered with.
pub fn answer(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find_map(|l| l.split_once("ANSWER ").map(|(_, a)| a.to_owned()))
        .unwrap_or_else(|| {
            panic!(
                "no answer: {text}\n{}",
                String::from_utf8_lossy(&output.stderr)
            )
        })
}

/// Takes the activation away, so that this test process is no longer a program the clone has to refuse.
pub fn deactivate(dir: &Path) {
    let record = dir.join(".fgos/installation/activation.json");
    if record.exists() {
        fs::remove_file(record).unwrap();
    }
}

pub fn convert_clone(dir: &Path) -> String {
    let answered = answer(&run(dir, "convert", None));
    assert!(answered.starts_with("Ok("), "{answered}");
    answered
}

pub fn revert_clone(dir: &Path) -> String {
    let answered = answer(&run(dir, "revert", None));
    assert!(answered.starts_with("Ok("), "{answered}");
    answered
}

/// Runs the action and expects the process to have died at `stop`.
pub fn kill_at(dir: &Path, action: &str, stop: &str) {
    let output = run(dir, action, Some(stop));
    assert!(
        !output.status.success() && !String::from_utf8_lossy(&output.stdout).contains("ANSWER "),
        "{action} did not stop at {stop}: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What a project declares that keeps its sample ledger out of git.
fn off_git(dir: &Path) -> Setup {
    let mut setup = setup(dir);
    setup.declarations = Declarations::new();
    setup
        .declarations
        .add_document(
            r#"{"v":1,"types":[],"ledgers":[{"ledger":"project:sample","durable":"none"}]}"#,
        )
        .unwrap();
    setup.rules.clear();
    setup
}

/// The body of the host; does nothing in the ordinary test process.
pub fn serve() {
    let Ok(action) = std::env::var(ACTION) else {
        return;
    };
    let dir = PathBuf::from(std::env::var_os(DIR).unwrap());
    let stop = std::env::var(STOP).unwrap();
    let die_at = |step: String| {
        if step == stop {
            std::process::abort();
        }
    };
    let answered = match action.as_str() {
        "convert" => format!(
            "{:?}",
            convert(&dir, Some(&state_of(&dir)), &mut |s: ConvertStep| die_at(
                format!("{s:?}")
            ))
        ),
        "revert" => format!(
            "{:?}",
            revert_conversion(&dir, setup(&dir), &[], &mut |s: RevertStep| die_at(
                format!("{s:?}")
            ))
        ),
        "revert-off-git" => format!(
            "{:?}",
            revert_conversion(&dir, off_git(&dir), &[], &mut |_| {})
        ),
        // Another program writes and syncs right after the way back pushed, and then writes once more.
        "revert-beside-a-sync" => format!(
            "{:?}",
            revert_conversion(&dir, setup(&dir), &[], &mut |s: RevertStep| {
                if s == RevertStep::Pushed {
                    let mut store = write_to(&dir);
                    append(&mut store, "published-meanwhile");
                    push(&store);
                    append(&mut store, "written-after");
                }
            })
        ),
        other => panic!("{other}"),
    };
    println!("\nANSWER {answered}");
}
