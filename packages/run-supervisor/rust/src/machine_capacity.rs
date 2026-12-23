//! The machine's capacity files and the project inbox that feeds them. This module is their only reader and
//! writer; every function takes its roots as arguments. It builds without the `supervise` feature, so the
//! coding pack can hand a test run to the inbox without linking any supervisor code.
//!
//! `<stateRoot>/capacity/`: `level.json` (the parallel level in force), `samples.jsonl` (about two days of
//! measurements), `hardware.json`, `runs.jsonl` (recorded test runs). `<main>/.fgos/runtime/capacity/inbox/`:
//! one file per test run of one project, **untrusted**: a confined worker may write anything there.
//!
//! The machine-wide files are rewritten whole, so their writers hold the machine's `lane-door` lock.
//! A `capacity` or `inbox` directory that is a link or not a directory is refused.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use fgos_holder_lock::{probe, Probe, Resource};
use fgos_process::facts::Hardware;
use serde::{Deserialize, Serialize};

/// The seat pool of the machine's workers, `<lockRoot>/lane/<k>.lock`.
pub const WORKER_POOL: &str = "lane";
/// The seat pool of the machine's leads and planners, `<lockRoot>/head-seat/<k>.lock`.
pub const HEAD_POOL: &str = "head-seat";

/// Pressure unreadable for this long puts the machine in [`Mode::Fixed`].
pub const UNREADABLE_FIXED_SECS: u64 = 600;

/// Regular inbox files one collection takes at most.
const FILES_PER_PASS: usize = 200;
/// The most bytes an inbox file (and the level file) may hold.
const FILE_CAP: u64 = 16 * 1024;
/// How long a temporary file of the inbox is left to its writer.
const TEMPORARY_GRACE_SECS: u64 = 3600;
const KEPT_RUNS: usize = 2000;
/// Two days of one sample a minute.
const KEPT_SAMPLES: usize = 2880;

/// `<stateRoot>/capacity`, the one way to it for every read and write; refused when linked or not a directory.
fn capacity_dir(state_root: &Path) -> io::Result<PathBuf> {
    let dir = state_root.join("capacity");
    real_dir(&dir)?;
    Ok(dir)
}

/// The inbox of the project whose main checkout is `main_root`.
pub fn inbox_dir(main_root: &Path) -> PathBuf {
    main_root
        .join(".fgos")
        .join("runtime")
        .join("capacity")
        .join("inbox")
}

/// `level.json`: the level in force. Times are epoch seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelRecord {
    pub level: u64,
    pub changed_at: u64,
    pub measured_at: u64,
    /// Since when pressure cannot be read; `None` while it can.
    pub unreadable_since: Option<u64>,
}

/// Whether the recorded level bounds the seats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The level is in force.
    Measured,
    /// Pressure has been unreadable too long: the fixed seat rules apply, the level is only remembered.
    Fixed,
}

/// The stored level and the mode at `now`; `None` ("no level", never level 0) when the file is missing or
/// unreadable.
pub fn read_level(state_root: &Path, now: u64) -> Option<(LevelRecord, Mode)> {
    let path = capacity_dir(state_root).ok()?.join("level.json");
    let bytes = fgos_durable_file::read_capped(&path, FILE_CAP).ok()?;
    let record: LevelRecord = serde_json::from_slice(&bytes).ok()?;
    if record.level == 0 {
        return None;
    }
    let fixed = record
        .unreadable_since
        .is_some_and(|since| now.saturating_sub(since) >= UNREADABLE_FIXED_SECS);
    let mode = if fixed { Mode::Fixed } else { Mode::Measured };
    Some((record, mode))
}

pub fn write_level(state_root: &Path, record: &LevelRecord) -> io::Result<()> {
    replace(
        &capacity_dir(state_root)?,
        "level.json",
        &serde_json::to_vec(record)?,
    )
}

/// Seats held in each pool; `None` when a pool cannot be read, never 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatsHeld {
    pub lane: Option<u64>,
    pub head_seat: Option<u64>,
}

impl SeatsHeld {
    /// Both pools together; `None` when either is unknown.
    pub fn total(&self) -> Option<u64> {
        Some(self.lane?.saturating_add(self.head_seat?))
    }
}

/// The held seats of both pools under `lock_root`.
pub fn seats_held(lock_root: &Path) -> SeatsHeld {
    SeatsHeld {
        lane: held_in(lock_root, WORKER_POOL),
        head_seat: held_in(lock_root, HEAD_POOL),
    }
}

fn held_in(lock_root: &Path, pool: &str) -> Option<u64> {
    Some(held_seats(lock_root, pool)?.len() as u64)
}

