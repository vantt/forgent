//! The files of `fgosd` (`packages/fgosd/contracts/machine-files.v1.json`), under
//! `<home>/.local/state/fgos/fgosd/`: the account's default state root, whatever `FGOS_STATE_HOME` says, so
//! one account has one daemon.
//!
//! A broken file is never fatal: a reader answers what it could read and a [`Problem`] for the rest. An
//! unknown field is ignored; an unknown version `v` is a problem.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

/// The version every file carries under `v`.
pub const VERSION: u64 = 1;
/// The largest file a reader opens.
pub const FILE_CAP: u64 = 64 * 1024;
/// The most project entries read; the rest are reported.
pub const PROJECT_CAP: usize = 256;
/// The most rejected digests `installed.json` keeps, newest last.
pub const REJECTED_CAP: usize = 8;

/// Where one account's `fgosd` keeps its files and locks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    state_root: PathBuf,
}

/// A file, or a directory, a reader could not use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The file or directory.
    pub file: PathBuf,
    /// Why it was not used.
    pub reason: String,
}

/// One project of the machine: where it is and what its pulse needs in the environment. Never a program: the
/// program is the project's own active release, asked at each pulse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectEntry {
    /// The file name without `.json`; the project's key everywhere in `fgosd`.
    pub stem: String,
    /// The project directory, absolute.
    pub directory: PathBuf,
    /// Variables laid over the inherited environment of the pulse.
    pub env: BTreeMap<String, String>,
}

/// The helper that waits to remove one project's old timer (`move/<stem>.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mover {
    /// The helper process.
    pub process: ProcessRef,
    /// Its boot.
    pub boot_id: Option<String>,
}

/// What the owner wants of `fgosd`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Wish {
    /// Pulse. Also what an absent file means, so starting never needs free disk.
    #[default]
    Run,
    /// End the worker; the guard waits.
    Stop,
    /// End the worker because `fgosd` is being removed.
    Uninstall,
}

/// `wanted.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wanted {
    /// The wish.
    pub wish: Wish,
    /// A new value asks for one restart of the worker.
    pub restart_id: Option<String>,
}

/// `installed.json`: the installed binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledBinary {
    /// Digest of the installed file.
    pub digest: String,
    /// Time of the source commit it was built from, when its release says.
    pub source_time: Option<String>,
    /// `true` once it has come up (`good`); `false` while being tried (`trying`).
    pub good: bool,
    /// Digests that failed to come up.
    pub rejected: Vec<String>,
    /// Where the binary is; `None` in a record that does not say.
    pub path: Option<PathBuf>,
    /// While `trying`: the proved binary kept beside it.
    pub previous: Option<PreviousBinary>,
}

/// The binary a replacement can go back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviousBinary {
    /// Digest of the kept file.
    pub digest: String,
    /// Time of its source commit, when known.
    pub source_time: Option<String>,
}

/// A process named so that a reused pid is not taken for it. The boot id is kept beside it by the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRef {
    /// Process id.
    pub pid: u32,
    /// Start time as the platform writes it.
    pub start_time: String,
}

/// The last pulse of one project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectStatus {
    /// Monotonic milliseconds of the start, meaningful only under the file's boot id.
    pub last_start_ms: Option<u64>,
    /// The same instant as wall-clock text, for people only.
    pub last_start_at: Option<String>,
    /// Wall-clock text of the last end a worker saw.
    pub last_end_at: Option<String>,
    /// Exit code of that end; `None` when it is not known.
    pub last_exit: Option<i32>,
    /// What the worker has to say about the project, such as why no pulse ran.
    pub note: Option<String>,
}

/// A pulse that was running when the status was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningPulse {
    /// Stem of the project.
    pub project: String,
    /// The pulse process.
    pub process: ProcessRef,
    /// Monotonic milliseconds of its start, under the file's boot id.
    pub started_ms: u64,
}

