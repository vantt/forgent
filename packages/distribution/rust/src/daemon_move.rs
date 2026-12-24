//! Moves a project from its own OS timer to `fgosd`: the old units go only after the daemon has pulsed the
//! project with success. A pulse can take minutes, so the install door never waits for one: it starts one
//! detached helper per project, which runs [`InstallEnv::await_move`].

use crate::daemon_entry::{Done, State};
use crate::daemon_install::{alive, held, lock, within, InstallEnv};
use crate::manifest::read_manifest_from_dir;
use crate::timer::{self, Schedule};
use fgos_fgosd::files::{Machine, Mover, Wish};
use fgos_host_runtime::activation::activated_host_bin;
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use fgos_process::facts;
use fgos_process::ProcId;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

/// Between two looks of the helper.
const PAUSE: Duration = Duration::from_secs(1);

/// What a look at a project's move found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    /// Nothing was looked at or changed, and why.
    Skipped(String),
    /// The project has no old timer.
    NothingToMove,
    /// The old timer stays, and why.
    Waiting(&'static str),
    /// The old timer is removed.
    Settled,
}

impl InstallEnv<'_> {
    /// Removes `project`'s old timer when the daemon has taken over: it runs, lists the project, has pulsed it
    /// with success since that entry was written, and the project's active release ships it. Safe to repeat.
    pub fn settle_move(&self, project: &Path) -> Result<Move, String> {
        if let Some(reason) = self.entry.skip_reason(Some(project)) {
            return Ok(Move::Skipped(reason));
        }
        if !self.entry.has_old_timer(project) {
            return Ok(Move::NothingToMove);
        }
        let machine = self.machine()?;
        // Looked at before the lock is taken: the helper asks again and again.
        if !pulsed(&machine, project) {
            return Ok(Move::Waiting(
                "fgosd has not pulsed the project with success",
            ));
        }
        let _lock = lock(&machine)?;
        if machine.read_wanted().0.wish == Wish::Uninstall {
            return Ok(Move::Waiting("fgosd is being removed"));
        }
        if !held(&machine, "fgosd") {
            return Ok(Move::Waiting("fgosd does not run"));
        }
        if !pulsed(&machine, project) {
            return Ok(Move::Waiting(
                "fgosd has not pulsed the project with success",
            ));
        }
        if !self.ships_daemon(project) {
            return Ok(Move::Waiting("the project's active release ships no fgosd"));
        }
        Ok(match self.entry.remove_old_timer(project)? {
            Done::Skipped(reason) => Move::Skipped(reason),
            Done::Unchanged => Move::NothingToMove,
            Done::Changed => Move::Settled,
        })
    }

    /// The move helper: looks until the move is settled or cannot be, at most [`Self::move_within`].
    pub fn await_move(&self, project: &Path) -> Result<Move, String> {
        let mut found = Ok(Move::NothingToMove);
        within(self.move_within, || {
            found = self.settle_move(project);
            let waiting = matches!(found, Ok(Move::Waiting(_)));
            if waiting {
                std::thread::sleep(PAUSE);
            }
            !waiting
        });
        found
    }

    /// Starts the helper of an open move, unless one lives. The caller holds the install lock.
    pub(crate) fn open_move(&self, machine: &Machine, project: &Path) -> Result<(), String> {
        if self.entry.project_state(project)? != State::Current
            || !self.entry.has_old_timer(project)
        {
            return Ok(());
        }
        let stem = timer::unit_stem(project, Schedule::SchedulerPulse);
        let lives = machine
            .read_mover(&stem)
            .is_some_and(|mover| alive(&mover.process, mover.boot_id.as_deref()));
        if lives {
            return Ok(());
        }
        let mut argv = self.mover.clone();
        argv.push(project.as_os_str().to_owned());
        let pid = (self.detach)(&argv)?;
        // One that has already ended needs no record.
        let Some(identity) = facts::identity_of(ProcId(pid)) else {
            return Ok(());
        };
        let mover = Mover {
            process: fgos_fgosd::files::ProcessRef {
                pid,
                start_time: identity.start_time,
            },
            boot_id: facts::boot_id(),
        };
        machine
            .write_mover(&stem, &mover)
            .map_err(|e| format!("could not record the move helper: {e}"))
    }

    fn ships_daemon(&self, project: &Path) -> bool {
        activated_host_bin(project, &self.store_root.join("releases"))
            .and_then(|host| Some(host.parent()?.parent()?.to_path_buf()))
            .and_then(|release| read_manifest_from_dir(&release).ok())
            .is_some_and(|manifest| matches!(manifest.fgosd_file(), Ok(Some(_))))
    }
}

/// Whether a pulse of `project` has ended with success since its entry was written.
fn pulsed(machine: &Machine, project: &Path) -> bool {
    let stem = timer::unit_stem(project, Schedule::SchedulerPulse);
    let written = std::fs::metadata(machine.entry_path(&stem))
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    let status = machine.read_status().ok().flatten();
    let (Some(written), Some(row)) = (
        written,
        status.and_then(|mut status| status.projects.remove(&stem)),
    ) else {
        return false;
    };
    row.last_exit == Some(0)
        && row
            .last_end_at
            .as_deref()
            .and_then(parse_rfc3339_millis)
            .is_some_and(|ended| i128::from(ended) >= written.as_millis() as i128)
}