/// The seat numbers of `pool` whose lock is held; `None` when the pool cannot be read.
///
/// Every seat file is probed. The holder list is not asked: inside a sandbox's own pid namespace it is empty and
/// every seat would read free.
pub fn held_seats(lock_root: &Path, pool: &str) -> Option<Vec<u64>> {
    let entries = match fs::read_dir(lock_root.join(pool)) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let mut held = Vec::new();
    for entry in entries {
        let path = entry.ok()?.path();
        let seat = path
            .file_name()
            .and_then(|name| name.to_str()?.strip_suffix(".lock")?.parse::<u64>().ok());
        let Some(k) = seat else {
            continue;
        };
        if probe(&Resource::new(pool, path)).ok()? == Probe::Held {
            held.push(k);
        }
    }
    held.sort_unstable();
    Some(held)
}

/// One pressure resource at the moment of a sample.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SamplePressure {
    pub avg300: f64,
    pub total_us: u64,
}

/// One line of `samples.jsonl`; an unknown fact is null.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub at: u64,
    /// The project whose job took the sample.
    pub project: String,
    pub disk: Option<SamplePressure>,
    pub memory: Option<SamplePressure>,
    pub cpu: Option<SamplePressure>,
    pub memory_available_bytes: Option<u64>,
    pub disk_free_bytes: Option<u64>,
    pub seats: SeatsHeld,
}

pub fn append_sample(state_root: &Path, sample: &Sample) -> io::Result<()> {
    append_lines(
        &capacity_dir(state_root)?,
        "samples.jsonl",
        vec![serde_json::to_string(sample)?],
        KEPT_SAMPLES,
    )
}

/// The newest sample, `None` when there is none.
pub fn last_sample(state_root: &Path) -> io::Result<Option<Sample>> {
    let lines = read_lines(&capacity_dir(state_root)?.join("samples.jsonl"))?;
    Ok(lines
        .iter()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok()))
}

/// Writes `hardware.json` when it is missing or says something else; `true` when written.
pub fn record_hardware(state_root: &Path, hardware: &Hardware) -> io::Result<bool> {
    let dir = capacity_dir(state_root)?;
    let bytes = serde_json::to_vec(&serde_json::json!({
        "cores": hardware.cores,
        "cpuModel": hardware.cpu_model,
        "memoryTotalBytes": hardware.memory_total_bytes,
        "diskModel": hardware.disk_model,
        "diskSizeBytes": hardware.disk_size_bytes,
    }))?;
    if fs::read(dir.join("hardware.json")).is_ok_and(|old| old == bytes) {
        return Ok(false);
    }
    replace(&dir, "hardware.json", &bytes)?;
    Ok(true)
}

/// Mean pressure percent over a run; an unknown one is null.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunPressure {
    pub disk: Option<f64>,
    pub memory: Option<f64>,
    pub cpu: Option<f64>,
}

/// Seats held on the machine when the run started and ended; null when unknown, never 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunAgents {
    pub start: Option<u64>,
    pub end: Option<u64>,
}

/// One test run: an inbox file, and then a line of `runs.jsonl`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRecord {
    pub seconds: f64,
    #[serde(default)]
    pub cpu_seconds: Option<f64>,
    #[serde(default)]
    pub pressure: RunPressure,
    #[serde(default)]
    pub agents: RunAgents,
    /// The run counts as the machine's ordinary work.
    pub standard: bool,
}

impl RunRecord {
    fn in_range(&self) -> bool {
        let within = |value: Option<f64>, top: f64| value.is_none_or(|v| (0.0..=top).contains(&v));
        let agents = |value: Option<u64>| value.is_none_or(|v| v <= 10_000);
        self.seconds > 0.0
            && self.seconds <= 7.0 * 86_400.0
            && within(self.cpu_seconds, 1e8)
            && within(self.pressure.disk, 100.0)
            && within(self.pressure.memory, 100.0)
            && within(self.pressure.cpu, 100.0)
            && agents(self.agents.start)
            && agents(self.agents.end)
    }
}

fn parse_run(bytes: &[u8]) -> Option<RunRecord> {
    serde_json::from_slice(bytes)
        .ok()
        .filter(RunRecord::in_range)
}

/// The recorded runs, oldest first; a line that is not a valid record is left out.
pub fn read_runs(state_root: &Path) -> io::Result<Vec<RunRecord>> {
    let lines = read_lines(&capacity_dir(state_root)?.join("runs.jsonl"))?;
    Ok(lines
        .iter()
        .filter_map(|line| parse_run(line.as_bytes()))
        .collect())
}