/// One part as the worker last saw it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartStatus {
    /// `missing`, `off`, `starting`, `ready`, `stopping`, `waiting` or `cannot-stop`.
    pub state: String,
    /// The part's process, while there is one.
    pub process: Option<ProcessRef>,
    /// Starts after the first one of this worker.
    pub restarts: u64,
    /// Wall-clock text of the last end a worker saw.
    pub last_death_at: Option<String>,
    /// How that process ended.
    pub last_death: Option<String>,
    /// Why it is not up: the missing file, or the last line it printed before it ended.
    pub reason: Option<String>,
}

/// `status.json`: a view written by the worker. The lock `fgosd.lock` is the truth of whether it runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    /// Wall-clock text of the write.
    pub at: String,
    /// Boot the monotonic values belong to; `None` where the platform has no boot id.
    pub boot_id: Option<String>,
    /// The worker that wrote it.
    pub worker: Option<ProcessRef>,
    /// Version of the worker's binary.
    pub version: String,
    /// Digest of the worker's running binary.
    pub digest: String,
    /// Wall-clock text of the worker's start.
    pub started_at: String,
    /// Loop turns the worker has finished.
    pub turns: u64,
    /// The worker's own private memory when it started.
    pub memory_start_bytes: Option<u64>,
    /// The same, at the last sample.
    pub memory_bytes: Option<u64>,
    /// Per project stem.
    pub projects: BTreeMap<String, ProjectStatus>,
    /// Pulses running at the write.
    pub running: Vec<RunningPulse>,
    /// Per part name.
    pub parts: BTreeMap<String, PartStatus>,
    /// Files the worker skipped.
    pub problems: Vec<Problem>,
}

/// `guard.json`: a view saying which guard runs and how its worker has fared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardView {
    /// The guard process.
    pub process: ProcessRef,
    /// Its boot.
    pub boot_id: Option<String>,
    /// Version of the guard's binary.
    pub version: String,
    /// Digest of the guard's running binary.
    pub digest: String,
    /// Workers started after the first one.
    pub restarts: u64,
    /// Wall-clock text of the last death of a worker.
    pub last_death_at: Option<String>,
    /// How that worker ended.
    pub last_death: Option<String>,
}

impl Machine {
    /// The files of the account whose own home directory is `account_home`.
    pub fn of_home(account_home: &Path) -> Self {
        Self {
            state_root: account_home.join(".local").join("state").join("fgos"),
        }
    }

    /// The `<lockRoot>` of the `fgosd` rows of the lock registry.
    pub fn lock_root(&self) -> PathBuf {
        self.state_root.join("locks")
    }

    /// The directory of the files.
    pub fn dir(&self) -> PathBuf {
        self.state_root.join("fgosd")
    }

    /// The project entry `stem`, or why it cannot be used.
    pub fn read_entry(&self, stem: &str) -> Result<ProjectEntry, String> {
        let file = self.entry_path(stem);
        entry_of(&file, &read_value(&file)?.ok_or("no such project entry")?)
    }

    /// The file of the project entry `stem`.
    pub fn entry_path(&self, stem: &str) -> PathBuf {
        self.dir().join("projects").join(format!("{stem}.json"))
    }

    /// Every usable project entry, ordered by stem.
    pub fn read_entries(&self) -> (Vec<ProjectEntry>, Vec<Problem>) {
        entries_in(self.dir().join("projects"))
    }

    /// The copy of the entries an uninstall leaves beside the folder it deletes.
    fn kept_dir(&self) -> PathBuf {
        self.state_root.join("fgosd-kept")
    }

    /// Copy every project entry beside the folder of the files; an earlier copy of another project stays.
    pub fn keep_entries(&self) -> io::Result<()> {
        for entry in self.read_entries().0 {
            write_entry_at(&self.kept_path(&entry.stem), &entry)?;
        }
        Ok(())
    }

    fn kept_path(&self, stem: &str) -> PathBuf {
        self.kept_dir().join(format!("{stem}.json"))
    }

    /// Every usable kept entry.
    pub fn kept_entries(&self) -> Vec<ProjectEntry> {
        entries_in(self.kept_dir()).0
    }

    /// The kept entry `stem`, when there is a usable one.
    pub fn read_kept(&self, stem: &str) -> Option<ProjectEntry> {
        let file = self.kept_path(stem);
        entry_of(&file, &read_value(&file).ok()??).ok()
    }

