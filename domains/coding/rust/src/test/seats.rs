//! Test seats: the one ceiling on tests running at once on this machine, all runs together. A seat is a kernel lock
//! `test-seat-<k>` beside the `full-suite` queue, so a holder that dies frees it at once. A run takes free seats up to
//! its `parallel` after its suite and compile seat, hands their number down to the tests it starts (which take none),
//! and between two batches gives them back when another run waits.

use super::run::note_wait;
use crate::settings::{MachineSettings, TestSettings};
use fgos_holder_lock::{acquire, holders, lock_path, Acquire, HoldersList, Mode, Resource, Wait};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The number of tests at once a run hands to what it starts: set, a run inside takes no seat of any kind.
pub const SEATS_ENV: &str = "FGOS_TEST_PARALLEL";
/// What a run that cannot open the seats (a sandbox) runs at once.
pub const UNOPENABLE_PARALLEL: u64 = 2;
/// About how long one batch holds its seats: the recorded test time of one batch, for each seat that runs it.
pub const BATCH_MILLIS: u64 = 300_000;
/// How many units of unknown time make one batch.
pub const BATCH_UNTIMED_UNITS: u64 = 20;
/// How often a waiting run tries the seats again.
const POLL: Duration = Duration::from_millis(500);
/// How long a run that gave its seats back leaves them to the waiting ones before it asks again.
const HAND_OVER: Duration = Duration::from_secs(10);
/// The seat name of the file every waiting run holds shared.
const WAITING: &str = "wait";

/// The seats of one run: the machine's limits, where the locks are and what the run's parent handed down.
#[derive(Debug, Clone)]
pub struct TestSeats {
    root: PathBuf,
    ceiling: u64,
    inherited: Option<u64>,
    off: bool,
    wait_file: Option<PathBuf>,
    /// How many runs compile at once on this machine.
    pub compiles_at_once: u64,
    /// How long a run waits for a compile seat before it goes on without one.
    pub compile_seat_wait: Duration,
}

/// The seats a run holds; dropping it frees them.
#[derive(Debug)]
pub struct Held {
    handles: Vec<fgos_holder_lock::Handle>,
    count: u64,
    /// The number is a limit the tests started must keep to.
    hand_down: bool,
    wanted: u64,
    /// How long the run waited for its first seat.
    pub waited: Duration,
}

impl Held {
    /// How many tests the run starts at once; 0 when a signal ended the wait.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// The variable that hands the number to the tests the run starts.
    pub fn variable(&self) -> Option<(String, String)> {
        (self.hand_down && self.count > 0).then(|| (SEATS_ENV.to_owned(), self.count.to_string()))
    }

    /// Between two batches: gives the seats back when another run waits for one, then takes them again.
    pub fn give_way(&mut self, seats: &TestSeats) {
        if self.handles.is_empty() || !seats.someone_waits() {
            return;
        }
        eprintln!(
            "coding test: another run waits for test seats -- giving {} back between two batches.",
            self.count
        );
        self.handles.clear();
        let since = Instant::now();
        while seats.someone_waits() && since.elapsed() < HAND_OVER {
            std::thread::sleep(POLL);
        }
        let waited = self.waited;
        *self = seats.take(self.wanted);
        self.waited += waited;
    }
}

fn cores() -> u64 {
    std::thread::available_parallelism().map_or(1, |n| n.get() as u64)
}

impl TestSeats {
    /// The seats whose locks are under `lock_root`, with the limits of `machine` and nothing read from the
    /// environment.
    pub fn at(lock_root: &Path, machine: &MachineSettings) -> TestSeats {
        TestSeats {
            root: lock_root.to_owned(),
            ceiling: machine.tests_at_once.unwrap_or_else(cores),
            inherited: None,
            off: false,
            wait_file: None,
            compiles_at_once: machine.compiles_at_once,
            compile_seat_wait: Duration::from_secs(machine.compile_seat_wait_seconds),
        }
    }

