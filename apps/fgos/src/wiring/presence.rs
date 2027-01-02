//! Machine presence on origin: the host's adapter of Identity's `PresenceDoor` port over [`OriginRef`], the one
//! reader and writer of our refs on origin. One ref per machine,
//! `refs/fgos/presence/<machine-id>`, whose commit message is the signed record; a publish fast-forwards it and
//! never forces. The record and the staleness judge are `fgos_identity::presence`.

use std::path::PathBuf;

use fgos_git::RefFamily;
use fgos_identity::presence::{Found, Offer, PresenceDoor, PresenceRecord};
use fgos_identity::Refusal;
use sha2::{Digest, Sha256};

use super::backlog_door::refusal_text;
use super::origin_ref::OriginRef;

/// Presence's own ref family: one ref per machine. Local writes of it are made holding `presence-ref`; earlier
/// releases made them holding `event-seal`.
pub const FAMILY: RefFamily = RefFamily {
    retired_lock: Some("event-seal"),
    remote: true,
    ..RefFamily::local("refs/fgos/presence/", "presence-ref")
};

/// Origin's presence refs of a project: by default the main checkout of the working directory and the machine
/// state root, or the clone and state root a caller names.
#[derive(Debug, Default)]
pub struct OriginPresence {
    at: Option<(PathBuf, PathBuf)>,
    /// The longest wait for the lock the refs are read under; `None` is the origin door's own.
    lock_wait_ms: Option<u64>,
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
    fgos_git::RefName::parse(&format!("{}{machine}", FAMILY.prefix))
        .map_err(|e| unavailable(e.to_string()))
}

/// The standing of one machine's presence, as this machine's clock judges it.
pub use fgos_identity::presence::Line as Standing;

/// Every machine this one can ask about, judged on its own clock `now` against T (`supervisor.claimTakeoverAfterSec`),
/// read as `root`'s clone does. The one reader of presence for the callers that judge a holder (the claim door's
/// takeover, the watcher's sweep, a preference for another machine).
pub fn standings(
    root: &std::path::Path,
    state: &std::path::Path,
) -> Result<Vec<Standing>, Refusal> {
    survey(
        OriginPresence::at(root.to_path_buf(), state.to_path_buf()),
        state,
    )
}

/// A machine a pin or a preference may name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub id: String,
    /// The short name: the one its presence record holds, for this machine its own.
    pub name: Option<String>,
}

/// The machines this one knows, itself included and retired ones left out, each with its short name. When origin
/// does not answer, the others are still known by id, and `unread` says why their names are missing.
#[derive(Debug, Clone, Default)]
pub struct Known {
    pub machines: Vec<Named>,
    pub unread: Option<String>,
}

pub fn known(root: &std::path::Path, state: &std::path::Path) -> Known {
    let me = fgos_identity::current::machine_info(state).ok();
    let (mut machines, unread): (Vec<Named>, _) = match standings(root, state) {
        Ok(lines) => (
            lines
                .into_iter()
                .filter(|line| {
                    !matches!(
                        line.verdict,
                        fgos_identity::presence::Verdict::Retired { .. }
                    )
                })
                .map(|line| Named {
                    id: line.machine,
                    name: line.handle,
                })
                .collect(),
            None,
        ),
        Err(refusal) => (
            fgos_identity::presence::known_machines(state)
                .unwrap_or_default()
                .into_iter()
                .map(|id| Named { id, name: None })
                .collect(),
            Some(format!("{}: {}", refusal.reason, refusal.detail)),
        ),
    };
    if let Some(me) = me {
        for machine in machines.iter_mut().filter(|m| m.id == me.id) {
            machine.name = Some(me.handle.clone());
        }
    }
    Known { machines, unread }
}

/// [`standings`] for a caller that must not stall: it waits at most `lock_wait_ms` for the lock the refs are read
/// under, then refuses as [`is_lock_busy`].
pub fn standings_within(
    root: &std::path::Path,
    state: &std::path::Path,
    lock_wait_ms: u64,
) -> Result<Vec<Standing>, Refusal> {
    let mut door = OriginPresence::at(root.to_path_buf(), state.to_path_buf());
    door.lock_wait_ms = Some(lock_wait_ms);
    survey(door, state)
}

