//! `fgos internal fleet run`: the detached runner of one taken command. It checks the operation against the list
//! again, judges a start again immediately before it runs, runs this release's `session start|stop` with argv built
//! from the named fields, records how it ended and settles the ticket. A runner that dies is never run again.

use super::receive::append;
use super::start;
use fgos_fleet_coordination::declare::{Catalog, Kind};
use fgos_fleet_coordination::judge::{self, Facts, Request, Verdict};
use fgos_fleet_coordination::record::{CallRecord, COMMAND_SETTLED};
use fgos_holder_lock::port::Wait;
use fgos_identity::text::iso_utc_now;
use fgos_run_supervisor::head_request_names::HEAD_ROLE_ENV;
use fgos_run_supervisor::head_ticket;
use serde_json::{json, Value};
use std::path::Path;

#[cfg(unix)]
pub(super) fn spawn(main: &Path, sender: &str, id: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut argv = vec![exe.into_os_string()];
    let dir = main.to_string_lossy();
    for word in [
        "internal", "fleet", "run", "--dir", &dir, "--sender", sender, "--id", id,
    ] {
        argv.push(word.into());
    }
    let log = main.join(".fgos/runtime/fleet/run.log");
    if let Some(parent) = log.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    bound(&log);
    fgos_process::mapped::spawn_detached(&argv, main, &[], &[], Some(&log))
        .map(drop)
        .map_err(|e| e.to_string())
}

/// Keeps the runners' log to two files of about `LOG_BYTES` each.
#[cfg(unix)]
fn bound(log: &Path) {
    if std::fs::metadata(log).is_ok_and(|m| m.len() > LOG_BYTES) {
        let _ = std::fs::rename(log, log.with_extension("log.1"));
    }
}

#[cfg(unix)]
const LOG_BYTES: u64 = 256 * 1024;

#[cfg(not(unix))]
pub(super) fn spawn(_: &Path, _: &str, _: &str) -> Result<(), String> {
    Err("fleet-command-unsupported".to_owned())
}

pub fn main(args: &[String]) -> i32 {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let ["--dir", dir, "--sender", sender, "--id", id] = words[..] else {
        eprintln!("usage: fgos internal fleet run --dir <project> --sender <machine> --id <call>");
        return 2;
    };
    match run(Path::new(dir), sender, id) {
        Ok(()) => 0,
        Err(why) => {
            eprintln!("fgos internal fleet run: {why}");
            1
        }
    }
}

fn run(main: &Path, sender: &str, id: &str) -> Result<(), String> {
    let file = head_ticket::ticket_dir(main, &super::ticket_role(sender))
        .map_err(|r| r.message)?
        .join(format!("{id}.json"));
    let me = fgos_process::facts::self_identity().ok_or("this process cannot be identified")?;
    let ticket = Taking::of(&file)?.record(me.to_record().to_json())?;
    let record: CallRecord =
        serde_json::from_value(ticket["fleet"].clone()).map_err(|e| e.to_string())?;
    let checked = allowed(&record).and_then(|verb| match judged_now(main, &record) {
        None => Ok(verb),
        Some(word) => Err(word),
    });
    let verb = match checked {
        Ok(verb) => verb,
        Err(word) => {
            fail(main, &file, &ticket, word);
            return Ok(());
        }
    };
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let ran = std::process::Command::new(exe)
        .args(start::argv(verb, &record.args))
        .current_dir(main)
        .env_remove(HEAD_ROLE_ENV)
        .stdin(std::process::Stdio::null())
        .output();
    let (exit, stdout, stderr, spawn_error) = match &ran {
        Ok(out) => (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            None,
        ),
        Err(e) => (None, String::new(), String::new(), Some(e.to_string())),
    };
    let done = head_ticket::settle(
        &ticket,
        &ticket["runner"],
        exit,
        &stdout,
        &stderr,
        spawn_error.as_deref(),
        None,
        &iso_utc_now(),
    );
    close(main, &file, &done)
}

