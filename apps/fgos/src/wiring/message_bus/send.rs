//! What this machine tells the owner's other machines: `main-moved` after a land, `question-answered` once an
//! answer's event is pushed, and on every heartbeat its bridge record and presence. Every one of these also travels
//! through git, so nothing here ever fails the act that sends it, and while no bus runs nothing is written.

use crate::wiring::identity_log::{events_remote, sync_events, StoreLogDoor};
use fgos_fgosd::files::Machine;
use fgos_holder_lock::port::{probe, Probe, Resource};
use fgos_identity::bridge::{self, Endpoint};
use fgos_identity::pins::{self, PinState};
use fgos_identity::shared::{self, EntryLog};
use fgos_identity::{live, machine};
use fgos_message_bus::outbox::{self, Outbox};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The first wait before events are fetched for a machine that cannot be heard, and the longest one.
const REFETCH_FIRST_SECS: u64 = 5 * 60;
const REFETCH_MAX_SECS: u64 = 60 * 60;

/// A lock of the bus. They are under the account's own home, whatever the state root says: one account runs one bus.
fn bus_lock(home: &Path, name: &str) -> PathBuf {
    Machine::of_home(home)
        .lock_root()
        .join(format!("{name}.lock"))
}

pub(crate) fn held(home: &Path, name: &str) -> bool {
    let lock = Resource::new(name, bus_lock(home, name));
    matches!(probe(&lock), Ok(Probe::Held))
}

fn now() -> std::time::Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

/// Writes one event into `main`'s outbox when a bus accepts items.
fn submit(home: &Path, main: &Path, name: &str, body: Value) {
    let now_ms = u64::try_from(now().as_millis()).unwrap_or(u64::MAX);
    let lock = bus_lock(home, "message-bus-open");
    // Every refusal is an answer to ignore: git carries what was sent.
    let _ = outbox::submit_event(
        &lock,
        &Outbox::of_checkout(main),
        super::declared::declared(),
        (name, None),
        outbox::Route::default(),
        body,
        now_ms,
    );
}

/// Says the notice `kind` to every usable peer.
pub fn notify(main: &Path, kind: &str) {
    if let Some(home) = fgos_process::facts::account_home() {
        submit(&home, main, notice_name(kind), json!({ "kind": kind }));
    }
}

/// The declared name of a notice; `kind` is what an older machine reads in the body.
fn notice_name(kind: &str) -> &'static str {
    match kind {
        "main-moved" => super::declared::MAIN_MOVED,
        "question-answered" => super::declared::QUESTION_ANSWERED,
        _ => "",
    }
}

/// After an answer is recorded: a detached child pushes it and then says `question-answered`, so the verb does not
/// wait.
pub fn announce_answer(checkout: &Path) {
    let accepting =
        fgos_process::facts::account_home().is_some_and(|home| held(&home, "message-bus-open"));
    if !accepting {
        return;
    }
    let Ok(Some(main)) = fgos_git::main_checkout_root(checkout) else {
        return;
    };
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let argv = [
        exe.into_os_string(),
        "internal".into(),
        "message-bus".into(),
        "announce".into(),
        "--dir".into(),
        main.clone().into(),
    ];
    // A child that cannot start loses only the notice.
    let _ = fgos_process::spawn_detached(&argv, &main, &[], &[], None);
}

/// The child of [`announce_answer`].
pub(super) fn announce(main: &Path) {
    let pushed = events_remote(main)
        .map_err(|r| format!("{}: {}", r.reason, r.detail))
        .and_then(|remote| sync_events(main, &remote, false, false));
    match pushed {
        Ok(true) => notify(main, "question-answered"),
        Ok(false) => {}
        Err(why) => eprintln!("fgos internal message-bus announce: {why}"),
    }
}

/// The bus's part of `presence heartbeat`, on every run.
pub fn on_heartbeat(main: &Path) {
    let Some(home) = fgos_process::facts::account_home() else {
        return;
    };
    let state = fgos_holder_lock::state_root().0;
    if let Err(why) = beat(&home, &state, main) {
        eprintln!("presence heartbeat: message-bus: {why}");
    }
}

