//! The real binary under the things that happen to a daemon: deaths, a second instance, stop and start, and a
//! replaced file. The test plays the OS entry by starting the guard itself.

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use fgos_fgosd::files::Wish;
use support::{alive, kill, put, wait_for, Account, STAND_IN};

const WITHIN: Duration = Duration::from_secs(10);

/// A session started by a pulse of `project`.
fn session(account: &Account, project: &Path) -> u32 {
    wait_for("a session started by a pulse", WITHIN, || {
        let pid = std::fs::read_to_string(project.join("session"))
            .ok()?
            .parse()
            .ok()?;
        assert!(account.status().is_some());
        Some(pid)
    })
}

fn with_session(name: &str) -> (Account, PathBuf) {
    let account = Account::new(name);
    let project = account.project("one", 'a');
    std::fs::write(project.join("start-session"), "").unwrap();
    (account, project)
}

#[test]
fn a_killed_worker_or_guard_is_made_good_and_the_session_of_a_pulse_lives_on() {
    let (mut account, project) = with_session("death");
    let guard = account.start_guard();
    let first = account.worker(0);
    let session = session(&account, &project);

    kill(first);
    let second = account.worker(first);
    assert!(account.guard_runs(guard));
    let view = wait_for("the death recorded", WITHIN, || {
        account
            .machine
            .read_guard()
            .ok()
            .flatten()
            .filter(|view| view.restarts == 1)
    });
    assert!(view.last_death.is_some());

    // The guard alone dies: the worker goes on, and the guard the OS starts again leaves it alone.
    account.kill_guard(guard);
    let next = account.start_guard();
    let turns = account.status().unwrap().turns;
    wait_for("the orphan to go on", WITHIN, || {
        account.status().filter(|status| status.turns > turns + 1)
    });
    assert_eq!(account.status().unwrap().worker.unwrap().pid, second);

    // Then the orphan dies too.
    kill(second);
    account.worker(second);
    assert!(account.guard_runs(next));
    assert!(alive(session).is_some(), "the session of a pulse was ended");
}

#[test]
fn a_second_instance_ends_and_sends_no_pulse() {
    let mut account = Account::new("second");
    account.project("one", 'a');
    let guard = account.start_guard();
    let worker = account.worker(0);
    wait_for("the first pulse", WITHIN, || {
        (account.sent("one").len() == 1).then_some(())
    });

    let worker_again = account.command(&["run"]).status().unwrap();
    assert_eq!(worker_again.code(), Some(90));
    let guard_again = account.command(&["guard"]).status().unwrap();
    assert_eq!(guard_again.code(), Some(90));

    assert!(account.guard_runs(guard));
    assert_eq!(account.status().unwrap().worker.unwrap().pid, worker);
    assert_eq!(account.sent("one").len(), 1);
}

#[test]
fn stop_keeps_the_guard_waiting_start_brings_the_worker_back_and_uninstall_ends_both() {
    let (mut account, project) = with_session("stop");
    let guard = account.start_guard();
    let first = account.worker(0);
    let session = session(&account, &project);

    account.want(Wish::Stop);
    wait_for("the worker to end", WITHIN, || {
        alive(first).is_none().then_some(())
    });
    std::thread::sleep(Duration::from_secs(3));
    assert!(account.guard_runs(guard));
    assert_eq!(account.status().unwrap().worker.unwrap().pid, first);

    account.want(Wish::Run);
    let second = account.worker(first);

    account.want(Wish::Uninstall);
    wait_for("both to end", WITHIN, || {
        (!account.guard_runs(guard) && alive(second).is_none()).then_some(())
    });
    assert!(alive(session).is_some(), "the session of a pulse was ended");
}

/// A different file that runs as `fgosd` does.
fn another_good_binary(account: &Account) -> PathBuf {
    let next = account.home.join("next");
    put(&account.binary, &next);
    if cfg!(target_os = "macos") {
        // A Mach-O takes no appended bytes; a new ad-hoc signature changes them as well.
        let signed = std::process::Command::new("codesign")
            .args(["-f", "-s", "-", "-i", "fgosd-next"])
            .arg(&next)
            .status()
            .unwrap();
        assert!(signed.success());
    } else {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&next)
            .unwrap();
        file.write_all(b"next").unwrap();
    }
    next
}

#[test]
fn a_stopped_guard_becomes_a_replaced_file_without_starting_a_worker() {
    let mut account = Account::new("stopped");
    account.project("one", 'a');
    account.start_guard();
    let worker = account.worker(0);
    let old = account.status().unwrap().digest;
    let next = another_good_binary(&account);
    account.want(Wish::Stop);
    wait_for("the worker to end", WITHIN, || {
        alive(worker).is_none().then_some(())
    });

    put(&account.binary, &account.previous());
    put(&next, &account.binary);
    wait_for("the guard to become the new file", WITHIN, || {
        let view = account.machine.read_guard().ok().flatten();
        view.filter(|view| view.digest != old)
    });
    assert_eq!(account.status().unwrap().worker.unwrap().pid, worker);
}

#[test]
fn a_replaced_file_is_taken_over_once_its_worker_is_up() {
    let (mut account, project) = with_session("good");
    let guard = account.start_guard();
    let first = account.worker(0);
    let session = session(&account, &project);
    let old = account.status().unwrap().digest;
    let next = another_good_binary(&account);

    put(&account.binary, &account.previous());
    put(&next, &account.binary);
    let view = wait_for(
        "the guard to become the new file",
        Duration::from_secs(30),
        || {
            account
                .machine
                .read_guard()
                .ok()
                .flatten()
                .filter(|view| view.digest != old)
        },
    );
    wait_for("a worker of the new file", WITHIN, || {
        account.status().filter(|status| {
            status.digest == view.digest
                && status
                    .worker
                    .as_ref()
                    .is_some_and(|w| w.pid != first && alive(w.pid).is_some())
        })
    });
    if cfg!(unix) {
        assert_eq!(
            view.process.pid, guard,
            "the guard became the file in place"
        );
        assert!(account.guard_runs(guard));
    }
    assert!(alive(session).is_some(), "the session of a pulse was ended");
}

/// Replace the binary by `bad`: the previous file must pulse again, under the guard that was there.
fn put_back(name: &str, bad: impl Fn(&Account) -> PathBuf) {
    let (mut account, project) = with_session(name);
    let guard = account.start_guard();
    let first = account.worker(0);
    let session = session(&account, &project);
    let old = account.status().unwrap().digest;
    let bad = bad(&account);

    put(&account.binary, &account.previous());
    put(&bad, &account.binary);
    wait_for("the old worker to end", Duration::from_secs(30), || {
        alive(first).is_none().then_some(())
    });
    let worker = wait_for(
        "the previous file to pulse again",
        Duration::from_secs(45),
        || {
            let worker = account.status()?.worker?.pid;
            (worker != first && alive(worker).is_some()).then_some(worker)
        },
    );
    assert_eq!(account.status().unwrap().digest, old);
    // It stays: the bad file is remembered.
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!(account.status().unwrap().worker.unwrap().pid, worker);
    assert!(account.guard_runs(guard));
    assert!(alive(session).is_some(), "the session of a pulse was ended");
}

#[test]
fn a_file_that_cannot_run_leaves_the_previous_one_pulsing() {
    put_back("cannot-run", |account| {
        let garbage = account.home.join("garbage");
        std::fs::write(&garbage, b"not a program").unwrap();
        garbage
    });
}

#[test]
fn a_file_whose_worker_dies_leaves_the_previous_one_pulsing() {
    put_back("dies", |_| PathBuf::from(STAND_IN));
}
