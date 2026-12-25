//! The real binary keeping a stand-in part: what happens to a part never delays a pulse, and no part outlives
//! the worker that was to keep it.

mod support;

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use fgos_fgosd::files::{PartStatus, Wish};
use support::{alive, kill, put, wait_for, Account, STAND_IN};

const WITHIN: Duration = Duration::from_secs(10);

fn program(account: &Account) -> PathBuf {
    account
        .binary
        .with_file_name(format!("fgos-message-bus{}", std::env::consts::EXE_SUFFIX))
}

fn part_is(account: &Account, what: &str, is: impl Fn(&PartStatus) -> bool) -> PartStatus {
    wait_for(what, WITHIN, || {
        account.status()?.parts.remove("message-bus").filter(&is)
    })
}

fn ready(account: &Account, other_than: u32) -> u32 {
    let part = part_is(account, "a part that is up", |part| {
        part.state == "ready" && part.process.as_ref().is_some_and(|p| p.pid != other_than)
    });
    part.process.unwrap().pid
}

fn gone(pid: u32) {
    wait_for("the part to be gone", WITHIN, || {
        alive(pid).is_none().then_some(())
    });
}

fn mode(account: &Account, mode: &str) {
    std::fs::create_dir_all(account.machine.dir()).unwrap();
    std::fs::write(account.machine.dir().join("part-mode"), mode).unwrap();
}

/// A project listed now is pulsed at once.
fn pulses_on_time(account: &Account, project: &str) {
    account.project(project, 'a');
    wait_for("a pulse beside the part", Duration::from_secs(5), || {
        (!account.sent(project).is_empty()).then_some(())
    });
}

#[test]
fn a_part_whose_file_is_missing_starts_once_it_is_there_and_a_killed_one_is_made_good() {
    let mut account = Account::new("part-back");
    account.start_guard();
    let missing = part_is(&account, "the part reported missing", |part| {
        part.state == "missing"
    });
    assert!(missing.reason.is_some() && missing.process.is_none());
    pulses_on_time(&account, "one");

    put(STAND_IN.as_ref(), &program(&account));
    let first = ready(&account, 0);
    kill(first);
    ready(&account, first);
    let part = part_is(&account, "the death recorded", |part| part.restarts == 1);
    assert!(part.last_death.is_some() && part.last_death_at.is_some());

    account.want(Wish::Stop);
    let last = ready_pid(&account);
    gone(last);
}

fn ready_pid(account: &Account) -> u32 {
    account.status().unwrap().parts["message-bus"]
        .process
        .as_ref()
        .map_or(0, |p| p.pid)
}

#[test]
fn a_part_that_dies_at_once_is_retried_with_waits_and_holds_nothing_up() {
    let mut account = Account::new("part-dies");
    put(STAND_IN.as_ref(), &program(&account));
    mode(&account, "die");
    account.start_guard();
    pulses_on_time(&account, "one");
    let part = part_is(&account, "three restarts", |part| {
        part.restarts >= 3 && part.state == "waiting"
    });
    assert_eq!(part.reason.as_deref(), Some("the stand-in part dies"));
    pulses_on_time(&account, "two");
}

#[test]
fn a_part_that_will_not_stop_is_ended_after_five_seconds_and_outlives_no_worker() {
    let mut account = Account::new("part-stubborn");
    put(STAND_IN.as_ref(), &program(&account));
    mode(&account, "stubborn");
    account.start_guard();
    let first = ready(&account, 0);

    // A replaced file asks the running part to stop.
    let other = account.home.join("other-part");
    put(STAND_IN.as_ref(), &other);
    std::fs::OpenOptions::new()
        .append(true)
        .open(&other)
        .unwrap()
        .write_all(b"another build")
        .unwrap();
    let asked = Instant::now();
    put(&other, &program(&account));
    part_is(&account, "the part asked to stop", |part| {
        part.state == "stopping"
    });
    pulses_on_time(&account, "one");
    let second = ready(&account, first);
    assert!(asked.elapsed() >= Duration::from_secs(5), "ended too soon");
    assert!(alive(first).is_none());

    // The worker dies without asking: the next one ends what it left.
    let worker = account.worker(0);
    kill(worker);
    let third = ready(&account, second);
    assert!(alive(second).is_none());

    account.want(Wish::Stop);
    gone(third);
}
