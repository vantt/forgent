//! One command another machine sent: Store, judgement, claim, record, then a ticket and its detached runner. The
//! reply says the command was taken; it then runs to its end whatever happens to the delivery, and is read by its
//! ticket, whose id is the call id.

use super::receive::{append, line, refused_record};
use super::{claims, queries, start};
use crate::wiring::store_host;
use fgos_fleet_coordination::declare::{Catalog, Kind};
use fgos_fleet_coordination::judge::{self, Facts, Refusal, Request, Verdict};
use fgos_fleet_coordination::record::{
    CallRecord, COMMAND_ACCEPTED, COMMAND_REFUSED, COMMAND_SETTLED, LEDGER,
};
use fgos_holder_lock::port::Wait;
use fgos_identity::text::iso_utc_now;
use fgos_message_bus::item::{self, Answer, Item, Reply};
use fgos_run_supervisor::head_ticket;
use serde_json::{json, Value};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn deliver(dir: &Path, item: &Item, emit: &mut dyn FnMut(Reply)) {
    let not_ready = || Reply::from(Answer::refusal(&item.id, item::Refusal::NotReady));
    // A clone with no readable Store claims nothing, so another clone can still take the call.
    let main = fgos_git::main_checkout_root(dir).ok().flatten();
    let store = store_host::ledger(dir, LEDGER, "fgos").ok().flatten();
    let (Some(main), Some(_)) = (main, store) else {
        emit(not_ready());
        return;
    };
    let state = fgos_holder_lock::state_root().0;
    let admitted = judge::admit(
        &Catalog::built_in(),
        Kind::Command,
        &item.id,
        item.from.as_deref().unwrap_or_default(),
        &item.body,
        fgos_identity::machine::valid_machine_id,
    );
    let request = match admitted {
        Ok(request) => request,
        Err(refusal) => return refuse(dir, &state, item, None, refusal, emit),
    };
    let claimed = claims::read(&state, &request.sender, &request.call_id).is_some();
    // The bus stamps the deadline on this machine's clock: a command never runs late. One already claimed runs
    // nothing however late it comes again, and is answered its ticket.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(u64::MAX, |d| {
            u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
        });
    if !claimed && item.deadline_ms <= now {
        return refuse(dir, &state, item, Some(request), Refusal::Expired, emit);
    }
    let enabled = super::commands_enabled();
    let facts = Facts {
        project_present: fgos_identity::project::project_info(&state, dir).is_ok(),
        commands_enabled: enabled,
        claimed,
        start: if enabled && !claimed && request.op == judge::START {
            start::facts(&main, &request.args)
        } else {
            Default::default()
        },
    };
    match judge::judge(&request, &facts) {
        Verdict::Refuse(refusal) => refuse(dir, &state, item, Some(request), refusal, emit),
        Verdict::Repeat => repeat(&state, &request, emit),
        Verdict::Run => match claims::take(&state, &request.sender, &request.call_id, &main) {
            Ok(true) => match accept(&main, &state, &request) {
                Ok(outcome) => taken(&request.call_id, &request.call_id, outcome, emit),
                Err(why) => {
                    eprintln!("fgos internal message-bus deliver: fleet command: {why}");
                    claims::give_back(&state, &request.sender, &request.call_id);
                    emit(not_ready());
                }
            },
            Ok(false) => repeat(&state, &request, emit),
            Err(why) => {
                eprintln!("fgos internal message-bus deliver: fleet claim: {why}");
                emit(not_ready());
            }
        },
    }
}

fn taken(call: &str, ticket: &str, outcome: &str, emit: &mut dyn FnMut(Reply)) {
    let body = json!({ "ticket": ticket, "outcome": outcome });
    emit(line(call, "part", None, Some(body)));
    emit(line(call, "done", None, None));
}

