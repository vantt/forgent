//! Installs, replaces and puts back `fgosd`, the machine daemon a release ships. Moving a project from its
//! old timer is in [`crate::daemon_move`], removing the daemon in [`crate::daemon_uninstall`], the owner's
//! start, stop and restart and the look at what runs in [`crate::daemon_control`].
//!
//! [`InstallEnv::ensure`] is the door a release activation reaches; [`InstallEnv::replace`] is what its
//! detached process runs. Both serialise on the `fgosd-install` lock. A binary is recorded in `installed.json`
//! as `trying` before it is put in place and as `good` only once it has come up, so a door that dies at any
//! step leaves a record the next call settles. `<path>.prev` only ever receives a binary that came up.
//!
//! A replacement needs no service manager and writes no `wanted.json`: the running guard sees the new file.
//! Nothing here touches the OS or a file when the environment is not the account's own
//! ([`EntryEnv::skip_reason`]).

use crate::daemon_bus;
use crate::daemon_entry::{Done, EntryEnv, State};
use crate::machine_binary::{self, sha256_hex, Shipped, ShippedError};
use fgos_fgosd::files::{previous_of, InstalledBinary, Machine, PreviousBinary, ProcessRef, Wish};
use fgos_holder_lock::{acquire, probe, Acquire, Handle, Mode, Probe, Resource, Wait};
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use fgos_process::facts;
use fgos_process::spawn::{run_bounded, Outcome as Ran};
use fgos_process::ProcId;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The longest wait for another install, replacement or removal to end.
const LOCK_WAIT: Duration = Duration::from_secs(180);
/// How long a new binary has to come up.
const UP_WITHIN: Duration = Duration::from_secs(30);
/// How long the previous binary has: the Windows task starts it again only each minute.
const BACK_WITHIN: Duration = Duration::from_secs(if cfg!(windows) { 90 } else { 30 });
/// How long a new binary has to say what it is.
const VERSION_WITHIN: Duration = Duration::from_secs(15);
/// How long the move helper waits for the first good pulse.
const MOVE_WITHIN: Duration = Duration::from_secs(15 * 60);
pub(crate) const LOOK: Duration = Duration::from_millis(200);
pub(crate) const BINARY: &str = if cfg!(windows) { "fgosd.exe" } else { "fgosd" };
/// The activated release the door installs from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub dir: PathBuf,
    pub artifact_digest: String,
}

/// What a call did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing was looked at or changed, and why.
    Skipped(String),
    /// The release ships no `fgosd`.
    NotShipped,
    /// The project has no enabled job, so it has no entry.
    NoJobs,
    /// `fgosd` is as it should be.
    Unchanged,
    Installed,
    /// A newer binary is being put in place by the detached process.
    Replacing,
    Replaced,
}

/// A point after which the process may die and the next call must still settle what it left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Kept,
    Recorded,
    Placed,
    ProjectWritten,
    Started,
    HandedOver,
    /// An uninstall has said so in `wanted.json`.
    UninstallWished,
    EntryRemoved,
    Ended,
    BinaryRemoved,
}

/// The machine, the account and what the caller supplies.
pub struct InstallEnv<'a> {
    pub entry: EntryEnv<'a>,
    /// Where a first install puts the binary; later calls use the recorded path.
    pub install_dir: PathBuf,
    /// The machine release store, which is never written.
    pub store_root: PathBuf,
    /// Whether the project's scheduler has a job to run.
    pub jobs_enabled: &'a dyn Fn(&Path) -> Result<bool, String>,
    /// The command that runs [`Self::replace`]; the release directory and its digest are appended.
    pub replacer: Vec<OsString>,
    /// The command that runs [`Self::await_move`]; the project directory is appended.
    pub mover: Vec<OsString>,
    /// Starts a command so that it outlives the caller, and answers its process id.
    pub detach: &'a dyn Fn(&[OsString]) -> Result<u32, String>,
    /// How long [`Self::await_move`] waits for the first good pulse.
    pub move_within: Duration,
    pub up_within: Duration,
    pub back_within: Duration,
    /// Called after each [`Step`].
    pub step: &'a dyn Fn(Step),
}

