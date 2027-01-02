//! The allocator's seat on origin: the adapter of supervision's `Seat` port over [`OriginRef`]. One ref,
//! `refs/fgos/allocator/seat`, whose signed message names the holding machine, the seat's epoch and when its last
//! run succeeded. Origin's compare-and-swap lets one machine write each next value; the ref is never deleted, so
//! the epoch never starts over.

use std::path::{Path, PathBuf};

use fgos_git::RefFamily;
use fgos_identity::presence::PresenceDoor;
use fgos_supervision::allocator::ports::{PortError, Seat};
use fgos_supervision::allocator::snapshot::SeatState;
use fgos_work_item::Refusal;
use serde_json::{json, Value};

use super::backlog_door::refusal_text;
use super::origin_ref::OriginRef;
use super::presence::OriginPresence;

/// The seat's own ref family, one exact ref. Local writes of it are made holding `allocator-seat-ref`.
pub const FAMILY: RefFamily = RefFamily {
    remote: true,
    ..RefFamily::local("refs/fgos/allocator/seat", "allocator-seat-ref")
};

/// The signature domain of the seat.
const DOMAIN: &str = "fgos-allocator-seat/1\n";

/// A run never waits long for the seat: a busy lock skips it.
const LOCK_WAIT_MS: u64 = 500;

/// The seat of one project as one machine reaches it for one run.
pub struct OriginSeat {
    root: PathBuf,
    state: PathBuf,
    machine: String,
    writer: String,
    /// This machine's clock, in seconds, at this run.
    now: u64,
}

/// The seat's ref as read: what it says and its tip, to publish over.
struct Read {
    seat: SeatState,
    tip: fgos_git::Oid,
}

fn failed(detail: impl Into<String>) -> PortError {
    PortError {
        port: "seat",
        detail: detail.into(),
    }
}

fn identity(refusal: fgos_identity::Refusal) -> PortError {
    failed(format!("{}: {}", refusal.reason, refusal.detail))
}

fn door(refusal: Refusal) -> PortError {
    failed(refusal_text(&refusal))
}

impl OriginSeat {
    /// The seat of the clone `root` as the machine `machine`, whose state root is `state`, at `now`.
    pub fn new(root: &Path, state: &Path, machine: &str, writer: &str, now: u64) -> Self {
        Self {
            root: root.to_path_buf(),
            state: state.to_path_buf(),
            machine: machine.into(),
            writer: writer.into(),
            now,
        }
    }

    /// `supervisor.claimTakeoverAfterSec`: how long a seat stands unrenewed before another machine takes it.
    fn takeover_after(&self) -> Result<u64, PortError> {
        self.presence().stale_after_secs().map_err(identity)
    }

    /// Presence's door of the same clone: it reads the takeover limit and names this origin.
    fn presence(&self) -> OriginPresence {
        OriginPresence::at(self.root.clone(), self.state.clone())
    }

    fn open(&self) -> Result<(OriginRef<'static>, fgos_git::RefName), PortError> {
        let origin = OriginRef::open(&self.root, &self.state, &self.writer, &[FAMILY])
            .map_err(door)?
            .with_lock_wait(LOCK_WAIT_MS);
        let reference =
            fgos_git::RefName::parse(FAMILY.prefix).map_err(|e| failed(e.to_string()))?;
        Ok((origin, reference))
    }

    fn read(
        &self,
        origin: &OriginRef<'_>,
        reference: &fgos_git::RefName,
    ) -> Result<Option<Read>, PortError> {
        let Some((doc, tip)) = origin.read_signed(reference, DOMAIN).map_err(door)? else {
            return Ok(None);
        };
        let epoch = doc["epoch"]
            .as_u64()
            .ok_or_else(|| failed("unreadable seat: no epoch"))?;
        Ok(Some(Read {
            seat: SeatState {
                holder: doc["host"]
                    .as_str()
                    .filter(|h| !h.is_empty())
                    .map(str::to_owned),
                epoch,
                succeeded_at: doc["succeededAt"].as_u64(),
            },
            tip,
        }))
    }

    /// Publishes `seat` over `parent`; `false` when origin moved the ref first.
    fn write(
        &self,
        origin: &OriginRef<'_>,
        reference: &fgos_git::RefName,
        seat: &SeatState,
        parent: Option<fgos_git::Oid>,
    ) -> Result<bool, PortError> {
        let mut doc: Value = json!({"host": seat.holder.as_deref().unwrap_or_default(), "epoch": seat.epoch,
            "at": self.now, "nonce": origin.operation()});
        if let Some(at) = seat.succeeded_at {
            doc["succeededAt"] = at.into();
        }
        // A given-up seat names no host, so it is signed as given away by this machine.
        if seat.holder.is_none() {
            doc["from"] = self.machine.clone().into();
        }
        match origin
            .publish_signed(reference, DOMAIN, doc, parent)
            .map_err(door)?
            .0
        {
            fgos_git::Remote::Acknowledged => Ok(true),
            fgos_git::Remote::Rejected => Ok(false),
            _ => Err(failed("origin's answer to the push is unknown")),
        }
    }