    /// Delete the kept entry `stem`, if any.
    pub fn forget_kept(&self, stem: &str) -> io::Result<()> {
        match std::fs::remove_file(self.kept_path(stem)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn mover_path(&self, stem: &str) -> PathBuf {
        self.dir().join("move").join(format!("{stem}.json"))
    }

    /// The recorded move helper of the project `stem`; an unusable record reads as none.
    pub fn read_mover(&self, stem: &str) -> Option<Mover> {
        read_file(&self.mover_path(stem), |value| {
            Ok(Mover {
                process: process_of(value)?,
                boot_id: optional_text(value, "bootId")?,
            })
        })
        .ok()?
    }

    /// Record the move helper of the project `stem`; a view, so no disk flush.
    pub fn write_mover(&self, stem: &str, mover: &Mover) -> io::Result<()> {
        let mut value = process_value(&mover.process);
        value["v"] = json!(VERSION);
        put(&mut value, "bootId", mover.boot_id.as_deref());
        swap(&self.mover_path(stem), value.to_string().as_bytes())
    }

    /// Replace one project's entry durably.
    pub fn write_entry(&self, entry: &ProjectEntry) -> io::Result<()> {
        write_entry_at(&self.entry_path(&entry.stem), entry)
    }

    /// The owner's wish. An unreadable file is reported and reads as absent.
    pub fn read_wanted(&self) -> (Wanted, Option<Problem>) {
        let file = self.dir().join("wanted.json");
        match read_file(&file, wanted_of) {
            Ok(wanted) => (wanted.unwrap_or_default(), None),
            Err(problem) => (Wanted::default(), Some(problem)),
        }
    }

    /// Replace the wish durably.
    pub fn write_wanted(&self, wanted: &Wanted) -> io::Result<()> {
        let wish = match wanted.wish {
            Wish::Run => "run",
            Wish::Stop => "stop",
            Wish::Uninstall => "uninstall",
        };
        let mut value = json!({ "v": VERSION, "wish": wish });
        put(&mut value, "restartId", wanted.restart_id.as_deref());
        replace(&self.dir().join("wanted.json"), &value)
    }

    /// The installed binary, or `None` where none is recorded.
    pub fn read_installed(&self) -> Result<Option<InstalledBinary>, Problem> {
        read_file(&self.dir().join("installed.json"), installed_of)
    }

    /// Replace the record of the installed binary durably, keeping the newest rejected digests.
    pub fn write_installed(&self, installed: &InstalledBinary) -> io::Result<()> {
        let skip = installed.rejected.len().saturating_sub(REJECTED_CAP);
        let mut value = json!({
            "v": VERSION,
            "digest": installed.digest,
            "state": if installed.good { "good" } else { "trying" },
            "rejected": installed.rejected[skip..],
        });
        put(&mut value, "sourceTime", installed.source_time.as_deref());
        put(
            &mut value,
            "path",
            installed.path.as_deref().and_then(Path::to_str),
        );
        if let Some(previous) = &installed.previous {
            let mut kept = json!({ "digest": previous.digest });
            put(&mut kept, "sourceTime", previous.source_time.as_deref());
            value["previous"] = kept;
        }
        replace(&self.dir().join("installed.json"), &value)
    }

    /// The last status written, or `None` where there is none.
    pub fn read_status(&self) -> Result<Option<Status>, Problem> {
        read_file(&self.dir().join("status.json"), status_of)
    }

    /// Which guard wrote `guard.json`.
    pub fn read_guard(&self) -> Result<Option<GuardView>, Problem> {
        read_file(&self.dir().join("guard.json"), |value| {
            Ok(GuardView {
                process: process_of(value)?,
                boot_id: optional_text(value, "bootId")?,
                version: text(value, "version")?,
                digest: text(value, "digest")?,
                restarts: number(value, "restarts")?,
                last_death_at: optional_text(value, "lastDeathAt")?,
                last_death: optional_text(value, "lastDeath")?,
            })
        })
    }

    /// Replace `guard.json`; a view, so no disk flush.
    pub fn write_guard(&self, guard: &GuardView) -> io::Result<()> {
        let mut value = process_value(&guard.process);
        value["v"] = json!(VERSION);
        value["version"] = json!(guard.version);
        value["digest"] = json!(guard.digest);
        value["restarts"] = json!(guard.restarts);
        put(&mut value, "bootId", guard.boot_id.as_deref());
        put(&mut value, "lastDeathAt", guard.last_death_at.as_deref());
        put(&mut value, "lastDeath", guard.last_death.as_deref());
        swap(&self.dir().join("guard.json"), value.to_string().as_bytes())
    }
}

/// Writes `status.json` without a disk flush and keeps a write that failed (a full disk) for the next turn.
#[derive(Debug, Default)]
pub struct StatusWriter {
    pending: Option<Vec<u8>>,
}

impl StatusWriter {
    /// Replace the status; a newer one supersedes a pending one.
    pub fn write(&mut self, machine: &Machine, status: &Status) -> io::Result<()> {
        self.pending = Some(status_value(status).to_string().into_bytes());
        self.retry(machine)
    }

    /// Write what is still pending.
    pub fn retry(&mut self, machine: &Machine) -> io::Result<()> {
        if let Some(bytes) = &self.pending {
            swap(&machine.dir().join("status.json"), bytes)?;
            self.pending = None;
        }
        Ok(())
    }

    /// Whether a write is still owed.
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }
}

fn write_entry_at(file: &Path, entry: &ProjectEntry) -> io::Result<()> {
    let value = json!({
        "v": VERSION,
        "directory": entry.directory.to_str().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "project directory is not UTF-8")
        })?,
        "env": entry.env,
    });
    replace(file, &value)
}

