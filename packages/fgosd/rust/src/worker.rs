//! `fgosd run`: the worker. One loop reads the machine's files, asks the pure rules what to do, starts pulses
//! and writes the status. It never opens a project's own files.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use fgos_fgosd::decide::{HangWatch, Pulses, HANG_TURN_MS, LOOK_MS};
use fgos_fgosd::files::{
    Problem, ProjectEntry, ProjectStatus, RunningPulse, Status, StatusWriter, Wish,
};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts::{self, ProcTuple};
use fgos_process::interrupt;
use fgos_process::supervised::{spawn_supervised, wait_any, SupervisedChild, SupervisedSpawn};
use fgos_process::ProcId;

use crate::image::{self, log, now_ms, now_text, Watched};
use crate::keeper::{Keeper, STARTING_LOOK};
use crate::{pulse, Context, EXIT_LOCK_HELD};

/// How long the worker waits for its lock: an old worker may still be ending.
const LOCK_WAIT_MS: u64 = 1_000;
/// Between two samples of the worker's own memory.
const MEMORY_SAMPLE_MS: u64 = 600_000;
/// What is kept of the output of a failed pulse.
const OUTPUT_KEPT: u64 = 4 * 1024;
/// A directory changed this recently is read again: two writes may share one time.
const SETTLED: Duration = Duration::from_secs(3);
const EXIT_HANG: i32 = 95;

/// A pulse that has not been seen to end.
struct Pulse {
    /// `None` for a pulse an earlier worker started: it can be watched by identity, never reaped.
    child: Option<SupervisedChild>,
    identity: Option<ProcTuple>,
    started_ms: u64,
}

/// How a pulse ended.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    /// Reaped, with its exit code unless a signal ended it.
    Reaped(Option<i32>),
    /// An inherited pulse is gone.
    Unknown,
}

impl Pulse {
    fn ended(&mut self) -> Option<End> {
        match &mut self.child {
            Some(child) => match child.try_wait() {
                Ok(Some(status)) => Some(End::Reaped(status.code())),
                _ => None,
            },
            None => {
                let identity = self.identity.as_ref()?;
                (facts::identity_of(identity.pid).as_ref() != Some(identity))
                    .then_some(End::Unknown)
            }
        }
    }

    /// The pulse process alone: what it started lives on.
    fn kill(&mut self) {
        match (&mut self.child, &self.identity) {
            (Some(child), _) => drop(child.kill()),
            (None, Some(identity)) => drop(signal_by_identity(identity, Signal::Kill)),
            (None, None) => {}
        }
    }
}

/// The project entries, read again only when their directory changed.
#[derive(Default)]
struct Entries {
    read_at: Option<SystemTime>,
    projects: BTreeMap<String, ProjectEntry>,
    problems: Vec<Problem>,
}

impl Entries {
    fn refresh(&mut self, context: &Context) {
        let changed = std::fs::metadata(context.machine.dir().join("projects"))
            .and_then(|meta| meta.modified())
            .ok();
        let settled = changed.is_some_and(|at| at.elapsed().is_ok_and(|age| age > SETTLED));
        if settled && changed == self.read_at {
            return;
        }
        let (entries, problems) = context.machine.read_entries();
        self.projects = entries.into_iter().map(|e| (e.stem.clone(), e)).collect();
        self.problems = problems;
        self.read_at = changed;
    }
}

struct Worker<'a> {
    context: &'a Context,
    pulses: Pulses,
    running: BTreeMap<String, Pulse>,
    projects: BTreeMap<String, ProjectStatus>,
}