fn beat(home: &Path, state: &Path, main: &Path) -> Result<(), String> {
    let enabled = || {
        fgos_config::provider::effective_value(main, "messageBus.enabled")
            .ok()
            .flatten()
            == Some(Value::Bool(true))
    };
    if !held(home, "message-bus") || !enabled() {
        return Ok(());
    }
    // What the bus says it is reached at; no file, no network of its own yet.
    let Ok(bytes) = std::fs::read(state.join("message-bus").join("endpoint.json")) else {
        return Ok(());
    };
    let endpoint: Endpoint =
        serde_json::from_slice(&bytes).map_err(|e| format!("endpoint.json: {e}"))?;
    let why = |r: fgos_identity::Refusal| format!("{}: {}", r.reason, r.detail);
    let Some(main) = fgos_git::main_checkout_root(main).map_err(|e| e.cause)? else {
        return Ok(());
    };
    let project = fgos_identity::project::project_info(state, &main)
        .map_err(why)?
        .id;
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    let Some(log) = StoreLogDoor
        .open_stream(&main, &writer, shared::STREAM)
        .map_err(why)?
    else {
        return Ok(());
    };
    let remote = events_remote(&main).map_err(why)?;
    exchange_records(
        state,
        &project,
        log.as_ref(),
        &endpoint,
        now().as_secs(),
        &|push| sync_events(&main, &remote, !push, false).map(|_| ()),
    );
    submit(
        home,
        &main,
        super::declared::PRESENCE,
        status_body(state, &main)?,
    );
    Ok(())
}

/// What presence already says of this machine.
fn status_body(state: &Path, main: &Path) -> Result<Value, String> {
    let handle = fgos_identity::current::machine_info(state)
        .map_err(|r| format!("{}: {}", r.reason, r.detail))?
        .handle;
    // One boot is one run: within it this machine's clock orders what it sent.
    let run = fgos_process::facts::boot_id().unwrap_or_else(|| "unknown".to_owned());
    let mut body = json!({ "kind": "presence", "run": run, "handle": handle });
    if let Some((seq, free_leads)) = crate::wiring::presence::last_published(main, state) {
        body["seq"] = json!(seq);
        if let Some(free_leads) = free_leads {
            body["freeLeads"] = json!(free_leads);
        }
    }
    Ok(body)
}

/// Publishes this machine's bridge record of `project` when it changed, keeps the others' records, and fetches
/// events now and then while a confirmed machine cannot be heard. `sync(push)` is one event sync. Every failure is
/// reported and the rest still runs.
fn exchange_records(
    state: &Path,
    project: &str,
    log: &dyn EntryLog,
    endpoint: &Endpoint,
    now_secs: u64,
    sync: &dyn Fn(bool) -> Result<(), String>,
) {
    let report = |why: String| eprintln!("presence heartbeat: message-bus: {why}");
    let why = |r: fgos_identity::Refusal| format!("{}: {}", r.reason, r.detail);
    let read = || {
        if let Err(r) = bridge::read_records(state, log, project) {
            report(why(r));
        }
    };
    match bridge::publish(state, log, project, endpoint) {
        Ok(true) => sync(true).unwrap_or_else(report),
        Ok(false) => {}
        Err(r) => report(why(r)),
    }
    read();
    match unheard(state, project) {
        Ok(unheard) if refetch_due(state, project, now_secs, unheard) => {
            sync(false).unwrap_or_else(report);
            read();
        }
        Ok(_) => {}
        Err(r) => report(why(r)),
    }
}

/// Whether some confirmed other machine has no record in `project` or is not reachable over the link. This also
/// finds a changed key or address.
fn unheard(state: &Path, project: &str) -> Result<bool, fgos_identity::Refusal> {
    if !bridge::missing_peers(state, project)?.is_empty() {
        return Ok(true);
    }
    let me = machine::read(state).ok();
    Ok(pins::list(state)?
        .iter()
        .filter(|pin| pin.state == PinState::Confirmed && me.as_ref() != Some(&pin.machine_id))
        .any(|pin| {
            !live::read(state, &pin.machine_id)
                .and_then(|live| live.link)
                .is_some_and(|link| link.up)
        }))
}