fn detach(argv: &[OsString]) -> Result<u32, String> {
    let cwd = std::env::temp_dir();
    fgos_process::spawn_detached(argv, &cwd, &[], &[], None)
        .map_err(|e| format!("could not start a detached process: {e}"))
}

impl<'a> InstallEnv<'a> {
    /// The real machine. `None` when no home directory is known.
    pub fn system(
        jobs_enabled: &'a dyn Fn(&Path) -> Result<bool, String>,
        replacer: Vec<OsString>,
        mover: Vec<OsString>,
    ) -> Option<InstallEnv<'a>> {
        Some(InstallEnv {
            entry: EntryEnv::system()?,
            install_dir: machine_binary::installers_bin_dir(|name| std::env::var_os(name))?,
            store_root: crate::store::resolve_machine_release_store_root(),
            jobs_enabled,
            replacer,
            mover,
            detach: &detach,
            move_within: MOVE_WITHIN,
            up_within: UP_WITHIN,
            back_within: BACK_WITHIN,
            step: &|_| {},
        })
    }

    /// Makes `fgosd` installed, running and listing `project`. A newer binary of `release` is handed to the
    /// detached replacement; this call does not wait for it. An uninstall cut short is finished first, and a
    /// project that still has its old timer gets a detached helper that removes it after the first good pulse.
    pub fn ensure(&self, project: &Path, release: &Release) -> Result<Outcome, String> {
        if let Some(reason) = self.entry.skip_reason(Some(project)) {
            return Ok(Outcome::Skipped(reason));
        }
        let machine = self.machine()?;
        let lock = lock(&machine)?;
        if machine.read_wanted().0.wish == Wish::Uninstall {
            self.remove_all(&machine)?;
        }
        self.settle(&machine)?;
        if !(self.jobs_enabled)(project)? {
            self.entry.remove_project(project)?;
            return Ok(Outcome::NoJobs);
        }
        let Some(shipped) = shipped(release)? else {
            return Ok(Outcome::NotShipped);
        };
        let Some(mut record) = read_record(&machine)? else {
            let done = self.first_install(&machine, project, release, &shipped)?;
            self.open_move(&machine, project)?;
            return Ok(done);
        };
        let binary = self.binary(Some(&record))?;
        self.entry.write_project(project)?;
        (self.step)(Step::ProjectWritten);
        self.keep_started(&machine, &binary)?;
        self.open_move(&machine, project)?;
        let change = wanted(&record, &shipped);
        // Where `fgosd` is replaced too, the replacement puts the bus in place; a release whose `fgosd` did not
        // come up brings no bus.
        if change != Change::Binary && !record.rejected.contains(&shipped.digest) {
            self.bus(&machine, &binary, release, false);
        }
        match change {
            Change::None => Ok(Outcome::Unchanged),
            Change::Time => {
                record.source_time = shipped.created_at;
                write_record(&machine, &record)?;
                Ok(Outcome::Unchanged)
            }
            Change::Binary => {
                drop(lock);
                let mut argv = self.replacer.clone();
                argv.push(release.dir.clone().into_os_string());
                argv.push(release.artifact_digest.clone().into());
                (self.detach)(&argv)?;
                (self.step)(Step::HandedOver);
                Ok(Outcome::Replacing)
            }
        }
    }

    /// Puts the newer binary of `release` in place and keeps it only if it comes up.
    pub fn replace(&self, release: &Release) -> Result<Outcome, String> {
        if let Some(reason) = self.entry.skip_reason(None) {
            return Ok(Outcome::Skipped(reason));
        }
        let machine = self.machine()?;
        let _lock = lock(&machine)?;
        if machine.read_wanted().0.wish == Wish::Uninstall {
            return Ok(Outcome::Unchanged);
        }
        self.settle(&machine)?;
        let Some(shipped) = shipped(release)? else {
            return Ok(Outcome::NotShipped);
        };
        let Some(mut record) = read_record(&machine)? else {
            return Ok(Outcome::Unchanged);
        };
        if wanted(&record, &shipped) != Change::Binary {
            return Ok(Outcome::Unchanged);
        }
        let binary = self.binary(Some(&record))?;
        // Best effort: where none comes up, the installed file may be the broken part.
        self.have_guard(&machine, &binary);
        if let Err(why) = runs(&binary, "fgosd", &shipped) {
            // Only a machine on which the installed binary works says something against the new one.
            if file_digest(&binary).is_some_and(|installed| up(&machine, &installed)) {
                record.rejected.push(shipped.digest.clone());
                write_record(&machine, &record)?;
            }
            return Err(format!(
                "fgosd {} does not run ({why}); {} stays",
                named(&shipped.digest, shipped.created_at.as_deref()),
                named(&record.digest, record.source_time.as_deref())
            ));
        }
        let installed = std::fs::read(&binary).map_err(|e| unreadable(&binary, e))?;
        let previous = if record.good && sha256_hex(&installed) == record.digest {
            machine_binary::keep_previous(&binary, &installed)
                .map_err(|e| format!("could not keep {}: {e}", binary.display()))?;
            (self.step)(Step::Kept);
            Some(PreviousBinary {
                digest: record.digest.clone(),
                source_time: record.source_time.clone(),
            })
        } else {
            // What is there never came up: the kept file stays the one to go back to.
            record.previous.take().or_else(|| {
                file_digest(&previous_of(&binary)).map(|digest| PreviousBinary {
                    digest,
                    source_time: None,
                })
            })
        };
        let trying = InstalledBinary {
            digest: shipped.digest.clone(),
            source_time: shipped.created_at.clone(),
            good: false,
            rejected: record.rejected,
            path: Some(binary.clone()),
            previous,
        };
        write_record(&machine, &trying)?;
        (self.step)(Step::Recorded);
        self.bus(&machine, &binary, release, true);
        place(&binary, &shipped.bytes)?;
        (self.step)(Step::Placed);
        self.have_guard(&machine, &binary);
        self.judge(&machine, trying)?;
        Ok(Outcome::Replaced)
    }

    fn first_install(
        &self,
        machine: &Machine,
        project: &Path,
        release: &Release,
        shipped: &Shipped,
    ) -> Result<Outcome, String> {
        self.entry.manager_answers().map_err(|e| {
            format!("the service manager does not answer, so fgosd was not installed: {e}")
        })?;
        let binary = self.binary(None)?;
        if let Some(dir) = binary.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        }
        runs(&binary, "fgosd", shipped)
            .map_err(|why| format!("the release's fgosd does not run: {why}"))?;
        let trying = InstalledBinary {
            digest: shipped.digest.clone(),
            source_time: shipped.created_at.clone(),
            good: false,
            rejected: Vec::new(),
            path: Some(binary.clone()),
            previous: None,
        };
        write_record(machine, &trying)?;
        (self.step)(Step::Recorded);
        place(&binary, &shipped.bytes)?;
        (self.step)(Step::Placed);
        self.bus(machine, &binary, release, false);
        self.entry.write_project(project)?;
        (self.step)(Step::ProjectWritten);
        if let Err(why) = self.start(machine, &binary) {
            self.discard(machine, &binary)?;
            return Err(format!("fgosd was not installed: {why}"));
        }
        (self.step)(Step::Started);
        self.judge(machine, trying)?;
        Ok(Outcome::Installed)
    }

    /// Finishes what a call that died left behind.
    fn settle(&self, machine: &Machine) -> Result<(), String> {
        let Some(mut record) = read_record(machine)? else {
            return Ok(());
        };
        let binary = self.binary(Some(&record))?;
        let kept = previous_of(&binary);
        if !binary.exists() {
            match std::fs::read(&kept) {
                Ok(bytes) => place(&binary, &bytes)?,
                Err(_) => return remove_record(machine),
            }
        }
        if record.good {
            return Ok(());
        }
        let installed =
            file_digest(&binary).ok_or_else(|| format!("{} is unreadable", binary.display()))?;
        // The record was written and the file never swapped, or it was already put back.
        if let Some(previous) = record.previous.take_if(|p| p.digest == installed) {
            record.digest = previous.digest;
            record.source_time = previous.source_time;
            record.good = true;
            daemon_bus::put_back(machine, &binary)?;
            return write_record(machine, &record);
        }
        record.digest = installed;
        if !held(machine, "fgosd-guard") {
            // Without a service manager nothing can be judged, so nothing is changed.
            self.entry
                .manager_answers()
                .map_err(|e| format!("an unfinished install cannot be judged: {e}"))?;
            self.have_guard(machine, &binary);
        }
        self.judge(machine, record)
    }

    /// Keeps the binary of `trying` if it comes up, else goes back to the previous one.
    fn judge(&self, machine: &Machine, mut trying: InstalledBinary) -> Result<(), String> {
        let binary = self.binary(Some(&trying))?;
        if within(self.up_within, || up(machine, &trying.digest)) {
            trying.good = true;
            trying.previous = None;
            daemon_bus::keep(machine)?;
            return write_record(machine, &trying);
        }
        let new = named(&trying.digest, trying.source_time.as_deref());
        let Some(previous) = trying.previous.clone() else {
            self.discard(machine, &binary)?;
            return Err(format!(
                "fgosd {new} did not come up, so it was removed again"
            ));
        };
        let old = named(&previous.digest, previous.source_time.as_deref());
        let newer = std::fs::read(&binary).map_err(|e| unreadable(&binary, e))?;
        let kept = previous_of(&binary);
        let older = std::fs::read(&kept).map_err(|e| unreadable(&kept, e))?;
        if sha256_hex(&older) != previous.digest {
            return Err(format!(
                "fgosd {new} did not come up and {} no longer holds {old}",
                kept.display()
            ));
        }
        place(&binary, &older)?;
        self.have_guard(machine, &binary);
        if !within(self.back_within, || up(machine, &previous.digest)) {
            place(&binary, &newer)?;
            return Err(format!(
                "neither fgosd {new} nor {old} came up, so the machine is at fault; {new} stays installed and is not rejected"
            ));
        }
        // A bus that cannot go back is left where it is: the record of `fgosd` must still be settled.
        if let Err(why) = daemon_bus::put_back(machine, &binary) {
            eprintln!("fgosd: {why}");
        }
        trying.rejected.push(trying.digest.clone());
        trying.digest = previous.digest;
        trying.source_time = previous.source_time;
        trying.good = true;
        trying.previous = None;
        write_record(machine, &trying)?;
        Err(format!("fgosd {new} did not come up; {old} is back"))
    }

    /// The bus beside `binary`. What fails here is said and left to the next call: it never fails `fgosd`.
    fn bus(&self, machine: &Machine, binary: &Path, release: &Release, with_daemon: bool) {
        if let Err(why) = daemon_bus::install(machine, binary, release, with_daemon) {
            eprintln!("fgosd: {why}");
        }
    }

    /// Takes back a first install: the file first, so that a guard that runs ends its worker and itself.
    fn discard(&self, machine: &Machine, binary: &Path) -> Result<(), String> {
        #[cfg(windows)]
        let gone = machine_binary::move_aside(binary);
        #[cfg(not(windows))]
        let gone = std::fs::remove_file(binary);
        gone.map_err(|e| format!("could not remove {}: {e}", binary.display()))?;
        daemon_bus::remove(machine, binary)?;
        within(self.up_within, || !held(machine, "fgosd-guard"));
        self.entry.remove()?;
        remove_record(machine)
    }

    /// Writes the OS entry, or starts a current one whose guard does not run.
    pub(crate) fn start(&self, machine: &Machine, binary: &Path) -> Result<(), String> {
        match self.entry.write(binary)? {
            Done::Skipped(reason) => Err(reason),
            Done::Unchanged if !held(machine, "fgosd-guard") => self.entry.start(),
            _ => Ok(()),
        }
    }

    /// The door's look at an installed `fgosd`: its entry is as written now and its guard runs. A shell without
    /// a service manager leaves a running one alone.
    fn keep_started(&self, machine: &Machine, binary: &Path) -> Result<(), String> {
        if !held(machine, "fgosd-guard") {
            if self.entry.manager_answers().is_ok() {
                self.start(machine, binary)?;
            }
        } else if self.entry.state(binary)? != State::Current
            && self.entry.manager_answers().is_ok()
        {
            self.entry.write(binary)?;
        }
        Ok(())
    }

    fn have_guard(&self, machine: &Machine, binary: &Path) {
        if !held(machine, "fgosd-guard") && self.start(machine, binary).is_ok() {
            within(self.up_within, || held(machine, "fgosd-guard"));
        }
    }

    pub(crate) fn machine(&self) -> Result<Machine, String> {
        self.entry
            .account_home
            .as_deref()
            .map(Machine::of_home)
            .ok_or_else(|| "the account database names no home directory".to_string())
    }

    /// The recorded path, else the installers' folder; never inside the release store.
    pub(crate) fn binary(&self, record: Option<&InstalledBinary>) -> Result<PathBuf, String> {
        let binary = record
            .and_then(|r| r.path.clone())
            .unwrap_or_else(|| self.install_dir.join(BINARY));
        let store =
            std::fs::canonicalize(&self.store_root).unwrap_or_else(|_| self.store_root.clone());
        let real = std::fs::canonicalize(&binary).unwrap_or_else(|_| binary.clone());
        if !binary.is_absolute() || real.starts_with(&store) {
            return Err(format!(
                "fgosd is not installed at {}: it must be an absolute path outside the release store",
                binary.display()
            ));
        }
        Ok(binary)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Change {
    None,
    /// The same bytes built from a newer commit.
    Time,
    Binary,
}

/// What `shipped` asks of the recorded binary: only a strictly newer one replaces it, never a rejected one, and
/// a release that says no time only installs where nothing is. A record with no time is older than any time.
fn wanted(record: &InstalledBinary, shipped: &Shipped) -> Change {
    let newer = newer(shipped.created_at.as_deref(), record.source_time.as_deref());
    if !newer || record.rejected.contains(&shipped.digest) {
        Change::None
    } else if shipped.digest == record.digest {
        Change::Time
    } else {
        Change::Binary
    }
}

/// Whether the commit time `new` is strictly after `old`; no time is older than any time.
pub(crate) fn newer(new: Option<&str>, old: Option<&str>) -> bool {
    let millis = |time: Option<&str>| time.and_then(parse_rfc3339_millis);
    match (millis(new), millis(old)) {
        (Some(new), Some(old)) => new > old,
        (new, _) => new.is_some(),
    }
}

fn shipped(release: &Release) -> Result<Option<Shipped>, String> {
    machine_binary::shipped(&release.dir, &release.artifact_digest, |manifest| {
        manifest.fgosd_file()
    })
    .map_err(|e| match e {
        ShippedError::Unverified(why) => format!("fgosd-release-unverified: {why}"),
        ShippedError::Unreadable { path, source } => unreadable(&path, source),
    })
}

/// Where a new `binary` is tried: beside it, `.new` before the platform's suffix.
pub(crate) fn candidate_of(binary: &Path) -> PathBuf {
    let stem = binary.file_stem().unwrap_or_default().to_string_lossy();
    binary.with_file_name(format!("{stem}.new{}", std::env::consts::EXE_SUFFIX))
}

/// Runs the new binary from a name of its own, beside where it will be, and checks that it says it is `name`.
pub(crate) fn runs(binary: &Path, name: &str, shipped: &Shipped) -> Result<(), String> {
    let candidate = candidate_of(binary);
    place(&candidate, &shipped.bytes)?;
    let vars: Vec<(String, String)> = std::env::var("SystemRoot")
        .map(|root| vec![("SystemRoot".to_string(), root)])
        .unwrap_or_default();
    let args = ["--version".to_string(), "--json".to_string()];
    let ran = run_bounded(&candidate, &args, &vars, None, None, VERSION_WITHIN);
    let _ = std::fs::remove_file(&candidate);
    let answer = match ran {
        Ok(Ran::Exited(out)) if out.status.success() => out.stdout,
        Ok(Ran::Exited(out)) => return Err(format!("it ended with {}", out.status)),
        Ok(Ran::TimedOut { .. }) => return Err("it did not answer in time".to_string()),
        Err(e) => return Err(format!("it cannot start: {e}")),
    };
    let answer: serde_json::Value =
        serde_json::from_slice(&answer).map_err(|e| format!("its version is not JSON: {e}"))?;
    if answer["name"] != name {
        return Err(format!("it does not say it is {name}"));
    }
    Ok(())
}

fn place(binary: &Path, bytes: &[u8]) -> Result<(), String> {
    machine_binary::place(binary, bytes)
        .map_err(|e| format!("could not write {}: {e}", binary.display()))
}

fn unreadable(path: &Path, error: std::io::Error) -> String {
    format!("could not read {}: {error}", path.display())
}

fn file_digest(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|bytes| sha256_hex(&bytes))
}