/// A runner between judging its ticket and recording itself on it. The keeper cannot close the ticket meanwhile, and
/// a ticket it closed before is not taken.
struct Taking<'a> {
    file: &'a Path,
    ticket: Value,
    _held: std::fs::File,
}

impl<'a> Taking<'a> {
    fn of(file: &'a Path) -> Result<Self, String> {
        let held = super::guard(file, Wait::Ms(super::GUARD_WAIT_MS))
            .map_err(|e| e.to_string())?
            .ok_or("the ticket is held")?;
        let ticket = head_ticket::read_file(file).ok_or("no ticket")?;
        if ticket["state"] != "running" || !ticket["runner"].is_null() {
            return Err("the ticket was run before".to_owned());
        }
        // The ticket already reads as abandoned: a command never runs late.
        if super::never_started(&ticket) {
            return Err("the ticket waited too long for its runner".to_owned());
        }
        Ok(Self {
            file,
            ticket,
            _held: held,
        })
    }

    fn record(mut self, runner: Value) -> Result<Value, String> {
        self.ticket["runner"] = runner;
        head_ticket::write(self.file, &self.ticket, false).map_err(|e| e.to_string())?;
        Ok(self.ticket)
    }
}

/// The sub-verb the command may still run as, else the word it is refused with.
fn allowed(record: &CallRecord) -> Result<&'static str, &'static str> {
    let catalog = Catalog::built_in();
    let operation = catalog.callable(&record.op).ok_or("not-listed")?;
    let fields = operation.args.len() == record.args.len()
        && operation.args.iter().all(|arg| {
            record
                .args
                .get(&arg.name)
                .is_some_and(|value| arg.kind.admits(value))
        });
    if operation.kind != Kind::Command || !fields {
        return Err("bad-fields");
    }
    let verb = start::session_verb(&record.op).ok_or("not-listed")?;
    Ok(verb)
}

/// Why the command may not run now, judged again immediately before it does: the switch, and for a start a hold
/// placed or room taken since the door judged it.
fn judged_now(main: &Path, record: &CallRecord) -> Option<&'static str> {
    let request = Request {
        call_id: record.call_id.clone(),
        sender: record.sender.clone(),
        requested_by: record.requested_by.clone(),
        op: record.op.clone(),
        kind: Kind::Command,
        args: record.args.clone(),
    };
    let facts = Facts {
        project_present: true,
        commands_enabled: super::commands_enabled(),
        claimed: false,
        start: if record.op == judge::START {
            start::facts(main, &record.args)
        } else {
            Default::default()
        },
    };
    match judge::judge(&request, &facts) {
        Verdict::Refuse(refusal) => Some(refusal.word()),
        Verdict::Run | Verdict::Repeat => None,
    }
}

/// Settles a command that did not run, with the word that says why.
pub(super) fn fail(main: &Path, file: &Path, ticket: &Value, word: &str) {
    let mut done = ticket.clone();
    done["state"] = json!("failed");
    done["exit"] = Value::Null;
    done["code"] = json!(word);
    done["endedAt"] = json!(iso_utc_now());
    if let Err(why) = close(main, file, &done) {
        eprintln!("fgos internal fleet run: {why}");
    }
}

fn close(main: &Path, file: &Path, done: &Value) -> Result<(), String> {
    if let Err(why) = record_end(main, done) {
        eprintln!("fgos internal fleet run: fleet record: {why}");
    }
    head_ticket::write(file, done, false).map_err(|e| e.to_string())
}

/// Records how the command of the ticket `done` ended.
fn record_end(main: &Path, done: &Value) -> Result<(), String> {
    let mut record: CallRecord =
        serde_json::from_value(done["fleet"].clone()).map_err(|e| e.to_string())?;
    record.outcome = match (done["state"].as_str(), done["code"].as_str()) {
        (Some("done"), _) => "done".to_owned(),
        (_, Some(code)) => format!("failed:{code}"),
        _ => "failed".to_owned(),
    };
    append(main, COMMAND_SETTLED, &record).map(|_| ())
}