/// Whether a presence refusal says only that another process holds the lock.
pub fn is_lock_busy(refusal: &Refusal) -> bool {
    refusal.detail.starts_with("lock-busy")
}

fn survey(door: OriginPresence, state: &std::path::Path) -> Result<Vec<Standing>, Refusal> {
    fgos_identity::presence::survey(state, &door, now_secs(), door.stale_after_secs()?)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl OriginPresence {
    /// The project of the working directory, this machine's state root.
    pub fn here() -> Self {
        Self::default()
    }

    /// The clone `root` as the machine whose state root is `state`.
    pub fn at(root: PathBuf, state: PathBuf) -> Self {
        Self {
            at: Some((root, state)),
            lock_wait_ms: None,
        }
    }

    /// The main checkout and the machine state root this door reads for.
    fn locate(&self) -> Result<(PathBuf, PathBuf), Refusal> {
        match &self.at {
            Some((root, state)) => Ok((root.clone(), state.clone())),
            None => {
                let cwd = std::env::current_dir().map_err(|e| unavailable(e.to_string()))?;
                let main = fgos_git::main_checkout_root(&cwd)
                    .map_err(|e| unavailable(e.cause))?
                    .ok_or_else(|| unavailable("not inside a repository"))?;
                Ok((main, fgos_holder_lock::state_root().0))
            }
        }
    }

    fn open(&self) -> Result<(OriginRef<'static>, PathBuf), Refusal> {
        let (main, state) = self.locate()?;
        fgos_identity::machine::read(&state)
            .map_err(|e| unavailable(format!("machine id: {e}")))?;
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let mut origin = OriginRef::open(&main, &state, &writer, &[FAMILY]).map_err(from_door)?;
        if let Some(wait) = self.lock_wait_ms {
            origin = origin.with_lock_wait(wait);
        }
        Ok((origin, state))
    }

    /// Publishes this machine's heartbeat, carrying what the caller offers: one past the
    /// sequence origin holds. A push origin rejected (another writer of the same ref moved it) is read again and
    /// retried once.
    pub fn heartbeat(&self, handle: &str, offer: Option<&Offer>) -> Result<u64, Refusal> {
        let (_, state) = self.open()?;
        let me = fgos_identity::machine::read(&state)
            .map_err(|e| unavailable(format!("machine id: {e}")))?;
        let mut last = unavailable("origin rejected the presence twice");
        for _ in 0..2 {
            let seq = match self.read(std::slice::from_ref(&me))?.into_iter().next() {
                Some(Found::Record(prior)) => prior.seq + 1,
                _ => 1,
            };
            let record =
                PresenceRecord::heartbeat(&state, handle, seq, offer.cloned().unwrap_or_default())?;
            match self.publish(&record) {
                Ok(()) => return Ok(seq),
                Err(refusal) if refusal.reason == "presence-rejected" => last = refusal,
                Err(other) => return Err(other),
            }
        }
        Err(last)
    }
}

/// What this machine last published to one origin: when, the sequence, and the free places it carried.
struct Mark {
    at: u64,
    seq: Option<u64>,
    free_leads: Option<u32>,
}

fn read_mark(path: &std::path::Path) -> Option<Mark> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut words = text.split_whitespace();
    Some(Mark {
        at: words.next()?.parse().ok()?,
        seq: words.next().and_then(|word| word.parse().ok()),
        free_leads: words.next().and_then(|word| word.parse().ok()),
    })
}

/// The sequence and free places of the last presence published to `main`'s origin, read without asking origin.
pub fn last_published(
    main: &std::path::Path,
    state: &std::path::Path,
) -> Option<(u64, Option<u32>)> {
    let door = OriginPresence::at(main.to_path_buf(), state.to_path_buf());
    let dir = state.join("identity").join("presence-published.d");
    let mark = read_mark(&dir.join(door.origin_key().ok()?))?;
    Some((mark.seq?, mark.free_leads))
}