/// A binary as a person can tell it apart: every build carries the same version number.
fn named(digest: &str, time: Option<&str>) -> String {
    let short = crate::init::short_digest(digest);
    match time {
        Some(time) => format!("{short} of {time}"),
        None => short,
    }
}

pub(crate) fn read_record(machine: &Machine) -> Result<Option<InstalledBinary>, String> {
    machine
        .read_installed()
        .map_err(|p| format!("{}: {}", p.file.display(), p.reason))
}

fn write_record(machine: &Machine, record: &InstalledBinary) -> Result<(), String> {
    machine
        .write_installed(record)
        .map_err(|e| format!("could not record the installed fgosd: {e}"))
}

fn remove_record(machine: &Machine) -> Result<(), String> {
    match std::fs::remove_file(machine.dir().join("installed.json")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("could not remove installed.json: {e}"))
        }
        _ => Ok(()),
    }
}

/// The `fgosd-install` lock, waited for.
pub(crate) fn lock(machine: &Machine) -> Result<Handle, String> {
    let root = machine.lock_root();
    fgos_holder_lock::state_root::create_state_root(&root).map_err(|e| e.to_string())?;
    let resource = Resource::new("fgosd-install", root.join("fgosd-install.lock"));
    let wait = Wait::Ms(LOCK_WAIT.as_millis() as u64);
    match acquire(&resource, Mode::Ex, wait, 0) {
        Acquire::Acquired(handle) => Ok(handle),
        other => Err(format!("another fgosd install holds its lock: {other:?}")),
    }
}