    /// The seats of this process: the queue switch and a parent's number read from the environment.
    pub fn of_env(machine: &MachineSettings, wait_file: Option<&Path>) -> TestSeats {
        TestSeats {
            inherited: std::env::var(SEATS_ENV)
                .ok()
                .and_then(|n| n.parse().ok())
                .filter(|n| *n > 0),
            off: std::env::var(super::run::QUEUE_SWITCH_ENV).as_deref() == Ok("off"),
            wait_file: wait_file.map(Path::to_owned),
            ..TestSeats::at(&fgos_holder_lock::lock_root(), machine)
        }
    }

    /// Seats that lock nothing, as with the queue switched off.
    pub fn off() -> TestSeats {
        TestSeats {
            off: true,
            ..TestSeats::at(&fgos_holder_lock::lock_root(), &MachineSettings::default())
        }
    }

    /// Whether [`Self::take`] really takes seats, so a run builds first and holds none while it compiles.
    pub fn takes(&self) -> bool {
        !self.off && self.inherited.is_none()
    }

    /// The seats a run of the adapter `name` asks for: its `parallel`, else three quarters of the machine's limit. A
    /// value above the limit is lowered, and said.
    pub fn wanted(&self, name: &str, settings: &TestSettings) -> u64 {
        match settings.adapters.get(name).and_then(|a| a.parallel) {
            Some(asked) if asked > self.ceiling => {
                eprintln!(
                    "coding test: verify.tests.adapters.{name}.parallel is {asked}, above this machine's limit of {} tests at once: lowered to {}.",
                    self.ceiling, self.ceiling
                );
                self.ceiling
            }
            Some(asked) => asked,
            None => (self.ceiling.saturating_mul(3) / 4).max(1),
        }
    }

    fn seat(&self, name: &str) -> Result<Resource, String> {
        let params = BTreeMap::from([
            (
                "lockRoot".to_owned(),
                self.root.to_string_lossy().into_owned(),
            ),
            ("seat".to_owned(), name.to_owned()),
        ]);
        let path = lock_path("test-seat", &params).map_err(|e| e.to_string())?;
        Ok(Resource::new("test-seat", path))
    }

    /// Up to `wanted` free seats; `Err` when the seats cannot be opened.
    fn free(&self, wanted: u64) -> Result<Vec<fgos_holder_lock::Handle>, String> {
        let mut out = Vec::new();
        for k in 0..self.ceiling {
            if out.len() as u64 >= wanted {
                break;
            }
            match acquire(&self.seat(&k.to_string())?, Mode::Ex, Wait::Try, 0) {
                Acquire::Acquired(handle) => out.push(handle),
                Acquire::Unavailable { detail, .. } => return Err(detail),
                _ => {}
            }
        }
        Ok(out)
    }

    fn someone_waits(&self) -> bool {
        self.seat(WAITING).is_ok_and(|waiting| {
            !matches!(
                acquire(&waiting, Mode::Ex, Wait::Try, 0),
                Acquire::Acquired(_) | Acquire::Unavailable { .. }
            )
        })
    }