fn entries_in(dir: PathBuf) -> (Vec<ProjectEntry>, Vec<Problem>) {
    let mut entries = Vec::new();
    let mut problems = Vec::new();
    let listing = match std::fs::read_dir(&dir) {
        Ok(listing) => listing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return (entries, problems),
        Err(error) => {
            problems.push(problem(&dir, error.to_string()));
            return (entries, problems);
        }
    };
    let mut files: Vec<PathBuf> = listing
        .filter_map(|item| item.ok().map(|item| item.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    for extra in files.split_off(files.len().min(PROJECT_CAP)) {
        problems.push(problem(&extra, format!("more than {PROJECT_CAP} projects")));
    }
    for file in files {
        match read_value(&file) {
            Ok(Some(value)) => match entry_of(&file, &value) {
                Ok(entry) => entries.push(entry),
                Err(reason) => problems.push(problem(&file, reason)),
            },
            // Removed between the listing and the read.
            Ok(None) => {}
            Err(reason) => problems.push(problem(&file, reason)),
        }
    }
    (entries, problems)
}

fn problem(file: &Path, reason: impl Into<String>) -> Problem {
    Problem {
        file: file.to_path_buf(),
        reason: reason.into(),
    }
}

/// The JSON of `file`, checked for its version; `None` when there is no file.
fn read_value(file: &Path) -> Result<Option<Value>, String> {
    let bytes = match fgos_durable_file::read_capped(file, FILE_CAP) {
        Ok(bytes) => bytes,
        Err(fgos_durable_file::ReadCappedError::Io(error))
            if error.kind() == io::ErrorKind::NotFound =>
        {
            return Ok(None)
        }
        Err(error) => return Err(format!("unreadable: {error:?}")),
    };
    let value: Value = serde_json::from_slice(&bytes).map_err(|e| format!("not JSON: {e}"))?;
    if value["v"] != VERSION {
        return Err(format!("unknown version: {}", value["v"]));
    }
    Ok(Some(value))
}

fn read_file<T>(
    file: &Path,
    parse: impl FnOnce(&Value) -> Result<T, String>,
) -> Result<Option<T>, Problem> {
    read_value(file)
        .and_then(|value| value.as_ref().map(parse).transpose())
        .map_err(|reason| problem(file, reason))
}

fn text(value: &Value, key: &str) -> Result<String, String> {
    value[key]
        .as_str()
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("`{key}` must be a non-empty string"))
}

fn optional_text(value: &Value, key: &str) -> Result<Option<String>, String> {
    match &value[key] {
        Value::Null => Ok(None),
        _ => text(value, key).map(Some),
    }
}

fn number(value: &Value, key: &str) -> Result<u64, String> {
    value[key]
        .as_u64()
        .ok_or_else(|| format!("`{key}` must be a whole number"))
}

fn put(value: &mut Value, key: &str, text: Option<&str>) {
    if let Some(text) = text {
        value[key] = json!(text);
    }
}

fn entry_of(file: &Path, value: &Value) -> Result<ProjectEntry, String> {
    let stem = file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or("file name is not UTF-8")?
        .to_owned();
    let directory = PathBuf::from(text(value, "directory")?);
    if !directory.is_absolute() {
        return Err("`directory` must be absolute".into());
    }
    let env = value["env"]
        .as_object()
        .ok_or("`env` must be an object")?
        .iter()
        .map(|(name, value)| {
            let value = value
                .as_str()
                .ok_or_else(|| format!("`env.{name}` must be a string"))?;
            if name.is_empty() || name.contains(['=', '\0']) || value.contains('\0') {
                return Err(format!("`env.{name}` is not a variable"));
            }
            Ok((name.clone(), value.to_owned()))
        })
        .collect::<Result<_, String>>()?;
    Ok(ProjectEntry {
        stem,
        directory,
        env,
    })
}

fn wanted_of(value: &Value) -> Result<Wanted, String> {
    let wish = match value["wish"].as_str() {
        Some("run") => Wish::Run,
        Some("stop") => Wish::Stop,
        Some("uninstall") => Wish::Uninstall,
        _ => return Err("`wish` must be run, stop or uninstall".into()),
    };
    Ok(Wanted {
        wish,
        restart_id: optional_text(value, "restartId")?,
    })
}

fn installed_of(value: &Value) -> Result<InstalledBinary, String> {
    let good = match value["state"].as_str() {
        Some("good") => true,
        Some("trying") => false,
        _ => return Err("`state` must be trying or good".into()),
    };
    let rejected = value["rejected"]
        .as_array()
        .ok_or("`rejected` must be a list")?
        .iter()
        .map(|digest| digest.as_str().map(str::to_owned))
        .collect::<Option<_>>()
        .ok_or("`rejected` must hold strings")?;
    Ok(InstalledBinary {
        digest: text(value, "digest")?,
        source_time: optional_text(value, "sourceTime")?,
        good,
        rejected,
        path: optional_text(value, "path")?.map(PathBuf::from),
        previous: match &value["previous"] {
            Value::Null => None,
            kept => Some(PreviousBinary {
                digest: text(kept, "digest")?,
                source_time: optional_text(kept, "sourceTime")?,
            }),
        },
    })
}

fn process_of(value: &Value) -> Result<ProcessRef, String> {
    Ok(ProcessRef {
        pid: u32::try_from(number(value, "pid")?).map_err(|_| "`pid` is out of range")?,
        start_time: text(value, "startTime")?,
    })
}

fn process_value(process: &ProcessRef) -> Value {
    json!({ "pid": process.pid, "startTime": process.start_time })
}

fn status_value(status: &Status) -> Value {
    let projects: Map<String, Value> = status
        .projects
        .iter()
        .map(|(stem, project)| {
            let mut row = json!({});
            if let Some(ms) = project.last_start_ms {
                row["lastStartMs"] = json!(ms);
            }
            put(&mut row, "lastStartAt", project.last_start_at.as_deref());
            put(&mut row, "lastEndAt", project.last_end_at.as_deref());
            if let Some(exit) = project.last_exit {
                row["lastExit"] = json!(exit);
            }
            put(&mut row, "note", project.note.as_deref());
            (stem.clone(), row)
        })
        .collect();
    let running: Vec<Value> = status
        .running
        .iter()
        .map(|pulse| {
            let mut row = process_value(&pulse.process);
            row["project"] = json!(pulse.project);
            row["startedMs"] = json!(pulse.started_ms);
            row
        })
        .collect();
    let parts: Map<String, Value> = status
        .parts
        .iter()
        .map(|(name, part)| {
            let mut row = part
                .process
                .as_ref()
                .map_or_else(|| json!({}), process_value);
            row["state"] = json!(part.state);
            row["restarts"] = json!(part.restarts);
            put(&mut row, "lastDeathAt", part.last_death_at.as_deref());
            put(&mut row, "lastDeath", part.last_death.as_deref());
            put(&mut row, "reason", part.reason.as_deref());
            (name.clone(), row)
        })
        .collect();
    let problems: Vec<Value> = status
        .problems
        .iter()
        .take(PROJECT_CAP)
        .map(|p| json!({ "file": p.file.to_string_lossy(), "reason": p.reason }))
        .collect();
    let mut value = json!({
        "v": VERSION,
        "at": status.at,
        "version": status.version,
        "digest": status.digest,
        "startedAt": status.started_at,
        "turns": status.turns,
        "projects": projects,
        "running": running,
        "parts": parts,
        "problems": problems,
    });
    put(&mut value, "bootId", status.boot_id.as_deref());
    if let Some(bytes) = status.memory_start_bytes {
        value["memoryStartBytes"] = json!(bytes);
    }
    if let Some(bytes) = status.memory_bytes {
        value["memoryBytes"] = json!(bytes);
    }
    if let Some(worker) = &status.worker {
        value["worker"] = process_value(worker);
    }
    value
}

fn status_of(value: &Value) -> Result<Status, String> {
    let projects = value["projects"]
        .as_object()
        .ok_or("`projects` must be an object")?
        .iter()
        .map(|(stem, row)| {
            Ok((
                stem.clone(),
                ProjectStatus {
                    last_start_ms: row["lastStartMs"].as_u64(),
                    last_start_at: optional_text(row, "lastStartAt")?,
                    last_end_at: optional_text(row, "lastEndAt")?,
                    last_exit: row["lastExit"]
                        .as_i64()
                        .and_then(|exit| i32::try_from(exit).ok()),
                    note: optional_text(row, "note")?,
                },
            ))
        })
        .collect::<Result<_, String>>()?;
    let running = value["running"]
        .as_array()
        .ok_or("`running` must be a list")?
        .iter()
        .map(|row| {
            Ok(RunningPulse {
                project: text(row, "project")?,
                process: process_of(row)?,
                started_ms: number(row, "startedMs")?,
            })
        })
        .collect::<Result<_, String>>()?;
    // A status written before there were parts has none.
    let parts = value["parts"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, row)| {
            Ok((
                name.clone(),
                PartStatus {
                    state: text(row, "state")?,
                    process: match &row["pid"] {
                        Value::Null => None,
                        _ => Some(process_of(row)?),
                    },
                    restarts: number(row, "restarts")?,
                    last_death_at: optional_text(row, "lastDeathAt")?,
                    last_death: optional_text(row, "lastDeath")?,
                    reason: optional_text(row, "reason")?,
                },
            ))
        })
        .collect::<Result<_, String>>()?;
    let problems = value["problems"]
        .as_array()
        .ok_or("`problems` must be a list")?
        .iter()
        .map(|row| {
            Ok(problem(
                Path::new(&text(row, "file")?),
                text(row, "reason")?,
            ))
        })
        .collect::<Result<_, String>>()?;
    let worker = match &value["worker"] {
        Value::Null => None,
        worker => Some(process_of(worker)?),
    };
    Ok(Status {
        at: text(value, "at")?,
        boot_id: optional_text(value, "bootId")?,
        worker,
        version: text(value, "version")?,
        digest: text(value, "digest")?,
        started_at: text(value, "startedAt")?,
        turns: number(value, "turns")?,
        memory_start_bytes: value["memoryStartBytes"].as_u64(),
        memory_bytes: value["memoryBytes"].as_u64(),
        projects,
        running,
        parts,
        problems,
    })
}

