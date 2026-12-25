//! The coordinator of `fgosd`, pure: what to do now is a function of what is wanted, what runs and a
//! monotonic clock. No decision reads wall time, so a changed clock changes nothing.
//!
//! [`Pulses`] is the worker's side (which pulse to start or stop), [`Supervisor`] the guard's (whether a
//! worker should run), [`HangWatch`] the watching thread's. Each compares state and keeps no event count, so
//! a missed signal is repaired by the next turn.
//!
//! `now` is monotonic milliseconds. Limits are counted in loop time ([`LoopClock`]), so a machine that slept
//! has not used them up; the 60 s between pulses is counted on `now`, so it wakes to one pulse per project.

use std::collections::{BTreeMap, BTreeSet};

use crate::files::{Wanted, Wish};

/// Monotonic milliseconds.
pub type Ms = u64;

/// Between two pulse starts of one project.
pub const PERIOD_MS: Ms = 60_000;
/// A pulse older than this no longer counts against [`YOUNG_LIMIT`].
pub const YOUNG_MS: Ms = 45_000;
/// Young pulses at a time.
pub const YOUNG_LIMIT: usize = 4;
/// A pulse older than this is stopped.
pub const PULSE_LIMIT_MS: Ms = 600_000;
/// Between two starts once running, so that a burst spreads out again.
pub const SPREAD_GAP_MS: Ms = 500;
/// The most that spreading may delay a due pulse.
pub const SPREAD_MAX_MS: Ms = 5_000;
/// The longest sleep: the wish and the own file are looked at this often.
pub const LOOK_MS: Ms = 2_000;
/// The most loop time one turn counts; a longer gap is the machine sleeping.
pub const STEP_MAX_MS: Ms = 5_000;

/// A worker that has not finished one turn in this time is stopped.
pub const START_LIMIT_MS: Ms = 30_000;
/// A worker asked to stop is killed after this, and reported as unstoppable after twice this.
pub const STOP_LIMIT_MS: Ms = 10_000;
/// Between restarts: the first, then doubling from one second up to the last.
pub const FIRST_RESTART_MS: Ms = 100;
/// The longest wait between restarts.
pub const MAX_RESTART_MS: Ms = 60_000;
/// A worker ready this long starts the waits over.
pub const STABLE_MS: Ms = 300_000;
/// This many failures within [`FAILURE_WINDOW_MS`] are reported.
pub const FAILURE_LIMIT: usize = 5;
/// The window of [`FAILURE_LIMIT`].
pub const FAILURE_WINDOW_MS: Ms = 600_000;
/// Between tries while another process holds the worker's lock.
pub const LOCK_RETRY_MS: Ms = 5_000;

/// Between two looks of the watching thread.
pub const HANG_TURN_MS: Ms = 10_000;
/// Looks without a sign of life that mean a hang.
pub const HANG_TURNS: u32 = 3;

/// Time the loop has been awake.
#[derive(Debug, Clone, Default)]
pub struct LoopClock {
    last: Option<Ms>,
    elapsed: Ms,
}

impl LoopClock {
    /// Count the turn at `now`; answers the loop time it added.
    pub fn turn(&mut self, now: Ms) -> Ms {
        let step = self
            .last
            .map_or(0, |last| now.saturating_sub(last).min(STEP_MAX_MS));
        self.last = Some(now);
        self.elapsed += step;
        step
    }

    /// Loop time so far.
    pub fn elapsed(&self) -> Ms {
        self.elapsed
    }
}

/// What a turn of the worker must do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Decision {
    /// Projects to pulse now.
    pub start: Vec<String>,
    /// Projects whose pulse process, and only it, must be stopped.
    pub stop: Vec<String>,
    /// Due projects held back because their last pulse still runs.
    pub still_running: Vec<String>,
    /// Sleep at most this long; a pulse that exits wakes the loop sooner.
    pub wake_in: Ms,
}

/// The pulse rules.
#[derive(Debug, Clone, Default)]
pub struct Pulses {
    clock: LoopClock,
    last_start: BTreeMap<String, Ms>,
    /// Projects this worker has started itself; only their pulses are spread.
    started_here: BTreeSet<String>,
    last_any_start: Option<Ms>,
    /// Loop-time age of each running pulse.
    ages: BTreeMap<String, Ms>,
}

