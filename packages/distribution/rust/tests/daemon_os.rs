//! `fgosd` through the real OS entry of the account that runs this: a systemd user service, a launchd agent or
//! a Task Scheduler task. It installs and removes that entry, so it is ignored, and refuses anywhere but a
//! throw-away GitHub Actions runner.

#[path = "daemon_support/mod.rs"]
mod support;

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use fgos_distribution::daemon_entry::{Call, State};
use fgos_distribution::daemon_install::{InstallEnv, Outcome};
use fgos_fgosd::files::{Machine, ProcessRef};
use fgos_holder_lock::{probe, Probe, Resource};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts::{account_home, identity_of};
use fgos_process::ProcId;
use support::{activate, at, build, release};

/// How long pulses may be away after `fgosd` is killed.
const BACK: Duration = Duration::from_secs(if cfg!(windows) { 90 } else { 10 });
/// The pulse interval, with room for one that has just been sent.
const PULSE: Duration = Duration::from_secs(75);
const LONG: Duration = Duration::from_secs(150);

fn wait_for<T>(what: &str, within: Duration, mut look: impl FnMut() -> Option<T>) -> (T, Duration) {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return (found, start.elapsed());
        }
        assert!(start.elapsed() < within, "not within {within:?}: {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn held(machine: &Machine, name: &str) -> bool {
    let path = machine.lock_root().join(format!("{name}.lock"));
    matches!(probe(&Resource::new(name, path)), Ok(Probe::Held))
}

fn alive(process: &ProcessRef) -> bool {
    identity_of(ProcId(process.pid)).is_some_and(|found| found.start_time == process.start_time)
}

fn guard(machine: &Machine) -> Option<ProcessRef> {
    let view = machine.read_guard().ok().flatten()?;
    (held(machine, "fgosd-guard") && alive(&view.process)).then_some(view.process)
}

/// The worker that runs and has finished a turn.
fn worker(machine: &Machine) -> Option<ProcessRef> {
    let status = machine.read_status().ok().flatten()?;
    let worker = status.worker.filter(|_| status.turns > 0)?;
    (held(machine, "fgosd") && alive(&worker)).then_some(worker)
}

fn end(process: &ProcessRef, signal: Signal) {
    let identity = identity_of(ProcId(process.pid)).expect("it runs");
    signal_by_identity(&identity, signal);
}