/// The file kept beside an installed binary to run when that one cannot: `<path>.prev`.
pub fn previous_of(binary: &Path) -> PathBuf {
    let mut name = binary.as_os_str().to_owned();
    name.push(".prev");
    PathBuf::from(name)
}

fn parent_of(file: &Path) -> io::Result<(&Path, &str)> {
    file.parent()
        .zip(file.file_name().and_then(|name| name.to_str()))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a file name"))
}

/// Replace durably: the old or the new file survives a power cut.
fn replace(file: &Path, value: &Value) -> io::Result<()> {
    let (dir, name) = parent_of(file)?;
    std::fs::create_dir_all(dir)?;
    fgos_durable_file::replace_durably(dir, name, value.to_string().as_bytes())
        .map(drop)
        .map_err(|error| io::Error::other(format!("{error:?}")))
}

/// Replace atomically without a disk flush. Each view has one writer, so one temporary name serves.
fn swap(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let (dir, name) = parent_of(file)?;
    std::fs::create_dir_all(dir)?;
    let temporary = dir.join(format!(".{name}.tmp"));
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(&temporary, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decide::tests::scratch;

    #[test]
    fn every_file_reads_back_as_it_was_written() {
        let home = scratch("round-trip");
        let machine = Machine::of_home(&home);
        assert_eq!(machine.read_entries(), (vec![], vec![]));
        assert_eq!(machine.read_wanted(), (Wanted::default(), None));
        assert_eq!(machine.read_installed(), Ok(None));

        let entry = ProjectEntry {
            stem: "one".into(),
            directory: home.join("project"),
            env: [("PATH".to_owned(), "/opt/bin".to_owned())].into(),
        };
        machine.write_entry(&entry).unwrap();
        assert_eq!(machine.read_entries(), (vec![entry], vec![]));

        let wanted = Wanted {
            wish: Wish::Stop,
            restart_id: Some("r1".into()),
        };
        machine.write_wanted(&wanted).unwrap();
        assert_eq!(machine.read_wanted(), (wanted, None));

        let installed = InstalledBinary {
            digest: "d".into(),
            source_time: Some("2026-01-01T00:00:00Z".into()),
            good: false,
            rejected: (0..REJECTED_CAP + 2).map(|n| n.to_string()).collect(),
            path: Some(home.join("bin").join("fgosd")),
            previous: Some(PreviousBinary {
                digest: "c".into(),
                source_time: None,
            }),
        };
        machine.write_installed(&installed).unwrap();
        let read = machine.read_installed().unwrap().unwrap();
        assert_eq!(read.rejected, installed.rejected[2..]);
        assert!(!read.good);
        assert_eq!(
            (read.path, read.previous),
            (installed.path.clone(), installed.previous.clone())
        );

        let process = ProcessRef {
            pid: 7,
            start_time: "99".into(),
        };
        let status = Status {
            at: "noon".into(),
            boot_id: Some("boot".into()),
            worker: Some(process.clone()),
            version: "1".into(),
            digest: "d".into(),
            started_at: "noon".into(),
            turns: 3,
            memory_start_bytes: Some(1),
            memory_bytes: Some(2),
            projects: [(
                "one".to_owned(),
                ProjectStatus {
                    last_start_ms: Some(5),
                    last_start_at: Some("noon".into()),
                    last_end_at: Some("noon".into()),
                    last_exit: Some(1),
                    note: Some("last pulse still running".into()),
                },
            )]
            .into(),
            running: vec![RunningPulse {
                project: "one".into(),
                process: process.clone(),
                started_ms: 5,
            }],
            parts: [(
                "a".to_owned(),
                PartStatus {
                    state: "ready".into(),
                    process: Some(process.clone()),
                    restarts: 1,
                    last_death_at: Some("noon".into()),
                    last_death: Some("exit status: 1".into()),
                    reason: Some("why".into()),
                },
            )]
            .into(),
            problems: vec![problem(Path::new("/x"), "broken")],
        };
        StatusWriter::default().write(&machine, &status).unwrap();
        assert_eq!(machine.read_status(), Ok(Some(status)));

        let guard = GuardView {
            process,
            boot_id: None,
            version: "1".into(),
            digest: "d".into(),
            restarts: 2,
            last_death_at: Some("noon".into()),
            last_death: Some("exit status: 1".into()),
        };
        machine.write_guard(&guard).unwrap();
        assert_eq!(machine.read_guard(), Ok(Some(guard)));
        std::fs::remove_dir_all(home).unwrap();
    }
}