pub fn run(context: &Context) -> u8 {
    let machine = &context.machine;
    let _lock = match image::lock(machine, "fgosd", LOCK_WAIT_MS) {
        Ok(lock) => lock,
        Err(reason) => {
            eprintln!("fgosd run: {reason}");
            return EXIT_LOCK_HELD;
        }
    };
    let started = image::own_path().and_then(|path| Ok((image::own_digest(&path)?, path)));
    let (digest, path) = match started {
        Ok(started) => started,
        Err(error) => {
            log(
                machine,
                &format!("worker cannot read its own file: {error}"),
            );
            return 1;
        }
    };
    let me = facts::self_identity();
    let boot_id = facts::boot_id();
    let beats = Arc::new(AtomicU64::new(0));
    watch_for_a_hang(context, Arc::clone(&beats));

    let mut worker = Worker::restore(context, &boot_id);
    let restart_id = machine.read_wanted().0.restart_id;
    let mut own_file = Watched::new(path);
    let mut entries = Entries::default();
    let mut writer = StatusWriter::default();
    let mut parts = Keeper::restore(context, &boot_id);
    // Asked to stop, the worker stops its parts before it ends.
    let _caught = interrupt::catch();
    let memory = || facts::private_bytes(ProcId(std::process::id()));
    let memory_start = memory();
    let (mut memory_now, mut sampled) = (memory_start, now_ms());
    let started_at = now_text();
    let mut turns = 0;
    let mut looked = None;
    log(machine, "worker started");

    loop {
        let now = now_ms();
        worker.reap();
        if interrupt::take().is_some() {
            log(machine, "worker ends: asked to stop");
            parts.stop_all();
            return 0;
        }
        if looked.is_none_or(|at| now >= at + LOOK_MS) {
            let wanted = machine.read_wanted().0;
            // A worker whose guard is gone ends by itself on a stop, a restart or a replaced file.
            if wanted.wish != Wish::Run
                || wanted.restart_id != restart_id
                || own_file.digest().is_some_and(|now| now != digest)
            {
                log(machine, "worker ends: stopped, restarted or replaced");
                parts.stop_all();
                return 0;
            }
            entries.refresh(context);
            looked = Some(now);
        }
        let stems: Vec<String> = entries.projects.keys().cloned().collect();
        let running: Vec<String> = worker.running.keys().cloned().collect();
        let decision = worker.pulses.decide(Wish::Run, &stems, &running, now);
        for stem in &decision.stop {
            if let Some(pulse) = worker.running.get_mut(stem) {
                log(machine, &format!("{stem}: pulse over its limit, stopped"));
                pulse.kill();
            }
        }
        for stem in &decision.start {
            if let Some(entry) = entries.projects.get(stem) {
                worker.start(entry, now);
            }
        }
        for stem in decision.still_running {
            worker.projects.entry(stem).or_default().note = Some("last pulse still running".into());
        }

        // Never waits, so a part cannot delay a pulse or another part.
        let parts_wake = parts.turn(context, now);

        if now >= sampled + MEMORY_SAMPLE_MS {
            (memory_now, sampled) = (memory(), now);
        }
        turns += 1;
        worker.projects.retain(|stem, _| {
            entries.projects.contains_key(stem) || worker.running.contains_key(stem)
        });
        let status = Status {
            at: now_text(),
            boot_id: boot_id.clone(),
            worker: me.as_ref().map(image::process_ref),
            version: env!("CARGO_PKG_VERSION").into(),
            digest: digest.clone(),
            started_at: started_at.clone(),
            turns,
            memory_start_bytes: memory_start,
            memory_bytes: memory_now,
            projects: worker.projects.clone(),
            running: worker.running_view(),
            parts: parts.view(),
            problems: entries.problems.clone(),
        };
        // A failed write (a full disk) is made again by the next turn.
        let _ = writer.write(machine, &status);
        beats.fetch_add(1, Ordering::Relaxed);

        let mut sleep = Duration::from_millis(decision.wake_in.min(parts_wake).clamp(1, LOOK_MS));
        if parts.starting() {
            sleep = sleep.min(STARTING_LOOK);
        }
        let mut children: Vec<&mut SupervisedChild> = worker
            .running
            .values_mut()
            .filter_map(|pulse| pulse.child.as_mut())
            .chain(parts.children())
            .collect();
        if wait_any(&mut children, sleep).is_err() {
            std::thread::sleep(sleep);
        }
    }
}

impl<'a> Worker<'a> {
    /// Take over what an earlier worker recorded, so no pulse is sent twice.
    fn restore(context: &'a Context, boot_id: &Option<String>) -> Self {
        let status = context
            .machine
            .read_status()
            .ok()
            .flatten()
            .unwrap_or_default();
        let same_boot = status.boot_id == *boot_id;
        let running: BTreeMap<String, Pulse> = status
            .running
            .iter()
            .filter(|_| same_boot)
            .filter_map(|recorded| {
                let identity = facts::identity_of(ProcId(recorded.process.pid))?;
                (identity.start_time == recorded.process.start_time).then(|| {
                    let pulse = Pulse {
                        child: None,
                        identity: Some(identity),
                        started_ms: recorded.started_ms,
                    };
                    (recorded.project.clone(), pulse)
                })
            })
            .collect();
        let last: Vec<(String, u64)> = status
            .projects
            .iter()
            .filter_map(|(stem, row)| Some((stem.clone(), row.last_start_ms?)))
            .collect();
        let alive: Vec<(String, u64)> = running
            .iter()
            .map(|(stem, pulse)| (stem.clone(), pulse.started_ms))
            .collect();
        Self {
            context,
            pulses: Pulses::restore(same_boot, &last, &alive, now_ms()),
            running,
            projects: status.projects,
        }
    }

