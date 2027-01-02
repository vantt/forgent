//! The host provider behind `fgos watcher tick`, `fgos supervisor wake|plans|queue|handled|done` and `fgos slots`: it
//! resolves the project, reads the config values the verbs take (`watcher.*`, `supervisor.maxLeads`,
//! `workerSlots.ceiling`) through the config door, builds the ports of the `fgos-supervision` crate and calls it. It
//! decides nothing: detection, the queue, the wake rule and the lane view are the crates'. A land it decides on
//! (`supervisor fast-lane`) runs through the land component's own root (`wiring/land.rs`).
//!
//! Ports that name an adapter in the plan run the host's own verbs (`metrics query --def`, `questions`,
//! `session start`, `mailbox send`) as child processes of this binary, so each verb keeps one door; the rest are
//! in-process reads of the owner (Identity directory, Git door, Store, the question store).

use super::agents::PayloadRoot;
use crate::routing::Call;
use fgos_config::provider::effective_value;
use fgos_git::{GitDriver, Inspect, Oid, PathValue, RefValue, RepoHandle, TrunkFact};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_land::land::LandCommand;
use fgos_observe::record::store::{HeldStore, RecordDoor};
use fgos_observe::record::types::{AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION};
use fgos_run_supervisor::lanes;
use fgos_run_supervisor::machine_capacity::{self, LevelRecord, Sample, SamplePressure};
use fgos_supervision::machine_level::{
    self, Level, LevelInput, LevelReason, StandardRun, Thresholds,
};
use fgos_supervision::pending;
use fgos_supervision::portfolio::{self, Halt, Plan};
use fgos_supervision::queue::{
    event_id, for_supervisor, Queue, QueueError, Raised, RaisedEvent, RELEASE_FAILED_KIND,
    RELEASE_REQUEST_KIND,
};
use fgos_supervision::steps::Steps;
use fgos_supervision::{
    keep, keeper, keeper_history, moot, park, pull_order, sources, standing_order_source,
    supervisor, wake, watcher,
};
use fgos_work_item::model::event::{Widen, WidenOp};
use fgos_work_item::model::view::View;
use serde_json::{json, Value};
use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub const TICK_OPERATION_ID: &str = "watcher.tick";
pub const SUPERVISOR_READ_OPERATION_ID: &str = "supervisor.read";
pub const SUPERVISOR_WRITE_OPERATION_ID: &str = "supervisor.write";
pub const SLOTS_OPERATION_ID: &str = "slots.read";

/// The sub-commands `fgos watcher` serves.
pub const WATCHER_SUBCOMMANDS: &[&str] = &["tick", "tune"];
/// The sub-commands `fgos keeper` serves.
pub const KEEPER_SUBCOMMANDS: &[&str] = &["run", "digest", "release"];
/// The sub-commands `fgos presence` serves.
pub const PRESENCE_SUBCOMMANDS: &[&str] = &["heartbeat", "measure"];
/// The sub-commands `fgos supervisor` serves.
pub const SUPERVISOR_SUBCOMMANDS: &[&str] = &[
    "wake",
    "plans",
    "queue",
    "handled",
    "raise",
    "done",
    "widen",
    "footprint",
    "fast-lane",
    "records",
    "wait",
    "board",
    "hold",
    "release-hold",
    "replay",
];
/// The sub-commands of `fgos session`, every one served by the host itself.
pub const SESSION_SUBCOMMANDS: &[&str] = &[
    "start", "rotate", "stop", "finish", "hold", "list", "write", "save", "read", "type",
];

/// The pace definition: any row means the project has live work (`core/watcher/pace`).
pub const PACE_DEFINITION: &str = "core/watcher/pace/watcher-active.query.json";

const fn descriptor(
    id: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(id),
        operation_id: OperationId::from_static(id),
        component_class: Cow::Borrowed("supervision"),
        mechanism: Cow::Borrowed("builtin"),
        lifecycle: ProviderLifecycle::Singleton,
        request_contract: ContractRef::from_static(request, "1.0.0"),
        outcome_contract: ContractRef::from_static(outcome, "1.0.0"),
        allowed_hosts: &["cli"],
        allowed_modes: &["sync"],
        capabilities: &[],
        replacement: None,
        concurrency: None,
        health: None,
    }
}

pub const TICK_DESCRIPTOR: ProviderDescriptor = descriptor(
    TICK_OPERATION_ID,
    "watcher.tick.request",
    "watcher.tick.outcome",
);
pub const SUPERVISOR_READ_DESCRIPTOR: ProviderDescriptor = descriptor(
    SUPERVISOR_READ_OPERATION_ID,
    "supervisor.read.request",
    "supervisor.read.outcome",
);
pub const SUPERVISOR_WRITE_DESCRIPTOR: ProviderDescriptor = descriptor(
    SUPERVISOR_WRITE_OPERATION_ID,
    "supervisor.write.request",
    "supervisor.write.outcome",
);
pub const SLOTS_DESCRIPTOR: ProviderDescriptor = descriptor(
    SLOTS_OPERATION_ID,
    "slots.read.request",
    "slots.read.outcome",
);

/// What the caller asked for. `root` is the project the doors resolved.
#[derive(Debug, Clone)]
pub struct SupervisionRequest {
    pub root: PathBuf,
    pub verb: Verb,
    pub json: bool,
}

#[derive(Debug, Clone)]
pub enum Verb {
    /// `fleet ask|start|stop|record`: the door for the owner's other machines.
    Fleet(crate::wiring::fleet::FleetCall),
    /// `watcher tick`; with `--arrived <record kind>,...` only the definitions that read those kinds.
    Tick {
        arrived: Vec<String>,
    },
    /// `keeper run`: the keeper's tending steps and event rules over the open events; `--events` skips the tending.
    Keep {
        events_only: bool,
    },
    /// `keeper digest`: the daily mail listing the report-only cleanup findings.
    Digest,
    /// `keeper release`: serves the open release requests, if any (the scheduler's `release` job). Nothing else
    /// starts a release without a head asking for one itself.
    Release,
    /// `presence heartbeat`: this machine's presence on origin, published when due (the scheduler's `presence` job).
    Heartbeat,
    /// `presence measure`: one reading of this machine into its capacity files (the scheduler's `measure` job).
    Measure,
    Wake,
    Plans,
    Queue,
    Handled {
        ids: Vec<String>,
    },
    Raise(RaiseCommand),
    Done,
    Widen(WidenCommand),
    /// `supervisor footprint <plan-dir>`: the plan's effective footprint (`plan.md` plus pending widens).
    Footprint(String),
    /// `supervisor fast-lane <row>`: render the row as a one-phase `lane: fast` plan and admit it.
    FastLane(String),
    /// `supervisor records [--item <id>]`: the keeper's scheduling records with its latest decision on each.
    Records {
        item: Option<String>,
    },
    /// `supervisor wait <item> --for <item> --until main|released`, or `--end`.
    Wait(super::allocator::pause::WaitCommand),
    /// `supervisor hold <scope> --reason <why>` and `supervisor release-hold <id>|--all`.
    Hold(super::allocator::holds::HoldCommand),
    /// `supervisor replay [--snapshot <digest> | --last N] [--item-policy P] [--machine-policy P]`.
    Replay(super::allocator::record::Replay),
    /// `supervisor board [--machine M] [--phase W] [--limit N] [--after <item>] [--own-project]`.
    Board {
        page: fgos_supervision::allocator::board::Page,
        own_only: bool,
    },
    Slots,
    Tune(TuneCommand),
    /// `session list`: live, sleeping and retired heads (`head_session::list`).
    SessionList,
    /// `session start`: start a head or front the live one (`head_session::start`).
    SessionStart(super::head_session::start::StartArgs),
    /// `session stop`: end a head on purpose (`head_session::stop`).
    SessionStop(super::head_session::stop::StopArgs),
    /// `session rotate`: ask for a head's replacement (`head_session::rotate`): `{ persona, name, reason }`.
    SessionRotate(Value),
    SessionRead {
        target: String,
        lines: u32,
    },
    SessionType {
        target: String,
        text: String,
        /// Press Enter after the text (the default); `--no-enter` leaves it typed.
        submit: bool,
    },
}

/// `supervisor widen`: widen a running or ready plan's footprint.
#[derive(Debug, Clone)]
pub struct WidenCommand {
    pub dir: String,
    pub phase: String,
    pub paths: Vec<String>,
    /// The acceptance criterion that asks for the paths; `0` for a withdraw, which names none.
    pub criterion: u32,
    /// Takes the paths back out of the pending widens of the phase instead of recording them.
    pub withdraw: bool,
}

/// `supervisor raise`: one coordination event for the queue.
#[derive(Debug, Clone)]
pub struct RaiseCommand {
    pub kind: String,
    pub subject: String,
    pub reason: String,
    pub next: String,
}

/// `watcher tune`: arm or disarm one definition and set numeric watcher settings.
#[derive(Debug, Clone)]
pub struct TuneCommand {
    /// The definition (row kind) and the action it is routed to (`wake-supervisor` armed, `none` disarmed).
    pub action: Option<(String, &'static str)>,
    /// `(key under watcher, integer value)`.
    pub settings: Vec<(String, i64)>,
}

impl SupervisionRequest {
    /// The operation (and so the authority policy) the request runs under.
    pub fn operation_id(&self) -> &'static str {
        match self.verb {
            Verb::Tick { .. }
            | Verb::Keep { .. }
            | Verb::Digest
            | Verb::Release
            | Verb::Heartbeat
            | Verb::Measure => TICK_OPERATION_ID,
            Verb::Wake
            | Verb::Handled { .. }
            | Verb::Raise(_)
            | Verb::Tune(_)
            | Verb::Widen(_)
            | Verb::FastLane(_)
            | Verb::Wait(_)
            | Verb::Hold(_)
            | Verb::Board { .. }
            | Verb::SessionType { .. }
            | Verb::SessionStart(_)
            | Verb::SessionRotate(_)
            | Verb::SessionStop(_) => SUPERVISOR_WRITE_OPERATION_ID,
            Verb::Fleet(ref call) if call.orders() => SUPERVISOR_WRITE_OPERATION_ID,
            Verb::Fleet(_) => SUPERVISOR_READ_OPERATION_ID,
            Verb::Plans
            | Verb::Queue
            | Verb::Done
            | Verb::Footprint(_)
            | Verb::Records { .. }
            | Verb::Replay(_)
            | Verb::SessionList
            | Verb::SessionRead { .. } => SUPERVISOR_READ_OPERATION_ID,
            Verb::Slots => SLOTS_OPERATION_ID,
        }
    }
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// A refusal the crates name by code: `<detail> [<code>]`, the exit category the code carries.
fn refused(code: &str, detail: impl std::fmt::Display) -> CategorisedRefusal {
    let message = format!("{detail} [{code}]");
    match code {
        "events-unhandled"
        | "target-not-stuck"
        | "dialog-open"
        | "busy"
        | "composer-not-empty"
        | "foreground-not-agent"
        | "no-cli-profile"
        | "unknown"
        | "unknown-agent-state"
        | "unknown-composer"
        | "unknown-pane"
        | "unknown-screen"
        | "unknown-send"
        | "delivery-unknown"
        | "no-pane"
        | "plan-not-widenable"
        | "plan-reread-failed"
        | "widen-breaks-plan"
        | "lock-busy"
        | "write-branch-ahead"
        | "release-run-running"
        | "admission-path-dirty"
        | "wait-item-not-own"
        | "wait-item-has-no-entry"
        | "wait-release-unmeasurable"
        | "hold-not-allowed"
        | "hold-name-taken"
        | "hold-ledger-unreadable" => CategorisedRefusal::new("precondition", message),
        "event-unknown"
        | "session-not-found"
        | "plan-not-found"
        | "phase-not-found"
        | "pending-widen-not-found"
        | "criterion-not-found"
        | "wait-item-unknown"
        | "hold-unknown"
        | "hold-name-unknown" => CategorisedRefusal::new("not-found", message),
        "bad-event" | "bad-args" | "footprint-entry-invalid" | "comment-would-be-lost" => {
            CategorisedRefusal::new("validation", message)
        }
        _ => CategorisedRefusal::unexpected(message),
    }
}

fn queue_refusal(error: QueueError) -> CategorisedRefusal {
    refused(error.code, error.detail)
}

// ---------------------------------------------------------------------------------------------
// Reading a call

/// `fgos watcher tick`, `keeper run`, `supervisor <sub> [ids]` and `slots`, read with the shared parser. A flag a verb does not take was refused before this runs.
pub fn project_request(
    operation: &str,
    args: &[std::ffi::OsString],
    root: PathBuf,
) -> Result<SupervisionRequest, CategorisedRefusal> {
    let call = Call::new(args);
    let json = call.switch("json").map_err(validation)?;
    let selector = args
        .first()
        .map(|a| a.to_string_lossy().into_owned())
        .unwrap_or_default();
    let verb = match selector.as_str() {
        "watcher" => match call.sub_word() {
            Some("tune") => Verb::Tune(tune_command(&call)?),
            _ => Verb::Tick {
                arrived: list_of(&call, "arrived")?,
            },
        },
        "keeper" => match call.sub_word() {
            Some("run") => Verb::Keep {
                events_only: call.switch("events").map_err(validation)?,
            },
            Some("digest") => Verb::Digest,
            Some("release") => Verb::Release,
            other => {
                return Err(validation(format!(
                    "unknown keeper subcommand {}. Available: {}",
                    other.unwrap_or(""),
                    KEEPER_SUBCOMMANDS.join(", ")
                )))
            }
        },
        "presence" => match call.sub_word() {
            Some("heartbeat") => Verb::Heartbeat,
            Some("measure") => Verb::Measure,
            other => {
                return Err(validation(format!(
                    "unknown presence subcommand {}. Available: {}",
                    other.unwrap_or(""),
                    PRESENCE_SUBCOMMANDS.join(", ")
                )))
            }
        },
        "session" => session_verb(&call)?,
        "fleet" => Verb::Fleet(crate::wiring::fleet::project_request(args)?),
        "supervisor" => match call.sub_word() {
            Some("raise") => Verb::Raise(RaiseCommand {
                kind: named_value(&call, "kind")?,
                subject: named_value(&call, "ref")?,
                reason: named_value(&call, "reason")?,
                next: call.value("next").map_err(validation)?.unwrap_or_default(),
            }),
            // `widen` reads its three flags beside its sub-word, so the arm names every flag it takes; the shadow
            // is the `&Call` its readers take. `widen_command` keeps the refusals and every code they carry.
            Some("widen") => {
                let call = &call;
                Verb::Widen(widen_command(
                    call,
                    call.value("phase").map_err(|e| refused("bad-args", e))?,
                    repeated_list_of(call, "path").map_err(|e| refused("bad-args", e.message))?,
                    call.value("criterion")
                        .map_err(|e| refused("bad-args", e))?,
                    call.switch("withdraw")
                        .map_err(|e| refused("bad-args", e))?,
                )?)
            }
            Some("fast-lane") => match call.arguments().as_slice() {
                [row] if super::portfolio::is_valid_backlog_id(row) => Verb::FastLane(row.clone()),
                _ => {
                    return Err(refused(
                        "bad-args",
                        "supervisor fast-lane takes exactly one backlog row id (p-...)",
                    ))
                }
            },
            Some("wait") => Verb::Wait(wait_command(&call)?),
            Some("hold") => Verb::Hold(hold_command(&call)?),
            Some("release-hold") => Verb::Hold(release_hold_command(&call)?),
            Some("replay") => Verb::Replay(replay_command(&call)?),
            Some("board") => {
                let value = |name: &str| {
                    call.value(name)
                        .map_err(validation)
                        .map(|v| v.filter(|v| !v.is_empty()))
                };
                let limit = match value("limit")? {
                    Some(n) => {
                        Some(n.parse::<usize>().ok().filter(|n| *n > 0).ok_or_else(|| {
                            refused("bad-args", "--limit takes a number of items above 0")
                        })?)
                    }
                    None => None,
                };
                Verb::Board {
                    page: fgos_supervision::allocator::board::Page {
                        machine: value("machine")?,
                        phase: value("phase")?,
                        limit,
                        after: value("after")?,
                    },
                    own_only: call.switch("own-project").map_err(validation)?,
                }
            }
            Some("wake") => Verb::Wake,
            Some("plans") => Verb::Plans,
            Some("queue") => Verb::Queue,
            Some("done") => Verb::Done,
            Some("records") => Verb::Records {
                item: call.value("item").map_err(validation)?,
            },
            Some("footprint") => {
                let args = call.arguments();
                match args.as_slice() {
                    [dir] if !dir.is_empty() && !dir.contains('/') && dir != "." && dir != ".." => {
                        Verb::Footprint(dir.clone())
                    }
                    _ => {
                        return Err(refused(
                            "bad-args",
                            "supervisor footprint takes exactly one <plan-dir> segment",
                        ))
                    }
                }
            }
            Some("handled") => {
                let ids = call.arguments();
                if ids.is_empty() {
                    return Err(validation("supervisor handled needs one or more event ids"));
                }
                Verb::Handled { ids }
            }
            other => {
                return Err(validation(format!(
                    "unknown supervisor subcommand {}. Available: {}",
                    other.unwrap_or(""),
                    SUPERVISOR_SUBCOMMANDS.join(", ")
                )))
            }
        },
        _ if operation == SLOTS_OPERATION_ID => Verb::Slots,
        other => return Err(validation(format!("no supervision verb named {other}"))),
    };
    Ok(SupervisionRequest { root, verb, json })
}

fn wait_command(call: &Call) -> Result<super::allocator::pause::WaitCommand, CategorisedRefusal> {
    use fgos_supervision::ledger::Condition;
    let bad = || {
        refused(
            "bad-args",
            "supervisor wait takes one item, and either --for <item> --until main|released or --end",
        )
    };
    let [item] = &call.arguments()[..] else {
        return Err(bad());
    };
    let on = call
        .value("for")
        .map_err(validation)?
        .filter(|v| !v.is_empty());
    let until = match call.value("until").map_err(validation)?.as_deref() {
        Some("main") => Some(Condition::OnMain),
        Some("released") => Some(Condition::Released),
        Some(_) => return Err(bad()),
        None => None,
    };
    let end = call.switch("end").map_err(validation)?;
    if end == until.is_some() || (until.is_some() && on.is_none()) {
        return Err(bad());
    }
    Ok(super::allocator::pause::WaitCommand {
        item: item.clone(),
        on,
        until,
    })
}

fn replay_command(call: &Call) -> Result<super::allocator::record::Replay, CategorisedRefusal> {
    use super::allocator::record::{Replay, Which};
    let value = |name: &str| {
        call.value(name)
            .map_err(validation)
            .map(|v| v.filter(|v| !v.is_empty()))
    };
    let bad = |what: &str| refused("bad-args", what);
    let which = match (value("snapshot")?, value("last")?) {
        (Some(_), Some(_)) => return Err(bad("--snapshot and --last exclude each other")),
        (Some(digest), None) => Which::Digest(digest),
        (None, Some(n)) => Which::Last(
            n.parse()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| bad("--last takes a number of snapshots above 0"))?,
        ),
        (None, None) => Which::Last(1),
    };
    if !call.arguments().is_empty() {
        return Err(bad("supervisor replay takes flags only"));
    }
    Ok(Replay {
        which,
        item: value("item-policy")?,
        machine: value("machine-policy")?,
    })
}

/// The scope a named flag of `supervisor hold` gives.
type Scope = fn(String) -> fgos_supervision::ledger::HoldScope;

fn hold_command(call: &Call) -> Result<super::allocator::holds::HoldCommand, CategorisedRefusal> {
    use super::allocator::holds::{Change, HoldCommand};
    use fgos_supervision::ledger::{HoldLevel, HoldScope};
    let bad = |what: &str| refused("bad-args", what);
    let value = |name: &str| {
        call.value(name)
            .map_err(validation)
            .map(|v| v.filter(|v| !v.trim().is_empty()))
    };
    let mut scopes = Vec::new();
    for (flag, scope) in [
        ("all", HoldScope::All),
        ("needs-person", HoldScope::NeedsPerson),
    ] {
        if call.switch(flag).map_err(validation)? {
            scopes.push(scope);
        }
    }
    let named: [(&str, Scope); 5] = [
        ("domain", HoldScope::Domain),
        ("workflow", HoldScope::Workflow),
        ("goal", HoldScope::Goal),
        ("item", HoldScope::Item),
        ("machine", HoldScope::Machine),
    ];
    for (flag, scope) in named {
        if let Some(name) = value(flag)? {
            scopes.push(scope(name));
        }
    }
    let [scope] = &scopes[..] else {
        return Err(bad(
            "supervisor hold takes exactly one scope: --all, --needs-person, --domain, --workflow, --goal, --item or \
             --machine",
        ));
    };
    let level = match value("level")?.as_deref() {
        None | Some("no-new") => HoldLevel::NoNew,
        Some("pause") => HoldLevel::Pause,
        Some(_) => return Err(bad("--level is no-new or pause")),
    };
    let reason = value("reason")?.ok_or_else(|| bad("supervisor hold needs --reason \"<why>\""))?;
    if !call.arguments().is_empty() {
        return Err(bad("supervisor hold takes flags only"));
    }
    Ok(HoldCommand {
        change: Change::Place {
            scope: scope.clone(),
            level,
            until: value("until")?,
            reason,
            id: value("id")?,
        },
        every_project: call.switch("every-project").map_err(validation)?,
    })
}

fn release_hold_command(
    call: &Call,
) -> Result<super::allocator::holds::HoldCommand, CategorisedRefusal> {
    use super::allocator::holds::{Change, HoldCommand};
    let all = call.switch("all").map_err(validation)?;
    let id = match (&call.arguments()[..], all) {
        ([], true) => None,
        ([id], false) if !id.is_empty() => Some(id.clone()),
        _ => {
            return Err(refused(
                "bad-args",
                "supervisor release-hold takes one hold id, or --all",
            ))
        }
    };
    Ok(HoldCommand {
        change: Change::Release { id },
        every_project: call.switch("every-project").map_err(validation)?,
    })
}

fn named_value(call: &Call, name: &str) -> Result<String, CategorisedRefusal> {
    call.value(name)
        .map_err(validation)?
        .filter(|v| !v.is_empty())
        .ok_or_else(|| validation(format!("--{name} is required")))
}

/// The row kind a definition is named by.
fn valid_definition(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The watcher settings no `watcher tune` touches: the machine switch, the definition list, the actions (which only
/// `--arm|--disarm` write) and the notify target.
const UNTUNABLE: &[&str] = &[
    "enabled",
    "definitions",
    "schedulingSources",
    "defaultAction",
    "actions",
    "notifyTo",
];

fn tune_command(call: &Call) -> Result<TuneCommand, CategorisedRefusal> {
    let (arm, disarm) = (
        call.switch("arm").map_err(validation)?,
        call.switch("disarm").map_err(validation)?,
    );
    if arm && disarm {
        return Err(validation("--arm and --disarm exclude each other"));
    }
    let words = call.arguments();
    let action = match (words.as_slice(), arm || disarm) {
        ([], false) => None,
        ([definition], true) if valid_definition(definition) => Some((
            definition.clone(),
            if arm { "wake-supervisor" } else { "none" },
        )),
        ([definition], true) => {
            return Err(validation(format!(
                "{definition} is not a definition name (lowercase letters, digits and hyphens)"
            )))
        }
        ([_], false) => return Err(validation("a definition needs --arm or --disarm")),
        ([], true) => return Err(validation("--arm and --disarm need a definition")),
        _ => return Err(validation("watcher tune takes at most one definition")),
    };
    let mut settings = Vec::new();
    for item in list_of(call, "set")? {
        let (key, value) = item
            .split_once('=')
            .ok_or_else(|| validation(format!("--set needs key=value, got {item}")))?;
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(validation(format!("{key} is not a watcher setting name")));
        }
        if UNTUNABLE.contains(&key) {
            return Err(validation(format!("watcher.{key} is not tunable")));
        }
        let value = value
            .parse::<i64>()
            .map_err(|_| validation(format!("--set {key} needs a whole number, got {value}")))?;
        settings.push((key.to_owned(), value));
    }
    if action.is_none() && settings.is_empty() {
        return Err(validation(
            "watcher tune needs a definition with --arm or --disarm, or --set key=value",
        ));
    }
    Ok(TuneCommand { action, settings })
}

/// Lines `session read` shows when the call names none.
const DEFAULT_READ_LINES: u32 = 50;
/// The most text `session type` sends in one call.
const MAX_TYPED_BYTES: usize = 4096;

fn session_verb(call: &Call) -> Result<Verb, CategorisedRefusal> {
    let sub = call.sub_word();
    let words = call.arguments();
    if sub == Some("list") {
        if !words.is_empty() {
            return Err(validation("session list takes no arguments"));
        }
        return Ok(Verb::SessionList);
    }
    if let Some(verb @ ("start" | "rotate" | "stop" | "finish" | "hold" | "write" | "save")) = sub {
        return head_session_verb(call, verb, &words);
    }
    let [target] = words.as_slice() else {
        return Err(validation(format!(
            "session {} takes one target (a role, handle or slot key)",
            sub.unwrap_or("")
        )));
    };
    match sub {
        Some("read") => {
            let lines = match call.value("lines").map_err(validation)? {
                None => DEFAULT_READ_LINES,
                Some(text) => text.parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(|| {
                    validation(format!("--lines needs a positive number, got {text}"))
                })?,
            };
            Ok(Verb::SessionRead {
                target: target.clone(),
                lines,
            })
        }
        Some("type") => {
            let text = named_value(call, "text")?;
            if text.len() > MAX_TYPED_BYTES {
                return Err(validation(format!(
                    "--text is over {MAX_TYPED_BYTES} bytes"
                )));
            }
            let submit = !call.switch("no-enter").map_err(validation)?;
            Ok(Verb::SessionType {
                target: target.clone(),
                text,
                submit,
            })
        }
        other => Err(validation(format!(
            "unknown session subcommand {}. The host serves: {}",
            other.unwrap_or(""),
            SESSION_SUBCOMMANDS.join(", ")
        ))),
    }
}

/// `session start|stop|write|save`. `write` and `save` exist only inside a confined head, whose call goes to its
/// request socket before it gets here; so does a confined `start` or `stop` with a socket.
fn head_session_verb(
    call: &Call,
    verb: &str,
    words: &[String],
) -> Result<Verb, CategorisedRefusal> {
    let no_socket = || {
        CategorisedRefusal::new(
            "precondition",
            format!("no-request-socket: a confined session runs session {verb} only through its request socket, and this one has none"),
        )
    };
    match verb {
        "write" if words.is_empty() => {
            return Err(validation(
                "session write requires a path: fgos session write <path> < new-content",
            ))
        }
        "save" if words.is_empty() => return Err(validation(
            "session save requires at least one path: fgos session save <path>... --message <text>",
        )),
        "save" if call.value("message").map_err(validation)?.is_none() => {
            return Err(validation("session save requires --message <text>"))
        }
        "finish" if !words.is_empty() => {
            return Err(validation("session finish takes no argument"))
        }
        "hold" if !words.is_empty() => {
            return Err(validation(
                "session hold takes no argument besides --release",
            ))
        }
        // `finish` and `hold` act on the calling head, so they too exist only behind a head's request socket.
        "write" | "save" | "finish" | "hold" => return Err(no_socket()),
        _ => {}
    }
    let optional = |name: &str| -> Result<Option<String>, CategorisedRefusal> {
        match call.value(name).map_err(validation)? {
            Some(v) if v.is_empty() => Err(validation(format!(
                "session {verb} --{name} requires a non-empty value"
            ))),
            other => Ok(other),
        }
    };
    let role = if verb == "stop" {
        optional("role")?
    } else {
        None
    };
    if role.is_some() && (!words.is_empty() || call.value("name").map_err(validation)?.is_some()) {
        return Err(validation(
            "session stop --role <lead:LANE> takes no persona and no --name",
        ));
    }
    let (persona, name) = if role.is_some() {
        (None, None)
    } else {
        let [persona] = words else {
            return Err(validation(format!(
                "session {verb} requires a persona: fgos session {verb} <persona> --name <name>"
            )));
        };
        let name = optional("name")?
            .ok_or_else(|| validation(format!("session {verb} requires --name <name>")))?;
        (Some(persona.clone()), Some(name))
    };
    if is_confined() {
        return Err(no_socket());
    }
    let refused = |r: super::head_session::HeadRefusal| {
        CategorisedRefusal::new(r.category(), format!("{}: {}", r.code, r.message))
    };
    if verb == "rotate" {
        let reason = optional("reason")?.unwrap_or_else(|| "manual".to_owned());
        let reasons = fgos_session_host::rotation::request::rotation_reasons();
        if !reasons.contains(&reason.as_str()) {
            return Err(validation(format!(
                "bad-reason: session rotate --reason must be one of {}, got {}",
                reasons.join(", "),
                Value::from(reason)
            )));
        }
        let (persona, name) = (persona.unwrap_or_default(), name.unwrap_or_default());
        super::head_session::check_head_args(&persona, &name, None).map_err(refused)?;
        return Ok(Verb::SessionRotate(
            json!({ "persona": persona, "name": name, "reason": reason }),
        ));
    }
    if verb == "start" {
        let args = super::head_session::start::StartArgs {
            persona: persona.unwrap_or_default(),
            name: name.unwrap_or_default(),
            for_question: optional("for-question")?,
            beside: None,
        };
        super::head_session::check_head_args(
            &args.persona,
            &args.name,
            args.for_question.as_deref(),
        )
        .map_err(refused)?;
        return Ok(Verb::SessionStart(args));
    }
    let args = super::head_session::stop::StopArgs {
        persona,
        name,
        role,
        reason: optional("reason")?,
        wake_at: optional("wake-at")?,
        plan: optional("plan")?,
        phase: optional("phase")?,
    };
    super::head_session::stop::check(&args).map_err(refused)?;
    Ok(Verb::SessionStop(args))
}

/// The list a flag carries: one value per use, each split on commas (the way the request route writes them).
pub(super) fn list_of(call: &Call, name: &str) -> Result<Vec<String>, CategorisedRefusal> {
    list_in(call.flags(), name)
}

/// [`list_of`] for a flag the verb repeats (`--path a --path b`): the shared parser keeps only the last use of a flag
/// unless it is told the flag repeats, so the call is read again with `name` declared repeatable.
fn repeated_list_of(call: &Call, name: &str) -> Result<Vec<String>, CategorisedRefusal> {
    use fgos_host_runtime::cli_args::parse_args_repeating;
    let tokens: Vec<std::ffi::OsString> = call
        .without_sub()
        .into_iter()
        .take_while(|t| t != "--")
        .map(Into::into)
        .collect();
    let flag = format!("--{name}");
    let parsed = parse_args_repeating(&tokens, &[flag.as_str()])
        .map_err(|e| refused("bad-args", e.to_string()))?;
    list_in(&parsed, name)
}

fn list_in(
    parsed: &fgos_host_runtime::cli_args::ParsedArgs,
    name: &str,
) -> Result<Vec<String>, CategorisedRefusal> {
    use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
    let words = |text: &str| {
        text.split(',')
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    match parsed.flag(name) {
        None => Ok(Vec::new()),
        Some(FlagValue::One(FlagScalar::Str(text))) => Ok(words(text)),
        Some(FlagValue::Many(items)) => Ok(items
            .iter()
            .filter_map(|item| match item {
                FlagScalar::Str(text) => Some(words(text)),
                FlagScalar::Bool => None,
            })
            .flatten()
            .collect()),
        Some(_) => Err(validation(format!("--{name} needs a value"))),
    }
}

fn widen_command(
    call: &Call,
    phase: Option<String>,
    paths: Vec<String>,
    criterion: Option<String>,
    withdraw: bool,
) -> Result<WidenCommand, CategorisedRefusal> {
    if let Some(flag) = call.flag_outside(&["phase", "path", "criterion", "withdraw", "json"]) {
        return Err(refused("bad-args", format!("unknown flag --{flag}")));
    }
    let args = call.arguments();
    if args.len() != 1 || args[0].is_empty() {
        return Err(refused(
            "bad-args",
            "supervisor widen takes exactly one <plan-dir> positional",
        ));
    }
    let dir = args[0].clone();
    if dir.contains('/') || dir == "." || dir == ".." {
        return Err(refused(
            "bad-args",
            format!("<plan-dir> must be a single path segment, got {dir}"),
        ));
    }
    let phase = match phase {
        Some(p) if !p.is_empty() => p,
        _ => return Err(refused("bad-args", "--phase is required")),
    };
    if paths.is_empty() {
        return Err(refused("bad-args", "at least one --path is required"));
    }
    if withdraw {
        if criterion.is_some() {
            return Err(refused(
                "bad-args",
                "--withdraw names no criterion: drop --criterion",
            ));
        }
        return Ok(WidenCommand {
            dir,
            phase,
            paths,
            criterion: 0,
            withdraw,
        });
    }
    let criterion_str = match criterion {
        Some(c) if !c.is_empty() => c,
        _ => return Err(refused("bad-args", "--criterion is required")),
    };
    let criterion = criterion_str.parse::<u32>().map_err(|_| {
        refused(
            "bad-args",
            format!("--criterion must be a positive integer, got {criterion_str}"),
        )
    })?;
    if criterion == 0 {
        return Err(refused("bad-args", "--criterion must be at least 1"));
    }
    Ok(WidenCommand {
        dir,
        phase,
        paths,
        criterion,
        withdraw,
    })
}

// ---------------------------------------------------------------------------------------------
// The project: config, identity, git, state files

pub(super) fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn iso_of(secs: i64) -> String {
    fgos_identity::text::iso_utc(secs.max(0) as u64, 0)
}

pub(super) fn config_value(root: &Path, key: &str) -> Option<Value> {
    effective_value(root, key).ok().flatten()
}

fn config_int(root: &Path, key: &str, default: i64) -> i64 {
    config_value(root, key)
        .and_then(|v| v.as_i64())
        .unwrap_or(default)
}

/// Admission ceilings have defaults only in the config standard. Missing or malformed values
/// refuse instead of silently disabling a cap or registering another default here.
fn required_capacity(root: &Path, key: &str) -> Result<usize, String> {
    effective_value(root, key)
        .map_err(|_| format!("config-unreadable:{key}"))?
        .and_then(|v| v.as_u64())
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("config-invalid:{key}"))
}

/// A count key that may be 0, read through the config door; its default lives only in the config standard.
pub(super) fn config_count(root: &Path, key: &str) -> Result<usize, String> {
    effective_value(root, key)
        .map_err(|_| format!("config-unreadable:{key}"))?
        .and_then(|v| v.as_u64())
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| format!("config-invalid:{key}"))
}

/// The work-item record as admission and the pull read it, with the `source` entries and the record status of every
/// discussion under `plans/discussions/` (and of any other discussion `plans` name). An unreadable record refuses
/// (`work-item-unreadable:<code>`): it never reads as "no commitment".
fn work_facts(root: &Path, plans: &[Plan]) -> Result<fgos_supervision::pull_order::Work, String> {
    let view = super::backlog_host::view(root, "supervision-pull")
        .map_err(|r| format!("work-item-unreadable:{}", r.code))?;
    let listed = std::fs::read_dir(root.join("plans/discussions"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.path().join("DISCUSSION.md").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned());
    let named = plans
        .iter()
        .flat_map(|p| p.source.iter())
        .filter_map(|s| fgos_supervision::discussion_source::discussion_dir(s))
        .map(str::to_owned);
    let mut discussions = std::collections::BTreeMap::new();
    let mut discussion_status = std::collections::BTreeMap::new();
    for dir in listed.chain(named) {
        if let Some(status) = super::portfolio::discussion_id(&dir)
            .and_then(|id| view.artifacts.get(&format!("discussion:{id}")))
            .and_then(|a| a.status.clone())
        {
            discussion_status.insert(dir.clone(), status);
        } else if super::item_discovery::writing_case(root, &dir).is_some() {
            // A discovery was cut off before this discussion's status was recorded: its item is still a bare one,
            // so the next start of the discovery finishes the write.
            continue;
        }
        let sources = discussion_sources(root, &dir);
        discussions.insert(dir, sources);
    }
    let (citing_discussions, citing_plans) = super::portfolio::citing_of(root, &view);
    let signals = super::value_signals::read(root, &view, &citing_plans, &citing_discussions);
    Ok(fgos_supervision::pull_order::Work {
        view,
        discussions,
        discussion_status,
        now: iso_of(now_secs()),
        signals,
    })
}

fn config_strings(root: &Path, key: &str) -> Vec<String> {
    config_value(root, key)
        .and_then(|v| v.as_array().cloned())
        .map(|items| {
            items
                .iter()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn action_of(word: &str) -> Option<keep::Action> {
    match word {
        "wake-supervisor" => Some(keep::Action::WakeSupervisor),
        "start-review" => Some(keep::Action::StartReview),
        "notify" => Some(keep::Action::Notify),
        "none" => Some(keep::Action::None),
        _ => None,
    }
}

pub fn watcher_settings(root: &Path) -> watcher::Settings {
    watcher::Settings {
        active_interval_sec: config_int(root, "watcher.activeIntervalSec", 60),
        idle_interval_sec: config_int(root, "watcher.idleIntervalSec", 900),
        lookback_sec: config_int(root, "watcher.lookbackSec", 86_400),
        definitions: config_strings(root, "watcher.definitions"),
        pace_definition: PACE_DEFINITION.to_owned(),
    }
}

/// The action map the keeper's event rules read: `watcher.actions` per event kind, else `watcher.defaultAction`.
pub fn keeper_settings(root: &Path) -> keep::Settings {
    let actions = config_value(root, "watcher.actions")
        .and_then(|v| v.as_object().cloned())
        .map(|map| {
            map.iter()
                .filter_map(|(kind, word)| Some((kind.clone(), action_of(word.as_str()?)?)))
                .collect()
        })
        .unwrap_or_default();
    keep::Settings {
        default_action: config_value(root, "watcher.defaultAction")
            .and_then(|v| action_of(v.as_str()?))
            .unwrap_or(keep::Action::WakeSupervisor),
        actions,
    }
}

pub fn wake_settings(root: &Path) -> wake::Settings {
    wake::Settings {
        active_interval_sec: config_int(root, "watcher.activeIntervalSec", 60),
        idle_interval_sec: config_int(root, "watcher.idleIntervalSec", 900),
        overdue_factor: config_int(root, "watcher.overdueFactor", 3),
        wake_failure_limit: u32::try_from(config_int(root, "watcher.wakeFailureLimit", 3))
            .unwrap_or(3),
    }
}

fn state_dir(root: &Path, name: &str) -> PathBuf {
    root.join(".fgos").join("runtime").join(name)
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn write_json(dir: &Path, file: &str, value: &Value) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    fgos_durable_file::replace_durably(dir, file, &bytes)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The writer this process records as.
pub(super) fn writer() -> String {
    fgos_identity::resolve::resolve_current().id.to_string()
}

fn host_binary() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("fgos"))
}

struct Clock;
impl watcher::Clock for Clock {
    fn now(&self) -> i64 {
        now_secs()
    }
}
impl wake::Clock for Clock {
    fn now(&self) -> i64 {
        now_secs()
    }
}

/// The trunk tip's plans, read through the Git door: `plans/<dir>/plan.md` at the project trunk.
struct HostPortfolio {
    root: PathBuf,
}

impl HostPortfolio {
    fn read(&self) -> Result<Vec<Plan>, String> {
        self.read_with_refusals().map(|(plans, _)| plans)
    }

    /// The plans the supervisor can read, and the ones it cannot: a plan that breaks its contract is skipped and
    /// named, never a reason to hide the rest.
    /// Marks the running plans this machine's allocator holds back. A ledger that cannot be read marks none: the
    /// allocator raises that itself.
    fn mark_halts(&self, plans: &mut [Plan]) {
        let main = main_of(&self.root);
        let halted = super::allocator::pause::halted(&main).unwrap_or_default();
        let running: Vec<String> = plans
            .iter()
            .filter(|p| p.status == "running")
            .map(|p| p.dir.clone())
            .collect();
        let queued = super::allocator::queued_behind(&main, &running);
        for plan in plans.iter_mut().filter(|p| p.status == "running") {
            let of_ledger = halted
                .iter()
                .find(|h| h.plan() == Some(&plan.dir))
                .and_then(|h| match h.entry.status {
                    fgos_supervision::ledger::Status::Paused => Some(Halt::Paused),
                    _ => h.waits().then_some(Halt::Told),
                });
            plan.halt = of_ledger.or_else(|| queued.contains(&plan.dir).then_some(Halt::Queued));
        }
    }

    fn read_with_refusals(&self) -> Result<(Vec<Plan>, Vec<Value>), String> {
        let Some((driver, repo)) = GitDriver::open_at(&self.root).map_err(|e| e.cause)? else {
            return Err("not a repository".to_owned());
        };
        let tip = trunk_tip(&driver, &repo)?;
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        let mut cursor = None;
        loop {
            let page = driver
                .list_tree(&repo, &tip, b"plans/", cursor, 10_000)
                .map_err(|e| e.cause)?;
            for entry in &page.entries {
                let path = String::from_utf8_lossy(&entry.path).into_owned();
                let parts: Vec<&str> = path.split('/').collect();
                if parts.len() == 3 && parts[2] == "plan.md" {
                    files.push((parts[1].to_owned(), entry.path.clone()));
                }
            }
            match page.next_cursor {
                Some(next) if !page.complete => cursor = Some(next),
                _ => break,
            }
        }
        let paths: Vec<Vec<u8>> = files.iter().map(|(_, p)| p.clone()).collect();
        let reads = driver
            .read_paths_at(&repo, &tip, &paths, 256 * 1024)
            .map_err(|e| e.cause)?;
        // Status, lead and host of every plan come from the record; the files give the bodies.
        let record = portfolio::ArtifactRecord::artifacts(&DoorRecord::reader(&self.root))?;
        let mut plans: Vec<Plan> = Vec::new();
        let mut refused: Vec<Value> = Vec::new();
        for ((dir, _), read) in files.iter().zip(reads) {
            let PathValue::Blob(bytes) = read.value else {
                refused.push(json!({
                    "dir": dir, "code": "plan-unreadable",
                    "detail": "plan.md is not a readable file on trunk",
                    "needsJudgement": record.get(&format!("plan:{dir}"))
                        .and_then(|f| f.status.as_deref()) == Some("ready"),
                }));
                continue;
            };
            let Ok(text) = String::from_utf8(bytes) else {
                refused.push(
                    json!({"dir": dir, "code": "plan-not-utf8", "detail": "plan.md is not UTF-8"}),
                );
                continue;
            };
            // The record lays its status, claim and widens over the file: admission overlap and every other
            // reader of a plan's footprint see the effective one.
            match portfolio::read_plan_on_record(dir, &text, &record) {
                Ok(plan) => {
                    plans.push(plan);
                }
                Err(why) => refused.push(json!({
                    "dir": dir, "code": why.code(), "detail": why.to_string(),
                    "needsJudgement": record.get(&format!("plan:{dir}"))
                        .and_then(|f| f.status.as_deref()) == Some("ready"),
                })),
            }
        }
        self.mark_halts(&mut plans);
        Ok((plans, refused))
    }
}

fn trunk_tip(driver: &GitDriver, repo: &RepoHandle) -> Result<Oid, String> {
    let named = match driver.resolve_trunk(repo, None).map_err(|e| e.cause)? {
        TrunkFact::Known { trunk, .. } => Some(trunk),
        _ => None,
    };
    if let Some(name) = named {
        if let RefValue::Direct(oid) = driver.resolve_ref(repo, &name).map_err(|e| e.cause)? {
            return Ok(oid);
        }
    }
    match driver.resolve_head(repo).map_err(|e| e.cause)? {
        fgos_git::HeadFact::Attached { commit, .. } | fgos_git::HeadFact::Detached { commit } => {
            Ok(commit)
        }
        fgos_git::HeadFact::Unborn { .. } => Err("the repository has no commit".to_owned()),
    }
}

impl watcher::Portfolio for HostPortfolio {
    fn counts(&self) -> Result<(u64, u64), String> {
        let plans = self.read()?;
        let count = |status: &str| plans.iter().filter(|p| p.status == status).count() as u64;
        Ok((count("ready"), count("running")))
    }
}

impl wake::Portfolio for HostPortfolio {
    fn read(&self) -> Result<(Vec<Plan>, Vec<String>), String> {
        self.read_all()
            .map(|(plans, _, needs_judgement)| (plans, needs_judgement))
    }

    /// Every refused directory is a read-only verdict node; only a refused ready plan needs judgement.
    fn read_all(&self) -> Result<wake::PortfolioSnapshot, String> {
        let (plans, refused) = self.read_with_refusals()?;
        let dirs = |only_judgement: bool| -> Vec<String> {
            refused
                .iter()
                .filter(|r| !only_judgement || r["needsJudgement"] == true)
                .filter_map(|r| r["dir"].as_str().map(str::to_owned))
                .collect()
        };
        Ok((plans, dirs(false), dirs(true)))
    }
}

/// This project's id and handle, from Identity.
struct HostProject {
    root: PathBuf,
}

impl wake::Project for HostProject {
    fn project(&self) -> Option<wake::ProjectInfo> {
        let (state, _) = fgos_holder_lock::state_root();
        fgos_identity::project_info(&state, &self.root)
            .ok()
            .map(|info| wake::ProjectInfo {
                id: info.id,
                handle: info.handle,
            })
    }
}

/// The sessions holding roles on this machine, through Identity's directory.
fn role_holders() -> Result<Vec<fgos_identity::directory::Listed>, ()> {
    let (state, _) = fgos_holder_lock::state_root();
    fgos_identity::directory::list(&state, None, false, &fgos_process::facts::judge_here, None)
        .map(|listed| listed.sessions)
        .map_err(|_| ())
}

/// The session holding `role`, preferring the holder in the project at `root`: a role is not unique across the machine,
/// so the first holder found is not necessarily this project's.
fn role_holder(root: &Path, role: &str) -> Result<Option<fgos_identity::directory::Listed>, ()> {
    let sessions = role_holders()?;
    let (state, _) = fgos_holder_lock::state_root();
    let ours = fgos_identity::project_info(&state, root).ok().map(|i| i.id);
    let mut first = None;
    for s in sessions
        .into_iter()
        .filter(|s| s.roles.iter().any(|r| r == role))
    {
        if ours.is_some() && s.project_id == ours {
            return Ok(Some(s));
        }
        first.get_or_insert(s);
    }
    Ok(first)
}

struct HostIdentity {
    root: PathBuf,
}
impl wake::Identity for HostIdentity {
    fn holder(&self, role: &str) -> wake::Holder {
        let Ok(found) = role_holder(&self.root, role) else {
            return wake::Holder::Unknown;
        };
        match found.as_ref() {
            None => wake::Holder::NotLive,
            Some(s) if matches!(s.liveness, fgos_identity::Liveness::Unknown) => {
                wake::Holder::Unknown
            }
            Some(s) => wake::Holder::Live {
                project_id: s.project_id.clone().unwrap_or_default(),
            },
        }
    }
    fn lead_roles(&self, project_id: &str) -> Result<Vec<String>, String> {
        let sessions = role_holders().map_err(|_| "identity-unreadable".to_owned())?;
        Ok(sessions
            .into_iter()
            .filter(|s| s.project_id.as_deref() == Some(project_id))
            .flat_map(|s| s.roles.into_iter().filter(|r| r.starts_with("head:lead-")))
            .collect())
    }
}

/// This machine's Identity id from the state root, never a hostname; a missing, invalid or unreadable one refuses
/// admission, each under its own code.
pub(super) fn machine_id() -> Result<String, String> {
    let (state, _) = fgos_holder_lock::state_root();
    fgos_identity::machine::read(&state).map_err(|e| {
        match e {
            fgos_identity::Error::Missing(_) => "machine-id-missing",
            fgos_identity::Error::Invalid(_) => "machine-id-invalid",
            _ => "machine-id-unreadable",
        }
        .to_owned()
    })
}

/// The main checkout of `root`, else `root` itself.
pub(super) fn main_of(root: &Path) -> PathBuf {
    fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf())
}

/// The name of this project on a seat and on a waiting marker.
fn seat_project(root: &Path) -> String {
    lanes::project_of(&main_of(root))
}

/// The persona of a head role that takes a seat; a hand-started lead's short role is a lead's.
fn seat_persona(role: &str) -> Option<&str> {
    keeper::head_persona(role)
        .or_else(|| wake::is_short_lead_role(role).then_some("lead"))
        .filter(|persona| lanes::HEAD_PERSONAS.contains(persona))
}

/// The machine's seats as this project sees them, while the machine has a level.
struct MeasuredSeats {
    view: lanes::PoolView,
    project: String,
    ceiling: u64,
}

impl MeasuredSeats {
    fn free(&self, head: bool) -> usize {
        self.view
            .free_for(&self.project, head, self.ceiling)
            .and_then(|free| usize::try_from(free).ok())
            .unwrap_or(0)
    }
}

/// `None` while the machine has no level: admission and the keeper then decide on the worker lanes alone.
fn measured_seats(root: &Path) -> Result<Option<MeasuredSeats>, String> {
    let state = fgos_holder_lock::state_root().0;
    let lock_root = fgos_holder_lock::state_root::lock_root();
    let Some(view) = lanes::view(&lock_root, &state).filter(|view| view.level.is_some()) else {
        return Ok(None);
    };
    Ok(Some(MeasuredSeats {
        view,
        project: seat_project(root),
        ceiling: required_capacity(root, "workerSlots.ceiling")? as u64,
    }))
}

/// The free worker lanes under `workerSlots.ceiling`.
fn free_worker_lanes(root: &Path) -> Result<usize, String> {
    let ceiling = required_capacity(root, "workerSlots.ceiling")?;
    let snapshot = lanes::snapshot(&fgos_holder_lock::state_root::lock_root(), ceiling as u64);
    usize::try_from(snapshot.free).map_err(|_| "lane-count-invalid".to_owned())
}

/// The running plans of this machine whose lead the keeper would start in this run were there room: the plans
/// source's records, judged as the keeper judges them.
fn due_leads(root: &Path) -> Result<BTreeSet<String>, String> {
    if !config_strings(root, "watcher.schedulingSources")
        .iter()
        .any(|name| name == "plans")
    {
        return Ok(BTreeSet::new());
    }
    let plans = HostPortfolio {
        root: root.to_path_buf(),
    }
    .read()?;
    let machine = machine_id()?;
    let started = RefCell::new(BTreeSet::new());
    let players = KeeperPlayers {
        root: root.to_path_buf(),
        started: &started,
        host: host_binary(),
        lead_claims: Cell::new(0),
        planner_claims: Cell::new(0),
        // Only leads are read here (the plans source): no discovery or round fact is ever asked for.
        discovery_claims: Cell::new(0),
        seamed: &RefCell::new(BTreeSet::new()),
        offered: &RefCell::default(),
        starts: BTreeMap::new(),
        rounds: BTreeMap::new(),
        cases: OnceCell::new(),
        budget_plans: OnceCell::new(),
        budget_waiting: OnceCell::new(),
        hold_facts: OnceCell::new(),
    };
    let watched = portfolio::keeper_plans(&plans, &machine, &|role| {
        sources::Heads::state(&players, role) == keeper::ActorState::NotLive
    });
    let records = sources::Source::records(&sources::Plans {
        plans: &watched,
        heads: &players,
    })
    .map_err(|e| e.to_string())?;
    let due = open_due_ids(&open_queue(root).map_err(|r| r.message)?)?;
    Ok(sources::due_unseated(&records, &players, &due))
}

/// Whether an automatic start of the lead of the plan `dir` would be admitted on this machine now; `None` when a
/// fact it rests on cannot be read. A `ready` plan is put through the wake door's own admission, with the take and
/// every other effect left out, so the rule is the one the automatic path runs. A `running` plan is judged by what
/// the keeper does to restart its lead.
pub(super) fn lead_start_admitted(root: &Path, dir: &str, role: &str) -> Option<bool> {
    if !watcher_enabled(root) {
        return Some(false);
    }
    let plans = HostPortfolio {
        root: root.to_path_buf(),
    }
    .read()
    .ok()?;
    match plans.iter().find(|plan| plan.dir == dir)?.status.as_str() {
        "ready" => ready_lead_admitted(root, dir),
        "running" => {
            let capacity = wake::Admission::capacity(&HostAdmission {
                root: root.to_path_buf(),
            })
            .ok()?;
            Some(due_leads(root).ok()?.contains(role) && capacity.head_seats > 0)
        }
        _ => Some(false),
    }
}

fn ready_lead_admitted(root: &Path, dir: &str) -> Option<bool> {
    let seen = DryWake {
        real: HostAdmission {
            root: root.to_path_buf(),
        },
        subject: format!("plan:{dir}"),
        admitted: Cell::new(false),
        judged: Cell::new(false),
    };
    let project = HostProject {
        root: root.to_path_buf(),
    };
    let identity = HostIdentity {
        root: root.to_path_buf(),
    };
    let portfolio = HostPortfolio {
        root: root.to_path_buf(),
    };
    wake::admit_waiting(
        &wake::Ports {
            project: &project,
            identity: &identity,
            start: &seen,
            stop: &seen,
            portfolio: &portfolio,
            admission: &seen,
            queue: &seen,
            log: &seen,
            clock: &Clock,
            telemetry: &seen,
        },
        wake::Trigger {
            subject: &seen.subject,
            trigger: "fleet-start",
        },
    );
    (seen.admitted.get() || seen.judged.get()).then(|| seen.admitted.get())
}

/// The wake door's ports with every effect left out: it reads what the real ones read, takes no plan, starts and
/// stops nobody and writes nothing.
struct DryWake {
    real: HostAdmission,
    subject: String,
    admitted: Cell<bool>,
    judged: Cell<bool>,
}

impl wake::Admission for DryWake {
    fn capacity(&self) -> Result<wake::Capacity, String> {
        wake::Admission::capacity(&self.real)
    }
    fn machine(&self) -> Result<String, String> {
        wake::Admission::machine(&self.real)
    }
    fn admit(&self, plan: &Plan, role: &str) -> Result<(), wake::AdmitRefusal> {
        let main = main_of(&self.real.root);
        may_take(&main, plan, role, super::allocator::holds::machine_start)?;
        let address = format!("plan:{}", plan.dir);
        if address == self.subject {
            self.admitted.set(true);
        }
        Ok(())
    }
    fn work(&self, plans: &[Plan]) -> Result<fgos_supervision::pull_order::Work, String> {
        wake::Admission::work(&self.real, plans)
    }
    fn list(&self) -> Result<wake::MachineList, String> {
        wake::Admission::list(&self.real)
    }
    fn goal_limits(&self) -> Result<fgos_supervision::pull_notice::GoalLimits, String> {
        wake::Admission::goal_limits(&self.real)
    }
    fn capacity_hold(&self) -> Option<String> {
        wake::Admission::capacity_hold(&self.real)
    }
}

impl wake::Telemetry for DryWake {
    fn emit(&self, span: &wake::WakeSpan) {
        if span.subject == self.subject {
            self.judged.set(true);
        }
    }
}

impl wake::Drain for DryWake {
    fn unhandled(
        &self,
    ) -> Result<Vec<fgos_supervision::queue::RaisedEvent>, fgos_supervision::queue::QueueError>
    {
        Ok(Vec::new())
    }
    fn mark_handled(
        &self,
        _ids: &[String],
        _by: &str,
    ) -> Result<usize, fgos_supervision::queue::QueueError> {
        Ok(0)
    }
    fn raise(
        &self,
        _events: Vec<fgos_supervision::queue::RaisedEvent>,
    ) -> Result<Vec<fgos_supervision::queue::Raised>, fgos_supervision::queue::QueueError> {
        Ok(Vec::new())
    }
}

impl wake::StartSession for DryWake {
    fn start(&self, _persona: &str, _name: &str) -> Result<(), String> {
        Err("dry-run".to_owned())
    }
}

impl wake::StopSession for DryWake {
    fn activity(&self, _persona: &str, _name: &str) -> wake::Activity {
        wake::Activity::Busy
    }
    fn socket_confirmed_dead(&self, _persona: &str, _name: &str) -> bool {
        false
    }
    fn stop(&self, _persona: &str, _name: &str) -> Result<(), String> {
        Err("dry-run".to_owned())
    }
}

impl wake::WakeLog for DryWake {
    fn load(&self) -> wake::WakeState {
        wake::WakeState::default()
    }
    fn save(&self, _state: wake::WakeState) -> Result<(), String> {
        Ok(())
    }
}

/// How many more leads this machine would admit for this project now: the number its presence record publishes.
/// `None` when a fact it rests on cannot be read, never a guess; an unreadable floor counts as no hold, as in
/// admission. The fast-lane reserve is left out on purpose: at `maxLeads` it says 0.
pub(super) fn free_leads(root: &Path) -> Option<u32> {
    let admission = HostAdmission {
        root: root.to_path_buf(),
    };
    if effective_value(root, "watcher.enabled").ok()? != Some(Value::Bool(true))
        || wake::Admission::capacity_hold(&admission).is_some()
    {
        return Some(0);
    }
    // A pool that cannot be read is not fixed mode, though admission's count reads it as such.
    lanes::view(
        &fgos_holder_lock::state_root::lock_root(),
        &fgos_holder_lock::state_root().0,
    )?;
    let capacity = wake::Admission::capacity(&admission).ok()?;
    let plans = HostPortfolio {
        root: root.to_path_buf(),
    }
    .read()
    .ok()?;
    let loads = current_lead_loads(root, &RefCell::new(BTreeSet::new()), &plans).ok()?;
    Some(leads_to_take(&capacity, loads.all))
}

/// The smaller of what `maxLeads` leaves over `load` and the head seats no due lead is about to take.
fn leads_to_take(capacity: &wake::Capacity, load: usize) -> u32 {
    let under_cap = capacity.max_leads.saturating_sub(load);
    let seats = capacity.head_seats.saturating_sub(capacity.due_leads.len());
    u32::try_from(under_cap.min(seats)).unwrap_or(u32::MAX)
}

/// The plans, the work-item record as admission reads it and the items open incidents name: what the allocator's
/// adapters read.
pub(super) fn plans_and_work(
    root: &Path,
) -> Result<(Vec<Plan>, fgos_supervision::pull_order::Work, Vec<String>), String> {
    let plans = HostPortfolio {
        root: root.to_path_buf(),
    }
    .read()?;
    let work = work_facts(root, &plans)?;
    let incidents = open_queue(root)
        .map(|queue| wake::incident_items(&queue, &work))
        .unwrap_or_default();
    Ok((plans, work, incidents))
}

/// What the keeper decided so far, for the rounds a record has used.
pub(super) fn keeper_decisions(root: &Path) -> Result<Vec<keeper::Decision>, String> {
    KeeperHistory {
        root: root.to_path_buf(),
    }
    .snapshot()
    .map(|past| past.decisions)
}

/// What this machine's limits leave now, by the same counts admission and the keeper start by. The running plans in
/// `released` (by directory) take no lead's room. `known` are the plans of the checkout when the caller has read them.
/// `None` when a fact cannot be read; all zeros while the watcher starts nothing.
pub(super) fn room_facts(
    root: &Path,
    known: Option<&[Plan]>,
) -> Option<super::allocator::rooms::Measured> {
    use super::allocator::rooms::Measured;
    let admission = HostAdmission {
        root: root.to_path_buf(),
    };
    if effective_value(root, "watcher.enabled").ok()? != Some(Value::Bool(true))
        || wake::Admission::capacity_hold(&admission).is_some()
    {
        return Some(Measured::default());
    }
    lanes::view(
        &fgos_holder_lock::state_root::lock_root(),
        &fgos_holder_lock::state_root().0,
    )?;
    let capacity = wake::Admission::capacity(&admission).ok()?;
    let plans = match known {
        Some(plans) => Cow::Borrowed(plans),
        None => Cow::Owned(
            HostPortfolio {
                root: root.to_path_buf(),
            }
            .read()
            .ok()?,
        ),
    };
    let machine = machine_id().ok()?;
    let nothing_started = RefCell::new(BTreeSet::new());
    let loads = current_lead_loads(root, &nothing_started, &plans).ok()?;
    let project = wake::Project::project(&HostProject {
        root: root.to_path_buf(),
    })?;
    let waiting = planners_waiting_for_approval(root);
    let (planners, _) =
        live_or_started_planners(root, &nothing_started, &project.id, &waiting).ok()?;
    let worker_lanes = match measured_seats(root).ok()? {
        Some(seats) => seats.free(false),
        None => free_worker_lanes(root).ok()?,
    };
    let payload = crate::active_payload_root().unwrap_or_else(|_| root.to_path_buf());
    let discovering_workflows: BTreeSet<String> =
        fgos_workflow::definition::workflow_catalog(Some(root), &payload, None)
            .ok()?
            .into_iter()
            .filter(|e| e.workflow["runner"]["kind"] == "case")
            .map(|e| e.id)
            .collect();
    let starts = KeeperHistory {
        root: root.to_path_buf(),
    }
    .snapshot()
    .ok()?
    .starts;
    let settings = wake_settings(root);
    let window = settings
        .active_interval_sec
        .saturating_mul(settings.overdue_factor)
        .max(0) as u64;
    let cases = super::item_discovery::item_cases(root);
    let discoveries = discovering(
        &cases,
        &starts,
        &discovering_workflows,
        now_secs().max(0) as u64,
        window,
    )
    .len();
    Some(Measured {
        max_leads: capacity.max_leads,
        fast_lane_leads: capacity.fast_lane_leads,
        head_seats: capacity.head_seats.saturating_sub(capacity.due_leads.len()),
        lead_load: loads.all,
        planner_cap_leads: loads.planner_cap,
        running_fast: supervisor::fast_lead_load(&plans, &machine),
        planners: planners.len(),
        worker_lanes,
        discovery_places: config_count(root, "supervisor.maxDiscoveries")
            .ok()?
            .saturating_sub(discoveries),
    })
}

/// The attempt id of the head markers the keeper writes.
const KEEPER_MARKER: &str = "keeper";
/// How long the seat door is waited for by the marker writes; a busy door leaves every marker as it is.
const MARKER_DOOR_WAIT_MS: u64 = 1_000;

/// Whose head markers are set, and in which pool.
struct HeadMarkers<'a> {
    lock_root: &'a Path,
    state_root: &'a Path,
    project: &'a str,
    ceiling: u64,
    /// The keeper job's interval, `watcher.activeIntervalSec`.
    interval_sec: i64,
}

/// Sets this project's head markers to what `pass` learned: one for each head held for a seat or a floor, keeping its
/// first `since`; the marker of a failed start goes at once; after a complete pass so do the keeper's other markers
/// and the expired ones. A fresh marker a head's own launch wrote stays.
fn set_head_markers(at: &HeadMarkers, pass: &wake::SeatPass) {
    // `ask_seat` takes the seat door itself, so every question is asked before the door is held.
    let mut marked: Vec<(String, lanes::Waiter)> = Vec::new();
    for head in &pass.held {
        let Some(persona) = seat_persona(&head.role) else {
            continue;
        };
        let refused_by = match head.wait {
            wake::SeatWait::Floor => lanes::RefusedBy::Floor,
            wake::SeatWait::Seat => {
                let request = lanes::SeatRequest {
                    project: at.project,
                    kind: persona,
                    role: Some(&head.role),
                    attempt_id: KEEPER_MARKER,
                    ceiling: at.ceiling,
                    replaces: false,
                };
                match lanes::ask_seat(at.lock_root, at.state_root, &request) {
                    // A seat is free, and reserved for another lead of this project.
                    Ok(()) => lanes::RefusedBy::Order,
                    Err(lanes::SeatError::Refused { by: Some(by), .. }) => by,
                    Err(_) => return,
                }
            }
        };
        marked.push((
            lanes::waiter_id(at.project, &head.role),
            lanes::Waiter {
                project: at.project.to_owned(),
                kind: persona.to_owned(),
                role: Some(head.role.clone()),
                attempt_id: KEEPER_MARKER.to_owned(),
                since: 0,
                fresh_until: 0,
                refused_by,
            },
        ));
    }
    let failed: BTreeSet<String> = pass
        .failed
        .iter()
        .map(|role| lanes::waiter_id(at.project, role))
        .collect();
    if marked.is_empty() && lanes::read_waiters(at.lock_root).is_empty() {
        return;
    }
    let Ok(Some(_door)) = lanes::door(at.lock_root, MARKER_DOOR_WAIT_MS) else {
        return;
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    let three_intervals = u64::try_from(at.interval_sec)
        .unwrap_or(0)
        .saturating_mul(3_000);
    for (id, waiter) in lanes::read_waiters(at.lock_root) {
        let other = waiter.project == at.project
            && waiter.kind != lanes::WORKER_KIND
            && !marked.iter().any(|(held, _)| *held == id);
        let gone = failed.contains(&id)
            || (pass.complete && (waiter.attempt_id == KEEPER_MARKER || waiter.fresh_until <= now));
        if other && gone {
            lanes::remove_waiter(at.lock_root, &id);
        }
    }
    for (id, mut waiter) in marked {
        // `write_waiter` keeps the first `since` of a marker that exists.
        waiter.since = now;
        waiter.fresh_until = now.saturating_add(three_intervals.max(lanes::HEAD_FRESH_MS));
        if let Err(why) = lanes::write_waiter(at.lock_root, &id, &waiter) {
            eprintln!("head waiting marker: {why}");
        }
    }
}

/// The goal-list limits the pull's reminder reads.
pub(super) fn goal_limits(
    root: &Path,
) -> Result<fgos_supervision::pull_notice::GoalLimits, String> {
    Ok(fgos_supervision::pull_notice::GoalLimits {
        min_active: config_count(root, "supervisor.goalListMinActive")?,
        review_days: config_count(root, "supervisor.goalListReviewDays")? as u64,
    })
}

struct HostAdmission {
    root: PathBuf,
}

impl HostAdmission {
    /// The reason admission gives the claim it takes: `admitted-order:<criterion code>` of the best-placed item the
    /// plan answers in the pull at `execute`. The door records it only when the take differs from the owner lens's
    /// first item, so no person is asked for it.
    fn admitted_order(&self, plan: &Plan) -> String {
        use fgos_supervision::pull_order as pull;
        let plans = [plan.clone()];
        let code = work_facts(&self.root, &plans).ok().and_then(|work| {
            let incidents = open_queue(&self.root)
                .map(|queue| wake::incident_items(&queue, &work))
                .unwrap_or_default();
            let targets = pull::flow_targets(&plans, &work);
            let order = pull::pull_order(
                &work.view,
                &pull::PullFacts {
                    now: &work.now,
                    flow_targets: &targets,
                    incidents: &incidents,
                    signals: &work.signals,
                },
                pull::EXECUTE,
            );
            let answered = pull::plan_items(plan, &work);
            order
                .ordered
                .iter()
                .find(|o| answered.iter().any(|i| i.id == o.id))
                .map(|o| o.bucket.code().to_owned())
        });
        format!(
            "admitted-order:{}",
            code.unwrap_or_else(|| "unranked".into())
        )
    }
}

impl wake::Admission for HostAdmission {
    fn machine(&self) -> Result<String, String> {
        machine_id()
    }
    fn capacity(&self) -> Result<wake::Capacity, String> {
        let max_leads = required_capacity(&self.root, "supervisor.maxLeads")?;
        let fast_lane_leads = config_count(&self.root, "supervisor.fastLaneLeads")?;
        let (head_seats, due_leads) = match measured_seats(&self.root)? {
            Some(seats) => (seats.free(true), due_leads(&self.root)?),
            None => (free_worker_lanes(&self.root)?, BTreeSet::new()),
        };
        Ok(wake::Capacity {
            max_leads,
            fast_lane_leads,
            head_seats,
            due_leads,
        })
    }

    fn mark_held(&self, pass: &wake::SeatPass) {
        let Ok(ceiling) = required_capacity(&self.root, "workerSlots.ceiling") else {
            return;
        };
        set_head_markers(
            &HeadMarkers {
                lock_root: &fgos_holder_lock::state_root::lock_root(),
                state_root: &fgos_holder_lock::state_root().0,
                project: &seat_project(&self.root),
                ceiling: ceiling as u64,
                interval_sec: wake_settings(&self.root).active_interval_sec,
            },
            pass,
        );
    }

    fn work(&self, plans: &[Plan]) -> Result<fgos_supervision::pull_order::Work, String> {
        work_facts(&self.root, plans)
    }

    fn list(&self) -> Result<wake::MachineList, String> {
        let main = fgos_git::main_checkout_root(&self.root)
            .ok()
            .flatten()
            .unwrap_or_else(|| self.root.clone());
        let list = super::allocator::run::list(&main);
        Ok(wake::MachineList {
            plans: list.plans,
            unlisted: list.unlisted.to_owned(),
        })
    }

    fn goal_limits(&self) -> Result<fgos_supervision::pull_notice::GoalLimits, String> {
        goal_limits(&self.root)
    }

    fn capacity_hold(&self) -> Option<String> {
        fgos_run_supervisor::controller::launch::worker_start_hold(&self.root)
    }

    fn admit(&self, plan: &Plan, role: &str) -> Result<(), wake::AdmitRefusal> {
        self.take_plan(plan, role, super::allocator::holds::machine_start)
    }
}

impl HostAdmission {
    /// Takes `plan` for `role` unless `barred` refuses it: `barred` reads the owner's holds immediately before.
    fn take_plan(
        &self,
        plan: &Plan,
        role: &str,
        mut barred: impl FnMut(&Path, &str, &str) -> Option<String>,
    ) -> Result<(), wake::AdmitRefusal> {
        let main = fgos_git::main_checkout_root(&self.root)
            .map_err(|_| "land-root-unreadable".to_owned())?
            .ok_or("land-root-not-a-repository".to_owned())?;
        let (driver, repo) = GitDriver::open_at(&main)
            .map_err(|_| "land-git-unavailable")?
            .ok_or("land-root-not-a-repository")?;
        let base = trunk_tip(&driver, &repo)?;
        // Read immediately before the plan is taken: a hold placed since the list was composed stops it here.
        may_take(&main, plan, role, &mut barred)?;
        let record = DoorRecord::resolved(&main)?;
        let why = self.admitted_order(plan);
        wake::admit_on_record(&record, plan, role, base.as_str(), &why)
    }
}

/// Whether `role` may take `plan` in the checkout `main` now: what refuses a take before it writes anything, the
/// holds `barred` reads and the plan's claim at origin. The automatic take and the remote-start judgement both ask
/// it. The claim is judged as the door judges it; this role's own claim does not refuse.
fn may_take(
    main: &Path,
    plan: &Plan,
    role: &str,
    mut barred: impl FnMut(&Path, &str, &str) -> Option<String>,
) -> Result<(), wake::AdmitRefusal> {
    let address = format!("plan:{}", plan.dir);
    if let Some(why) = barred(main, &address, role) {
        return Err(why.into());
    }
    let machine = machine_id()?;
    match super::head_claim::origin_holder(main, &machine, &address)? {
        Some(held) if held.host != machine => {
            Err(fgos_work_item::held_other_machine_text(&held.host).into())
        }
        Some(held) if held.holder != role => {
            Err(fgos_work_item::held_claimed_text(&held.holder).into())
        }
        _ => Ok(()),
    }
}

/// The work-item door as the supervision's [`portfolio::ArtifactRecord`]: reads fold the door's view, the claim
/// and status writes are the door's own `claim` and `set` calls (no file written, no commit, no merge-slot wait).
pub(super) struct DoorRecord {
    root: PathBuf,
    caller: super::portfolio::AddCaller,
    /// The detail of the last claim the door refused: the trait answers the code alone.
    refused_detail: RefCell<Option<String>>,
}

impl DoorRecord {
    /// The record as the calling head: the door's claim and set write under its Identity.
    pub(super) fn resolved(root: &Path) -> Result<Self, String> {
        let caller = super::portfolio::resolve_caller().map_err(|e| e.code)?;
        Ok(Self {
            root: root.to_path_buf(),
            caller,
            refused_detail: RefCell::default(),
        })
    }

    /// What the door said about the last claim it refused, taken once.
    pub(super) fn take_refused_detail(&self) -> Option<String> {
        self.refused_detail.take()
    }

    /// A reader of the record: it writes nothing, so no Identity answer is needed.
    fn reader(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            caller: super::portfolio::AddCaller {
                persona: "reader".to_owned(),
                handle: "reader".to_owned(),
                writer: "backlog-reader".to_owned(),
                machine: String::new(),
                is_agent: false,
            },
            refused_detail: RefCell::default(),
        }
    }

    pub(super) fn call(
        &self,
        call: &super::portfolio::DoorCall,
    ) -> Result<Value, super::portfolio::AddRefusal> {
        super::backlog_host::run_call(&self.root, crate::active_payload_root, call, &self.caller)
    }

    /// The door's refusal text: a claim refusal carries its host or role after a colon (`detail`).
    pub(super) fn text(refusal: super::portfolio::AddRefusal) -> String {
        if refusal.code.starts_with("held-") {
            refusal.detail
        } else {
            refusal.code
        }
    }
}

/// One artifact of the record as the facts `plan_on_record` lays over a plan file: the one mapping every reader
/// uses.
pub(super) fn artifact_facts(
    artifact: fgos_work_item::model::item::Artifact,
) -> portfolio::ArtifactFacts {
    let claim = artifact.claim;
    let parked = artifact.lifts.map(|lifts| portfolio::Parked {
        reason: artifact.reason.unwrap_or_default(),
        lifts,
    });
    portfolio::ArtifactFacts {
        status: artifact.status,
        holder: claim.as_ref().map(|c| c.holder.clone()),
        host: claim.as_ref().map(|c| c.host.clone()),
        pin: artifact.host,
        parked,
        widens: artifact.widens,
    }
}

/// The plan and discussion facts of the record of the clone `root` is in, by address; empty outside a repository.
pub(super) fn facts_on_record(
    root: &Path,
    reader: &str,
) -> Result<BTreeMap<String, portfolio::ArtifactFacts>, String> {
    let view = super::backlog_host::view(root, reader).map_err(|r| r.code.to_string())?;
    Ok(view
        .artifacts
        .into_iter()
        .map(|(address, artifact)| (address, artifact_facts(artifact)))
        .collect())
}

/// The rows of the record that carry a pin or a preference, as facts under their ids: a plan inherits them through
/// the rows it cites under `source` (`portfolio::plan_on_record`).
fn pinned_rows(
    root: &Path,
    caller: &super::portfolio::AddCaller,
) -> Vec<(String, portfolio::ArtifactFacts)> {
    super::backlog_host::view(root, &caller.writer)
        .map(|view| {
            view.items
                .into_iter()
                .filter(|(_, item)| item.host.is_some())
                .map(|(id, item)| {
                    (
                        id,
                        portfolio::ArtifactFacts {
                            pin: item.host,
                            ..Default::default()
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

impl portfolio::ArtifactRecord for DoorRecord {
    fn artifacts(&self) -> Result<BTreeMap<String, portfolio::ArtifactFacts>, String> {
        let all = super::backlog_host::read_artifacts(
            &self.root,
            crate::active_payload_root,
            &self.caller,
        )
        .map_err(Self::text)?;
        let artifacts: BTreeMap<String, fgos_work_item::model::item::Artifact> =
            serde_json::from_value(all).map_err(|e| format!("record-unreadable: {e}"))?;
        Ok(artifacts
            .into_iter()
            .map(|(address, artifact)| (address, artifact_facts(artifact)))
            .chain(pinned_rows(&self.root, &self.caller))
            .collect())
    }

    fn item_status(&self, id: &str) -> Result<Option<String>, String> {
        // The folded record, never the `show` verb: its answer for a person also says where the item is placed,
        // which costs a survey of the whole board.
        let view = super::backlog_host::view(&self.root, &self.caller.writer)
            .map_err(|refusal| refusal.code)?;
        Ok(recorded_status(&view, id))
    }

    fn claim(
        &self,
        address: &str,
        holder: &str,
        base: Option<&str>,
        why: &str,
    ) -> Result<(), String> {
        let call = super::portfolio::DoorCall {
            sub: "claim".to_owned(),
            positional: vec![address.to_owned()],
            holder: Some(holder.to_owned()),
            claim_base: base.map(str::to_owned),
            why: Some(why.to_owned()),
            ..Default::default()
        };
        self.call(&call).map(|_| ()).map_err(|refusal| {
            self.refused_detail.replace(Some(refusal.detail.clone()));
            Self::text(refusal)
        })
    }

    fn release(&self, address: &str, holder: &str, why: &str) -> Result<(), String> {
        let call = super::portfolio::DoorCall {
            sub: "claim".to_owned(),
            positional: vec![address.to_owned()],
            holder: Some(holder.to_owned()),
            release: true,
            reason: Some(why.to_owned()),
            ..Default::default()
        };
        self.call(&call).map(drop).map_err(Self::text)
    }

    fn holder_on_origin(&self, address: &str) -> Result<Option<(String, String)>, String> {
        let machine = machine_id()?;
        Ok(
            super::head_claim::origin_holder(&self.root, &machine, address)?
                .map(|held| (held.host, held.holder)),
        )
    }

    fn claim_reopening(&self, address: &str, holder: &str, why: &str) -> Result<(), String> {
        let call = super::portfolio::DoorCall {
            sub: "claim".to_owned(),
            positional: vec![address.to_owned()],
            holder: Some(holder.to_owned()),
            status: Some("open".to_owned()),
            why: Some(why.to_owned()),
            ..Default::default()
        };
        self.call(&call).map(|_| ()).map_err(Self::text)
    }

    fn set_status(&self, address: &str, status: &str) -> Result<(), String> {
        let call = super::portfolio::DoorCall {
            sub: "set".to_owned(),
            positional: vec![address.to_owned()],
            status: Some(status.to_owned()),
            ..Default::default()
        };
        self.call(&call).map(|_| ()).map_err(Self::text)
    }
}

/// Starts a head with the host's own verb: `<host> session start <persona> --name <name> --json`.
struct HostStart<'a> {
    root: PathBuf,
    started: &'a RefCell<BTreeSet<String>>,
}

impl wake::StartSession for HostStart<'_> {
    fn start(&self, persona: &str, name: &str) -> Result<(), String> {
        // Reserve before the attempt: even a failed door may have launched before it lost its reply.
        // Admission and the keeper must not try the same head twice during this wake.
        self.started
            .borrow_mut()
            .insert(format!("head:{persona}-{name}"));
        let out = Command::new(host_binary())
            .args(["session", "start", persona, "--name", name, "--json"])
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("session-start-unavailable: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        Err(refusal_code_of(&out, "session-start"))
    }
}

/// Stops a head with the host's own verb (`<host> session stop <persona> --name <name> --json`) and reads its
/// activity from the terminal host's agent status plus the head's running request tickets.
struct HostStop {
    root: PathBuf,
}

/// A head's request tickets: `Busy` when one is still `running`, `Unknown` when the directory or a ticket cannot be
/// read (never read as "no ticket"), `None` when there is no ticket directory or no running ticket.
fn tickets_activity(dir: &Path) -> Option<wake::Activity> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return Some(wake::Activity::Unknown),
    };
    let mut unreadable = false;
    for entry in entries {
        let Ok(entry) = entry else {
            unreadable = true;
            continue;
        };
        // Only a `.json` file is a ticket: a settled verb leaves its `.log` beside it, which says nothing.
        if entry.path().extension().is_none_or(|e| e != "json") {
            continue;
        }
        match std::fs::read(entry.path())
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        {
            Some(ticket) if ticket["state"] == "running" => return Some(wake::Activity::Busy),
            Some(_) => {}
            None => unreadable = true,
        }
    }
    unreadable.then_some(wake::Activity::Unknown)
}

/// The terminal host's answer for the head's pane: only a live pane whose agent status is `idle` is idle.
fn pane_activity(pane_live: bool, agent_status: Option<&str>) -> wake::Activity {
    match (pane_live, agent_status) {
        (true, Some("idle")) => wake::Activity::Idle,
        (true, Some("working" | "blocked")) => wake::Activity::Busy,
        _ => wake::Activity::Unknown,
    }
}

/// `Some` when the lineage's request tickets decide its activity (`Busy`, or `Unknown` when unreadable).
fn lineage_tickets(root: &Path, lineage: &str) -> Option<wake::Activity> {
    tickets_activity(&root.join(".fgos/runtime/head-tickets").join(lineage))
}

/// A head's activity from its lineage under `root`: tickets first, then its placement, then `pane` (the terminal
/// host's view of that placement).
fn head_activity(
    root: &Path,
    lineage: &str,
    pane: impl FnOnce(&fgos_session_host::Placement, &Path) -> wake::Activity,
) -> wake::Activity {
    if let Some(running) = lineage_tickets(root, lineage) {
        return running;
    }
    let file = placement_file(root, lineage);
    let Some(value) = std::fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
    else {
        return wake::Activity::Unknown;
    };
    let Ok(placement) =
        serde_json::from_value::<fgos_session_host::Placement>(value["placement"].clone())
    else {
        return wake::Activity::Unknown;
    };
    pane(
        &placement,
        Path::new(value["runDir"].as_str().unwrap_or_default()),
    )
}

fn host_pane_activity(placement: &fgos_session_host::Placement, run_dir: &Path) -> wake::Activity {
    let backend = fgos_run_supervisor::terminal_slot::Backend::from_env(run_dir);
    let core = backend.core();
    let seen = fgos_session_host::Panes::inspect(
        &core,
        &placement.key,
        fgos_terminal_control::core::Want {
            foreground: false,
            activity: true,
            detail: false,
        },
    );
    let live = seen.pane == fgos_terminal_control::port::PaneState::Live;
    classify_pane(
        live,
        seen.activity.as_ref().map(|a| a.state.as_str()),
        || {
            core.read(&placement.key, Some(LOGIN_SCREEN_LINES), None)
                .ok()
        },
    )
}

/// A pane's activity: a pane that is working or blocked is `Busy` whatever its text says, and only an idle live pane
/// is read for the agent CLI's own login notice (`LoggedOut`). The screen is read lazily, never for a working pane.
fn classify_pane(
    live: bool,
    agent_status: Option<&str>,
    screen: impl FnOnce() -> Option<String>,
) -> wake::Activity {
    match pane_activity(live, agent_status) {
        wake::Activity::Idle if screen().is_some_and(|s| screen_shows_dead_login(&s)) => {
            wake::Activity::LoggedOut
        }
        seen => seen,
    }
}

/// How many lines of a pane are read for the dead-login wording.
const LOGIN_SCREEN_LINES: u32 = 30;

/// How many of the last non-empty lines of an idle pane can hold the CLI's own login notice.
const LOGIN_NOTICE_TAIL: usize = 6;

/// Whether an idle pane shows the agent CLI's own dead-login notice (`Not logged in · Please run /login`) at its
/// prompt. The reader is the agent protocol's own classifier, tried for every CLI it knows, over the last few lines
/// only: older scrollback is tool output or the agent's own text. A `fatal:` line is git speaking (`fatal:
/// Authentication failed for ...`), never the CLI's notice, and the classifier would otherwise strip that label.
/// Silence is never read as logged out.
fn screen_shows_dead_login(screen: &str) -> bool {
    let mut tail: Vec<&str> = screen
        .lines()
        .filter(|l| !l.trim().is_empty())
        .rev()
        .take(LOGIN_NOTICE_TAIL)
        .filter(|l| !l.trim_start().to_lowercase().starts_with("fatal:"))
        .collect();
    tail.reverse();
    let tail = tail.join("\n");
    fgos_agent_protocol::direct::CLIS
        .iter()
        .filter_map(|cli| fgos_agent_protocol::terminal::adapter_for(cli))
        .any(|adapter| {
            adapter.classify_blocked(&tail) == Some(fgos_agent_protocol::BlockedReason::Login)
        })
}

/// A lead started by hand holds a short role (`lead:<LANE>`) and has no head lineage; the wake door names it by that
/// role, in the place of a head name.
fn is_short_role(name: &str) -> bool {
    wake::is_short_lead_role(name)
}

/// The argv of `session stop` for a head, or for the lead that holds the short role `name`.
fn stop_argv<'a>(persona: &'a str, name: &'a str) -> Vec<&'a str> {
    if is_short_role(name) {
        vec!["session", "stop", "--role", name, "--json"]
    } else {
        vec!["session", "stop", persona, "--name", name, "--json"]
    }
}

fn short_role_lineage(holder: &fgos_identity::directory::Listed) -> Option<String> {
    holder
        .ids
        .as_ref()
        .and_then(|ids| ids.head.as_ref())
        .map(|h| format!("{}-{}", h.persona, h.name))
}

/// The activity of the lead holding the short `role`: the pane of the terminal slot its Identity record names. When the
/// record names a head lineage, that lineage's running request tickets count as they do for a head, and its run directory
/// is where the terminal endpoint is read from. A role nobody holds, or a holder with no slot, is `Unknown`, never `Idle`.
fn short_role_activity(
    root: &Path,
    role: &str,
    pane: impl FnOnce(&fgos_session_host::Placement, &Path) -> wake::Activity,
) -> wake::Activity {
    let Ok(Some(holder)) = role_holder(root, role) else {
        return wake::Activity::Unknown;
    };
    let lineage = short_role_lineage(&holder);
    if let Some(running) = lineage.as_deref().and_then(|l| lineage_tickets(root, l)) {
        return running;
    }
    let key = holder
        .ids
        .as_ref()
        .and_then(|ids| ids.terminal.as_ref())
        .and_then(|t| t.key.clone());
    let Some(key) = key else {
        return wake::Activity::Unknown;
    };
    let run_dir = lineage
        .as_deref()
        .and_then(|l| {
            let file = placement_file(root, l);
            let value = serde_json::from_slice::<Value>(&std::fs::read(file).ok()?).ok()?;
            value["runDir"].as_str().map(PathBuf::from)
        })
        .unwrap_or_else(|| root.to_path_buf());
    match serde_json::from_value::<fgos_session_host::Placement>(
        json!({"host": "terminal", "key": key}),
    ) {
        Ok(placement) => pane(&placement, &run_dir),
        Err(_) => wake::Activity::Unknown,
    }
}

impl wake::StopSession for HostStop {
    fn activity(&self, persona: &str, name: &str) -> wake::Activity {
        if is_short_role(name) {
            return short_role_activity(&self.root, name, host_pane_activity);
        }
        head_activity(&self.root, &format!("{persona}-{name}"), host_pane_activity)
    }

    fn stop(&self, persona: &str, name: &str) -> Result<(), String> {
        self.run_stop(&stop_argv(persona, name))?;
        let role = if is_short_role(name) {
            name.to_owned()
        } else {
            format!("head:{persona}-{name}")
        };
        forget_idle(&self.root, &role);
        Ok(())
    }

    fn socket_confirmed_dead(&self, persona: &str, name: &str) -> bool {
        let role = if is_short_role(name) {
            name.to_owned()
        } else {
            format!("head:{persona}-{name}")
        };
        let heads = BTreeSet::from([role]);
        !dead_sockets_of(
            &self.root,
            &heads,
            &fgos_run_supervisor::controller::scope::SystemEndDead::new(),
        )
        .is_empty()
    }
}

/// The argv of `session stop` that retires a head with reason `sleep`. The stop door takes the plan as a
/// repo-relative path, while a record names the plan by its directory name.
fn sleep_argv<'a>(
    persona: &'a str,
    name: &'a str,
    wake_at: &'a str,
    plan_dir: Option<&str>,
) -> Vec<String> {
    let mut argv: Vec<String> = [
        "session",
        "stop",
        persona,
        "--name",
        name,
        "--reason",
        "sleep",
        "--wake-at",
        wake_at,
    ]
    .map(str::to_owned)
    .into();
    if let Some(dir) = plan_dir {
        argv.extend(["--plan".to_owned(), format!("plans/{dir}")]);
    }
    argv.push("--json".to_owned());
    argv
}

/// Drop a head's idle-since entry once it ends, so a successor never inherits the old idle timestamp.
fn forget_idle(root: &Path, role: &str) {
    let dir = state_dir(root, "keeper");
    let Some(mut since) =
        read_json(&dir.join("idle-since.json")).and_then(|v| v.as_object().cloned())
    else {
        return;
    };
    if since.remove(role).is_some() {
        let _ = write_json(&dir, "idle-since.json", &Value::Object(since));
    }
}

impl HostStop {
    /// Retire a head with reason `sleep`; `plan` is the plan its records name. Phase 16's stop writes
    /// the sleep fields and the handoff, so nothing is written from here.
    fn sleep(
        &self,
        persona: &str,
        name: &str,
        wake_at: &str,
        plan: Option<&str>,
    ) -> Result<(), String> {
        let argv = sleep_argv(persona, name, wake_at, plan);
        self.run_stop(&argv.iter().map(String::as_str).collect::<Vec<_>>())?;
        forget_idle(&self.root, &format!("head:{persona}-{name}"));
        Ok(())
    }

    fn run_stop(&self, argv: &[&str]) -> Result<(), String> {
        let out = Command::new(host_binary())
            .args(argv)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("session-stop-unavailable: {e}"))?;
        let answer =
            serde_json::from_str::<Value>(String::from_utf8_lossy(&out.stdout).trim()).ok();
        if out.status.success() {
            // A stop the host declined (a lead with no run supervisor, a role nobody holds) still exits 0: only
            // `stopped: true` means the head ended.
            let data = answer.as_ref().map(|v| &v["data"]);
            return match data.and_then(|d| d["stopped"].as_bool()) {
                Some(true) => Ok(()),
                Some(false) => Err(data
                    .and_then(|d| d["reason"].as_str())
                    .unwrap_or("not-stopped")
                    .to_owned()),
                None => Err("session-stop-unreadable".to_owned()),
            };
        }
        Err(refusal_code_of(&out, "session-stop"))
    }
}

/// The refusal of a failed host verb run as a child: the code (the `code` of a JSON answer on stdout, else the code
/// the native host prints first on stderr as `fgos: <code>: <detail>`, else `<verb>-exit-<status>`), followed by
/// `: <message>` when the host gave one (the JSON `message` or `why`, else the stderr detail), on one bounded line.
fn refusal_code_of(out: &std::process::Output, verb: &str) -> String {
    const MESSAGE_LIMIT: usize = 200;
    let answer = serde_json::from_str::<Value>(String::from_utf8_lossy(&out.stdout).trim()).ok();
    let printed = || {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let (code, detail) = stderr
            .lines()
            .find_map(|l| l.strip_prefix("fgos: "))?
            .split_once(": ")?;
        let well_formed = !code.is_empty()
            && code
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'));
        well_formed.then(|| (code.to_owned(), detail.to_owned()))
    };
    let (code, message) = match answer
        .as_ref()
        .and_then(|v| v["code"].as_str().map(str::to_owned))
    {
        Some(code) => {
            let said = answer.as_ref().and_then(|v| {
                v["message"]
                    .as_str()
                    .or_else(|| v["why"].as_str())
                    .map(str::to_owned)
            });
            (code, said.or_else(|| printed().map(|(_, d)| d)))
        }
        None => match printed() {
            Some((code, detail)) => (code, Some(detail)),
            None => (
                format!("{verb}-exit-{}", out.status.code().unwrap_or(-1)),
                None,
            ),
        },
    };
    let one_line = message
        .as_deref()
        .map(|m| m.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|m| !m.is_empty());
    match one_line {
        Some(m) => {
            let bounded: String = m.chars().take(MESSAGE_LIMIT).collect();
            format!("{code}: {bounded}")
        }
        None => code,
    }
}

struct WakeLogFile {
    root: PathBuf,
}

impl wake::WakeLog for WakeLogFile {
    fn load(&self) -> wake::WakeState {
        let Some(v) = read_json(&state_dir(&self.root, "supervision").join("wake.json")) else {
            return wake::WakeState::default();
        };
        wake::WakeState {
            last_attempt: v["lastAttempt"].as_i64(),
            failures: v["failures"].as_u64().unwrap_or(0) as u32,
        }
    }

    fn save(&self, state: wake::WakeState) -> Result<(), String> {
        write_json(
            &state_dir(&self.root, "supervision"),
            "wake.json",
            &json!({"lastAttempt": state.last_attempt, "failures": state.failures}),
        )
    }
}

/// The asker of an answered question, read from the owner-question store.
struct StoreAskers {
    root: PathBuf,
}

impl supervisor::Askers for StoreAskers {
    fn asker(&self, question_id: &str) -> Option<supervisor::Asker> {
        use fgos_questions::store::{fold, LogOpener};
        let log = super::questions::HostLogOpener::reader()
            .open(&self.root)
            .ok()??;
        let folded = fold(&log.read().ok()?);
        let question = folded.get(question_id)?;
        let asker = &question.asked.asker;
        let role = asker.head_roles().next()?.clone();
        let persona = asker.persona.clone()?;
        Some(supervisor::Asker {
            role,
            persona,
            machine: Some(asker.machine.clone()).filter(|m| !m.is_empty()),
        })
    }

    fn here(&self) -> Option<String> {
        fgos_identity::machine::read(&fgos_holder_lock::state_root().0).ok()
    }
}

/// The claims of the work-item record, by address: who holds each, for the queue to decide whose an event is.
struct RecordClaimHosts {
    root: PathBuf,
}

impl fgos_supervision::queue::Owners for RecordClaimHosts {
    fn claim_hosts(&self) -> BTreeMap<String, String> {
        super::backlog_host::view(&self.root, "supervision-owner")
            .map(|view| {
                view.artifacts
                    .into_iter()
                    .filter_map(|(address, a)| Some((address, a.claim?.host)))
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// The secretary's head role: the one conversation head whose owner input the keeper watches.
const SECRETARY_ROLE: &str = "head:secretary-miu";

/// Whether an open owner question was asked after the secretary last started (a start is the only
/// moment she rereads the question store). Read through the question store's own door; an
/// unreadable store is a failed source, never "nothing waiting". Mail to her is not a fact here:
/// `mailbox send --wake` already reaches her, and the mailbox has no by-role unread read.
struct StoreOwnerInput {
    root: PathBuf,
}

impl sources::OwnerInput for StoreOwnerInput {
    fn unseen(&self) -> Result<Option<String>, sources::SourceError> {
        use fgos_questions::store::{fold, LogOpener, State};
        let failed = |e: String| sources::SourceError(format!("questions-unreadable: {e}"));
        let (persona, name) = head_target(SECRETARY_ROLE).unwrap_or_default();
        // A project that never ran a secretary has none to start or wake.
        let Some(placement) = read_json(&placement_file(&self.root, &format!("{persona}-{name}")))
        else {
            return Ok(None);
        };
        let started = placement["startedAt"]
            .as_str()
            .and_then(fgos_identity::text::iso_utc_secs)
            .unwrap_or(0);
        let Some(log) = super::questions::HostLogOpener::reader()
            .open(&self.root)
            .map_err(|e| failed(e.code.to_string()))?
        else {
            return Ok(None);
        };
        let events = log.read().map_err(|e| failed(e.code.to_string()))?;
        // The newest unseen question names the decision: a later one is a new reason to wake her.
        Ok(fold(&events)
            .questions()
            .filter(|q| {
                q.state == State::Open
                    && !q
                        .asked
                        .asker
                        .head_roles()
                        .any(|role| role.starts_with("head:secretary"))
                    && fgos_identity::text::iso_utc_secs(&q.asked.asked_at)
                        .is_none_or(|asked| asked >= started)
            })
            .max_by_key(|q| {
                (
                    fgos_identity::text::iso_utc_secs(&q.asked.asked_at),
                    q.asked.id.clone(),
                )
            })
            .map(|q| q.asked.id.clone()))
    }
}

/// The keeper's sleep rule over real heads: pane and ticket activity through `HostStop`, idle time
/// from the first tick that saw the head idle (a head seen busy forgets it), the stop door for the
/// retire.
struct KeeperSleepers {
    root: PathBuf,
}

impl KeeperSleepers {
    fn idle_file(&self) -> PathBuf {
        state_dir(&self.root, "keeper").join("idle-since.json")
    }
}

/// Records when `role` entered `Idle` (or forgets it when not `Idle`) under `.fgos/runtime/keeper/idle-since.json`.
/// Returns the epoch seconds of the current idle period while `Idle`.
fn update_idle_since(root: &Path, role: &str, activity: wake::Activity, now: i64) -> Option<i64> {
    let dir = state_dir(root, "keeper");
    let mut since = read_json(&dir.join("idle-since.json"))
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let (instant, changed) = if activity == wake::Activity::Idle {
        if let Some(existing) = since.get(role).and_then(Value::as_i64) {
            (Some(existing), false)
        } else {
            since.insert(role.to_owned(), json!(now));
            (Some(now), true)
        }
    } else {
        (None, since.remove(role).is_some())
    };
    if changed {
        let _ = write_json(&dir, "idle-since.json", &Value::Object(since));
    }
    instant
}

impl keeper::Sleepers for KeeperSleepers {
    fn activity(&self, role: &str) -> wake::Activity {
        use wake::StopSession;
        let Some((persona, name)) = head_target(role) else {
            return wake::Activity::Unknown;
        };
        let seen = HostStop {
            root: self.root.clone(),
        }
        .activity(persona, name);
        update_idle_since(&self.root, role, seen, now_secs());
        seen
    }

    /// A conversation head that holds its own session, or has an open or unrecorded talk, is held for a bounded time
    /// and asked to record first.
    fn may_retire(&self, role: &str) -> bool {
        use fgos_session_host::rotation::conversation::{hold, Hold, HoldFacts};
        let Some((persona, name)) = head_target(role) else {
            return true;
        };
        if !super::conversation::is_conversation(&self.root, persona) {
            return true;
        }
        let talk = super::conversation::talk_now(&self.root, persona, name);
        let mut facts = HoldFacts {
            held: false,
            pending_question: super::conversation::pending_question(&self.root, role),
            unrecorded: talk.as_ref().is_some_and(|t| t.unrecorded),
            owner_at_ms: talk.as_ref().map(|t| t.at_ms),
        };
        let millis = |key: &str| {
            required_capacity(&self.root, key)
                .ok()
                .and_then(|v| i64::try_from(v).ok())
                .map(|secs| secs.saturating_mul(1000))
        };
        let (Some(quiet), Some(max)) = (
            millis("watcher.conversationQuietSec"),
            millis("watcher.conversationHoldMaxSec"),
        ) else {
            return true;
        };
        let dir = state_dir(&self.root, "keeper");
        let mut holds = read_json(&dir.join("conversation-holds.json"))
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        let before = holds.clone();
        let now = now_secs().saturating_mul(1000);
        // The head's own hold counts from its own instant, not from an older deferral.
        let held = super::conversation::held_since(&self.root, persona, name, now, max);
        facts.held = held.is_some();
        let since = held
            .or_else(|| holds.get(role).and_then(|h| h["sinceMs"].as_i64()))
            .unwrap_or(now);
        let mut asked = holds.get(role).and_then(|h| h["askedMs"].as_i64());
        let answer = hold(facts, since, asked, now, quiet, max);
        if answer == Hold::AskToRecord && type_record_line(&self.root, role) {
            asked = Some(now);
        }
        if answer == Hold::Go {
            holds.remove(role);
        } else {
            holds.insert(role.to_owned(), json!({"sinceMs": since, "askedMs": asked}));
        }
        if holds != before {
            let _ = write_json(&dir, "conversation-holds.json", &Value::Object(holds));
        }
        answer == Hold::Go
    }

    fn idle_secs(&self, role: &str, now: i64) -> Option<i64> {
        read_json(&self.idle_file())?[role]
            .as_i64()
            .map(|since| now - since)
    }

    fn sleep(&self, order: &keeper::SleepOrder) -> Result<(), String> {
        let (persona, name) = head_target(&order.role).ok_or("keeper-sleep-role-unknown")?;
        let plan = order
            .records
            .iter()
            .find(|(_, step)| step == "lead")
            .map(|(item, _)| item.as_str());
        HostStop {
            root: self.root.clone(),
        }
        .sleep(persona, name, &order.wake_at, plan)
    }
}

/// Types the request to record into the pane of `role`; false when nothing was submitted (a draft in the composer,
/// no pane).
fn type_record_line(root: &Path, role: &str) -> bool {
    use fgos_session_host::known_versions::FileVersionRecord;
    use fgos_session_host::pane_io::{PaneIo, TypedWake};
    let Ok(session) = session_of(role) else {
        return false;
    };
    let Ok(pane) = pane_of(&session) else {
        return false;
    };
    let cli = session
        .ids
        .as_ref()
        .and_then(|ids| ids.cli_session.as_ref());
    let backend = fgos_run_supervisor::terminal_slot::Backend::from_env(root);
    let core = proving_pane(
        backend.core(),
        &session,
        cli.and_then(|process| process.pid),
        cli.and_then(|process| process.start_time.as_deref()),
    );
    let known = FileVersionRecord::at(&fgos_holder_lock::state_root::state_root().0);
    matches!(
        PaneIo::new(&core, &pane).typed_wake(
            &session.cli,
            None,
            fgos_session_host::rotation::conversation::RECORD_LINE,
            &known,
        ),
        TypedWake::Submitted
    )
}

/// Retire the live heads whose records all wait and whose panes are idle. Never blocks the wake: a
/// config that cannot be read, or a stop that fails, leaves the head for the next run.
fn sleep_idle_heads(
    root: &Path,
    records: &[keeper::Input],
    due: &BTreeSet<String>,
    sleepers: &KeeperSleepers,
) -> BTreeSet<String> {
    let Ok(limit) = required_capacity(root, "watcher.conversationSleepMaxSec") else {
        return BTreeSet::new();
    };
    let settings = keeper::SleepSettings {
        conversation_max_sec: i64::try_from(limit).unwrap_or(i64::MAX),
        conversation_personas: config_strings(root, "watcher.conversationPersonas"),
    };
    keeper::run_sleeps(records, due, now_secs(), &settings, sleepers)
        .into_iter()
        .map(|(order, _)| order.role)
        .collect()
}

/// The placement record file of a head lineage (`<persona>-<name>`): where it was placed, the activation it
/// started on and its run directory. The one place this path is spelled.
fn placement_file(root: &Path, lineage: &str) -> PathBuf {
    root.join(".fgos/runtime/session-rotation")
        .join(lineage)
        .join("placement.json")
}

/// A head's placement record, read by its role.
fn head_placement(root: &Path, role: &str) -> Option<Value> {
    let (persona, name) = head_target(role)?;
    read_json(&placement_file(root, &format!("{persona}-{name}")))
}

/// The keeper's release rule over real heads: the activation the project runs now, the one a head recorded at
/// start, the ledger of orders already given, and the existing `session rotate` door with reason `release`.
struct KeeperReleases {
    root: PathBuf,
}

impl KeeperReleases {
    fn ledger_file(&self) -> PathBuf {
        state_dir(&self.root, "keeper").join("release-orders.json")
    }
}

impl keeper::Releases for KeeperReleases {
    fn active(&self) -> Option<String> {
        let activation = fgos_host_runtime::activation::ready_activation(&self.root)?;
        activation["activationId"]
            .as_str()
            .map(str::to_owned)
            .filter(|id| !id.is_empty())
    }

    fn started_on(&self, role: &str) -> Option<String> {
        head_placement(&self.root, role)?["activationId"]
            .as_str()
            .map(str::to_owned)
    }

    fn ordered(&self, role: &str) -> Option<String> {
        read_json(&self.ledger_file())?[role]
            .as_str()
            .map(str::to_owned)
    }

    fn rotate(&self, order: &keeper::ReleaseOrder) -> Result<(), String> {
        let (persona, name) = head_target(&order.role).ok_or("keeper-release-role-unknown")?;
        let ledger_of = |ordered: Option<&str>| -> Result<(), String> {
            let mut ledger = read_json(&self.ledger_file())
                .and_then(|v| v.as_object().cloned())
                .unwrap_or_default();
            match ordered {
                Some(activation) => ledger.insert(order.role.clone(), json!(activation)),
                None => ledger.remove(&order.role),
            };
            write_json(
                &state_dir(&self.root, "keeper"),
                "release-orders.json",
                &Value::Object(ledger),
            )
        };
        let before = keeper::Releases::ordered(self, &order.role);
        ledger_of(Some(&order.activation))?;
        let output = Command::new(host_binary())
            .args(release_rotate_args(persona, name))
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("session-rotate-unavailable: {e}"))?;
        if output.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stderr.contains("rotation-in-progress") || stdout.contains("rotation-in-progress") {
            // No release rotation ran: the head is not ordered onto this activation, so the next tick asks again.
            ledger_of(before.as_deref())?;
            return Ok(());
        }
        Err(format!(
            "session-rotate-exit-{}: {}",
            output.status.code().unwrap_or(-1),
            stderr.trim()
        ))
    }
}

/// The argv of the rotation the keeper orders for a head on an old release.
fn release_rotate_args<'a>(persona: &'a str, name: &'a str) -> [&'a str; 8] {
    [
        "session", "rotate", persona, "--name", name, "--reason", "release", "--json",
    ]
}

/// The keeper's login rule over real heads: a head's lease is the selection record in its run directory, and
/// the refresh is `refresh_ahead`, which also pushes the store's login into every live home of the account.
struct KeeperLogins {
    root: PathBuf,
    /// Account key to the lease facts `refresh_ahead` needs.
    leases: RefCell<BTreeMap<String, Lease>>,
}

/// One account's lease facts from a head's selection record.
#[derive(Clone)]
struct Lease {
    provider: String,
    account_id: String,
    source: Value,
    /// The runtime directory the selection recorded for credential write-back; `None` takes the default.
    runtime_dir: Option<PathBuf>,
}

/// How long the keeper waits for an account lock: a busy account is skipped and retried next tick.
const KEEPER_LOGIN_LOCK_WAIT_MS: u64 = 2_000;

impl keeper::Logins for KeeperLogins {
    fn account_of(&self, role: &str) -> Option<String> {
        let placement = head_placement(&self.root, role)?;
        let run_dir = Path::new(placement["runDir"].as_str()?);
        let selection = read_json(&run_dir.join("provider-capacity-selection.json"))?;
        if selection["status"] != "selected" {
            return None;
        }
        let provider = selection["provider"].as_str()?;
        let account = selection["accountId"].as_str()?;
        let source = selection["credentialSource"].clone();
        if !source.is_object() {
            return None;
        }
        let key = format!("{provider}/{account}");
        let runtime_dir = selection
            .pointer("/credentialWriteBack/runtimeDir")
            .and_then(Value::as_str)
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from);
        self.leases.borrow_mut().insert(
            key.clone(),
            Lease {
                provider: provider.into(),
                account_id: account.into(),
                source,
                runtime_dir,
            },
        );
        Some(key)
    }

    fn refresh(&self, account: &str) -> Result<(), String> {
        let lease = self
            .leases
            .borrow()
            .get(account)
            .cloned()
            .ok_or("keeper-login-account-unknown")?;
        let runtime_dir = lease
            .runtime_dir
            .or_else(fgos_execution_engine::accounts::host::default_runtime_dir)
            .ok_or("keeper-login-runtime-dir-unknown")?;
        let outcome = super::unit_run_host::execution::refresh_login(
            &lease.provider,
            &lease.account_id,
            &lease.source,
            &runtime_dir,
            super::unit_run_host::execution::RefreshWindow {
                seat_timeout_ms: None,
                lock_wait_ms: Some(KEEPER_LOGIN_LOCK_WAIT_MS),
            },
        );
        match outcome.status {
            "renewed" | "skipped" | "fresh" => Ok(()),
            status => Err(format!("{status}: {}", outcome.reason)),
        }
    }
}

/// The keeper's release rule: rotates each live head on an old release, never one just put to sleep.
fn rule_release_rotations(
    root: &Path,
    heads: &BTreeSet<String>,
    slept: &BTreeSet<String>,
    sleepers: &KeeperSleepers,
    queue: &Queue,
) {
    for (order, result) in keeper::run_release_rotations(
        heads,
        slept,
        sleepers,
        &KeeperReleases {
            root: root.to_path_buf(),
        },
    ) {
        if let Err(code) = result {
            raise_tending_failure(queue, "release-rotation", &order.role, &code);
        }
    }
}

/// The keeper's login rule: keeps each live head's account login fresh.
fn rule_login_refresh(root: &Path, heads: &BTreeSet<String>, queue: &Queue) {
    for (account, result) in keeper::refresh_logins(
        heads,
        &KeeperLogins {
            root: root.to_path_buf(),
            leases: RefCell::new(BTreeMap::new()),
        },
    ) {
        if let Err(code) = result {
            raise_tending_failure(queue, "login-refresh", &account, &code);
        }
    }
}

pub(super) fn is_lead_role(role: &str) -> bool {
    role.starts_with("head:lead-") || role.starts_with("lead:")
}

fn lead_tickets(root: &Path, role: &str) -> Option<wake::Activity> {
    if let Some((persona, name)) = head_target(role) {
        return lineage_tickets(root, &format!("{persona}-{name}"));
    }
    if is_short_role(role) {
        return role_holder(root, role)
            .ok()
            .flatten()
            .and_then(|holder| short_role_lineage(&holder))
            .and_then(|lineage| lineage_tickets(root, &lineage));
    }
    None
}

fn lead_pane_activity(root: &Path, role: &str) -> wake::Activity {
    use wake::StopSession;
    let host = HostStop {
        root: root.to_path_buf(),
    };
    if let Some((persona, name)) = head_target(role) {
        host.activity(persona, name)
    } else if is_short_role(role) {
        host.activity("lead", role)
    } else {
        wake::Activity::Unknown
    }
}

/// Mails an idle lead that has unfinished work, once per idle period after one `watcher.idleIntervalSec`: a lead whose
/// turn ended on an API error, or that stopped to wait for something that finished without telling it, goes on without
/// a person or the supervisor. An unread mail is then nudged and raised by [`nudge_idle_heads`].
fn wake_idle_lead(root: &Path, role: &str, plan: &str, since: i64, now: i64) {
    let after = if idle_limit_sec(root) <= 0 {
        0
    } else {
        config_int(root, "watcher.idleIntervalSec", 900)
    };
    let dir = state_dir(root, "keeper");
    let mut woken = read_json(&dir.join("lead-wakes.json"))
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let last = woken.get(role).and_then(Value::as_i64);
    // A lead whose question the owner has not answered stopped on purpose.
    if !watcher::lead_wake_due(since, now, after, last) || has_open_question(root, role) {
        return;
    }
    let text = format!(
        "Your turn ended and plan {plan} still has unfinished phases with no running ticket. Read the state of your \
         last step and go on; if you are waiting for someone, say for whom."
    );
    let sent = std::process::Command::new(host_binary())
        .args(["mailbox", "send", "--to", role, "--wake", "--"])
        .arg(text)
        .current_dir(root)
        .output()
        .is_ok_and(|out| out.status.success());
    // A refused send is tried again by the next run.
    if sent {
        woken.insert(role.to_owned(), json!(since));
        let _ = write_json(&dir, "lead-wakes.json", &Value::Object(woken));
    }
}

/// Raises `lead-turn-ended` once per idle period for each live lead (`head:lead-` or `lead:`) of a
/// running plan on this machine whose pane is idle, with no running request ticket and unfinished
/// phases left, and mails that lead ([`wake_idle_lead`]). Never reads a pane for a non-lead head. A lead in
/// `on_purpose` stopped on purpose: no event and no mail, and its idle period starts again when it leaves the set.
fn raise_ended_leads(
    root: &Path,
    plans: &[Plan],
    slept: &BTreeSet<String>,
    on_purpose: &BTreeSet<String>,
    queue: &Queue,
) {
    let Ok(machine) = machine_id() else {
        return;
    };
    let Some(project) = wake::Project::project(&HostProject {
        root: root.to_path_buf(),
    }) else {
        return;
    };
    let mut seen_roles = BTreeSet::new();
    for plan in plans {
        if plan.status != "running"
            || matches!(
                portfolio::placement(plan, &machine),
                portfolio::Placement::Elsewhere(_)
            )
        {
            continue;
        }
        let Some(role) = plan.lead.as_deref() else {
            continue;
        };
        if !is_lead_role(role) || slept.contains(role) || !seen_roles.insert(role.to_owned()) {
            continue;
        }
        // The mail goes once per idle period, so an old clock would keep it silent after it may work again.
        if on_purpose.contains(role) {
            update_idle_since(root, role, wake::Activity::Busy, now_secs());
            continue;
        }
        let holder = wake::Identity::holder(
            &HostIdentity {
                root: root.to_path_buf(),
            },
            role,
        );
        if !matches!(holder, wake::Holder::Live { project_id } if project_id == project.id) {
            continue;
        }
        let now = now_secs();
        let running_ticket = lead_tickets(root, role);
        if running_ticket.is_some() {
            update_idle_since(root, role, wake::Activity::Busy, now);
            continue;
        }
        let activity = lead_pane_activity(root, role);
        let idle_since = update_idle_since(root, role, activity, now);
        let Some(decision) = watcher::lead_turn_ended(activity, running_ticket, plan) else {
            continue;
        };
        let Some(since) = idle_since else {
            continue;
        };
        // A failed raise is tried again by the next run: the event id names the idle period.
        let _ = queue.raise(vec![decision.into_event(role, &iso_of(since))]);
        wake_idle_lead(root, role, &plan.dir, since, now);
    }
}

/// This machine's owner questions, folded; empty when the question log cannot be read, which reads as "not over".
fn question_states(root: &Path) -> impl Fn(&str) -> Option<fgos_questions::store::State> {
    use fgos_questions::store::{fold, LogOpener};
    let folded = super::questions::HostLogOpener::reader()
        .open(root)
        .ok()
        .flatten()
        .and_then(|log| log.read().ok())
        .map(|events| fold(&events));
    move |id| Some(folded.as_ref()?.get(id)?.state)
}

/// The status word the record holds for `id`: an item's layer-b status before its status, else the status of the
/// plan or discussion at that address. None when the record knows no such thing.
fn recorded_status(view: &View, id: &str) -> Option<String> {
    match view.items.get(id) {
        Some(item) => Some(item.status_b.as_ref().unwrap_or(&item.status).clone()),
        None => view.artifact(id)?.status.clone(),
    }
}

/// The facts of [`park::lifted_phases`]: the record is read once, on the first row asked about, however many phases
/// wait.
struct HostLiftFacts<Q, R> {
    question: Q,
    record: R,
    view: OnceCell<Option<View>>,
}

impl<Q, R> park::LiftFacts for HostLiftFacts<Q, R>
where
    Q: Fn(&str) -> Option<fgos_questions::store::State>,
    R: Fn() -> Option<View>,
{
    fn question_answered(&self, id: &str) -> bool {
        use fgos_questions::store::State;
        matches!(
            (self.question)(id),
            Some(State::Answered | State::Acked | State::Defaulted)
        )
    }
    fn row_done(&self, id: &str) -> bool {
        self.view
            .get_or_init(|| (self.record)())
            .as_ref()
            .is_some_and(|view| recorded_status(view, id).as_deref() == Some("done"))
    }
}

/// Wakes the one who has to act on a parked phase whose wait is over ([`park::wake_lifted`]), for this machine's plans.
fn rule_park_lifted(root: &Path, plans: &[Plan], queue: &Queue) {
    let (Ok(machine), Some(project)) = (
        machine_id(),
        wake::Project::project(&HostProject {
            root: root.to_path_buf(),
        }),
    ) else {
        return;
    };
    let here: Vec<Plan> = plans
        .iter()
        .filter(|p| {
            p.status != "running"
                || !matches!(
                    portfolio::placement(p, &machine),
                    portfolio::Placement::Elsewhere(_)
                )
        })
        .cloned()
        .collect();
    let facts = HostLiftFacts {
        question: question_states(root),
        // An unreadable record cannot tell, so no row reads as done.
        record: || super::backlog_host::view(root, "backlog-reader").ok(),
        view: OnceCell::new(),
    };
    let identity = HostIdentity {
        root: root.to_path_buf(),
    };
    let live = |role: &str| {
        matches!(
            wake::Identity::holder(&identity, role),
            wake::Holder::Live { project_id } if project_id == project.id
        )
    };
    let host = host_binary();
    let mail = |role: &str, text: &str| {
        std::process::Command::new(&host)
            .args(["mailbox", "send", "--to", role, "--wake", "--"])
            .arg(text)
            .output()
            .is_ok_and(|out| out.status.success())
    };
    let done = park::wake_lifted(
        &park::lifted_phases(&here, &facts),
        queue,
        &live,
        &mail,
        &iso_of(now_secs()),
    );
    if let Err(e) = done {
        raise_tending_failure(queue, "park-lifted", "queue", e.code);
    }
}

/// The facts of [`moot::close_moot`], each read on first use: a queue with no event of a kind reads nothing for it.
struct HostMootFacts<'a, Q: Fn(&str) -> Option<fgos_questions::store::State>> {
    root: &'a Path,
    question: Q,
    settings: keep::Settings,
    plans: std::cell::OnceCell<Option<Vec<Plan>>>,
}

impl<Q: Fn(&str) -> Option<fgos_questions::store::State>> HostMootFacts<'_, Q> {
    /// Whether the head `head:<persona>-<name>` of this project is live, `name` built from its handle.
    fn head_live(&self, persona: &str, name: impl FnOnce(&str) -> String) -> bool {
        let Some(project) = wake::Project::project(&HostProject {
            root: self.root.to_path_buf(),
        }) else {
            return false;
        };
        let role = format!("head:{persona}-{}", name(&project.handle));
        matches!(
            wake::Identity::holder(
                &HostIdentity {
                    root: self.root.to_path_buf()
                },
                &role
            ),
            wake::Holder::Live { project_id } if project_id == project.id
        )
    }
}

impl<Q: Fn(&str) -> Option<fgos_questions::store::State>> moot::Facts for HostMootFacts<'_, Q> {
    fn routed(&self, kind: &str) -> bool {
        matches!(
            self.settings.actions.get(kind),
            Some(keep::Action::Notify | keep::Action::StartReview)
        )
    }
    fn question_closed(&self, id: &str) -> bool {
        use fgos_questions::store::State;
        matches!((self.question)(id), Some(State::Acked | State::Cancelled))
    }
    fn coach_live(&self) -> bool {
        self.head_live("coach", portfolio::supervisor_name)
    }
    fn coach_started_since(&self, ts: &str) -> bool {
        let millis = fgos_host_runtime::civil_time::parse_rfc3339_millis;
        let Some(since) = millis(ts) else {
            return false;
        };
        let Some(project) = wake::Project::project(&HostProject {
            root: self.root.to_path_buf(),
        }) else {
            return false;
        };
        let lineage = format!("coach-{}", portfolio::supervisor_name(&project.handle));
        read_json(&placement_file(self.root, &lineage))
            .and_then(|p| p["startedAt"].as_str().and_then(millis))
            .is_some_and(|started| started >= since)
    }
    fn plans(&self) -> Option<&[Plan]> {
        self.plans
            .get_or_init(|| {
                HostPortfolio {
                    root: self.root.to_path_buf(),
                }
                .read()
                .ok()
            })
            .as_deref()
    }
    fn discussion_dirs(&self, topic: &str) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.root.join("plans/discussions")) else {
            return Vec::new();
        };
        entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|dir| fgos_supervision::discussion_source::topic_of_dir(dir) == topic)
            .collect()
    }
    fn planner_live(&self, item: &str) -> bool {
        self.head_live("planner", |handle| portfolio::head_name(handle, item))
    }
    fn unit_run(&self, run: &str) -> Option<moot::UnitRun> {
        unit_run_of(
            &self.root.join(".fgos/assignments"),
            unit_run_dir_name(run)?,
        )
    }
    fn later_results(&self, run: &str) -> Vec<moot::UnitRun> {
        let assignments = self.root.join(".fgos/assignments");
        let Some(after) = unit_run_dir_name(run).and_then(unit_run_started) else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir(&assignments) else {
            return Vec::new();
        };
        entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|name| unit_run_started(name).is_some_and(|at| at > after))
            // The summary alone first: `unit.json` carries the whole config snapshot.
            .filter(|name| unit_has_result(&assignments.join(name)))
            .filter_map(|name| unit_run_of(&assignments, &name))
            .collect()
    }
}

/// The Unit run directory of a run id (`run_unit-run-<ms>-<hex>/<seat>/...`); `None` for a run of no Unit.
fn unit_run_dir_name(run: &str) -> Option<&str> {
    let dir = run.strip_prefix("run_").unwrap_or(run).split('/').next()?;
    (unit_run_started(dir).is_some() && !dir.contains('\\')).then_some(dir)
}

/// The start instant, in milliseconds, a `unit-run-<ms>-<hex>` name carries.
fn unit_run_started(dir: &str) -> Option<u64> {
    dir.strip_prefix("unit-run-")?
        .split('-')
        .next()?
        .parse()
        .ok()
}

fn unit_has_result(dir: &Path) -> bool {
    read_json(&dir.join("unit-summary.json"))
        .is_some_and(|s| matches!(s["outcome"].as_str(), Some("pass" | "findings")))
}

fn unit_run_of(assignments: &Path, name: &str) -> Option<moot::UnitRun> {
    let dir = assignments.join(name);
    let record = read_json(&dir.join("unit.json"))?;
    let text = |pointer: &str| record.pointer(pointer).and_then(Value::as_str);
    Some(moot::UnitRun {
        unit: text("/unit/id")?.to_owned(),
        capability: text("/unit/capability")?.to_owned(),
        plan: text("/unit/plan/dir").map(|d| d.strip_prefix("plans/").unwrap_or(d).to_owned()),
        workflow: text("/workflow/caseId")
            .zip(text("/workflow/activity"))
            .map(|(case, activity)| (case.to_owned(), activity.to_owned())),
        settled_with_result: unit_has_result(&dir),
    })
}

/// Closes the open events that ask nobody for anything ([`moot::close_moot`]).
fn rule_moot_events(root: &Path, queue: &Queue) {
    let facts = HostMootFacts {
        root,
        question: question_states(root),
        settings: keeper_settings(root),
        plans: std::cell::OnceCell::new(),
    };
    if let Err(e) = moot::close_moot(queue, &facts) {
        raise_tending_failure(queue, "moot-events", "queue", e.code);
    }
}

/// Seconds an idle head's mail must wait, and a nudge must stay unanswered, before the next step:
/// `watcher.sessionIdleLimit` periods of `watcher.idleIntervalSec`. A limit of 0 turns the wake off.
fn idle_limit_sec(root: &Path) -> i64 {
    config_int(root, "watcher.sessionIdleLimit", 0).saturating_mul(config_int(
        root,
        "watcher.idleIntervalSec",
        900,
    ))
}

/// Wakes the live heads whose mail sat unread while their pane is idle, through the mailbox's own nudge: never text
/// of the watcher's own. Each head's history (nudges asked, when) is kept under `.fgos/runtime/keeper`, and
/// [`watcher::idle_nudge_step`] decides what one tick does. A head with no mail forgets its history; one whose
/// two nudges went unanswered raises one event, and is nudged again only while its last nudge was refused or
/// failed. Best-effort: an unreadable mailbox or identity leaves the heads.
#[cfg(unix)]
fn nudge_idle_heads(root: &Path, heads: &BTreeSet<String>, raise: &dyn keeper::Raise) {
    use wake::StopSession;
    let limit = idle_limit_sec(root);
    if limit <= 0 {
        return;
    }
    let Ok(fgos_dir) = super::mailbox_root::mailbox_fgos_dir(None, root) else {
        return;
    };
    let Ok(loaded) = super::mailbox_config::project_limits(&fgos_dir) else {
        return;
    };
    let Ok(Some(_)) = fgos_mailbox::record::Record::read_existing(&fgos_dir, &loaded.limits) else {
        return;
    };
    let Ok(record) = fgos_mailbox::record::Record::open(&fgos_dir) else {
        return;
    };
    let versions = super::mailbox_verbs::version_sources(loaded.hook.hook.max_read_bytes);
    let nudge = super::mailbox_verbs::system_nudge(&versions);
    let history_file = state_dir(root, "keeper").join("idle-nudges.json");
    let mut history = read_json(&history_file)
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let before = history.clone();
    let now = now_secs();
    let stamp = fgos_mailbox_core::Timestamp::from_millis(u64::try_from(now).unwrap_or(0) * 1000);
    for role in heads {
        let Some((persona, name)) = head_target(role) else {
            continue;
        };
        let Some(key) = role_holder(root, role)
            .ok()
            .flatten()
            .and_then(|holder| holder.ids?.cli_session)
            .and_then(|cli| fgos_mailbox_core::WriterKey::new(cli.id).ok())
        else {
            continue;
        };
        let Ok(age) = fgos_mailbox::verbs::pending_age_secs(
            &record,
            &key,
            fgos_mailbox::record::Wait::Try,
            stamp,
            &loaded.limits,
        ) else {
            continue;
        };
        let age = age.map(|a| i64::try_from(a).unwrap_or(i64::MAX));
        // Mail that arrived after the kept nudge is not what that history counted: it starts with none.
        let last = history.get(role).and_then(|entry| entry["last"].as_i64());
        if last.zip(age).is_some_and(|(last, age)| now - age > last) {
            history.remove(role);
        }
        let kept = history.get(role).and_then(|v| {
            Some(watcher::IdleNudge {
                tries: u32::try_from(v["tries"].as_u64()?).ok()?,
                last: v["last"].as_i64()?,
            })
        });
        // The pane is read only for a head with mail old enough to need a wake.
        let activity = if age.is_some_and(|a| a >= limit) {
            HostStop {
                root: root.to_path_buf(),
            }
            .activity(persona, name)
        } else {
            wake::Activity::Unknown
        };
        let (mut step, mut next) = watcher::idle_nudge_step(kept, activity, age, now, limit);
        let mut result = history
            .get(role)
            .and_then(|entry| entry.get("result"))
            .cloned();
        // A refused or failed nudge never reached the session, so spent tries do not end it: after the raise it is
        // asked again once per limit. The count stays, so no second event is raised.
        let unreached = result
            .as_ref()
            .is_some_and(|r| matches!(r["status"].as_str(), Some("refused" | "error")));
        if let Some(seen) = kept.filter(|seen| {
            unreached
                && activity == wake::Activity::Idle
                && seen.tries > watcher::IDLE_NUDGE_TRIES
                && now - seen.last >= limit
        }) {
            step = watcher::IdleNudgeStep::Nudge;
            next = Some(watcher::IdleNudge { last: now, ..seen });
        }
        match step {
            watcher::IdleNudgeStep::Leave => {}
            watcher::IdleNudgeStep::Nudge => {
                let answer = fgos_mailbox::verbs::renudge(
                    &record,
                    &key,
                    fgos_mailbox::record::Wait::Try,
                    stamp,
                    &loaded.limits,
                    &versions,
                    &nudge,
                );
                use fgos_mailbox_core::NudgeReport;
                let outcome = match answer {
                    Ok(Some(NudgeReport::Sent)) => json!({"status": "sent"}),
                    Ok(Some(NudgeReport::Typed)) => json!({"status": "typed"}),
                    Ok(Some(NudgeReport::Unconfirmed)) => json!({"status": "typed-unconfirmed"}),
                    Ok(Some(NudgeReport::Pending)) => json!({"status": "pending"}),
                    Ok(Some(NudgeReport::Refused(reason))) => {
                        json!({"status": "refused", "reason": reason})
                    }
                    Ok(None) => json!({"status": "not-needed"}),
                    Err(reason) => json!({"status": "error", "reason": reason}),
                };
                // The history is forgotten when mail is read; the scheduler's job output keeps the result.
                eprintln!(
                    "idle-nudge at={} role={} result={outcome}",
                    iso_of(now),
                    json!(role)
                );
                result = Some(outcome);
            }
            watcher::IdleNudgeStep::Raise => {
                let detail = result
                    .as_ref()
                    .map(|result| format!("last nudge: {result}"));
                raise_tending_failure_with_detail(
                    raise,
                    "idle-nudge",
                    role,
                    &format!("unread-mail-{now}"),
                    detail.as_deref(),
                );
            }
        }
        match next {
            Some(n) => {
                let mut entry = json!({"tries": n.tries, "last": n.last});
                if let Some(result) = result {
                    entry["result"] = result;
                }
                history.insert(role.clone(), entry)
            }
            None => history.remove(role),
        };
    }
    if history != before {
        let _ = write_json(
            &state_dir(root, "keeper"),
            "idle-nudges.json",
            &Value::Object(history),
        );
    }
}

/// The mailbox record exists only on unix, so there is no unread mail to wake a head for.
#[cfg(not(unix))]
fn nudge_idle_heads(_root: &Path, _heads: &BTreeSet<String>, _raise: &dyn keeper::Raise) {}

/// Every running head of this project: those Identity lists as holding a `head:` role here (the source
/// `session list` reads), and those an open keeper record names. A head Identity cannot judge is left out;
/// an unreadable directory falls back to the records alone.
fn running_heads(root: &Path, records: &[keeper::Input]) -> BTreeSet<String> {
    let mut heads = keeper::record_heads(records);
    let (state, _) = fgos_holder_lock::state_root();
    let ours = fgos_identity::project_info(&state, root).ok().map(|i| i.id);
    if let (Some(ours), Ok(sessions)) = (ours, role_holders()) {
        for session in sessions {
            if session.project_id.as_deref() != Some(ours.as_str())
                || !matches!(session.liveness, fgos_identity::Liveness::Alive)
            {
                continue;
            }
            heads.extend(
                session
                    .roles
                    .into_iter()
                    .filter(|role| keeper::head_persona(role).is_some()),
            );
        }
    }
    heads
}

/// One event per failed tending step, through the keeper's raise port. The id carries the rule, the subject and
/// the failure code, so a failure that repeats every tick raises once; `code` holds a status or exit text, never
/// a token.
fn raise_tending_failure(raise: &dyn keeper::Raise, rule: &str, subject: &str, code: &str) {
    raise_tending_failure_with_detail(raise, rule, subject, code, None);
}

/// As `raise_tending_failure`, with a `detail` that only the reason carries: the id stays stable while the detail
/// varies from tick to tick.
fn raise_tending_failure_with_detail(
    raise: &dyn keeper::Raise,
    rule: &str,
    subject: &str,
    code: &str,
    detail: Option<&str>,
) {
    let decision = keeper::Decision {
        item: subject.to_owned(),
        step: rule.to_owned(),
        action: keeper::Action::Raise {
            event: "needs-judgement".into(),
            id: format!("tend:{rule}:{code}"),
        },
        reason: match detail {
            Some(detail) => format!("{rule} failed: {code}: {detail}"),
            None => format!("{rule} failed: {code}"),
        },
    };
    // A failed raise leaves the failure for the next tick's attempt; the wake never stops on it.
    let _ = raise.raise(&decision, now_secs());
}

mod addon;
mod cleanup;
mod tidy;

/// The shortest time a delivered worktree must have been untouched before the sweep removes it.
const SWEEP_IDLE_FLOOR_SECS: u64 = 3600;

type SweepStep<'a> = (&'static str, Box<dyn Fn() -> Result<(), String> + 'a>);

/// The disk sweep of the tick. The trunk is caught up with origin and the cases of done plans are closed first
/// (`tidy`; what they leave alone goes to `kept`), and in the fgOS source a stale Git addon starts a detached
/// rebuild (`addon`). Finished and dead land candidates and leftover release-check checkouts are freed on
/// every tick, since nothing uses them; the shared and head build targets are trimmed and delivered worktrees are
/// removed only while a filesystem they protect is under `cleanup.diskFreeFloorGb`. Every step is best-effort: a failure raises one
/// `disk-sweep` event naming the step and its code, and the next step still runs. The sweep owns no deletion of its
/// own: each step calls the door that already frees its kind of leftover.
fn tend_disk(root: &Path, raise: &dyn keeper::Raise, kept: &RefCell<Vec<keep::Kept>>) {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let mut steps: Vec<SweepStep<'_>> = vec![
        ("catch-up", Box::new(|| tidy::catch_up(&main, kept))),
        ("cases", Box::new(|| tidy::cases(&main, kept))),
        ("plan-rows", Box::new(|| tidy::rows(&main, raise, kept))),
        ("addon", Box::new(|| addon::addon(&main, kept))),
        ("candidates", Box::new(|| sweep_candidates(&main))),
        ("check-checkouts", Box::new(|| sweep_check_checkouts(&main))),
        (
            "journal",
            Box::new(|| super::git_housekeeping::sweep_journal(root, &main)),
        ),
    ];
    // Closed lanes' build targets go every run; only the shared trim is gated by the disk floor.
    steps.push((
        "reap-targets",
        Box::new(|| {
            // The door judges a lane closed by the worktrees it can list; with none linked there is nothing to reap.
            if fgos_run_supervisor::head_request::linked_worktree_roots(&main).is_empty() {
                return Ok(());
            }
            run_worktree_words(&main, &["worktree", "targets", "--reap", "--json"])
        }),
    ));
    if below_disk_floor(&main) {
        steps.push(("targets", Box::new(|| sweep_targets(&main, raise))));
    }
    run_sweep_steps(raise, steps);
}

/// The ticket step of a full tick: a `running` head ticket whose recorded runner is judged `Dead` is closed `failed`
/// with code `runner-gone`, so its head can look idle again. A runner that is alive, unrecorded or unjudged (another
/// host, no start time) leaves its ticket as it is. It settles through the one door (`settle_dead_runner`), which
/// first stops what a release or gate ticket left running: no later reader looks at a settled ticket again. A ticket
/// that cannot be written, or a process that cannot be stopped, raises one keeper event.
fn tend_tickets(root: &Path, raise: &dyn keeper::Raise) {
    use fgos_process::facts::{judge_here, Record, Verdict};
    close_dead_runner_tickets(root, raise, &|runner| {
        runner.is_object() && judge_here(&Record::from_json(runner)) == Verdict::Dead
    });
}

fn close_dead_runner_tickets(
    root: &Path,
    raise: &dyn keeper::Raise,
    runner_is_dead: &dyn Fn(&Value) -> bool,
) {
    use fgos_run_supervisor::head_request::{settle_dead_runner, Settled};
    use fgos_run_supervisor::head_ticket;
    let Ok(heads) = std::fs::read_dir(root.join(".fgos/runtime/head-tickets")) else {
        return;
    };
    for head in heads.flatten() {
        let Ok(files) = std::fs::read_dir(head.path()) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            let Some(ticket) = head_ticket::read_file(&path) else {
                continue;
            };
            // A fleet command whose runner never recorded itself has no process to judge: its age says it is gone.
            if ticket["state"] != "running"
                || !(runner_is_dead(&ticket["runner"]) || super::fleet::never_started(&ticket))
            {
                continue;
            }
            let command = super::fleet::is_command(&ticket);
            let settled = if command {
                super::fleet::settle_gone(&path, &ticket)
            } else {
                settle_dead_runner(&path, &ticket)
            };
            let (code, detail) = match settled {
                Ok(Settled::Changed) => continue,
                // Nothing else tells that a command another machine gave ended with no runner.
                Ok(Settled::Stored(None)) if command => (
                    fgos_run_supervisor::head_ticket::RUNNER_GONE,
                    "the command's runner is gone; how far it got is unknown".to_owned(),
                ),
                Ok(Settled::Stored(None)) => continue,
                Ok(Settled::Stored(Some(left))) => ("ticket-process-left", left),
                Err(e) => ("ticket-write-failed", e.to_string()),
            };
            let subject = format!("head:{}", head.file_name().to_string_lossy());
            raise_tending_failure_with_detail(raise, "ticket-close", &subject, code, Some(&detail));
        }
    }
}

/// The kind of the `due` entry a question's default deadline raises.
const QUESTION_DEADLINE_KIND: &str = "question-deadline";
/// The kind of the `due` entry a backlog row's `notBefore` raises.
const NOT_BEFORE_KIND: &str = "not-before";
const HOLD_RECALL_KIND: &str = "hold-recall";

/// The second a question deadline falls due: the door defaults at `deadline <= now`, so the first whole second
/// at or after it.
fn deadline_second(ms: i64) -> u64 {
    (ms.max(0) as u64).div_ceil(1000)
}

/// The queue ids of the open `due` events: what releases a timed wait and what the question rule acts on.
fn open_due_ids(queue: &Queue) -> Result<BTreeSet<String>, String> {
    queue
        .unhandled()
        .map(|events| {
            events
                .into_iter()
                .filter(|e| e.kind == "due")
                .map(|e| e.id)
                .collect()
        })
        .map_err(|e| format!("{}: {}", e.code, e.detail))
}

/// Opens this machine's questions and runs `f` over the log, the machine id and the default-after minutes; `None`
/// when the switch is 0, the machine has no id or the project holds no question log.
fn with_question_log<T>(
    root: &Path,
    f: impl FnOnce(&dyn fgos_questions::store::QuestionLog, &str, u64) -> Result<T, String>,
) -> Result<Option<T>, String> {
    use fgos_questions::store::LogOpener;
    let minutes = config_int(root, "watcher.questionDefaultAfterMinutes", 0);
    let Ok(minutes) = u64::try_from(minutes) else {
        return Ok(None);
    };
    if minutes == 0 {
        return Ok(None);
    }
    // No machine id: no question can be matched to this machine.
    let Ok(machine) = machine_id() else {
        return Ok(None);
    };
    let Some(log) = super::questions::HostLogOpener::new(writer())
        .open(root)
        .map_err(|e| e.code)?
    else {
        return Ok(None);
    };
    f(log.as_ref(), &machine, minutes).map(Some)
}

/// What the scheduler raises `due` events for, read-only and each source on its own: a record's timed wait (a
/// lead's `wakeAt` included), an open question's default deadline, an open backlog row's `notBefore`, the daily
/// recall of a hold with no end. The first
/// failure is the answer only when no source could be read; a source that read contributes its entries.
pub(super) fn due_entries(root: &Path) -> Result<Vec<fgos_scheduler::DueEntry>, String> {
    use fgos_scheduler::DueEntry;
    let mut entries = Vec::new();
    let mut failures = Vec::new();
    let mut read = 0;
    let waits = || -> Result<Vec<DueEntry>, String> {
        let history = KeeperHistory {
            root: root.to_path_buf(),
        };
        let started = RefCell::new(BTreeSet::new());
        let snapshot = KeeperSnapshot {
            root: root.to_path_buf(),
            history: &history,
            started: &started,
            read: RefCell::new(Vec::new()),
            seamed: RefCell::new(BTreeSet::new()),
            offered: RefCell::default(),
            plans: RefCell::new(Vec::new()),
        };
        let (collected, _, _) = snapshot.collect()?;
        Ok(collected
            .inputs
            .iter()
            .filter(|i| i.record.outcome.is_none() && !i.item_closed)
            .filter_map(|i| keeper::wait_entry(&i.record))
            .map(|(reference, instant)| DueEntry {
                kind: keeper::WAIT_DUE_KIND.to_owned(),
                reference,
                instant: instant.max(0) as u64,
            })
            .collect())
    };
    let questions = || -> Result<Vec<DueEntry>, String> {
        let found = with_question_log(root, |log, machine, minutes| {
            fgos_questions::usecase::default_deadlines(log, machine, minutes).map_err(|e| e.code)
        })?;
        Ok(found
            .unwrap_or_default()
            .into_iter()
            .map(|(id, ms)| DueEntry {
                kind: QUESTION_DEADLINE_KIND.to_owned(),
                reference: id,
                instant: deadline_second(ms),
            })
            .collect())
    };
    let rows = || -> Result<Vec<DueEntry>, String> {
        let view = super::backlog_host::view(root, "scheduler-due").map_err(|e| e.code)?;
        Ok(view
            .items
            .values()
            .filter(|item| !fgos_work_item::query::is_resolved(&item.status))
            .filter_map(|item| {
                let text = item.not_before.as_deref()?;
                // A bare date means the start of that day, as the ready query reads it.
                let full = if text.len() == 10 {
                    format!("{text}T00:00:00Z")
                } else {
                    text.to_owned()
                };
                Some(DueEntry {
                    kind: NOT_BEFORE_KIND.to_owned(),
                    reference: item.id.clone(),
                    instant: fgos_identity::text::iso_utc_secs(&full)?,
                })
            })
            .collect())
    };
    let holds = || -> Result<Vec<DueEntry>, String> {
        Ok(super::allocator::holds::recalls(&main_of(root))?
            .into_iter()
            .map(|(reference, instant)| DueEntry {
                kind: HOLD_RECALL_KIND.to_owned(),
                reference,
                instant,
            })
            .collect())
    };
    for (name, source) in [
        (
            "waits",
            &waits as &dyn Fn() -> Result<Vec<DueEntry>, String>,
        ),
        ("questions", &questions),
        ("backlog", &rows),
        ("holds", &holds),
    ] {
        match source() {
            Ok(found) => {
                read += 1;
                entries.extend(found);
            }
            Err(e) => failures.push(format!("{name}: {e}")),
        }
    }
    if read == 0 {
        return Err(failures.join("; "));
    }
    Ok(entries)
}

/// The question rule: when a `due` event for a question's default deadline is open, applies the stated default of
/// every due owner question asked on this machine through the questions door (`apply_due_defaults`, with
/// `watcher.questionDefaultAfterMinutes`; 0 turns it off), then closes those events. The keeper reads no clock to
/// decide that a deadline passed: the scheduler's event says so. The door owns the record and every skip rule (a
/// `boundary` question, an answered or cancelled one). A failure raises one keeper event with its code and leaves
/// the events open for the next run.
fn tend_question_defaults(root: &Path, queue: &Queue) {
    let apply = || -> Result<(), String> {
        let open = open_due_ids(queue)?;
        let Some(events) = with_question_log(root, |log, machine, minutes| {
            let ids: Vec<String> =
                fgos_questions::usecase::default_deadlines(log, machine, minutes)
                    .map_err(|e| e.code)?
                    .into_iter()
                    .map(|(id, ms)| {
                        keeper::due_event_id(&keeper::due_stable_id(
                            QUESTION_DEADLINE_KIND,
                            &id,
                            deadline_second(ms) as i64,
                        ))
                    })
                    .filter(|event| open.contains(event))
                    .collect();
            if ids.is_empty() {
                return Ok(ids);
            }
            let now = fgos_identity::text::iso_utc(u64::try_from(now_secs()).unwrap_or(0), 0);
            fgos_questions::usecase::apply_due_defaults(log, machine, &now, minutes)
                .map_err(|e| e.code)?;
            Ok(ids)
        })?
        else {
            return Ok(());
        };
        if events.is_empty() {
            return Ok(());
        }
        queue
            .mark_handled(&events, "keeper-question-deadline")
            .map(|_| ())
            .map_err(|e| e.code.to_owned())
    };
    if let Err(code) = apply() {
        raise_tending_failure_with_detail(queue, "question-defaults", "questions", &code, None);
    }
}

/// The recall of a hold with no end: each open `due` event of one becomes an owner notice with the hold in words and
/// the command that releases it, and is closed. One released since is only closed. The keeper reads no clock here:
/// the scheduler's event says the day passed.
fn tend_hold_recalls(root: &Path, queue: &Queue) {
    let apply = || -> Result<(), String> {
        let prefix = format!("{HOLD_RECALL_KIND} ");
        let due: Vec<_> = queue
            .unhandled()
            .map_err(|e| e.code.to_owned())?
            .into_iter()
            .filter(|e| e.kind == "due" && e.reason.starts_with(&prefix))
            .collect();
        if due.is_empty() {
            return Ok(());
        }
        let main = main_of(root);
        let ts = fgos_identity::text::iso_utc_now();
        let mut notices = Vec::new();
        for event in &due {
            if let Some(notice) =
                super::allocator::holds::recall_notice(&main, &event.subject, &event.id)?
            {
                notices.push(notice.event(&ts));
            }
        }
        queue.raise(notices).map_err(|e| e.code.to_owned())?;
        let ids: Vec<String> = due.into_iter().map(|e| e.id).collect();
        queue
            .mark_handled(&ids, "keeper-hold-recall")
            .map(|_| ())
            .map_err(|e| e.code.to_owned())
    };
    if let Err(code) = apply() {
        raise_tending_failure_with_detail(queue, "hold-recall", "holds", &code, None);
    }
}

fn run_sweep_steps(raise: &dyn keeper::Raise, steps: Vec<SweepStep<'_>>) {
    for (name, step) in steps {
        if let Err(text) = step() {
            let (code, detail) = match text.split_once(": ") {
                Some((code, detail)) => (code, Some(detail)),
                None => (text.as_str(), None),
            };
            let code = format!("{name}-{code}");
            raise_tending_failure_with_detail(raise, "disk-sweep", name, &code, detail);
        }
    }
}

/// Whether a filesystem holding the project, its worktrees or one of its build directories has less free disk than
/// `cleanup.diskFreeFloorGb`; an unknown reading or no floor is never below.
pub(super) fn below_disk_floor(main: &Path) -> bool {
    below_disk_floor_by(
        main,
        &fgos_run_supervisor::controller::launch::disk_protected_dirs(main),
        &fgos_process::facts::volume_of,
    )
}

fn below_disk_floor_by(
    main: &Path,
    dirs: &[PathBuf],
    probe: &dyn Fn(&Path) -> Option<fgos_process::facts::Volume>,
) -> bool {
    let floor = config_value(main, "cleanup.diskFreeFloorGb")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    if floor == 0 {
        return false;
    }
    let free = fgos_process::facts::lowest_free_bytes(dirs, probe);
    fgos_process::facts::capacity_hold_from(None, 0, free, floor).is_some()
}

/// Frees the finished land chains of this writer and of writers proven dead, through the git driver's door.
fn sweep_candidates(main: &Path) -> Result<(), String> {
    let Some((driver, repo)) = GitDriver::open_at(main).map_err(|e| e.cause)? else {
        return Ok(());
    };
    let (state, _) = fgos_holder_lock::state_root();
    let own = super::git_incidents::own_writer();
    let dead = super::git_incidents::writer_is_dead(&state);
    driver
        .free_retained_land_chains(&repo, &own, &dead)
        .map(|_| ())
}

/// Runs one `fgos worktree ...` verb in process, from the main checkout.
fn run_worktree_words(main: &Path, words: &[&str]) -> Result<(), String> {
    run_worktree_verb(main, words).map_err(|refusal| refusal.message)
}

/// [`run_worktree_words`] with the refusal whole, for a caller that reads its code.
fn run_worktree_verb(main: &Path, words: &[&str]) -> Result<(), CategorisedRefusal> {
    let os_words: Vec<std::ffi::OsString> = words.iter().map(std::ffi::OsString::from).collect();
    let mut request = super::worktree::project_worktree_request(&os_words)?;
    if let super::worktree::WorktreeRequest::Remove { cwd, .. } = &mut request {
        *cwd = main.to_path_buf();
    }
    super::worktree::run(&request).map(|_| ())
}

/// Removes leftover release-check checkouts and settles dead release tickets, through the release reaper.
fn sweep_check_checkouts(main: &Path) -> Result<(), String> {
    let linked = fgos_run_supervisor::head_request::linked_worktree_roots(main);
    let report =
        fgos_run_supervisor::head_request::reap_release_checkouts(main, &linked, &|path, tip| {
            fgos_session_host::check_checkout::remove_check_checkout(
                &|words| run_worktree_words(main, words),
                path,
                tip,
            )
        });
    reap_failure(&report.errors)
}

/// The sweep's failure for a reaper's errors: the first one (`<path>: <why>`) and how many more there were.
fn reap_failure(errors: &[String]) -> Result<(), String> {
    match errors.split_first() {
        None => Ok(()),
        Some((first, [])) => Err(format!("reap-failed: {first}")),
        Some((first, rest)) => Err(format!("reap-failed: {first} (+{} more)", rest.len())),
    }
}

/// A kept cache the trim left over its configured budget.
struct OverBudgetCache {
    /// `land`, `release`, or the head's or worktree's directory name.
    name: String,
    path: PathBuf,
    left: u64,
    budget: u64,
    state: String,
}

/// The caches the trim's answer marks `overBudget`. A failed trim carries no size, so it is never listed here.
fn over_budget_caches(main: &Path, trimmed: &Value) -> Vec<OverBudgetCache> {
    let listed = |name: String, path: PathBuf, cache: &Value| {
        if cache["overBudget"] != true {
            return None;
        }
        Some(OverBudgetCache {
            name,
            path,
            left: cache["after"]
                .as_u64()
                .or_else(|| cache["bytes"].as_u64())?,
            budget: cache["budget"].as_u64()?,
            state: cache["state"].as_str()?.to_owned(),
        })
    };
    let shared = [("land", trimmed), ("release", &trimmed["releaseTarget"])]
        .into_iter()
        .filter_map(|(name, cache)| {
            listed(
                name.to_owned(),
                super::worktree::declared_dir(main, name),
                cache,
            )
        });
    let own = [
        "gateSeatTargets",
        "branchPointTargets",
        "headTargets",
        "laneTargets",
    ]
    .into_iter()
    .filter_map(|key| trimmed[key].as_array())
    .flatten()
    .filter_map(|cache| {
        let dir = PathBuf::from(cache["dir"].as_str()?);
        let name = dir.file_name()?.to_string_lossy().into_owned();
        listed(name, dir, cache)
    });
    shared.chain(own).collect()
}

/// One `disk-sweep` event per cache left over its budget. The code carries the machine and the UTC day, so a cache
/// that stays over budget is named once a day on each machine, not once for ever.
fn raise_over_budget_caches(
    raise: &dyn keeper::Raise,
    main: &Path,
    trimmed: &Value,
    machine: &str,
    now: i64,
) {
    const GIB: f64 = (1u64 << 30) as f64;
    let day: String = iso_of(now).chars().take(10).collect();
    for cache in over_budget_caches(main, trimmed) {
        let code = format!("over-budget-kept-{}-{machine}-{day}", cache.name);
        let detail = format!(
            "{} holds {:.1} GiB, budget {:.1} GiB, {}",
            cache.path.display(),
            cache.left as f64 / GIB,
            cache.budget as f64 / GIB,
            cache.state
        );
        raise_tending_failure_with_detail(raise, "disk-sweep", &cache.name, &code, Some(&detail));
    }
}

/// Trims every kept build target through the shared trim door and names each one that stays over its budget. Only the
/// below-floor sweep runs this.
fn sweep_targets(main: &Path, raise: &dyn keeper::Raise) -> Result<(), String> {
    let trimmed = super::worktree::trim_land_target(main);
    let machine = machine_id().unwrap_or_else(|_| "unknown-machine".to_owned());
    raise_over_budget_caches(raise, main, &trimmed, &machine, now_secs());
    let failed = |state: &Value| {
        state["state"]
            .as_str()
            .is_some_and(|s| s.starts_with("failed"))
    };
    let any_failed = failed(&trimmed)
        || failed(&trimmed["releaseTarget"])
        || [
            "gateSeatTargets",
            "branchPointTargets",
            "headTargets",
            "laneTargets",
            "otherTargets",
        ]
        .iter()
        .any(|k| {
            trimmed[*k]
                .as_array()
                .is_some_and(|targets| targets.iter().any(failed))
        });
    if any_failed {
        Err("trim-failed".to_owned())
    } else {
        Ok(())
    }
}

/// The newest sign of use of a linked worktree: the checkout directory, its link file, and the registration's
/// `HEAD` and `index` (a commit, a checkout or a staging all rewrite one of them). The registration directory
/// itself is no sign of use: a reflog rewrite of the repository's maintenance, or a status read taking the index
/// lock, changes it in every worktree. A status read that refreshes a stale index still rewrites `index`, and then
/// counts.
fn worktree_last_activity(path: &Path) -> Option<SystemTime> {
    let mtime = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let mut newest = mtime(path)?;
    let link_file = path.join(".git");
    let admin = std::fs::read_to_string(&link_file)
        .ok()
        .and_then(|text| {
            text.trim()
                .strip_prefix("gitdir:")
                .map(|d| d.trim().to_owned())
        })
        .map(PathBuf::from);
    let mut probes = vec![link_file];
    if let Some(admin) = admin {
        probes.extend([admin.join("HEAD"), admin.join("index")]);
    }
    for probe in probes {
        if let Some(t) = mtime(&probe) {
            newest = newest.max(t);
        }
    }
    Some(newest)
}

/// Whether a linked worktree may be offered to the removal door: it has been untouched for `idle`, and no live
/// session of this machine holds a checkout in it. A fresh worktree still sits at the trunk tip and so looks
/// delivered; age is what keeps a worktree that was just made.
fn worktree_is_idle_and_unheld(
    last_activity: Option<SystemTime>,
    now: SystemTime,
    idle: std::time::Duration,
    path: &Path,
    live_clones: &[PathBuf],
) -> bool {
    let Some(last) = last_activity else {
        return false;
    };
    let old_enough = now.duration_since(last).is_ok_and(|age| age >= idle);
    old_enough && !live_clones.iter().any(|clone| clone.starts_with(path))
}

/// The checkouts of this machine's sessions that are not proven dead; `None` when the sessions cannot be read.
fn live_session_clones() -> Option<Vec<PathBuf>> {
    Some(
        role_holders()
            .ok()?
            .into_iter()
            .filter(|s| !matches!(s.liveness, fgos_identity::Liveness::Remote))
            .filter_map(|s| s.clone)
            .map(PathBuf::from)
            .collect(),
    )
}

/// The `session-idle` rows whose session has been silent for `silent_sec`: the definition raises a row for every
/// session with recent activity, dated at its newest activity, so the row exists only once the silence has lasted
/// that long, and a session that works again and falls silent again is a new row. Other rows pass untouched; a row
/// whose instant cannot be read is dropped, since silence cannot be told.
fn keep_silent_sessions(rows: Vec<watcher::Row>, now: i64, silent_sec: i64) -> Vec<watcher::Row> {
    rows.into_iter()
        .filter(|row| {
            row.kind != "session-idle"
                || row
                    .ts
                    .as_deref()
                    .and_then(fgos_host_runtime::civil_time::parse_rfc3339_millis)
                    .is_some_and(|millis| now - millis / 1000 >= silent_sec)
        })
        .collect()
}

/// The queue of the project at `root`, or `None` when it has no repository to hold one.
pub(super) fn queue_of(root: &Path) -> Result<Option<Queue>, fgos_store_core::error::Error> {
    let writer = writer();
    let Some(ledger) =
        super::store_host::split_ledger(root, fgos_supervision::kept::LEDGER, &writer)?
    else {
        return Ok(None);
    };
    let Some(clone) = super::store_host::clone_at(root).map_err(|e| {
        fgos_store_core::error::Error::new(fgos_store_core::error::ErrorCode::StoreIo, e)
    })?
    else {
        return Ok(None);
    };
    Ok(Some(
        Queue::new(Box::new(ledger), &clone.machine)
            .with_owners(Box::new(RecordClaimHosts {
                root: root.to_path_buf(),
            }))
            .with_cleanup_digest(
                config_value(root, "watcher.notifyTo").is_some_and(|v| v.is_string()),
            ),
    ))
}

pub(super) fn open_queue(root: &Path) -> Result<Queue, CategorisedRefusal> {
    queue_of(root)
        .map_err(|e| refused("store-open-failed", e.to_string()))?
        .ok_or_else(|| {
            refused(
                "store-no-repository",
                "there is no repository to hold the queue",
            )
        })
}

// ---------------------------------------------------------------------------------------------
// Telemetry: one record per tick and per wake, through the Observe write door

pub(super) fn record_door(root: &Path, payload_root: PayloadRoot) -> RecordDoor {
    RecordDoor::new(
        root.to_path_buf(),
        super::observe_declarations::embedded_declarations(),
        payload_root().ok(),
    )
}

pub(super) fn span_record(
    kind: &str,
    subject: SubjectRef,
    attrs: Vec<(&'static str, String)>,
    measures: Vec<(&'static str, u64)>,
) -> Record {
    Record {
        v: RECORD_VERSION,
        id: String::new(),
        kind: kind.to_owned(),
        ts: fgos_observe::time::now_iso(),
        end_ts: None,
        subject,
        refs: Vec::new(),
        attrs: attrs
            .into_iter()
            .map(|(k, v)| (k.to_owned(), AttrValue::Str(v)))
            .collect(),
        measures: measures
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.into()))
            .collect::<BTreeMap<_, _>>(),
        basis: Basis::Observed,
        origin: Origin {
            source: "supervision".to_owned(),
            component: Some("host".to_owned()),
            host: Some(fgos_process::facts::host()),
            ..Origin::default()
        },
        detail: None,
        redaction: None,
    }
}

struct HostTelemetry {
    root: PathBuf,
    payload_root: PayloadRoot,
}

impl watcher::Telemetry for HostTelemetry {
    fn emit(&self, span: &watcher::Span) {
        let record = span_record(
            span.name,
            SubjectRef {
                kind: "session".to_owned(),
                id: writer(),
            },
            span.attrs.iter().map(|(k, v)| (*k, v.clone())).collect(),
            span.measures.clone(),
        );
        // The write door counts its own failures; a lost span never changes the tick's outcome.
        let _ = record_door(&self.root, self.payload_root).write(record);
    }
}

impl wake::Telemetry for HostTelemetry {
    fn emit(&self, span: &wake::WakeSpan) {
        let subject = if span.subject.is_empty() {
            SubjectRef {
                kind: "session".to_owned(),
                id: writer(),
            }
        } else {
            SubjectRef {
                kind: "event".to_owned(),
                id: span.subject.clone(),
            }
        };
        let record = span_record(
            span.name,
            subject,
            vec![
                ("fgos.supervisor.trigger", span.trigger.clone()),
                ("fgos.supervisor.outcome", span.outcome.to_owned()),
                ("fgos.supervisor.error", span.error.clone()),
            ],
            Vec::new(),
        );
        let _ = record_door(&self.root, self.payload_root).write(record);
    }
}

// ---------------------------------------------------------------------------------------------
// The watcher tick's own ports

struct TickFiles {
    root: PathBuf,
}

impl watcher::TickState for TickFiles {
    fn load(&self) -> Result<watcher::State, String> {
        let v = read_json(&state_dir(&self.root, "watcher").join("state.json"))
            .ok_or_else(|| "no readable tick state".to_owned())?;
        Ok(watcher::State {
            last_tick: v["lastTick"].as_i64(),
            last_full_tick: v["lastFullTick"].as_i64(),
        })
    }

    fn save(&self, state: watcher::State) -> Result<(), String> {
        write_json(
            &state_dir(&self.root, "watcher"),
            "state.json",
            &json!({
                "lastTick": state.last_tick,
                "lastFullTick": state.last_full_tick,
            }),
        )
    }
}

/// A repo lock under `.fgos/locks/<name>.lock` (`watcher` for the tick, `keeper` for the keeper run); the guard
/// releases it when dropped.
struct RepoLock {
    root: PathBuf,
    name: &'static str,
}

impl watcher::TickLock for RepoLock {
    fn try_take(&self) -> Result<Option<Box<dyn std::any::Any>>, String> {
        take_repo_lock(&self.root, self.name, fgos_holder_lock::Wait::Try)
    }
}

/// Takes the repo lock `name` of `root`; `None` when another holds it past `wait`.
pub(super) fn take_repo_lock(
    root: &Path,
    name: &'static str,
    wait: fgos_holder_lock::Wait,
) -> Result<Option<Box<dyn std::any::Any>>, String> {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource};
    let dir = root.join(".fgos").join("locks");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    match acquire(
        &Resource::new(name, dir.join(format!("{name}.lock"))),
        Mode::Ex,
        wait,
        0,
    ) {
        Acquire::Acquired(handle) => Ok(Some(Box::new(handle))),
        Acquire::Held { .. } | Acquire::Timeout { .. } => Ok(None),
        Acquire::Unavailable { reason, detail } => Err(format!("{}: {detail}", reason.as_str())),
    }
}

/// Fetches the trunk's remote-tracking ref through the Git door.
struct FetchTrunk {
    root: PathBuf,
}

impl watcher::Fetch for FetchTrunk {
    fn fetch(&self) -> Result<(), String> {
        let budget = Some(super::branch_refresh::FETCH_BUDGET);
        super::branch_refresh::fetch_trunk(&self.root, &writer(), budget).map(drop)
    }
}

/// Detection uses Observe's query door in process, with the review watermark projection added
/// to the ordinary host environment.
struct QueryDefinitions {
    root: PathBuf,
    payload_root: PayloadRoot,
    /// The record store as this value's first query read it. One value serves one tick or one pass, so every query
    /// of the pass sees the same records and the store is held in memory once.
    store: Arc<HeldStore>,
}

impl QueryDefinitions {
    fn new(root: PathBuf, payload_root: PayloadRoot) -> Self {
        Self {
            root,
            payload_root,
            store: Arc::default(),
        }
    }

    fn environment(&self) -> ReviewEnvironment {
        ReviewEnvironment {
            payload_root: self.payload_root,
            store: self.store.clone(),
        }
    }

    /// Release- or repo-relative, as the attention view resolves its definitions: the release payload first, then
    /// the project, so a project may add its own.
    fn resolve(&self, path: &str) -> Option<PathBuf> {
        let given = Path::new(path);
        if given.is_absolute() {
            return given.exists().then(|| given.to_path_buf());
        }
        let payload = (self.payload_root)().ok().map(|root| root.join(path));
        [payload, Some(self.root.join(path))]
            .into_iter()
            .flatten()
            .find(|candidate| candidate.exists())
    }
}

impl QueryDefinitions {
    /// The answer of one `metrics query --def` call over `defs`, as the verb's JSON.
    fn answer(&self, defs: &[String], since: Option<i64>) -> Result<Value, String> {
        let mut args = Vec::new();
        for def in defs {
            let path = self
                .resolve(def)
                .ok_or_else(|| format!("{def} does not exist"))?;
            args.extend(["--def".into(), path.to_string_lossy().into_owned()]);
        }
        if let Some(since) = since {
            args.extend(["--since".into(), iso_of(since)]);
        }
        fgos_observe::metrics_cli::query::dispatch_query(
            &fgos_observe::ObserveRequest {
                operation: "observe.metrics".into(),
                sub: "query".into(),
                args,
                root: self.root.clone(),
                stdin: None,
            },
            &self.environment(),
        )
    }
}

impl watcher::Definitions for QueryDefinitions {
    fn exists(&self, path: &str) -> bool {
        self.resolve(path).is_some()
    }

    fn reading(&self, defs: &[String], kinds: &[String]) -> Result<Vec<String>, String> {
        let mut reading = Vec::new();
        for def in defs {
            let path = self
                .resolve(def)
                .ok_or_else(|| format!("{def} does not exist"))?;
            let loaded =
                fgos_observe::definition::load(&[path.as_path()]).map_err(|e| e.to_string())?;
            if loaded
                .iter()
                .any(|d| d.query.kind.iter().any(|k| kinds.contains(k)))
            {
                reading.push(def.clone());
            }
        }
        Ok(reading)
    }

    fn run(&self, defs: &[String], since: Option<i64>) -> Result<Vec<watcher::Row>, String> {
        if defs.is_empty() {
            return Ok(Vec::new());
        }
        let answer = self.answer(defs, since)?;
        // The pace definition has no `row` template: each group it answers is one row of liveness, not an event.
        if defs == [PACE_DEFINITION] {
            pace_rows_of(&answer)
        } else {
            rows_of(&answer)
                .map(|rows| keep_silent_sessions(rows, now_secs(), idle_limit_sec(&self.root)))
        }
    }

    /// Any plan or discussion status record from `since` on: the same records the pace and settled definitions
    /// read, asked directly so a quiet project's next tick is full the moment a status commit lands. A phase's
    /// status fact shares the plan kind and is not a plan status change.
    fn status_changed_since(&self, since: i64) -> Result<bool, String> {
        let answer = fgos_observe::metrics_cli::query::dispatch_query(
            &fgos_observe::ObserveRequest {
                operation: "observe.metrics".into(),
                sub: "query".into(),
                args: vec![
                    "--kind".into(),
                    "fgos.plan.status,fgos.discussion.status".into(),
                    "--where".into(),
                    "fgos.plan.change!=phase-status".into(),
                    "--since".into(),
                    iso_of(since),
                    "--by".into(),
                    "subject.id".into(),
                    "--agg".into(),
                    "count".into(),
                ],
                root: self.root.clone(),
                stdin: None,
            },
            &self.environment(),
        )?;
        Ok(answer["rows"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty()))
    }

    fn cleanup_findings(&self) -> Result<Vec<watcher::CleanupFinding>, String> {
        cleanup::findings(&self.root)
    }

    fn dead_head_sockets(&self) -> Result<Vec<watcher::DeadHeadSocket>, String> {
        let heads = running_heads(&self.root, &[]);
        Ok(dead_sockets_of(
            &self.root,
            &heads,
            &fgos_run_supervisor::controller::scope::SystemEndDead::new(),
        ))
    }

    fn head_alive(&self) -> Result<bool, String> {
        Ok(!running_heads(&self.root, &[]).is_empty())
    }

    fn user_manager_gone_since(&self) -> Result<Option<String>, String> {
        use fgos_run_supervisor::controller::scope;
        let domain = scope::decide_failure_domain("user-manager-probe");
        Ok(user_manager_episode(
            &domain,
            scope::resolve_runtime_dir().as_deref(),
        ))
    }
}

/// The episode instant of a gone user manager: when the failure domain decision reads `no-user-manager`, the
/// modification time of `<runtime dir>/systemd`, the directory the manager's private socket lived in. The
/// manager removing its socket on exit is the last change there, so the instant stays fixed while the manager
/// stays gone and moves on to a later outage only after the manager returned and went again. No runtime
/// directory, or no such directory, means no readable fact: the answer is `None` and nothing is reported on a guess.
fn user_manager_episode(
    domain: &fgos_run_supervisor::controller::scope::FailureDomain,
    runtime_dir: Option<&Path>,
) -> Option<String> {
    if domain.reason() != Some("no-user-manager") {
        return None;
    }
    let modified = std::fs::metadata(runtime_dir?.join("systemd"))
        .ok()?
        .modified()
        .ok()?;
    let secs = modified
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(iso_of(secs as i64))
}

/// The live heads whose recorded request socket has no listener, each judged by the run supervisor's own
/// `request_socket_unbound` on the head's run dir. `since` is the attempt id the envelope fixed at start, so
/// one dead socket names one episode however many ticks see it; a head whose envelope has no attempt id is left out.
fn dead_sockets_of(
    root: &Path,
    heads: &BTreeSet<String>,
    ports: &dyn fgos_run_supervisor::controller::scope::EndDeadPorts,
) -> Vec<watcher::DeadHeadSocket> {
    heads
        .iter()
        .filter_map(|role| {
            let run_dir = PathBuf::from(head_placement(root, role)?["runDir"].as_str()?);
            fgos_run_supervisor::controller::scope::request_socket_unbound(&run_dir, ports).ok()?;
            let envelope = read_json(&run_dir.join("envelope.json"))?;
            Some(watcher::DeadHeadSocket {
                head: role.clone(),
                socket: envelope["session"]["requestSocketPath"]
                    .as_str()?
                    .to_owned(),
                since: envelope["attemptId"].as_str()?.to_owned(),
            })
        })
        .collect()
}

/// The pace definitions the doctor reads: they carry no `row` template and are never raised, so each one that
/// answers a group says the watcher is late or a supervisor burned a start with nothing to do.
const PACE_ROW_DEFINITIONS: [&str; 2] = [
    "core/watcher/pace/watcher-overdue.query.json",
    "core/watcher/pace/supervisor-idle-burn.query.json",
];

/// The names of the pace definitions that answer a row now, or why they could not be run.
pub fn pace_findings(root: &Path, payload_root: PayloadRoot) -> Result<Vec<String>, String> {
    let defs: Vec<String> = PACE_ROW_DEFINITIONS
        .iter()
        .map(|d| (*d).to_owned())
        .collect();
    let answer = QueryDefinitions::new(root.to_path_buf(), payload_root).answer(&defs, None)?;
    Ok(answer["definitions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|def| {
            def["rows"].as_array().is_some_and(|rows| {
                rows.iter()
                    .any(|r| r["insufficient"].as_bool() != Some(true))
            })
        })
        .filter_map(|def| def["name"].as_str().map(str::to_owned))
        .collect())
}

/// Whether the watcher is switched on for this project.
pub fn watcher_enabled(root: &Path) -> bool {
    config_value(root, "watcher.enabled") == Some(Value::Bool(true))
}

/// How many events the watcher raised are still unhandled; `None` when the project has no repository to hold a queue.
pub fn unhandled_count(root: &Path) -> Result<Option<usize>, String> {
    let Some(queue) = queue_of(root).map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let open = queue.unhandled().map_err(|e| e.to_string())?;
    Ok(Some(for_supervisor(open, queue.cleanup_digested()).len()))
}

/// The rows of a `metrics query --def` answer, mapped as `core/watcher/README.md` ("Row to event") says: kind,
/// reason and next command from the definition's `row` template, each `{<agg>}` in the reason filled from the
/// row's aggregates (`reason_of`); subject from `origin.host` else `subject.id`; instant from the row's `bucket`
/// (a bucketed definition's period start, which holds still while its window slides), else `min:ts`, else
/// `max:end`, else `max:ts`.
pub fn rows_of(answer: &Value) -> Result<Vec<watcher::Row>, String> {
    rows_from(answer, false)
}

/// The groups a pace query answers, one row each, named by the definition: the watcher only counts them.
fn pace_rows_of(answer: &Value) -> Result<Vec<watcher::Row>, String> {
    rows_from(answer, true)
}

fn rows_from(answer: &Value, pace: bool) -> Result<Vec<watcher::Row>, String> {
    let definitions = answer["definitions"]
        .as_array()
        .ok_or_else(|| "the answer holds no definitions".to_owned())?;
    let text = |v: &Value| v.as_str().map(str::to_owned);
    let mut rows = Vec::new();
    for def in definitions {
        let template = &def["row"];
        let unmeasured = def.get("unmeasured").is_some_and(|v| !v.is_null())
            || def.get("error").is_some_and(|v| !v.is_null());
        if unmeasured {
            rows.push(watcher::Row {
                kind: text(&def["name"]).unwrap_or_default(),
                reason: String::new(),
                next_command: String::new(),
                subject: None,
                ts: None,
                unmeasured: true,
            });
            continue;
        }
        if !pace && !template.is_object() {
            continue;
        }
        for row in def["rows"].as_array().into_iter().flatten() {
            if row["insufficient"].as_bool() == Some(true) {
                continue;
            }
            let group = &row["group"];
            let aggs = &row["aggs"];
            rows.push(watcher::Row {
                kind: text(&template["kind"])
                    .or_else(|| pace.then(|| text(&def["name"])).flatten())
                    .unwrap_or_default(),
                reason: reason_of(&text(&template["reason"]).unwrap_or_default(), aggs),
                next_command: text(&template["nextCommand"]).unwrap_or_default(),
                subject: text(&group["origin.host"]).or_else(|| text(&group["subject.id"])),
                ts: text(&row["bucket"]).or_else(|| {
                    ["min:ts", "max:end", "max:ts"]
                        .iter()
                        .find_map(|key| text(&aggs[*key]))
                }),
                unmeasured: false,
            });
        }
    }
    Ok(rows)
}

/// A row template's `reason` with each `{<agg name>}` filled from the row's aggregates, so one definition can name
/// the counts it measured. A placeholder whose aggregate is absent or null stays as written, and text with no
/// placeholder comes back unchanged.
fn reason_of(template: &str, aggs: &Value) -> String {
    let mut filled = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        filled.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            filled.push_str(&rest[open..]);
            return filled;
        };
        let name = &after[..close];
        match agg_text(aggs, name) {
            Some(value) => filled.push_str(&value),
            None => {
                filled.push('{');
                filled.push_str(name);
                filled.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    filled.push_str(rest);
    filled
}

/// One aggregate as the reason writes it: a whole number without a fraction, anything else as the answer holds it.
fn agg_text(aggs: &Value, name: &str) -> Option<String> {
    match aggs.get(name)? {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(match number.as_f64() {
            Some(n) if n.fract() == 0.0 && n.abs() < 9.0e15 => (n as i64).to_string(),
            Some(n) => n.to_string(),
            None => number.to_string(),
        }),
        other => Some(other.to_string()),
    }
}

/// Refreshes the per-machine questions view by listing once: `<host> questions --json`.
struct QuestionsRefresh {
    root: PathBuf,
}

impl watcher::QuestionsView for QuestionsRefresh {
    fn refresh(&self) -> Result<(), String> {
        let status = Command::new(host_binary())
            .args(["questions", "--json"])
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        status
            .success()
            .then_some(())
            .ok_or_else(|| "questions failed".to_owned())
    }
}

/// The wake door, in process: the same ports `supervisor wake` runs on.
struct WakeInProcess {
    root: PathBuf,
    payload_root: PayloadRoot,
    /// A head this run paused gave its slot up: that raises no event, so the run's admission has to follow.
    slot_freed: bool,
}

impl keep::Wake for WakeInProcess {
    fn wake(&self, kind: &str, subject: &str) -> keep::WakeOutcome {
        match run_wake(&self.root, self.payload_root, kind, subject) {
            Ok(outcome) => match outcome {
                wake::WakeOutcome::StartFailed(_)
                | wake::WakeOutcome::IdentityUnknown
                | wake::WakeOutcome::RoleHeldOtherProject
                | wake::WakeOutcome::ProjectIdMissing
                | wake::WakeOutcome::Backoff => keep::WakeOutcome::Refused,
                _ => keep::WakeOutcome::Woken,
            },
            Err(_) => keep::WakeOutcome::Refused,
        }
    }

    fn stop_stuck(&self, subject: &str) -> keep::StopOutcome {
        let outcome = with_wake_ports(&self.root, self.payload_root, |ports, _| {
            wake::stop_stuck(
                ports,
                wake::Trigger {
                    trigger: fgos_supervision::queue::STUCK_KIND,
                    subject,
                },
            )
        });
        match outcome {
            Ok(wake::StuckOutcome::Stopped) => keep::StopOutcome::Stopped,
            Ok(wake::StuckOutcome::Kept | wake::StuckOutcome::NotLive) => keep::StopOutcome::Kept,
            Ok(wake::StuckOutcome::Failed(_)) | Err(_) => keep::StopOutcome::Refused,
        }
    }

    fn awaits_admission(&self) -> bool {
        let project = seat_project(&self.root);
        let head_waits = lanes::read_waiters(&fgos_holder_lock::state_root::lock_root())
            .iter()
            .any(|(_, w)| w.project == project && w.kind != lanes::WORKER_KIND);
        self.slot_freed || head_waits || {
            let main = fgos_git::main_checkout_root(&self.root)
                .ok()
                .flatten()
                .unwrap_or_else(|| self.root.clone());
            super::allocator::run::list(&main).unstarted
        }
    }

    fn admit_waiting(&self) {
        let ran = with_scheduled_ports(&self.root, self.payload_root, |ports| {
            wake::admit_waiting(
                ports,
                wake::Trigger {
                    trigger: "seat-waiting",
                    subject: "keeper-run",
                },
            )
        });
        if let Err(refusal) = ran {
            eprintln!("seat-waiting admission: {}", refusal.message);
        }
    }
}

fn run_wake(
    root: &Path,
    payload_root: PayloadRoot,
    trigger: &str,
    subject: &str,
) -> Result<wake::WakeOutcome, CategorisedRefusal> {
    with_scheduled_ports(root, payload_root, |ports| {
        wake::wake(
            ports,
            &wake_settings(root),
            wake::Trigger { trigger, subject },
        )
    })
}

/// The wake door's admission and keeper ports, built once and handed to `run`.
fn with_scheduled_ports<T>(
    root: &Path,
    payload_root: PayloadRoot,
    run: impl FnOnce(&wake::ScheduledPorts) -> T,
) -> Result<T, CategorisedRefusal> {
    let queue = open_queue(root)?;
    let history = KeeperHistory {
        root: root.to_path_buf(),
    };
    with_wake_ports(root, payload_root, |ports, started| {
        let snapshot = KeeperSnapshot {
            root: root.to_path_buf(),
            history: &history,
            started,
            read: RefCell::new(Vec::new()),
            seamed: RefCell::new(BTreeSet::new()),
            offered: RefCell::default(),
            plans: RefCell::new(Vec::new()),
        };
        let players = KeeperPlayers {
            root: root.to_path_buf(),
            started,
            host: host_binary(),
            lead_claims: Cell::new(0),
            planner_claims: Cell::new(0),
            discovery_claims: Cell::new(0),
            seamed: &snapshot.seamed,
            offered: &snapshot.offered,
            starts: BTreeMap::new(),
            rounds: BTreeMap::new(),
            cases: OnceCell::new(),
            budget_plans: OnceCell::new(),
            budget_waiting: OnceCell::new(),
            hold_facts: OnceCell::new(),
        };
        run(&wake::ScheduledPorts {
            admission: ports,
            keeper: keeper::Ports {
                snapshot: &snapshot,
                history: &history,
                players: &players,
                raise: &queue,
            },
            moot: &|| rule_moot_events(root, &queue),
        })
    })
}

/// Builds the wake door's real ports once and hands them to `run`.
fn with_wake_ports<T>(
    root: &Path,
    payload_root: PayloadRoot,
    run: impl FnOnce(&wake::Ports, &RefCell<BTreeSet<String>>) -> T,
) -> Result<T, CategorisedRefusal> {
    let queue = open_queue(root)?;
    let project = HostProject {
        root: root.to_path_buf(),
    };
    let started = RefCell::new(BTreeSet::new());
    let start = HostStart {
        root: root.to_path_buf(),
        started: &started,
    };
    let stop = HostStop {
        root: root.to_path_buf(),
    };
    let portfolio = HostPortfolio {
        root: root.to_path_buf(),
    };
    let log = WakeLogFile {
        root: root.to_path_buf(),
    };
    let telemetry = HostTelemetry {
        root: root.to_path_buf(),
        payload_root,
    };
    let ports = wake::Ports {
        project: &project,
        identity: &HostIdentity {
            root: root.to_path_buf(),
        },
        start: &start,
        stop: &stop,
        portfolio: &portfolio,
        admission: &HostAdmission {
            root: root.to_path_buf(),
        },
        queue: &queue,
        log: &log,
        clock: &Clock,
        telemetry: &telemetry,
    };
    Ok(run(&ports, &started))
}

// Scheduling source and need adapters. Domain reads stay behind the source and component doors.
struct KeeperHistory {
    root: PathBuf,
}
impl KeeperHistory {
    fn ledger(&self) -> Result<fgos_store_core::split::Split, String> {
        super::store_host::split_ledger(&self.root, fgos_supervision::kept::LEDGER, &writer())
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "store-no-repository".to_owned())
    }

    fn snapshot(&self) -> Result<keeper_history::Snapshot, String> {
        let snapshot = keeper_history::snapshot(&mut self.ledger()?)?;
        // The keeper starts things on what it reads, so it waits for the events that are missing.
        if snapshot.incomplete {
            return Err("keeper-history-incomplete".into());
        }
        Ok(snapshot)
    }
}
impl keeper::History for KeeperHistory {
    fn read(&self) -> Result<Vec<keeper::Decision>, String> {
        self.snapshot().map(|s| s.decisions)
    }
    fn record(&self, decision: &keeper::Decision) -> Result<(), String> {
        keeper_history::record(&mut self.ledger()?, decision, &iso_of(now_secs()))
    }
}

struct KeeperPlayers<'a> {
    root: PathBuf,
    started: &'a RefCell<BTreeSet<String>>,
    host: PathBuf,
    // Snapshot-local claims keep two absent leads, planners or discoveries from both taking the last slot.
    lead_claims: Cell<usize>,
    planner_claims: Cell<usize>,
    discovery_claims: Cell<usize>,
    /// The items whose seam record needs a capability, as the last read named them: the keeper starts such a record
    /// with `workflow start --item`, never as a case activity.
    seamed: &'a RefCell<BTreeSet<String>>,
    offered: &'a RefCell<Offered>,
    starts: BTreeMap<keeper::Key, u64>,
    /// The starts the keeper history holds per record, which a round cap is judged against.
    rounds: BTreeMap<keeper::Key, usize>,
    /// The item cases, read once per snapshot.
    cases: OnceCell<Vec<super::item_discovery::ItemCase>>,
    /// The plans and the planners waiting for approval, read once per snapshot: every record judged against a
    /// budget asks for both, and each read folds the whole work-item record. What the snapshot itself starts is
    /// counted by the claims above and by `started`.
    budget_plans: OnceCell<Vec<Plan>>,
    budget_waiting: OnceCell<BTreeSet<String>>,
    /// What the owner's holds are judged from, read once per snapshot for the same reason.
    hold_facts: OnceCell<super::allocator::holds::Facts>,
}

impl KeeperPlayers<'_> {
    fn budget_plans(&self) -> Result<&[Plan], String> {
        if let Some(plans) = self.budget_plans.get() {
            return Ok(plans);
        }
        let plans = HostPortfolio {
            root: self.root.clone(),
        }
        .read()?;
        Ok(self.budget_plans.get_or_init(|| plans))
    }

    fn budget_waiting(&self) -> &BTreeSet<String> {
        self.budget_waiting
            .get_or_init(|| planners_waiting_for_approval(&self.root))
    }
}

/// The rounds each started record has used, as `keeper::rounds` counts them.
fn rounds_of(past: &[keeper::Decision]) -> BTreeMap<keeper::Key, usize> {
    past.iter()
        .filter(|d| d.action == keeper::Action::Start)
        .map(|d| {
            let used = keeper::rounds(past, &d.item, &d.step);
            ((d.item.clone(), d.step.clone()), used)
        })
        .collect()
}

/// Whether the record's need has used its rounds: the keeper raises `round-cap` for it and starts nothing.
fn at_round_cap(
    rounds: &BTreeMap<keeper::Key, usize>,
    record: &keeper::Record,
    need: &keeper::Need,
) -> bool {
    need.max_rounds
        .is_some_and(|cap| rounds.get(&record.key()).copied().unwrap_or(0) >= cap as usize)
}

pub(super) fn placement_pending(bytes: &[u8]) -> bool {
    let Ok(p) = serde_json::from_slice::<Value>(bytes) else {
        return true;
    };
    !(p["retiredAt"].is_string()
        || p["retiredReason"] == "sleep"
        || p["runDir"]
            .as_str()
            .is_some_and(|dir| Path::new(dir).join("closed.json").exists()))
}

fn pending_planner_roles(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(".fgos/runtime/session-rotation")) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let lineage = name.to_str()?;
            if !lineage.starts_with("planner-") {
                return None;
            }
            match std::fs::read(entry.path().join("placement.json")) {
                Ok(bytes) if placement_pending(&bytes) => Some(format!("head:{lineage}")),
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    Some(format!("head:{lineage}"))
                }
                _ => None,
            }
        })
        .collect()
}

fn head_target(role: &str) -> Option<(&str, &str)> {
    let lineage = role.strip_prefix("head:")?;
    if lineage.contains(['/', '\\']) {
        return None;
    }
    let (persona, name) = lineage.split_once('-')?;
    (!name.is_empty() && !name.contains('/') && !name.contains("..")).then_some((persona, name))
}

impl KeeperPlayers<'_> {
    /// The new entry this start would open, as `(address, holder)`, which the owner's holds are asked about: an
    /// item's discovery, or the shaper or planner the seam offers. A lead's entry is opened by admission, which reads
    /// the holds itself, and whatever carries a claimed phase on (a restart, a rotation, a wake, the secretary and the
    /// supervisor) is never stopped.
    fn new_entry(&self, item: &str, need: &keeper::Need) -> Option<(String, String)> {
        let holder = match need.kind {
            keeper::NeedKind::Capability if self.seamed.borrow().contains(item) => {
                portfolio::discovery_holder(item)
            }
            keeper::NeedKind::Capability => return None,
            keeper::NeedKind::Role | keeper::NeedKind::Actor => {
                let (persona, name) = self.successor(&need.reference)?;
                let offered = self.offered.borrow().records.contains(item);
                if !offered || !matches!(persona.as_str(), "shaper" | "planner") {
                    return None;
                }
                format!("head:{persona}-{name}")
            }
        };
        Some((format!("discussion:{item}"), holder))
    }
}

impl sources::Heads for KeeperPlayers<'_> {
    fn state(&self, role: &str) -> keeper::ActorState {
        if self.started.borrow().contains(role) {
            return keeper::ActorState::Unknown;
        }
        match wake::Identity::holder(
            &HostIdentity {
                root: self.root.clone(),
            },
            role,
        ) {
            wake::Holder::Live { project_id } => {
                let ours = wake::Project::project(&HostProject {
                    root: self.root.clone(),
                });
                if ours.is_some_and(|p| p.id == project_id) {
                    keeper::ActorState::Live
                } else {
                    keeper::ActorState::Unknown
                }
            }
            wake::Holder::Unknown => keeper::ActorState::Unknown,
            wake::Holder::NotLive => {
                let Some((persona, name)) = head_target(role) else {
                    return keeper::ActorState::Unknown;
                };
                let file = placement_file(&self.root, &format!("{persona}-{name}"));
                match std::fs::read(&file) {
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        keeper::ActorState::NotLive
                    }
                    Err(_) => keeper::ActorState::Unknown,
                    Ok(bytes) => {
                        if placement_pending(&bytes) {
                            keeper::ActorState::Unknown
                        } else {
                            keeper::ActorState::NotLive
                        }
                    }
                }
            }
        }
    }
    fn sleep_until(&self, role: &str) -> Option<String> {
        let p = head_placement(&self.root, role)?;
        (p["retiredReason"] == "sleep")
            .then(|| p["wakeAt"].as_str().map(str::to_owned))
            .flatten()
    }
}

impl KeeperPlayers<'_> {
    fn claim_lead_slot(&self, occupied: usize, max: usize) -> Option<String> {
        if occupied.saturating_add(self.lead_claims.get()) >= max {
            Some("lead-cap".into())
        } else {
            self.lead_claims.set(self.lead_claims.get() + 1);
            None
        }
    }

    /// Whether this snapshot has a planner place left: `under_cap` and `all` are `supervisor::planner_slot_free`'s.
    fn planner_slot_free(&self, under_cap: usize, all: usize, max_leads: usize) -> bool {
        let claimed = self.planner_claims.get();
        supervisor::planner_slot_free(
            under_cap.saturating_add(claimed),
            all.saturating_add(claimed),
            max_leads,
        )
    }

    fn claim_planner_slot(&self, under_cap: usize, all: usize, max_leads: usize) -> Option<String> {
        if self.planner_slot_free(under_cap, all, max_leads) {
            self.planner_claims.set(self.planner_claims.get() + 1);
            None
        } else {
            Some("at-cap".into())
        }
    }

    /// The places taken now: the discoveries under way and the ones this snapshot has claimed.
    fn discovery_places(&self, workflows: &BTreeSet<String>, window: u64) -> usize {
        let now = now_secs().max(0) as u64;
        discovering(self.item_cases(), &self.starts, workflows, now, window)
            .len()
            .saturating_add(self.discovery_claims.get())
    }

    /// A discovery takes a place while a live process runs it, and from a keeper start inside the start window until
    /// its run ends. `workflows` are the Workflows that discover. A limit of 0 starts none.
    fn claim_discovery_slot(
        &self,
        workflows: &BTreeSet<String>,
        max: usize,
        window: u64,
    ) -> Option<String> {
        if self.discovery_places(workflows, window) >= max {
            Some("discover-cap".into())
        } else {
            self.discovery_claims.set(self.discovery_claims.get() + 1);
            None
        }
    }

    fn item_cases(&self) -> &[super::item_discovery::ItemCase] {
        self.cases
            .get_or_init(|| super::item_discovery::item_cases(&self.root))
    }

    /// How long a keeper start counts as under way before its process has to show.
    fn start_window(&self) -> u64 {
        let settings = wake_settings(&self.root);
        settings
            .active_interval_sec
            .saturating_mul(settings.overdue_factor)
            .max(0) as u64
    }

    fn actor(&self, reference: &str) -> Result<Option<fgos_identity::directory::Listed>, String> {
        let (state, _) = fgos_holder_lock::state_root();
        match fgos_identity::directory::resolve(
            &state,
            reference,
            &fgos_process::facts::judge_here,
            None,
            &fgos_identity::directory::NoTerminal,
        ) {
            Ok(holder) => Ok(Some(holder)),
            Err(e) if e.reason == "not-found" => Ok(None),
            Err(e) => Err(e.reason.into()),
        }
    }
    fn successor(&self, reference: &str) -> Option<(String, String)> {
        if let Some((persona, name)) = head_target(reference) {
            return Some((persona.into(), name.into()));
        }
        // Ask Identity for retained identifiers, then require its actual liveness proof.
        // The conservative lookup alone never permits a successor.
        let (state, _) = fgos_holder_lock::state_root();
        let holder = fgos_identity::directory::resolve(
            &state,
            reference,
            &|_| fgos_process::facts::Verdict::Unknown,
            None,
            &fgos_identity::directory::NoTerminal,
        )
        .ok()?;
        if !fgos_identity::directory::session_proven_dead(
            &state,
            &holder.id,
            &fgos_process::facts::judge_here,
        ) {
            return None;
        }
        let project = wake::Project::project(&HostProject {
            root: self.root.clone(),
        })?;
        if holder.project_id.as_deref() != Some(project.id.as_str()) {
            return None;
        }
        let head = holder.ids?.head?;
        Some((head.persona, head.name))
    }
    fn command(&self, args: &[String]) -> Result<(), String> {
        let output = Command::new(&self.host)
            .args(args)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            Err(keeper::door_failure(
                output.status.code().unwrap_or(-1),
                &String::from_utf8_lossy(&output.stdout),
                &String::from_utf8_lossy(&output.stderr),
            ))
        }
    }
    /// Reuse the process door: the one-shot wake must not wait for a whole Unit run.
    #[cfg(unix)]
    fn start_run(&self, args: &[String]) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut argv = vec![exe.into_os_string()];
        argv.extend(args.iter().map(std::ffi::OsString::from));
        let logs = self.root.join(".fgos/runtime/keeper");
        std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
        fgos_process::mapped::spawn_detached(
            &argv,
            &self.root,
            &[],
            &[],
            Some(&logs.join("runs.log")),
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    }
    #[cfg(not(unix))]
    fn start_run(&self, _: &[String]) -> Result<(), String> {
        Err("keeper-detached-start-unsupported".into())
    }
    /// Candidate worker-lane claims and the current held slots, judged by the existing referee.
    /// The run door still acquires its lane atomically; this read is not a reservation.
    fn resource_hold(&self) -> Result<Option<String>, String> {
        let ceiling = required_capacity(&self.root, "workerSlots.ceiling")?;
        let lanes = fgos_run_supervisor::lanes::snapshot(
            &fgos_holder_lock::state_root::lock_root(),
            ceiling as u64,
        );
        // The snapshot names only the seats a worker has taken before: on a machine where none has, no seat file is
        // there yet and every lane under the ceiling is free.
        let Some(slot) = lanes
            .seats
            .iter()
            .find(|s| !s.held)
            .or_else(|| lanes.seats.first())
        else {
            return Ok((lanes.free == 0).then(|| "resource-held".into()));
        };
        let claim = json!({"space": "resource", "ref": format!("lane#{}", slot.k)});
        let mut nodes = vec![json!({"id": "candidate", "claims": [claim], "layer": 1})];
        let mut exclusions = vec![];
        for seat in lanes.seats.iter().filter(|s| s.held) {
            let id = format!("held-{}", seat.k);
            nodes.push(json!({"id": id, "claims": [{"space": "resource", "ref": format!("lane#{}", seat.k)}], "layer": 1}));
            if seat.k == slot.k {
                exclusions.push(json!({"a": "candidate", "b": id, "shared": [claim]}));
            }
        }
        let verdict = fgos_resource_referee::evaluate(&json!({"nodes": nodes, "graph": {"cycles": [], "dangling": []}, "exclusions": exclusions}), &json!({"rules": []}), None).map_err(|e| e.to_string())?;
        Ok(
            (verdict.verdict == fgos_resource_referee::VerdictKind::Reject)
                .then(|| "resource-held".into()),
        )
    }
}
impl sources::Resolver for KeeperPlayers<'_> {
    fn actor(&self, record: &keeper::Record) -> keeper::ActorState {
        use sources::Heads;
        let Some(need) = &record.needs else {
            return keeper::ActorState::NotLive;
        };
        match need.kind {
            keeper::NeedKind::Role => self.state(&need.reference),
            keeper::NeedKind::Capability => sources::capability_actor(
                record,
                self.starts.get(&record.key()).copied(),
                now_secs().max(0) as u64,
                self.start_window(),
            ),
            keeper::NeedKind::Actor => match self.actor(&need.reference) {
                Ok(Some(holder)) => {
                    let ours = wake::Project::project(&HostProject {
                        root: self.root.clone(),
                    });
                    if holder.liveness == fgos_identity::Liveness::Alive
                        && ours.is_some_and(|p| Some(p.id) == holder.project_id)
                    {
                        keeper::ActorState::Live
                    } else {
                        keeper::ActorState::Unknown
                    }
                }
                Ok(None) => self
                    .successor(&need.reference)
                    .map(|(persona, name)| self.state(&format!("head:{persona}-{name}")))
                    .unwrap_or(keeper::ActorState::Unknown),
                _ => keeper::ActorState::Unknown,
            },
        }
    }
    fn answered(&self, question: &str) -> bool {
        use fgos_questions::store::{fold, LogOpener, State};
        let Ok(Some(log)) = super::questions::HostLogOpener::reader().open(&self.root) else {
            return false;
        };
        let Ok(events) = log.read() else {
            return false;
        };
        fold(&events)
            .get(question)
            .is_some_and(|q| matches!(q.state, State::Answered | State::Acked | State::Defaulted))
    }
    fn seat(&self, record: &keeper::Record) -> Option<keeper::Seat> {
        let need = record.needs.as_ref()?;
        match need.kind {
            keeper::NeedKind::Capability => Some(keeper::Seat::Worker),
            keeper::NeedKind::Role | keeper::NeedKind::Actor => {
                let (persona, name) = self.successor(&need.reference)?;
                lanes::HEAD_PERSONAS
                    .contains(&persona.as_str())
                    .then(|| keeper::Seat::Head(format!("head:{persona}-{name}")))
            }
        }
    }
    fn start_hold(&self, record: &keeper::Record) -> Result<Option<String>, String> {
        if let Some(need) = record.needs.as_ref() {
            if let Some((address, holder)) = self.new_entry(&record.item, need) {
                let facts = self
                    .hold_facts
                    .get_or_init(|| super::allocator::holds::Facts::shared(&main_of(&self.root)));
                if let Some(why) = facts.start_refusal(&address, &holder) {
                    return Ok(Some(why));
                }
            }
        }
        {
            // A discovery, a shaper or a planner the seam offers starts only from this machine's list.
            let offered = self.offered.borrow();
            let lead = record.needs.as_ref().is_some_and(|n| {
                head_target(&n.reference).is_some_and(|(persona, _)| persona == "lead")
            });
            if !lead
                && offered.records.contains(&record.item)
                && !offered.list.records.contains(&record.item)
            {
                return Ok(Some(offered.list.unlisted.to_owned()));
            }
        }
        let seats = measured_seats(&self.root)?;
        // With no level every start needs a free worker lane.
        if seats.is_none() {
            if let Some(reason) = self.resource_hold()? {
                return Ok(Some(reason));
            }
        }
        // With a level, a start needs a seat of its own kind, a head one also the machine's floors. Read only: the
        // view holds nothing and writes no marker.
        let no_room = || -> Option<String> {
            let seats = seats.as_ref()?;
            let head = matches!(self.seat(record)?, keeper::Seat::Head(_));
            if seats.free(head) == 0 {
                return Some(keeper::RESOURCE_HELD.to_owned());
            }
            head.then(|| fgos_run_supervisor::controller::launch::worker_start_hold(&self.root))
                .flatten()
        };
        let capability = record
            .needs
            .as_ref()
            .is_some_and(|n| n.kind == keeper::NeedKind::Capability);
        if capability && self.seamed.borrow().contains(&record.item) {
            // A record out of rounds is not started, so it takes no place from the ones behind it.
            if record
                .needs
                .as_ref()
                .is_some_and(|n| at_round_cap(&self.rounds, record, n))
            {
                return Ok(None);
            }
            let max = config_count(&self.root, "supervisor.maxDiscoveries")?;
            let (_, catalog) = domain_routes(&self.root, "coding")?;
            let workflows = same_stage(&catalog, &record.step);
            let window = self.start_window();
            if self.discovery_places(&workflows, window) < max {
                if let Some(hold) = super::head_claim::discovery_hold(&self.root, &record.item) {
                    return Ok(Some(hold));
                }
            }
            // The cap is named before the room, and a start without room claims no place.
            return Ok(match no_room() {
                Some(hold) if self.discovery_places(&workflows, window) < max => Some(hold),
                _ => self.claim_discovery_slot(&workflows, max, window),
            });
        }
        let head_persona = record.needs.as_ref().and_then(|n| match n.kind {
            keeper::NeedKind::Role => {
                head_target(&n.reference).map(|(persona, _)| persona.to_owned())
            }
            keeper::NeedKind::Actor => self.successor(&n.reference).map(|(persona, _)| persona),
            keeper::NeedKind::Capability => None,
        });
        if head_persona.as_deref() == Some("lead") {
            // A running plan's own lead fills the slot admission reserved for it (under `maxLeads` or the fast-lane
            // reserve): the keeper starts it without judging that slot a second time.
            let admitted = self
                .budget_plans()?
                .iter()
                .any(|p| p.dir == record.item && p.status == "running");
            if admitted {
                return Ok(no_room());
            }
            let max = required_capacity(&self.root, "supervisor.maxLeads")?;
            let load = current_lead_loads(&self.root, self.started, self.budget_plans()?)?.all;
            // The cap is named before the room, and a start without room claims no slot.
            return Ok(match no_room() {
                Some(hold) if load.saturating_add(self.lead_claims.get()) < max => Some(hold),
                _ => self.claim_lead_slot(load, max),
            });
        }
        if head_persona.as_deref() == Some("planner") {
            let max = required_capacity(&self.root, "supervisor.maxLeads")?;
            let project = wake::Project::project(&HostProject {
                root: self.root.clone(),
            })
            .ok_or("project-id-missing")?;
            let loads = current_lead_loads(&self.root, self.started, self.budget_plans()?)?;
            let (planners, _) = live_or_started_planners(
                &self.root,
                self.started,
                &project.id,
                self.budget_waiting(),
            )?;
            let under_cap = loads.planner_cap.saturating_add(planners.len());
            let all = loads.all.saturating_add(planners.len());
            return Ok(match no_room() {
                Some(hold) if self.planner_slot_free(under_cap, all, max) => Some(hold),
                _ => self.claim_planner_slot(under_cap, all, max),
            });
        }
        Ok(no_room())
    }
}
/// `step` and every Workflow that declares the same input stage: they share one limit.
fn same_stage(catalog: &[fgos_workflow::definition::CatalogEntry], step: &str) -> BTreeSet<String> {
    let stage = |e: &fgos_workflow::definition::CatalogEntry| {
        e.workflow["input"]["stage"].as_str().map(str::to_owned)
    };
    let of_step = catalog.iter().find(|e| e.id == step).and_then(stage);
    catalog
        .iter()
        .filter(|e| of_step.is_some() && stage(e) == of_step)
        .map(|e| e.id.clone())
        .chain([step.to_owned()])
        .collect()
}

/// The items whose discovery takes a place: those a live process runs a case of one of `workflows` of, and those the
/// keeper started inside `window` whose run has not ended (no case of the item that nothing runs was written to since
/// the start).
pub(super) fn discovering<'a>(
    cases: &'a [super::item_discovery::ItemCase],
    starts: &'a BTreeMap<keeper::Key, u64>,
    workflows: &BTreeSet<String>,
    now: u64,
    window: u64,
) -> BTreeSet<&'a str> {
    let of_step = || cases.iter().filter(|c| workflows.contains(&c.workflow_id));
    let running = of_step().filter(|c| c.running).map(|c| c.item.as_str());
    let under_way = starts.iter().filter_map(|((item, started), at)| {
        let ended = of_step().any(|c| &c.item == item && !c.running && c.last_event >= *at);
        (workflows.contains(started) && now.saturating_sub(*at) < window && !ended)
            .then_some(item.as_str())
    });
    running.chain(under_way).collect()
}

/// The start of a seam item's Workflow, which opens (or carries on) its case itself.
fn item_start_args(decision: &keeper::Decision) -> Vec<String> {
    [
        "workflow",
        "start",
        &decision.step,
        "--item",
        &decision.item,
        "--json",
    ]
    .map(str::to_owned)
    .to_vec()
}

impl keeper::Players for KeeperPlayers<'_> {
    // A discovery's row is claimed before its start is recorded, so a refusal is known at once; the run it starts
    // adopts the claim.
    fn claim(&self, decision: &keeper::Decision, need: &keeper::Need) -> Result<(), String> {
        // Read again immediately before the start: a hold placed since the records were judged stops it.
        if let Some((address, holder)) = self.new_entry(&decision.item, need) {
            let main = main_of(&self.root);
            if let Some(why) = super::allocator::holds::machine_start(&main, &address, &holder) {
                return Err(why);
            }
        }
        if need.kind != keeper::NeedKind::Capability
            || !self.seamed.borrow().contains(&decision.item)
        {
            return Ok(());
        }
        super::head_claim::claim_discovery(&self.root, &decision.item)
    }
    fn start(&self, decision: &keeper::Decision, need: &keeper::Need) -> Result<(), String> {
        // Snapshot supplied referee facts before the keeper chose Start. Only the keeper
        // decides a hold; the run door still acquires the actual lane atomically.
        match need.kind {
            keeper::NeedKind::Role | keeper::NeedKind::Actor => {
                let (persona, name) = self
                    .successor(&need.reference)
                    .ok_or("keeper-successor-unknown")?;
                wake::StartSession::start(
                    &HostStart {
                        root: self.root.clone(),
                        started: self.started,
                    },
                    &persona,
                    &name,
                )
            }
            keeper::NeedKind::Capability => {
                // Only an item's hand-off needs a capability: a case's steps are its driver's to start.
                if !self.seamed.borrow().contains(&decision.item) {
                    return Err("keeper-capability-need-names-no-item".into());
                }
                self.start_run(&item_start_args(decision))
            }
        }
    }
    fn wake(&self, decision: &keeper::Decision, need: &keeper::Need) -> Result<(), String> {
        // The keeper names the recipient; this only mails it.
        // A head waiting on its own running ticket has nothing to read: the ticket wakes it when it settles.
        let delivery = match keeper::delivery(need, self) {
            keeper::Delivery::Send(target)
                if lead_tickets(&self.root, &target) == Some(wake::Activity::Busy) =>
            {
                keeper::Delivery::Skip("work-running")
            }
            delivery => delivery,
        };
        let target = match delivery {
            keeper::Delivery::Send(target) => target,
            keeper::Delivery::Skip(reason) => {
                eprintln!(
                    "keeper: wake of {}:{} skipped: {reason} ({})",
                    decision.item, decision.step, need.reference
                );
                // The decision was recorded before this effect; record the skip beside it so
                // skips can be counted by reason. `History::read` folds the suffix back.
                let skipped = keeper::Decision {
                    reason: format!("{}{}{reason}", decision.reason, keeper::SKIPPED_MARK),
                    ..decision.clone()
                };
                keeper::History::record(
                    &KeeperHistory {
                        root: self.root.clone(),
                    },
                    &skipped,
                )?;
                return Ok(());
            }
        };
        self.command(&[
            "mailbox".into(),
            "send".into(),
            format!(
                "keeper: {}:{} is actionable; read its source before acting.",
                decision.item, decision.step
            ),
            "--to".into(),
            target,
            "--wake".into(),
            "--json".into(),
        ])
    }
}

impl keeper::Recipients for KeeperPlayers<'_> {
    fn is_session(&self, reference: &str) -> bool {
        matches!(self.actor(reference), Ok(Some(_)))
    }
    fn successor(&self, reference: &str) -> Option<String> {
        KeeperPlayers::successor(self, reference)
            .map(|(persona, name)| format!("head:{persona}-{name}"))
    }
}

/// The leads right now, over the trunk's plans and this project's lead roles, less the running fast plans
/// `supervisor.fastLaneLeads` holds; a lead started in this snapshot counts as unknown, never free.
struct LeadLoads {
    /// The count `supervisor.maxLeads` caps (`supervisor::capped_lead_load`, the same arithmetic admission uses).
    all: usize,
    /// The count the planner cap adds its planners to (`supervisor::planner_cap_lead_load`).
    planner_cap: usize,
}

fn current_lead_loads(
    root: &Path,
    started: &RefCell<BTreeSet<String>>,
    plans: &[Plan],
) -> Result<LeadLoads, String> {
    let project = wake::Project::project(&HostProject {
        root: root.to_path_buf(),
    })
    .ok_or("project-id-missing")?;
    let identity = HostIdentity {
        root: root.to_path_buf(),
    };
    let roles = wake::Identity::lead_roles(&identity, &project.id)?;
    let machine = machine_id()?;
    let holder = |role: &str| {
        if started.borrow().contains(role) {
            wake::Holder::Unknown
        } else {
            wake::Identity::holder(&identity, role)
        }
    };
    let load = supervisor::lead_load(
        plans,
        &roles,
        &project.handle,
        &project.id,
        &holder,
        &machine,
    );
    let reserve = config_count(root, "supervisor.fastLaneLeads")?;
    Ok(LeadLoads {
        all: supervisor::capped_lead_load(
            load,
            supervisor::fast_lead_load(plans, &machine),
            reserve,
        ),
        planner_cap: supervisor::planner_cap_lead_load(
            plans,
            &roles,
            &project.handle,
            &project.id,
            &holder,
            &machine,
            reserve,
        ),
    })
}

/// The standing order's facts, read at the trunk tip: the newest order's text and the status of each backlog row it
/// names.
struct StandingFacts {
    order: String,
    rows: BTreeMap<String, String>,
}

const STANDING_ORDERS_PATH: &str = "plans/standing-orders.md";

/// Whether the owner has a question of `role` still unanswered. A store that cannot be read says no.
fn has_open_question(root: &Path, role: &str) -> bool {
    super::backlog_host::owner_questions(root).is_ok_and(|fold| {
        fold.questions().any(|q| {
            matches!(q.state, fgos_questions::store::State::Open)
                && q.asked
                    .asker
                    .head_roles()
                    .into_iter()
                    .any(|r| r.as_str() == role)
        })
    })
}

/// The planner roles whose approval question is unanswered: open, or defaulted (a default approves nothing, so the
/// planner still waits). A question store that cannot be read answers none, so every
/// planner is counted and the cap never grows by mistake.
fn planners_waiting_for_approval(root: &Path) -> BTreeSet<String> {
    let Ok(fold) = super::backlog_host::owner_questions(root) else {
        return BTreeSet::new();
    };
    fold.questions()
        .filter(|q| {
            q.asked.stage == super::backlog_host::APPROVAL_STAGE
                && matches!(
                    q.state,
                    fgos_questions::store::State::Open | fgos_questions::store::State::Defaulted
                )
        })
        .flat_map(|q| q.asked.asker.head_roles())
        .filter(|r| r.starts_with("head:planner-"))
        .cloned()
        .collect()
}

/// The planner roles of this project that the cap counts, and those it leaves out because they wait for the owner's
/// approval (their process and machine-wide seat stay counted elsewhere).
fn live_or_started_planners(
    root: &Path,
    started: &RefCell<BTreeSet<String>>,
    project_id: &str,
    waiting: &BTreeSet<String>,
) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
    let mut planners: BTreeSet<String> = role_holders()
        .map_err(|_| "identity-unreadable".to_owned())?
        .into_iter()
        .filter(|s| s.project_id.as_deref() == Some(project_id))
        .flat_map(|s| s.roles)
        .filter(|r| r.starts_with("head:planner-"))
        .collect();
    planners.extend(
        started
            .borrow()
            .iter()
            .filter(|r| r.starts_with("head:planner-"))
            .cloned(),
    );
    planners.extend(pending_planner_roles(root));
    Ok(planners
        .into_iter()
        .partition(|role| !waiting.contains(role)))
}

fn read_standing_facts(root: &Path) -> Result<StandingFacts, sources::SourceError> {
    let fail = |e: String| sources::SourceError(e);
    let (driver, repo) = GitDriver::open_at(root)
        .map_err(|e| fail(e.cause))?
        .ok_or_else(|| fail("not-a-repository".into()))?;
    let tip = trunk_tip(&driver, &repo).map_err(fail)?;
    let blob = |paths: &[Vec<u8>]| -> Result<Vec<Option<String>>, sources::SourceError> {
        Ok(driver
            .read_paths_at(&repo, &tip, paths, 256 * 1024)
            .map_err(|e| fail(e.cause))?
            .into_iter()
            .map(|read| match read.value {
                PathValue::Blob(bytes) => String::from_utf8(bytes).ok(),
                _ => None,
            })
            .collect())
    };
    // A project with no order file has no order; an unreadable one is a failed source.
    let order = blob(&[STANDING_ORDERS_PATH.as_bytes().to_vec()])?
        .remove(0)
        .unwrap_or_default();
    let wanted = standing_order_source::named_rows(&order);
    // A row's status is the record's, never the line of a printed file.
    let mut rows = BTreeMap::new();
    if !wanted.is_empty() {
        let mut view = super::backlog_host::view(root, "standing-order")
            .map_err(|r| fail(format!("work-item-unreadable:{}", r.code)))?;
        for id in wanted {
            if let Some(item) = view.items.remove(&id) {
                rows.insert(id, item.status_b.unwrap_or(item.status));
            }
        }
    }
    Ok(StandingFacts { order, rows })
}

/// The trunk's settled discussions and the project handle, read through the Git door each tick; unreadable is not
/// empty.
fn trunk_settled(root: &Path) -> Result<(String, Vec<String>), sources::SourceError> {
    let handle = wake::Project::project(&HostProject {
        root: root.to_path_buf(),
    })
    .map(|p| p.handle)
    .ok_or_else(|| sources::SourceError("project-unknown".into()))?;
    let history = fgos_supervision::discussion_source::GitDiscussionHistory::open(root, None)
        .map_err(sources::SourceError)?
        .ok_or_else(|| sources::SourceError("not-a-repository".into()))?;
    let view = super::backlog_host::view(root, "supervision-settled")
        .map_err(|r| sources::SourceError(format!("work-item-unreadable:{}", r.code)))?;
    let settled = fgos_supervision::discussion_source::DiscussionSource::new(history)
        .settled_on_record(|dir| {
            let short = super::portfolio::discussion_id(dir).map(|id| format!("discussion:{id}"));
            short
                .into_iter()
                .chain([format!("discussion:{dir}")])
                .find_map(|address| view.artifacts.get(&address)?.status.clone())
        })
        .map_err(sources::SourceError)?;
    Ok((handle, settled))
}

/// The `source` entries of a discussion's frontmatter in the checkout; none when it cannot be read.
pub(crate) fn discussion_sources(root: &Path, dir: &str) -> Vec<String> {
    let path = root
        .join("plans/discussions")
        .join(dir)
        .join("DISCUSSION.md");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    sources_of_text(&text, &path.display().to_string())
}

/// The `source` entries the frontmatter of a discussion's text names; `name` is the file a parse fault would name.
pub(super) fn sources_of_text(text: &str, name: &str) -> Vec<String> {
    let Some((front, _)) = portfolio::split_frontmatter(text) else {
        return Vec::new();
    };
    fgos_yaml_doc::parse(front.as_bytes(), fgos_yaml_doc::Profile::Tool, name)
        .ok()
        .and_then(|doc| doc.value().to_json().get("source").cloned())
        .and_then(|v| serde_json::from_value::<Vec<String>>(v).ok())
        .unwrap_or_default()
}

/// The seam's view of one artifact: `key` its record key, its work type and ceiling those of `item` (none known: empty
/// work type, no ceiling).
pub(super) fn seam_item(
    key: &str,
    artifact: &str,
    status: &str,
    item: Option<&fgos_work_item::model::item::Item>,
) -> fgos_workflow::records::ItemFacts {
    fgos_workflow::records::ItemFacts {
        item: key.to_owned(),
        work_type: item.map(|i| i.work_type.clone()).unwrap_or_default(),
        artifact: artifact.to_owned(),
        status: status.to_owned(),
        ceiling: item.and_then(|i| i.ceiling.clone()),
        intent: item.and_then(owner_intent),
        missing_input: None,
    }
}

/// The flow facts of the pull for the project at `root`: the items the `ready` and running plans answer and the items
/// open incidents on the queue name, so `backlog query ready|order` reads the order the supervisor admits in. A
/// portfolio, record or queue that cannot be read names none: these facts only move rows up the order.
pub(crate) fn flow_facts(root: &Path) -> (Vec<String>, Vec<String>) {
    let Ok(plans) = (HostPortfolio {
        root: root.to_path_buf(),
    })
    .read() else {
        return Default::default();
    };
    let Ok(work) = work_facts(root, &plans) else {
        return Default::default();
    };
    let incidents = open_queue(root)
        .map(|queue| wake::incident_items(&queue, &work))
        .unwrap_or_default();
    (
        fgos_supervision::pull_order::flow_targets(&plans, &work),
        incidents,
    )
}

/// The pull at stage `plan` over the record, with the items open incidents on the queue name; an unopenable queue
/// names no incident (incidents only move items up the order).
pub(crate) fn preparation_pull(
    root: &Path,
    plans: &[Plan],
    work: &fgos_supervision::pull_order::Work,
) -> fgos_supervision::pull_order::Pull {
    use fgos_supervision::pull_order;
    let incidents = open_queue(root)
        .map(|queue| wake::incident_items(&queue, work))
        .unwrap_or_default();
    let targets = pull_order::flow_targets(plans, work);
    pull_order::pull_order(
        &work.view,
        &pull_order::PullFacts {
            now: &work.now,
            flow_targets: &targets,
            incidents: &incidents,
            signals: &work.signals,
        },
        pull_order::PLAN,
    )
}

/// The items the seam chooses a next workflow for: each ready plan (its lead, which waits for admission), then the
/// latest artifact of each committed item no plan answers (D16): its settled discussion (its planner), open
/// discussion (its shaper) or the bare item (`item:init`). An item whose ceiling does not reach `plan` is never fed.
pub(crate) fn seam_items(
    root: &Path,
    plans: &[Plan],
    work: &fgos_supervision::pull_order::Work,
    pull: &fgos_supervision::pull_order::Pull,
) -> Vec<fgos_workflow::records::ItemFacts> {
    use fgos_supervision::pull_order;
    let ready = plans.iter().filter(|p| p.status == "ready").map(|p| {
        let item = pull_order::plan_items(p, work).into_iter().next();
        let mut facts = seam_item(&p.dir, "plan", "ready", item);
        // A plan's lane is read as its work type, so the route table can give a lane its own rows.
        if p.is_fast() {
            facts.work_type = "fast".to_owned();
        }
        facts
    });
    let open = pull_order::open_records(plans, work, pull)
        .into_iter()
        .map(|r| {
            let item = work.view.items.get(&r.item);
            let mut facts = seam_item(&r.key, r.artifact, &r.status, item);
            // Only a bare row may lack what its intent's workflow takes.
            if r.artifact == "item" {
                fill_intent_input(root, &r.item, &mut facts);
            }
            facts
        });
    ready.chain(open).collect()
}

/// The route table of `domain` and the catalog it routes into: the project's definitions over the running payload's.
pub(crate) fn domain_routes(
    root: &Path,
    domain: &str,
) -> Result<(Value, Vec<fgos_workflow::definition::CatalogEntry>), String> {
    super::workflow_laws::domain_routes(root, crate::active_payload_root, domain)
}

/// What the owner recorded as the item's intent, as the router reads it.
pub(crate) fn owner_intent(
    item: &fgos_work_item::model::item::Item,
) -> Option<fgos_workflow::records::Intent> {
    item.intent
        .as_ref()
        .map(|intent| fgos_workflow::records::Intent {
            word: intent.word.clone(),
            by_owner: intent.by == "owner",
        })
}

/// Fills why the bare row `id` cannot enter the workflow its intent leads to; a judgement that cannot be made is one
/// too, so nothing is entered on doubt.
pub(crate) fn fill_intent_input(
    root: &Path,
    id: &str,
    facts: &mut fgos_workflow::records::ItemFacts,
) {
    let Some(intent) = &facts.intent else {
        return;
    };
    facts.missing_input = super::backlog_host::intent_missing_input(
        root,
        crate::active_payload_root,
        id,
        &intent.word,
    )
    .unwrap_or_else(|refusal| Some(super::backlog_door::refusal_text(&refusal)));
}

/// `fgos workflow records`: every case's records, then the seam's next-workflow record of each item it is fed. When the
/// seam's inputs cannot be read (no repository, no trunk, no coding route table) the case records still answer and
/// `seamUnavailable` names why; an unread seam is never shown as no hand-off.
pub(crate) fn project_workflow_records(root: &Path) -> Result<Value, String> {
    let inputs = (|| {
        let plans = HostPortfolio {
            root: root.to_path_buf(),
        }
        .read()?;
        let work = work_facts(root, &plans)?;
        let pull = preparation_pull(root, &plans, &work);
        let (routes, catalog) = domain_routes(root, "coding")?;
        Ok::<_, String>((seam_items(root, &plans, &work, &pull), routes, catalog))
    })();
    match inputs {
        Ok((items, routes, catalog)) => {
            let seam = fgos_workflow::records::Seam {
                items: &items,
                routes: &routes,
                catalog: &catalog,
            };
            fgos_workflow::records::workflow_records(root, Some(&seam)).map_err(|e| e.0)
        }
        Err(why) => {
            let mut answer =
                fgos_workflow::records::workflow_records(root, None).map_err(|e| e.0)?;
            answer["seamUnavailable"] = Value::String(why);
            Ok(answer)
        }
    }
}

/// The step the keeper keys a seam record by for each head role: the key the hand-off had before it moved onto the
/// seam (the retired discussions source's `plan`, the plans source's `lead`), so a recorded start keeps counting
/// against the round cap and a running plan's lead is one record, whichever source projects it.
pub(super) fn seam_step(role: &str) -> &str {
    match role {
        "planner" => "plan",
        other => other,
    }
}

/// The keeper's `workflow-cases` source: every case's records, then the seam's records with each role named as this
/// project's head for the item (`head:<role>-<name>`). A lead waits for admission: `admit_ready` decides whether a
/// ready plan may run, and once it is `running` the plans source starts its lead, so the seam never starts a lead for
/// an unadmitted plan and never a second one.
fn keeper_workflow_cases(
    root: &Path,
    handle: &str,
    plans: &[Plan],
    offered: &RefCell<Offered>,
    seamed: &RefCell<BTreeSet<String>>,
    item_cases: &[super::item_discovery::ItemCase],
) -> Result<sources::WorkflowCases, sources::SourceError> {
    let (routes, catalog) = domain_routes(root, "coding").map_err(sources::SourceError)?;
    let work = work_facts(root, plans).map_err(sources::SourceError)?;
    let pull = preparation_pull(root, plans, &work);
    let mut items = seam_items(root, plans, &work, &pull);
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let list = super::allocator::run::list(&main);
    // The list's order, so what is top of it takes a free room first.
    let place = |item: &str| {
        list.records
            .iter()
            .position(|r| r == item)
            .unwrap_or(usize::MAX)
    };
    items.sort_by_cached_key(|f| place(&f.item));
    *offered.borrow_mut() = Offered {
        records: items
            .iter()
            .filter(|f| !(f.artifact == "plan" && f.status == "ready"))
            .map(|f| f.item.clone())
            .collect(),
        list,
    };
    // The head of a paused entry waits with no time limit until it is told to resume.
    let waiting: BTreeSet<String> = super::allocator::pause::halted(&main)
        .unwrap_or_default()
        .into_iter()
        .filter(|h| h.waits())
        .filter_map(|h| h.role)
        .collect();
    let seam = fgos_workflow::records::Seam {
        items: &items,
        routes: &routes,
        catalog: &catalog,
    };
    let mut answer = fgos_workflow::records::workflow_records(root, Some(&seam))
        .map_err(|e| sources::SourceError(e.0))?;
    let claims = open_discussion_claims(root, &items, &work.view);
    // A machine id that cannot be read makes every claim another's: nothing is started on a claimed discussion.
    let machine = machine_id().unwrap_or_default();
    keeper_form(&mut answer, &items, handle, &claims, &machine);
    *seamed.borrow_mut() = discovery_form(&mut answer, &items, item_cases, &catalog);
    let mut cases = serde_json::from_value::<sources::WorkflowCases>(answer)
        .map_err(|e| sources::SourceError(e.to_string()))?;
    for record in &mut cases.records {
        if let Some(need) = record.needs.as_ref() {
            if waiting.contains(&need.reference) {
                record.waiting_on = Some(sources::paused_wait(&need.reference));
            }
        }
    }
    Ok(cases)
}

/// Whether a head may already hold what the seam is fed: an open discussion, or a bare row, which a head opens on.
fn may_be_claimed(facts: &fgos_workflow::records::ItemFacts) -> bool {
    (facts.artifact == "discussion" && facts.status == "open") || facts.artifact == "item"
}

/// The claims that say who already works on the open discussions and bare rows the seam is fed: origin's, which another machine
/// reads before its record does, then the record's. Origin that cannot be read adds none: the start's own claim is
/// refused then.
fn open_discussion_claims(
    root: &Path,
    items: &[fgos_workflow::records::ItemFacts],
    view: &fgos_work_item::model::view::View,
) -> Vec<portfolio::HeldClaim> {
    let open: Vec<String> = items
        .iter()
        .filter(|f| may_be_claimed(f))
        .map(|f| format!("discussion:{}", f.item))
        .collect();
    if open.is_empty() {
        return Vec::new();
    }
    let mut claims =
        super::head_claim::unrecorded_claims(root, &BTreeSet::new()).unwrap_or_default();
    claims.extend(open.into_iter().filter_map(|address| {
        let short = address
            .strip_prefix("discussion:")
            .and_then(portfolio::discussion_id)
            .map(|id| format!("discussion:{id}"));
        let claim = short
            .as_deref()
            .into_iter()
            .chain([address.as_str()])
            .find_map(|a| view.claim_of(a))?;
        Some(portfolio::HeldClaim {
            holder: claim.holder.clone(),
            host: claim.host.clone(),
            address,
            pin: None,
        })
    }));
    claims
}

/// Names each seam role record as this project's head for its item and keys it by [`seam_step`]; a lead record waits
/// for admission. An open discussion that a head of the record's persona already claims names that head instead, so the
/// same lineage is started again with its branch; claimed on another machine, the record is held. Case records pass
/// unchanged.
fn keeper_form(
    answer: &mut Value,
    items: &[fgos_workflow::records::ItemFacts],
    handle: &str,
    claims: &[portfolio::HeldClaim],
    machine: &str,
) {
    let seamed: Vec<&str> = items.iter().map(|f| f.item.as_str()).collect();
    for record in answer["records"].as_array_mut().into_iter().flatten() {
        let item = record["item"].as_str().unwrap_or_default().to_owned();
        if !seamed.contains(&item.as_str()) || record["needs"]["kind"] != "role" {
            continue;
        }
        let role = record["needs"]["ref"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let open = items.iter().any(|f| f.item == item && may_be_claimed(f));
        let address = format!("discussion:{item}");
        let claimed = claims.iter().find(|claim| {
            open && portfolio::claim_persona(&claim.holder) == Some(role.as_str())
                && fgos_work_item::model::view::same_artifact(&claim.address, &address)
        });
        record["step"] = json!(seam_step(&role));
        match claimed {
            Some(claim) if claim.host != machine => {
                if let Some(fields) = record.as_object_mut() {
                    fields.remove("needs");
                    fields.insert(
                        "hold".into(),
                        json!(fgos_work_item::held_other_machine_text(&claim.host)),
                    );
                }
                continue;
            }
            Some(claim) => record["needs"]["ref"] = json!(claim.holder),
            None => {
                record["needs"]["ref"] = json!(format!(
                    "head:{role}-{}",
                    portfolio::head_name(handle, &item)
                ));
            }
        }
        if role == "lead" {
            record["waitingOn"] = json!({ "kind": "event", "ref": "admission" });
        }
    }
}

/// The keeper's view of the Workflows the host conducts for an item (run as a case with a round cap, from
/// `item:init`): the records of their cases are held, since the start that opened them drives them, and a seam item
/// whose case a live process runs waits on it. Returns the seam items that need a capability.
fn discovery_form(
    answer: &mut Value,
    items: &[fgos_workflow::records::ItemFacts],
    cases: &[super::item_discovery::ItemCase],
    catalog: &[fgos_workflow::definition::CatalogEntry],
) -> BTreeSet<String> {
    let conducted: Vec<&str> = catalog
        .iter()
        .filter(|e| {
            let w = &e.workflow;
            w["runner"]["kind"] == "case"
                && !w["runner"]["maxRounds"].is_null()
                && w["input"]["artifact"] == "item"
                && w["input"]["status"] == "init"
        })
        .map(|e| e.id.as_str())
        .collect();
    let cases: Vec<_> = cases
        .iter()
        .filter(|c| conducted.contains(&c.workflow_id.as_str()))
        .collect();
    let mut seamed = BTreeSet::new();
    for record in answer["records"].as_array_mut().into_iter().flatten() {
        let item = record["item"].as_str().unwrap_or_default().to_owned();
        if cases.iter().any(|c| c.id == item) {
            if let Some(fields) = record.as_object_mut() {
                fields.remove("needs");
                fields.remove("waitingOn");
                fields.insert("hold".into(), json!("case-driver:item-discovery"));
            }
        } else if record["needs"]["kind"] == "capability" && items.iter().any(|f| f.item == item) {
            let step = record["step"].as_str().unwrap_or_default();
            if let Some(case) = cases
                .iter()
                .find(|c| c.running && c.item == item && c.workflow_id == step)
            {
                record["waitingOn"] = json!({ "kind": "actor", "ref": case.id });
            }
            seamed.insert(item);
        }
    }
    seamed
}

/// The records the seam offers for a start of their own (every one but a ready plan's, whose lead waits for
/// admission), and this machine's list they are started from.
#[derive(Debug, Default)]
struct Offered {
    records: BTreeSet<String>,
    list: super::allocator::run::List,
}

struct KeeperSnapshot<'a> {
    root: PathBuf,
    history: &'a KeeperHistory,
    started: &'a RefCell<BTreeSet<String>>,
    /// The records of the last read, for the sleep rule that runs after the keeper's decisions.
    read: RefCell<Vec<keeper::Input>>,
    /// Filled by each read for the players that start what was read (see `KeeperPlayers::seamed`).
    seamed: RefCell<BTreeSet<String>>,
    /// Filled by each read: what the seam offered and this machine's list (see `KeeperPlayers::offered`).
    offered: RefCell<Offered>,
    /// The plans read from the trunk tip during this snapshot, reused by `tend_heads`.
    plans: RefCell<Vec<Plan>>,
}
impl KeeperSnapshot<'_> {
    /// The records of every registered source through the one `collect_records` call, the source names and the
    /// keeper history it was judged against. It records no decision and starts nothing.
    fn collect(
        &self,
    ) -> Result<(sources::Collected, Vec<String>, keeper_history::Snapshot), String> {
        let past = self.history.snapshot()?;
        let players = KeeperPlayers {
            root: self.root.clone(),
            started: self.started,
            host: host_binary(),
            lead_claims: Cell::new(0),
            planner_claims: Cell::new(0),
            discovery_claims: Cell::new(0),
            seamed: &self.seamed,
            offered: &self.offered,
            starts: past.starts.clone(),
            rounds: rounds_of(&past.decisions),
            cases: OnceCell::new(),
            budget_plans: OnceCell::new(),
            budget_waiting: OnceCell::new(),
            hold_facts: OnceCell::new(),
        };
        let plans = HostPortfolio {
            root: self.root.clone(),
        }
        .read();
        if let Ok(ref read_plans) = plans {
            *self.plans.borrow_mut() = read_plans.clone();
        }
        // Plans running on another machine are not this keeper's; a no-host plan whose lead is gone
        // here is raised for judgement, never restarted.
        // Without a machine id the plans source is unavailable, as an unreadable portfolio is.
        let watched = machine_id()
            .ok()
            .zip(plans.as_ref().ok())
            .map(|(machine, plans)| {
                portfolio::keeper_plans(plans, &machine, &|role| {
                    sources::Heads::state(&players, role) == keeper::ActorState::NotLive
                })
            });
        let plan_source = watched.as_deref().map(|plans| sources::Plans {
            plans,
            heads: &players,
        });
        let names = config_strings(&self.root, "watcher.schedulingSources");
        // The trunk's settled discussions, read through the Git door each tick; unreadable is not empty.
        let settled = if names
            .iter()
            .any(|n| n == "workflow-cases" || n == "standing-orders")
        {
            trunk_settled(&self.root)
        } else {
            Err(sources::SourceError("not-configured".into()))
        };
        let cases = if names.iter().any(|n| n == "workflow-cases") {
            // Workflow's own read of every case and the seam's next workflow of each ready plan and settled
            // discussion, in process; unreadable is not empty.
            match (&settled, plans.as_ref()) {
                (Ok((handle, _)), Ok(plans)) => keeper_workflow_cases(
                    &self.root,
                    handle,
                    plans,
                    &self.offered,
                    &self.seamed,
                    players.item_cases(),
                ),
                (Err(e), _) => Err(e.clone()),
                (_, Err(_)) => Err(sources::SourceError("plans-unavailable".into())),
            }
        } else {
            Err(sources::SourceError("not-configured".into()))
        };
        let owner_input = StoreOwnerInput {
            root: self.root.clone(),
        };
        let questions = sources::Questions {
            role: SECRETARY_ROLE,
            input: &owner_input,
        };
        let standing_facts = if names.iter().any(|n| n == "standing-orders") {
            read_standing_facts(&self.root)
        } else {
            Err(sources::SourceError("not-configured".into()))
        };
        let standing = match (&standing_facts, &settled, plans.as_ref()) {
            (Ok(facts), Ok((_, settled)), Ok(plans)) => Ok(standing_order_source::StandingOrders {
                order: &facts.order,
                plans,
                rows: &facts.rows,
                settled,
            }),
            (Err(e), _, _) | (_, Err(e), _) => Err(e.clone()),
            (_, _, Err(_)) => Err(sources::SourceError("plans-unavailable".into())),
        };
        let registered = names
            .iter()
            .map(|name| {
                let source: Result<&dyn sources::Source, sources::SourceError> = match name.as_str()
                {
                    "plans" => plan_source
                        .as_ref()
                        .map(|s| s as &dyn sources::Source)
                        .ok_or_else(|| sources::SourceError("plans-unavailable".into())),
                    "workflow-cases" => cases
                        .as_ref()
                        .map(|s| s as &dyn sources::Source)
                        .map_err(Clone::clone),
                    "questions" => Ok(&questions as &dyn sources::Source),
                    "standing-orders" => standing
                        .as_ref()
                        .map(|s| s as &dyn sources::Source)
                        .map_err(Clone::clone),
                    _ => Err(sources::SourceError("source-unknown".into())),
                };
                (name.as_str(), source)
            })
            .collect::<Vec<_>>();
        let started = self.started.borrow().clone();
        let starts = match measured_seats(&self.root)? {
            Some(seats) => keeper::Starts::Seats {
                heads: seats.free(true).saturating_sub(
                    started
                        .iter()
                        .filter(|role| seat_persona(role).is_some())
                        .count(),
                ),
                workers: seats.free(false),
            },
            None => {
                keeper::Starts::Shared(free_worker_lanes(&self.root)?.saturating_sub(started.len()))
            }
        };
        let due = open_due_ids(&open_queue(&self.root).map_err(|r| r.message)?)?;
        let result = sources::collect_records(&registered, &players, starts, due)?;
        Ok((result, names, past))
    }
}

impl keeper::Snapshot for KeeperSnapshot<'_> {
    fn read(&self) -> Result<(Vec<keeper::Input>, keeper::Caps), String> {
        use keeper::History;
        let (result, names, past) = self.collect()?;
        *self.read.borrow_mut() = result.inputs.clone();
        for decision in sources::source_status_decisions(&names, &result.states, &past.decisions) {
            self.history.record(&decision)?;
        }
        Ok((result.inputs, result.caps))
    }
}

/// Local query environment: no new global Observe source or config defaults. The review
/// snapshot is measured afresh only when a definition requests its kind.
struct ReviewEnvironment {
    payload_root: PayloadRoot,
    store: Arc<HeldStore>,
}
impl fgos_observe::metrics_cli::RecordEnvironment for ReviewEnvironment {
    fn embedded_declarations(&self) -> Vec<fgos_observe::record::registry::EmbeddedDeclaration> {
        let mut declarations = super::observe_declarations::embedded_declarations();
        declarations.push(watcher::REVIEW_DECLARATION);
        declarations
    }
    fn payload_root(&self) -> Option<PathBuf> {
        (self.payload_root)().ok()
    }
    fn record_sources(&self) -> Vec<Box<dyn fgos_observe::RecordSource>> {
        let mut sources = super::observe_query::HostRecordEnvironment {
            payload_root: self.payload_root,
        }
        .record_sources();
        sources.push(Box::new(ReviewSource(self.store.clone())));
        sources
    }
    fn held_store(&self) -> Option<&HeldStore> {
        Some(&self.store)
    }
    fn config_number(&self, root: &Path, key: &str) -> Result<Option<f64>, String> {
        super::observe_query::HostRecordEnvironment {
            payload_root: self.payload_root,
        }
        .config_number(root, key)
    }
}

#[cfg(unix)]
fn local_offset_seconds(unix_secs: i64) -> i32 {
    unsafe {
        let secs = unix_secs as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&secs, &mut tm).is_null() {
            0
        } else {
            tm.tm_gmtoff.try_into().unwrap_or(0)
        }
    }
}

#[cfg(not(unix))]
fn local_offset_seconds(_unix_secs: i64) -> i32 {
    0
}

fn review_state_from_portfolio_and_events(
    last_done: Option<&str>,
    plans: &[Plan],
    open_questions: bool,
    latest_event: Option<&str>,
) -> Record {
    let open_plan = plans
        .iter()
        .any(|p| !matches!(p.status.as_str(), "done" | "withdrawn"));
    let new_event = latest_event.is_some_and(|ts| {
        fgos_host_runtime::civil_time::parse_rfc3339_millis(ts)
            > last_done.and_then(fgos_host_runtime::civil_time::parse_rfc3339_millis)
    });
    watcher::review_state_record(last_done, open_plan || open_questions, new_event)
}

/// One warning line naming every plan the review could not read, or `None` when all were read.
fn refused_plans_warning(refusals: &[Value]) -> Option<String> {
    let named: Vec<String> = refusals
        .iter()
        .map(|r| {
            format!(
                "{} ({})",
                r["dir"].as_str().unwrap_or("?"),
                r["code"].as_str().unwrap_or("?")
            )
        })
        .collect();
    (!named.is_empty()).then(|| format!("review-source: plans refused: {}", named.join(", ")))
}

struct ReviewSource(Arc<HeldStore>);
impl fgos_observe::RecordSource for ReviewSource {
    fn source_id(&self) -> &'static str {
        "supervision-review"
    }
    fn kinds(&self) -> &[&str] {
        &["fgos.review.state"]
    }
    fn records(
        &self,
        root: &Path,
        _: &fgos_observe::Window,
    ) -> Result<Vec<Record>, fgos_observe::SourceError> {
        let read = || -> Result<Vec<Record>, String> {
            use fgos_questions::store::{fold, LogOpener, State};
            let held = self.0.read(root)?;
            let last = held
                .iter()
                .filter(|r| r.kind == "fgos.review.done")
                .max_by_key(|r| fgos_host_runtime::civil_time::parse_rfc3339_millis(&r.ts));
            let (plans, refusals) = HostPortfolio {
                root: root.to_path_buf(),
            }
            .read_with_refusals()?;
            if let Some(warning) = refused_plans_warning(&refusals) {
                eprintln!("{warning}");
            }
            let open_question = match super::questions::HostLogOpener::reader()
                .open(root)
                .map_err(|e| e.to_string())?
            {
                Some(log) => fold(&log.read().map_err(|e| e.to_string())?)
                    .questions()
                    .any(|q| q.state == State::Open),
                None => false,
            };
            let history = KeeperHistory {
                root: root.to_path_buf(),
            }
            .snapshot()?;
            let last_ts = last.map(|r| r.ts.as_str());
            Ok(vec![review_state_from_portfolio_and_events(
                last_ts,
                &plans,
                open_question,
                history.latest_event.as_deref(),
            )])
        };
        read().map_err(|message| fgos_observe::SourceError::ReadFailed {
            source_id: "supervision-review",
            message,
        })
    }
}

/// Why decide says nothing can bind: its blocked reason, else its first reason code. An executor that
/// can bind, and a decision that could not be made, are both `None`, so a review is never withheld on a guess.
fn unbindable_cause_of(
    decided: &Result<fgos_execution::decide::DecideAnswer, String>,
) -> Option<String> {
    let answer = decided.as_ref().ok()?;
    if answer.mechanism != "unavailable" || !answer.configured {
        return None;
    }
    match &answer.blocked_reason {
        Some(Some(reason)) => Some(reason.clone()),
        _ => Some(
            answer
                .reason_codes
                .first()
                .cloned()
                .unwrap_or_else(|| "unavailable".to_owned()),
        ),
    }
}

struct HostReview {
    root: PathBuf,
    payload_root: PayloadRoot,
}

impl HostReview {
    fn log_path(&self, started_at: i64) -> PathBuf {
        self.root
            .join(format!(".fgos/runtime/watcher/review-{started_at}.log"))
    }

    #[cfg(unix)]
    fn start_run(&self, args: &[String], log: &Path) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut argv = vec![exe.into_os_string()];
        argv.extend(args.iter().map(std::ffi::OsString::from));
        let parent = log.parent().ok_or("review-log-parent-missing")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        fgos_process::mapped::spawn_detached(&argv, &self.root, &[], &[], Some(log))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    #[cfg(not(unix))]
    fn start_run(&self, _: &[String], _: &Path) -> Result<(), String> {
        Err("review-detached-start-unsupported".into())
    }
}

/// The JSON object `fgos run --json` printed: the last JSON object starting at column 0
/// (single-line or pretty-printed) whose `data` field, or the object itself, carries an
/// `outcome`. Non-JSON stderr lines before or after it are ignored.
fn run_answer(log: &str) -> Option<Value> {
    let mut offset = 0;
    let mut last = None;
    for line in log.split_inclusive('\n') {
        if line.starts_with('{') {
            if let Some(Ok(value)) = serde_json::Deserializer::from_str(&log[offset..])
                .into_iter::<Value>()
                .next()
            {
                let data = value.get("data").unwrap_or(&value);
                if data.is_object() && data.get("outcome").is_some() {
                    last = Some(data.clone());
                }
            }
        }
        offset += line.len();
    }
    last
}

impl keep::Review for HostReview {
    fn in_flight_bound_sec(&self) -> i64 {
        let idle = config_int(&self.root, "watcher.idleIntervalSec", 900);
        let run_timeout = config_int(&self.root, "runner.timeoutMs", 900_000) / 1000;
        let ticks = idle * config_int(&self.root, "watcher.overdueFactor", 3);
        run_timeout.max(ticks) + idle
    }

    fn unbindable_cause(&self) -> Option<String> {
        unbindable_cause_of(&super::dispatch_decide::decide_purpose(
            &self.root, "review",
        ))
    }

    fn start(&self, started_at: i64) -> Result<(), String> {
        let definitions = QueryDefinitions::new(self.root.clone(), self.payload_root);
        let path = definitions
            .resolve(keep::REVIEW_BRIEF)
            .ok_or("review-brief-missing")?;
        let brief = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        self.start_run(&keep::review_run_args(&brief), &self.log_path(started_at))
    }

    fn settled(&self, started_at: i64, expired: bool) -> Result<keep::ReviewSettlement, String> {
        use keep::ReviewSettlement::{Failed, Running, Settled};
        let log_path = self.log_path(started_at);
        let failed = || {
            let _ = std::fs::remove_file(&log_path);
            Ok(Failed)
        };
        let text = std::fs::read(&log_path)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default();
        let Some(data) = run_answer(&text) else {
            return if expired { failed() } else { Ok(Running) };
        };
        if data["outcome"] != "pass" {
            return failed();
        }
        let Some(id) = data["unitRunId"].as_str().filter(|id| !id.is_empty()) else {
            return failed();
        };
        let claim = data["results"]
            .as_array()
            .and_then(|results| results.last())
            .map(|result| &result["runResult"]["agentClaim"]);
        // A blocked or failed claim means the unit could not deliver what it found.
        if claim.is_some_and(|c| matches!(c["status"].as_str(), Some("blocked" | "failed"))) {
            return failed();
        }
        let Some(report) = claim
            .and_then(|c| c["summary"].as_str())
            .filter(|text| !text.trim().is_empty())
        else {
            return failed();
        };
        let Ok(findings) = keep::parse_review_findings(report) else {
            return failed();
        };
        let slug = format!("periodic-review-{id}");
        let now = now_secs();
        let destination = fgos_convention::convention_path(
            &fgos_convention::NameInput {
                kind: "report",
                artifact_type: Some("review"),
                slug: &slug,
                at: None,
                now_millis: now * 1000,
                local_offset_seconds: local_offset_seconds(now),
            },
            None,
        )
        .map_err(|e| e.to_string())?;
        let path = self.root.join(destination.path);
        let parent = path.parent().ok_or("review-report-parent-missing")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        fgos_durable_file::replace_durably(
            parent,
            path.file_name()
                .and_then(|s| s.to_str())
                .ok_or("review-report-name-invalid")?,
            report.as_bytes(),
        )
        .map_err(|e| e.to_string())?;
        Ok(Settled {
            unit_run_id: id.to_owned(),
            findings,
        })
    }

    fn done(&self, started_at: i64, unit_run_id: &str) -> Result<(), String> {
        let mut declarations = super::observe_declarations::embedded_declarations();
        declarations.push(watcher::REVIEW_DECLARATION);
        let door = RecordDoor::new(self.root.clone(), declarations, (self.payload_root)().ok());
        let record = span_record(
            "fgos.review.done",
            SubjectRef {
                kind: "run".into(),
                id: unit_run_id.into(),
            },
            vec![("fgos.review.unitRunId", unit_run_id.into())],
            vec![],
        );
        use fgos_observe::record::store::WriteOutcome::{Duplicate, Written};
        match door.write(record) {
            Written | Duplicate => {
                let _ = std::fs::remove_file(self.log_path(started_at));
                Ok(())
            }
            other => Err(format!("review-done-write-failed: {other:?}")),
        }
    }
}

/// Presence and claim takeover for the watcher tick, over the presence refs and the work-item door's claim verbs.
struct HostClaimWatch {
    root: PathBuf,
}

impl HostClaimWatch {
    fn main(&self) -> PathBuf {
        fgos_git::main_checkout_root(&self.root)
            .ok()
            .flatten()
            .unwrap_or_else(|| self.root.clone())
    }

    fn state() -> PathBuf {
        fgos_holder_lock::state_root().0
    }
}

/// How long a tick waits for the lock presence is read under before leaving the claim sweep to the next one.
const PRESENCE_LOCK_WAIT_MS: u64 = 500;

impl watcher::ClaimWatch for HostClaimWatch {
    fn machine(&self) -> Result<String, String> {
        fgos_identity::machine::read(&Self::state()).map_err(|e| format!("machine id: {e}"))
    }

    fn claims(&self) -> Result<Vec<portfolio::HeldClaim>, String> {
        let mut claims: Vec<portfolio::HeldClaim> =
            portfolio::ArtifactRecord::artifacts(&DoorRecord::reader(&self.root))?
                .into_iter()
                .filter_map(|(address, facts)| {
                    Some(portfolio::HeldClaim {
                        address,
                        holder: facts.holder?,
                        host: facts.host?,
                        pin: facts.pin,
                    })
                })
                .collect();
        // Origin also holds what a cut-off write never recorded. An origin that cannot be read leaves the record.
        let recorded = claims.iter().map(|c| c.address.clone()).collect();
        if let Ok(more) = super::head_claim::unrecorded_claims(&self.main(), &recorded) {
            claims.extend(more);
        }
        // The pin in force of a claimed address also covers the row it names and the rows its source names.
        if !claims.is_empty() {
            let view =
                super::backlog_host::view(&self.main(), "claim-sweep").map_err(|e| e.code)?;
            let pins = super::backlog_host::Pins::read(&self.main());
            for claim in &mut claims {
                claim.pin = pins.of(&view, &claim.address);
            }
        }
        Ok(claims)
    }

    fn standings(&self) -> Result<Option<BTreeMap<String, watcher::Standing>>, String> {
        use fgos_identity::presence::Verdict;
        let lines = match super::presence::standings_within(
            &self.main(),
            &Self::state(),
            PRESENCE_LOCK_WAIT_MS,
        ) {
            Ok(lines) => lines,
            Err(r) if super::presence::is_lock_busy(&r) => return Ok(None),
            Err(r) => return Err(format!("{}: {}", r.reason, r.detail)),
        };
        Ok(Some(
            lines
                .into_iter()
                .map(|line| {
                    let since = line.at.clone().unwrap_or_default();
                    let standing = match line.verdict {
                        Verdict::Fresh { .. } => watcher::Standing::Fresh,
                        Verdict::Stale { .. } => watcher::Standing::Stale { since },
                        Verdict::Retired { .. } => watcher::Standing::Retired { since },
                        Verdict::Unknown => watcher::Standing::Unknown,
                    };
                    (line.machine, standing)
                })
                .collect(),
        ))
    }
}

impl keep::Claims for HostClaimWatch {
    fn held(&self, address: &str) -> Result<Option<portfolio::HeldClaim>, String> {
        let me = watcher::ClaimWatch::machine(self)?;
        Ok(watcher::ClaimWatch::claims(self)?
            .into_iter()
            .find(|claim| claim.address == address && claim.host != me))
    }

    fn take_over(&self, claim: &portfolio::HeldClaim, reason: &str) -> Result<bool, String> {
        let record = DoorRecord::resolved(&self.main())?;
        let call = super::portfolio::DoorCall {
            sub: "claim".to_owned(),
            positional: vec![claim.address.clone()],
            holder: Some(claim.holder.clone()),
            take_over: true,
            reason: Some(reason.to_owned()),
            ..Default::default()
        };
        match record.call(&call) {
            Ok(_) => Ok(true),
            // Another taker won, the holder came back, or the claim moved since the sweep read it.
            Err(r) if r.code.starts_with("held-") || r.code == "holder-fresh" => Ok(false),
            Err(r) => Err(DoorRecord::text(r)),
        }
    }
}

/// The watcher tick under `lock`: the verb's own, or the one a notice waits for.
pub(super) fn run_tick(
    root: &Path,
    payload_root: PayloadRoot,
    arrived: &[String],
    lock: &dyn watcher::TickLock,
) -> Result<watcher::TickReport, CategorisedRefusal> {
    let queue = open_queue(root)?;
    let fetch = FetchTrunk {
        root: root.to_path_buf(),
    };
    let definitions = QueryDefinitions::new(root.to_path_buf(), payload_root);
    let portfolio = HostPortfolio {
        root: root.to_path_buf(),
    };
    let questions = QuestionsRefresh {
        root: root.to_path_buf(),
    };
    let state = TickFiles {
        root: root.to_path_buf(),
    };
    let telemetry = HostTelemetry {
        root: root.to_path_buf(),
        payload_root,
    };
    let ports = watcher::Ports {
        fetch: &fetch,
        definitions: &definitions,
        portfolio: &portfolio,
        questions: &questions,
        clock: &Clock,
        state: &state,
        telemetry: &telemetry,
        lock,
        queue: &queue,
        claims: &HostClaimWatch {
            root: root.to_path_buf(),
        },
    };
    let settings = watcher_settings(root);
    Ok(if arrived.is_empty() {
        watcher::tick(&ports, &settings)
    } else {
        watcher::arrived(&ports, &settings, arrived)
    })
}

// The mailbox notifier: tells a human-facing mailbox that an event was raised, through the host's own
// `mailbox send` verb.
/// The one-line mailbox body for `event`.
fn notice(event: &RaisedEvent) -> String {
    format!(
        "{} {}: {}; next: {}",
        event.kind, event.subject, event.reason, event.next_command
    )
}

/// Runs `<host> mailbox send --to <notify_to> -- "<message>"`. A `None` recipient is `Unavailable`.
struct MailboxNotifier {
    host: String,
    notify_to: Option<String>,
}

impl MailboxNotifier {
    fn new(host: impl Into<String>, notify_to: Option<String>) -> Self {
        Self {
            host: host.into(),
            notify_to,
        }
    }
}

impl keep::Notifier for MailboxNotifier {
    fn notify(&self, event: &RaisedEvent) -> keep::NotifyOutcome {
        self.send(&notice(event))
    }

    fn send(&self, text: &str) -> keep::NotifyOutcome {
        let Some(to) = self.notify_to.as_deref().filter(|t| !t.is_empty()) else {
            return keep::NotifyOutcome::Unavailable;
        };
        let output = std::process::Command::new(&self.host)
            .args(["mailbox", "send", "--to", to, "--"])
            .arg(text)
            .output();
        match output {
            Ok(out) if out.status.success() => keep::NotifyOutcome::Sent,
            Ok(out) => {
                keep::NotifyOutcome::Refused(String::from_utf8_lossy(&out.stderr).trim().to_owned())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => keep::NotifyOutcome::Unavailable,
            Err(e) => keep::NotifyOutcome::Refused(e.to_string()),
        }
    }
}

/// The follow-up rule's host side: a row's `waitingOn` from the work-item record, and the mail to its persona
/// (`head:<persona>`) through the same `mailbox send` the notifier runs.
struct HostFollowups {
    root: PathBuf,
    host: String,
}

impl keep::Followups for HostFollowups {
    fn owner(&self, row: &str) -> Result<Option<String>, String> {
        let view = super::backlog_host::view(&self.root, "keeper-followup").map_err(|e| e.code)?;
        Ok(view
            .items
            .get(row)
            .and_then(|item| item.waiting_on.as_deref())
            .and_then(|w| w.strip_prefix("owner:"))
            .filter(|persona| !persona.is_empty())
            .map(str::to_owned))
    }

    fn deliver(&self, persona: &str, text: &str) -> keep::NotifyOutcome {
        keep::Notifier::send(
            &MailboxNotifier::new(self.host.clone(), Some(format!("head:{persona}"))),
            text,
        )
    }
}

/// What the keeper remembers between runs, in `.fgos/runtime/keeper/rules.json`.
struct KeeperLedger {
    root: PathBuf,
}

impl keep::Ledger for KeeperLedger {
    fn load(&self) -> Result<keep::State, String> {
        let v = read_json(&state_dir(&self.root, "keeper").join("rules.json"))
            .ok_or_else(|| "no readable keeper state".to_owned())?;
        Ok(keep::State {
            review_started: v["reviewStarted"].as_i64(),
            review_failed: v["reviewFailed"].as_i64(),
            notified: v["notified"]
                .as_array()
                .map(|ids| {
                    ids.iter()
                        .filter_map(|id| id.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
        })
    }

    fn save(&self, state: &keep::State) -> Result<(), String> {
        write_json(
            &state_dir(&self.root, "keeper"),
            "rules.json",
            &json!({
                "reviewStarted": state.review_started,
                "reviewFailed": state.review_failed,
                "notified": state.notified,
            }),
        )
    }
}

/// One `fgos keeper digest`: the report-only cleanup findings not yet sent, as one mail.
fn run_digest(root: &Path) -> Result<u64, CategorisedRefusal> {
    let queue = open_queue(root)?;
    let notifier = MailboxNotifier::new(
        host_binary().to_string_lossy().into_owned(),
        config_value(root, "watcher.notifyTo").and_then(|v| v.as_str().map(str::to_owned)),
    );
    keep::digest(&queue, &notifier).map_err(|e| refused("keeper-digest-unsent", e))
}

/// The head doors a pause and a resume go through.
struct PauseHands {
    root: PathBuf,
    /// The lead slots this run's wakes have taken.
    woken: Cell<usize>,
}

impl PauseHands {
    /// Whether a slot is free for the head to come back into: a lead asks for its slot again, as a planner does.
    fn slot_free(
        &self,
        halted: &super::allocator::pause::Halted,
        persona: &str,
    ) -> Result<bool, String> {
        if !matches!(persona, "lead" | "planner") {
            return Ok(true);
        }
        let root = self.root.as_path();
        if wake::Admission::capacity_hold(&HostAdmission {
            root: self.root.clone(),
        })
        .is_some()
        {
            return Ok(false);
        }
        let plans = HostPortfolio {
            root: self.root.clone(),
        }
        .read()?;
        let nothing = RefCell::new(BTreeSet::new());
        let loads = current_lead_loads(root, &nothing, &plans)?;
        let load = loads.all + self.woken.get();
        let max = required_capacity(root, "supervisor.maxLeads")?;
        if persona == "planner" {
            let project = wake::Project::project(&HostProject {
                root: self.root.clone(),
            })
            .ok_or("project-id-missing")?;
            let waiting = planners_waiting_for_approval(root);
            let (planners, _) = live_or_started_planners(root, &nothing, &project.id, &waiting)?;
            let under_cap = loads.planner_cap + self.woken.get() + planners.len();
            return Ok(supervisor::planner_slot_free(
                under_cap,
                load + planners.len(),
                max,
            ));
        }
        let fast = plans
            .iter()
            .any(|p| Some(p.dir.as_str()) == halted.plan() && p.is_fast());
        let reserve = config_count(root, "supervisor.fastLaneLeads")?;
        Ok(load < max || (fast && supervisor::fast_lead_load(&plans, &machine_id()?) < reserve))
    }
}

impl super::allocator::pause::Hands for PauseHands {
    fn head(&self, role: &str) -> fgos_supervision::allocator::pause::Head {
        use fgos_supervision::allocator::pause::Head;
        let identity = HostIdentity {
            root: self.root.clone(),
        };
        if wake::Identity::holder(&identity, role) == wake::Holder::NotLive {
            return Head::Gone;
        }
        let sleepers = KeeperSleepers {
            root: self.root.clone(),
        };
        match keeper::Sleepers::activity(&sleepers, role) {
            wake::Activity::Idle if keeper::Sleepers::may_retire(&sleepers, role) => Head::Idle,
            _ => Head::Busy,
        }
    }

    fn mail(&self, role: &str, text: &str) -> Result<(), String> {
        let out = Command::new(host_binary())
            .args(["mailbox", "send", "--to", role, "--wake", "--"])
            .arg(text)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("mail-unavailable: {e}"))?;
        match out.status.success() {
            true => Ok(()),
            false => Err(refusal_code_of(&out, "mailbox-send")),
        }
    }

    fn sleep(&self, halted: &super::allocator::pause::Halted, role: &str) -> Result<(), String> {
        let limit = required_capacity(&self.root, "watcher.conversationSleepMaxSec")?;
        let order = keeper::SleepOrder {
            role: role.to_owned(),
            wake_at: iso_of(now_secs().saturating_add(i64::try_from(limit).unwrap_or(0))),
            records: halted
                .plan()
                .map(|dir| (dir.to_owned(), "lead".to_owned()))
                .into_iter()
                .collect(),
        };
        keeper::Sleepers::sleep(
            &KeeperSleepers {
                root: self.root.clone(),
            },
            &order,
        )
    }

    fn wake(&self, halted: &super::allocator::pause::Halted, role: &str) -> Result<bool, String> {
        let (persona, name) = head_target(role).ok_or("wake-role-unknown")?;
        if !self.slot_free(halted, persona)? {
            return Ok(false);
        }
        let started = RefCell::new(BTreeSet::new());
        wake::StartSession::start(
            &HostStart {
                root: self.root.clone(),
                started: &started,
            },
            persona,
            name,
        )?;
        if persona == "lead" {
            self.woken.set(self.woken.get() + 1);
        }
        Ok(true)
    }
}

/// One allocator run for the project of `root`; a failure is raised, and what it left is what admission reads.
/// Answers whether a pause gave up a slot; the admission that follows is the caller's.
fn run_allocator(root: &Path, queue: &Queue) -> bool {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    if let Err(why) = super::allocator::run::run(&main) {
        raise_tending_failure(queue, "allocator", why.port, &why.detail);
    }
    // Right after the directions are written and before any start: a resume goes ahead of the unstarted.
    let hands = PauseHands {
        root: root.to_path_buf(),
        woken: Cell::new(0),
    };
    let failed = |subject: &str, why: &str| raise_tending_failure(queue, "pause", subject, why);
    super::allocator::pause::tend(&main, &hands, &failed).unwrap_or_else(|why| {
        raise_tending_failure(queue, "pause", why.port, &why.detail);
        false
    })
}

/// One `fgos keeper run`: the tending steps the tick used to ride, then the event rules over the open events the
/// watcher raised, under the `keeper` repo lock.
fn run_keep(
    root: &Path,
    payload_root: PayloadRoot,
    events_only: bool,
) -> Result<keep::Report, CategorisedRefusal> {
    let queue = open_queue(root)?;
    let lock = RepoLock {
        root: root.to_path_buf(),
        name: "keeper",
    };
    let held = match watcher::TickLock::try_take(&lock) {
        Ok(Some(guard)) => guard,
        Ok(None) => {
            return Ok(keep::Report::skipped_busy());
        }
        Err(e) => return Err(refused("keeper-lock-unavailable", e)),
    };
    let tidied = RefCell::new(Vec::new());
    let mut laps = Steps::new();
    if !events_only {
        tend_on_keep(root, &queue, &tidied, &mut laps);
    }
    // Before any wake, and on a run for events alone too: the recall a hold's due event stands for reaches the
    // owner, and the event wakes nobody.
    tend_hold_recalls(root, &queue);
    // Before any wake: an event whose cause is gone wakes nobody.
    rule_moot_events(root, &queue);
    laps.done("moot");
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    // Before admission: admission starts from the list this leaves.
    let slot_freed = run_allocator(root, &queue);
    laps.done("allocator");
    let wake_adapter = WakeInProcess {
        root: root.to_path_buf(),
        payload_root,
        slot_freed,
    };
    let notifier = MailboxNotifier::new(
        host_binary().to_string_lossy().into_owned(),
        config_value(root, "watcher.notifyTo").and_then(|v| v.as_str().map(str::to_owned)),
    );
    let review = HostReview {
        root: root.to_path_buf(),
        payload_root,
    };
    let claims = HostClaimWatch {
        root: root.to_path_buf(),
    };
    let cleanup = cleanup::HostCleanup::new(main.clone());
    let followups = HostFollowups {
        root: root.to_path_buf(),
        host: host_binary().to_string_lossy().into_owned(),
    };
    let ledger = KeeperLedger {
        root: root.to_path_buf(),
    };
    let failed = |rule: &str, subject: &str, code: &str| {
        raise_tending_failure(&queue, rule, subject, code);
    };
    let mut report = keep::run(
        &keep::Ports {
            events: &queue,
            wake: &wake_adapter,
            review: &review,
            notifier: &notifier,
            claims: &claims,
            cleanup: &cleanup,
            followups: &followups,
            ledger: &ledger,
            clock: &Clock,
            failed: &failed,
        },
        &keeper_settings(root),
    );
    tidy::record_kept(&main, tidied.into_inner(), &mut report);
    drop(held);
    let mut steps = laps.laps().to_vec();
    steps.append(&mut report.steps);
    report.steps = steps;
    report.duration_ms = laps.total_ms();
    emit_keep_span(root, payload_root, &report);
    Ok(report)
}

/// `fgos keeper release`, the scheduler's `release` job: with no open `release-requested` event it does nothing.
/// Otherwise the release rule decides under its own lock, so a run that takes most of an hour holds neither the
/// keeper's lock nor a head's session. A served request is closed with no word to anyone; a failed release raises one
/// `release-failed` event and leaves the requests for a newer commit. Requests raised while a run goes stay open.
fn run_release(root: &Path) -> Result<(Value, String), CategorisedRefusal> {
    use fgos_holder_lock::{acquire, Acquire, Mode, Wait};
    use fgos_run_supervisor::head_request::{release_on_request, Served, Unattended};

    let answer = |outcome: &str, served: usize| {
        (
            json!({"outcome": outcome, "served": served}),
            format!("keeper release: {outcome}"),
        )
    };
    let job = super::scheduler::job_lock(root, "release");
    if let Some(dir) = job.path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| refused("release-lock-unavailable", e))?;
    }
    let _job = match acquire(&job, Mode::Ex, Wait::Try, 0) {
        Acquire::Acquired(handle) => handle,
        Acquire::Held { .. } | Acquire::Timeout { .. } => return Ok(answer("job-busy", 0)),
        Acquire::Unavailable { reason, detail } => {
            return Err(refused(
                "release-lock-unavailable",
                format!("{}: {detail}", reason.as_str()),
            ));
        }
    };
    let queue = open_queue(root)?;
    // Read before the run: only these are served by it.
    let requests: Vec<String> = queue
        .unhandled()
        .map_err(queue_refusal)?
        .into_iter()
        .filter(|event| event.kind == RELEASE_REQUEST_KIND)
        .map(|event| event.id)
        .collect();
    if requests.is_empty() {
        return Ok(answer("not-requested", 0));
    }
    let main = main_of(root);
    let served = release_on_request(Unattended {
        root: main.clone(),
        host_bin: host_binary().to_string_lossy().into_owned(),
        environment: std::env::vars_os()
            .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
            .collect(),
        lock_root: fgos_holder_lock::state_root::lock_root(),
        log: Box::new(|line| eprintln!("{line}")),
    })
    .map_err(|e| refused("release-unserved", e))?;
    match served {
        Served::Done { outcome } => {
            queue
                .mark_handled(&requests, "keeper-release")
                .map_err(queue_refusal)?;
            Ok(answer(outcome, requests.len()))
        }
        Served::Later { why } => Ok(answer(why, 0)),
        Served::Failed { subject, reason } => {
            queue
                .raise(vec![RaisedEvent {
                    id: event_id(RELEASE_FAILED_KIND, &subject, ""),
                    kind: RELEASE_FAILED_KIND.to_owned(),
                    ts: fgos_identity::text::iso_utc_now(),
                    next_command: format!(
                        "cat {}",
                        main.join(".fgos/runtime/head-tickets/keeper")
                            .join(format!("{subject}.json"))
                            .display()
                    ),
                    subject,
                    reason,
                }])
                .map_err(queue_refusal)?;
            Ok(answer("failed", 0))
        }
    }
}

/// The keeper's tending rules, in order, each independent of the others: sleep idle heads, release rotations, login
/// refresh, idle-mail nudge, lead-turn-ended, close dead-runner tickets, question defaults, disk sweep. A rule that
/// fails raises its one keeper event and the next rule still runs. The head rules read the keeper's records; an
/// unreadable snapshot skips them and nothing else. Every keeper run applies all of them: the supervisor wake tends nothing.
fn tend_on_keep(root: &Path, queue: &Queue, kept: &RefCell<Vec<keep::Kept>>, laps: &mut Steps) {
    let history = KeeperHistory {
        root: root.to_path_buf(),
    };
    let started = RefCell::new(BTreeSet::new());
    let snapshot = KeeperSnapshot {
        root: root.to_path_buf(),
        history: &history,
        started: &started,
        read: RefCell::new(Vec::new()),
        seamed: RefCell::new(BTreeSet::new()),
        offered: RefCell::default(),
        plans: RefCell::new(Vec::new()),
    };
    let read = keeper::Snapshot::read(&snapshot).is_ok();
    laps.done("snapshot");
    if read {
        let records = snapshot.read.borrow();
        let sleepers = KeeperSleepers {
            root: root.to_path_buf(),
        };
        let due = open_due_ids(queue).unwrap_or_default();
        let slept = sleep_idle_heads(root, &records, &due, &sleepers);
        laps.done("sleep-idle");
        let heads = running_heads(root, &records);
        // Without the ledger nobody can tell who stopped on purpose, so no head is rotated or told to go on; the
        // allocator raises its own failure.
        let on_purpose = super::allocator::pause::stopped_on_purpose(&main_of(root)).ok();
        if let Some(on_purpose) = &on_purpose {
            // A release does not restart a lead whose plan is parked: it was told to stop, or it waits on someone.
            let mut stopped = portfolio::parked_leads(&snapshot.plans.borrow());
            stopped.extend(slept.iter().cloned());
            stopped.extend(on_purpose.iter().cloned());
            rule_release_rotations(root, &heads, &stopped, &sleepers, queue);
        }
        laps.done("rotations");
        rule_login_refresh(root, &heads, queue);
        laps.done("login-refresh");
        nudge_idle_heads(root, &heads, queue);
        laps.done("mail-nudge");
        if let Some(on_purpose) = &on_purpose {
            raise_ended_leads(root, &snapshot.plans.borrow(), &slept, on_purpose, queue);
        }
        laps.done("ended-leads");
        rule_park_lifted(root, &snapshot.plans.borrow(), queue);
        laps.done("park-lifted");
    }
    rule_release_claims(root, &history, queue);
    laps.done("claims-release");
    tend_tickets(root, queue);
    laps.done("tickets");
    tend_question_defaults(root, queue);
    laps.done("question-defaults");
    tend_disk(root, queue, kept);
    laps.done("disk");
}

/// Gives back every claim this machine holds of work that is over; a discovery the keeper started inside its start
/// window is not judged yet, its process may not show.
fn rule_release_claims(root: &Path, history: &KeeperHistory, queue: &Queue) {
    let outcome = history.snapshot().and_then(|past| {
        let cases = super::item_discovery::item_cases(root);
        let workflows = past.starts.keys().map(|(_, step)| step.clone()).collect();
        let settings = wake_settings(root);
        let window = settings
            .active_interval_sec
            .saturating_mul(settings.overdue_factor)
            .max(0) as u64;
        let busy = discovering(
            &cases,
            &past.starts,
            &workflows,
            now_secs().max(0) as u64,
            window,
        );
        let plans: Vec<(Vec<String>, String)> = HostPortfolio {
            root: root.to_path_buf(),
        }
        .read()?
        .into_iter()
        .map(|plan| (plan.source, plan.status))
        .collect();
        super::head_claim::release_ended_claims(root, &plans, &busy)
    });
    match outcome {
        Ok(failed) => {
            for (address, why) in failed {
                raise_tending_failure(queue, "claim-release", &address, &why);
            }
        }
        Err(why) => raise_tending_failure(queue, "claim-release", "claims", &why),
    }
}

/// The `fgos.keeper.run` span: the outcome and where the run's time went.
fn emit_keep_span(root: &Path, payload_root: PayloadRoot, r: &keep::Report) {
    let record = span_record(
        "fgos.keeper.run",
        SubjectRef {
            kind: "session".to_owned(),
            id: writer(),
        },
        vec![
            ("fgos.keeper.outcome", r.outcome.as_str().to_owned()),
            ("fgos.keeper.steps", fgos_supervision::steps::line(&r.steps)),
        ],
        vec![("fgos.keeper.duration", r.duration_ms)],
    );
    // The write door counts its own failures; a lost span never changes the run's outcome.
    let _ = record_door(root, payload_root).write(record);
}

fn steps_json(steps: &[(&'static str, u64)]) -> Value {
    steps
        .iter()
        .map(|(name, ms)| json!({"step": name, "ms": ms}))
        .collect()
}

/// The log line that says how long the pass took and where.
fn steps_text(total_ms: u64, steps: &[(&'static str, u64)]) -> String {
    format!(
        "\nsteps ms: total={total_ms} {}",
        fgos_supervision::steps::line(steps)
    )
}

fn tick_json(r: &watcher::TickReport) -> Value {
    json!({
        "mode": r.mode.as_str(), "outcome": r.outcome.as_str(), "interval": r.interval,
        "raised": r.raised, "duplicate": r.duplicate,
        "errors": r.errors, "unmeasured": r.unmeasured, "problems": r.problems,
        "durationMs": r.duration_ms, "steps": steps_json(&r.steps),
    })
}

fn keep_json(r: &keep::Report) -> Value {
    json!({
        "outcome": r.outcome.as_str(), "woke": r.woke, "notified": r.notified,
        "reviewsStarted": r.reviews_started, "claimsTaken": r.claims_taken, "cleaned": r.cleaned,
        "errors": r.errors, "problems": r.problems,
        "durationMs": r.duration_ms, "steps": steps_json(&r.steps),
        "kept": r.kept.iter().map(|k| json!({"subject": k.subject, "code": k.code})).collect::<Vec<_>>(),
    })
}

// ---------------------------------------------------------------------------------------------
// Lanes and the land's helpers

fn is_machine_code(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

pub(super) fn worktree_removal_refusal_code(refusal: &CategorisedRefusal) -> String {
    if refusal.category != "unexpected" {
        refusal.category.to_string()
    } else if is_machine_code(&refusal.message) {
        refusal.message.clone()
    } else if let Some(code) = refusal
        .message
        .split_once(": ")
        .map(|(code, _)| code)
        .filter(|code| is_machine_code(code))
    {
        code.to_owned()
    } else {
        refusal.category.to_string()
    }
}

fn run_widen(root: &Path, command: &WidenCommand) -> Result<Value, CategorisedRefusal> {
    let main = fgos_git::main_checkout_root(root)
        .map_err(|e| refused("land-root-unreadable", e.cause))?
        .ok_or_else(|| refused("land-root-not-a-repository", root.display()))?;
    let path = format!("plans/{}/plan.md", command.dir);

    let publisher = super::session_write_publish::publisher();
    let actor = writer();
    // The merge slot is the first lock a catch-up takes, so a widen held by another land can wait to the
    // ceiling with nothing else held; the route-owned ticket does not retry it.
    super::session_write_publish::catch_up_main_within(
        &main,
        &actor,
        fgos_holder_lock::BUSY_CEILING_MS,
    )
    .map_err(|e| match e {
        fgos_run_supervisor::route::CatchUpRefusal::BranchAhead(_) => {
            refused("write-branch-ahead", "branch is ahead")
        }
        fgos_run_supervisor::route::CatchUpRefusal::Busy { code, detail } => refused(&code, detail),
        fgos_run_supervisor::route::CatchUpRefusal::Refused(why) => refused(&why.code, why.detail),
    })?;
    if !(publisher.path_clean)(&main, &path).map_err(|e| refused(&e.code, e.detail))? {
        return Err(refused(
            "admission-path-dirty",
            format!("{path} is dirty in main checkout"),
        ));
    }
    for part in [
        main.join("plans"),
        main.join("plans").join(&command.dir),
        main.join(&path),
    ] {
        match std::fs::symlink_metadata(part) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(refused(
                        "admission-path-symlink",
                        format!("{path} involves a symlink"),
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(refused("admission-path-unreadable", e)),
        }
    }
    let file = main.join(&path);
    let original = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(refused(
                "plan-not-found",
                format!("{}: plan.md not found in main checkout", command.dir),
            ));
        }
        Err(e) => return Err(refused("admission-path-unreadable", e)),
    };

    let warnings = record_waiting_widens(&main);
    // The widen is written on the plan version it was judged on: one that moved meanwhile is judged again, so two
    // widens at once cannot together make what the judge refuses.
    let mut again = 0;
    let judged = loop {
        // Read before the record the judge reads: a write between the two leaves this version behind, never ahead.
        let version = super::backlog_host::view(&main, "widen-judge")
            .map_err(|r| refused("portfolio-unreadable", r.code))?
            .version(&format!("plan:{}", command.dir))
            .to_owned();
        let judged = judge_widen(&main, command, &original)?;
        if judged.widened.added.is_empty() {
            break judged;
        }
        // No plan commit: the widened paths are a fact of the record, where every footprint reader on every
        // machine finds them.
        let widen = Widen {
            op: WidenOp::Add,
            phase: command.phase.clone(),
            paths: judged.widened.added.clone(),
            reason: format!("{WIDEN_REASON}{}", command.criterion),
        };
        if record_widen(&main, &command.dir, widen, Some(version))? {
            break judged;
        }
        again += 1;
        if again == WIDEN_JUDGEMENTS {
            return Err(refused(
                fgos_work_item::model::refusal::code::STALE_BASE_VERSION,
                format!("{}: the plan moved under every judgement", command.dir),
            ));
        }
    };
    let JudgedWiden {
        widened,
        overlaps,
        checked,
    } = judged;

    let mut answer = json!({
        "plan": command.dir,
        "phase": command.phase,
        "criterion": command.criterion,
        "added": widened.added,
        "unchanged": widened.unchanged,
        "overlaps": overlaps,
        "pending": !widened.added.is_empty(),
        "commit": Value::Null,
        "warnings": warnings,
    });
    // A fast plan widened under a release that ships no coding pack was not checked, and the answer says so.
    if checked == Some(super::backlog_host::PlanCheck::NotShipped) {
        answer["planCheck"] = Value::from("not-shipped");
    }
    Ok(answer)
}

/// How often one widen is judged while other writes keep moving its plan.
const WIDEN_JUDGEMENTS: u32 = 8;

/// A widen that passed its judge, and what the answer says about it.
struct JudgedWiden {
    widened: portfolio::Widened,
    overlaps: Vec<Value>,
    checked: Option<super::backlog_host::PlanCheck>,
}

/// Judges `command` against the record as it stands now and `original`, the plan file of the main checkout.
fn judge_widen(
    main: &Path,
    command: &WidenCommand,
    original: &str,
) -> Result<JudgedWiden, CategorisedRefusal> {
    // A widen is a fact of the record and `plan.md` never carries it, so the text a widen is judged against is the
    // plan with the standing widens written in: a path they cover is `unchanged`.
    let record = portfolio::ArtifactRecord::artifacts(&DoorRecord::reader(main))
        .map_err(|e| refused("portfolio-unreadable", e))?;
    let address = format!("plan:{}", command.dir);
    let facts = record.get(&address);
    let with_waiting = portfolio::text_with_widens(
        original,
        facts.map(|f| f.widens.as_slice()).unwrap_or_default(),
        facts.and_then(|f| f.status.as_deref()),
    )
    .map_err(|why| refused(why.code(), why))?;
    let widened = portfolio::widened_text_on_record(
        &with_waiting,
        &command.phase,
        &command.paths,
        command.criterion,
        facts.and_then(|f| f.status.as_deref()),
        record
            .get(&format!("{address}#phase-{}", command.phase))
            .and_then(|f| f.status.as_deref()),
    )
    .map_err(|why| refused(why.code(), why))?;

    let host = HostPortfolio {
        root: main.to_path_buf(),
    };
    let (mut all_plans, _, unreadable) =
        wake::Portfolio::read_all(&host).map_err(|e| refused("portfolio-unreadable", e))?;

    let candidate_text = widened.text.as_deref().unwrap_or(&with_waiting);
    let candidate_plan = portfolio::read_plan_on_record(&command.dir, candidate_text, &record)
        .map_err(|why| refused(why.code(), why))?;
    // The plan as it stands with the waiting widens: a new break is told from one the plan already had.
    let standing_plan = portfolio::read_plan_on_record(&command.dir, &with_waiting, &record)
        .map_err(|why| refused(why.code(), why))?;
    let checked = widen_refusal(main, &standing_plan, &candidate_plan, candidate_text)
        .map_err(|why| refused(why.code(), why))?;
    // The widened candidate replaces its own entry, and the verdict is focused on it; its collision advice
    // against every other active plan is the overlap list.
    all_plans.retain(|p| p.dir != candidate_plan.dir);
    all_plans.push(candidate_plan.clone());
    let verdict = portfolio::Verdict::Ok(
        fgos_supervision::portfolio_verdict::portfolio_verdict(
            &all_plans,
            &unreadable,
            Some(&candidate_plan.dir),
        )
        .map_err(|e| refused(e.code, e.detail))?,
    );
    let overlaps = portfolio::plan_overlaps(&verdict, &candidate_plan, &all_plans, &|_| true);
    let overlaps = overlaps
        .into_iter()
        .map(|(p, paths)| json!({ "plan": p, "paths": paths }))
        .collect::<Vec<_>>();
    Ok(JudgedWiden {
        widened,
        overlaps,
        checked,
    })
}

/// The reason a widen is recorded with: the criterion that asked for it follows.
const WIDEN_REASON: &str = "criterion ";

/// Records `widen` on the plan `dir` through the work-item door, as the calling head. With `base`, a plan that
/// moved past that version is not written and answers `false`.
fn record_widen(
    main: &Path,
    dir: &str,
    widen: Widen,
    base: Option<String>,
) -> Result<bool, CategorisedRefusal> {
    let caller = super::portfolio::resolve_caller().map_err(|e| refused(&e.code, e.detail))?;
    let judged = base.is_some();
    match super::backlog_host::record_widen(
        main,
        crate::active_payload_root,
        &caller,
        &format!("plan:{dir}"),
        widen,
        base,
    ) {
        Ok(_) => Ok(true),
        Err(e) if judged && e.code == fgos_work_item::model::refusal::code::STALE_BASE_VERSION => {
            Ok(false)
        }
        Err(e) => Err(refused(&e.code, e.detail)),
    }
}

/// Records each widen an earlier release left as a file, then removes the file. One that cannot be recorded keeps
/// its file and is named: its paths are in no footprint until it is.
fn record_waiting_widens(main: &Path) -> Vec<String> {
    let (waiting, mut warnings) = match pending::waiting_widens(main) {
        Ok(read) => read,
        Err(why) => return vec![why],
    };
    for entry in waiting {
        let widen = Widen {
            op: WidenOp::Add,
            phase: entry.widen.phase.clone(),
            paths: entry.widen.paths.clone(),
            reason: format!("{WIDEN_REASON}{}", entry.widen.criterion),
        };
        let taken = record_widen(main, &entry.plan, widen, None)
            .map_err(|r| format!("{}: {}", r.category, r.message))
            .and_then(|_| pending::remove_waiting(&entry));
        if let Err(why) = taken {
            warnings.push(format!(
                "pending-widen-not-recorded: {}: {why}",
                entry.file.display()
            ));
        }
    }
    warnings
}

/// The one judge of a widen against its plan's own rules, asked at the widen: a fast-lane plan must stay small
/// (`fast-lane-not-small`, the rule of the pack whose plan model covers the file, asked over `after_text`, the
/// widened `plan.md`), and no unfinished phase may gain a blocking finding of the resource referee that `before`
/// did not have (`widen-breaks-plan`). A pack that cannot answer refuses the widen, and a release whose packs
/// declare no covering model checks nothing. `Ok` is the pack's verdict on a fast plan (`NotShipped` when nothing
/// checked it), `None` for any other plan.
fn widen_refusal(
    main: &Path,
    before: &Plan,
    after: &Plan,
    after_text: &str,
) -> Result<Option<super::backlog_host::PlanCheck>, portfolio::WidenRefusal> {
    let mut checked = None;
    if after.is_fast() {
        let dir = main.join("plans").join(&after.dir);
        let args = [
            &*dir.to_string_lossy(),
            "--only",
            "fast-lane",
            "--input",
            "-",
        ];
        let file = format!("plans/{}/plan.md", after.dir);
        match super::backlog_host::plan_check(&file, &args, Some(after_text.as_bytes()), main) {
            Ok(super::backlog_host::PlanCheck::Failed(errors)) => {
                return Err(portfolio::WidenRefusal::FastLaneNotSmall(
                    errors.into_iter().next().unwrap_or_default(),
                ));
            }
            Ok(verdict) => checked = Some(verdict),
            Err(why) => return Err(portfolio::WidenRefusal::RereadFailed(why)),
        }
    }
    match fgos_supervision::portfolio_verdict::new_blocking_findings(before, after) {
        Ok(found) if found.is_empty() => Ok(checked),
        Ok(found) => Err(portfolio::WidenRefusal::BreaksPlan(found.join("; "))),
        Err(why) => Err(portfolio::WidenRefusal::BreaksPlan(format!(
            "{}: {}",
            why.code, why.detail
        ))),
    }
}

/// `supervisor widen --withdraw`: takes `command.paths` back out of the standing widens of the phase. It reads no
/// plan file and checks no plan status: a closed plan's leftover widen is withdrawn the same way.
fn run_withdraw(root: &Path, command: &WidenCommand) -> Result<Value, CategorisedRefusal> {
    let main = fgos_git::main_checkout_root(root)
        .map_err(|e| refused("land-root-unreadable", e.cause))?
        .ok_or_else(|| refused("land-root-not-a-repository", root.display()))?;
    let mut paths = Vec::new();
    for raw in &command.paths {
        let path = fgos_write_scope::canonicalize(raw)
            .map_err(|why| refused("footprint-entry-invalid", format!("{raw}: {why}")))?;
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    let warnings = record_waiting_widens(&main);
    let live =
        super::backlog_host::live_widens(&main, "widen-withdraw", &format!("plan:{}", command.dir))
            .map_err(|r| refused("portfolio-unreadable", r.code))?;
    let named = |path: &String, widen: &fgos_work_item::model::item::LiveWiden| {
        widen.phase == command.phase && widen.path == *path
    };
    if let Some(missing) = paths.iter().find(|p| !live.iter().any(|w| named(p, w))) {
        return Err(refused(
            "pending-widen-not-found",
            format!(
                "pending-widen-not-found: {missing} is not pending in phase {} of {}",
                command.phase, command.dir
            ),
        ));
    }
    record_widen(
        &main,
        &command.dir,
        Widen {
            op: WidenOp::Withdraw,
            phase: command.phase.clone(),
            paths: paths.clone(),
            reason: "withdrawn".to_owned(),
        },
        None,
    )?;
    let left = live.iter().any(|w| !paths.iter().any(|p| named(p, w)));
    Ok(json!({
        "plan": command.dir,
        "phase": command.phase,
        "withdrawn": paths,
        "pending": left,
        "warnings": warnings,
    }))
}

/// The statuses of a backlog row the fast lane takes: open, not started.
const FAST_LANE_OPEN: [&str; 2] = ["backlog", "todo"];

/// The after-land ports of the fast-lane door over the host: the work-item record, the Git door and the start port.
struct FastLaneDoor<'a> {
    main: PathBuf,
    root: &'a Path,
    plan: Plan,
    role: String,
    persona: String,
    lead_name: String,
    /// The landed commit origin must hold; `None` when a retry resumes a plan an earlier call landed.
    landed: Option<String>,
    /// Whether the record still needs `ready` written (a fresh land does, a resumed plan already has it).
    record_ready: bool,
    admission: &'a HostAdmission,
    /// The words of a hold this call passed, for its answer.
    passed_hold: RefCell<Option<String>>,
}

impl fgos_supervision::fast_lane::PostLand for FastLaneDoor<'_> {
    fn set_ready(&self) -> Result<(), String> {
        if !self.record_ready {
            return Ok(());
        }
        let record = DoorRecord::resolved(&self.main)?;
        portfolio::ArtifactRecord::set_status(&record, &format!("plan:{}", self.plan.dir), "ready")
    }

    fn origin_holds(&self) -> Result<bool, String> {
        // The catch-up fetches origin and refuses a local trunk that holds commits origin lacks.
        match super::land::run_catch_up(self.root) {
            Ok(()) => {}
            Err(refusal) if refusal.message.contains("land-target-ahead") => return Ok(false),
            Err(refusal) => return Err(refusal.message),
        }
        let Some(sha) = &self.landed else {
            return Ok(true);
        };
        let (driver, repo) = GitDriver::open_at(&self.main)
            .map_err(|_| "land-git-unavailable".to_owned())?
            .ok_or("land-root-not-a-repository")?;
        let tip = trunk_tip(&driver, &repo)?;
        let landed = Oid::parse(sha, repo.object_format()).map_err(|e| e.to_string())?;
        driver.ancestry(&repo, &landed, &tip).map_err(|e| e.cause)
    }

    // The call is a start by hand: a person or the secretary passes a hold and is told it.
    fn claim(&self) -> Result<(), String> {
        let caller = super::portfolio::resolve_caller().map_err(|e| e.code)?;
        let barred = |main: &Path, address: &str, role: &str| match super::allocator::holds::by_hand(
            main,
            address,
            role,
            &caller.persona,
            caller.is_agent,
        ) {
            Ok(words) => {
                self.passed_hold.replace(words);
                None
            }
            Err(why) => Some(why),
        };
        self.admission
            .take_plan(&self.plan, &self.role, barred)
            .map_err(|r| r.code)
    }

    fn start(&self) -> Result<(), String> {
        let started = RefCell::new(BTreeSet::new());
        wake::StartSession::start(
            &HostStart {
                root: self.main.clone(),
                started: &started,
            },
            &self.persona,
            &self.lead_name,
        )
    }

    fn undo_claim(&self) -> Result<(), String> {
        give_back_fast_lane_claim(&self.main, &self.plan.dir, &self.role)
    }

    fn pause(&self, ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

/// The persona the router names to run a ready plan of the fast lane.
fn fast_lane_persona(root: &Path) -> Option<String> {
    let (routes, catalog) = domain_routes(root, "coding").ok()?;
    let mut plan = seam_item("fast-lane", "plan", "ready", None);
    plan.work_type = "fast".to_owned();
    match fgos_workflow::records::records_of_item(&plan, &routes, &catalog) {
        fgos_workflow::records::Next::Record(record) if record["needs"]["kind"] == "role" => {
            record["needs"]["ref"].as_str().map(str::to_owned)
        }
        _ => None,
    }
}

/// Writes the plan `ready` again and gives its claim back, so a retry or the wake admits it.
fn give_back_fast_lane_claim(main: &Path, dir: &str, role: &str) -> Result<(), String> {
    let record = DoorRecord::resolved(main)?;
    let address = format!("plan:{dir}");
    portfolio::ArtifactRecord::set_status(&record, &address, "ready")?;
    let call = super::portfolio::DoorCall {
        sub: "claim".to_owned(),
        positional: vec![address],
        holder: Some(role.to_owned()),
        release: true,
        reason: Some(format!(
            "{}: fast-lane lead start failed",
            fgos_supervision::ledger::WORK_FAILED
        )),
        ..Default::default()
    };
    record.call(&call).map(|_| ()).map_err(DoorRecord::text)
}

/// Refuses `fast-lane-not-small` before any plan is written when the files the row names (and that exist) already
/// break the smallness rules of the plan check, the measure the lead's widen uses: more than `maxFiles`, or a guarded
/// path. A pack that cannot answer judges nothing here; the lead's widen stays the last judge.
fn check_row_size(
    main: &Path,
    row: &fgos_supervision::fast_lane::Row,
    rendered: &fgos_supervision::fast_lane::Rendered,
) -> Result<(), CategorisedRefusal> {
    use fgos_supervision::fast_lane;
    let paths: Vec<String> = fast_lane::row_paths(row)
        .into_iter()
        .filter(|p| main.join(p).is_file())
        .collect();
    if paths.is_empty() {
        return Ok(());
    }
    let text = fast_lane::probe_plan_md(rendered, &paths);
    let dir = main.join("plans").join(&rendered.dir);
    let args = [
        &*dir.to_string_lossy(),
        "--only",
        "fast-lane",
        "--input",
        "-",
    ];
    let file = format!("plans/{}/plan.md", rendered.dir);
    match super::backlog_host::plan_check(&file, &args, Some(text.as_bytes()), main) {
        Ok(super::backlog_host::PlanCheck::Failed(errors)) => Err(refused(
            "fast-lane-not-small",
            format!(
                "{}: the files its text names ({}) break the fast lane: {}; use the full plan path",
                row.id,
                paths.join(", "),
                errors.join("; ")
            ),
        )),
        _ => Ok(()),
    }
}

/// `supervisor fast-lane <row>`: under one machine-local lock from the first catch-up to the lead start, read the row
/// through the work-item door and its Why and Done when from the record ([`fast_lane_text`]), refuse a row the fast
/// lane does not take (`fast_lane::check`) or resume the `ready` plan an earlier call left (`fast_lane::resumable`), decide admission
/// for the one plan with the wake door's own decision (`wake::ready_plan_hold`), land the rendered `ready` plan
/// record in one paths land, then run `fast_lane::finish`: record `ready`, origin check, claim, lead start.
fn run_fast_lane(root: &Path, row_id: &str) -> Result<Value, CategorisedRefusal> {
    use fgos_supervision::fast_lane;
    let main = fgos_git::main_checkout_root(root)
        .map_err(|e| refused("land-root-unreadable", e.cause))?
        .ok_or_else(|| refused("land-root-not-a-repository", root.display()))?;
    // One call at a time per machine from the check to the lead start: a second call waits, then finds the plan.
    let _lock = take_fast_lane_lock(&main)?;
    // The portfolio and the admission decision read the trunk tip: catch it up first, as the widen door does.
    super::land::run_catch_up(root)?;
    let item = super::backlog_host::row(&main, "backlog-reader", row_id)
        .map_err(|r| refused(&r.code, super::backlog_door::refusal_text(&r)))?
        .ok_or_else(|| refused("row-not-found", format!("{row_id}: no such backlog row")))?;
    let text_of = |key: &str| item[key].as_str().unwrap_or_default().to_owned();
    let (why, done_when) = fast_lane_text(&main, row_id, &text_of("title"))?;
    let status = text_of("status");
    let row = fast_lane::Row {
        id: row_id.to_owned(),
        title: text_of("title"),
        status: if FAST_LANE_OPEN.contains(&status.as_str()) {
            "open".to_owned()
        } else {
            status
        },
        area: item["area"].as_str().map(str::to_owned),
        why,
        done_when,
    };

    let host = HostPortfolio { root: main.clone() };
    let (mut plans, unreadable, _) =
        wake::Portfolio::read_all(&host).map_err(|e| refused("portfolio-unreadable", e))?;
    let project = wake::Project::project(&HostProject { root: main.clone() })
        .ok_or_else(|| refused("project-id-missing", "this project has no id"))?;
    let persona = fast_lane_persona(&main).ok_or_else(|| {
        refused(
            "fast-lane-route-missing",
            "the router names no head that runs a ready fast plan",
        )
    })?;
    let lead_alive = |plan: &Plan| {
        let role = format!(
            "head:{persona}-{}",
            portfolio::head_name(&project.handle, &plan.dir)
        );
        role_holder(&main, &role).ok().flatten().is_some()
    };
    let resumed = fast_lane::resumable(&row, &plans, &lead_alive).map(|plan| plan.dir.clone());
    if resumed.is_none() {
        fast_lane::check(&row, &plans).map_err(|why| refused(why.code(), why))?;
        fast_lane::check_live_proof(&row).map_err(|why| refused(why.code(), why))?;
        let model = PackAreaModel::read(&main);
        fast_lane::check_area(&row, model.as_ref().map(|m| m as &dyn fast_lane::AreaModel))
            .map_err(|why| refused(why.code(), why))?;
    }

    let now = now_secs();
    let name = fgos_convention::convention_name(&fgos_convention::NameInput {
        kind: "plan",
        artifact_type: None,
        slug: &format!("fast-{row_id}"),
        at: None,
        now_millis: now * 1000,
        local_offset_seconds: local_offset_seconds(now),
    })
    .map_err(|e| refused("plan-name-invalid", e))?;
    let identity = HostIdentity { root: main.clone() };
    let admission = HostAdmission { root: main.clone() };
    let machine = wake::Admission::machine(&admission).map_err(|e| refused(&e, &e))?;
    let (driver, repo) = GitDriver::open_at(&main)
        .map_err(|_| refused("land-git-unavailable", main.display()))?
        .ok_or_else(|| refused("land-root-not-a-repository", main.display()))?;
    let base = trunk_tip(&driver, &repo).map_err(|e| refused("land-git-unavailable", e))?;
    let facts = fast_lane::Facts {
        dir: name.name.clone(),
        created: name.at.get(..10).unwrap_or_default().to_owned(),
        base: base.as_str().to_owned(),
        host: machine.clone(),
    };
    let rendered = fast_lane::render(&row, &facts);
    if resumed.is_none() {
        check_row_size(&main, &row, &rendered)?;
    }

    // The plan this call admits: the one an earlier call landed, or the rendered one over the portfolio with it.
    let index = match &resumed {
        Some(dir) => plans.iter().position(|p| &p.dir == dir),
        None => None,
    };
    let (index, candidate) = match index {
        Some(i) => {
            if plans[i].status == "running" {
                // An earlier call died between the claim and the lead start: give the claim back, then admit as ready.
                let lead = portfolio::head_name(&project.handle, &plans[i].dir);
                give_back_fast_lane_claim(&main, &plans[i].dir, &format!("head:{persona}-{lead}"))
                    .map_err(|e| refused("fast-lane-claim-not-released", e))?;
                plans[i].status = "ready".to_owned();
            }
            (i, plans[i].clone())
        }
        None => {
            let candidate = portfolio::read_plan(&rendered.dir, &rendered.plan_md)
                .map_err(|why| refused(why.code(), why))?;
            plans.push(candidate.clone());
            (plans.len() - 1, candidate)
        }
    };
    // The same decision, in the same order, the wake door makes for a ready plan.
    let done: Vec<String> = plans
        .iter()
        .filter(|p| p.status == "done")
        .map(|p| p.dir.clone())
        .collect();
    let verdict = portfolio::admission_verdict(&plans, &unreadable);
    let capacity = wake::Admission::capacity(&admission).map_err(|e| refused(&e, &e))?;
    let roles = wake::Identity::lead_roles(&identity, &project.id).map_err(|e| refused(&e, &e))?;
    let hold = wake::ready_plan_hold(
        &identity,
        &admission,
        &project,
        &plans,
        index,
        &done,
        &verdict,
        &wake::AdmissionFacts {
            capacity,
            machine: &machine,
            roles: &roles,
            admitted: &BTreeSet::new(),
        },
    )
    .map(|(reason, _)| reason);
    let plan_dir = candidate.dir.clone();
    let lead_name = portfolio::head_name(&project.handle, &plan_dir);
    let role = format!("head:{persona}-{lead_name}");

    let mut answer = json!({ "plan": plan_dir, "row": row_id, "admitted": false });
    let landed = match &resumed {
        Some(_) => {
            answer["resumed"] = json!(true);
            None
        }
        None => {
            // One paths land carries the record; a refused land leaves no file of it behind.
            let paths = rendered.paths();
            let dir_path = main.join("plans").join(&rendered.dir);
            std::fs::create_dir_all(&dir_path).map_err(|e| refused("plan-write-failed", e))?;
            for (path, text) in paths.iter().zip([&rendered.plan_md, &rendered.phase_md]) {
                std::fs::write(main.join(path), text)
                    .map_err(|e| refused("plan-write-failed", e))?;
            }
            let command = LandCommand {
                paths: Some(paths.to_vec()),
                message: format!("plan(fast-lane): {row_id} as {}", rendered.dir),
                ..LandCommand::default()
            };
            let landed = match super::land::run_land(
                root,
                &command,
                fgos_holder_lock::BUSY_CEILING_MS,
                super::land::Consent::Merge,
                &mut super::land::Reached::default(),
            ) {
                Ok(landed) => landed,
                Err(refusal) => {
                    for path in &paths {
                        let _ = std::fs::remove_file(main.join(path));
                    }
                    let _ = std::fs::remove_dir(&dir_path);
                    return Err(refusal);
                }
            };
            answer["commit"] = landed["mainSha"].clone();
            landed["mainSha"].as_str().map(str::to_owned)
        }
    };

    let door = FastLaneDoor {
        main: main.clone(),
        root,
        plan: candidate,
        role: role.clone(),
        persona,
        lead_name,
        landed,
        record_ready: resumed.is_none(),
        admission: &admission,
        passed_hold: RefCell::new(None),
    };
    let waits = fast_lane::Waits {
        origin_ms: FAST_LANE_ORIGIN_WAIT_MS,
        busy_ms: fgos_holder_lock::BUSY_CEILING_MS,
        step_ms: FAST_LANE_STEP_MS,
    };
    match fast_lane::finish(&door, hold, &waits) {
        fast_lane::Finish::Admitted => {
            answer["admitted"] = json!(true);
            answer["lead"] = json!(role);
            if let Some(words) = door.passed_hold.take() {
                answer["hold"] = json!(words);
            }
        }
        fast_lane::Finish::Held(hold) => answer["hold"] = json!(hold),
    }
    Ok(answer)
}

/// How long the fast-lane door waits for origin to show the commit it landed, and between two attempts.
const FAST_LANE_ORIGIN_WAIT_MS: u64 = 30_000;
const FAST_LANE_STEP_MS: u64 = 1_000;

/// The component authority model, asked of the coding pack (`fgos coding authority model|locate`, the one door the
/// plan check's authority-map rule also reads); the fast lane judges a row's `area` against it before it writes a plan.
struct PackAreaModel {
    main: PathBuf,
    ids: std::collections::BTreeSet<String>,
}

impl PackAreaModel {
    /// The model's row ids (components, contracts, door slugs); `None` when the release ships no coding pack or the
    /// pack gives no model (the plan check stays the judge then).
    fn read(main: &Path) -> Option<Self> {
        let answer =
            crate::pack_exec::capture("coding", &["authority", "model"], None, main).ok()??;
        let ids = model_row_ids(&answer.stdout).filter(|ids| !ids.is_empty())?;
        Some(Self {
            main: main.to_path_buf(),
            ids,
        })
    }
}

impl fgos_supervision::fast_lane::AreaModel for PackAreaModel {
    fn knows(&self, area: &str) -> bool {
        self.ids.contains(area)
    }

    fn nearest(&self, area: &str) -> Vec<String> {
        crate::pack_exec::capture(
            "coding",
            &["authority", "locate", area, "--limit", "3"],
            None,
            &self.main,
        )
        .ok()
        .flatten()
        .map(|answer| nearest_row_ids(&answer.stdout))
        .unwrap_or_default()
    }
}

/// The `data` of a pack's `fgos.v1` answer.
fn pack_data(stdout: &[u8]) -> Option<Value> {
    let doc: Value = serde_json::from_slice(stdout).ok()?;
    Some(if doc["contract"] == "fgos.v1" {
        doc["data"].clone()
    } else {
        doc
    })
}

/// The ids of `authority model`'s components and contracts and the slugs of its doors.
fn model_row_ids(stdout: &[u8]) -> Option<std::collections::BTreeSet<String>> {
    let data = pack_data(stdout)?;
    let of = |list: &str, key: &str| -> Vec<String> {
        data[list]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| row[key].as_str().map(str::to_owned))
            .collect()
    };
    Some(
        of("components", "id")
            .into_iter()
            .chain(of("contracts", "id"))
            .chain(of("doors", "slug"))
            .collect(),
    )
}

/// The ids of the components `authority locate` matched, best first.
fn nearest_row_ids(stdout: &[u8]) -> Vec<String> {
    pack_data(stdout)
        .map(|data| {
            data["matches"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| row["kind"] == "component")
                .filter_map(|row| row["id"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// The fast-lane door's machine-local lock (`.fgos/locks/fast-lane.lock`, the watcher tick lock's directory); a
/// second call waits for it up to the holder-lock busy ceiling.
fn take_fast_lane_lock(main: &Path) -> Result<fgos_holder_lock::Handle, CategorisedRefusal> {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
    let dir = main.join(".fgos").join("locks");
    std::fs::create_dir_all(&dir).map_err(|e| refused("fast-lane-lock-unavailable", e))?;
    match acquire(
        &Resource::new("fast-lane", dir.join("fast-lane.lock")),
        Mode::Ex,
        Wait::Ms(fgos_holder_lock::BUSY_CEILING_MS),
        0,
    ) {
        Acquire::Acquired(handle) => Ok(handle),
        Acquire::Held { .. } | Acquire::Timeout { .. } => Err(refused(
            "fast-lane-lock-busy",
            "another fast-lane call holds the lock",
        )),
        Acquire::Unavailable { reason, detail } => Err(refused(
            "fast-lane-lock-unavailable",
            format!("{}: {detail}", reason.as_str()),
        )),
    }
}

/// The Why and Done when the fast lane judges and renders: the row's own sections, read as every decision reads a row's
/// text ([`backlog_host::row_body`](super::backlog_host::row_body)). The stock text stands in only for a section the
/// row does not have; a text that cannot be read refuses with the reader's code.
fn fast_lane_text(
    main: &Path,
    row_id: &str,
    title: &str,
) -> Result<(String, String), CategorisedRefusal> {
    let body = super::backlog_host::row_body(main, "fast-lane", row_id)
        .map_err(|why| refused(&why.code, super::backlog_door::refusal_text(&why)))?;
    let section = |heading: &str| {
        body.as_deref()
            .and_then(|body| fgos_supervision::fast_lane::row_section(body, heading))
    };
    Ok((
        section("Why").unwrap_or_else(|| title.to_owned()),
        section("Done when").unwrap_or_else(|| {
            format!("The behaviour row `{row_id}` names holds and is covered by its owning test.")
        }),
    ))
}

/// `supervisor footprint`: a plan's effective footprint, the one a lead's land and run are held to. The plan comes
/// from the trunk tip with the widens of the record laid over it by the portfolio reader, so this answer is never
/// computed twice.
fn run_footprint(root: &Path, dir: &str) -> Result<Value, CategorisedRefusal> {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let mut warnings = record_waiting_widens(&main);
    let plans = HostPortfolio {
        root: root.to_path_buf(),
    }
    .read()
    .map_err(|e| refused("portfolio-unreadable", e))?;
    let plan = plans.iter().find(|p| p.dir == dir).ok_or_else(|| {
        refused(
            "plan-not-found",
            format!("{dir}: no readable plan at the trunk tip"),
        )
    })?;
    let live = super::backlog_host::live_widens(&main, "footprint-reader", &format!("plan:{dir}"))
        .map_err(|r| refused("portfolio-unreadable", r.code))?;
    // The standing widens, one entry per phase and criterion.
    let mut pending: Vec<(String, u32, Vec<String>)> = Vec::new();
    for widen in live {
        let criterion = widen
            .reason
            .strip_prefix(WIDEN_REASON)
            .and_then(|n| n.parse().ok())
            .unwrap_or(0);
        match pending
            .iter_mut()
            .find(|(phase, of, _)| *phase == widen.phase && *of == criterion)
        {
            Some((_, _, paths)) => paths.push(widen.path),
            None => pending.push((widen.phase, criterion, vec![widen.path])),
        }
    }
    // The frame approved for the plan, which the head relay holds its lead's `workflow start` to: the fast lane's by
    // admission, any other plan's by the owner's approval question. A store that cannot be read approves nothing.
    let frame = if plan.is_fast() {
        let frame = fgos_supervision::portfolio::vocabulary().fast_lane_frame;
        Some(json!({
            "dispatches": frame.dispatches,
            "mutatingDispatches": frame.mutating_dispatches,
        }))
    } else {
        match super::backlog_host::approved_frame(&main, dir, "footprint-reader") {
            Ok(approved) => approved.map(|(question, frame)| {
                json!({
                    "dispatches": frame.dispatches,
                    "mutatingDispatches": frame.mutating_dispatches,
                    "rigorFloors": frame.rigor_floors,
                    "question": question,
                })
            }),
            Err(why) => {
                warnings.push(format!("approved frame unreadable: {why}"));
                Some(json!({
                    "dispatches": 0, "mutatingDispatches": 0, "rigorFloors": [], "question": "unreadable",
                }))
            }
        }
    };
    let mut answer = json!({
        "plan": dir,
        "footprint": plan.footprint,
        "warnings": warnings,
        "pending": pending.iter().map(|(phase, criterion, paths)| json!({
            "phase": phase, "paths": paths, "criterion": criterion,
        })).collect::<Vec<_>>(),
    });
    if let Some(frame) = frame {
        answer["frameCeiling"] = frame;
    }
    Ok(answer)
}

fn run_slots(root: &Path) -> Value {
    let ceiling = config_value(root, "workerSlots.ceiling").and_then(|v| v.as_u64());
    let lock_root = fgos_holder_lock::state_root::lock_root();
    let view = fgos_run_supervisor::lanes::snapshot(&lock_root, ceiling.unwrap_or(0));
    let seats: Vec<Value> = view
        .seats
        .iter()
        .map(|s| json!({"k": s.k, "held": s.held}))
        .collect();
    json!({
        "lanes": {
            "ceiling": ceiling, "live": view.live,
            "free": ceiling.map(|_| view.free), "seats": seats,
        },
        "heads": {"stranded": stranded_heads_of(root, &running_heads(root, &[]))},
        "pool": pool_json(root, &lock_root),
    })
}

/// The machine's agent seats and level: what `fgos slots` shows beside the worker lanes. A fact that cannot be read
/// is `null`, never 0.
fn pool_json(root: &Path, lock_root: &Path) -> Value {
    let state = fgos_holder_lock::state_root().0;
    let now = now_secs().max(0) as u64;
    let level = machine_capacity::read_level(&state, now);
    let mode = match &level {
        Some((_, machine_capacity::Mode::Measured)) => "measured",
        _ => "fixed",
    };
    let thresholds = thresholds_in_use(root, &state)
        .ok()
        .map(|t| json!({"low": t.low, "high": t.high}));
    let view = lanes::view(lock_root, &state);
    let held = view.as_ref().map(|view| {
        let heads = view.holders.iter().filter(|h| h.head).count();
        json!({"workers": view.holders.len() - heads, "heads": heads})
    });
    let by_project = view.as_ref().map(|view| {
        let projects: BTreeSet<&str> = view
            .holders
            .iter()
            .filter_map(|h| h.project.as_deref())
            .collect();
        projects
            .into_iter()
            .map(|project| {
                let counts = json!({
                    "workers": view.held_by(project, false),
                    "heads": view.held_by(project, true),
                });
                (project.to_owned(), counts)
            })
            .collect::<serde_json::Map<_, _>>()
    });
    let waiting = view.as_ref().map(|view| {
        let now_ms = now.saturating_mul(1000);
        view.waiters
            .iter()
            .filter(|w| w.fresh_until > now_ms)
            .map(|w| w.project.as_str())
            .collect::<BTreeSet<_>>()
    });
    let record = level.map(|(record, _)| record);
    json!({
        "mode": mode,
        "level": record.map(|r| r.level),
        "changedAt": record.map(|r| r.changed_at),
        "measuredAt": record.map(|r| r.measured_at),
        "thresholds": thresholds,
        "held": held,
        "byProject": by_project,
        "waiting": waiting,
    })
}

/// The disk-pressure thresholds in force: learned from the machine's standard runs, else the configured ones.
fn thresholds_in_use(root: &Path, state: &Path) -> Result<Thresholds, CategorisedRefusal> {
    let config = |why: String| refused("measure-config-invalid", why);
    let configured = Thresholds {
        low: config_count(root, "workerSlots.diskPressureLow").map_err(config)? as f64,
        high: config_count(root, "workerSlots.diskPressureHigh").map_err(config)? as f64,
    };
    let runs: Vec<StandardRun> = machine_capacity::read_runs(state)
        .map_err(|why| refused("measure-capacity-unusable", why))?
        .into_iter()
        .filter_map(|run| {
            Some(StandardRun {
                seconds: run.seconds,
                cpu_seconds: run.cpu_seconds?,
                disk_pressure: run.pressure.disk,
                standard: run.standard,
            })
        })
        .collect();
    Ok(machine_level::learn_thresholds(&runs, configured))
}

/// The live heads started on a release other than the active one, each `{head, release, active}` from the
/// `hostBin` of its envelope: they call the retired route name and must be restarted (run-supervisor spec, section 7).
fn stranded_heads_of(root: &Path, heads: &BTreeSet<String>) -> Vec<Value> {
    heads
        .iter()
        .filter_map(|role| {
            let run_dir = PathBuf::from(head_placement(root, role)?["runDir"].as_str()?);
            let envelope = read_json(&run_dir.join("envelope.json"))?;
            let (release, active) = fgos_run_supervisor::envelope::stranded_on(&envelope, root)?;
            Some(json!({"head": role, "release": release, "active": active}))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Coordination: raising, tuning, and reaching a session on site

/// One coordination act in Observe, under the registered `fgos.coordination.act` kind. The write door counts its own
/// failures; a lost record never changes what the act did.
fn record_coordination(
    root: &Path,
    payload_root: PayloadRoot,
    act: &str,
    subject: SubjectRef,
    outcome: &str,
) {
    let record = span_record(
        "fgos.coordination.act",
        subject,
        vec![
            ("fgos.coordination.act", act.to_owned()),
            ("fgos.coordination.outcome", outcome.to_owned()),
        ],
        Vec::new(),
    );
    let _ = record_door(root, payload_root).write(record);
}

/// The act a raised event kind records.
fn act_of_kind(kind: &str) -> &'static str {
    match kind {
        "coordination-chore" => "chore",
        "coordination-help" => "ask",
        _ => "handoff",
    }
}

/// One `claim-lost` event for the new holder of `plan` (`plan:<dir>`): the branch of this machine that was refused
/// its land and what the claim is now. A side channel: a lost raise changes nothing of the land's refusal.
pub(crate) fn raise_claim_lost(root: &Path, plan: &str, branch: &str, detail: &str) {
    let command = RaiseCommand {
        kind: "claim-lost".to_owned(),
        subject: plan.to_owned(),
        reason: format!("branch {branch}: {detail}"),
        next: format!("fgos backlog show {plan}"),
    };
    let _ = raise_event(root, crate::active_payload_root, &command);
}

fn raise_event(
    root: &Path,
    payload_root: PayloadRoot,
    command: &RaiseCommand,
) -> Result<(String, Raised), CategorisedRefusal> {
    let event = RaisedEvent::coordination(
        &command.kind,
        &command.subject,
        &command.reason,
        &command.next,
    )
    .map_err(queue_refusal)?;
    let id = event.id.clone();
    // The door raises one event, so the batch of one answers exactly once.
    let Some(raised) = open_queue(root)?
        .raise(vec![event])
        .map_err(queue_refusal)?
        .pop()
    else {
        return Err(CategorisedRefusal::unexpected(
            "queue-raise-answered-nothing",
        ));
    };
    let outcome = match raised {
        Raised::New => "raised",
        Raised::Duplicate => "duplicate",
    };
    record_coordination(
        root,
        payload_root,
        act_of_kind(&command.kind),
        SubjectRef {
            kind: "event".to_owned(),
            id: id.clone(),
        },
        outcome,
    );
    Ok((id, raised))
}

/// Writes each requested watcher setting through the config door, which holds the schema bounds, and returns the
/// `key=value` lines it set. A setting the door refuses stops the call and names what was already set.
fn tune_watcher(
    root: &Path,
    payload_root: PayloadRoot,
    command: &TuneCommand,
) -> Result<Vec<String>, CategorisedRefusal> {
    let mut changes: Vec<(String, String)> = command
        .action
        .iter()
        .map(|(definition, action)| (format!("actions.{definition}"), (*action).to_owned()))
        .collect();
    changes.extend(
        command
            .settings
            .iter()
            .map(|(k, v)| (k.clone(), v.to_string())),
    );
    let mut applied: Vec<String> = Vec::new();
    for (key, value) in changes {
        let request = fgos_config::provider::ConfigRequest {
            root: root.to_path_buf(),
            verb: fgos_config::provider::Verb::Set {
                path: format!("watcher.{key}"),
                value: value.clone(),
                reason: format!("watcher tune: {key}={value}"),
                global: false,
            },
        };
        if let Err(refusal) = fgos_config::provider::answer(&request) {
            let done = if applied.is_empty() {
                String::new()
            } else {
                format!(" (already set: {})", applied.join(", "))
            };
            return Err(validation(format!(
                "watcher.{key} was refused: {} [{}]{done}",
                refusal.detail, refusal.reason
            )));
        }
        applied.push(format!("{key}={value}"));
    }
    record_coordination(
        root,
        payload_root,
        "tune",
        SubjectRef {
            kind: "session".to_owned(),
            id: writer(),
        },
        &applied.join(" "),
    );
    Ok(applied)
}

/// The one live session Identity names by `target` (a role, handle, id or slot key); never a raw pane id.
fn session_of(target: &str) -> Result<fgos_identity::directory::Listed, CategorisedRefusal> {
    let (state, _) = fgos_holder_lock::state_root();
    fgos_identity::directory::resolve(
        &state,
        target,
        &fgos_process::facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .map_err(|r| {
        let code = if r.reason == "not-found" {
            "session-not-found"
        } else {
            r.reason
        };
        refused(code, format!("{target}: {}", r.detail))
    })
}

/// What the terminal driver takes to find the session's pane: its slot key when it has one, else its pane id, both
/// as Identity recorded them.
fn pane_of(session: &fgos_identity::directory::Listed) -> Result<String, CategorisedRefusal> {
    session.terminal_key().ok_or_else(|| {
        refused(
            "session-has-no-pane",
            format!("{} has no terminal pane in Identity", session.handle),
        )
    })
}

/// Whether Identity names this session's pane only by pane id, so no allocation record exists for it:
/// a pane a person opened.
fn hand_opened(session: &fgos_identity::directory::Listed) -> bool {
    session
        .ids
        .as_ref()
        .and_then(|ids| ids.terminal.as_ref())
        .is_some_and(|terminal| terminal.key.is_none())
}

/// `core` able to reach a hand-opened session's pane, on proof from the OS that the CLI process
/// (`pid`, `start_time`) runs there. Without both, the pane stays unknown to it.
pub(crate) fn proving_pane<'a>(
    core: fgos_terminal_control::core::Core<'a>,
    session: &fgos_identity::directory::Listed,
    pid: Option<u32>,
    start_time: Option<&str>,
) -> fgos_terminal_control::core::Core<'a> {
    match (session.terminal_key(), pid, start_time) {
        (Some(pane), Some(pid), Some(start)) if hand_opened(session) => {
            core.with_owned_pane(&pane, pid, start)
        }
        _ => core,
    }
}

fn terminal_refusal(refusal: fgos_terminal_control::port::Refusal) -> CategorisedRefusal {
    refused("terminal-refused", refusal)
}

/// The most screen text one `session read` answers; a reply frame holds 64 KiB.
const MAX_READ_BYTES: usize = 48 * 1024;

/// `text` cut to its last `max` bytes at a character boundary.
fn tail_of(text: String, max: usize) -> (String, bool) {
    if text.len() <= max {
        return (text, false);
    }
    let mut start = text.len() - max;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    (text[start..].to_owned(), true)
}

fn read_session(root: &Path, target: &str, lines: u32) -> Result<Value, CategorisedRefusal> {
    let session = session_of(target)?;
    let pane = pane_of(&session)?;
    let backend = fgos_run_supervisor::terminal_slot::Backend::from_env(root);
    let screen = backend
        .core()
        .read_recent(&pane, lines)
        .map_err(terminal_refusal)?;
    let (text, truncated) = tail_of(screen, MAX_READ_BYTES);
    // The head's activity comes from the wake's own classifier, so a caller outside the host (the rotation executor)
    // reads the same fact the wake does; a session that holds no head role has none to classify.
    let activity = session
        .roles
        .iter()
        .find_map(|role| head_target(role))
        .map_or(wake::Activity::Unknown, |(persona, name)| {
            head_activity(root, &format!("{persona}-{name}"), host_pane_activity)
        });
    Ok(json!({
        "session": session.handle,
        "lines": lines,
        "truncated": truncated,
        "text": text,
        "activity": activity_word(&activity),
    }))
}

/// The word `session read` answers for a head's activity.
fn activity_word(activity: &wake::Activity) -> &'static str {
    match activity {
        wake::Activity::Idle => "idle",
        wake::Activity::Busy => "busy",
        wake::Activity::LoggedOut => "logged-out",
        wake::Activity::Unknown => "unknown",
    }
}

/// Whether an open event names `session`: by its id (whole, or the agent CLI's own id after the machine part, which is
/// how a watcher event names it), handle, a role it holds or its slot key.
fn names_session(subject: &str, session: &fgos_identity::directory::Listed) -> bool {
    let subject = subject.strip_prefix("session:").unwrap_or(subject);
    let key = session
        .ids
        .as_ref()
        .and_then(|ids| ids.terminal.as_ref())
        .and_then(|t| t.key.as_deref());
    let cli_id = session
        .ids
        .as_ref()
        .and_then(|ids| ids.cli_session.as_ref())
        .map(|c| c.id.as_str());
    subject == session.id
        || session.id.rsplit('/').next() == Some(subject)
        || cli_id == Some(subject)
        || subject == session.handle
        || session.roles.iter().any(|r| r == subject)
        || subject
            .rsplit_once(':')
            .is_some_and(|(role, _step)| session.roles.iter().any(|r| r == role))
        || key == Some(subject)
}

fn type_into_session(
    root: &Path,
    payload_root: PayloadRoot,
    target: &str,
    text: &str,
    submit: bool,
) -> Result<Value, CategorisedRefusal> {
    use fgos_session_host::known_versions::FileVersionRecord;
    use fgos_session_host::pane_io::{PaneIo, TypedWake};
    let session = session_of(target)?;
    let open = open_queue(root)?.unhandled().map_err(queue_refusal)?;
    if !open.iter().any(|e| names_session(&e.subject, &session)) {
        return Err(refused(
            "target-not-stuck",
            format!(
                "no open supervision event names {}; typing is for a stuck session only",
                session.handle
            ),
        ));
    }
    let pane = pane_of(&session)?;
    let backend = fgos_run_supervisor::terminal_slot::Backend::from_env(root);
    let subject = SubjectRef {
        kind: "session".to_owned(),
        id: session.id.clone(),
    };
    // A pane a person opened takes text only on the OS's proof that the session's CLI runs in it.
    let cli_process = session
        .ids
        .as_ref()
        .and_then(|ids| ids.cli_session.as_ref());
    let core = proving_pane(
        backend.core(),
        &session,
        cli_process.and_then(|process| process.pid),
        cli_process.and_then(|process| process.start_time.as_deref()),
    );
    if !submit {
        if hand_opened(&session) {
            use fgos_terminal_control::port::SendOutcome;
            match core
                .send(&pane, Some(text), None, false)
                .map_err(terminal_refusal)?
            {
                SendOutcome::Sent => {}
                SendOutcome::ForegroundNotAgent { reason } => {
                    return Err(refused("foreground-not-agent", reason));
                }
            }
        } else {
            core.type_text(&pane, text).map_err(terminal_refusal)?;
        }
        record_coordination(root, payload_root, "type", subject, "held");
        return Ok(json!({"session": session.handle, "held": true}));
    }
    #[cfg_attr(not(unix), allow(unused_variables))]
    let cli = fgos_mailbox_core::Cli::new(&session.cli)
        .ok()
        .filter(|cli| !cli.as_str().is_empty());
    // The process to version is the one in the pane this verb types into, not the identity record's:
    // a confined head's record carries no CLI pid.
    #[cfg(unix)]
    let version = cli.as_ref().and_then(|cli| {
        let foreground = core
            .inspect_parts(
                &pane,
                fgos_terminal_control::core::Want {
                    foreground: true,
                    activity: false,
                    detail: false,
                },
            )
            .foreground?;
        let tuple = fgos_process::facts::identity_of(fgos_process::ProcId(foreground.pid))?;
        if tuple.start_time != foreground.start_time {
            return None;
        }
        let head = tuple.to_record().to_json().to_string();
        let versions = super::mailbox_verbs::version_sources(MAX_VERSION_READ_BYTES);
        fgos_mailbox::cli::version::recipient_version(cli, &head, &versions)
    });
    // The CLI version is read from process ancestry and the mailbox's version sources, which exist only on unix.
    #[cfg(not(unix))]
    let version: Option<String> = None;
    let known = FileVersionRecord::at(&fgos_holder_lock::state_root::state_root().0);
    let answer =
        PaneIo::new(&core, &pane).typed_wake(&session.cli, version.as_deref(), text, &known);
    record_coordination(root, payload_root, "type", subject, answer.cause());
    match answer {
        TypedWake::Submitted => Ok(json!({"session": session.handle, "submitted": true})),
        TypedWake::Refused {
            cause: "composer-not-empty",
            draft,
        } => Err(refused(
            "composer-not-empty",
            format!(
                "{} has a draft in its composer: {}",
                session.handle,
                draft.as_deref().unwrap_or("(unreadable)")
            ),
        )),
        other => Err(refused(
            other.cause(),
            match &other {
                TypedWake::ReadbackMismatch { version } => format!(
                    "{}: the line was typed but the composer of {} {} did not read back as that line alone, so Enter was not pressed; the text is left in the composer",
                    session.handle,
                    session.cli,
                    version.as_deref().unwrap_or("(version unreadable)")
                ),
                TypedWake::DeliveryUnknown => format!(
                    "{}: the line was typed but the pane did not confirm the CLI took it",
                    session.handle
                ),
                _ => format!("{}: nothing was typed", session.handle),
            },
        )),
    }
}

#[cfg(unix)]
/// The largest CLI session file the version read takes, the mailbox hook's default bound.
const MAX_VERSION_READ_BYTES: u64 = 1_048_576;

// ---------------------------------------------------------------------------------------------
// A confined caller's door

#[cfg(unix)]
/// The socket a confined head asks its own supervisor through.
pub const HEAD_SOCKET_ENV: &str = "FGOS_HEAD_REQUEST_SOCKET";

#[cfg(unix)]
/// Whether this process is a confined worker, by the marker the launch driver sets.
pub fn is_confined() -> bool {
    fgos_config::session::session_class(|key| std::env::var(key).ok())
        == fgos_config::snapshot::SessionClass::Confined
}

/// No process is a confined worker where the head request socket does not exist.
#[cfg(not(unix))]
pub fn is_confined() -> bool {
    false
}

#[cfg(unix)]
/// The most stdin a confined `metrics record` reads; the request frame carries a few records only.
const MAX_RECORD_INPUT_BYTES: u64 = 256 * 1024;

#[cfg(unix)]
/// The records a confined `metrics record` holds on stdin: one object or an array of them.
fn records_on_stdin() -> Result<Value, String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(MAX_RECORD_INPUT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("metrics record: cannot read stdin: {e}"))?;
    if bytes.is_empty() {
        return Err("metrics record: no records on stdin".to_owned());
    }
    if bytes.len() as u64 > MAX_RECORD_INPUT_BYTES {
        return Err(format!(
            "metrics record: input is over {MAX_RECORD_INPUT_BYTES} bytes"
        ));
    }
    match serde_json::from_slice::<Value>(&bytes)
        .map_err(|e| format!("metrics record: input is not JSON: {e}"))?
    {
        Value::Array(items) => Ok(Value::Array(items)),
        single => Ok(Value::Array(vec![single])),
    }
}

#[cfg(unix)]
#[cfg(unix)]
const CONFINED_WAIT_FRAME_SECS: f64 = 10.0;

#[cfg(unix)]
fn send_confined_with(
    call: crate::routing::ConfinedCall,
    mut request: impl FnMut(
        &str,
        &Value,
        &str,
    ) -> Result<Value, fgos_run_supervisor::head_client::ClientError>,
    mut now: impl FnMut() -> std::time::Instant,
    mut on_reply: impl FnMut(&Value),
) -> Result<(), fgos_run_supervisor::head_client::ClientError> {
    let ticket_id = (call.verb == "ticket")
        .then(|| call.args.get("id").and_then(Value::as_str))
        .flatten();
    let wait_secs = call
        .args
        .get("wait")
        .and_then(Value::as_f64)
        .filter(|w| w.is_finite() && *w > 0.0);
    let (Some(_), Some(wait_secs)) = (ticket_id, wait_secs) else {
        let reply = request(call.verb, &call.args, "c")?;
        on_reply(&reply);
        return Ok(());
    };
    let total = std::time::Duration::from_secs_f64(
        wait_secs.min(fgos_run_supervisor::head_ticket::RESULT_WAIT_MAX_S),
    );
    let start = now();
    let deadline = start + total;
    loop {
        let remaining = deadline.saturating_duration_since(now());
        let frame_wait = remaining.as_secs_f64().min(CONFINED_WAIT_FRAME_SECS);
        let mut frame_args = call.args.clone();
        if let Some(obj) = frame_args.as_object_mut() {
            obj.insert("wait".to_owned(), json!(frame_wait));
        }
        let reply = request(call.verb, &frame_args, "c")?;
        let is_running = reply.get("state").and_then(Value::as_str) == Some("running");
        let elapsed = now().saturating_duration_since(start);
        if !is_running || elapsed >= total {
            on_reply(&reply);
            return Ok(());
        }
    }
}

/// Sends a confined call through the request socket and prints the reply's data as the verb's JSON line, or the
/// socket's refusal code. Returns the process exit status. The reply is the supervisor's: this decides nothing.
#[cfg(unix)]
pub fn send_confined(call: Result<crate::routing::ConfinedCall, String>) -> i32 {
    let refuse = |code: &str, detail: &str| {
        eprintln!("fgos: {detail} [{code}]");
        println!("{}", json!({"ok": false, "code": code, "detail": detail}));
        if code == "bad-args" {
            fgos_host_runtime::exit_codes::validation()
        } else {
            fgos_host_runtime::exit_codes::unexpected()
        }
    };
    let call = match call {
        Ok(call) => call,
        Err(detail) => {
            let detail = detail
                .strip_prefix("bad-args: ")
                .unwrap_or(&detail)
                .to_owned();
            return refuse("bad-args", &detail);
        }
    };
    let mut call = call;
    if call.verb == "metrics record" {
        match records_on_stdin() {
            Ok(records) => call.args = json!({ "records": records }),
            Err(detail) => return refuse("bad-args", &detail),
        }
    }
    // `session write` and `save` publish a commit (fetch, gates, push), which waits on the merge slot and the network.
    let session = call.verb.starts_with("session ");
    let commits = matches!(call.verb, "session write" | "session save");
    let finishes = call.verb == "session finish";
    // A forwarded verb the supervisor gives longer than one verb timeout is waited for as much longer.
    let factor = match call.args["argv"].as_array() {
        Some(argv) if call.verb == fgos_run_supervisor::head_request::FGOS_VERB => {
            let words: Vec<&str> = argv.iter().filter_map(Value::as_str).collect();
            fgos_run_supervisor::head_request::verb_timeout_factor(&words)
        }
        _ => 1,
    };
    // A rotation that started nothing is the caller's refusal, by the reason the request answered.
    let rotates = call.verb == "session rotate";
    let rotated = format!(
        "head:{}-{}",
        call.args["persona"].as_str().unwrap_or_default(),
        call.args["name"].as_str().unwrap_or_default()
    );
    let json_out = std::env::args().any(|a| a == "--json");
    let reads_ticket = call.verb == "ticket";
    let mut ticket_exit = None;
    let mut failed: Option<(String, String)> = None;
    let sent = send_confined_with(
        call,
        |verb, args, prefix| {
            if verb == "session write" {
                confined_request_within(verb, args, prefix, SESSION_WRITE_TIMEOUT)
            } else {
                let timeout = fgos_run_supervisor::head_client::REPLY_TIMEOUT * factor;
                confined_request_within(verb, args, prefix, timeout)
            }
        },
        std::time::Instant::now,
        |data| {
            if reads_ticket {
                let (text, exit) = fgos_run_supervisor::head_ticket::answer_of(data);
                ticket_exit = Some(exit);
                if json_out {
                    println!("{data}");
                } else {
                    print!("{text}");
                }
                return;
            }
            // A verb that answered with a ticket: say how to wait for it, where the caller is reading.
            if let (Some(id), Some("running")) = (data["ticket"].as_str(), data["state"].as_str()) {
                eprintln!("fgos: wait with `fgos ticket wait {id}` (run it in the background, then end your turn)");
            }
            // A file written but not published stays written and uncommitted: the caller learns it by its code.
            if rotates && data["started"] == json!(false) {
                let code = data["reason"].as_str().unwrap_or("rotation-not-started");
                failed = Some((
                    code.to_owned(),
                    format!("rotation of {rotated} was not started"),
                ));
            } else if let Some(publish) = data.get("publish").filter(|p| commits && !p.is_null()) {
                let said = |k: &str| publish[k].as_str().unwrap_or_default().to_owned();
                failed = Some((
                    "write-not-published".to_owned(),
                    format!(
                        "written, not published: {} {}",
                        said("refusal"),
                        said("detail")
                    ),
                ));
            } else if let Some(line) = data["line"].as_str().filter(|_| finishes && !json_out) {
                println!("{line}");
            } else if commits && !json_out {
                println!("committed {}", data["commit"].as_str().unwrap_or_default());
                // A save also says what became of the branch: the merge it concluded and what the trunk came to.
                if let Some(commit) = data["merged"]["commit"].as_str() {
                    println!("merge committed {commit}");
                }
                if let Some(state) = data["refresh"]["state"]
                    .as_str()
                    .filter(|state| *state != "current")
                {
                    let paths: Vec<&str> = data["refresh"]["paths"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .collect();
                    let why = data["refresh"]["why"].as_str().unwrap_or_default();
                    println!("branch {state} {why} {}", paths.join(" "));
                }
            } else {
                println!("{data}");
            }
        },
    );
    let (code, detail) = match (sent, failed) {
        (Ok(()), None) => return ticket_exit.unwrap_or_else(fgos_host_runtime::exit_codes::ok),
        (Ok(()), Some(failed)) => failed,
        (Err(error), _) => (error.code.clone(), error.explanation()),
    };
    // A head's session verbs exit as the use cases do: an argument code is validation, any other refusal precondition.
    if session && code != "bad-args" {
        eprintln!("fgos: {code}: {detail}");
        println!("{}", json!({"ok": false, "code": code, "detail": detail}));
        let category = super::head_session::HeadRefusal::new(code.as_str(), "").category();
        return fgos_host_runtime::exit_codes::code_of(category);
    }
    refuse(&code, &detail)
}

/// How long a confined `session write` waits for its reply: the write is also published.
#[cfg(unix)]
const SESSION_WRITE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

/// The host's one confined arm: asks the head's own supervisor `verb` over the request socket (the variable
/// [`HEAD_SOCKET_ENV`] names), retrying a `busy` answer, and returns the reply's data or the socket's refusal. The
/// request id starts with `id_prefix`.
#[cfg(unix)]
pub fn confined_request(
    verb: &str,
    args: &Value,
    id_prefix: &str,
) -> Result<Value, fgos_run_supervisor::head_client::ClientError> {
    confined_request_within(
        verb,
        args,
        id_prefix,
        fgos_run_supervisor::head_client::REPLY_TIMEOUT,
    )
}

/// [`confined_request`] waiting at most `timeout` for the reply.
#[cfg(unix)]
pub fn confined_request_within(
    verb: &str,
    args: &Value,
    id_prefix: &str,
    timeout: std::time::Duration,
) -> Result<Value, fgos_run_supervisor::head_client::ClientError> {
    use fgos_run_supervisor::head_client::{request_head, ClientError};
    let Some(socket) = head_socket() else {
        return Err(ClientError {
            code: "request-socket-unavailable".to_owned(),
            detail: Some(format!(
                "{HEAD_SOCKET_ENV} is not set: this session has no request socket"
            )),
            message: None,
        });
    };
    let id = format!("{id_prefix}-{}-{}", std::process::id(), now_ms());
    retry_busy(BUSY_RETRIES, BUSY_PAUSE, || {
        request_head(&socket, verb, args, &id, timeout)
    })
}

/// How many times a write is retried when the head's supervisor answers `busy`, and how long it waits between tries.
#[cfg(unix)]
pub const BUSY_RETRIES: u32 = 3;
#[cfg(unix)]
pub const BUSY_PAUSE: std::time::Duration = std::time::Duration::from_secs(1);

/// Runs `call` until it is not `busy`, at most `retries` more times, waiting `pause` between tries.
#[cfg(unix)]
pub fn retry_busy<T>(
    retries: u32,
    pause: std::time::Duration,
    mut call: impl FnMut() -> Result<T, fgos_run_supervisor::head_client::ClientError>,
) -> Result<T, fgos_run_supervisor::head_client::ClientError> {
    let mut tried = 0;
    loop {
        match call() {
            Err(error) if error.code == "busy" && tried < retries => {
                tried += 1;
                std::thread::sleep(pause);
            }
            other => return other,
        }
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

/// The request socket of this confined head, when it has one.
#[cfg(unix)]
pub fn head_socket() -> Option<std::path::PathBuf> {
    std::env::var_os(HEAD_SOCKET_ENV)
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from)
}

// ---------------------------------------------------------------------------------------------
// The verbs

/// How many unreadable plans `supervisor plans` names; the answer also carries the full count. An old repository can
/// hold dozens, and a confined caller's reply is one frame of at most 64 KiB.
const UNREADABLE_SHOWN: usize = 10;

/// The first [`UNREADABLE_SHOWN`] unreadable plans.
fn shown_unreadable(mut unreadable: Vec<Value>) -> Vec<Value> {
    unreadable.truncate(UNREADABLE_SHOWN);
    unreadable
}

/// A head's release run lives in its own run supervisor, so ending the wake ends the run `runner-gone`: `done` is
/// refused, naming the ticket, while the head's own release-run ticket is still running. `role` is the asking head's
/// role (`head:<name>`); a caller that is no head has no ticket folder and is never held.
fn refuse_done_while_release_runs(
    head_cwd: &Path,
    role: Option<&str>,
) -> Result<(), CategorisedRefusal> {
    let Some(folder) = role.and_then(fgos_run_supervisor::head_request::ticket_folder_of_role)
    else {
        return Ok(());
    };
    match fgos_run_supervisor::head_request::running_release_ticket(head_cwd, folder) {
        Some(ticket) => Err(refused(
            "release-run-running",
            format!(
                "release run ticket {ticket} is still running; ending the wake now would end it runner-gone, so wait for `ticket wait {ticket}` to settle first"
            ),
        )),
        None => Ok(()),
    }
}

/// `supervisor records`: what the keeper reads, through the same snapshot it decides on, each record with the
/// keeper's newest decision on it (action, reason, recorded at) and each source as `read` or `source-unavailable`.
/// Read-only: no decision is recorded and nothing is started.
fn run_records(root: &Path, item: Option<&str>) -> Result<Value, CategorisedRefusal> {
    let history = KeeperHistory {
        root: root.to_path_buf(),
    };
    let started = RefCell::new(BTreeSet::new());
    let snapshot = KeeperSnapshot {
        root: root.to_path_buf(),
        history: &history,
        started: &started,
        read: RefCell::new(Vec::new()),
        seamed: RefCell::new(BTreeSet::new()),
        offered: RefCell::default(),
        plans: RefCell::new(Vec::new()),
    };
    let (collected, names, past) = snapshot
        .collect()
        .map_err(|e| refused("records-unreadable", e))?;
    let records: Vec<Value> = collected
        .inputs
        .iter()
        .filter(|input| item.is_none_or(|id| input.record.item == id))
        .map(|input| {
            let mut record = serde_json::to_value(&input.record).unwrap_or_default();
            if let Some((decision, at)) = past.latest.get(&input.record.key()) {
                record["decision"] = json!({
                    "action": decision.action,
                    "reason": decision.reason,
                    "at": at,
                });
            }
            record
        })
        .collect();
    let sources: Vec<Value> = names
        .iter()
        .map(|name| {
            let failed = collected
                .states
                .iter()
                .any(|d| d.item == *name && d.reason == "source-unavailable");
            json!({
                "name": name,
                "state": if failed { "source-unavailable" } else { "read" },
            })
        })
        .collect();
    Ok(json!({ "records": records, "sources": sources }))
}

// ---------------------------------------------------------------------------------------------
// The machine measure (`presence measure`): one reading a minute moves the machine's parallel level

/// Another project's sample younger than this ends the pass: the machine needs one sample a minute, not one per
/// project.
const SHARED_SAMPLE_SECS: u64 = 50;
/// How long the machine's seat door is waited for. A taker waits as long and is then refused, so nothing slow runs
/// under it.
const MEASURE_DOOR_WAIT_MS: u64 = 5_000;

/// What one level decision reads.
struct LevelReading<'a> {
    current: Option<LevelRecord>,
    /// `workerSlots.ceiling`: the start level and the lowest one.
    start_level: u64,
    now_ms: u64,
    /// `None` when disk pressure cannot be read: unknown, never 0.
    disk_avg300: Option<f64>,
    /// `None` when a seat pool cannot be read: unknown, never 0.
    seats_held: Option<u64>,
    waiters: &'a [(String, lanes::Waiter)],
    thresholds: Thresholds,
}

/// The `level.json` to write after one reading (`None`: write none) and why the level is that.
fn level_after(reading: &LevelReading) -> (Option<LevelRecord>, &'static str) {
    let now = reading.now_ms / 1000;
    let current = reading.current;
    let disk_avg300 = reading.disk_avg300.filter(|p| p.is_finite());
    let unreadable_since = match disk_avg300 {
        Some(_) => None,
        None => current.and_then(|c| c.unreadable_since).or(Some(now)),
    };
    let Some(seats_held) = reading.seats_held else {
        let kept = current.map(|c| LevelRecord {
            measured_at: now,
            unreadable_since,
            ..c
        });
        return (kept, "seats-unknown");
    };
    let decision = machine_level::next_level(&LevelInput {
        current: current.map(|c| Level {
            level: c.level,
            changed_at: c.changed_at,
        }),
        start_level: reading.start_level,
        now,
        disk_avg300,
        seats_held,
        refused_fresh_waiter: reading.waiters.iter().any(|(_, w)| {
            w.fresh_until > reading.now_ms && w.refused_by == lanes::RefusedBy::Level
        }),
        thresholds: reading.thresholds,
    });
    let record = decision.level.map(|level| LevelRecord {
        level,
        changed_at: match current {
            Some(c) if !decision.changed => c.changed_at,
            _ => now,
        },
        measured_at: now,
        unreadable_since,
    });
    let reason = match decision.reason {
        LevelReason::Unknown => "unknown",
        LevelReason::Start => "start",
        LevelReason::Lifted => "lifted",
        LevelReason::Settling => "settling",
        LevelReason::Raised => "raised",
        LevelReason::Kept => "kept",
        LevelReason::Lowered => "lowered",
    };
    (record, reason)
}

/// What one `presence measure` pass did: the `--json` data and the line a person reads.
type Measured = (Value, String);

/// A pass that ended before it measured, under `outcome`; it wrote no sample and no level.
fn measure_left(outcome: &str, why: &str) -> Measured {
    (
        json!({ "outcome": outcome, "reason": why }),
        format!("presence measure: {outcome} ({why})"),
    )
}

/// `presence measure`, the scheduler's `measure` job. Under the job's own lock it reads the machine (pressure, free
/// memory and disk, hardware, settings, thresholds from the runs as the last pass left them), then under the
/// machine's seat door collects this project's inbox and, unless another project measured just now, appends a
/// sample and writes the level. A busy job lock or door ends the pass with nothing written.
fn run_measure(root: &Path) -> Result<Measured, CategorisedRefusal> {
    use fgos_holder_lock::{acquire, Acquire, Mode, Wait};

    let job = super::scheduler::job_lock(root, "measure");
    if let Some(dir) = job.path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| refused("measure-lock-unavailable", e))?;
    }
    let _job = match acquire(&job, Mode::Ex, Wait::Try, 0) {
        Acquire::Acquired(handle) => handle,
        Acquire::Held { .. } | Acquire::Timeout { .. } => {
            return Ok(measure_left("job-busy", "a measure job still runs"));
        }
        Acquire::Unavailable { reason, detail } => {
            return Err(refused(
                "measure-lock-unavailable",
                format!("{}: {detail}", reason.as_str()),
            ));
        }
    };

    // Everything slow is read before the door.
    let state = fgos_holder_lock::state_root().0;
    let lock_root = fgos_holder_lock::state_root::lock_root();
    let main = main_of(root);
    let project = lanes::project_of(&main);
    let pressure = fgos_process::facts::machine_pressure();
    let memory_available = fgos_process::facts::memory_available_bytes();
    let disk_free = fgos_process::facts::disk_space(&main).map(|d| d.free_bytes);
    let hardware = fgos_process::facts::hardware(&main);
    let config = |why: String| refused("measure-config-invalid", why);
    let start_level = required_capacity(root, "workerSlots.ceiling").map_err(config)? as u64;
    let capacity = |why: std::io::Error| refused("measure-capacity-unusable", why);
    let thresholds = thresholds_in_use(root, &state)?;

    let Some(_door) = lanes::door(&lock_root, MEASURE_DOOR_WAIT_MS)
        .map_err(|why| refused("measure-door-unavailable", why))?
    else {
        return Ok(measure_left(
            "door-busy",
            "the machine's seat door stayed busy; the inbox waits for the next pass",
        ));
    };
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    let now = now_ms / 1000;
    // A refused inbox (a link put where a directory belongs) is said and does not stop the measurement.
    let inbox = match machine_capacity::collect_runs(&state, &main, now) {
        Ok(report) => {
            if let Some(notice) = report.notice() {
                eprintln!("{notice}");
            }
            json!({
                "collected": report.collected,
                "rejected": report.rejected,
                "skipped": report.skipped,
            })
        }
        Err(why) => {
            eprintln!("capacity inbox: {why}");
            json!({ "error": why.to_string() })
        }
    };
    let last = machine_capacity::last_sample(&state).map_err(capacity)?;
    if last.is_some_and(|s| s.project != project && s.at.abs_diff(now) < SHARED_SAMPLE_SECS) {
        let (mut data, text) =
            measure_left("sampled-by-other", "another project measured just now");
        data["inbox"] = inbox;
        return Ok((data, text));
    }
    machine_capacity::record_hardware(&state, &hardware).map_err(capacity)?;
    let sampled = |reading: Option<fgos_process::facts::PressureReading>| {
        reading.map(|r| SamplePressure {
            avg300: r.avg300,
            total_us: r.total_us,
        })
    };
    let seats = machine_capacity::seats_held(&lock_root);
    let sample = Sample {
        at: now,
        project,
        disk: sampled(pressure.disk),
        memory: sampled(pressure.memory),
        cpu: sampled(pressure.cpu),
        memory_available_bytes: memory_available,
        disk_free_bytes: disk_free,
        seats,
    };
    machine_capacity::append_sample(&state, &sample).map_err(capacity)?;
    let current = machine_capacity::read_level(&state, now).map(|(record, _)| record);
    let waiters = lanes::read_waiters(&lock_root);
    let (record, reason) = level_after(&LevelReading {
        current,
        start_level,
        now_ms,
        disk_avg300: pressure.disk.map(|p| p.avg300),
        seats_held: seats.total(),
        waiters: &waiters,
        thresholds,
    });
    if let Some(record) = &record {
        machine_capacity::write_level(&state, record).map_err(capacity)?;
    }
    let before = current.map(|c| c.level);
    let after = record.map(|r| r.level);
    let shown = |level: Option<u64>| level.map_or_else(|| "none".to_owned(), |l| l.to_string());
    let text = format!(
        "presence measure: level {} -> {} ({reason})",
        shown(before),
        shown(after)
    );
    let data = json!({
        "outcome": "measured",
        "sample": sample,
        "thresholds": {"low": thresholds.low, "high": thresholds.high},
        "levelBefore": before,
        "levelAfter": after,
        "reason": reason,
        "inbox": inbox,
    });
    Ok((data, text))
}

#[cfg(test)]
mod disk_floor_tests {
    use super::*;
    use fgos_process::facts::{DiskSpace, Volume};

    #[test]
    fn the_trim_floor_is_crossed_when_only_the_worktrees_filesystem_is_under_it() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-disk-floor-{}", std::process::id()));
        let main = root.join("proj");
        std::fs::create_dir_all(main.join(".fgos")).unwrap();
        std::fs::write(
            main.join(".fgos/config.yaml"),
            "# @fgos:v1\ncleanup:\n  diskFreeFloorGb: 20\n",
        )
        .unwrap();
        const GIB: u64 = 1 << 30;
        let disks = |worktrees_free: u64| {
            move |path: &Path| {
                let other = path.ancestors().any(|p| {
                    p.file_name()
                        .is_some_and(|name| name.to_string_lossy().ends_with("-worktrees"))
                });
                Some(Volume {
                    id: u64::from(other),
                    space: DiskSpace {
                        total_bytes: 500 * GIB,
                        free_bytes: if other { worktrees_free } else { 200 * GIB },
                    },
                })
            }
        };

        let dirs = fgos_run_supervisor::controller::launch::disk_protected_dirs(&main);
        assert!(!below_disk_floor_by(&main, &dirs, &disks(100 * GIB)));
        assert!(below_disk_floor_by(&main, &dirs, &disks(GIB)));
        std::fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(test)]
mod head_marker_tests {
    use super::*;

    // `packages/supervision/rust/tests/wake.rs` owns which heads a run reports as held; no test there touches a
    // marker file. This owns what those reports do to the files, over a lock root of its own (no level: fixed mode).

    const PROJECT: &str = "p-one";
    const HELD: &str = "head:lead-demo-held";

    struct Markers(PathBuf);
    impl Drop for Markers {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    impl Markers {
        fn new(tag: &str) -> Self {
            let root = fgos_process::test_support::temp_dir()
                .join(format!("fgos-head-markers-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("state")).unwrap();
            Self(root)
        }
        fn locks(&self) -> PathBuf {
            self.0.join("locks")
        }
        fn set(&self, held: &[&str], failed: &[&str], complete: bool) {
            set_head_markers(
                &HeadMarkers {
                    lock_root: &self.locks(),
                    state_root: &self.0.join("state"),
                    project: PROJECT,
                    ceiling: 4,
                    interval_sec: 300,
                },
                &wake::SeatPass {
                    held: held
                        .iter()
                        .map(|role| wake::HeldHead {
                            role: (*role).to_owned(),
                            wait: wake::SeatWait::Seat,
                        })
                        .collect(),
                    failed: failed.iter().map(|role| (*role).to_owned()).collect(),
                    complete,
                },
            );
        }
        /// A marker as a head's own launch or an earlier keeper run left it.
        fn leave(&self, role: &str, attempt: &str, since: u64, fresh_until: u64) {
            lanes::write_waiter(
                &self.locks(),
                &lanes::waiter_id(PROJECT, role),
                &lanes::Waiter {
                    project: PROJECT.to_owned(),
                    kind: "lead".to_owned(),
                    role: Some(role.to_owned()),
                    attempt_id: attempt.to_owned(),
                    since,
                    fresh_until,
                    refused_by: lanes::RefusedBy::Level,
                },
            )
            .unwrap();
        }
        fn roles(&self) -> Vec<String> {
            let mut roles: Vec<String> = lanes::read_waiters(&self.locks())
                .into_iter()
                .filter_map(|(_, w)| w.role)
                .collect();
            roles.sort();
            roles
        }
        fn of(&self, role: &str) -> lanes::Waiter {
            lanes::read_waiters(&self.locks())
                .into_iter()
                .map(|(_, w)| w)
                .find(|w| w.role.as_deref() == Some(role))
                .unwrap()
        }
    }

    #[test]
    fn an_unchanged_hold_keeps_its_marker_and_first_since_for_three_keeper_intervals() {
        let m = Markers::new("kept");
        m.leave(HELD, KEEPER_MARKER, 7, 8);
        m.set(&[HELD], &[], true);
        m.set(&[HELD], &[], true);
        let marker = m.of(HELD);
        assert_eq!(marker.since, 7);
        // A free seat answered yes, so it is reserved for another lead of this project.
        assert_eq!(marker.refused_by, lanes::RefusedBy::Order);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        assert!(
            (890_000..=900_000).contains(&(marker.fresh_until - now)),
            "{marker:?}"
        );
    }

    #[test]
    fn a_complete_run_clears_the_keepers_and_expired_markers_and_keeps_a_hand_started_fresh_one() {
        let m = Markers::new("cleared");
        let fresh = u64::MAX / 2;
        m.leave("head:lead-demo-withdrawn", KEEPER_MARKER, 1, fresh);
        m.leave("head:lead-demo-expired", "attempt-1", 1, 2);
        m.leave("head:lead-demo-by-hand", "attempt-2", 1, fresh);
        // A run that broke off deletes none.
        m.set(&[], &[], false);
        assert_eq!(m.roles().len(), 3);
        m.set(&[], &[], true);
        assert_eq!(m.roles(), ["head:lead-demo-by-hand"]);
        // A failed start gives up its turn at once, even in a run that broke off.
        m.set(&[], &["head:lead-demo-by-hand"], false);
        assert!(m.roles().is_empty());
    }

    #[test]
    fn a_busy_seat_door_leaves_every_marker_as_it_is() {
        let m = Markers::new("busy");
        m.leave("head:lead-demo-expired", "attempt-1", 1, 2);
        let _door = lanes::door(&m.locks(), 0).unwrap().expect("a free door");
        m.set(&[], &[], true);
        m.set(&[HELD], &[], true);
        assert_eq!(m.roles(), ["head:lead-demo-expired"]);
    }
}

#[cfg(test)]
mod head_hold_tests {
    use super::*;

    // The hold rule is `rotation::conversation`'s; this is the keeper's wiring of it to a release rotation and a sleep.
    #[test]
    fn a_head_that_holds_its_session_is_not_retired_until_it_lets_go() {
        use fgos_session_host::rotation::conversation::{release_hold, take_hold};
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-head-hold-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let lineage = root.join(".fgos/runtime/session-rotation/shaper-topic");
        std::fs::create_dir_all(&lineage).unwrap();
        let sleepers = KeeperSleepers { root: root.clone() };
        let may_retire = || keeper::Sleepers::may_retire(&sleepers, "head:shaper-topic");
        take_hold(&lineage, now_secs().saturating_mul(1000)).unwrap();
        assert!(!may_retire());
        release_hold(&lineage).unwrap();
        assert!(may_retire());
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod free_leads_tests {
    use super::*;

    // Admission's own tests judge one plan against these numbers; none proves the count a machine publishes, and the
    // verb proofs in `apps/fgos/tests/supervision_verbs.rs` skip under a sandbox.
    #[test]
    fn the_published_presence_count_is_the_smaller_of_the_lead_cap_left_and_the_seats_no_due_lead_takes(
    ) {
        let count = |max_leads, load, head_seats, due: &[&str]| {
            leads_to_take(
                &wake::Capacity {
                    max_leads,
                    fast_lane_leads: 1,
                    head_seats,
                    due_leads: due.iter().map(|role| (*role).to_owned()).collect(),
                },
                load,
            )
        };
        assert_eq!(count(3, 1, 4, &[]), 2, "the cap is tighter");
        assert_eq!(count(5, 0, 2, &[]), 2, "the seats are tighter");
        assert_eq!(count(5, 0, 2, &["head:lead-a"]), 1, "a due lead takes one");
        assert_eq!(count(5, 0, 1, &["head:lead-a", "head:lead-b"]), 0);
        assert_eq!(count(3, 3, 4, &[]), 0, "at the cap, fast reserve or not");
        assert_eq!(count(3, 4, 4, &[]), 0, "over the cap");
    }
}

#[cfg(test)]
mod measure_tests {
    use super::*;

    // The level rules are owned by `packages/supervision/rust/tests/machine_level.rs`; no test there proves which
    // waiting marker counts as "refused by the level". This does, over a reading the host's load cannot change.
    #[test]
    fn presence_measure_raises_the_level_for_a_lead_the_level_refused_and_not_for_one_the_order_refused(
    ) {
        let after = |refused_by| {
            let waiter = lanes::Waiter {
                project: "other".to_owned(),
                kind: "lead".to_owned(),
                role: Some("head:lead".to_owned()),
                attempt_id: "a3".to_owned(),
                since: 1_000_000,
                fresh_until: 2_000_000,
                refused_by,
            };
            level_after(&LevelReading {
                current: Some(LevelRecord {
                    level: 4,
                    changed_at: 0,
                    measured_at: 0,
                    unreadable_since: None,
                }),
                start_level: 4,
                now_ms: 1_500_000,
                disk_avg300: Some(1.0),
                // Two leads and no worker: a seat is free.
                seats_held: Some(2),
                waiters: &[("w".to_owned(), waiter)],
                thresholds: Thresholds {
                    low: 30.0,
                    high: 45.0,
                },
            })
        };
        let (raised, reason) = after(lanes::RefusedBy::Level);
        assert_eq!(reason, "raised");
        assert_eq!(
            raised.map(|r| (r.level, r.changed_at, r.measured_at)),
            Some((5, 1500, 1500))
        );
        let (kept, reason) = after(lanes::RefusedBy::Order);
        assert_eq!(reason, "kept");
        assert_eq!(
            kept.map(|r| (r.level, r.changed_at, r.measured_at)),
            Some((4, 0, 1500))
        );
    }

    // No other test proves what the host records when a seat pool cannot be read: `next_level` is not asked then.
    #[test]
    fn presence_measure_keeps_the_level_when_a_seat_pool_cannot_be_read() {
        let current = LevelRecord {
            level: 6,
            changed_at: 10,
            measured_at: 20,
            unreadable_since: None,
        };
        let (record, reason) = level_after(&LevelReading {
            current: Some(current),
            start_level: 4,
            now_ms: 5_000_000,
            disk_avg300: None,
            seats_held: None,
            waiters: &[],
            thresholds: Thresholds {
                low: 30.0,
                high: 45.0,
            },
        });
        assert_eq!(reason, "seats-unknown");
        assert_eq!(
            record,
            Some(LevelRecord {
                measured_at: 5000,
                unreadable_since: Some(5000),
                ..current
            })
        );
    }
}

/// Runs one request and shapes the answer.
pub fn answer(
    request: &SupervisionRequest,
    payload_root: PayloadRoot,
) -> Result<VerbAnswer, CategorisedRefusal> {
    let root = request.root.as_path();
    let done = |data: Value, text: String| VerbAnswer {
        data,
        exit: 0,
        text: (!request.json).then(|| format!("{text}\n")),
    };
    match &request.verb {
        Verb::Fleet(call) => {
            let data = crate::wiring::fleet::run_call(root, call)?;
            let text = data.to_string();
            Ok(done(data, text))
        }
        Verb::Tick { arrived } => {
            let lock = RepoLock {
                root: root.to_path_buf(),
                name: "watcher",
            };
            let report = run_tick(root, payload_root, arrived, &lock)?;
            let mut text = format!(
                "watcher tick: {} ({})",
                report.outcome.as_str(),
                report.mode.as_str()
            );
            if let Some(problem) = report.problem_line() {
                text.push_str(": ");
                text.push_str(&problem);
            }
            text.push_str(&steps_text(report.duration_ms, &report.steps));
            Ok(done(tick_json(&report), text))
        }
        Verb::Digest => {
            let sent = run_digest(root)?;
            Ok(done(
                json!({ "sent": sent }),
                format!("keeper digest: {sent} finding(s) sent"),
            ))
        }
        Verb::Heartbeat => {
            let published = super::presence::heartbeat_if_due(
                root,
                &fgos_holder_lock::state_root().0,
                0,
                &|| Some(super::allocator::offer(root, free_leads(root))),
            );
            // Every run, due or not, whatever the publish above answered.
            super::message_bus::send::on_heartbeat(root);
            let published = published.map_err(|r| refused(r.reason, r.detail))?;
            Ok(done(
                json!({ "published": published }),
                format!(
                    "presence heartbeat: {}",
                    if published { "published" } else { "not due" }
                ),
            ))
        }
        Verb::Measure => {
            let (data, text) = run_measure(root)?;
            Ok(done(data, text))
        }
        Verb::Keep { events_only } => {
            let report = run_keep(root, payload_root, *events_only)?;
            let mut text = format!("keeper run: {}", report.outcome.as_str());
            for kept in &report.kept {
                text.push_str(&format!("\nkept: {} {}", kept.subject, kept.code));
            }
            text.push_str(&steps_text(report.duration_ms, &report.steps));
            Ok(done(keep_json(&report), text))
        }
        Verb::Release => {
            let (data, text) = run_release(root)?;
            Ok(done(data, text))
        }
        Verb::Wake => {
            // A wake by hand may run where no keeper does: it lists before it admits, as a keeper run does.
            run_allocator(root, &open_queue(root)?);
            let outcome = run_wake(root, payload_root, "manual", "")?;
            let text = format!("supervisor wake: {}", outcome.as_str());
            let mut data = json!({"outcome": outcome.as_str()});
            if let wake::WakeOutcome::StartFailed(code) = &outcome {
                data["code"] = json!(code);
            }
            Ok(done(data, text))
        }
        Verb::Wait(command) => {
            let env = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
            let caller = super::allocator::pause::Caller {
                role: env("FGOS_HEAD_ROLE"),
                persona: env("FGOS_HEAD_PERSONA"),
            };
            let data = super::allocator::pause::wait(&main_of(root), &caller, command)
                .map_err(|(code, detail)| refused(code, detail))?;
            let text = format!("supervisor wait: {data}");
            Ok(done(data, text))
        }
        Verb::Hold(command) => {
            let data = super::allocator::holds::run(&main_of(root), command)
                .map_err(|(code, detail)| refused(code, detail))?;
            let text = format!("supervisor hold: {data}");
            Ok(done(data, text))
        }
        Verb::Replay(asked) => {
            use super::allocator::record;
            let data = record::replay(&main_of(root), asked, &Default::default())
                .map_err(|(code, detail)| refused(code, detail))?;
            let text = format!("supervisor replay: {data:#}");
            Ok(done(data, text))
        }
        Verb::Board { page, own_only } => {
            let survey =
                super::allocator::board::survey(&main_of(root), !own_only).map_err(|why| {
                    refused("board-unreadable", format!("{}: {}", why.port, why.detail))
                })?;
            let board = survey.board(page);
            let text = super::allocator::board::text(&board);
            let data = serde_json::to_value(&board)
                .map_err(|e| refused("board-unreadable", e.to_string()))?;
            Ok(done(data, text))
        }
        Verb::Plans => {
            let portfolio = HostPortfolio {
                root: root.to_path_buf(),
            };
            let (plans, unreadable) = portfolio
                .read_with_refusals()
                .map_err(|e| refused("portfolio-unreadable", e))?;
            let project = wake::Project::project(&HostProject {
                root: root.to_path_buf(),
            })
            .ok_or_else(|| {
                refused(
                    "project-id-missing",
                    "no project id yet; run `fgos identity project --init`",
                )
            })?;
            let max_leads = required_capacity(root, "supervisor.maxLeads")
                .map_err(|e| refused("supervisor-config-invalid", e))?;
            let machine = machine_id()
                .map_err(|code| refused(&code, "this machine has no readable Identity id"))?;
            let identity = HostIdentity {
                root: root.to_path_buf(),
            };
            let roles = wake::Identity::lead_roles(&identity, &project.id)
                .map_err(|e| refused("identity-unreadable", e))?;
            let unreadable_dirs: Vec<String> = unreadable
                .iter()
                .filter_map(|u| u["dir"].as_str().map(str::to_owned))
                .collect();
            let work = work_facts(root, &plans).map_err(|e| refused("work-item-unreadable", e))?;
            let main = fgos_git::main_checkout_root(root)
                .ok()
                .flatten()
                .unwrap_or_else(|| root.to_path_buf());
            let list = super::allocator::run::list(&main);
            let mut view = supervisor::plans(
                &plans,
                &unreadable_dirs,
                &pull_order::plan_holds(&plans, &unreadable_dirs, &work),
                &roles,
                &project.handle,
                &project.id,
                &|role| {
                    wake::Identity::holder(
                        &HostIdentity {
                            root: root.to_path_buf(),
                        },
                        role,
                    )
                },
                max_leads,
                &machine,
                &list.plans,
            );
            // A ready plan no list names and nothing of the portfolio holds: the board says why.
            let unnamed =
                |r: &supervisor::PlanRow| r.status == "ready" && !r.admissible && r.held.is_none();
            if view.rows.iter().any(unnamed) {
                let survey = super::allocator::board::survey(&main, false);
                for row in view.rows.iter_mut().filter(|r| unnamed(r)) {
                    let artifact = format!("plan:{}", row.dir);
                    row.held = survey
                        .as_ref()
                        .ok()
                        .and_then(|survey| survey.reason_of(&artifact))
                        .or_else(|| Some(list.unlisted.to_owned()));
                }
            }
            let unreadable_count = unreadable.len();
            let unreadable = shown_unreadable(unreadable);
            let mut lines: Vec<String> = view
                .rows
                .iter()
                .map(|r| {
                    format!(
                        "{} {} {}{}",
                        r.dir,
                        r.status,
                        r.priority,
                        if r.admissible { " admissible" } else { "" }
                    )
                })
                .collect();
            lines.extend(unreadable.iter().map(|u| {
                format!(
                    "{} unreadable: {}",
                    u["dir"].as_str().unwrap_or_default(),
                    u["detail"].as_str().unwrap_or_default()
                )
            }));
            let mut data = view.to_json();
            data["unreadable"] = Value::Array(unreadable);
            data["unreadableCount"] = json!(unreadable_count);
            Ok(done(data, lines.join("\n")))
        }
        Verb::Queue => {
            let queue = open_queue(root)?;
            let events = supervisor::queue(
                &queue,
                &StoreAskers {
                    root: root.to_path_buf(),
                },
            )
            .map_err(queue_refusal)?;
            // One reply holds what a head request answer may carry; `more` counts the events left, which the
            // caller reaches by closing these with `handled` and reading again.
            let (events, more) = fgos_supervision::queue::bounded(
                events,
                |e| e.to_json().to_string().len(),
                fgos_supervision::queue::REPLY_BUDGET_BYTES,
            );
            let mut text = events
                .iter()
                .map(|e| {
                    format!(
                        "{} {} {}: {}",
                        e.event.id, e.event.kind, e.event.subject, e.event.reason
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            if more > 0 {
                text.push_str(&format!(
                    "\n{more} more: close these with `supervisor handled` and read again"
                ));
            }
            let items: Vec<Value> = events.iter().map(|e| e.to_json()).collect();
            let mut answer = json!({"events": items, "more": more});
            // Another copy that is missing or rewound is said, never a refusal: the queue answers what it holds.
            if let Some(warning) = queue.warning().map_err(queue_refusal)? {
                text.push_str(&format!("\nwarning: {warning}"));
                answer["warnings"] = json!([warning]);
            }
            Ok(done(answer, text))
        }
        Verb::Handled { ids } => {
            let queue = open_queue(root)?;
            let closed = supervisor::handled(&queue, ids, "supervisor").map_err(queue_refusal)?;
            Ok(done(
                json!({"handled": closed}),
                format!("handled {closed}"),
            ))
        }
        Verb::Raise(command) => {
            let (id, raised) = raise_event(root, payload_root, command)?;
            let raised = matches!(raised, Raised::New);
            Ok(done(
                json!({"id": id, "raised": raised}),
                format!("{} {id}", if raised { "raised" } else { "already raised" }),
            ))
        }
        Verb::Tune(command) => {
            let applied = tune_watcher(root, payload_root, command)?;
            Ok(done(
                json!({"applied": applied}),
                format!("watcher tune: {}", applied.join(", ")),
            ))
        }
        Verb::SessionList => {
            let rows = super::head_session::list::list(root)
                .map_err(|why| CategorisedRefusal::new("precondition", why))?;
            let text = super::head_session::list::text(&rows);
            Ok(done(Value::Array(rows), text))
        }
        Verb::SessionStart(args) => {
            let host = super::head_session::start::HostStart { root };
            let answer = super::head_session::start::start(root, args, &host).map_err(|r| {
                CategorisedRefusal::new(r.category(), format!("{}: {}", r.code, r.message))
            })?;
            let text = if answer["already"] == json!(true) {
                format!(
                    "{} is live: fronted {}",
                    answer["role"].as_str().unwrap_or_default(),
                    answer["key"].as_str().unwrap_or_default()
                )
            } else {
                format!(
                    "started {} in {}",
                    answer["role"].as_str().unwrap_or_default(),
                    answer["key"].as_str().unwrap_or_default()
                )
            };
            Ok(done(answer, text))
        }
        Verb::SessionRotate(request) => {
            let host = super::head_session::rotate::HostRotate { root };
            let refused = |r: super::head_session::HeadRefusal| {
                CategorisedRefusal::new(r.category(), format!("{}: {}", r.code, r.message))
            };
            let answer = super::head_session::rotate::request_rotation(root, request, &host)
                .map_err(refused)?;
            let role = format!(
                "head:{}-{}",
                request["persona"].as_str().unwrap_or_default(),
                request["name"].as_str().unwrap_or_default()
            );
            if answer["started"] != json!(true) {
                let code = answer["reason"].as_str().unwrap_or("rotation-not-started");
                return Err(refused(super::head_session::HeadRefusal::new(
                    code,
                    format!("rotation of {role} was not started"),
                )));
            }
            let text = format!("rotation of {role} started (pid {})", answer["pid"]);
            Ok(done(answer, text))
        }
        Verb::SessionStop(args) => {
            let host = super::head_session::stop::HostStop { root };
            let answer = super::head_session::stop::stop(root, args, &host).map_err(|r| {
                CategorisedRefusal::new(r.category(), format!("{}: {}", r.code, r.message))
            })?;
            let text = match answer["reason"].as_str() {
                Some(reason) => format!("not stopped: {reason}"),
                None => "stopped".to_owned(),
            };
            Ok(done(answer, text))
        }
        Verb::SessionRead { target, lines } => {
            let data = read_session(root, target, *lines)?;
            let text = data["text"].as_str().unwrap_or_default().to_owned();
            Ok(done(data, text))
        }
        Verb::SessionType {
            target,
            text,
            submit,
        } => {
            let data = type_into_session(root, payload_root, target, text, *submit)?;
            let line = if *submit {
                format!("submitted to {target}")
            } else {
                format!("held in {target}")
            };
            Ok(done(data, line))
        }
        Verb::Done => {
            refuse_done_while_release_runs(
                std::env::var_os(fgos_run_supervisor::head_request::HEAD_CWD_ENV)
                    .map(PathBuf::from)
                    .as_deref()
                    .unwrap_or(root),
                std::env::var(fgos_run_supervisor::head_request::HEAD_ROLE_ENV)
                    .ok()
                    .as_deref(),
            )?;
            let queue = open_queue(root)?;
            // What the keeper would close on its next run never holds the wake open.
            rule_moot_events(root, &queue);
            supervisor::done(&queue).map_err(queue_refusal)?;
            Ok(done(supervisor::done_json(), "done".to_owned()))
        }
        Verb::Widen(command) if command.withdraw => {
            let data = run_withdraw(root, command)?;
            let text = format!(
                "withdrew from {} phase {}: {}",
                command.dir,
                command.phase,
                data["withdrawn"]
                    .as_array()
                    .map(|a| a
                        .iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(", "))
                    .unwrap_or_default()
            );
            Ok(done(data, text))
        }
        Verb::Widen(command) => {
            let data = run_widen(root, command)?;
            let text = if data["pending"].as_bool() == Some(true) {
                format!(
                    "widened {}: {} added (pending until the phase lands)",
                    command.dir,
                    data["added"]
                        .as_array()
                        .map(|a| a
                            .iter()
                            .filter_map(|v| v.as_str())
                            .collect::<Vec<_>>()
                            .join(", "))
                        .unwrap_or_default()
                )
            } else {
                format!("unchanged {}", command.dir)
            };
            Ok(done(data, text))
        }
        Verb::FastLane(row) => {
            let data = run_fast_lane(root, row)?;
            let text = match data["hold"].as_str() {
                Some(hold) => format!(
                    "fast lane {}: plan {} written ready, held {hold}",
                    row,
                    data["plan"].as_str().unwrap_or("")
                ),
                None => format!(
                    "fast lane {}: plan {} admitted, lead {}",
                    row,
                    data["plan"].as_str().unwrap_or(""),
                    data["lead"].as_str().unwrap_or("")
                ),
            };
            Ok(done(data, text))
        }
        Verb::Footprint(dir) => {
            let data = run_footprint(root, dir)?;
            let text = data["footprint"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_default();
            Ok(done(data, text))
        }
        Verb::Records { item } => {
            let data = run_records(root, item.as_deref())?;
            let mut lines: Vec<String> = data["records"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| {
                    let decision = &r["decision"];
                    format!(
                        "{} {} {} {}",
                        r["item"].as_str().unwrap_or_default(),
                        r["step"].as_str().unwrap_or_default(),
                        decision["action"]["kind"].as_str().unwrap_or("undecided"),
                        decision["reason"].as_str().unwrap_or_default()
                    )
                })
                .collect();
            lines.extend(
                data["sources"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|s| s["state"] != "read")
                    .map(|s| {
                        format!(
                            "source {}: {}",
                            s["name"].as_str().unwrap_or_default(),
                            s["state"].as_str().unwrap_or_default()
                        )
                    }),
            );
            Ok(done(data, lines.join("\n")))
        }
        Verb::Slots => {
            let data = run_slots(root);
            let lanes = &data["lanes"];
            let stranded = data["heads"]["stranded"].as_array().map_or(0, Vec::len);
            let text = format!(
                "lanes: ceiling {} live {} free {}; stranded heads (restart): {stranded}",
                lanes["ceiling"], lanes["live"], lanes["free"]
            );
            Ok(done(data, text))
        }
    }
}

/// The provider of the supervision operations.
pub struct SupervisionProvider {
    descriptor: ProviderDescriptor,
    payload_root: PayloadRoot,
}

impl SupervisionProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor, payload_root: PayloadRoot) -> Self {
        Self {
            descriptor,
            payload_root,
        }
    }
}

impl OperationProvider for SupervisionProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{}.invoked", self.descriptor.operation_id));
            let request = request
                .input
                .downcast_ref::<SupervisionRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not SupervisionRequest".into())
                })?;
            let output: Box<dyn std::any::Any + Send> = match answer(request, self.payload_root) {
                Ok(done) => Box::new(done),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor().outcome_contract.clone(),
                output,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_pack_answers_of_the_authority_model_and_locate_read_as_row_ids_and_nearest_components() {
        let model = br#"{"contract":"fgos.v1","data":{"components":[{"id":"documentation"}],"contracts":[{"id":"CTR001"}],"doors":[{"slug":"one-door"}]}}"#;
        let ids = super::model_row_ids(model).unwrap();
        assert_eq!(
            ids.into_iter().collect::<Vec<_>>(),
            ["CTR001", "documentation", "one-door"]
        );
        let locate = br#"{"contract":"fgos.v1","data":{"matches":[{"kind":"component","id":"documentation"},{"kind":"contract","id":"CTR001"}]}}"#;
        assert_eq!(super::nearest_row_ids(locate), ["documentation"]);
        assert!(super::model_row_ids(b"not json").is_none());
    }

    use super::*;

    // The fast lane's refusals judge the row's own words, and a recorded row has no file to take them from. No other
    // test reads the fast lane's text without the whole verb.
    #[test]
    fn the_fast_lane_takes_a_recorded_rows_own_why_and_done_when_with_no_row_file() {
        let Some(machines) = crate::wiring::record_fixture::machines(
            module_path!(),
            "the_fast_lane_takes_a_recorded_rows_own_why_and_done_when_with_no_row_file",
        ) else {
            return;
        };
        machines.add_row("p-aaaaaaaaaa", "A recorded row");
        let (why, done_when) =
            fast_lane_text(&machines.project, "p-aaaaaaaaaa", "A recorded row").unwrap();
        assert_eq!((why.as_str(), done_when.as_str()), ("because", "done"));
    }

    fn plan_fixture(dir: &str, status: &str, source: &[&str]) -> Plan {
        Plan {
            dir: dir.into(),
            title: dir.into(),
            status: status.into(),
            priority: "P1".into(),
            created: "2026-12-17".into(),
            blocked_by: vec![],
            footprint: vec![],
            source: source.iter().map(|s| s.to_string()).collect(),
            lead: None,
            host: None,
            lane: None,
            halt: None,
            phases: vec![],
        }
    }

    // The wiring of the preparation pull onto the seam (D16): the order and the gate are owned by `preparation` in
    // packages/supervision/rust/tests/pull_order.rs; this proves the mapping to the seam's item facts.
    #[test]
    fn the_seam_is_fed_each_ready_plan_then_the_preparation_pull_with_each_items_work_type_and_ceiling(
    ) {
        let plans = [
            plan_fixture("261217-0100-ready", "ready", &["p-aaaaaaaaaa"]),
            plan_fixture("261217-0100-running", "running", &[]),
        ];
        let item = |id: &str, ceiling: Option<&str>| -> fgos_work_item::model::item::Item {
            serde_json::from_value(json!({
                "id": id, "title": id, "domain": "coding", "work_type": "bug", "priority": "P2",
                "area": "work", "status": "todo", "status_category": "todo", "created": "2026-12-01",
                "ceiling": ceiling, "links": {},
            }))
            .unwrap()
        };
        let mut work = fgos_supervision::pull_order::Work {
            now: "2026-12-17T00:00:00Z".into(),
            ..Default::default()
        };
        for it in [
            item("p-aaaaaaaaaa", Some("execute")),
            item("p-bbbbbbbbbb", Some("plan")),
            item("p-cccccccccc", None),
        ] {
            work.view.items.insert(it.id.clone(), it);
        }
        work.discussions
            .insert("ds-open-y".into(), vec!["p-bbbbbbbbbb".into()]);
        work.discussion_status
            .insert("ds-open-y".into(), "settled".into());
        let pull = fgos_supervision::pull_order::pull_order(
            &work.view,
            &fgos_supervision::pull_order::PullFacts {
                now: &work.now,
                flow_targets: &[],
                incidents: &[],
                signals: &[],
            },
            fgos_supervision::pull_order::PLAN,
        );
        let items = seam_items(Path::new("/nowhere"), &plans, &work, &pull);
        let seen: Vec<(&str, &str, &str, &str, Option<&str>)> = items
            .iter()
            .map(|f| {
                (
                    f.item.as_str(),
                    f.artifact.as_str(),
                    f.status.as_str(),
                    f.work_type.as_str(),
                    f.ceiling.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            vec![
                ("261217-0100-ready", "plan", "ready", "bug", Some("execute")),
                ("ds-open-y", "discussion", "settled", "bug", Some("plan")),
            ]
        );
    }

    // Why no existing test proves it: the route tests use tables of their own words; this is what the shipped table
    // answers the keeper for each artifact state its seam feeds, when nobody recorded an intent.
    #[test]
    fn the_keeper_takes_each_state_of_an_item_to_the_shipped_tables_workflow() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (routes, catalog) = domain_routes(&root, "coding").unwrap();
        let next = |artifact: &str, status: &str, work_type: &str| {
            let mut facts = seam_item("k", artifact, status, None);
            facts.work_type = work_type.to_owned();
            match fgos_workflow::records::records_of_item(&facts, &routes, &catalog) {
                fgos_workflow::records::Next::Record(record) => format!(
                    "{} {}",
                    record["step"].as_str().unwrap_or_default(),
                    record["needs"]["ref"].as_str().unwrap_or("-")
                ),
                other => format!("{other:?}"),
            }
        };
        for (artifact, status, work_type, expected) in [
            ("item", "init", "", "coding/discover coding:discover"),
            (
                "item",
                "init",
                "bug",
                "coding/investigate coding:investigate",
            ),
            ("discussion", "open", "", "coding/shape shaper"),
            ("discussion", "settled", "", "coding/plan planner"),
            ("discussion", "paused", "", "next-workflow -"),
            ("plan", "draft", "", "Nothing"),
            ("plan", "ready", "", "coding/deliver lead"),
            ("plan", "ready", "fast", "coding/fix-fast lead"),
            ("plan", "done", "", "next-workflow -"),
            ("learning", "recorded", "", "next-workflow -"),
        ] {
            assert_eq!(
                next(artifact, status, work_type),
                expected,
                "{artifact}:{status} {work_type}"
            );
        }
    }

    // Why no existing test proves it: the route tests hand the router its facts; this is the seam reading the owner's
    // recorded intent off the row it was fed, and the keeper's name for the head it starts.
    #[test]
    fn a_row_the_owner_wants_discussed_with_a_ceiling_at_plan_is_fed_to_a_shaper_and_no_discovery()
    {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (routes, catalog) = domain_routes(&root, "coding").unwrap();
        let row: fgos_work_item::model::item::Item = serde_json::from_value(json!({
            "id": "p-aaaaaaaaaa", "title": "t", "domain": "coding", "work_type": "feature", "priority": "P2",
            "area": "work", "status": "todo", "status_category": "todo", "created": "2026-12-01",
            "ceiling": "plan", "intent": { "word": "discuss", "by": "owner" }, "links": {},
        }))
        .unwrap();
        let items = [seam_item(&row.id, "item", "init", Some(&row))];
        let record = match fgos_workflow::records::records_of_item(&items[0], &routes, &catalog) {
            fgos_workflow::records::Next::Record(record) => record,
            other => panic!("{other:?}"),
        };
        assert_eq!(record["step"], "coding/shape");
        let mut answer = json!({ "records": [record] });
        keeper_form(&mut answer, &items, "proj", &[], "m1");
        assert_eq!(
            answer["records"][0]["needs"]["ref"],
            format!("head:shaper-{}", portfolio::head_name("proj", &row.id))
        );
        assert!(discovery_form(&mut answer, &items, &[], &catalog).is_empty());
    }

    // No other test proves the keeper form of a seam record (DB6 cut 1): the planner round keeps the `plan` step of the
    // retired discussions source and the lead waits for admission, so neither hand-off starts twice.
    #[test]
    fn a_seam_planner_is_named_for_its_discussion_and_a_seam_lead_waits_for_admission() {
        let facts = |item: &str, artifact: &str, status: &str| fgos_workflow::records::ItemFacts {
            item: item.into(),
            work_type: String::new(),
            artifact: artifact.into(),
            status: status.into(),
            ..Default::default()
        };
        let items = [
            facts("ds-open-y", "discussion", "settled"),
            facts("261217-0100-ready", "plan", "ready"),
        ];
        let mut answer = json!({"records": [
            {"item": "ds-open-y", "step": "coding/plan", "needs": {"kind": "role", "ref": "planner", "maxRounds": 1}},
            {"item": "261217-0100-ready", "step": "coding/deliver", "needs": {"kind": "role", "ref": "lead"}},
            {"item": "case-x", "step": "left", "needs": {"kind": "role", "ref": "planner"}}
        ], "closedItems": [], "stoppedAtCeiling": []});
        keeper_form(&mut answer, &items, "proj", &[], "m1");
        let cases: sources::WorkflowCases = serde_json::from_value(answer).unwrap();
        let planner = &cases.records[0];
        assert_eq!(planner.step, "plan");
        assert_eq!(
            planner.needs.as_ref().unwrap().reference,
            format!("head:planner-{}", portfolio::head_name("proj", "ds-open-y"))
        );
        assert!(planner.waiting_on.is_none());
        let lead = &cases.records[1];
        assert_eq!(lead.step, "lead");
        assert_eq!(
            lead.needs.as_ref().unwrap().reference,
            format!(
                "head:lead-{}",
                portfolio::head_name("proj", "261217-0100-ready")
            )
        );
        assert_eq!(lead.waiting_on.as_ref().unwrap().reference, "admission");
        assert_eq!(
            cases.records[2].needs.as_ref().unwrap().reference,
            "planner"
        );
    }

    // No other test proves it: who a claimed open discussion is started as, and that another machine starts nobody, is
    // judged from the claim alone.
    #[test]
    fn a_claimed_open_discussion_is_started_as_its_holder_and_held_on_another_machine() {
        let items = [fgos_workflow::records::ItemFacts {
            item: "ds-aaaaaaaaaa-topic".into(),
            artifact: "discussion".into(),
            status: "open".into(),
            ..Default::default()
        }];
        let form = |holder: &str, host: &str| {
            let mut answer = json!({"records": [
                {"item": "ds-aaaaaaaaaa-topic", "step": "coding/shape",
                 "needs": {"kind": "role", "ref": "shaper"}},
            ]});
            let claims = [portfolio::HeldClaim {
                address: "discussion:ds-aaaaaaaaaa".into(),
                holder: holder.into(),
                host: host.into(),
                pin: None,
            }];
            keeper_form(&mut answer, &items, "proj", &claims, "m1");
            answer["records"][0].clone()
        };
        let row_head = "head:shaper-proj-p-aaaaaaaaaa";
        assert_eq!(form(row_head, "m1")["needs"]["ref"], row_head);
        let elsewhere = form(row_head, "m2");
        assert!(elsewhere["needs"].is_null(), "{elsewhere}");
        assert_eq!(elsewhere["hold"], "held-other-machine:m2");
        // A claim of another persona does not name the head of this one.
        assert_eq!(
            form("head:planner-proj-x", "m1")["needs"]["ref"],
            format!(
                "head:shaper-{}",
                portfolio::head_name("proj", "ds-aaaaaaaaaa-topic")
            )
        );
    }

    // No other test proves it: the session verbs became native in 1f, and the native host prints its refusal code
    // on stderr only, so a child start or stop read only from stdout reported `<verb>-exit-<n>`.
    #[cfg(unix)]
    #[test]
    fn a_child_host_verb_refusal_is_named_by_its_code_and_message_else_its_exit_status() {
        use std::os::unix::process::ExitStatusExt;
        let out = |stdout: &str, stderr: &str| std::process::Output {
            status: std::process::ExitStatus::from_raw(2 << 8),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        };
        let printed = "fgos: persona-not-found: no agent definition for \"lead\"\n";
        let cases = [
            (
                r#"{"ok":false,"code":"grant-invalid"}"#,
                "",
                "grant-invalid",
            ),
            (
                r#"{"ok":false,"code":"grant-invalid"}"#,
                printed,
                r#"grant-invalid: no agent definition for "lead""#,
            ),
            (
                r#"{"ok":false,"code":"start-refused","message":"no\nplace  left"}"#,
                "",
                "start-refused: no place left",
            ),
            (
                r#"{"ok":false,"code":"start-refused","why":"busy"}"#,
                "",
                "start-refused: busy",
            ),
            (
                "",
                printed,
                r#"persona-not-found: no agent definition for "lead""#,
            ),
            (
                "",
                "fgos: the host cannot be named\n",
                "session-start-exit-2",
            ),
            ("", "", "session-start-exit-2"),
        ];
        for (stdout, stderr, code) in cases {
            assert_eq!(
                refusal_code_of(&out(stdout, stderr), "session-start"),
                code,
                "{stderr}"
            );
        }
    }

    struct Raised(RefCell<Vec<String>>, RefCell<Vec<String>>);
    impl keeper::Raise for Raised {
        fn raise(&self, decision: &keeper::Decision, _now: i64) -> Result<(), String> {
            self.0.borrow_mut().push(decision.reason.clone());
            if let keeper::Action::Raise { id, .. } = &decision.action {
                self.1.borrow_mut().push(id.clone());
            }
            Ok(())
        }
    }

    /// What `raise_over_budget_caches` raises for one trim answer: `(reasons, ids)`.
    fn over_budget_raised(trimmed: &Value, machine: &str, now: i64) -> (Vec<String>, Vec<String>) {
        let raised = Raised(RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        raise_over_budget_caches(&raised, Path::new("/repo"), trimmed, machine, now);
        (raised.0.into_inner(), raised.1.into_inner())
    }

    fn two_over_budget() -> Value {
        json!({
            "state": "absent",
            "releaseTarget": {"state": "kept: no CACHEDIR.TAG", "bytes": 3u64 << 30,
                "overBudget": true, "budget": 1u64 << 30},
            "headTargets": [],
            "laneTargets": [{"dir": "/wt/targets/d-plan", "state": "kept: in-use", "bytes": 22u64 << 30,
                "overBudget": true, "budget": 20u64 << 30}],
        })
    }

    #[test]
    fn each_cache_kept_over_budget_raises_one_event_that_names_it() {
        let (reasons, ids) = over_budget_raised(&two_over_budget(), "m-1", 0);
        assert_eq!(ids.len(), 2, "{ids:?}");
        let release = Path::new("/repo").join(&fgos_convention::build_directory("release").path);
        assert_eq!(
            reasons[0],
            format!(
                "disk-sweep failed: over-budget-kept-release-m-1-1970-01-01: \
                 {} holds 3.0 GiB, budget 1.0 GiB, kept: no CACHEDIR.TAG",
                release.display()
            )
        );
        assert!(
            reasons[1].contains("over-budget-kept-d-plan-")
                && reasons[1]
                    .contains("/wt/targets/d-plan holds 22.0 GiB, budget 20.0 GiB, kept: in-use"),
            "{reasons:?}"
        );
        let land_and_head = json!({
            "state": "trimmed", "after": 2u64 << 30, "overBudget": true, "budget": 1u64 << 30,
            "headTargets": [{"dir": "/wt/targets/head-lead-x", "state": "kept: in-use",
                "bytes": 2u64 << 30, "overBudget": true, "budget": 1u64 << 30}],
        });
        let (reasons, _) = over_budget_raised(&land_and_head, "m-1", 0);
        assert!(
            reasons[0].contains("over-budget-kept-land-")
                && reasons[1].contains("over-budget-kept-head-lead-x-")
                && reasons[1].contains("/wt/targets/head-lead-x holds 2.0 GiB"),
            "{reasons:?}"
        );
    }

    #[test]
    fn an_over_budget_event_id_repeats_within_a_day_and_changes_with_the_day_or_the_machine() {
        let ids = |machine, now| over_budget_raised(&two_over_budget(), machine, now).1;
        assert_eq!(ids("m-1", 0), ids("m-1", 86_399));
        for other in [ids("m-1", 86_400), ids("m-2", 0)] {
            assert!(ids("m-1", 0).iter().all(|id| !other.contains(id)));
        }
    }

    #[test]
    fn no_over_budget_event_without_a_cache_marked_over_budget() {
        for trimmed in [
            json!({"state": "within-budget", "bytes": 1, "headTargets": []}),
            json!({"state": "kept: in-use", "bytes": 9u64 << 30}),
            json!({"state": "kept: land in progress"}),
            Value::Null,
        ] {
            assert!(
                over_budget_raised(&trimmed, "m-1", 0).1.is_empty(),
                "{trimmed}"
            );
        }
    }

    #[test]
    fn a_failing_sweep_step_raises_one_event_and_the_next_step_still_runs() {
        let raised = Raised(RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let ran = Cell::new(false);
        let steps: Vec<SweepStep<'_>> = vec![
            ("first", Box::new(|| Err("list-failed".to_owned()))),
            (
                "second",
                Box::new(|| {
                    ran.set(true);
                    Ok(())
                }),
            ),
        ];
        run_sweep_steps(&raised, steps);
        assert!(ran.get());
        assert_eq!(
            raised.0.borrow().as_slice(),
            ["disk-sweep failed: first-list-failed"]
        );
    }

    #[test]
    fn a_step_failing_with_different_detail_raises_one_event_id_and_counts_the_rest() {
        let raised = Raised(RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let errors = |paths: &[&str]| {
            paths
                .iter()
                .map(|p| format!("{p}: busy"))
                .collect::<Vec<_>>()
        };
        let first = reap_failure(&errors(&["/a", "/b", "/c"]));
        assert_eq!(
            first.clone().unwrap_err(),
            "reap-failed: /a: busy (+2 more)"
        );
        let second = reap_failure(&errors(&["/z"]));
        for outcome in [first, second] {
            let steps: Vec<SweepStep<'_>> =
                vec![("check-checkouts", Box::new(move || outcome.clone()))];
            run_sweep_steps(&raised, steps);
        }
        let ids = raised.1.borrow();
        assert_eq!(ids[0], "tend:disk-sweep:check-checkouts-reap-failed");
        assert_eq!(ids[0], ids[1]);
        assert_eq!(
            raised.0.borrow()[0],
            "disk-sweep failed: check-checkouts-reap-failed: /a: busy (+2 more)"
        );
    }

    #[test]
    fn a_session_idle_row_exists_only_after_the_silence_has_lasted_and_other_rows_pass() {
        let row = |kind: &str, ts: Option<&str>| watcher::Row {
            kind: kind.into(),
            reason: String::new(),
            next_command: String::new(),
            subject: Some("s1".into()),
            ts: ts.map(str::to_owned),
            unmeasured: false,
        };
        // 2026-12-08T10:00:00Z is 1796724000; the session was last active then.
        let active_at = "2026-12-08T10:00:00.000Z";
        let rows = |ts| {
            vec![
                row("session-idle", ts),
                row("plan-ready", Some("not a time")),
            ]
        };
        let kinds = |rows: Vec<watcher::Row>| rows.into_iter().map(|r| r.kind).collect::<Vec<_>>();
        let just_under = keep_silent_sessions(rows(Some(active_at)), 1_796_724_000 + 3599, 3600);
        assert_eq!(kinds(just_under), ["plan-ready"]);
        let lasted = keep_silent_sessions(rows(Some(active_at)), 1_796_724_000 + 3600, 3600);
        assert_eq!(kinds(lasted), ["session-idle", "plan-ready"]);
        // A row whose instant cannot be read cannot be told silent.
        assert_eq!(
            kinds(keep_silent_sessions(rows(None), 1_796_724_000 + 9999, 3600)),
            ["plan-ready"]
        );
    }

    #[test]
    fn a_fresh_or_session_held_worktree_is_never_offered_for_removal_but_an_old_free_one_is() {
        let now = SystemTime::now();
        let hour = std::time::Duration::from_secs(SWEEP_IDLE_FLOOR_SECS);
        let path = Path::new("/w/lead-a");
        let old = Some(now - hour * 2);
        assert!(worktree_is_idle_and_unheld(old, now, hour, path, &[]));
        // Just made: it sits at the trunk tip, so it looks delivered, and only its age keeps it.
        assert!(!worktree_is_idle_and_unheld(
            Some(now),
            now,
            hour,
            path,
            &[]
        ));
        // Unreadable activity is not idle.
        assert!(!worktree_is_idle_and_unheld(None, now, hour, path, &[]));
        // A live session with its checkout inside the worktree holds it.
        let held = [PathBuf::from("/w/lead-a/sub")];
        assert!(!worktree_is_idle_and_unheld(old, now, hour, path, &held));
        let other = [PathBuf::from("/w/lead-b")];
        assert!(worktree_is_idle_and_unheld(old, now, hour, path, &other));
    }

    // No other proof reads the activity clock of a real registration: the removal tests set its times by hand.
    #[cfg(unix)]
    #[test]
    fn repository_maintenance_and_a_status_read_are_not_use_of_a_worktree_but_staging_is() {
        let scratch = fgos_process::test_support::temp_dir()
            .join(format!("idle-clock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let (main, linked) = (scratch.join("main"), scratch.join("linked"));
        let git = |dir: &Path, args: &[&str]| {
            let done = std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(args)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(done.status.success(), "git {args:?}: {done:?}");
        };
        std::fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        git(&main, &["commit", "-q", "--allow-empty", "-m", "seed"]);
        let path = linked.to_str().unwrap();
        git(&main, &["worktree", "add", "-q", "-b", "linked", path]);
        let admin = main.join(".git/worktrees/linked");
        let old = SystemTime::now() - std::time::Duration::from_secs(8 * 86_400);
        for p in [
            linked.clone(),
            linked.join(".git"),
            admin.clone(),
            admin.join("HEAD"),
            admin.join("index"),
        ] {
            std::fs::File::open(p).unwrap().set_modified(old).unwrap();
        }
        // Both write inside the registration directory: the reflog rewrite and the index lock.
        git(&main, &["gc", "-q"]);
        git(&linked, &["status", "--porcelain"]);
        assert_eq!(worktree_last_activity(&linked), Some(old));
        std::fs::write(linked.join("work.txt"), "work\n").unwrap();
        git(&linked, &["add", "work.txt"]);
        assert!(worktree_last_activity(&linked).unwrap() > old);
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_busy_reply_is_retried_three_times_and_any_other_refusal_is_not() {
        use fgos_run_supervisor::head_client::ClientError;
        let busy = || ClientError {
            code: "busy".into(),
            detail: None,
            message: None,
        };
        let mut calls = 0;
        let out: Result<(), _> = retry_busy(BUSY_RETRIES, std::time::Duration::ZERO, || {
            calls += 1;
            Err(busy())
        });
        assert_eq!((calls, out.unwrap_err().code.as_str()), (4, "busy"));
        let mut calls = 0;
        let out = retry_busy(BUSY_RETRIES, std::time::Duration::ZERO, || {
            calls += 1;
            if calls < 3 {
                Err(busy())
            } else {
                Ok(calls)
            }
        });
        assert_eq!(out.unwrap(), 3);
        let mut calls = 0;
        let out: Result<(), _> = retry_busy(BUSY_RETRIES, std::time::Duration::ZERO, || {
            calls += 1;
            Err(ClientError {
                code: "verb-not-granted".into(),
                detail: None,
                message: None,
            })
        });
        assert_eq!(
            (calls, out.unwrap_err().code.as_str()),
            (1, "verb-not-granted")
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_confined_ticket_wait_asks_in_short_frames_until_the_ticket_settles_or_time_is_up() {
        use std::time::{Duration, Instant};

        // Case 1: running without status, then running with status, then done on the 3rd frame.
        let t0 = Instant::now();
        let clock = std::cell::Cell::new(t0);
        let mut sent = Vec::new();
        let mut replies = Vec::new();
        let mut frame = 0usize;
        let out = send_confined_with(
            crate::routing::ConfinedCall {
                verb: "ticket",
                args: json!({"id": "t1", "wait": 25.0}),
            },
            |verb, args, _prefix| {
                assert_eq!(verb, "ticket");
                sent.push(args.clone());
                frame += 1;
                match frame {
                    1 => {
                        clock.set(clock.get() + Duration::from_secs(10));
                        Ok(json!({"id": "t1", "state": "running"}))
                    }
                    2 => {
                        clock.set(clock.get() + Duration::from_secs(10));
                        Ok(json!({"id": "t1", "state": "running"}))
                    }
                    _ => {
                        clock.set(clock.get() + Duration::from_secs(2));
                        Ok(json!({"id": "t1", "state": "done"}))
                    }
                }
            },
            || clock.get(),
            |reply| replies.push(reply.clone()),
        );
        assert!(out.is_ok());
        assert_eq!(sent.len(), 3);
        assert_eq!(sent[0]["wait"].as_f64(), Some(10.0));
        assert_eq!(sent[1]["wait"].as_f64(), Some(10.0));
        assert_eq!(sent[2]["wait"].as_f64(), Some(5.0));
        assert!(sent
            .iter()
            .all(|a| a["wait"].as_f64().is_some_and(|w| w <= 10.0)));
        assert_eq!(replies, vec![json!({"id": "t1", "state": "done"})]);

        // Case 2: a wait stops once its time is up.
        let clock = std::cell::Cell::new(Instant::now());
        let mut sent = Vec::new();
        let mut replies = Vec::new();
        let out = send_confined_with(
            crate::routing::ConfinedCall {
                verb: "ticket",
                args: json!({"id": "t2", "wait": 110.0}),
            },
            |_verb, args, _prefix| {
                let w = args["wait"].as_f64().unwrap();
                assert!(w <= 10.0);
                sent.push(args.clone());
                clock.set(clock.get() + Duration::from_secs_f64(w));
                Ok(json!({"id": "t2", "state": "running"}))
            },
            || clock.get(),
            |reply| replies.push(reply.clone()),
        );
        assert!(out.is_ok());
        assert_eq!(sent.len(), 11);
        assert_eq!(replies, vec![json!({"id": "t2", "state": "running"})]);

        // Case 3: --wait 0 and the list form each send exactly one frame.
        for args in [json!({"id": "t3", "wait": 0.0}), json!({"wait": 30.0})] {
            let clock = std::cell::Cell::new(Instant::now());
            let mut sent = Vec::new();
            let mut replies = Vec::new();
            let out = send_confined_with(
                crate::routing::ConfinedCall {
                    verb: "ticket",
                    args: args.clone(),
                },
                |_verb, a, _prefix| {
                    sent.push(a.clone());
                    Ok(json!({"state": "running"}))
                },
                || clock.get(),
                |reply| replies.push(reply.clone()),
            );
            assert!(out.is_ok());
            assert_eq!(sent, vec![args]);
            assert_eq!(replies, vec![json!({"state": "running"})]);
        }
    }

    #[test]
    fn the_keepers_release_rotation_argv_only_uses_flags_session_rotate_declares() {
        let manifest: Value = serde_json::from_str(include_str!(
            "../../../../packages/host-runtime/contracts/command-manifest.json"
        ))
        .unwrap();
        let rotate = manifest["commands"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "session")
            .unwrap()["subcommands"]["rotate"]["parameters"]["properties"]
            .clone();
        let argv = release_rotate_args("lead", "x");
        assert_eq!(&argv[..3], ["session", "rotate", "lead"]);
        for flag in argv.iter().filter_map(|a| a.strip_prefix("--")) {
            assert!(
                flag == "json" || rotate.get(flag).is_some(),
                "session rotate does not declare --{flag}"
            );
        }
        assert!(argv.windows(2).any(|w| w == ["--reason", "release"]));
    }

    fn scratch_root(tag: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-stop-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_run_is_judged_from_the_unit_records_on_disk() {
        let root = scratch_root("moot-unit-run");
        let assignments = root.join(".fgos/assignments");
        let write = |name: &str, outcome: &str| {
            let dir = assignments.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            let record = json!({
                "unit": {"id": "u", "capability": "review", "plan": {"dir": "plans/p"}},
                "workflow": {"caseId": "c", "activity": "review-item"},
            });
            std::fs::write(dir.join("unit.json"), record.to_string()).unwrap();
            let summary = json!({"outcome": outcome}).to_string();
            std::fs::write(dir.join("unit-summary.json"), summary).unwrap();
        };
        write("unit-run-100-aa", "blocked");
        write("unit-run-200-bb", "pass");
        let facts = HostMootFacts {
            root: &root,
            question: |_: &str| None,
            settings: keep::Settings {
                default_action: keep::Action::WakeSupervisor,
                actions: BTreeMap::new(),
            },
            plans: std::cell::OnceCell::new(),
        };
        let run = "run_unit-run-100-aa/producer/1_01";
        let first = moot::Facts::unit_run(&facts, run).unwrap();
        assert!(!first.settled_with_result);
        assert_eq!(first.plan.as_deref(), Some("p"));
        let later = moot::Facts::later_results(&facts, run);
        assert_eq!(later.len(), 1);
        assert!(later[0].settled_with_result && later[0].workflow == first.workflow);
        assert!(moot::Facts::unit_run(&facts, "run_head-1").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The two events a plan's admission writes through the work-item door — the lead's claim, then the status —
    /// appended to the record of the clone at `root`. A fixture appends them itself: the door's own checks on those
    /// writes belong to `fgos_work_item`'s model tests, and a scratch clone here has no remote to hold a claim ref.
    fn record_plan_running(root: &std::path::Path, dir: &str, holder: &str, host: &str) {
        use fgos_work_item::model::event::{
            ArtifactClaimSet, ArtifactStatusSet, Envelope, Event, Writer,
        };
        use fgos_work_item::ItemLog;
        let envelope = |key: String| Envelope {
            writer: Writer {
                kind: Some("session".to_owned()),
                session_id: None,
                handle: holder.to_owned(),
                roles: Vec::new(),
                persona: Some("lead".to_owned()),
                pane: None,
                machine: host.to_owned(),
                author: None,
                commit: None,
            },
            base_version: String::new(),
            idempotency_key: key,
            at: "2026-12-12T00:00:00Z".to_owned(),
            claim_epoch: None,
        };
        let address = format!("plan:{dir}");
        let log =
            crate::wiring::backlog_host::StoreItemLog::open(root, "fixture").expect("a record");
        log.append(&Event::ArtifactClaimSet(ArtifactClaimSet {
            artifact: address.clone(),
            holder: holder.to_owned(),
            host: host.to_owned(),
            base: None,
            claim_ref: None,
            epoch: None,
            claim_id: None,
            deviation: None,
            envelope: envelope(format!("claim-{dir}")),
        }))
        .expect("the lead's claim recorded");
        log.append(&Event::ArtifactStatusSet(ArtifactStatusSet {
            artifact: address,
            status: "running".to_owned(),
            reason: None,
            lifts: None,
            envelope: envelope(format!("status-{dir}")),
        }))
        .expect("the plan's status recorded");
    }

    #[test]
    fn a_review_is_held_with_decides_cause_only_when_decide_says_nothing_can_bind() {
        use fgos_execution::decide::DecideAnswer;
        let answer = |mechanism: &'static str,
                      configured: bool,
                      blocked: Option<Option<String>>| DecideAnswer {
            mechanism,
            agent_type: None,
            mcp_tool: None,
            command: None,
            stale: false,
            providers: None,
            configured,
            reason_codes: vec!["seat-binding.refused".into()],
            blocked_reason: blocked,
            executor_id: None,
            binding: None,
        };
        let refused = answer(
            "unavailable",
            true,
            Some(Some(
                "all-accounts-quarantined: every account is quarantined".into(),
            )),
        );
        assert_eq!(
            unbindable_cause_of(&Ok(refused)).as_deref(),
            Some("all-accounts-quarantined: every account is quarantined")
        );
        let bare = answer("unavailable", true, None);
        assert_eq!(
            unbindable_cause_of(&Ok(bare)).as_deref(),
            Some("seat-binding.refused")
        );
        for (mechanism, configured) in [
            ("unavailable", false),
            ("in-process", true),
            ("out-of-process", true),
        ] {
            assert_eq!(
                unbindable_cause_of(&Ok(answer(mechanism, configured, None))),
                None
            );
        }
        assert_eq!(unbindable_cause_of(&Err("config-parse".into())), None);
    }

    #[test]
    fn a_gone_user_manager_has_a_fixed_episode_instant_from_the_runtime_directory() {
        use fgos_run_supervisor::controller::scope::FailureDomain;
        let gone = FailureDomain::Inherited {
            reason: "no-user-manager".into(),
        };
        let other = FailureDomain::Inherited {
            reason: "no-systemd-run".into(),
        };
        let runtime = scratch_root("user-manager-episode");
        assert_eq!(
            user_manager_episode(&gone, Some(&runtime)),
            None,
            "no systemd directory is no readable fact"
        );
        assert_eq!(user_manager_episode(&gone, None), None);
        std::fs::create_dir_all(runtime.join("systemd")).unwrap();
        let first = user_manager_episode(&gone, Some(&runtime)).expect("instant");
        assert_eq!(
            user_manager_episode(&gone, Some(&runtime)),
            Some(first),
            "the same outage reads the same instant on every tick"
        );
        assert_eq!(
            user_manager_episode(&other, Some(&runtime)),
            None,
            "only a gone manager has an episode"
        );
        let _ = std::fs::remove_dir_all(&runtime);
    }

    // The phase status facts share `fgos.plan.status` with the plan's own status; only a plan or discussion status
    // change makes a quiet tick full, so the production source's query, not the watcher, owns this filter.
    #[test]
    fn a_phase_status_fact_alone_does_not_make_the_watcher_tick_full() {
        use fgos_observe::record::store::{RecordDoor, WriteOutcome};
        use watcher::Definitions;
        fn no_payload() -> Result<PathBuf, String> {
            Err("no payload".into())
        }
        let root = scratch_root("phase-status-tick");
        let door = RecordDoor::new(
            root.clone(),
            super::super::observe_declarations::embedded_declarations(),
            None,
        );
        let line = |id: &str, change: &str, to: &str| {
            json!({
                "v": 2, "id": id, "kind": "fgos.plan.status", "ts": "2026-12-18T09:00:00Z",
                "subject": { "kind": "plan", "id": "plans/p1" },
                "attrs": { "fgos.plan.change": change, "fgos.plan.to": to },
                "basis": "derived", "origin": { "source": "fixture" }
            })
        };
        let write = |value: serde_json::Value| {
            let record = serde_json::from_value(value).unwrap();
            assert_eq!(door.write(record), WriteOutcome::Written);
        };
        let definitions = QueryDefinitions::new(root.clone(), no_payload);
        let since = fgos_host_runtime::civil_time::parse_rfc3339_millis("2026-12-18T08:00:00Z")
            .unwrap()
            / 1000;
        write(line("phase", "phase-status", "done"));
        assert!(!definitions.status_changed_since(since).unwrap());
        write(line("plan", "status", "done"));
        // The next tick builds its own definitions: one value holds the record store as it first read it.
        let definitions = QueryDefinitions::new(root.clone(), no_payload);
        assert!(definitions.status_changed_since(since).unwrap());
        let _ = std::fs::remove_dir_all(&root);
    }

    // The keeper's rules own retry semantics; this boundary proof owns the real run-door argv,
    // settlement parsing and the done record's persisted unit id.
    #[cfg(unix)]
    #[test]
    fn the_review_action_calls_an_independent_read_only_run_and_records_its_settled_unit_id() {
        use fgos_observe::RecordSource;
        use keep::Review;
        fn no_payload() -> Result<PathBuf, String> {
            Err("no payload".into())
        }
        let root = scratch_root("periodic-review");
        let brief = root.join(keep::REVIEW_BRIEF);
        std::fs::create_dir_all(brief.parent().unwrap()).unwrap();
        std::fs::write(&brief, "fixed independent review brief").unwrap();
        let review = HostReview {
            root: root.clone(),
            payload_root: no_payload,
        };
        assert_eq!(
            keep::review_run_args("fixed independent review brief"),
            [
                "run",
                "fixed independent review brief",
                "--capability",
                "review",
                "--json"
            ]
        );
        assert_eq!(action_of("start-review"), Some(keep::Action::StartReview));
        // Before settle, settled() is None
        use keep::ReviewSettlement::{Failed, Running, Settled};
        assert_eq!(review.settled(1000, false).unwrap(), Running);
        assert_eq!(
            review.settled(1000, true).unwrap(),
            Failed,
            "a run with no log past the bound failed"
        );

        // Simulate settled review output in the run's own log, with stderr lines around it:
        let log_dir = root.join(".fgos/runtime/watcher");
        std::fs::create_dir_all(&log_dir).unwrap();
        let result = json!({"data": {"outcome": "pass", "unitRunId": "review-unit-1",
            "results": [{"runResult": {"agentClaim": {"summary": "# Review\nNo actionable findings."}}}]}});
        let own_log = log_dir.join("review-1000.log");
        std::fs::write(
            &own_log,
            format!("warning: slow\n{result}\ntrailing stderr\n"),
        )
        .unwrap();
        // Another start's log never settles this one.
        std::fs::write(log_dir.join("review-2000.log"), "stderr only\n").unwrap();

        let Settled {
            unit_run_id: id, ..
        } = review.settled(1000, false).unwrap()
        else {
            panic!("the log's JSON object settles the run");
        };
        assert_eq!(id, "review-unit-1");
        assert!(own_log.exists(), "the log stays until done is recorded");

        let reports: Vec<_> = std::fs::read_dir(root.join("plans/reports"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(reports.len(), 1);
        let relative = reports[0]
            .strip_prefix(&root)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        assert!(fgos_convention::check_paths(&[relative])
            .unwrap()
            .violations
            .is_empty());
        assert_eq!(
            std::fs::read_to_string(&reports[0]).unwrap(),
            "# Review\nNo actionable findings."
        );
        review.done(1000, &id).unwrap();
        assert!(!own_log.exists(), "done removes the run's log");
        review.done(1000, &id).unwrap();
        let records = fgos_observe::record::store::RecordStoreSource
            .records(&root, &fgos_observe::Window::default())
            .unwrap();
        let done: Vec<_> = records
            .iter()
            .filter(|r| r.kind == "fgos.review.done")
            .collect();
        assert!(!done.is_empty());
        assert_eq!(done[0].subject.id, "review-unit-1");
        assert_eq!(done[0].attrs["fgos.review.unitRunId"], AttrValue::Str(id));

        // A failed outcome or missing unitRunId settles without reporting pass.
        for answer in [
            r#"{"outcome":"fail","unitRunId":"bad"}"#,
            r#"{"outcome":"pass"}"#,
            r#"{"outcome":"pass","unitRunId":"without-report"}"#,
            r#"{"outcome":"pass","unitRunId":"b","results":[{"runResult":{"agentClaim":{"status":"blocked","summary":"could not deliver"}}}]}"#,
            r#"{"outcome":"pass","unitRunId":"m","results":[{"runResult":{"agentClaim":{"summary":"```findings\nnot json\n```"}}}]}"#,
        ] {
            std::fs::write(&own_log, format!("noise\n{answer}\n")).unwrap();
            assert_eq!(review.settled(1000, false).unwrap(), Failed);
            assert!(!own_log.exists(), "a failed review removes its log");
        }

        // The claim's fenced findings block comes back as the settled review's findings.
        let listing = json!({"outcome": "pass", "unitRunId": "review-unit-2",
            "results": [{"runResult": {"agentClaim": {"summary":
                "# Review\n```findings\n[{\"subject\":\"plan-a\",\"reason\":\"stuck: x\"}]\n```"}}}]});
        std::fs::write(&own_log, format!("{listing}\n")).unwrap();
        let Settled { findings, .. } = review.settled(1000, false).unwrap() else {
            panic!("a claim with a findings block settles");
        };
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].subject, "plan-a");

        // A crash with no JSON stays running inside the bound and fails past it.
        std::fs::write(&own_log, "thread panicked\n").unwrap();
        assert_eq!(review.settled(1000, false).unwrap(), Running);
        assert!(own_log.exists());
        assert_eq!(review.settled(1000, true).unwrap(), Failed);
        assert!(!own_log.exists());
    }

    #[test]
    fn a_pretty_printed_run_answer_between_stderr_lines_is_read() {
        let pretty = serde_json::to_string_pretty(&json!({
            "contract": "fgos.v1",
            "generated_at": "2026-12-09T02:11:55Z",
            "data": {
                "outcome": "pass",
                "unitRunId": "unit-run-1796782059147-7e7e7dc5",
                "results": []
            }
        }))
        .unwrap();
        let pretty_log =
            format!("warning: noisy stderr\n{{not json\n{pretty}\ntrailing stderr line\n");
        let parsed_pretty = run_answer(&pretty_log).expect("pretty-printed answer should parse");
        assert_eq!(parsed_pretty["outcome"], "pass");
        assert_eq!(
            parsed_pretty["unitRunId"],
            "unit-run-1796782059147-7e7e7dc5"
        );

        let single_line = json!({
            "data": {
                "outcome": "pass",
                "unitRunId": "unit-run-single"
            }
        });
        let single_log = format!("stderr before\n{single_line}\nstderr after\n");
        let parsed_single = run_answer(&single_log).expect("single-line answer should parse");
        assert_eq!(parsed_single["outcome"], "pass");
        assert_eq!(parsed_single["unitRunId"], "unit-run-single");

        assert_eq!(
            run_answer("stderr only\n{\"status\": \"starting\"}\n"),
            None
        );
        assert_eq!(run_answer(""), None);
    }

    #[test]
    fn review_source_inputs_cover_open_plan_open_question_new_event_and_refused_plan() {
        let last_done = Some("2026-11-16T12:00:00.000Z");

        // 1. Open plan makes review pending
        fn plan(dir: &str, status: &str) -> Plan {
            Plan {
                dir: dir.into(),
                title: dir.to_uppercase(),
                status: status.into(),
                priority: "P1".into(),
                created: "2026-11-01".into(),
                blocked_by: vec![],
                footprint: vec![],
                source: vec![],
                lead: None,
                host: None,
                lane: None,
                halt: None,
                phases: vec![],
            }
        }
        let open_plans = vec![plan("p1", "ready")];
        let r1 = review_state_from_portfolio_and_events(last_done, &open_plans, false, None);
        assert_eq!(r1.measures["fgos.review.pending"], 1.into());

        // 2. Only done/withdrawn plans, but open question makes review pending
        let done_plans = vec![plan("p1", "done"), plan("p2", "withdrawn")];

        // A refused plan is named in one warning line, never dropped silently.
        let refused = vec![
            json!({"dir": "broken-plan", "code": "plan-not-utf8", "detail": "plan.md is not UTF-8"}),
        ];
        let warning = refused_plans_warning(&refused).expect("a warning for the refused plan");
        assert!(warning.contains("broken-plan") && warning.contains("plan-not-utf8"));
        assert_eq!(refused_plans_warning(&[]), None);
        let r2 = review_state_from_portfolio_and_events(last_done, &done_plans, true, None);
        assert_eq!(r2.measures["fgos.review.pending"], 1.into());

        // 3. Only done plans, no open question, but newer event makes review pending
        let newer_event = Some("2026-11-17T12:00:00.000Z");
        let r3 = review_state_from_portfolio_and_events(last_done, &done_plans, false, newer_event);
        assert_eq!(r3.measures["fgos.review.pending"], 1.into());

        // 4. Older event (before last_done) on quiet project does not make review pending
        let older_event = Some("2026-11-15T12:00:00.000Z");
        let r4 = review_state_from_portfolio_and_events(last_done, &done_plans, false, older_event);
        assert_eq!(r4.measures["fgos.review.pending"], 0.into());

        // 5. Completely quiet project (no open plan, no open question, no new event): pending = 0
        let r5 = review_state_from_portfolio_and_events(last_done, &done_plans, false, None);
        assert_eq!(r5.measures["fgos.review.pending"], 0.into());

        // 6. First review ever (no last_done): always pending
        let r6 = review_state_from_portfolio_and_events(None, &[], false, None);
        assert_eq!(r6.measures["fgos.review.pending"], 1.into());
    }

    fn with_placement(root: &Path, lineage: &str) {
        let dir = root.join(".fgos/runtime/session-rotation").join(lineage);
        std::fs::create_dir_all(&dir).unwrap();
        let placement = json!({"host": "terminal", "key": "k1"});
        let file = json!({"placement": placement, "runDir": "/x"});
        std::fs::write(dir.join("placement.json"), file.to_string()).unwrap();
    }

    struct SocketTable {
        bound: BTreeSet<String>,
    }

    impl fgos_run_supervisor::controller::scope::EndDeadPorts for SocketTable {
        fn dead(&self, _: &Value) -> bool {
            false
        }
        fn stop_unit(&mut self, _: &str, _: bool) -> Result<(), String> {
            Ok(())
        }
        fn signal_record(&mut self, _: &Value, _: bool) -> Result<(), String> {
            Ok(())
        }
        fn sleep(&mut self, _: u64) {}
        fn adopt(&mut self, _: &Path) -> Value {
            Value::Null
        }
        fn bound_sockets(&self) -> Option<BTreeSet<String>> {
            Some(self.bound.clone())
        }
        fn file_age_ms(&self, _: &Path) -> Option<u64> {
            Some(u64::MAX)
        }
    }

    #[test]
    fn a_live_head_whose_request_socket_is_not_bound_is_reported_dead_with_a_stable_since() {
        let scratch = scratch_root("dead-sockets");
        let root = scratch.as_path();
        let mut heads = BTreeSet::new();
        for (role, socket) in [("head:lead-a", "/s/a.sock"), ("head:lead-b", "/s/b.sock")] {
            let lineage = role.strip_prefix("head:").unwrap();
            let run_dir = root.join("runs").join(lineage);
            std::fs::create_dir_all(&run_dir).unwrap();
            std::fs::write(
                run_dir.join("envelope.json"),
                json!({"attemptId": format!("att-{lineage}"), "session": {"requestSocketPath": socket}})
                    .to_string(),
            )
            .unwrap();
            let rotation = root.join(".fgos/runtime/session-rotation").join(lineage);
            std::fs::create_dir_all(&rotation).unwrap();
            std::fs::write(
                rotation.join("placement.json"),
                json!({"placement": {"host": "terminal", "key": "k"}, "runDir": run_dir})
                    .to_string(),
            )
            .unwrap();
            heads.insert(role.to_owned());
        }
        let ports = SocketTable {
            bound: BTreeSet::from(["/s/b.sock".to_owned()]),
        };
        let first = dead_sockets_of(root, &heads, &ports);
        assert_eq!(
            first,
            vec![watcher::DeadHeadSocket {
                head: "head:lead-a".into(),
                socket: "/s/a.sock".into(),
                since: "att-lead-a".into(),
            }]
        );
        assert_eq!(dead_sockets_of(root, &heads, &ports), first);
    }

    #[test]
    fn a_live_head_whose_host_lies_in_another_release_than_the_active_one_is_listed_stranded() {
        let scratch = scratch_root("stranded-heads");
        let root = scratch.as_path();
        let hex = |c: char| c.to_string().repeat(64);
        std::fs::create_dir_all(root.join(".fgos/installation")).unwrap();
        std::fs::write(
            root.join(".fgos/installation/activation.json"),
            json!({"status": "ready", "artifactDigest": format!("sha256:{}", hex('b'))})
                .to_string(),
        )
        .unwrap();
        let mut heads = BTreeSet::new();
        for (role, host) in [
            (
                "head:lead-old",
                format!("/s/releases/sha256-{}/bin/fgos", hex('a')),
            ),
            (
                "head:lead-new",
                format!("/s/releases/sha256:{}/bin/fgos", hex('b')),
            ),
            ("head:lead-dev", "/work/target/debug/fgos".to_owned()),
        ] {
            let lineage = role.strip_prefix("head:").unwrap();
            let run_dir = root.join("runs").join(lineage);
            std::fs::create_dir_all(&run_dir).unwrap();
            std::fs::write(
                run_dir.join("envelope.json"),
                json!({"hostBin": host}).to_string(),
            )
            .unwrap();
            let rotation = root.join(".fgos/runtime/session-rotation").join(lineage);
            std::fs::create_dir_all(&rotation).unwrap();
            std::fs::write(
                rotation.join("placement.json"),
                json!({"placement": {"host": "terminal", "key": "k"}, "runDir": run_dir})
                    .to_string(),
            )
            .unwrap();
            heads.insert(role.to_owned());
        }
        assert_eq!(
            stranded_heads_of(root, &heads),
            vec![json!({
                "head": "head:lead-old",
                "release": format!("sha256:{}", hex('a')),
                "active": format!("sha256:{}", hex('b')),
            })]
        );
    }

    fn idle_pane(_: &fgos_session_host::Placement, _: &Path) -> wake::Activity {
        wake::Activity::Idle
    }

    // Invoked only as a detached child of the wiring proof below. Its release file
    // makes waiting for completion observable without running a real Unit.
    #[cfg(unix)]
    #[test]
    #[ignore = "detached subprocess fixture"]
    fn keeper_detached_run_fixture() {
        use std::io::Write;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !Path::new("release").exists() {
            assert!(std::time::Instant::now() < deadline, "fixture not released");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        writeln!(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("ended")
                .unwrap(),
            "done"
        )
        .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_keeper_wake_is_skipped_while_the_lead_waits_on_its_running_ticket() {
        use keeper::Players;
        let root = scratch_root("wake-work-running");
        assert!(std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success());
        // The wake reads the store, which needs a machine identity a fresh CI runner does not have.
        assert!(std::process::Command::new("git")
            .args(["config", "fgos.machineid", "owner-abcdef"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success());
        let host = root.join("host.sh");
        fgos_process::test_support::install_script(&host, b"#!/bin/sh\necho \"$*\" >> calls\n");
        let tickets = root.join(".fgos/runtime/head-tickets/lead-busy");
        std::fs::create_dir_all(&tickets).unwrap();
        std::fs::write(tickets.join("a.json"), r#"{"state":"running"}"#).unwrap();
        let started = RefCell::new(BTreeSet::new());
        let players = KeeperPlayers {
            root: root.clone(),
            started: &started,
            host,
            lead_claims: Cell::new(0),
            planner_claims: Cell::new(0),
            discovery_claims: Cell::new(0),
            seamed: &RefCell::new(BTreeSet::new()),
            offered: &RefCell::default(),
            starts: BTreeMap::new(),
            rounds: BTreeMap::new(),
            cases: OnceCell::new(),
            budget_plans: OnceCell::new(),
            budget_waiting: OnceCell::new(),
            hold_facts: OnceCell::new(),
        };
        players
            .wake(
                &keeper::Decision {
                    item: "case-busy".into(),
                    step: "lead".into(),
                    action: keeper::Action::Wake,
                    reason: "actor-live".into(),
                },
                &keeper::Need {
                    kind: keeper::NeedKind::Role,
                    reference: "head:lead-busy".into(),
                    max_rounds: None,
                },
            )
            .unwrap();
        assert!(!root.join("calls").exists(), "no mail to a waiting lead");
    }

    #[cfg(unix)]
    #[test]
    fn keeper_source_facts_reach_the_host_doors_without_restarting_a_pending_head() {
        use keeper::{Players, Snapshot};
        use sources::Heads;
        let root = scratch_root("keeper-doors");
        let host = root.join("host.mjs");
        fgos_process::test_support::install_script(&host, b"#!/usr/bin/env node\nimport fs from 'node:fs'; fs.appendFileSync('calls.jsonl', JSON.stringify(process.argv.slice(2))+'\\n');\n");
        let started = RefCell::new(BTreeSet::from(["head:lead-pending".into()]));
        let players = KeeperPlayers {
            root: root.clone(),
            started: &started,
            host,
            lead_claims: Cell::new(0),
            planner_claims: Cell::new(0),
            discovery_claims: Cell::new(0),
            seamed: &RefCell::new(BTreeSet::new()),
            offered: &RefCell::default(),
            starts: BTreeMap::new(),
            rounds: BTreeMap::new(),
            cases: OnceCell::new(),
            budget_plans: OnceCell::new(),
            budget_waiting: OnceCell::new(),
            hold_facts: OnceCell::new(),
        };
        assert_eq!(
            players.state("head:lead-pending"),
            keeper::ActorState::Unknown
        );
        let pending_actor = keeper::Record {
            item: "case-pending".into(),
            step: "lead".into(),
            needs: Some(keeper::Need {
                kind: keeper::NeedKind::Actor,
                reference: "head:lead-pending".into(),
                max_rounds: None,
            }),
            waiting_on: None,
            hold: None,
            outcome: None,
            reason: None,
        };
        assert_eq!(
            sources::Resolver::actor(&players, &pending_actor),
            keeper::ActorState::Unknown
        );
        // Admission's occupied slots and this snapshot's candidate claims share the same cap.
        assert_eq!(players.claim_lead_slot(3, 4), None);
        assert_eq!(players.claim_lead_slot(3, 4).as_deref(), Some("lead-cap"));
        players.lead_claims.set(0);
        assert_eq!(players.claim_lead_slot(4, 4).as_deref(), Some("lead-cap"));
        assert_eq!(players.lead_claims.get(), 0);
        assert_eq!(players.claim_planner_slot(1, 1, 4), None);
        assert_eq!(
            players.claim_planner_slot(1, 1, 4).as_deref(),
            Some("at-cap")
        );
        players.planner_claims.set(0);
        assert_eq!(
            players.claim_planner_slot(2, 2, 4).as_deref(),
            Some("at-cap")
        );
        // What the planner cap leaves out still fills `maxLeads`.
        assert_eq!(
            players.claim_planner_slot(0, 2, 2).as_deref(),
            Some("at-cap")
        );
        assert_eq!(players.planner_claims.get(), 0);
        assert_eq!(players.claim_planner_slot(0, 2, 3), None);
        assert!(head_target("head:../lead-escape").is_none());
        let dir = root.join(".fgos/runtime/session-rotation/lead-sleeping");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("placement.json"),
            r#"{"retiredReason":"sleep","wakeAt":"2026-12-01T09:00:00Z"}"#,
        )
        .unwrap();
        assert_eq!(
            players.sleep_until("head:lead-sleeping").as_deref(),
            Some("2026-12-01T09:00:00Z")
        );
        let before = std::time::Instant::now();
        // current_exe is the test harness here: run a waiting fixture through the
        // same detached door, not the synchronous command's injected executable.
        for _ in 0..2 {
            players
                .start_run(&[
                    "--ignored".into(),
                    "--exact".into(),
                    "wiring::supervision::tests::keeper_detached_run_fixture".into(),
                ])
                .unwrap();
        }
        std::fs::write(root.join("release"), "").unwrap();
        assert!(
            before.elapsed() < std::time::Duration::from_secs(2),
            "starts waited for Unit completion"
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::fs::read_to_string(root.join("ended"))
            .unwrap_or_default()
            .lines()
            .count()
            < 2
        {
            assert!(
                std::time::Instant::now() < deadline,
                "detached runs did not finish"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        players
            .wake(
                &keeper::Decision {
                    item: "case-pending".into(),
                    step: "lead".into(),
                    action: keeper::Action::Wake,
                    reason: "actor-live".into(),
                },
                &keeper::Need {
                    kind: keeper::NeedKind::Actor,
                    reference: "head:lead-pending".into(),
                    max_rounds: None,
                },
            )
            .unwrap();
        let calls = std::fs::read_to_string(root.join("calls.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<Vec<String>>(line).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0][0..2], ["mailbox", "send"]);
        assert!(calls[0].iter().any(|a| a == "--wake"));
        // The production snapshot implements the existing keeper seam, not a second scheduler.
        let _: &dyn Snapshot = &KeeperSnapshot {
            root,
            history: &KeeperHistory {
                root: PathBuf::new(),
            },
            started: &started,
            read: RefCell::new(Vec::new()),
            seamed: RefCell::new(BTreeSet::new()),
            offered: RefCell::default(),
            plans: RefCell::new(Vec::new()),
        };
    }

    #[test]
    fn a_command_whose_runner_is_gone_or_never_came_is_closed_and_raised() {
        struct Sink(RefCell<Vec<String>>);
        impl keeper::Raise for Sink {
            fn raise(&self, decision: &keeper::Decision, _: i64) -> Result<(), String> {
                self.0.borrow_mut().push(decision.item.clone());
                Ok(())
            }
        }
        let root = scratch_root("fleet-tickets");
        let tickets = root.join(".fgos/runtime/head-tickets/fleet-m1");
        std::fs::create_dir_all(&tickets).unwrap();
        let write = |name: &str, runner: Value, started: &str| {
            let ticket = json!({"id": name, "verb": "fleet-command session start", "state": "running",
                "runner": runner, "startedAt": started, "fleet": {}});
            std::fs::write(tickets.join(name), ticket.to_string()).unwrap();
        };
        let state_of = |name: &str| {
            let text = std::fs::read_to_string(tickets.join(name)).unwrap();
            serde_json::from_str::<Value>(&text).unwrap()["state"].clone()
        };
        write("dead.json", json!({"mark": "dead"}), "2026-01-01T00:00:00Z");
        write("never.json", Value::Null, "2026-01-01T00:00:00Z");
        let now = fgos_identity::text::iso_utc_now();
        write("starting.json", Value::Null, &now);
        let sink = Sink(RefCell::default());
        // A test running beside this one can hold a forked copy of the folder lock for an instant; the keeper then
        // leaves that ticket for its next look, so the proof looks again.
        for _ in 0..50 {
            close_dead_runner_tickets(&root, &sink, &|runner| runner["mark"] == "dead");
            if state_of("dead.json") == "failed" && state_of("never.json") == "failed" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(state_of("dead.json"), "failed");
        assert_eq!(state_of("never.json"), "failed");
        assert_eq!(state_of("starting.json"), "running");
        let raised = sink.0.into_inner();
        assert_eq!(raised.len(), 2, "{raised:?}");
        assert!(
            raised.iter().all(|item| item.contains("head:fleet-m1")),
            "{raised:?}"
        );
    }

    #[test]
    fn a_dead_runner_closes_its_running_ticket_and_the_head_stops_looking_busy() {
        struct Sink;
        impl keeper::Raise for Sink {
            fn raise(&self, _: &keeper::Decision, _: i64) -> Result<(), String> {
                panic!("no failure is expected");
            }
        }
        let root = scratch_root("dead-tickets");
        with_placement(&root, "lead-x");
        let tickets = root.join(".fgos/runtime/head-tickets/lead-x");
        std::fs::create_dir_all(&tickets).unwrap();
        let write = |name: &str, runner: Value| {
            std::fs::write(
                tickets.join(name),
                json!({"id": name, "verb": "run", "state": "running", "runner": runner})
                    .to_string(),
            )
            .unwrap();
        };
        let state_of = |name: &str| {
            let text = std::fs::read_to_string(tickets.join(name)).unwrap();
            serde_json::from_str::<Value>(&text).unwrap()
        };
        write("dead.json", json!({"pid": 1, "mark": "dead"}));
        write("alive.json", json!({"pid": 2, "mark": "alive"}));
        write("unrecorded.json", Value::Null);
        write("unjudged.json", json!({"pid": 4, "mark": "unjudged"}));
        // A ticketed pack verb whose supervisor died with its step still running: no later reader looks at a settled
        // ticket, so the keeper is the one to stop the step and remove its TMPDIR.
        #[cfg(target_os = "linux")]
        let (step, tmp) = {
            use fgos_process::{facts, ProcId};
            use std::io::BufRead;
            use std::os::unix::process::CommandExt;
            let mut command = std::process::Command::new("sh");
            command
                .args(["-c", "sleep 300 >/dev/null 2>&1 & echo $!; exec sleep 300"])
                .stdout(std::process::Stdio::piped());
            // SAFETY: setsid is async-signal-safe.
            unsafe {
                command.pre_exec(|| {
                    libc::setsid();
                    Ok(())
                });
            }
            let mut leader = command.spawn().unwrap();
            let mut line = String::new();
            std::io::BufReader::new(leader.stdout.take().unwrap())
                .read_line(&mut line)
                .unwrap();
            let step = ProcId(line.trim().parse().unwrap());
            let mut runner = facts::identity_of(ProcId(leader.id()))
                .unwrap()
                .to_record()
                .to_json();
            runner["mark"] = json!("dead");
            leader.kill().unwrap();
            leader.wait().unwrap();
            // SAFETY: getuid has no failure mode.
            let tmp = PathBuf::from(format!("/var/tmp/fgos-v-{}", unsafe { libc::getuid() }))
                .join(format!("k{}", std::process::id()));
            std::fs::create_dir_all(&tmp).unwrap();
            std::fs::write(
                tickets.join("gate.json"),
                json!({"id": "gate", "verb": "demo verify", "state": "running", "runner": runner,
                       "gate": true, "tmpDir": tmp})
                .to_string(),
            )
            .unwrap();
            (step, tmp)
        };
        let judge = |runner: &Value| runner["mark"] == "dead";
        close_dead_runner_tickets(&root, &Sink, &judge);
        let dead = state_of("dead.json");
        assert_eq!(
            (dead["state"].as_str(), dead["code"].as_str()),
            (Some("failed"), Some("runner-gone"))
        );
        assert_eq!(
            dead["message"],
            "the runner of this ticket is gone; it never settled the ticket"
        );
        #[cfg(target_os = "linux")]
        {
            assert_eq!(state_of("gate.json")["code"], "runner-gone");
            assert!(!tmp.exists(), "the step's TMPDIR stayed");
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while fgos_process::facts::relation_of(step).is_some_and(|r| !r.is_gone()) {
                assert!(
                    std::time::Instant::now() < deadline,
                    "the orphaned step still runs"
                );
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        for stays in ["alive.json", "unrecorded.json", "unjudged.json"] {
            assert_eq!(state_of(stays)["state"], "running", "{stays}");
        }
        assert_eq!(
            head_activity(&root, "lead-x", idle_pane),
            wake::Activity::Busy
        );
        for stays in ["alive.json", "unrecorded.json", "unjudged.json"] {
            std::fs::remove_file(tickets.join(stays)).unwrap();
        }
        assert_eq!(
            head_activity(&root, "lead-x", idle_pane),
            wake::Activity::Idle
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // The dead-runner proof above has runners to judge; a command cut off before it had its record or a runner has
    // only its age, and nobody else waits for it.
    #[cfg(unix)]
    #[test]
    fn a_command_ticket_left_as_first_written_is_closed_and_raised() {
        struct Seen(RefCell<usize>);
        impl keeper::Raise for Seen {
            fn raise(&self, _: &keeper::Decision, _: i64) -> Result<(), String> {
                *self.0.borrow_mut() += 1;
                Ok(())
            }
        }
        let root = scratch_root("command-left");
        let (file, _) = fgos_run_supervisor::head_ticket::create(
            &root,
            "head:fleet-m-other",
            "c-1",
            "fleet-command session start",
            &["session".to_owned(), "start".to_owned()],
            "/bin/fgos",
            "2026-01-01T00:00:00Z",
        )
        .unwrap_or_else(|r| panic!("{}", r.message));
        let raised = Seen(RefCell::new(0));
        close_dead_runner_tickets(&root, &raised, &|_| false);
        let ticket = fgos_run_supervisor::head_ticket::read_file(&file).unwrap();
        assert_eq!(
            (ticket["state"].as_str(), ticket["code"].as_str()),
            (Some("failed"), Some("runner-gone"))
        );
        assert_eq!(*raised.0.borrow(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_running_request_ticket_makes_the_head_busy_whatever_its_pane_says() {
        let root = scratch_root("busy");
        with_placement(&root, "supervisor-x");
        let tickets = root.join(".fgos/runtime/head-tickets/supervisor-x");
        std::fs::create_dir_all(&tickets).unwrap();
        std::fs::write(tickets.join("a.json"), r#"{"state":"done"}"#).unwrap();
        std::fs::write(tickets.join("b.json"), r#"{"state":"running"}"#).unwrap();
        assert_eq!(
            head_activity(&root, "supervisor-x", idle_pane),
            wake::Activity::Busy
        );
    }

    #[test]
    fn the_log_a_settled_ticket_leaves_does_not_hide_that_its_head_is_idle() {
        let root = scratch_root("ticket-log");
        with_placement(&root, "supervisor-x");
        let tickets = root.join(".fgos/runtime/head-tickets/supervisor-x");
        std::fs::create_dir_all(&tickets).unwrap();
        std::fs::write(tickets.join("a.json"), r#"{"state":"done"}"#).unwrap();
        std::fs::write(tickets.join("a.log"), "running 3 tests\n").unwrap();
        assert_eq!(
            head_activity(&root, "supervisor-x", idle_pane),
            wake::Activity::Idle
        );
    }

    #[test]
    fn a_pane_showing_the_dead_login_wording_is_logged_out_and_a_quiet_pane_is_not() {
        assert!(screen_shows_dead_login(
            "earlier output\nNot logged in \u{b7} Please run /login\n> \n"
        ));
        assert!(!screen_shows_dead_login("> \n  esc to interrupt\n"));
        assert!(!screen_shows_dead_login(""));
    }

    const GIT_AUTH_SCREEN: &str =
        "$ git push\nfatal: Authentication failed for 'https://example.test/r.git'\n> \n";
    const QUOTED_LOGIN_SCREEN: &str = "\u{23fa} Bash(grep login log)\n  \u{23bf}  \"Not logged in \u{b7} Please run /login\"\n> \n";
    const REAL_LOGIN_SCREEN: &str = "\u{23fa} done\nNot logged in \u{b7} Please run /login\n> \n";

    #[test]
    fn git_auth_error_and_quoted_login_text_are_not_the_cli_login_notice() {
        assert!(!screen_shows_dead_login(GIT_AUTH_SCREEN));
        assert!(!screen_shows_dead_login(QUOTED_LOGIN_SCREEN));
        assert!(screen_shows_dead_login(REAL_LOGIN_SCREEN));
    }

    #[test]
    fn session_read_names_each_activity_the_wake_classifier_can_answer() {
        assert_eq!(activity_word(&wake::Activity::Idle), "idle");
        assert_eq!(activity_word(&wake::Activity::Busy), "busy");
        assert_eq!(activity_word(&wake::Activity::LoggedOut), "logged-out");
        assert_eq!(activity_word(&wake::Activity::Unknown), "unknown");
    }

    #[test]
    fn a_working_pane_is_never_logged_out_whatever_its_screen_shows() {
        for screen in [GIT_AUTH_SCREEN, QUOTED_LOGIN_SCREEN, REAL_LOGIN_SCREEN] {
            let seen = classify_pane(true, Some("working"), || {
                panic!("a working pane's screen is not read")
            });
            assert_eq!(seen, wake::Activity::Busy, "{screen}");
        }
    }

    #[test]
    fn only_an_idle_pane_with_the_login_notice_is_logged_out() {
        let read = |s: &'static str| move || Some(s.to_owned());
        assert_eq!(
            classify_pane(true, Some("idle"), read(REAL_LOGIN_SCREEN)),
            wake::Activity::LoggedOut
        );
        assert_eq!(
            classify_pane(true, Some("idle"), read(GIT_AUTH_SCREEN)),
            wake::Activity::Idle
        );
        assert_eq!(
            classify_pane(true, Some("idle"), read(QUOTED_LOGIN_SCREEN)),
            wake::Activity::Idle
        );
        assert_eq!(
            classify_pane(false, Some("idle"), read(REAL_LOGIN_SCREEN)),
            wake::Activity::Unknown
        );
    }

    #[test]
    fn an_unreadable_ticket_directory_is_unknown_never_idle() {
        let root = scratch_root("tickets");
        with_placement(&root, "supervisor-x");
        let tickets = root.join(".fgos/runtime/head-tickets");
        std::fs::create_dir_all(&tickets).unwrap();
        // A file where the directory should be: reading it fails with something other than not-found.
        std::fs::write(tickets.join("supervisor-x"), "").unwrap();
        assert_eq!(
            head_activity(&root, "supervisor-x", idle_pane),
            wake::Activity::Unknown
        );
    }

    #[test]
    fn a_missing_placement_is_unknown_never_idle() {
        let root = scratch_root("noplacement");
        assert_eq!(
            head_activity(&root, "supervisor-x", idle_pane),
            wake::Activity::Unknown
        );
    }

    #[test]
    fn a_short_role_lead_is_stopped_by_role_and_a_head_lead_by_persona_and_name() {
        assert_eq!(
            stop_argv("lead", "lead:S1"),
            ["session", "stop", "--role", "lead:S1", "--json"]
        );
        assert_eq!(
            stop_argv("lead", "demo-x"),
            ["session", "stop", "lead", "--name", "demo-x", "--json"]
        );
    }

    #[test]
    fn a_sleep_stop_names_the_plan_by_its_repo_relative_path() {
        assert_eq!(
            sleep_argv(
                "lead",
                "demo-x",
                "2026-12-01T09:00:00Z",
                Some("261129-0719-p")
            ),
            [
                "session",
                "stop",
                "lead",
                "--name",
                "demo-x",
                "--reason",
                "sleep",
                "--wake-at",
                "2026-12-01T09:00:00Z",
                "--plan",
                "plans/261129-0719-p",
                "--json"
            ]
        );
        assert!(!sleep_argv("lead", "demo-x", "2026-12-01T09:00:00Z", None)
            .contains(&"--plan".to_owned()));
    }

    #[test]
    fn a_short_role_nobody_holds_is_unknown_never_idle() {
        let activity = short_role_activity(
            Path::new("/nonexistent-root"),
            "lead:NOBODY-HOLDS-THIS",
            |_, _| wake::Activity::Idle,
        );
        assert_eq!(activity, wake::Activity::Unknown);
    }

    #[test]
    fn a_gone_pane_or_an_unrecognised_agent_status_is_unknown() {
        assert_eq!(pane_activity(false, Some("idle")), wake::Activity::Unknown);
        assert_eq!(pane_activity(true, None), wake::Activity::Unknown);
        assert_eq!(pane_activity(true, Some("done")), wake::Activity::Unknown);
        assert_eq!(pane_activity(true, Some("working")), wake::Activity::Busy);
    }

    #[test]
    fn an_idle_pane_with_no_running_ticket_is_idle() {
        let root = scratch_root("idle");
        with_placement(&root, "supervisor-x");
        assert_eq!(
            head_activity(&root, "supervisor-x", |_, _| pane_activity(
                true,
                Some("idle")
            )),
            wake::Activity::Idle
        );
    }

    #[test]
    fn the_plans_answer_names_only_the_first_unreadable_plans() {
        let many: Vec<Value> = (0..25).map(|n| json!({"dir": format!("p{n}")})).collect();
        let shown = shown_unreadable(many);
        assert_eq!(shown.len(), UNREADABLE_SHOWN);
        assert_eq!(shown[0]["dir"], "p0");
    }

    #[test]
    fn a_definition_answer_maps_to_one_row_per_group_with_the_readme_precedence() {
        let answer = json!({"definitions": [
            {"name": "lane-freed", "row": {"kind": "lane-freed", "reason": "r", "nextCommand": "n"},
             "rows": [
                {"group": {"origin.host": "h1", "subject.id": "s"}, "aggs": {"max:end": "2026-01-01T00:00:00Z", "max:ts": "2025-01-01T00:00:00Z"}},
                {"group": {"subject.id": "plans/x"}, "aggs": {"min:ts": "2026-02-01T00:00:00Z", "max:ts": "2026-03-01T00:00:00Z"}},
                {"group": {"subject.id": "plans/y"}, "insufficient": true, "aggs": {}}
             ]},
            {"name": "broken", "unmeasured": "records-missing"},
            {"name": "no-template", "rows": [{"group": {"subject.id": "z"}, "aggs": {}}]},
            {"name": "main-notes-outrun-code",
             "row": {"kind": "main-notes-outrun-code", "nextCommand": "n",
                     "reason": "main took {count} commits: {sum:fgos.main.commit.note} notes, {sum:fgos.main.commit.gone} gone"},
             "rows": [
                {"group": {"subject.id": "branch:main"}, "bucket": "2026-04-01T03:00:00Z",
                 "aggs": {"count": 21, "min:ts": "2026-04-01T03:20:00Z", "sum:fgos.main.commit.note": 18}},
                {"group": {"subject.id": "branch:main"}, "bucket": "2026-04-01T04:00:00Z",
                 "aggs": {"count": 14, "min:ts": "2026-04-01T04:05:00Z"}}
             ]}
        ]});
        let rows = rows_of(&answer).unwrap();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].subject.as_deref(), Some("h1"));
        assert_eq!(rows[0].ts.as_deref(), Some("2026-01-01T00:00:00Z"));
        assert_eq!(rows[1].subject.as_deref(), Some("plans/x"));
        assert_eq!(rows[1].ts.as_deref(), Some("2026-02-01T00:00:00Z"));
        assert!(rows[2].unmeasured && rows[2].kind == "broken");
        // A bucketed row takes the bucket start as its instant, ahead of the aggregate instants, and its reason
        // names the counts the aggregates hold; an aggregate the row does not carry leaves its placeholder as written.
        assert_eq!(rows[3].ts.as_deref(), Some("2026-04-01T03:00:00Z"));
        assert_eq!(
            rows[3].reason,
            "main took 21 commits: 18 notes, {sum:fgos.main.commit.gone} gone"
        );
        assert_eq!(rows[4].ts.as_deref(), Some("2026-04-01T04:00:00Z"));
        assert_eq!(
            rows[4].reason,
            "main took 14 commits: {sum:fgos.main.commit.note} notes, {sum:fgos.main.commit.gone} gone"
        );
    }

    #[test]
    fn worktree_removal_refusal_code_maps_refusals_to_short_machine_codes() {
        let git_dirty = CategorisedRefusal::unexpected("worktree-dirty-preserved");
        assert_eq!(
            worktree_removal_refusal_code(&git_dirty),
            "worktree-dirty-preserved"
        );

        let git_unproven = CategorisedRefusal::unexpected("worktree-delivery-unproven");
        assert_eq!(
            worktree_removal_refusal_code(&git_unproven),
            "worktree-delivery-unproven"
        );

        let with_detail = CategorisedRefusal::unexpected(
            "worktree-delivery-unproven: tip abc (tree def) is not an ancestor of main",
        );
        assert_eq!(
            worktree_removal_refusal_code(&with_detail),
            "worktree-delivery-unproven"
        );

        let lock = CategorisedRefusal::new("lock-timeout", "admin lock held by pid 123");
        assert_eq!(worktree_removal_refusal_code(&lock), "lock-timeout");

        let validation = CategorisedRefusal::new("validation", "something is invalid");
        assert_eq!(worktree_removal_refusal_code(&validation), "validation");

        let unexpected_sentence = CategorisedRefusal::unexpected(
            "worktree remove: --delivered-to target does not name an existing branch",
        );
        assert_eq!(
            worktree_removal_refusal_code(&unexpected_sentence),
            "unexpected"
        );

        let io_error = CategorisedRefusal::unexpected(
            "setting aside .env: No such file or directory (os error 2)",
        );
        assert_eq!(worktree_removal_refusal_code(&io_error), "unexpected");
    }

    fn record_phase_parked(
        root: &std::path::Path,
        dir: &str,
        phase: &str,
        reason: &str,
        lifts: &str,
    ) {
        use fgos_work_item::model::event::{ArtifactStatusSet, Envelope, Event, Writer};
        use fgos_work_item::ItemLog;
        let log =
            crate::wiring::backlog_host::StoreItemLog::open(root, "fixture").expect("a record");
        log.append(&Event::ArtifactStatusSet(ArtifactStatusSet {
            artifact: format!("plan:{dir}#phase-{phase}"),
            status: "parked".to_owned(),
            reason: Some(reason.to_owned()),
            lifts: Some(lifts.to_owned()),
            envelope: Envelope {
                writer: Writer {
                    kind: Some("session".to_owned()),
                    session_id: None,
                    handle: "head:lead-project-parked".to_owned(),
                    roles: Vec::new(),
                    persona: Some("lead".to_owned()),
                    pane: None,
                    machine: "m1".to_owned(),
                    author: None,
                    commit: None,
                },
                base_version: String::new(),
                idempotency_key: format!("park-{dir}-{phase}"),
                at: "2026-12-12T00:00:00Z".to_owned(),
                claim_epoch: None,
            },
        }))
        .expect("the phase's park recorded");
    }

    // Why no existing test proves it: the keeper's own run shows which phases lift, never what reading them costs.
    // The counting composer stands where `main` installs the board survey.
    #[test]
    fn judging_waits_on_rows_reads_the_record_once_and_composes_no_placement() {
        use super::super::backlog_host::{install_placement, Placement};
        thread_local!(static ASKED: Cell<u32> = const { Cell::new(0) });
        install_placement(Placement {
            concerns: |_, _, _| {
                ASKED.set(ASKED.get() + 1);
                true
            },
            words: |_, _| {
                ASKED.set(ASKED.get() + 1);
                None
            },
        });
        let root = scratch_root("lift-facts");
        let git = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(git.success());
        let fence = root.join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        let tombstone = json!({"at": "fixture", "v": 1, "lock": "activation", "by": "fgos git"});
        std::fs::write(fence.join("TOMBSTONE"), format!("{tombstone}\n")).unwrap();
        // A phase's status stands in for a row's: both are one lookup in the folded record.
        record_phase_parked(&root, "260101-0000-a", "1", "waits", "p-aaaaaaaaaa");

        let reads = Cell::new(0);
        let facts = HostLiftFacts {
            question: |_: &str| None,
            record: || {
                reads.set(reads.get() + 1);
                super::super::backlog_host::view(&root, "backlog-reader").ok()
            },
            view: OnceCell::new(),
        };
        assert_eq!(reads.get(), 0, "no row asked, no read");
        for _ in 0..8 {
            assert!(!park::LiftFacts::row_done(&facts, "p-aaaaaaaaaa"));
        }
        assert_eq!(reads.get(), 1);

        let record = DoorRecord::reader(&root);
        let phase = "plan:260101-0000-a#phase-1";
        let status = portfolio::ArtifactRecord::item_status(&record, phase).unwrap();
        assert_eq!(status.as_deref(), Some("parked"));
        let unknown = portfolio::ArtifactRecord::item_status(&record, "p-aaaaaaaaaa").unwrap();
        assert_eq!(unknown, None);
        assert_eq!(ASKED.get(), 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    // A park is a fact of the record only: the phase file says nothing, and the verb's JSON still depends on it.
    #[test]
    fn the_host_plan_reader_reports_a_parked_phases_reason_and_lifter_from_the_record_with_no_line_in_its_file(
    ) {
        let root = scratch_root("parked-reader");
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
        };
        git(&["init", "-q"]);
        // The record this fixture reads is the clone's own: its machine id is the clone's config, as `fgos init`
        // writes it, so the reader opens the store from the clone and never from the ambient machine state root.
        git(&["config", "fgos.machineid", "m1"]);
        // The store keeps its locks in an owner-only directory; a scratch clone has none, so the fixture makes one.
        let locks = root.join(".git/fgos/events/locks");
        std::fs::create_dir_all(&locks).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&locks, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let dir = root.join("plans/p-parked");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("plan.md"),
            "---\ntitle: t\nstatus: running\npriority: P2\ncreated: 2026-11-01\nlead: head:lead-project-parked\nhost: m1\nfootprint:\n  - x/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | [a](phase-01.md) | - | `x/` | 1 | parked |\n",
        )
        .unwrap();
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "plan"]);
        // A plan's status, lead and host come from the work-item record, not from its file, so the record holds the
        // plan the file describes: `running`, claimed by the lead whose parked phase it reports.
        record_plan_running(&root, "p-parked", "head:lead-project-parked", "m1");
        record_phase_parked(&root, "p-parked", "1", "waits on the owner", "q-abc123");
        let (plans, refusals) = HostPortfolio { root: root.clone() }
            .read_with_refusals()
            .unwrap();
        assert!(refusals.is_empty(), "{refusals:?}");
        let parked = plans[0].phases[0]
            .parked
            .as_ref()
            .expect("park read from the record");
        assert_eq!(parked.reason, "waits on the owner");
        assert_eq!(parked.lifts, "q-abc123");
        let _ = std::fs::remove_dir_all(&root);
    }

    // No other test reads which of the refused plans the wake is told to judge.
    #[test]
    fn only_a_refused_plan_the_record_holds_ready_needs_admission_judgement() {
        let root = scratch_root("refused-judgement");
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
        };
        git(&["init", "-q"]);
        git(&["config", "fgos.machineid", "m1"]);
        let locks = root.join(".git/fgos/events/locks");
        std::fs::create_dir_all(&locks).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&locks, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        // Two ways a plan is refused (its text cannot be read, its contract is broken), each once for a plan the
        // record holds ready and once for one it does not; the files claim the opposite of the record.
        let oversize = "x".repeat(300 * 1024);
        for (dir, text) in [
            (
                "p-ready-broken",
                "---\nstatus: draft\nfootprint: invalid\n---\n",
            ),
            (
                "p-running-broken",
                "---\nstatus: ready\nfootprint: invalid\n---\n",
            ),
            ("p-ready-unreadable", oversize.as_str()),
            ("p-running-unreadable", oversize.as_str()),
        ] {
            let path = root.join("plans").join(dir);
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("plan.md"), text).unwrap();
        }
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "plans"]);
        for (dir, status) in [
            ("p-ready-broken", "ready"),
            ("p-running-broken", "running"),
            ("p-ready-unreadable", "ready"),
            ("p-running-unreadable", "running"),
        ] {
            record_plan_status(&root, dir, status);
        }
        let (plans, refused, judgement) =
            wake::Portfolio::read_all(&HostPortfolio { root: root.clone() }).unwrap();
        assert!(plans.is_empty(), "{plans:?}");
        assert_eq!(refused.len(), 4, "{refused:?}");
        assert_eq!(judgement, ["p-ready-broken", "p-ready-unreadable"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn record_plan_status(root: &std::path::Path, dir: &str, status: &str) {
        use fgos_work_item::model::event::{ArtifactStatusSet, Envelope, Event, Writer};
        use fgos_work_item::ItemLog;
        let log =
            crate::wiring::backlog_host::StoreItemLog::open(root, "fixture").expect("a record");
        log.append(&Event::ArtifactStatusSet(ArtifactStatusSet {
            artifact: format!("plan:{dir}"),
            status: status.to_owned(),
            reason: None,
            lifts: None,
            envelope: Envelope {
                writer: Writer {
                    kind: Some("session".to_owned()),
                    session_id: None,
                    handle: "fixture".to_owned(),
                    roles: Vec::new(),
                    persona: None,
                    pane: None,
                    machine: "m1".to_owned(),
                    author: None,
                    commit: None,
                },
                base_version: String::new(),
                idempotency_key: format!("status-{dir}"),
                at: "2026-12-12T00:00:00Z".to_owned(),
                claim_epoch: None,
            },
        }))
        .expect("the plan's status recorded");
    }

    // Head tickets are written by the head request socket, which exists on Unix only (named gap: backlog row
    // p-sxjkhfvguz).
    #[cfg(unix)]
    #[test]
    fn done_is_refused_naming_the_ticket_only_while_the_heads_own_release_run_lives_with_its_lock_held(
    ) {
        use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS};
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-done-release-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(".fgos/runtime/head-tickets/lead-x");
        std::fs::create_dir_all(&dir).unwrap();
        let role = Some("head:lead-x");
        assert!(refuse_done_while_release_runs(&root, role).is_ok());
        let runner = fgos_process::facts::self_identity()
            .expect("own identity")
            .to_record()
            .to_json();
        let file = dir.join("rel-1.json");
        let ticket = |state: &str, runner: &Value| json!({"id": "rel-1", "verb": "release run", "state": state, "runner": runner});
        std::fs::write(&file, ticket("running", &runner).to_string()).unwrap();

        // A running ticket whose release lock is free is no run: it does not hold done.
        assert!(refuse_done_while_release_runs(&root, role).is_ok());

        // The lock a run holds for its whole life makes the ticket a run.
        let lock_dir = root.join(".fgos/runtime/release");
        std::fs::create_dir_all(&lock_dir).unwrap();
        let resource = Resource::new("release-run", lock_dir.join("lock"));
        let Acquire::Acquired(held) = acquire(&resource, Mode::Ex, Wait::Try, DEFAULT_KILL_WAIT_MS)
        else {
            panic!("the release lock should be free");
        };
        let refusal = refuse_done_while_release_runs(&root, role).unwrap_err();
        assert!(refusal.message.contains("rel-1"), "{}", refusal.message);
        assert!(
            refusal.message.contains("[release-run-running]"),
            "{}",
            refusal.message
        );

        // Another head's folder and a caller that is no head are never held by it.
        assert!(refuse_done_while_release_runs(&root, Some("head:lead-y")).is_ok());
        assert!(refuse_done_while_release_runs(&root, None).is_ok());

        // A dead runner's ticket is the reaper's to settle, never a reason to wait.
        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let dead = fgos_process::facts::identity_of(fgos_process::ProcId(child.id()))
            .expect("child identity")
            .to_record()
            .to_json();
        let _ = child.kill();
        let _ = child.wait();
        std::fs::write(&file, ticket("running", &dead).to_string()).unwrap();
        assert!(refuse_done_while_release_runs(&root, role).is_ok());

        // A settled ticket never holds done.
        std::fs::write(&file, ticket("done", &runner).to_string()).unwrap();
        assert!(refuse_done_while_release_runs(&root, role).is_ok());
        drop(held);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn keeper_players_answered_treats_defaulted_as_answered_and_open_as_not_answered() {
        use fgos_questions::record::{
            Asked, Asker, Defaulted, Parts, QuestionOption, Ref, Scope, ASKED, DEFAULTED,
        };
        use fgos_questions::store::LogOpener;
        let root = scratch_root("keeper-answered");
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
        };
        git(&["init", "-q"]);
        git(&["config", "fgos.machineid", "m1"]);
        let locks = root.join(".git/fgos/events/locks");
        std::fs::create_dir_all(&locks).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&locks, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let log = super::super::questions::HostLogOpener::new("test-session")
            .open(&root)
            .unwrap()
            .expect("question log");
        let asked = |id: &str| Asked {
            id: id.to_owned(),
            to: None,
            asked_at: "2026-12-13T00:00:00Z".to_owned(),
            asker: Asker {
                session_id: "s1".to_owned(),
                handle: "head:lead-p".to_owned(),
                roles: vec!["head:lead-p".to_owned()],
                persona: Some("lead".to_owned()),
                pane: None,
                machine: "m1".to_owned(),
            },
            stage: "planning".to_owned(),
            origin: Ref {
                value: "plan:p".to_owned(),
                branch: "main".to_owned(),
                commit: "0".repeat(40),
            },
            headline: "Which option?".to_owned(),
            blocks: "phase 1".to_owned(),
            parts: Parts {
                what: "choose".to_owned(),
                cause: "two options".to_owned(),
                options: vec![QuestionOption {
                    label: "opt a".to_owned(),
                    does: "d".to_owned(),
                    gain: "g".to_owned(),
                    harm: "h".to_owned(),
                    cost: "c".to_owned(),
                    recommended: Some(true),
                }],
                recommendation: "opt a".to_owned(),
                default: Some("opt a".to_owned()),
                scope: Scope {
                    allows: "this".to_owned(),
                    forbids: "other".to_owned(),
                },
            },
            migrated: false,
            supersedes: None,
            deadline: Some("2026-12-13T01:00:00Z".to_owned()),
            boundary: None,
        };
        log.append(ASKED, serde_json::to_value(asked("q-open")).unwrap())
            .unwrap();
        // The mail that wakes an idle lead skips one that stopped on its own unanswered question.
        assert!(has_open_question(&root, "head:lead-p"));
        assert!(!has_open_question(&root, "head:lead-other"));
        log.append(ASKED, serde_json::to_value(asked("q-defaulted")).unwrap())
            .unwrap();
        log.append(
            DEFAULTED,
            serde_json::to_value(Defaulted {
                id: "q-defaulted".to_owned(),
                at: "2026-12-13T01:00:01Z".to_owned(),
                default: "opt a".to_owned(),
                deadline: "2026-12-13T01:00:00Z".to_owned(),
            })
            .unwrap(),
        )
        .unwrap();

        let started = RefCell::new(BTreeSet::new());
        let players = KeeperPlayers {
            root: root.clone(),
            started: &started,
            host: PathBuf::new(),
            lead_claims: Cell::new(0),
            planner_claims: Cell::new(0),
            discovery_claims: Cell::new(0),
            seamed: &RefCell::new(BTreeSet::new()),
            offered: &RefCell::default(),
            starts: BTreeMap::new(),
            rounds: BTreeMap::new(),
            cases: OnceCell::new(),
            budget_plans: OnceCell::new(),
            budget_waiting: OnceCell::new(),
            hold_facts: OnceCell::new(),
        };
        assert!(!sources::Resolver::answered(&players, "q-open"));
        assert!(sources::Resolver::answered(&players, "q-defaulted"));
        assert!(!sources::Resolver::answered(&players, "q-missing"));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn item_case(id: &str, item: &str, running: bool) -> super::super::item_discovery::ItemCase {
        super::super::item_discovery::ItemCase {
            id: id.into(),
            item: item.into(),
            workflow_id: "coding/discover".into(),
            open: true,
            running,
            last_event: 1_000,
        }
    }

    // The places `supervisor.maxDiscoveries` counts; the pass that holds the rest is proved through the verb in
    // apps/fgos/tests/supervision_verbs.rs.
    #[test]
    fn max_discoveries_counts_running_cases_and_starts_under_way_and_a_finished_run_frees_its_place(
    ) {
        let cases = [
            item_case("wf-run-1", "p-running", true),
            item_case("wf-run-2", "p-ended", false),
        ];
        let started = |item: &str, at: u64| ((item.to_owned(), "coding/discover".to_owned()), at);
        let starts = BTreeMap::from([
            started("p-running", 100),
            started("p-ended", 990),
            started("p-just-started", 990),
            started("p-old-start", 100),
        ]);
        let discover = BTreeSet::from(["coding/discover".to_owned()]);
        assert_eq!(
            discovering(&cases, &starts, &discover, 1_010, 180),
            BTreeSet::from(["p-running", "p-just-started"])
        );
        assert_eq!(
            item_start_args(&keeper::Decision {
                item: "p-next".into(),
                step: "coding/discover".into(),
                action: keeper::Action::Start,
                reason: "actionable".into(),
            }),
            [
                "workflow",
                "start",
                "coding/discover",
                "--item",
                "p-next",
                "--json"
            ]
        );
    }

    #[test]
    fn max_discoveries_an_item_out_of_rounds_takes_no_place_and_raises_its_round_cap_once() {
        let root = scratch_root("discovery-round-cap");
        // The shared limit reads the coding Workflows of the project.
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding");
        let domain = root.join("domains/coding");
        std::fs::create_dir_all(&domain).unwrap();
        for file in ["registry.yaml", "compiled.json"] {
            std::fs::copy(shipped.join(file), domain.join(file)).unwrap();
        }
        let need = json!({"kind": "capability", "ref": "coding:discover", "maxRounds": 3});
        let items = ["p-capped-a", "p-capped-b", "p-first", "p-second", "p-third"];
        let cases: sources::WorkflowCases = serde_json::from_value(json!({
            "records": items
                .map(|item| json!({"item": item, "step": "coding/discover", "needs": need})),
            "closedItems": [],
        }))
        .unwrap();
        let start = |item: &str| keeper::Decision {
            item: item.into(),
            step: "coding/discover".into(),
            action: keeper::Action::Start,
            reason: "actionable".into(),
        };
        let past: Vec<keeper::Decision> = ["p-capped-a", "p-capped-b"]
            .iter()
            .flat_map(|item| std::iter::repeat_with(|| start(item)).take(3))
            .collect();
        let started = RefCell::new(BTreeSet::new());
        let players = KeeperPlayers {
            root: root.clone(),
            started: &started,
            host: PathBuf::new(),
            lead_claims: Cell::new(0),
            planner_claims: Cell::new(0),
            discovery_claims: Cell::new(0),
            seamed: &RefCell::new(items.iter().map(|i| (*i).to_owned()).collect()),
            offered: &RefCell::default(),
            starts: BTreeMap::new(),
            rounds: rounds_of(&past),
            cases: OnceCell::new(),
            budget_plans: OnceCell::new(),
            budget_waiting: OnceCell::new(),
            hold_facts: OnceCell::new(),
        };
        let collected = sources::collect_records(
            &[("workflow-cases", Ok(&cases as &dyn sources::Source))],
            &players,
            10,
            BTreeSet::new(),
        )
        .unwrap();
        let decided: Vec<(String, String)> =
            keeper::decide(&collected.inputs, &past, &collected.caps)
                .into_iter()
                .map(|d| (d.item, d.reason))
                .collect();
        assert_eq!(
            decided,
            [
                ("p-capped-a", "round-cap"),
                ("p-capped-b", "round-cap"),
                ("p-first", "actionable"),
                ("p-second", "actionable"),
                ("p-third", "discover-cap"),
            ]
            .map(|(i, r)| (i.to_owned(), r.to_owned()))
        );
        let mut after = past.clone();
        after.extend(keeper::decide(&collected.inputs, &past, &collected.caps));
        assert!(
            !keeper::decide(&collected.inputs, &after, &collected.caps)
                .iter()
                .any(|d| d.reason == "round-cap"),
            "the round cap is raised once"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // `keeper::rounds` is owned by the package's tests; only this proves the host's round cap reads that count.
    #[test]
    fn a_planner_step_whose_starts_the_seat_pool_refused_is_not_at_its_round_cap() {
        let decision = |action: keeper::Action, reason: &str| keeper::Decision {
            item: "ds-a".into(),
            step: "plan".into(),
            action,
            reason: reason.into(),
        };
        let past: Vec<keeper::Decision> = std::iter::repeat_with(|| {
            [
                decision(keeper::Action::Start, "actionable"),
                decision(keeper::Action::Hold, keeper::POOL_FULL),
            ]
        })
        .take(3)
        .flatten()
        .collect();
        let need = keeper::Need {
            kind: keeper::NeedKind::Role,
            reference: "head:planner-demo".into(),
            max_rounds: Some(3),
        };
        let record = keeper::Record {
            item: "ds-a".into(),
            step: "plan".into(),
            needs: Some(need.clone()),
            waiting_on: None,
            hold: None,
            outcome: None,
            reason: None,
        };
        assert!(!at_round_cap(&rounds_of(&past), &record, &need));
        let taken = vec![decision(keeper::Action::Start, "actionable"); 3];
        assert!(at_round_cap(&rounds_of(&taken), &record, &need));
    }

    #[test]
    fn max_discoveries_a_running_discovery_is_waited_on_and_its_own_case_is_never_started() {
        // The shipped definition: the form must recognise the Workflow the seam really routes to.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let catalog =
            fgos_workflow::definition::workflow_catalog(None, &root, None).expect("catalog");
        let facts = |item: &str| fgos_workflow::records::ItemFacts {
            item: item.into(),
            ..Default::default()
        };
        let need = json!({"kind": "capability", "ref": "coding:discover", "maxRounds": 3});
        let mut answer = json!({"records": [
            {"item": "wf-run-1", "step": "judge-ambiguity"},
            {"item": "p-running", "step": "coding/discover", "needs": need},
            {"item": "p-failed", "step": "coding/discover", "needs": need},
        ]});
        let cases = [
            item_case("wf-run-1", "p-running", true),
            item_case("wf-run-2", "p-failed", false),
        ];
        let seamed = discovery_form(
            &mut answer,
            &[facts("p-running"), facts("p-failed")],
            &cases,
            &catalog,
        );
        assert_eq!(
            seamed,
            BTreeSet::from(["p-running".to_owned(), "p-failed".to_owned()])
        );
        assert_eq!(
            answer["records"],
            json!([
                {"item": "wf-run-1", "step": "judge-ambiguity", "hold": "case-driver:item-discovery"},
                {"item": "p-running", "step": "coding/discover", "needs": need,
                    "waitingOn": {"kind": "actor", "ref": "wf-run-1"}},
                {"item": "p-failed", "step": "coding/discover", "needs": need},
            ])
        );
    }
}