/// Records the end of a command whose ticket `closed` the keeper is about to write. A ticket that never got its
/// command record has none to give.
pub(super) fn record_closed(closed: &Value) -> Result<(), String> {
    let Some(main) = closed["cwd"].as_str() else {
        return Ok(());
    };
    if closed["fleet"].is_null() {
        return Ok(());
    }
    record_end(Path::new(main), closed)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use fgos_run_supervisor::head_request::Settled;
    use std::path::PathBuf;

    fn command_ticket(tag: &str) -> PathBuf {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fleet-take-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let file = root.join("c-1.json");
        let ticket = json!({ "id": "c-1", "verb": "fleet-command session stop", "state": "running",
            "runner": null, "startedAt": iso_utc_now() });
        head_ticket::write(&file, &ticket, true).unwrap();
        file
    }

    /// The same ticket once the grace for its runner has passed.
    fn aged(file: &Path) -> Value {
        let mut ticket = head_ticket::read_file(file).unwrap();
        ticket["startedAt"] = json!("2026-01-01T00:00:00Z");
        head_ticket::write(file, &ticket, false).unwrap();
        assert!(super::super::never_started(&ticket));
        ticket
    }

    fn settle(file: &Path, seen: &Value) -> Settled {
        super::super::settle_gone(file, seen).unwrap()
    }

    // No other test stops a runner between its check and its write.
    #[test]
    fn a_runner_taking_a_ticket_and_the_keeper_closing_it_never_both_happen() {
        // The runner checks in time, pauses, and the grace passes: the keeper leaves the ticket to it.
        let first = command_ticket("runner-first");
        let taking = Taking::of(&first).unwrap();
        let seen = aged(&first);
        assert!(matches!(settle(&first, &seen), Settled::Changed));
        taking.record(json!({ "pid": 7 })).unwrap();
        // A look from before the runner recorded itself closes nothing either.
        assert!(matches!(settle(&first, &seen), Settled::Changed));
        assert_eq!(head_ticket::read_file(&first).unwrap()["state"], "running");

        // The keeper closes first: a runner that comes later takes nothing and writes nothing.
        let second = command_ticket("keeper-first");
        let seen = aged(&second);
        assert!(matches!(settle(&second, &seen), Settled::Stored(None)));
        let closed = head_ticket::read_file(&second).unwrap();
        assert!(Taking::of(&second).is_err());
        assert_eq!(head_ticket::read_file(&second).unwrap(), closed);
        for file in [first, second] {
            let _ = std::fs::remove_dir_all(file.parent().unwrap());
        }
    }

    // No other test makes the record fail while the keeper closes a ticket.
    #[test]
    fn a_ticket_whose_end_cannot_be_recorded_stays_running_for_the_next_look() {
        let file = command_ticket("unrecorded");
        let ticket = aged(&file);
        let closing = |record: &dyn Fn(&Value) -> Result<(), String>| {
            super::super::settle_gone_recording(&file, &ticket, record)
        };
        assert!(closing(&|_| Err("store unwritable".to_owned())).is_err());
        assert_eq!(head_ticket::read_file(&file).unwrap()["state"], "running");
        // The next look records the end the ticket is about to get, and only then closes it.
        let recorded = std::cell::RefCell::new(Value::Null);
        let settled = closing(&|closed| {
            assert_eq!(head_ticket::read_file(&file).unwrap()["state"], "running");
            *recorded.borrow_mut() = closed.clone();
            Ok(())
        });
        assert!(matches!(settled.unwrap(), Settled::Stored(None)));
        assert_eq!(recorded.into_inner()["code"], head_ticket::RUNNER_GONE);
        assert_eq!(head_ticket::read_file(&file).unwrap()["state"], "failed");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }
}