impl Pulses {
    /// Take over from the status of an earlier worker. `last_starts` and `running` are `(project, started)`
    /// pairs; `running` holds only the pulses the caller found still alive. A value from another boot, or
    /// from the future, counts as none.
    pub fn restore(
        same_boot: bool,
        last_starts: &[(String, Ms)],
        running: &[(String, Ms)],
        now: Ms,
    ) -> Self {
        let known = |started: Ms| same_boot && started <= now;
        Self {
            last_start: last_starts
                .iter()
                .filter(|(_, started)| known(*started))
                .cloned()
                .collect(),
            ages: running
                .iter()
                .map(|(project, started)| {
                    let age = if known(*started) { now - started } else { 0 };
                    (project.clone(), age)
                })
                .collect(),
            ..Self::default()
        }
    }

    /// The last start of each project, for the status.
    pub fn last_starts(&self) -> &BTreeMap<String, Ms> {
        &self.last_start
    }

    /// One turn: `projects` are the entries of the machine, `running` the projects whose pulse is alive. The
    /// caller starts what [`Decision::start`] names and lists it in `running` from then on.
    pub fn decide(
        &mut self,
        wish: Wish,
        projects: &[String],
        running: &[String],
        now: Ms,
    ) -> Decision {
        let step = self.clock.turn(now);
        let running: BTreeSet<&String> = running.iter().collect();
        self.ages.retain(|project, _| running.contains(project));
        for age in self.ages.values_mut() {
            *age += step;
        }
        for project in &running {
            self.ages.entry((*project).clone()).or_insert(0);
        }
        self.last_start.retain(|project, started| {
            projects.contains(project) || now.saturating_sub(*started) < PERIOD_MS
        });

        let mut decision = Decision {
            wake_in: LOOK_MS,
            ..Decision::default()
        };
        for (project, age) in &self.ages {
            if *age > PULSE_LIMIT_MS {
                decision.stop.push(project.clone());
            }
        }
        if wish != Wish::Run {
            return decision;
        }

        // Never pulsed first, then the oldest pulse.
        let mut order: Vec<&String> = projects.iter().collect();
        order.sort_by_key(|project| (self.last_start.get(*project).copied(), *project));
        let mut young = self.ages.values().filter(|age| **age <= YOUNG_MS).count();
        for project in order {
            let since = self
                .last_start
                .get(project)
                .map(|started| now.saturating_sub(*started));
            if let Some(wait) = since.and_then(|since| PERIOD_MS.checked_sub(since)) {
                if wait > 0 {
                    decision.wake_in = decision.wake_in.min(wait);
                    continue;
                }
            }
            if running.contains(project) {
                decision.still_running.push(project.clone());
                continue;
            }
            if young >= YOUNG_LIMIT {
                // The first pulse to stop counting frees a place.
                let next = self.ages.values().filter(|age| **age <= YOUNG_MS).max();
                if let Some(age) = next {
                    decision.wake_in = decision.wake_in.min(YOUNG_MS + 1 - age);
                }
                continue;
            }
            let gap = self
                .last_any_start
                .and_then(|last| SPREAD_GAP_MS.checked_sub(now.saturating_sub(last)))
                .filter(|gap| *gap > 0);
            let may_wait = since.is_some_and(|since| since < PERIOD_MS + SPREAD_MAX_MS);
            if let Some(gap) = gap {
                if may_wait && self.started_here.contains(project) {
                    decision.wake_in = decision.wake_in.min(gap);
                    continue;
                }
            }
            young += 1;
            self.last_start.insert(project.clone(), now);
            self.started_here.insert(project.clone());
            self.last_any_start = Some(now);
            self.ages.insert(project.clone(), 0);
            decision.start.push(project.clone());
        }
        decision
    }
}

/// How the guard's worker process ended, told once, on the turn that reaped it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// It found the worker's lock held by another process.
    LockHeld,
    /// Any other end.
    Failed,
}

/// The guard's own child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Child {
    /// No process.
    None,
    /// Running; `ready` once it holds the lock and finished one turn.
    Alive {
        /// Whether it is up.
        ready: bool,
    },
    /// Ended since the last turn.
    Exited(Exit),
}

