//! The doctor row `message-bus`: whether this machine hears the owner's other machines directly. It warns and has
//! no fix, and it passes while no other machine is confirmed: without the bus nothing is lost, git carries it.

use super::{judged, Rows};
use crate::wiring::message_bus::send::held;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome};
use fgos_identity::pins::{self, PinState};
use fgos_identity::{live, machine};
use serde_json::Value;
use std::path::Path;

pub const ROWS: &[&str] = &["message-bus"];
pub const FIXES: &[&str] = &[];

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: FIXES,
    judge,
    fix,
};

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    ids.iter()
        .map(|_| {
            timed(|| {
                let enabled = fgos_config::provider::effective_value(root, "messageBus.enabled")
                    .ok()
                    .flatten()
                    != Some(Value::Bool(false));
                match fgos_process::facts::account_home() {
                    Some(home) => row(&home, &fgos_holder_lock::state_root().0, enabled),
                    None => warn("no home directory is known, so message-bus cannot be looked at"),
                }
            })
        })
        .collect()
}

fn fix(_root: &Path, _ids: &[&str]) -> Vec<FixResult> {
    Vec::new()
}

fn warn(message: impl AsRef<str>) -> RowOutcome {
    judged(true, format!("warning: {}", message.as_ref()))
}

fn row(home: &Path, state: &Path, enabled: bool) -> RowOutcome {
    let own = machine::read(state).ok();
    let others: Vec<String> = match pins::list(state) {
        Ok(pins) => pins
            .into_iter()
            .filter(|pin| pin.state == PinState::Confirmed && own.as_ref() != Some(&pin.machine_id))
            .map(|pin| pin.machine_id)
            .collect(),
        Err(refusal) => return warn(format!("cannot read the machine pins: {}", refusal.detail)),
    };
    if others.is_empty() {
        return judged(
            true,
            "no other machine is confirmed, so nothing needs a link",
        );
    }
    if !enabled {
        return judged(true, "messageBus.enabled is off; git carries everything");
    }
    if !held(home, "message-bus") {
        return warn(
            "message-bus is not running; fgosd keeps it, so see `fgos daemon status`. Until then git carries everything",
        );
    }
    // The running bus says why it has no network; its file is only a view and may not be there yet.
    let status: Option<Value> = std::fs::read(state.join("message-bus").join("status.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if let Some(status) = status.filter(|status| status["state"] == "no-network") {
        let why = status["reason"].as_str().unwrap_or("no reason given");
        return warn(format!(
            "another machine is confirmed but this one has no tailscale: {why}"
        ));
    }
    let never: Vec<&str> = others
        .iter()
        .filter(|id| {
            live::read(state, id)
                .is_none_or(|live| live.status.is_none() && !live.link.is_some_and(|l| l.up))
        })
        .map(String::as_str)
        .collect();
    if !never.is_empty() {
        return warn(format!(
            "confirmed and never reached: {}; see `{}`",
            never.join(", "),
            "fgos identity presence"
        ));
    }
    judged(
        true,
        "message-bus runs and every confirmed machine has been reached",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_fgosd::files::Machine;
    use fgos_holder_lock::port::{acquire, Acquire, Mode, Resource, Wait};
    use fgos_process::test_support::Scratch;

    fn said(home: &Path, state: &Path, enabled: bool) -> String {
        match row(home, state, enabled) {
            RowOutcome::Judged(row) => {
                assert!(row.passed, "the row only warns");
                row.message.unwrap()
            }
            _ => panic!("not judged"),
        }
    }

    #[test]
    fn the_row_warns_only_for_a_confirmed_machine_it_cannot_hear() {
        let home = Scratch::new("bus-doctor-");
        let state = home.join("state");
        let other = "other-abcdef";
        assert!(said(&home, &state, true).contains("no other machine"));
        std::fs::create_dir_all(&state).unwrap();
        let pin = pins::Pin::new(
            other,
            "ssh-ed25519 AAAA",
            "SHA256:other",
            "2026-01-01T00:00:00Z",
        );
        pins::record(&state, &pin).unwrap();
        pins::confirm(&state, other, "SHA256:other").unwrap();
        assert!(said(&home, &state, false).contains("is off"));
        assert!(said(&home, &state, true).starts_with("warning: message-bus is not running"));

        let locks = Machine::of_home(&home).lock_root();
        fgos_holder_lock::state_root::create_state_root(&locks).unwrap();
        let lock = Resource::new("message-bus", locks.join("message-bus.lock"));
        let _running = match acquire(&lock, Mode::Ex, Wait::Ms(0), 0) {
            Acquire::Acquired(handle) => handle,
            other => panic!("{other:?}"),
        };
        let bus = state.join("message-bus");
        std::fs::create_dir_all(&bus).unwrap();
        let status = r#"{"state":"no-network","reason":"cannot run tailscale"}"#;
        std::fs::write(bus.join("status.json"), status).unwrap();
        assert!(said(&home, &state, true).contains("no tailscale: cannot run tailscale"));

        std::fs::write(bus.join("status.json"), r#"{"state":"accepting"}"#).unwrap();
        assert!(said(&home, &state, true).contains("never reached: other-abcdef"));
        live::note_link(&state, other, true).unwrap();
        assert!(said(&home, &state, true).starts_with("message-bus runs"));
    }
}