    /// Whether the value at `tip` has stood unchanged past the limit on this machine's clock, counted from when this
    /// machine first saw it. The first sight is remembered in the machine state root, one mark per origin.
    fn stood_past_limit(&self, tip: &fgos_git::Oid) -> Result<bool, PortError> {
        let dir = self.state.join("supervision").join("seat-seen.d");
        let name = self.presence().origin_key().map_err(identity)?;
        let seen = std::fs::read_to_string(dir.join(&name))
            .ok()
            .and_then(|text| {
                let (oid, at) = text.trim().split_once(' ')?;
                (oid == tip.as_str()).then(|| at.parse::<u64>().ok())?
            });
        if let Some(first) = seen {
            return Ok(self.now.saturating_sub(first) > self.takeover_after()?);
        }
        std::fs::create_dir_all(&dir).map_err(|e| failed(e.to_string()))?;
        let line = format!("{} {}\n", tip.as_str(), self.now);
        fgos_durable_file::replace_durably_with_mode(&dir, &name, line.as_bytes(), 0o600)
            .map_err(|e| failed(e.to_string()))?;
        Ok(false)
    }

    /// The seat as origin has it, changing nothing; none when origin holds none. A seat that cannot be read is an
    /// error, never "none".
    pub fn peek(&self) -> Result<Option<SeatState>, PortError> {
        let (origin, reference) = self.open()?;
        Ok(self.read(&origin, &reference)?.map(|found| found.seat))
    }

    /// The holder's own word that it cannot run: the seat is written with no holder, for any machine to take.
    pub fn give_up(&self) -> Result<(), PortError> {
        let (origin, reference) = self.open()?;
        let Some(found) = self.read(&origin, &reference)? else {
            return Ok(());
        };
        if found.seat.holder.as_deref() != Some(self.machine.as_str()) {
            return Ok(());
        }
        let empty = SeatState {
            holder: None,
            ..found.seat
        };
        if !self.write(&origin, &reference, &empty, Some(found.tip))? {
            return Err(failed("origin moved the seat first"));
        }
        Ok(())
    }
}

impl Seat for OriginSeat {
    fn hold(&self, above_epoch: u64) -> Result<SeatState, PortError> {
        let (origin, reference) = self.open()?;
        let (epoch, parent) = match self.read(&origin, &reference)? {
            None => (above_epoch + 1, None),
            Some(found) => {
                let mine = found.seat.holder.as_deref() == Some(self.machine.as_str());
                if mine && found.seat.epoch >= above_epoch {
                    return Ok(found.seat);
                }
                // A held seat is taken only once it stands past the limit; a given-up one at once.
                if !mine && found.seat.holder.is_some() && !self.stood_past_limit(&found.tip)? {
                    return Ok(found.seat);
                }
                (found.seat.epoch.max(above_epoch) + 1, Some(found.tip))
            }
        };
        let taken = SeatState {
            holder: Some(self.machine.clone()),
            epoch,
            succeeded_at: None,
        };
        if self.write(&origin, &reference, &taken, parent)? {
            return Ok(taken);
        }
        // Another machine wrote first: the seat is what it says now.
        self.read(&origin, &reference)?
            .map(|found| found.seat)
            .ok_or_else(|| failed("origin rejected the seat and holds none"))
    }

    fn succeeded(&self, seat: &SeatState) -> Result<(), PortError> {
        let (origin, reference) = self.open()?;
        let lost = || failed("the seat is no longer this machine's");
        let found = self.read(&origin, &reference)?.ok_or_else(lost)?;
        if found.seat.holder.as_deref() != Some(self.machine.as_str())
            || found.seat.epoch != seat.epoch
        {
            return Err(lost());
        }
        let every = self.takeover_after()? / 6;
        if found
            .seat
            .succeeded_at
            .is_some_and(|at| self.now.saturating_sub(at) < every)
        {
            return Ok(());
        }
        let renewed = SeatState {
            succeeded_at: Some(self.now),
            ..found.seat
        };
        if !self.write(&origin, &reference, &renewed, Some(found.tip))? {
            return Err(lost());
        }
        Ok(())
    }
}