/// The wall-clock milliseconds of every pulse the project has had.
fn pulses(project: &Path) -> Vec<u128> {
    std::fs::read_to_string(project.join("pulses"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.split(' ').next()?.parse().ok())
        .collect()
}

fn another_pulse(project: &Path, within: Duration) {
    let had = pulses(project).len();
    wait_for("another pulse", within, || {
        (pulses(project).len() > had).then_some(())
    });
}

fn session_lives(session: u32) {
    assert!(
        identity_of(ProcId(session)).is_some(),
        "the session of a pulse was ended"
    );
}

#[test]
#[ignore = "installs a real OS entry: only on a CI runner, asked for by name"]
fn the_real_os_entry_keeps_one_daemon_alive_and_removes_it_without_a_trace() {
    assert_eq!(
        std::env::var("GITHUB_ACTIONS").as_deref(),
        Ok("true"),
        "refusing to run: this installs a service for the account"
    );
    let home = account_home().expect("an account home");
    let machine = Machine::of_home(&home);
    assert!(
        !machine.dir().exists(),
        "this account already has an fgosd; it is left alone"
    );
    let project = home.join("fgosd-ci-project");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(project.join("start-session"), "").unwrap();
    std::fs::write(project.join("data"), "mine").unwrap();
    let state = home.join(".local").join("state").join("fgos");
    activate(&state.join("releases"), &project, &build("a"));

    let jobs = |_: &Path| Ok(true);
    let absent = |program: &str, _: &[String]| Err(format!("no {program} in this shell"));
    let replacer: Vec<OsString> = vec!["unused".into()];
    let mut env =
        InstallEnv::system(&jobs, replacer.clone(), replacer).expect("a home for the environment");
    // The test is the detached process itself.
    let detach = |_: &[OsString]| Ok(std::process::id());
    env.detach = &detach;

    let first = release(&home.join("fgosd-ci-built"), &build("a"), Some(&at(1)));
    assert_eq!(env.ensure(&project, &first), Ok(Outcome::Installed));
    let binary = machine
        .read_installed()
        .unwrap()
        .unwrap()
        .path
        .expect("a recorded path");
    assert_eq!(env.entry.state(&binary), Ok(State::Current));
    if cfg!(windows) {
        read_back_the_task();
    }
    wait_for("the first pulse", PULSE, || {
        (!pulses(&project).is_empty()).then_some(())
    });
    let (session, _) = wait_for("a session", PULSE, || {
        std::fs::read_to_string(project.join("session"))
            .ok()?
            .parse::<u32>()
            .ok()
    });

    // The guard alone dies, by each signal the OS has: pulses go on, and the OS starts a guard again.
    let signals: &[Signal] = if cfg!(windows) {
        &[Signal::Kill]
    } else {
        &[Signal::Kill, Signal::Term]
    };
    for &signal in signals {
        let (old, _) = wait_for("a guard", LONG, || guard(&machine));
        let working = wait_for("a worker", LONG, || worker(&machine)).0;
        end(&old, signal);
        wait_for("the guard to end", BACK, || (!alive(&old)).then_some(()));
        let (new, took) = wait_for("a guard started by the OS", LONG, || {
            guard(&machine).filter(|new| new.pid != old.pid)
        });
        println!("guard ended by {signal:?}: the OS started one again after {took:?}");
        another_pulse(&project, PULSE);
        assert_eq!(worker(&machine), Some(working), "the worker did not go on");
        assert_eq!(guard(&machine), Some(new));
        session_lives(session);
    }

    // The worker dies, then the whole daemon.
    for both in [false, true] {
        let old_guard = wait_for("a guard", LONG, || guard(&machine)).0;
        let old = wait_for("a worker", LONG, || worker(&machine)).0;
        if both {
            end(&old_guard, Signal::Kill);
        }
        end(&old, Signal::Kill);
        let (_, took) = wait_for("a new worker", LONG, || {
            worker(&machine).filter(|new| new.pid != old.pid)
        });
        println!("worker killed (guard too: {both}): back after {took:?}");
        assert!(took <= BACK, "back after {took:?}, more than {BACK:?}");
        another_pulse(&project, PULSE);
        session_lives(session);
    }

    // A replacement needs no service manager in the shell.
    replace_without_a_manager(&mut env, &absent, &project, &machine, &home);
    session_lives(session);
    another_pulse(&project, PULSE);

    // The owner's wishes, as `fgos daemon` makes them.
    let before = wait_for("a worker", LONG, || worker(&machine)).0;
    env.stop_daemon().unwrap();
    assert!(!held(&machine, "fgosd") && held(&machine, "fgosd-guard"));
    env.start_daemon().unwrap();
    env.restart_daemon().unwrap();
    assert_ne!(wait_for("a worker", LONG, || worker(&machine)).0, before);
    session_lives(session);

    // One daemon throughout: two would have pulsed the project twice within the interval.
    let sent = pulses(&project);
    for pair in sent.windows(2) {
        assert!(pair[1] - pair[0] >= 55_000, "two pulses close: {sent:?}");
    }

    let removal = env.uninstall().unwrap();
    assert!(removal.removed && removal.left.is_none(), "{removal:?}");
    assert_eq!(removal.projects, std::slice::from_ref(&project));
    assert_eq!(env.entry.state(&binary), Ok(State::Missing));
    assert!(!binary.exists() && !machine.dir().exists());
    assert!(!held(&machine, "fgosd-guard") && !held(&machine, "fgosd"));
    session_lives(session);
    assert_eq!(
        std::fs::read_to_string(project.join("data")).unwrap(),
        "mine"
    );
    let identity = identity_of(ProcId(session)).unwrap();
    signal_by_identity(&identity, Signal::Kill);
}

fn replace_without_a_manager<'a>(
    env: &mut InstallEnv<'a>,
    absent: Call<'a>,
    project: &Path,
    machine: &Machine,
    home: &Path,
) {
    let call = env.entry.call;
    env.entry.call = absent;
    let newer = release(&home.join("fgosd-ci-built"), &build("b"), Some(&at(2)));
    assert_eq!(env.ensure(project, &newer), Ok(Outcome::Replacing));
    assert_eq!(env.replace(&newer), Ok(Outcome::Replaced));
    env.entry.call = call;
    let digest = support::sha256(&build("b"));
    assert_eq!(machine.read_installed().unwrap().unwrap().digest, digest);
    wait_for("the new worker", LONG, || {
        let status = machine.read_status().ok().flatten()?;
        (status.digest == digest && worker(machine).is_some()).then_some(())
    });
}

/// Criterion of the Windows task: no time limit and neither battery stop, as the OS itself says.
fn read_back_the_task() {
    let out = std::process::Command::new("schtasks")
        .args(["/Query", "/TN", "fgOS\\fgosd", "/XML"])
        .output()
        .unwrap();
    assert!(out.status.success(), "the task cannot be read back");
    let bytes = out.stdout;
    let text: String = if bytes.starts_with(&[0xff, 0xfe]) {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    println!("{text}");
    for wanted in [
        "<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>",
        "<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>",
        "<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>",
    ] {
        assert!(text.contains(wanted), "the task lacks {wanted}");
    }
}
