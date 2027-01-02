//! `fgos internal fleet run`: the detached runner of one taken command. It checks the operation against the list
//! again, judges a start again immediately before it runs, runs this release's `session start|stop` with argv built
//! from the named fields, records how it ended and settles the ticket. A runner that dies is never run again.

use super::receive::append;
use super::start;
use fgos_fleet_coordination::declare::{Catalog, Kind};
use fgos_fleet_coordination::judge::{self, Facts, Request, Verdict};
use fgos_fleet_coordination::record::{CallRecord, COMMAND_SETTLED};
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
    fgos_process::mapped::spawn_detached(&argv, main, &[], &[], Some(&log))
        .map(drop)
        .map_err(|e| e.to_string())
}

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
    let mut ticket = head_ticket::read_file(&file).ok_or("no ticket")?;
    if ticket["state"] != "running" || !ticket["runner"].is_null() {
        return Err("the ticket was run before".to_owned());
    }
    // The ticket already reads as abandoned: a command never runs late.
    if super::never_started(&ticket) {
        return Err("the ticket waited too long for its runner".to_owned());
    }
    let me = fgos_process::facts::self_identity().ok_or("this process cannot be identified")?;
    ticket["runner"] = me.to_record().to_json();
    head_ticket::write(&file, &ticket, false).map_err(|e| e.to_string())?;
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
    let mut record: CallRecord =
        serde_json::from_value(done["fleet"].clone()).map_err(|e| e.to_string())?;
    record.outcome = match (done["state"].as_str(), done["code"].as_str()) {
        (Some("done"), _) => "done".to_owned(),
        (_, Some(code)) => format!("failed:{code}"),
        _ => "failed".to_owned(),
    };
    if let Err(why) = append(main, COMMAND_SETTLED, &record) {
        eprintln!("fgos internal fleet run: fleet record: {why}");
    }
    head_ticket::write(file, done, false).map_err(|e| e.to_string())
}