/// A command claimed before: its ticket is answered and nothing runs.
fn repeat(state: &Path, request: &Request, emit: &mut dyn FnMut(Reply)) {
    let held = claims::read(state, &request.sender, &request.call_id).map(|claim| claim.checkout);
    let outcome = held.map_or(Value::Null, |checkout| {
        queries::ticket(&checkout, &request.sender, &request.call_id)
            .first()
            .map_or(Value::Null, |ticket| ticket["state"].clone())
    });
    let outcome = outcome.as_str().unwrap_or("unknown");
    taken(&request.call_id, &request.call_id, outcome, emit);
}

fn refuse(
    dir: &Path,
    state: &Path,
    item: &Item,
    request: Option<Request>,
    refusal: Refusal,
    emit: &mut dyn FnMut(Reply),
) {
    let record = refused_record(state, item, request, refusal.word());
    if let Err(why) = append(dir, COMMAND_REFUSED, &record) {
        eprintln!("fgos internal message-bus deliver: fleet record: {why}");
    }
    emit(line(&item.id, "refused", Some(refusal.word()), None));
}

/// Records the command and hands it to its detached runner, answering its outcome so far. `Err` only while nothing is
/// recorded, so the call may be taken again; a command recorded as accepted keeps its claim whatever follows.
fn accept(main: &Path, state: &Path, request: &Request) -> Result<&'static str, String> {
    let record = CallRecord {
        call_id: request.call_id.clone(),
        sender: request.sender.clone(),
        receiver: fgos_identity::machine::read(state).unwrap_or_default(),
        requested_by: request.requested_by.clone(),
        op: request.op.clone(),
        args: request.args.clone(),
        outcome: "accepted".to_owned(),
        ticket: Some(request.call_id.clone()),
    };
    if !append(main, COMMAND_ACCEPTED, &record)? {
        return Err("the checkout has no Store".to_owned());
    }
    // A command recorded as accepted that could not be handed over is recorded as ended too.
    let Err(why) = hand_over(main, request, &record) else {
        return Ok("accepted");
    };
    eprintln!("fgos internal message-bus deliver: fleet command: {why}");
    let failed = CallRecord {
        outcome: "failed:no-ticket".to_owned(),
        ..record
    };
    if let Err(why) = append(main, COMMAND_SETTLED, &failed) {
        eprintln!("fgos internal message-bus deliver: fleet record: {why}");
    }
    Ok("failed:no-ticket")
}

/// The ticket of an accepted command and its detached runner. `Err` only while nothing has run.
fn hand_over(main: &Path, request: &Request, record: &CallRecord) -> Result<(), String> {
    let role = super::ticket_role(&request.sender);
    let verb = super::start::session_verb(&request.op).ok_or("not a session command")?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let argv = super::start::argv(verb, &request.args);
    claims::drop_old_tickets(main);
    let place = head_ticket::ticket_dir(main, &role)
        .map_err(|r| r.message)?
        .join(format!("{}.json", request.call_id));
    // Held until the record is on the ticket, so the keeper never closes it half written.
    let held = super::guard(&place, Wait::Ms(super::GUARD_WAIT_MS))
        .map_err(|e| e.to_string())?
        .ok_or("the ticket is held")?;
    let (file, mut ticket) = head_ticket::create(
        main,
        &role,
        &request.call_id,
        &format!("{}session {verb}", super::TICKET_VERB),
        &argv,
        &exe.to_string_lossy(),
        &iso_utc_now(),
    )
    .map_err(|r| format!("{}: {}", r.code, r.message))?;
    ticket["fleet"] = json!(record);
    head_ticket::write(&file, &ticket, false).map_err(|e| e.to_string())?;
    drop(held);
    if let Err(why) = super::runner::spawn(main, &request.sender, &request.call_id) {
        // The command was recorded as accepted, so it ends as a settled one, not as one never taken.
        eprintln!("fgos internal message-bus deliver: fleet runner: {why}");
        super::runner::fail(main, &file, &ticket, "runner-not-started");
    }
    Ok(())
}
