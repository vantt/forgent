//! Machine presence on origin: the host's adapter of Identity's `PresenceDoor` port over the claim refs' Git door
//! (`GitClaims`, the one reader and writer of our refs on origin). One ref per machine,
//! `refs/fgos/presence/<machine-id>`, whose commit message is the signed record; a publish fast-forwards it and
//! never forces. The record and the staleness judge are `fgos_identity::presence`.

use std::path::PathBuf;

use fgos_identity::presence::{Found, PresenceDoor, PresenceRecord};
use fgos_identity::Refusal;

use super::backlog_door::{refusal_text, GitClaims};

/// Origin's presence refs of a project: by default the main checkout of the working directory and the machine
/// state root, or the clone and state root a caller names.
#[derive(Debug, Default)]
pub struct OriginPresence {
    at: Option<(PathBuf, PathBuf)>,
}

fn unavailable(detail: impl Into<String>) -> Refusal {
    Refusal {
        reason: "presence-unavailable",
        detail: detail.into(),
        candidates: Vec::new(),
    }
}

fn from_door(refusal: fgos_work_item::Refusal) -> Refusal {
    unavailable(refusal_text(&refusal))
}

fn reference(machine: &str) -> Result<fgos_git::RefName, Refusal> {
    if !fgos_identity::machine::valid_machine_id(machine) {
        return Err(Refusal {
            reason: "invalid-machine-id",
            detail: format!("{machine:?} is not a machine id"),
            candidates: Vec::new(),
        });
    }
    fgos_git::RefName::parse(&format!("refs/fgos/presence/{machine}"))
        .map_err(|e| unavailable(e.to_string()))
}

/// Whether `machine` has a fresh presence record on origin, read as `root`'s clone does. A machine this one cannot
/// judge (never seen, origin unreachable) is not fresh: a preference for it then holds nothing.
pub fn is_fresh(root: &std::path::Path, state: &std::path::Path, machine: &str) -> bool {
    use fgos_identity::presence::{survey, Verdict, DEFAULT_STALE_AFTER_SECS};
    let door = OriginPresence::at(root.to_path_buf(), state.to_path_buf());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    survey(state, &door, now, DEFAULT_STALE_AFTER_SECS).is_ok_and(|lines| {
        lines
            .iter()
            .any(|l| l.machine == machine && matches!(l.verdict, Verdict::Fresh { .. }))
    })
}

impl OriginPresence {
    /// The project of the working directory, this machine's state root.
    pub fn here() -> Self {
        Self::default()
    }

    /// The clone `root` as the machine whose state root is `state`.
    #[allow(dead_code)]
    pub fn at(root: PathBuf, state: PathBuf) -> Self {
        Self {
            at: Some((root, state)),
        }
    }

    fn open(&self) -> Result<(GitClaims<'static>, PathBuf), Refusal> {
        let (main, state) = match &self.at {
            Some((root, state)) => (root.clone(), state.clone()),
            None => {
                let cwd = std::env::current_dir().map_err(|e| unavailable(e.to_string()))?;
                let main = fgos_git::main_checkout_root(&cwd)
                    .map_err(|e| unavailable(e.cause))?
                    .ok_or_else(|| unavailable("not inside a repository"))?;
                (main, fgos_holder_lock::state_root().0)
            }
        };
        let machine = fgos_identity::machine::read(&state)
            .map_err(|e| unavailable(format!("machine id: {e}")))?;
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let claims = GitClaims::open(&main, &state, &machine, &writer).map_err(from_door)?;
        Ok((claims, state))
    }

    /// Publishes this machine's heartbeat: one past the sequence origin holds. A push origin rejected (another
    /// writer of the same ref moved it) is read again and retried once.
    #[allow(dead_code)]
    pub fn heartbeat(&self, handle: &str) -> Result<(), Refusal> {
        let (_, state) = self.open()?;
        let me = fgos_identity::machine::read(&state)
            .map_err(|e| unavailable(format!("machine id: {e}")))?;
        let mut last = unavailable("origin rejected the presence twice");
        for _ in 0..2 {
            let seq = match self.read(std::slice::from_ref(&me))?.into_iter().next() {
                Some(Found::Record(prior)) => prior.seq + 1,
                _ => 1,
            };
            match self.publish(&PresenceRecord::heartbeat(&state, handle, seq)?) {
                Ok(()) => return Ok(()),
                Err(refusal) if refusal.reason == "presence-rejected" => last = refusal,
                Err(other) => return Err(other),
            }
        }
        Err(last)
    }
}

impl PresenceDoor for OriginPresence {
    fn read(&self, machines: &[String]) -> Result<Vec<Found>, Refusal> {
        let (claims, state) = self.open()?;
        machines
            .iter()
            .map(|machine| {
                let Some((doc, _)) = claims.read_doc(&reference(machine)?).map_err(from_door)?
                else {
                    return Ok(Found::Absent);
                };
                Ok(
                    match serde_json::from_value::<PresenceRecord>(doc)
                        .map_err(|e| e.to_string())
                        .and_then(|record| {
                            record
                                .check(&state, machine)
                                .map(|()| record)
                                .map_err(|r| format!("{}: {}", r.reason, r.detail))
                        }) {
                        Ok(record) => Found::Record(record),
                        Err(why) => Found::Invalid(why),
                    },
                )
            })
            .collect()
    }

    fn publish(&self, record: &PresenceRecord) -> Result<(), Refusal> {
        let (claims, _) = self.open()?;
        let reference = reference(&record.machine)?;
        let doc = serde_json::to_value(record).expect("PresenceRecord serializes");
        let parent = claims
            .read_doc(&reference)
            .map_err(from_door)?
            .map(|(_, oid)| oid);
        match claims
            .publish_doc(&reference, &doc, parent)
            .map_err(from_door)?
        {
            fgos_git::Remote::Acknowledged => Ok(()),
            fgos_git::Remote::Rejected => Err(Refusal {
                reason: "presence-rejected",
                detail: "origin moved the presence ref first".into(),
                candidates: Vec::new(),
            }),
            _ => Err(unavailable("origin's answer to the push is unknown")),
        }
    }
}
