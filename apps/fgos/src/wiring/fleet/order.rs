//! `fgos fleet start|stop <machine> --persona <p> --name <n> [--target-project <id>]`: the command goes out through
//! the outbox of the target project and lives 30 s; the verb waits for the machine to say it took it and cancels
//! when it gives up. The call id is the ticket id, so the sender has it even with no reply.

use super::ask::{self, Outgoing};
use fgos_fleet_coordination::declare::Catalog;
use fgos_fleet_coordination::judge::{may_order, Sender, START};
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue, ParsedArgs};
use fgos_host_runtime::CategorisedRefusal;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

const CHANNEL: &str = "fleet-command";
/// A command that has not reached the other machine by then never runs.
const LIFETIME: Duration = Duration::from_secs(30);
/// How long the verb waits for the reply: past the lifetime, and well under the 60 s a head's verb is killed at.
const WAIT: Duration = Duration::from_secs(40);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub machine: String,
    /// `start` or `stop`.
    pub sub: String,
    pub persona: String,
    pub name: String,
    pub target_project: Option<String>,
}

pub(super) fn project(parsed: &ParsedArgs) -> Result<Order, CategorisedRefusal> {
    const USAGE: &str = "usage: fgos fleet start|stop <machine> --persona <secretary|supervisor|lead|planner|shaper|coach> --name <name> [--target-project <id>]";
    let invalid = |why: &str| CategorisedRefusal::new("validation", format!("{why}; {USAGE}"));
    let [sub, machine] = &parsed.positional[..] else {
        return Err(invalid("one machine id is needed"));
    };
    if !fgos_identity::machine::valid_machine_id(machine) {
        return Err(invalid("not a machine id"));
    }
    let flag = |name: &str| match parsed.flag(name) {
        None => Ok(None),
        Some(FlagValue::One(FlagScalar::Str(value))) if !value.is_empty() => {
            Ok(Some(value.clone()))
        }
        Some(_) => Err(invalid(&format!("--{name} takes one value"))),
    };
    let persona = flag("persona")?.ok_or_else(|| invalid("--persona is needed"))?;
    // The declaration of the operation holds the closed set.
    let declared = Catalog::built_in()
        .callable(START)
        .is_some_and(|operation| {
            operation
                .args
                .iter()
                .any(|arg| arg.name == "persona" && arg.kind.admits(&persona))
        });
    if !declared {
        return Err(invalid("unknown persona"));
    }
    Ok(Order {
        machine: machine.clone(),
        sub: sub.clone(),
        persona,
        name: flag("name")?.ok_or_else(|| invalid("--name is needed"))?,
        target_project: flag("target-project")?,
    })
}

/// The caller judged here too: a permission row binds heads only.
fn allowed() -> bool {
    let head_role = ask::head_role();
    may_order(&Sender {
        head_role: head_role.as_deref(),
        agent_session: fgos_identity::resolve::env_identity(&|key| std::env::var(key).ok())
            .is_some(),
        agent_ancestor: fgos_identity::resolve::agent_in_ancestry(
            fgos_identity::os_process_tree().as_ref(),
            Some(std::process::id()),
        )
        .is_some(),
        agent_channel: fgos_human_gate::channel::caller_channel().is_some(),
    })
}

pub(super) fn run(root: &Path, order: &Order) -> Result<Value, CategorisedRefusal> {
    if !allowed() {
        return Err(CategorisedRefusal::new(
            "precondition",
            "only a supervisor or secretary head, or the owner at a shell, may start or stop a head on another machine [fleet-sender-refused]",
        ));
    }
    let op = if order.sub == "start" {
        START
    } else {
        "session-host.stop"
    };
    let args = BTreeMap::from([
        ("persona".to_owned(), order.persona.clone()),
        ("name".to_owned(), order.name.clone()),
    ]);
    let (project, ended) = ask::dispatch(
        root,
        &Outgoing {
            channel: CHANNEL,
            machine: &order.machine,
            op,
            args: &args,
            target_project: order.target_project.as_deref(),
            lifetime: Some(LIFETIME),
            wait: WAIT,
        },
    )
    .map_err(CategorisedRefusal::unexpected)?;
    let id = ended.id.clone();
    let mut answer = ask::said(
        json!({
            "machine": order.machine,
            "command": op,
            "persona": order.persona,
            "name": order.name,
            "project": project,
        }),
        ended,
        0,
    );
    // With no reply the machine may or may not have taken it: the ticket says.
    if !id.is_empty() {
        let target = order
            .target_project
            .as_ref()
            .map_or_else(String::new, |id| format!(" --target-project {id}"));
        answer["ticket"] = json!(id);
        answer["readTicket"] = json!(format!(
            "fgos fleet ask {} session-host.ticket --arg id={id}{target}",
            order.machine
        ));
    }
    Ok(answer)
}