/// What the guard sees on one turn.
#[derive(Debug, Clone, Copy)]
pub struct Seen<'a> {
    /// The owner's wish.
    pub wanted: &'a Wanted,
    /// Identity of the file at the installed path; `None` when it is missing.
    pub own_file: Option<&'a str>,
    /// The worker process the guard started.
    pub child: Child,
    /// Whether any process holds the worker's lock.
    pub lock_held: bool,
}

/// What the guard must do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Start a worker from the file it was just shown.
    Spawn,
    /// Ask the worker to stop.
    AskStop,
    /// End the worker process.
    Kill,
    /// Say once that the worker cannot be stopped.
    ReportCannotStop,
    /// Say once that the worker keeps failing.
    ReportFailing,
}

/// Where the worker stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Worker {
    /// Not wanted, or nothing to start it from.
    #[default]
    Off,
    /// Spawned, not yet up.
    Starting {
        /// Loop time of the spawn.
        since: Ms,
    },
    /// Up.
    Ready {
        /// Loop time it came up.
        since: Ms,
    },
    /// Asked to stop.
    Stopping {
        /// Loop time it was asked.
        since: Ms,
        /// Whether it was also killed.
        killed: bool,
        /// Whether it is stopped for failing to start, and so waits before the next try.
        failed: bool,
    },
    /// Waiting to start again.
    Waiting {
        /// Loop time of the next try.
        until: Ms,
    },
    /// Outlived a kill. Has no limit: it ends when the process is gone and the lock is free.
    CannotStop,
}

/// The rules for one process kept alive: the guard's for its worker, the worker's for each part.
#[derive(Debug, Clone, Default)]
pub struct Supervisor {
    clock: LoopClock,
    /// [`STOP_LIMIT_MS`] unless [`Supervisor::stopping_within`] said otherwise.
    stop_limit: Option<Ms>,
    worker: Worker,
    /// The own file and restart id the worker was last started with.
    started_from: Option<(String, Option<String>)>,
    restarts: u32,
    failures: Vec<Ms>,
    reported_failing: bool,
}

impl Supervisor {
    /// Rules that kill a process `stop_limit` after asking it to stop, and give up on it after twice that.
    pub fn stopping_within(stop_limit: Ms) -> Self {
        Self {
            stop_limit: Some(stop_limit),
            ..Self::default()
        }
    }

    /// Where the worker stands.
    pub fn worker(&self) -> Worker {
        self.worker
    }

    /// One turn: what to do, and how long to sleep at most.
    pub fn decide(&mut self, seen: Seen<'_>, now: Ms) -> (Vec<Act>, Ms) {
        self.clock.turn(now);
        let at = self.clock.elapsed();
        let run = seen.wanted.wish == Wish::Run;
        // A missing own file replaces nothing: a running worker stays.
        let replaced = seen.own_file.is_some_and(|file| {
            self.started_from
                .as_ref()
                .is_some_and(|(from, restart)| from != file || *restart != seen.wanted.restart_id)
        });
        let mut acts = Vec::new();
        match self.worker {
            Worker::Off => self.spawn_if_possible(&seen, &mut acts),
            Worker::Starting { since } | Worker::Ready { since } => {
                let starting = matches!(self.worker, Worker::Starting { .. });
                let ended = match seen.child {
                    Child::Exited(exit) => Some(exit),
                    Child::None => Some(Exit::Failed),
                    Child::Alive { .. } => None,
                };
                if let Some(exit) = ended {
                    match exit {
                        _ if !run => self.worker = Worker::Off,
                        _ if replaced => self.replace(&seen, &mut acts),
                        Exit::LockHeld => {
                            self.worker = Worker::Waiting {
                                until: at + LOCK_RETRY_MS,
                            }
                        }
                        Exit::Failed => self.fail(&mut acts),
                    }
                } else if !run || replaced {
                    self.stop(false, &mut acts);
                } else if starting {
                    if seen.child == (Child::Alive { ready: true }) {
                        self.worker = Worker::Ready { since: at };
                    } else if at - since >= START_LIMIT_MS {
                        self.stop(true, &mut acts);
                    }
                } else if at - since >= STABLE_MS {
                    self.forget_failures();
                }
            }
            Worker::Stopping {
                since,
                killed,
                failed,
            } => {
                if !matches!(seen.child, Child::Alive { .. }) {
                    if failed && run && !replaced {
                        self.fail(&mut acts);
                    } else {
                        self.worker = Worker::Off;
                        self.spawn_if_possible(&seen, &mut acts);
                    }
                } else if at - since >= 2 * self.stop_limit.unwrap_or(STOP_LIMIT_MS) {
                    self.worker = Worker::CannotStop;
                    acts.push(Act::ReportCannotStop);
                } else if !killed && at - since >= self.stop_limit.unwrap_or(STOP_LIMIT_MS) {
                    self.worker = Worker::Stopping {
                        since,
                        killed: true,
                        failed,
                    };
                    acts.push(Act::Kill);
                }
            }
            Worker::Waiting { until } => {
                if !run {
                    self.worker = Worker::Off;
                } else if replaced {
                    self.replace(&seen, &mut acts);
                } else if at >= until {
                    self.spawn_if_possible(&seen, &mut acts);
                }
            }
            Worker::CannotStop => {
                if !matches!(seen.child, Child::Alive { .. }) && !seen.lock_held {
                    self.worker = Worker::Off;
                    self.spawn_if_possible(&seen, &mut acts);
                }
            }
        }
        let wake_in = match self.worker {
            Worker::Waiting { until } if until > at => (until - at).min(LOOK_MS),
            _ => LOOK_MS,
        };
        (acts, wake_in)
    }