/// Puts one run in the project's inbox: a temporary name first, then a rename. A linked `capacity` or `inbox`
/// directory is refused.
pub fn drop_run(main_root: &Path, run: &RunRecord) -> io::Result<()> {
    let inbox = inbox_dir(main_root);
    if !real_inbox(&inbox)? {
        fs::create_dir_all(&inbox)?;
    }
    let mut random = [0u8; 16];
    fgos_process::random::fill(&mut random)?;
    let name = format!("run-{:032x}.json", u128::from_le_bytes(random));
    replace(&inbox, &name, &serde_json::to_vec(run)?)
}

/// What one collection did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CollectReport {
    /// Records appended to `runs.jsonl`.
    pub collected: usize,
    /// Regular files deleted because they are no valid record.
    pub rejected: usize,
    /// Entries left in place: no readable regular file, or one that cannot be deleted.
    pub skipped: usize,
}

impl CollectReport {
    /// The one line a pass says about what it left in place.
    pub fn notice(&self) -> Option<String> {
        (self.skipped > 0).then(|| {
            format!(
                "capacity inbox: {} entries left in place (not a readable regular file, or not removable)",
                self.skipped
            )
        })
    }
}

/// Moves the project's inbox into the machine's `runs.jsonl`: at most [`FILES_PER_PASS`] regular files of at
/// most [`FILE_CAP`] bytes, each opened without following a link or blocking and typed on the open handle. The
/// caller holds the machine's `lane-door` lock, since `runs.jsonl` is rewritten. `now` is epoch seconds.
pub fn collect_runs(state_root: &Path, main_root: &Path, now: u64) -> io::Result<CollectReport> {
    // Before any inbox file is read: a refused destination keeps them all.
    let capacity = capacity_dir(state_root)?;
    let mut report = CollectReport::default();
    let inbox = inbox_dir(main_root);
    if !real_inbox(&inbox)? {
        return Ok(report);
    }
    let mut lines = Vec::new();
    let mut read = Vec::new();
    for entry in fs::read_dir(&inbox)? {
        if read.len() >= FILES_PER_PASS {
            break;
        }
        let path = entry?.path();
        let Ok((file, meta)) = open_regular(&path) else {
            report.skipped += 1;
            continue;
        };
        let temporary = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(fgos_durable_file::is_own_temporary);
        if temporary && age_secs(&meta, now) < TEMPORARY_GRACE_SECS {
            continue;
        }
        let mut bytes = Vec::new();
        if file.take(FILE_CAP + 1).read_to_end(&mut bytes).is_err() {
            report.skipped += 1;
            continue;
        }
        match parse_run(&bytes).filter(|_| bytes.len() as u64 <= FILE_CAP) {
            // Written back from the parsed record: nothing else of the file reaches the machine's file.
            Some(run) => lines.push(serde_json::to_string(&run)?),
            None => report.rejected += 1,
        }
        read.push(path);
    }
    report.collected = lines.len();
    if !lines.is_empty() {
        append_lines(&capacity, "runs.jsonl", lines, KEPT_RUNS)?;
    }
    for path in read {
        if fs::remove_file(path).is_err() {
            report.skipped += 1;
        }
    }
    Ok(report)
}

/// Whether the inbox exists; an error when it or its parent is a link or not a directory.
fn real_inbox(inbox: &Path) -> io::Result<bool> {
    let parent = inbox.parent().unwrap_or(inbox);
    Ok(real_dir(parent)? && real_dir(inbox)?)
}

/// Whether `dir` exists; an error when it is a link or not a directory.
fn real_dir(dir: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(dir) {
        Ok(meta) if meta.is_dir() => Ok(true),
        Ok(_) => Err(io::Error::other(format!(
            "refused: {} is not a real directory",
            dir.display()
        ))),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err),
    }
}

fn open_regular(path: &Path) -> io::Result<(File, fs::Metadata)> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    let file = {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)?
    };
    #[cfg(windows)]
    let file = fgos_durable_file::open_no_reparse(&mut options, path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    Ok((file, meta))
}

/// Seconds since the file changed; a time that cannot be read counts as just now.
fn age_secs(meta: &fs::Metadata, now: u64) -> u64 {
    meta.modified()
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |at| now.saturating_sub(at.as_secs()))
}

fn replace(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    fgos_durable_file::replace_durably(dir, name, bytes)
        .map(|_| ())
        .map_err(|err| io::Error::other(err.to_string()))
}

/// The non-empty lines of a file; none when it does not exist.
fn read_lines(path: &Path) -> io::Result<Vec<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes)
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(err),
    }
}

/// Appends `new` and keeps the newest `keep` lines, replacing the file whole.
fn append_lines(dir: &Path, name: &str, new: Vec<String>, keep: usize) -> io::Result<()> {
    let mut lines = read_lines(&dir.join(name))?;
    lines.extend(new);
    let from = lines.len().saturating_sub(keep);
    let mut text = lines[from..].join("\n");
    text.push('\n');
    replace(dir, name, text.as_bytes())
}
