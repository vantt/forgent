//! The owner's `start`, `stop` and `restart` of `fgosd`, and the look at what runs that `fgos daemon status`
//! and the doctor rows read. The lock `fgosd` is the truth of whether it runs; the files are detail.
//!
//! A wish is written under the `fgosd-install` lock and answered only once the lock shows it. The guard stays
//! alive while `fgosd` is stopped, so none of the three needs the service manager unless no guard runs.

use crate::daemon_entry::{project_stem, State};
use crate::daemon_install::{alive, held, lock, read_record, within, InstallEnv, Release};
use crate::timer;
use fgos_fgosd::files::{GuardView, InstalledBinary, Machine, ProcessRef, Status, Wanted, Wish};
use fgos_holder_lock::{probe, Probe, Resource};
use fgos_host_runtime::activation::{activated_host_bin, ready_activation};
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// What a look at the account's daemon found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    /// Whether a worker holds the lock `fgosd`; `None` when the lock cannot be read (a cage).
    pub running: Option<bool>,
    pub wish: Wish,
    pub installed: Option<InstalledBinary>,
    /// Where the installed binary is, or would be.
    pub binary: PathBuf,
    /// What the worker last wrote; only while it runs.
    pub status: Option<Status>,
    /// What the guard last wrote; it names the last death, so it is read whether or not anything runs.
    pub guard: Option<GuardView>,
}

/// What a look at one project's place on the daemon found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectLook {
    pub entry: State,
    /// Milliseconds since the Unix epoch at which the entry was written.
    pub entry_written_ms: Option<u64>,
    /// Milliseconds since the Unix epoch at which the last successful pulse ended.
    pub pulsed_ms: Option<u64>,
    /// A pulse of the project runs now.
    pub pulsing: bool,
    pub old_timer: bool,
    /// The detached helper that removes the old timer lives.
    pub mover_lives: bool,
}