    fn spawn_if_possible(&mut self, seen: &Seen<'_>, acts: &mut Vec<Act>) {
        let Some(file) = seen.own_file else { return };
        if seen.wanted.wish != Wish::Run {
            return;
        }
        self.started_from = Some((file.to_owned(), seen.wanted.restart_id.clone()));
        self.worker = Worker::Starting {
            since: self.clock.elapsed(),
        };
        acts.push(Act::Spawn);
    }

    /// A new file or a restart request starts afresh and at once.
    fn replace(&mut self, seen: &Seen<'_>, acts: &mut Vec<Act>) {
        self.forget_failures();
        self.spawn_if_possible(seen, acts);
    }

    fn stop(&mut self, failed: bool, acts: &mut Vec<Act>) {
        self.worker = Worker::Stopping {
            since: self.clock.elapsed(),
            killed: false,
            failed,
        };
        acts.push(Act::AskStop);
    }

    fn fail(&mut self, acts: &mut Vec<Act>) {
        let at = self.clock.elapsed();
        let delay = match self.restarts {
            0 => FIRST_RESTART_MS,
            n => (1_000u64 << (n - 1).min(6)).min(MAX_RESTART_MS),
        };
        self.restarts = self.restarts.saturating_add(1);
        self.failures.retain(|then| at - then < FAILURE_WINDOW_MS);
        self.failures.push(at);
        // Only the newest are needed to count to the limit.
        let extra = self.failures.len().saturating_sub(FAILURE_LIMIT);
        self.failures.drain(..extra);
        if self.failures.len() >= FAILURE_LIMIT && !self.reported_failing {
            self.reported_failing = true;
            acts.push(Act::ReportFailing);
        }
        self.worker = Worker::Waiting { until: at + delay };
    }

    fn forget_failures(&mut self) {
        self.restarts = 0;
        self.failures.clear();
        self.reported_failing = false;
    }
}

/// The hang rule. The watching thread counts its own turns without a sign of life, not elapsed time, so a
/// machine waking up is never read as a hang.
#[derive(Debug, Clone, Default)]
pub struct HangWatch {
    beats: u64,
    quiet: u32,
}

impl HangWatch {
    /// One look, every [`HANG_TURN_MS`], at the worker loop's turn counter; `true` when it has hung.
    pub fn turn(&mut self, beats: u64) -> bool {
        self.quiet = if beats == self.beats {
            self.quiet.saturating_add(1)
        } else {
            0
        };
        self.beats = beats;
        self.quiet >= HANG_TURNS
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::files::{Machine, Status, StatusWriter};
    use std::path::PathBuf;

    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgosd-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn names(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("p{i:02}")).collect()
    }

    /// A fake machine: the loop wakes when told or when a pulse of the given length exits.
    struct World {
        pulses: Pulses,
        projects: Vec<String>,
        running: BTreeMap<String, Ms>,
        now: Ms,
        starts: Vec<(Ms, String)>,
        length: Ms,
    }

    impl World {
        fn new(projects: usize, length: Ms) -> Self {
            Self {
                pulses: Pulses::default(),
                projects: names(projects),
                running: BTreeMap::new(),
                now: 1_000,
                starts: Vec::new(),
                length,
            }
        }