    fn output_path(&self, stem: &str) -> PathBuf {
        self.context
            .machine
            .dir()
            .join("output")
            .join(format!("{stem}.log"))
    }

    fn start(&mut self, entry: &ProjectEntry, now: u64) {
        let dir = self.context.machine.dir();
        let output = self.output_path(&entry.stem);
        let spawned = std::fs::create_dir_all(dir.join("output"))
            .and_then(|()| File::create(&output))
            .and_then(|output| {
                let program = image::own_path()?;
                spawn_supervised(&SupervisedSpawn {
                    argv: vec![
                        program.into_os_string(),
                        "pulse".into(),
                        entry.stem.clone().into(),
                        "--home".into(),
                        self.context.home.clone().into_os_string(),
                    ],
                    // Never the project: a directory that does not answer would hold up this loop.
                    cwd: dir.clone(),
                    env: environment(entry),
                    output: Some(&output),
                    input: false,
                })
            });
        let row = self.projects.entry(entry.stem.clone()).or_default();
        row.last_start_ms = Some(now);
        row.last_start_at = Some(now_text());
        match spawned {
            Ok(child) => {
                row.note = None;
                let pulse = Pulse {
                    identity: facts::identity_of_child(ProcId(child.id())),
                    child: Some(child),
                    started_ms: now,
                };
                self.running.insert(entry.stem.clone(), pulse);
            }
            Err(error) => {
                let line = format!("pulse could not be started: {error}");
                log(&self.context.machine, &format!("{}: {line}", entry.stem));
                row.note = Some(line);
            }
        }
    }

    fn reap(&mut self) {
        let ended: Vec<(String, End)> = self
            .running
            .iter_mut()
            .filter_map(|(stem, pulse)| Some((stem.clone(), pulse.ended()?)))
            .collect();
        for (stem, end) in ended {
            self.running.remove(&stem);
            let output = self.output_path(&stem);
            let row = self.projects.entry(stem).or_default();
            row.last_end_at = Some(now_text());
            row.last_exit = match end {
                End::Reaped(code) => code,
                End::Unknown => None,
            };
            row.note = match end {
                End::Unknown => Some("ended, exit unknown".into()),
                End::Reaped(Some(0)) => None,
                End::Reaped(code) => Some(
                    code.and_then(pulse::reason_of)
                        .unwrap_or("pulse failed")
                        .into(),
                ),
            };
            match end {
                End::Reaped(Some(0)) => drop(std::fs::remove_file(output)),
                _ => keep_tail(&output),
            }
        }
    }

    fn running_view(&self) -> Vec<RunningPulse> {
        self.running
            .iter()
            .filter_map(|(stem, pulse)| {
                Some(RunningPulse {
                    project: stem.clone(),
                    process: image::process_ref(pulse.identity.as_ref()?),
                    started_ms: pulse.started_ms,
                })
            })
            .collect()
    }
}

/// The environment the OS gave `fgosd`, with the entry's variables laid over it.
fn environment(entry: &ProjectEntry) -> Vec<(OsString, OsString)> {
    // Windows names its variables without regard to case.
    let same = |name: &OsStr, set: &str| {
        if cfg!(windows) {
            name.eq_ignore_ascii_case(set)
        } else {
            name == OsStr::new(set)
        }
    };
    let laid = &entry.env;
    std::env::vars_os()
        .filter(|(name, _)| !laid.keys().any(|set| same(name, set)))
        .chain(laid.iter().map(|(name, value)| (name.into(), value.into())))
        .collect()
}

/// Keep only the end of a failed pulse's output.
fn keep_tail(output: &Path) {
    let tail = || -> std::io::Result<()> {
        let mut file = File::open(output)?;
        let length = file.metadata()?.len();
        if length <= OUTPUT_KEPT {
            return Ok(());
        }
        file.seek(SeekFrom::Start(length - OUTPUT_KEPT))?;
        let mut kept = Vec::new();
        file.take(OUTPUT_KEPT).read_to_end(&mut kept)?;
        std::fs::write(output, kept)
    };
    let _ = tail();
}

/// A loop that stops turning ends the process, and the guard starts another.
fn watch_for_a_hang(context: &Context, beats: Arc<AtomicU64>) {
    let machine = context.machine.clone();
    std::thread::spawn(move || {
        let mut watch = HangWatch::default();
        loop {
            std::thread::sleep(Duration::from_millis(HANG_TURN_MS));
            if watch.turn(beats.load(Ordering::Relaxed)) {
                log(&machine, "worker hung, ending");
                std::process::exit(EXIT_HANG);
            }
        }
    });
}