pub(crate) fn held(machine: &Machine, name: &str) -> bool {
    let path = machine.lock_root().join(format!("{name}.lock"));
    matches!(probe(&Resource::new(name, path)), Ok(Probe::Held))
}

/// Whether what a view names is that live process of this boot.
pub(crate) fn alive(process: &ProcessRef, boot_id: Option<&str>) -> bool {
    boot_id == facts::boot_id().as_deref()
        && facts::identity_of(ProcId(process.pid))
            .is_some_and(|found| found.start_time == process.start_time)
}

/// Whether the binary `digest` is up: its worker holds the lock and has finished a turn; while the owner has
/// stopped `fgosd`, its guard runs.
fn up(machine: &Machine, digest: &str) -> bool {
    if machine.read_wanted().0.wish == Wish::Stop {
        return held(machine, "fgosd-guard")
            && machine.read_guard().ok().flatten().is_some_and(|guard| {
                guard.digest == digest && alive(&guard.process, guard.boot_id.as_deref())
            });
    }
    held(machine, "fgosd")
        && machine.read_status().ok().flatten().is_some_and(|status| {
            status.digest == digest
                && status.turns > 0
                && status
                    .worker
                    .is_some_and(|worker| alive(&worker, status.boot_id.as_deref()))
        })
}

/// Looks until `done` or until `limit` has passed.
pub(crate) fn within(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    loop {
        if done() {
            return true;
        }
        if start.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(LOOK);
    }
}