/// The waits of one project: 5 minutes after a machine is first unheard, then doubling up to 1 hour.
fn refetch_due(state: &Path, project: &str, now_secs: u64, unheard: bool) -> bool {
    let dir = state.join("message-bus").join("refetch");
    let file = dir.join(project);
    if !unheard {
        let _ = std::fs::remove_file(file);
        return false;
    }
    let held: Option<(u64, u64)> = std::fs::read_to_string(&file).ok().and_then(|text| {
        let (next, wait) = text.trim().split_once(' ')?;
        Some((next.parse().ok()?, wait.parse().ok()?))
    });
    let (due, wait) = match held {
        None => (false, REFETCH_FIRST_SECS),
        Some((next, _)) if now_secs < next => return false,
        Some((_, wait)) => (true, wait.saturating_mul(2).min(REFETCH_MAX_SECS)),
    };
    // A wait that cannot be kept means no fetch: never one at every heartbeat.
    let kept = std::fs::create_dir_all(&dir).is_ok()
        && fgos_durable_file::replace_unsynced(
            &dir,
            project,
            format!("{} {wait}\n", now_secs.saturating_add(wait)).as_bytes(),
        )
        .is_ok();
    due && kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_holder_lock::{acquire, Acquire, Mode, Wait};
    use fgos_identity::{signing, RawEvent, Refusal};
    use std::cell::RefCell;

    const PROJECT: &str = "0123456789abcdef0123456789abcdef";
    const OTHER: &str = "fedcba9876543210fedcba9876543210";

    #[derive(Default)]
    struct Log(std::sync::Mutex<Vec<RawEvent>>);

    impl EntryLog for Log {
        fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
            self.0.lock().unwrap().push(RawEvent {
                event_type: event_type.into(),
                payload,
            });
            Ok(())
        }

        fn read(&self) -> Result<(Vec<RawEvent>, Option<String>), Refusal> {
            Ok((self.0.lock().unwrap().clone(), None))
        }
    }

    fn root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fgos-bus-send-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A state root holding a machine id and a freshly minted key.
    fn machine_root(tag: &str, id: &str) -> PathBuf {
        let dir = root(tag);
        std::fs::write(dir.join("machine-id"), format!("{id}\n")).unwrap();
        signing::mint_key(&dir).unwrap();
        dir
    }

    fn endpoint() -> Endpoint {
        Endpoint {
            bridge_key: "ab".repeat(32),
            addresses: vec!["100.64.0.1".parse().unwrap()],
            port: 4000,
        }
    }

    #[test]
    fn a_bridge_record_is_published_once_per_project_and_again_under_a_new_machine_key() {
        let state = machine_root("publish", "alpha-aaaaaa");
        let (one, two) = (Log::default(), Log::default());
        let syncs = RefCell::new(0);
        let sync = |_push| {
            *syncs.borrow_mut() += 1;
            Err("origin is away".to_owned())
        };
        let beat = |project, log: &Log| {
            exchange_records(&state, project, log, &endpoint(), 1, &sync);
            log.0.lock().unwrap().len()
        };
        assert_eq!(beat(PROJECT, &one), 1);
        assert_eq!(beat(PROJECT, &one), 1);
        assert_eq!(beat(OTHER, &two), 1);
        std::fs::remove_dir_all(state.join("identity")).unwrap();
        signing::mint_key(&state).unwrap();
        assert_eq!(beat(PROJECT, &one), 2);
        assert_eq!(*syncs.borrow(), 3, "one sync for each publish");
        let _ = std::fs::remove_dir_all(&state);
    }

    #[test]
    fn events_are_fetched_at_growing_waits_only_for_the_project_that_has_no_record() {
        let state = machine_root("refetch", "alpha-aaaaaa");
        let peer = machine_root("refetch-peer", "beta-bbbbbb");
        let signature = signing::sign(&peer, b"first contact").unwrap();
        let seen = signing::verify(&state, b"first contact", &signature).unwrap();
        pins::confirm(&state, &seen.machine_id, &seen.fingerprint).unwrap();
        let (one, two) = (Log::default(), Log::default());
        one.append(
            bridge::BRIDGE_PUBLISHED,
            bridge::signed_record(&peer, PROJECT, &endpoint(), 5).unwrap(),
        )
        .unwrap();
        live::note_link(&state, "beta-bbbbbb", true).unwrap();
        let fetched = RefCell::new(Vec::new());
        for now in [0, 299, 300, 600, 900] {
            for (project, log) in [(PROJECT, &one), (OTHER, &two)] {
                let sync = |push: bool| {
                    if !push {
                        fetched.borrow_mut().push((project, now));
                    }
                    Ok(())
                };
                exchange_records(&state, project, log, &endpoint(), now, &sync);
            }
        }
        assert_eq!(*fetched.borrow(), [(OTHER, 300), (OTHER, 900)]);
        let _ = std::fs::remove_dir_all(&state);
        let _ = std::fs::remove_dir_all(&peer);
    }

    #[test]
    fn a_notice_is_written_only_while_a_bus_accepts_items() {
        let home = root("notice-home");
        let main = root("notice-main");
        let outbox = Outbox::of_checkout(&main);
        submit(
            &home,
            &main,
            "land.main-moved",
            json!({ "kind": "main-moved" }),
        );
        assert!(outbox.list().is_empty());
        let lock = bus_lock(&home, "message-bus-open");
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        let resource = Resource::new("message-bus-open", lock);
        let Acquire::Acquired(_bus) = acquire(&resource, Mode::Ex, Wait::Try, 0) else {
            panic!("the lock is free")
        };
        submit(
            &home,
            &main,
            "land.main-moved",
            json!({ "kind": "main-moved" }),
        );
        assert_eq!(outbox.list().len(), 1);
        let _ = std::fs::remove_dir_all(&home);
        let _ = std::fs::remove_dir_all(&main);
    }
}
