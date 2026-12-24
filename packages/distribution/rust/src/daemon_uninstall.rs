//! Removes `fgosd`. Project data is never touched, and what a pulse started lives on. Every step can be
//! repeated: an uninstall that dies is finished by the next one, or by the next install.
//!
//! Order: the service manager must answer, else nothing changes; `wanted.json` says `uninstall` (a worker
//! whose guard is gone ends by itself on it); the OS entry goes; both locks become free; the binary goes; the
//! daemon's folder goes, `wanted.json` last. The project entries are copied beside that folder first, so a
//! later install finds each project's environment.

use crate::daemon_entry::State;
use crate::daemon_install::{
    alive, held, lock, read_record, within, InstallEnv, Step, BINARY, CANDIDATE,
};
use crate::timer::{self, Schedule};
use fgos_fgosd::files::{previous_of, Machine, ProcessRef, Wanted, Wish};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts;
use fgos_process::ProcId;
use std::path::{Path, PathBuf};

/// What a removal did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Removal {
    /// Nothing was looked at or changed, and why.
    pub skipped: Option<String>,
    /// The daemon was removed by this call.
    pub removed: bool,
    /// The projects that lost their clock with it.
    pub projects: Vec<PathBuf>,
    /// The binary that could not be deleted.
    pub left: Option<PathBuf>,
}

impl Removal {
    /// What a person has to be told.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if !self.projects.is_empty() {
            lines.push(
                "These projects have no clock now. To give one back, run this from your normal shell (an older \
                 release writes its timer with that shell's PATH):"
                    .to_string(),
            );
            lines.extend(
                self.projects
                    .iter()
                    .map(|p| format!("  cd \"{}\" && fgos doctor --fix", p.display())),
            );
        }
        if let Some(left) = &self.left {
            lines.push(format!(
                "fgosd could not be removed: {}; delete it by hand",
                left.display()
            ));
        }
        lines
    }
}