        fn turn(&mut self) -> Decision {
            let now = self.now;
            self.running.retain(|_, ends| *ends > now);
            let running: Vec<String> = self.running.keys().cloned().collect();
            let decision = self
                .pulses
                .decide(Wish::Run, &self.projects, &running, self.now);
            for project in &decision.stop {
                self.running.remove(project);
            }
            for project in &decision.start {
                assert!(!self.running.contains_key(project), "twice: {project}");
                self.running.insert(project.clone(), now + self.length);
                self.starts.push((now, project.clone()));
            }
            assert!(self.running.len() <= self.projects.len());
            decision
        }

        fn run_until(&mut self, end: Ms) {
            while self.now < end {
                let wake = self.turn().wake_in;
                let exit = self.running.values().map(|ends| ends - self.now).min();
                self.now += exit.map_or(wake, |exit| wake.min(exit)).max(1);
            }
        }

        fn starts_of(&self, project: &str) -> Vec<Ms> {
            self.starts
                .iter()
                .filter(|(_, name)| name == project)
                .map(|(at, _)| *at)
                .collect()
        }
    }

    #[test]
    fn each_project_is_pulsed_every_sixty_seconds_within_five() {
        let mut world = World::new(20, 1_000);
        world.run_until(600_000);
        for project in names(20) {
            let starts = world.starts_of(&project);
            assert!(starts.len() >= 9, "{project}: {starts:?}");
            for pair in starts.windows(2) {
                let gap = pair[1] - pair[0];
                assert!((60_000..=65_000).contains(&gap), "{project}: {gap}");
            }
        }
    }

    #[test]
    fn a_new_project_is_pulsed_at_once() {
        let mut world = World::new(1, 100);
        world.run_until(10_000);
        world.projects.push("new".into());
        assert_eq!(world.turn().start, ["new"]);
    }

    #[test]
    fn a_start_takes_the_oldest_last_pulse_first_and_holds_to_the_limit() {
        let now = 1_000_000;
        let last: Vec<(String, Ms)> = names(6)
            .into_iter()
            .enumerate()
            .map(|(i, name)| (name, now - 100_000 - 1_000 * i as Ms))
            .collect();
        let mut pulses = Pulses::restore(true, &last, &[], now);
        let decision = pulses.decide(Wish::Run, &names(6), &[], now);
        assert_eq!(decision.start, ["p05", "p04", "p03", "p02"]);
    }

    #[test]
    fn a_pulse_older_than_forty_five_seconds_gives_up_its_place() {
        let mut world = World::new(6, 200_000);
        world.run_until(45_000);
        assert_eq!(world.starts.len(), 4);
        world.run_until(50_000);
        assert_eq!(world.starts.len(), 6);
    }

    #[test]
    fn a_recorded_start_within_sixty_seconds_is_waited_out() {
        let last = [("p00".to_owned(), 90_000)];
        let project = names(1);
        let mut pulses = Pulses::restore(true, &last, &[], 100_000);
        assert!(pulses
            .decide(Wish::Run, &project, &[], 100_000)
            .start
            .is_empty());
        assert_eq!(
            pulses.decide(Wish::Run, &project, &[], 150_000).start,
            project
        );
    }

    #[test]
    fn clock_change_a_recorded_start_of_another_boot_or_from_the_future_counts_as_none() {
        for (same_boot, started) in [(false, 90_000), (true, 200_000)] {
            let last = [("p00".to_owned(), started)];
            let mut pulses = Pulses::restore(same_boot, &last, &[], 100_000);
            let decision = pulses.decide(Wish::Run, &names(1), &[], 100_000);
            assert_eq!(decision.start, names(1), "{same_boot} {started}");
        }
    }

    #[test]
    fn inherited_pulses_count_as_running_and_keep_their_limit() {
        let running: Vec<(String, Ms)> = names(4)
            .into_iter()
            .map(|name| (name, 1_000_000 - 10_000))
            .collect();
        let mut pulses = Pulses::restore(true, &[], &running, 1_000_000);
        let alive = names(4);
        assert!(pulses
            .decide(Wish::Run, &names(5), &alive, 1_000_000)
            .start
            .is_empty());
        let mut old = Pulses::restore(true, &[], &[("p00".into(), 1_000)], 700_000);
        assert_eq!(
            old.decide(Wish::Run, &names(1), &names(1), 700_000).stop,
            names(1)
        );
    }