impl InstallEnv<'_> {
    /// The release `project` has activated, or `None` without a usable one.
    pub fn active_release(&self, project: &Path) -> Option<Release> {
        let host = activated_host_bin(project, &self.store_root.join("releases"))?;
        let digest = ready_activation(project)?["artifactDigest"]
            .as_str()?
            .to_string();
        Some(Release {
            dir: host.parent()?.parent()?.to_path_buf(),
            artifact_digest: digest,
        })
    }

    /// Whether the release `project` has activated ships `fgosd`.
    pub fn ships_fgosd(&self, project: &Path) -> bool {
        self.ships_daemon(project)
    }

    /// What runs on the account, or why nothing may be looked at.
    pub fn look(&self) -> Result<Look, String> {
        if let Some(reason) = self.entry.skip_reason(None) {
            return Err(reason);
        }
        let machine = self.machine()?;
        let path = machine.lock_root().join("fgosd.lock");
        // A lock nobody has created yet is a free one.
        let running = match probe(&Resource::new("fgosd", path)) {
            Ok(found) => Some(matches!(found, Probe::Held)),
            Err(_) => None,
        };
        let installed = read_record(&machine).ok().flatten();
        Ok(Look {
            running,
            wish: machine.read_wanted().0.wish,
            binary: self.binary(installed.as_ref())?,
            installed,
            status: (running == Some(true))
                .then(|| machine.read_status().ok().flatten())
                .flatten(),
            guard: machine.read_guard().ok().flatten(),
        })
    }

    /// Where `project` stands on the daemon. Only after [`Self::look`] has answered.
    pub fn look_project(&self, project: &Path) -> Result<ProjectLook, String> {
        let entry = self.entry.project_state(project)?;
        let machine = self.machine()?;
        let stem = project_stem(project);
        let status = machine.read_status().ok().flatten();
        let pulsing = status.as_ref().is_some_and(|s| {
            s.running
                .iter()
                .any(|r| r.project == stem && alive(&r.process, s.boot_id.as_deref()))
        });
        let pulsed_ms = status
            .and_then(|mut s| s.projects.remove(&stem))
            .filter(|row| row.last_exit == Some(0))
            .and_then(|row| parse_rfc3339_millis(&row.last_end_at?))
            .and_then(|ms| u64::try_from(ms).ok());
        Ok(ProjectLook {
            entry,
            entry_written_ms: std::fs::metadata(machine.entry_path(&stem))
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
                .map(|at| at.as_millis() as u64),
            pulsed_ms,
            pulsing,
            old_timer: self.entry.has_old_timer(project),
            mover_lives: machine
                .read_mover(&stem)
                .is_some_and(|m| alive(&m.process, m.boot_id.as_deref())),
        })
    }

    /// The projects that still have their own pulse timer, each with why the daemon has not taken it over.
    pub fn own_timers(&self) -> Vec<(PathBuf, &'static str)> {
        timer::projects_with_timer(&self.entry.host)
            .into_iter()
            .filter(|project| project.is_dir())
            .map(|project| {
                let why = if self.ships_daemon(&project) {
                    "fgosd has not taken it over yet"
                } else {
                    "its active release ships no fgosd"
                };
                (project, why)
            })
            .collect()
    }

    /// Makes `fgosd` run. Deletes the wish to stop, which needs no free disk, and starts the OS entry when no
    /// guard is alive.
    pub fn start_daemon(&self) -> Result<(), String> {
        let (machine, _lock, binary) = self.wishing()?;
        if machine.read_wanted().0.wish != Wish::Run {
            forget_wish(&machine)?;
        }
        self.have_started(&machine, &binary)?;
        if within(self.up_within, || held(&machine, "fgosd")) {
            Ok(())
        } else {
            Err("fgosd did not start; see `fgos daemon status`".to_string())
        }
    }

    /// Ends the worker; the guard stays and waits.
    pub fn stop_daemon(&self) -> Result<(), String> {
        let (machine, _lock, _) = self.wishing()?;
        wish(&machine, Wish::Stop, None)?;
        if within(self.up_within, || !held(&machine, "fgosd")) {
            Ok(())
        } else {
            Err("fgosd was told to stop and still runs".to_string())
        }
    }

    /// Ends the worker for a new one. It never says "stopped": a worker started under another restart id ends.
    pub fn restart_daemon(&self) -> Result<(), String> {
        let (machine, _lock, binary) = self.wishing()?;
        let before = worker_of(&machine);
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |at| at.as_nanos());
        wish(
            &machine,
            Wish::Run,
            Some(format!("{}-{id}", std::process::id())),
        )?;
        self.have_started(&machine, &binary)?;
        if within(self.up_within, || {
            held(&machine, "fgosd")
                && worker_of(&machine).is_some_and(|w| Some(&w) != before.as_ref())
        }) {
            Ok(())
        } else {
            Err("fgosd did not restart; see `fgos daemon status`".to_string())
        }
    }

    /// What every wish needs: the account's own daemon, installed, under the install lock.
    fn wishing(&self) -> Result<(Machine, fgos_holder_lock::Handle, PathBuf), String> {
        if let Some(reason) = self.entry.skip_reason(None) {
            return Err(reason);
        }
        let machine = self.machine()?;
        let lock = lock(&machine)?;
        if machine.read_wanted().0.wish == Wish::Uninstall {
            return Err(
                "an uninstall of fgosd is unfinished; run `fgos daemon uninstall` or `fgos doctor --fix`"
                    .to_string(),
            );
        }
        let record =
            read_record(&machine)?.ok_or("fgosd is not installed; run `fgos doctor --fix`")?;
        let binary = self.binary(Some(&record))?;
        Ok((machine, lock, binary))
    }

    fn have_started(&self, machine: &Machine, binary: &Path) -> Result<(), String> {
        if held(machine, "fgosd-guard") {
            return Ok(());
        }
        self.start(machine, binary)
    }
}

/// The live worker the status file names.
fn worker_of(machine: &Machine) -> Option<ProcessRef> {
    let status = machine.read_status().ok().flatten()?;
    status
        .worker
        .filter(|worker| status.turns > 0 && alive(worker, status.boot_id.as_deref()))
}

fn wish(machine: &Machine, wish: Wish, restart_id: Option<String>) -> Result<(), String> {
    machine
        .write_wanted(&Wanted { wish, restart_id })
        .map_err(|e| format!("could not write the wish: {e}"))
}

fn forget_wish(machine: &Machine) -> Result<(), String> {
    match std::fs::remove_file(machine.dir().join("wanted.json")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("could not remove wanted.json: {e}"))
        }
        _ => Ok(()),
    }
}