impl InstallEnv<'_> {
    /// Removes the daemon from the account.
    pub fn uninstall(&self) -> Result<Removal, String> {
        if let Some(reason) = self.entry.skip_reason(None) {
            return Ok(skipped(reason));
        }
        let machine = self.machine()?;
        let _lock = lock(&machine)?;
        self.remove_all(&machine)
    }

    /// Takes `project` off the daemon's list, and removes the daemon with its last project: no `fgos` would
    /// be left to remove it.
    pub fn remove_project(&self, project: &Path) -> Result<Removal, String> {
        if let Some(reason) = self.entry.skip_reason(None) {
            return Ok(skipped(reason));
        }
        let machine = self.machine()?;
        let _lock = lock(&machine)?;
        let stem = timer::unit_stem(project, Schedule::SchedulerPulse);
        let (entries, problems) = machine.read_entries();
        let last = problems.is_empty()
            && !entries.is_empty()
            && entries.iter().all(|entry| entry.stem == stem);
        if last {
            self.answering()?;
        }
        self.entry.remove_project(project)?;
        machine
            .forget_kept(&stem)
            .map_err(|e| format!("could not forget {stem}: {e}"))?;
        let unfinished = machine.read_wanted().0.wish == Wish::Uninstall;
        // An earlier call may have removed the last entry and died.
        let none_left = machine.read_entries() == Default::default() && last;
        if unfinished || none_left {
            return self.remove_all(&machine);
        }
        Ok(Removal::default())
    }

    fn answering(&self) -> Result<(), String> {
        self.entry.manager_answers().map_err(|e| {
            format!("the service manager does not answer, so nothing was removed: {e}")
        })
    }

    /// The caller holds the install lock.
    pub(crate) fn remove_all(&self, machine: &Machine) -> Result<Removal, String> {
        let record = read_record(machine).ok().flatten();
        let binary = self.binary(record.as_ref())?;
        if !machine.dir().exists()
            && !binary.exists()
            && self.entry.state(&binary)? == State::Missing
        {
            return Ok(Removal::default());
        }
        self.answering()?;
        let mut projects: Vec<PathBuf> = machine
            .read_entries()
            .0
            .into_iter()
            .map(|entry| entry.directory)
            .collect();
        if machine.read_wanted().0.wish == Wish::Uninstall {
            projects.extend(machine.kept_entries().into_iter().map(|e| e.directory));
            projects.sort();
            projects.dedup();
        }
        machine
            .keep_entries()
            .map_err(|e| format!("could not keep the project entries: {e}"))?;
        machine
            .write_wanted(&Wanted {
                wish: Wish::Uninstall,
                restart_id: None,
            })
            .map_err(|e| format!("could not say that fgosd is being removed: {e}"))?;
        (self.step)(Step::UninstallWished);
        self.entry.remove()?;
        (self.step)(Step::EntryRemoved);
        self.end_daemon(machine)?;
        (self.step)(Step::Ended);
        let beside = [
            binary.clone(),
            previous_of(&binary),
            binary.with_file_name(CANDIDATE),
        ];
        let mut left = None;
        for file in beside {
            if !delete_binary(&file) && file.file_name().is_some_and(|name| name == BINARY) {
                left = Some(file);
            }
        }
        (self.step)(Step::BinaryRemoved);
        remove_folder(&machine.dir())?;
        Ok(Removal {
            skipped: None,
            removed: true,
            projects,
            left,
        })
    }

    /// Waits until neither the guard nor a worker holds its lock, ending the recorded processes if they stay.
    fn end_daemon(&self, machine: &Machine) -> Result<(), String> {
        let free = || !held(machine, "fgosd-guard") && !held(machine, "fgosd");
        if within(self.up_within, free) {
            return Ok(());
        }
        if let Ok(Some(guard)) = machine.read_guard() {
            end(&guard.process, guard.boot_id.as_deref());
        }
        if let Ok(Some(status)) = machine.read_status() {
            if let Some(worker) = status.worker {
                end(&worker, status.boot_id.as_deref());
            }
        }
        if within(self.up_within, free) {
            return Ok(());
        }
        Err("fgosd does not end, so it was not removed; run the uninstall again".to_string())
    }
}

fn skipped(reason: String) -> Removal {
    Removal {
        skipped: Some(reason),
        ..Removal::default()
    }
}

/// Only the very process a view names: its number may belong to another by now.
fn end(process: &ProcessRef, boot_id: Option<&str>) {
    if !alive(process, boot_id) {
        return;
    }
    if let Some(identity) = facts::identity_of(ProcId(process.pid)) {
        signal_by_identity(&identity, Signal::Kill);
    }
}

/// Whether `file` is gone. Windows keeps an ending program's file for a moment, and can only move a running one
/// away.
fn delete_binary(file: &Path) -> bool {
    let gone = || match std::fs::remove_file(file) {
        Ok(()) => true,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    };
    if !cfg!(windows) {
        return gone();
    }
    if within(std::time::Duration::from_secs(5), gone) {
        return true;
    }
    #[cfg(windows)]
    let _ = crate::machine_binary::move_aside(file);
    !file.exists()
}

/// Deletes the daemon's folder, `wanted.json` last: while it says `uninstall`, a call that died is finished.
fn remove_folder(dir: &Path) -> Result<(), String> {
    let wanted = dir.join("wanted.json");
    let failed =
        |path: &Path, e: std::io::Error| format!("could not remove {}: {e}", path.display());
    let listing = match std::fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(failed(dir, e)),
    };
    for item in listing {
        let item = item.map_err(|e| failed(dir, e))?;
        let path = item.path();
        if path == wanted {
            continue;
        }
        if item.file_type().is_ok_and(|kind| kind.is_dir()) {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        }
        .map_err(|e| failed(&path, e))?;
    }
    std::fs::remove_file(&wanted).map_err(|e| failed(&wanted, e))?;
    std::fs::remove_dir(dir).map_err(|e| failed(dir, e))
}