    #[test]
    fn a_pulse_over_ten_minutes_is_stopped_and_no_other() {
        let mut world = World::new(2, 100);
        world.turn();
        world.running.insert("p00".into(), Ms::MAX);
        world.running.remove("p01");
        world.run_until(600_000);
        assert!(world.running.contains_key("p00"));
        world.run_until(610_000);
        assert_eq!(world.starts_of("p00").len(), 2, "{:?}", world.starts);
        assert!(world.starts_of("p01").len() >= 9);
    }

    #[test]
    fn a_project_whose_pulse_still_runs_is_not_started_again_and_says_so() {
        let mut pulses = Pulses::default();
        let project = names(1);
        assert_eq!(pulses.decide(Wish::Run, &project, &[], 0).start, project);
        let decision = pulses.decide(Wish::Run, &project, &project, 61_000);
        assert!(decision.start.is_empty());
        assert_eq!(decision.still_running, project);
    }

    #[test]
    fn a_stopped_wish_starts_nothing() {
        let mut pulses = Pulses::default();
        assert!(pulses
            .decide(Wish::Stop, &names(3), &[], 0)
            .start
            .is_empty());
    }

    #[test]
    fn wake_from_sleep_gives_one_pulse_each_and_no_catch_up() {
        let mut world = World::new(3, 100);
        world.run_until(10_000);
        let before = world.starts.len();
        world.now += 3_600_000;
        let woke = world.now;
        world.run_until(woke + 30_000);
        assert_eq!(world.starts.len() - before, 3, "{:?}", world.starts);
    }

    #[test]
    fn wake_from_sleep_uses_up_no_pulse_limit() {
        let mut pulses = Pulses::default();
        let project = names(1);
        pulses.decide(Wish::Run, &project, &[], 0);
        pulses.decide(Wish::Run, &project, &project, 1_000);
        let decision = pulses.decide(Wish::Run, &project, &project, 3_600_000);
        assert!(decision.stop.is_empty());
    }

    #[test]
    fn a_worker_restarted_every_thirty_seconds_never_doubles_a_pulse() {
        let mut world = World::new(7, 120_000);
        for _ in 0..40 {
            let restart = world.now + 30_000;
            world.run_until(restart);
            let last: Vec<(String, Ms)> = world.pulses.last_starts().clone().into_iter().collect();
            let running: Vec<(String, Ms)> = world
                .running
                .iter()
                .map(|(name, ends)| (name.clone(), ends - world.length))
                .collect();
            // `turn` asserts no second pulse of one project and no more running than projects.
            world.pulses = Pulses::restore(true, &last, &running, world.now);
        }
        for project in names(7) {
            assert!(world.starts_of(&project).len() >= 5, "{project}");
        }
    }

    fn wanted(wish: Wish) -> Wanted {
        Wanted {
            wish,
            restart_id: None,
        }
    }

