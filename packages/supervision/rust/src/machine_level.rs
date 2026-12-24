//! The machine's parallel level L: how many agent seats the machine hands out, moved by disk pressure, and the
//! thresholds that pressure is read against. Pure: the caller reads the clock, the pressure, the seats and the
//! run records, and writes the level (`fgos_run_supervisor::machine_capacity`).

/// The least time between two moves of the level, in seconds.
pub const STEP_INTERVAL_SECS: u64 = 600;

/// How far `low` stays below a learned `high`, in percent points.
const LOW_BELOW_HIGH: f64 = 15.0;
/// CPU seconds of runs that count as the same job lie within this factor of each other.
const SAME_JOB_CPU_FACTOR: f64 = 1.45;
/// Runs of the standard job needed before thresholds are learned.
const LEARN_MIN_RUNS: usize = 30;
/// Below this disk pressure (percent) the machine counts as idle.
const IDLE_PRESSURE: f64 = 20.0;
/// Idle runs needed to know the idle time, and runs at or above a point needed to judge it.
const POINT_RUNS: usize = 5;
/// A run slower than the idle time by more than this factor is too slow.
const SLOW_FACTOR: f64 = 1.5;

/// Disk pressure (percent, 300 s mean) below `low` lets the level rise; from `high` up it falls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    pub low: f64,
    pub high: f64,
}

/// The level in force and when it last changed (epoch seconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub level: u64,
    pub changed_at: u64,
}

/// What [`next_level`] decides from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelInput {
    /// `None` when the machine has no level yet.
    pub current: Option<Level>,
    /// The start level, also the lowest one (`workerSlots.ceiling`).
    pub start_level: u64,
    /// Epoch seconds.
    pub now: u64,
    /// `None` when disk pressure cannot be read: unknown, never 0.
    pub disk_avg300: Option<f64>,
    pub seats_held: u64,
    /// The level itself refused a waiter that is still waiting (never one refused by the order alone).
    pub refused_fresh_waiter: bool,
    pub thresholds: Thresholds,
}

/// Why the level is what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelReason {
    /// Pressure cannot be read; nothing but the lift to the start level applies.
    Unknown,
    /// There was no level; this is the start level.
    Start,
    /// The level was below the start level.
    Lifted,
    /// The last change is too recent.
    Settling,
    Raised,
    Kept,
    Lowered,
}

/// The level to keep from now on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelDecision {
    /// `None` only when there was no level and pressure is unknown.
    pub level: Option<u64>,
    /// Whether the level differs from the current one, so its change time is `now`.
    pub changed: bool,
    pub reason: LevelReason,
}

/// The next level. In order: a level below the start level is lifted to it at once; unknown pressure changes
/// nothing else; a machine without a level gets the start level; a level changed less than
/// [`STEP_INTERVAL_SECS`] ago stays; below `low` with a refused waiter it rises by one; from `high` up it falls to
/// three quarters of the seats held, never under the start level and never above itself; otherwise it stays.
pub fn next_level(input: &LevelInput) -> LevelDecision {
    let start = input.start_level;
    let pressure = input.disk_avg300.filter(|p| p.is_finite());
    let decide = |level: Option<u64>, reason| LevelDecision {
        level,
        changed: level != input.current.map(|c| c.level),
        reason,
    };
    if input.current.is_some_and(|c| c.level < start) {
        let reason = match pressure {
            Some(_) => LevelReason::Lifted,
            None => LevelReason::Unknown,
        };
        return decide(Some(start), reason);
    }
    let Some(pressure) = pressure else {
        return decide(input.current.map(|c| c.level), LevelReason::Unknown);
    };
    let Some(current) = input.current else {
        return decide(Some(start), LevelReason::Start);
    };
    let level = current.level;
    // A change time far ahead of the clock (the clock was set back) must not freeze the level.
    if input.now.abs_diff(current.changed_at) < STEP_INTERVAL_SECS {
        return decide(Some(level), LevelReason::Settling);
    }
    if pressure >= input.thresholds.high {
        let target = (input.seats_held.saturating_mul(3) / 4)
            .max(start)
            .min(level);
        let reason = if target < level {
            LevelReason::Lowered
        } else {
            LevelReason::Kept
        };
        return decide(Some(target), reason);
    }
    if pressure < input.thresholds.low && input.refused_fresh_waiter {
        return decide(Some(level.saturating_add(1)), LevelReason::Raised);
    }
    decide(Some(level), LevelReason::Kept)
}

/// One recorded test run, as far as learning needs it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandardRun {
    pub seconds: f64,
    pub cpu_seconds: f64,
    /// Mean disk pressure during the run, percent; `None` when unknown.
    pub disk_pressure: Option<f64>,
    /// Whether the run did the machine's ordinary work (it passed and no cache served it).
    pub standard: bool,
}

/// This machine's own thresholds from its runs, or `configured` while the runs cannot tell.
///
/// The standard job is the largest group of standard runs of about the same CPU seconds, chosen whether their
/// pressure is known or not; only its runs with a known pressure are read further. `high` is the lowest
/// multiple of 5 from 20 to 80 where the [`POINT_RUNS`] runs nearest above it have a median slower than
/// [`SLOW_FACTOR`] times the idle median, so a slow tail far above a point cannot pull it down.
pub fn learn_thresholds(runs: &[StandardRun], configured: Thresholds) -> Thresholds {
    let mut usable: Vec<&StandardRun> = runs
        .iter()
        .filter(|r| r.standard && r.seconds > 0.0 && r.cpu_seconds > 0.0)
        .filter(|r| r.seconds.is_finite() && r.cpu_seconds.is_finite())
        .collect();
    usable.sort_by(|a, b| a.cpu_seconds.total_cmp(&b.cpu_seconds));
    let (mut from, mut best) = (0, 0..0);
    for to in 0..usable.len() {
        while usable[to].cpu_seconds > usable[from].cpu_seconds * SAME_JOB_CPU_FACTOR {
            from += 1;
        }
        if to + 1 - from > best.len() {
            best = from..to + 1;
        }
    }
    // (disk pressure, seconds) of the standard job's runs whose pressure is known.
    let mut job: Vec<(f64, f64)> = usable[best]
        .iter()
        .filter_map(|r| Some((r.disk_pressure.filter(|p| p.is_finite())?, r.seconds)))
        .collect();
    if job.len() < LEARN_MIN_RUNS {
        return configured;
    }
    job.sort_by(|a, b| a.0.total_cmp(&b.0));
    let idle: Vec<f64> = job
        .iter()
        .take_while(|run| run.0 < IDLE_PRESSURE)
        .map(|run| run.1)
        .collect();
    if idle.len() < POINT_RUNS {
        return configured;
    }
    let limit = median(idle) * SLOW_FACTOR;
    for point in (20..=80).step_by(5) {
        let point = f64::from(point);
        let nearest: Vec<f64> = job
            .iter()
            .filter(|run| run.0 >= point)
            .take(POINT_RUNS)
            .map(|run| run.1)
            .collect();
        if nearest.len() == POINT_RUNS && median(nearest) > limit {
            return Thresholds {
                low: point - LOW_BELOW_HIGH,
                high: point,
            };
        }
    }
    configured
}

/// The median of a non-empty list.
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    }
}
