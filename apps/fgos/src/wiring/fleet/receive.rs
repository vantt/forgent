//! `deliver` of `fleet-query` and `fleet-command`: a body with `answer` is a reply to a call of this checkout, any
//! other a request.
//! Every request ends with one final line, `done` or `refused` with this door's own word in `code`.

use crate::wiring::store_host;
use fgos_fleet_coordination::declare::{is_id, Catalog, Kind};
use fgos_fleet_coordination::judge::{self, Facts, Request, Verdict};
use fgos_fleet_coordination::record::{CallRecord, LEDGER, QUERY_REFUSED};
use fgos_identity::text::iso_utc_now;
use fgos_message_bus::item::{Answer, Item, Refusal, Reply};
use fgos_store_core::ports::ledger::{EventInput, Ledger};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

/// How long a reply waits for its asker to note the call: the bus can answer before `fleet ask` has written it.
const PENDING_WAIT: Duration = Duration::from_millis(1000);

pub fn deliver(channel: &str, dir: &Path, items: &[&Item], emit: &mut dyn FnMut(Reply)) {
    // A head or a session never speaks for another machine: the bus runs this door with neither.
    let under_agent = std::env::var_os(fgos_run_supervisor::head_request_names::HEAD_ROLE_ENV)
        .is_some()
        || fgos_identity::resolve::env_identity(&|key| std::env::var(key).ok()).is_some();
    for item in items {
        if under_agent {
            emit(Answer::refusal(&item.id, Refusal::NotReady).into());
        } else if judge::is_reply(&item.body) {
            emit(keep_reply(dir, item).into());
        } else if channel == "fleet-command" {
            super::command::deliver(dir, item, emit);
        } else {
            answer(dir, item, emit);
        }
    }
}

pub(super) fn line(id: &str, word: &str, code: Option<&str>, body: Option<Value>) -> Reply {
    Reply {
        answer: Answer {
            id: id.to_owned(),
            answer: word.to_owned(),
            code: code.map(str::to_owned),
        },
        body,
    }
}

fn answer(dir: &Path, item: &Item, emit: &mut dyn FnMut(Reply)) {
    let sender = item.from.as_deref().unwrap_or_default();
    let catalog = Catalog::built_in();
    let admitted = judge::admit(
        &catalog,
        Kind::Query,
        &item.id,
        sender,
        &item.body,
        fgos_identity::machine::valid_machine_id,
    );
    let state = fgos_holder_lock::state_root().0;
    let project_present = fgos_identity::project::project_info(&state, dir).is_ok();
    let refusal = match &admitted {
        Err(refusal) => Some(*refusal),
        Ok(request) => match judge::judge(
            request,
            &Facts {
                project_present,
                ..Facts::default()
            },
        ) {
            Verdict::Refuse(refusal) => Some(refusal),
            Verdict::Run | Verdict::Repeat => None,
        },
    };
    if let Some(refusal) = refusal {
        record_refusal(dir, &state, item, admitted.ok(), refusal.word());
        emit(line(&item.id, "refused", Some(refusal.word()), None));
        return;
    }
    let parts = admitted
        .as_ref()
        .ok()
        .and_then(|request| parts(&catalog, dir, &state, request));
    match parts {
        Some(parts) => {
            for part in parts {
                emit(line(&item.id, "part", None, Some(part)));
            }
            emit(line(&item.id, "done", None, None));
        }
        None => emit(Answer::refusal(&item.id, Refusal::NotReady).into()),
    }
}

/// The bodies that answer an admitted query; `None` when this process cannot answer it now.
fn parts(catalog: &Catalog, dir: &Path, state: &Path, request: &Request) -> Option<Vec<Value>> {
    use super::queries;
    Some(match request.op.as_str() {
        "distribution.running-builds" => {
            super::builds::running_builds(&fgos_process::facts::account_home()?, state)
        }
        "config.effective" => queries::settings(dir, catalog.callable(&request.op)?),
        "session-host.sessions" => queries::sessions(dir),
        "session-host.ticket" => {
            let id = request.args.get("id")?;
            // Another clone of the project may have taken the command: its ticket is in that checkout.
            let taken = super::claims::read(state, &request.sender, id).map(|claim| claim.checkout);
            queries::ticket(taken.as_deref().unwrap_or(dir), &request.sender, id)
        }
        "supervision.room" => queries::room(dir),
        "supervision.open-plans" => queries::open_plans(dir),
        _ => return None,
    })
}

/// One `query-refused` event. A checkout with no readable Store records nothing; the query stays refused.
fn record_refusal(dir: &Path, state: &Path, item: &Item, request: Option<Request>, word: &str) {
    let record = refused_record(state, item, request, word);
    if let Err(why) = append(dir, QUERY_REFUSED, &record) {
        eprintln!("fgos internal message-bus deliver: fleet record: {why}");
    }
}

/// The record of a refused call.
pub(super) fn refused_record(
    state: &Path,
    item: &Item,
    request: Option<Request>,
    word: &str,
) -> CallRecord {
    let mut record = CallRecord {
        call_id: item.id.clone(),
        sender: item.from.clone().unwrap_or_default(),
        receiver: fgos_identity::machine::read(state).unwrap_or_default(),
        outcome: word.to_owned(),
        ..CallRecord::default()
    };
    // A request that failed admission names nothing that can be trusted into the record.
    if let Some(request) = request {
        record.requested_by = request.requested_by;
        record.op = request.op;
        record.args = request.args;
    }
    record
}

/// Appends one record event; `false` when the checkout has no Store.
pub(super) fn append(dir: &Path, event_type: &str, record: &CallRecord) -> Result<bool, String> {
    let written = store_host::ledger(dir, LEDGER, "fgos").and_then(|ledger| {
        let Some(mut ledger) = ledger else {
            return Ok(false);
        };
        ledger
            .append(&[EventInput {
                event_type: event_type.to_owned(),
                schema_version: 1,
                payload: json!(record),
                ts: iso_utc_now(),
            }])
            .map(|_| true)
    });
    written.map_err(|why| why.to_string())
}

/// Keeps one reply item of a call this checkout has pending with the machine the item came from.
fn keep_reply(dir: &Path, item: &Item) -> Answer {
    let refused = || Answer::refusal(&item.id, Refusal::NotReady);
    let Some(call) = item.body["id"].as_str().filter(|id| is_id(id)) else {
        return refused();
    };
    let call_dir = super::replies(dir).join(call);
    let pending = call_dir.join("pending.json");
    let started = std::time::Instant::now();
    while !pending.is_file() && started.elapsed() < PENDING_WAIT {
        std::thread::sleep(Duration::from_millis(20));
    }
    let asked = std::fs::read(&pending)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    // A refusal the bus states itself may name no machine.
    let from = item.from.as_deref().unwrap_or_default();
    let ours = asked.is_some_and(|asked| {
        asked["machine"] == from || (from.is_empty() && item.body["seq"].is_null())
    });
    if !ours {
        return refused();
    }
    let name = item.body["seq"]
        .as_u64()
        .map_or_else(|| "final.json".to_owned(), |seq| format!("{seq}.json"));
    match fgos_durable_file::replace_unsynced(&call_dir, &name, item.body.to_string().as_bytes()) {
        Ok(_) => Answer {
            id: item.id.clone(),
            answer: "done".to_owned(),
            code: None,
        },
        Err(_) => refused(),
    }
}