    fn seen(wanted: &Wanted, child: Child) -> Seen<'_> {
        Seen {
            wanted,
            own_file: Some("a"),
            child,
            lock_held: false,
        }
    }

    const UP: Child = Child::Alive { ready: true };

    /// Turns every second until the supervisor acts; answers the acts and the instant.
    fn until_act(sup: &mut Supervisor, now: &mut Ms, seen: Seen<'_>) -> (Vec<Act>, Ms) {
        loop {
            let (acts, wake) = sup.decide(seen, *now);
            if !acts.is_empty() {
                return (acts, *now);
            }
            *now += wake.clamp(1, 1_000);
            assert!(*now < 10_000_000, "nothing to do");
        }
    }

    #[test]
    fn constant_death_waits_longer_each_time_and_is_reported_once() {
        let run = wanted(Wish::Run);
        let mut sup = Supervisor::default();
        let mut now = 0;
        sup.decide(seen(&run, Child::None), now);
        let mut waits = Vec::new();
        let mut reports = 0;
        for _ in 0..10 {
            let (acts, _) = sup.decide(seen(&run, Child::Exited(Exit::Failed)), now);
            reports += acts.iter().filter(|a| **a == Act::ReportFailing).count();
            let died = now;
            let (acts, spawned) = until_act(&mut sup, &mut now, seen(&run, Child::None));
            assert_eq!(acts, [Act::Spawn]);
            waits.push(spawned - died);
        }
        assert_eq!(
            waits,
            [100, 1_000, 2_000, 4_000, 8_000, 16_000, 32_000, 60_000, 60_000, 60_000]
        );
        assert_eq!(reports, 1);
    }

    #[test]
    fn five_stable_minutes_start_the_waits_over() {
        let run = wanted(Wish::Run);
        let mut sup = Supervisor::default();
        let mut now = 0;
        sup.decide(seen(&run, Child::None), now);
        for _ in 0..3 {
            sup.decide(seen(&run, Child::Exited(Exit::Failed)), now);
            until_act(&mut sup, &mut now, seen(&run, Child::None));
        }
        for _ in 0..=STABLE_MS / 1_000 + 1 {
            now += 1_000;
            sup.decide(seen(&run, UP), now);
        }
        sup.decide(seen(&run, Child::Exited(Exit::Failed)), now);
        let died = now;
        let (_, spawned) = until_act(&mut sup, &mut now, seen(&run, Child::None));
        assert_eq!(spawned - died, FIRST_RESTART_MS);
    }

    #[test]
    fn a_worker_that_never_comes_up_is_stopped_and_counted_as_a_failure() {
        let run = wanted(Wish::Run);
        let mut sup = Supervisor::default();
        let mut now = 0;
        sup.decide(seen(&run, Child::None), now);
        let starting = seen(&run, Child::Alive { ready: false });
        let (acts, at) = until_act(&mut sup, &mut now, starting);
        assert_eq!((acts, at), (vec![Act::AskStop], START_LIMIT_MS));
        sup.decide(seen(&run, Child::None), now);
        assert!(matches!(sup.worker(), Worker::Waiting { .. }));
    }

    #[test]
    fn cannot_stop_is_reported_once_and_no_second_worker_starts_while_the_lock_is_held() {
        let run = wanted(Wish::Run);
        let stop = wanted(Wish::Stop);
        let mut sup = Supervisor::default();
        let mut now = 0;
        sup.decide(seen(&run, Child::None), now);
        sup.decide(seen(&run, UP), now);
        let held = Seen {
            lock_held: true,
            ..seen(&stop, UP)
        };
        assert_eq!(until_act(&mut sup, &mut now, held).0, [Act::AskStop]);
        assert_eq!(until_act(&mut sup, &mut now, held).0, [Act::Kill]);
        assert_eq!(
            until_act(&mut sup, &mut now, held).0,
            [Act::ReportCannotStop]
        );
        let still = Seen {
            lock_held: true,
            ..seen(&run, Child::None)
        };
        for _ in 0..1_000 {
            now += 2_000;
            assert!(sup.decide(still, now).0.is_empty());
        }
        assert_eq!(sup.decide(seen(&run, Child::None), now).0, [Act::Spawn]);
    }

    #[test]
    fn guard_back_while_fgosd_lives_retries_every_five_seconds_without_backing_off() {
        let run = wanted(Wish::Run);
        let mut sup = Supervisor::default();
        let mut now = 0;
        sup.decide(seen(&run, Child::None), now);
        for _ in 0..20 {
            let (acts, _) = sup.decide(seen(&run, Child::Exited(Exit::LockHeld)), now);
            assert!(acts.is_empty());
            let refused = now;
            let (acts, at) = until_act(&mut sup, &mut now, seen(&run, Child::None));
            assert_eq!((acts, at - refused), (vec![Act::Spawn], LOCK_RETRY_MS));
        }
    }

    #[test]
    fn a_changed_own_file_or_wish_is_seen_during_a_backoff() {
        let run = wanted(Wish::Run);
        let restart = Wanted {
            restart_id: Some("2".into()),
            ..run.clone()
        };
        let mut sup = Supervisor::default();
        let mut now = 0;
        sup.decide(seen(&run, Child::None), now);
        for _ in 0..7 {
            sup.decide(seen(&run, Child::Exited(Exit::Failed)), now);
            until_act(&mut sup, &mut now, seen(&run, Child::None));
        }
        let (_, wake) = sup.decide(seen(&run, Child::Exited(Exit::Failed)), now);
        assert!(wake <= LOOK_MS);
        let changed = Seen {
            own_file: Some("b"),
            ..seen(&run, Child::None)
        };
        assert_eq!(sup.decide(changed, now).0, [Act::Spawn]);
        sup.decide(
            Seen {
                child: Child::Exited(Exit::Failed),
                ..changed
            },
            now,
        );
        let asked = Seen {
            wanted: &restart,
            ..changed
        };
        assert_eq!(sup.decide(asked, now).0, [Act::Spawn]);
        let stop = wanted(Wish::Stop);
        sup.decide(seen(&stop, Child::Exited(Exit::Failed)), now);
        assert_eq!(sup.worker(), Worker::Off);
    }

    #[test]
    fn a_replaced_own_file_restarts_a_ready_worker_and_a_missing_one_does_not() {
        let run = wanted(Wish::Run);
        let mut sup = Supervisor::default();
        sup.decide(seen(&run, Child::None), 0);
        sup.decide(seen(&run, UP), 0);
        let missing = Seen {
            own_file: None,
            ..seen(&run, UP)
        };
        assert!(sup.decide(missing, 1_000).0.is_empty());
        let changed = Seen {
            own_file: Some("b"),
            ..seen(&run, UP)
        };
        assert_eq!(sup.decide(changed, 2_000).0, [Act::AskStop]);
        let gone = Seen {
            child: Child::Exited(Exit::Failed),
            ..changed
        };
        assert_eq!(sup.decide(gone, 3_000).0, [Act::Spawn]);
    }

    #[test]
    fn wake_from_sleep_is_neither_a_start_timeout_nor_a_hang() {
        let run = wanted(Wish::Run);
        let mut sup = Supervisor::default();
        sup.decide(seen(&run, Child::None), 0);
        let starting = seen(&run, Child::Alive { ready: false });
        assert!(sup.decide(starting, 3_600_000).0.is_empty());

        let mut watch = HangWatch::default();
        assert!(!watch.turn(1));
        // However long the machine slept, one look is one look.
        assert!(!watch.turn(1));
        assert!(!watch.turn(2));
        assert!(!watch.turn(2));
        assert!(!watch.turn(2));
        assert!(watch.turn(2));
    }

    #[test]
    fn full_disk_keeps_the_status_for_the_next_turn() {
        let home = scratch("full-disk");
        let machine = Machine::of_home(&home);
        // A file where the directory belongs makes every write fail.
        std::fs::create_dir_all(machine.dir().parent().unwrap()).unwrap();
        std::fs::write(machine.dir(), "").unwrap();
        let mut writer = StatusWriter::default();
        let status = Status {
            at: "noon".into(),
            version: "1".into(),
            digest: "d".into(),
            started_at: "noon".into(),
            ..Status::default()
        };
        assert!(writer.write(&machine, &status).is_err());
        assert!(writer.is_pending());
        let mut pulses = Pulses::default();
        assert_eq!(pulses.decide(Wish::Run, &names(1), &[], 0).start, names(1));
        std::fs::remove_file(machine.dir()).unwrap();
        writer.retry(&machine).unwrap();
        assert!(!writer.is_pending());
        assert_eq!(machine.read_status(), Ok(Some(status)));
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn broken_entry_is_reported_and_the_others_are_pulsed() {
        let home = scratch("broken-entry");
        let machine = Machine::of_home(&home);
        let directory = home.join("project");
        let good = serde_json::json!({ "v": 1, "directory": directory, "env": {}, "later": true });
        for (stem, bytes) in [
            ("good", good.to_string()),
            ("torn", "{".into()),
            ("newer", r#"{"v":2}"#.into()),
            ("relative", r#"{"v":1,"directory":"x","env":{}}"#.into()),
        ] {
            let path = machine.entry_path(stem);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        std::fs::write(machine.dir().join("wanted.json"), "{").unwrap();
        let (entries, problems) = machine.read_entries();
        let stems: Vec<String> = entries.into_iter().map(|entry| entry.stem).collect();
        assert_eq!(stems, ["good"]);
        assert_eq!(problems.len(), 3);
        let (wanted, problem) = machine.read_wanted();
        assert!(problem.is_some());
        let mut pulses = Pulses::default();
        assert_eq!(pulses.decide(wanted.wish, &stems, &[], 0).start, stems);
        std::fs::remove_dir_all(home).unwrap();
    }
}