/// What a timer's verb runs: publishes this machine's heartbeat at most once per `max(interval_secs, T/6)`, so a
/// short timer interval never pushes at its own pace. The last publish is remembered in the machine state root, one
/// mark per presence origin, so one project's publish never makes another's not due.
/// `offer` is what this machine would take for this project, asked only when a publish is due.
/// Answers whether it published. Any failure is the caller's to ignore: presence is a side channel of a timer.
pub fn heartbeat_if_due(
    main: &std::path::Path,
    state: &std::path::Path,
    interval_secs: u64,
    offer: &dyn Fn() -> Option<Offer>,
) -> Result<bool, Refusal> {
    let door = OriginPresence::at(main.to_path_buf(), state.to_path_buf());
    let state = state.to_path_buf();
    let gap = interval_secs.max(door.stale_after_secs()? / 6);
    let dir = state.join("identity").join("presence-published.d");
    let mark = door.origin_key()?;
    let last = read_mark(&dir.join(&mark)).map_or(0, |mark| mark.at);
    let now = now_secs();
    if now.saturating_sub(last) < gap {
        return Ok(false);
    }
    let handle = fgos_identity::current::machine_info(&state)?.handle;
    let offer = offer();
    let free = offer.as_ref().and_then(|offer| offer.free_leads);
    let seq = door.heartbeat(&handle, offer.as_ref())?;
    std::fs::create_dir_all(&dir).map_err(|e| unavailable(e.to_string()))?;
    let free = free.map_or(String::new(), |free| format!(" {free}"));
    let line = format!("{now} {seq}{free}\n");
    fgos_durable_file::replace_durably_with_mode(&dir, &mark, line.as_bytes(), 0o600)
        .map_err(|e| unavailable(e.to_string()))?;
    Ok(true)
}

impl PresenceDoor for OriginPresence {
    fn stale_after_secs(&self) -> Result<u64, Refusal> {
        let (main, _) = self.locate()?;
        fgos_config::provider::effective_value(&main, "supervisor.claimTakeoverAfterSec")
            .map_err(|r| unavailable(format!("config: {r:?}")))?
            .and_then(|v| v.as_u64())
            .ok_or_else(|| unavailable("config-invalid:supervisor.claimTakeoverAfterSec"))
    }

    /// sha256 of the clone's origin URL: one key per project's origin, whichever clone of it reads.
    fn origin_key(&self) -> Result<String, Refusal> {
        use fgos_git::Inspect;
        let (main, state) = self.locate()?;
        let driver = fgos_git::GitDriver::new(&state).map_err(|e| unavailable(e.cause))?;
        let repo = match driver
            .resolve_repo(&main, &main)
            .map_err(|e| unavailable(e.cause))?
        {
            fgos_git::ResolveRepo::Repository(repo) => repo,
            _ => return Err(unavailable("not a repository")),
        };
        let url = driver
            .remote_url(&repo, "origin")
            .map_err(|e| unavailable(e.cause))?;
        Ok(format!("{:x}", Sha256::digest(url.as_bytes())))
    }

    fn read(&self, machines: &[String]) -> Result<Vec<Found>, Refusal> {
        let (origin, state) = self.open()?;
        machines
            .iter()
            .map(|machine| {
                let Some((doc, _)) = origin.read(&reference(machine)?).map_err(from_door)? else {
                    return Ok(Found::Absent);
                };
                Ok(match PresenceRecord::received(&state, &doc, machine) {
                    Ok(record) => Found::Record(record),
                    Err(r) => Found::Invalid(format!("{}: {}", r.reason, r.detail)),
                })
            })
            .collect()
    }

    fn publish(&self, record: &PresenceRecord) -> Result<(), Refusal> {
        let (origin, _) = self.open()?;
        let reference = reference(&record.machine)?;
        let doc = serde_json::to_value(record).expect("PresenceRecord serializes");
        let parent = origin
            .read(&reference)
            .map_err(from_door)?
            .map(|(_, oid)| oid);
        let (remote, _) = origin
            .publish(&reference, &doc, parent)
            .map_err(from_door)?;
        match remote {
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