    fn holder_pids(&self) -> String {
        let mut pids = std::collections::BTreeSet::new();
        for k in 0..self.ceiling {
            let Ok(resource) = self.seat(&k.to_string()) else {
                continue;
            };
            if let Ok(HoldersList::List(list)) = holders(&resource) {
                pids.extend(list.iter().map(|holder| holder.pid.0));
            }
        }
        match pids.is_empty() {
            true => "holders not listable or just left".to_owned(),
            false => format!(
                "pid {}",
                pids.iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }

    /// Takes up to `wanted` seats, waiting while none is free and naming who holds them. A run inside another uses the
    /// number handed down and takes none; one that cannot open the seats runs [`UNOPENABLE_PARALLEL`] and says so.
    pub fn take(&self, wanted: u64) -> Held {
        let held = |handles: Vec<_>, count, hand_down, waited| Held {
            handles,
            count,
            hand_down,
            wanted,
            waited,
        };
        if let Some(inherited) = self.inherited {
            return held(Vec::new(), inherited, true, Duration::ZERO);
        }
        if self.off {
            return held(Vec::new(), wanted, false, Duration::ZERO);
        }
        let unopenable = |why: &str| {
            eprintln!(
                "coding test: the test seats cannot be opened ({why}) -- running {UNOPENABLE_PARALLEL} tests at once."
            );
            held(
                Vec::new(),
                UNOPENABLE_PARALLEL.min(self.ceiling),
                true,
                Duration::ZERO,
            )
        };
        if let Err(error) = std::fs::create_dir_all(&self.root) {
            return unopenable(&format!("{}: {error}", self.root.display()));
        }
        let since = Instant::now();
        let mut waiting = None;
        let mut announced: Option<String> = None;
        loop {
            match self.free(wanted) {
                Err(why) => return unopenable(&why),
                Ok(handles) if !handles.is_empty() => {
                    if announced.is_some() {
                        note_wait(self.wait_file.as_deref(), None);
                    }
                    let count = handles.len() as u64;
                    let waited = announced.map_or(Duration::ZERO, |_| since.elapsed());
                    return held(handles, count, true, waited);
                }
                Ok(_) => {}
            }
            if let Some(caught) = fgos_process::interrupt::take() {
                super::run::note_interrupt(caught);
                return held(Vec::new(), 0, false, since.elapsed());
            }
            // Held shared while waiting, so a run between two batches sees it.
            if waiting.is_none() {
                waiting = self.seat(WAITING).ok().and_then(|resource| {
                    match acquire(&resource, Mode::Sh, Wait::Try, 0) {
                        Acquire::Acquired(handle) => Some(handle),
                        _ => None,
                    }
                });
            }
            let holder = self.holder_pids();
            if announced.as_deref() != Some(holder.as_str()) {
                eprintln!(
                    "coding test: all {} test seats of this machine are held ({holder}) -- waiting. Set {}=off to skip the queue.",
                    self.ceiling,
                    super::run::QUEUE_SWITCH_ENV
                );
                note_wait(
                    self.wait_file.as_deref(),
                    Some(format!("queued for a test seat, all held: {holder}")),
                );
                announced = Some(holder);
            }
            std::thread::sleep(POLL);
        }
    }
}

/// The chosen units in batches of about [`BATCH_MILLIS`] on each of the `seats` that run them side by side, by their
/// recorded time, a unit of unknown time counting as one of [`BATCH_UNTIMED_UNITS`]. The order is kept. A batch ends
/// only when its slowest unit does, so one smaller than the seats can take in that time makes the run slower.
pub fn batches(units: &[String], millis: &BTreeMap<String, u64>, seats: u64) -> Vec<Vec<String>> {
    let unknown = BATCH_MILLIS / BATCH_UNTIMED_UNITS;
    let full = BATCH_MILLIS.saturating_mul(seats.max(1));
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut filled = full;
    for unit in units {
        if filled >= full {
            out.push(Vec::new());
            filled = 0;
        }
        filled += millis.get(unit).copied().unwrap_or(unknown);
        out.last_mut()
            .expect("a batch was started")
            .push(unit.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_closes_at_five_minutes_of_recorded_time_or_twenty_units_of_unknown_time() {
        let units: Vec<String> = (0..45).map(|n| format!("u{n}")).collect();
        let sizes = |millis: &BTreeMap<String, u64>| {
            batches(&units, millis, 1)
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>()
        };
        assert_eq!(sizes(&BTreeMap::new()), [20, 20, 5]);
        let slow = BTreeMap::from([("u0".to_owned(), 400_000), ("u1".to_owned(), 299_000)]);
        assert_eq!(sizes(&slow), [1, 2, 20, 20, 2]);
        assert!(batches(&[], &BTreeMap::new(), 1).is_empty());
    }

    #[test]
    fn a_batch_grows_with_the_seats_that_run_it_side_by_side() {
        let units: Vec<String> = (0..45).map(|n| format!("u{n}")).collect();
        assert_eq!(batches(&units, &BTreeMap::new(), 18).len(), 1);
        assert_eq!(batches(&units, &BTreeMap::new(), 2).len(), 2);
    }
}
