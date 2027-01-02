//! The door for the owner's other machines: `fgos fleet ask` sends a listed question and `fgos fleet start|stop` a
//! command; `deliver` of the `fleet-query` and `fleet-command` channels ([`receive`]) answers them; `fgos fleet
//! record` reads what was taken and refused. The rules are `fgos_fleet_coordination`; the effects are here.

pub mod ask;
mod builds;
mod claims;
mod command;
mod order;
mod queries;
mod receive;
mod record;
pub mod runner;
mod start;

pub use receive::deliver;

use fgos_holder_lock::port::{lock_description, DescriptionLock, Mode, Wait};
use fgos_host_runtime::cli_args::parse_args;
use fgos_host_runtime::CategorisedRefusal;
use fgos_run_supervisor::head_request::{settle_dead_runner, Settled};
use serde_json::Value;
use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};

/// The sub-verbs of `fgos fleet`.
pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["ask", "start", "stop", "record"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FleetCall {
    Ask(ask::AskCall),
    Order(order::Order),
    Record,
}

impl FleetCall {
    /// Whether the call orders another machine to act.
    pub fn orders(&self) -> bool {
        matches!(self, FleetCall::Order(_))
    }
}

/// `args[0]` is the verb, `args[1]` the sub-command.
pub fn project_request(args: &[OsString]) -> Result<FleetCall, CategorisedRefusal> {
    let invalid = |why: String| CategorisedRefusal::new("validation", why);
    let parsed =
        parse_args(args.get(1..).unwrap_or_default()).map_err(|e| invalid(e.to_string()))?;
    match parsed.positional.first().map(String::as_str) {
        Some("start" | "stop") => order::project(&parsed).map(FleetCall::Order),
        Some("record") if parsed.positional.len() == 1 => Ok(FleetCall::Record),
        Some("ask") => ask::project_ask_request(args).map(FleetCall::Ask),
        _ => Err(invalid(format!(
            "usage: fgos fleet <{}> ...",
            AVAILABLE_SUBCOMMANDS.join("|")
        ))),
    }
}

pub fn run_call(root: &Path, call: &FleetCall) -> Result<Value, CategorisedRefusal> {
    match call {
        FleetCall::Ask(ask) => ask::run(root, ask).map_err(CategorisedRefusal::unexpected),
        FleetCall::Order(order) => order::run(root, order),
        FleetCall::Record => record::read(root).map_err(CategorisedRefusal::unexpected),
    }
}

/// Where the replies to this checkout's calls are kept, one directory per call.
fn replies(main: &Path) -> PathBuf {
    main.join(".fgos/runtime/fleet/replies")
}

/// The ticket role of the commands of the machine `sender`: no persona can claim it.
fn ticket_role(sender: &str) -> String {
    format!("head:fleet-{sender}")
}

/// The verb of a command's ticket starts with this, in the ticket's first written shape: what says the ticket is a
/// command before anything else is recorded in it.
const TICKET_VERB: &str = "fleet-command ";

pub(crate) fn is_command(ticket: &Value) -> bool {
    ticket["verb"]
        .as_str()
        .is_some_and(|verb| verb.starts_with(TICKET_VERB))
}

const GUARD_WAIT_MS: u64 = 10_000;

/// Held while a command's ticket is handed over, taken by its runner or closed as abandoned, so no two of them
/// happen at once. The kernel gives it back when its holder dies. `None` when another process holds it.
fn guard(ticket: &Path, wait: Wait) -> std::io::Result<Option<File>> {
    let folder = ticket.parent().unwrap_or(ticket);
    std::fs::create_dir_all(folder)?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join(".guard"))?;
    let held = lock_description(&file, Mode::Ex, wait)?;
    Ok(matches!(held, DescriptionLock::Locked).then_some(file))
}

/// The keeper's close of a command's ticket whose runner is gone or never came. A ticket someone is handing over or
/// taking right now is left for the next look.
pub(crate) fn settle_gone(file: &Path, seen: &Value) -> std::io::Result<Settled> {
    settle_gone_recording(file, seen, &runner::record_closed)
}

/// [`settle_gone`] over the record `record` writes into.
fn settle_gone_recording(
    file: &Path,
    seen: &Value,
    record: &dyn Fn(&Value) -> Result<(), String>,
) -> std::io::Result<Settled> {
    match guard(file, Wait::Try)? {
        Some(_held) => {
            // Recorded before the ticket is closed: a keeper that dies or cannot write between the two finds the
            // ticket still running and records it at its next look.
            let open = fgos_run_supervisor::head_ticket::read_file(file).filter(|ticket| {
                ticket["state"] == "running" && ticket.get("runner") == seen.get("runner")
            });
            if let Some(ticket) = open {
                let closed = fgos_run_supervisor::head_ticket::close_runner_gone(
                    &ticket,
                    &fgos_identity::text::iso_utc_now(),
                );
                record(&closed).map_err(std::io::Error::other)?;
            }
            settle_dead_runner(file, seen)
        }
        None => Ok(Settled::Changed),
    }
}

/// How long a command's ticket may wait for its runner to record itself.
const RUNNER_GRACE_MS: i64 = 60_000;

/// Whether the command of `ticket` was handed to no runner: still `running` with none recorded past the grace, as
/// when the door or the runner died between the two. It never runs after that.
pub(crate) fn never_started(ticket: &Value) -> bool {
    use fgos_host_runtime::civil_time::parse_rfc3339_millis;
    let now = || parse_rfc3339_millis(&fgos_identity::text::iso_utc_now());
    is_command(ticket)
        && ticket["state"] == "running"
        && ticket["runner"].is_null()
        && ticket["startedAt"]
            .as_str()
            .and_then(parse_rfc3339_millis)
            .zip(now())
            .is_some_and(|(started, now)| now - started > RUNNER_GRACE_MS)
}

/// `fleetCoordination.commands.enabled` of the machine's own configuration: no project file can turn it on. Off
/// when it cannot be read.
fn commands_enabled() -> bool {
    use fgos_config::{detect::NoDetectors, machine, snapshot::SessionClass};
    let read = || {
        let home = fgos_process::facts::account_home()?;
        let home = home.to_str()?.to_owned();
        let global = machine::global_dir(|_| Some(home.clone()))?;
        let context = machine::context(&NoDetectors).ok()?;
        let snapshot = machine::snapshot(&context, &global, SessionClass::Confined).ok()?;
        snapshot.value["fleetCoordination"]["commands"]["enabled"].as_bool()
    };
    read() == Some(true)
}
