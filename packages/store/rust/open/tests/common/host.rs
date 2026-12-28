//! A clone with an activated release whose host is this test program, so that the operations only that host may run
//! are run, and can be killed, in a process of their own.

use super::{append, borrow_helper, events, push, setup, state_of, write_to, BORROW_HELPER};
use fgos_store_core::{declaration::Declarations, error::ErrorCode};
use fgos_store_open::{convert, revert_conversion, ConvertStep, RevertStep, Setup};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

const ACTION: &str = "FGOS_TEST_STORE_ACTION";
const DIR: &str = "FGOS_TEST_STORE_DIR";
const STOP: &str = "FGOS_TEST_STORE_STOP";
const PEER: &str = "FGOS_TEST_STORE_PEER";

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

/// Runs the way back of `dir` while `peer` keeps sending it events; answers how many were sent before the marker.
pub fn revert_while_sent_to(dir: &Path, peer: &Path) -> usize {
    let output = run_with(dir, "revert-while-sent-to", None, Some(peer));
    let answered = answer(&output);
    assert!(answered.starts_with("Ok("), "{answered}");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("HELD "))
        .expect("the marker was made")
        .parse()
        .unwrap()
}

/// Runs `action` (`convert` or `revert`) in the activated host, which dies when it reaches `stop`.
pub fn run(dir: &Path, action: &str, stop: Option<&str>) -> Output {
    run_with(dir, action, stop, None)
}

fn run_with(dir: &Path, action: &str, stop: Option<&str>, peer: Option<&Path>) -> Output {
    let host = activate(dir);
    let mut command = Command::new(host);
    command
        .args(["host_process", "--exact", "--nocapture", "--test-threads=1"])
        .env(ACTION, action)
        .env(DIR, dir)
        .env(STOP, stop.unwrap_or(""))
        .env(PEER, peer.unwrap_or(Path::new("")))
        .env("FGOS_STATE_HOME", state_of(dir))
        .env(BORROW_HELPER, borrow_helper());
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
        // Another clone sends what it writes over the link for as long as the way back runs.
        "revert-while-sent-to" => {
            let peer = PathBuf::from(std::env::var_os(PEER).unwrap());
            let stop = Arc::new(AtomicBool::new(false));
            let sent = Arc::new(AtomicUsize::new(0));
            let sender = {
                let (dir, stop, sent) = (dir.clone(), stop.clone(), sent.clone());
                thread::spawn(move || {
                    let mut here = write_to(&dir);
                    let mut there = write_to(&peer);
                    while !stop.load(Ordering::SeqCst) {
                        let n = sent.load(Ordering::SeqCst);
                        append(&mut there, &format!("sent-{n}"));
                        let last = events(&mut there).pop().unwrap();
                        match here.receive(&[last]) {
                            Ok(_) => sent.store(n + 1, Ordering::SeqCst),
                            // The store is back in the older form: what is sent from here on is the older release's.
                            Err(e) if e.code == ErrorCode::StoreMoved => break,
                            Err(e) => panic!("{e}"),
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                })
            };
            while sent.load(Ordering::SeqCst) < 3 {
                thread::sleep(Duration::from_millis(5));
            }
            let mut at_hold = 0;
            let reverted = revert_conversion(&dir, setup(&dir), &[], &mut |s: RevertStep| {
                if s == RevertStep::Held {
                    at_hold = sent.load(Ordering::SeqCst);
                    // The sender goes on past the marker.
                    while sent.load(Ordering::SeqCst) < at_hold + 3 {
                        thread::sleep(Duration::from_millis(5));
                    }
                }
            });
            stop.store(true, Ordering::SeqCst);
            sender.join().unwrap();
            println!("\nHELD {at_hold}");
            format!("{reverted:?}")
        }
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
