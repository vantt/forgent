//! What the daemon may cost with twenty projects, on every system: the private memory, the growth and the CPU of
//! guard and worker together, the size of the binary, and how fast it sends its first pulse and restarts a dead
//! worker. The programs it calls are not counted; the short `fgosd pulse` process is printed apart. Every figure
//! is printed, and a release build fails on the first run that goes over one.

mod support;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};

use fgos_fgosd::decide::{Child, Pulses, Seen, Supervisor};
use fgos_fgosd::files::{Machine, ProjectStatus, RunningPulse, Status, StatusWriter, Wanted, Wish};
use fgos_process::facts::{cpu_seconds, private_bytes};
use fgos_process::ProcId;

use support::{alive, kill, wait_for, Account, FGOSD};

const PROJECTS: usize = 20;
const KIB: f64 = 1024.0;
const MIB: f64 = 1024.0 * 1024.0;
/// Idle CPU is the sum over this many stretches, each between two beats. Windows charges CPU in steps of about
/// 15.6 ms: over four stretches of 40 s a step reads as 0.0059 s/min, a tenth of the limit.
const IDLE_STRETCHES: usize = 4;
/// Later beats spread their starts over about 10 s, which leaves under 50 s with nothing to send.
const IDLE_STRETCH: Duration = Duration::from_secs(40);

#[derive(Default)]
struct Report {
    over: Vec<String>,
}

impl Report {
    /// A row of the budget: `value` must stay under `limit`, or reach it where the budget says "at most".
    fn judge(&mut self, row: &str, value: f64, limit: f64, unit: &str) {
        let verdict = if value <= limit { "ok" } else { "OVER" };
        let line = format!(
            "BUDGET {os} {row}: {value:.3} {unit} (limit {limit} {unit}) {verdict}",
            os = std::env::consts::OS
        );
        println!("{line}");
        if value > limit {
            self.over.push(line);
        }
    }
}

fn note(what: &str, value: impl std::fmt::Display) {
    println!("NOTE {os} {what}: {value}", os = std::env::consts::OS);
}

fn stems() -> Vec<String> {
    (0..PROJECTS).map(|n| format!("p{n:02}")).collect()
}

fn account_with_projects(name: &str) -> Account {
    let account = Account::new(name);
    for stem in stems() {
        account.project(&stem, 'a');
    }
    account
}

fn memory(pid: u32) -> u64 {
    private_bytes(ProcId(pid)).expect("the OS answers for a live process")
}

fn cpu(pid: u32) -> f64 {
    cpu_seconds(ProcId(pid)).expect("the OS answers for a live process")
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// What guard and worker cost over a stretch of steady state.
struct Window {
    guard_memory: u64,
    worker_memory: u64,
    /// Seconds of CPU spent in the stretch.
    guard_cpu: f64,
    worker_cpu: f64,
    /// How long the stretch was.
    minutes: f64,
    pulses: usize,
}

fn watch(account: &Account, guard: u32, worker: u32, length: Duration) -> Window {
    let pulses = || -> usize { stems().iter().map(|stem| account.sent(stem).len()).sum() };
    let pulses_before = pulses();
    let (guard_cpu, worker_cpu) = (cpu(guard), cpu(worker));
    let start = Instant::now();
    let (mut guard_memory, mut worker_memory) = (0, 0);
    while start.elapsed() < length {
        std::thread::sleep(Duration::from_secs(1));
        guard_memory = guard_memory.max(memory(guard));
        worker_memory = worker_memory.max(memory(worker));
    }
    Window {
        guard_memory,
        worker_memory,
        guard_cpu: cpu(guard) - guard_cpu,
        worker_cpu: cpu(worker) - worker_cpu,
        minutes: start.elapsed().as_secs_f64() / 60.0,
        pulses: pulses() - pulses_before,
    }
}

/// Wait until every project has sent more pulses than `before` counts and none still runs.
fn beat_over(account: &Account, before: &[usize]) {
    wait_for("a beat of every project", Duration::from_secs(90), || {
        let sent = stems()
            .iter()
            .zip(before)
            .all(|(stem, before)| account.sent(stem).len() > *before);
        (sent && account.status()?.running.is_empty()).then_some(())
    });
}

/// Guard and worker in steady state, in the stretches between beats and over a minute with one, then the death of the worker.
fn both_roles(report: &mut Report) {
    let mut account = account_with_projects("budget-steady");
    let guard = account.start_guard();
    let worker = account.worker(0);
    // A project's next pulse is 60 s after its last: a stretch starts when a beat is over and has nothing to send.
    let sent = || -> Vec<usize> { stems().iter().map(|s| account.sent(s).len()).collect() };
    let mut before = vec![0; PROJECTS];
    let mut idle = Vec::new();
    let mut beat = None;
    for _ in 0..IDLE_STRETCHES {
        beat_over(&account, &before);
        std::thread::sleep(Duration::from_secs(3));
        before = sent();
        let stretch = watch(&account, guard, worker, IDLE_STRETCH);
        assert_eq!(stretch.pulses, 0, "no beat while idle");
        idle.push(stretch);
        if beat.is_none() {
            beat = Some(watch(&account, guard, worker, Duration::from_secs(60)));
            before = sent();
        }
    }
    let beat = beat.expect("a minute with a beat");
    assert!(beat.pulses >= PROJECTS, "a whole beat: {}", beat.pulses);
    assert_eq!(account.worker(0), worker, "one worker through every window");

    let idle_minutes: f64 = idle.iter().map(|w| w.minutes).sum();
    let idle_guard_cpu = idle.iter().map(|w| w.guard_cpu).sum::<f64>() / idle_minutes;
    let idle_worker_cpu = idle.iter().map(|w| w.worker_cpu).sum::<f64>() / idle_minutes;
    note("guard private memory, MiB", beat.guard_memory as f64 / MIB);
    note(
        "worker private memory, MiB",
        beat.worker_memory as f64 / MIB,
    );
    note("guard CPU while idle, seconds a minute", idle_guard_cpu);
    note("worker CPU while idle, seconds a minute", idle_worker_cpu);
    note("pulses sent in the minute with a beat", beat.pulses);
    note(
        "CPU of both roles in the minute with a beat (starting the pulses included), seconds",
        (beat.guard_cpu + beat.worker_cpu) / beat.minutes,
    );
    let windows = || idle.iter().chain([&beat]);
    let private = windows().map(|w| w.guard_memory).max().unwrap_or(0)
        + windows().map(|w| w.worker_memory).max().unwrap_or(0);
    report.judge(
        "private memory of both roles",
        private as f64 / MIB,
        10.0,
        "MiB",
    );
    report.judge(
        "CPU of both roles while idle",
        idle_guard_cpu + idle_worker_cpu,
        0.06,
        "s/min",
    );

    // From the death to the guard's own record that it starts the next worker: the OS start of that worker is
    // outside.
    let restarts = || {
        account
            .machine
            .read_guard()
            .ok()
            .flatten()
            .map(|g| g.restarts)
    };
    let before = restarts().expect("a guard view");
    let killed = Instant::now();
    kill(worker);
    while restarts().is_none_or(|now| now == before) {
        assert!(killed.elapsed() < Duration::from_secs(10), "no restart");
        std::thread::sleep(Duration::from_millis(2));
    }
    report.judge(
        "death seen to first restart",
        millis(killed.elapsed()),
        1000.0,
        "ms",
    );
    account.worker(worker);
    note(
        "death to the next worker's first turn, ms",
        millis(killed.elapsed()),
    );
}

/// From the worker's first act (it takes its lock) to its first pulse call. What the OS needs to start a process
/// is printed, never judged.
fn entry_to_first_pulse(report: &mut Report) {
    let account = account_with_projects("budget-entry");
    let lock = account.machine.lock_root().join("fgosd.lock");
    let output = account.machine.dir().join("output");
    let spin_until = |path: &PathBuf| {
        let start = Instant::now();
        while !path.exists() {
            assert!(start.elapsed() < Duration::from_secs(10), "no {path:?}");
            std::thread::yield_now();
        }
        Instant::now()
    };
    let (mut inside, mut os_start) = (Vec::new(), Vec::new());
    for _ in 0..5 {
        let started = Instant::now();
        let version = account.command(&["--version", "--json"]).status().unwrap();
        assert!(version.success());
        os_start.push(millis(started.elapsed()));

        // A recorded start would hold the pulses back for a minute.
        let _ = std::fs::remove_file(account.machine.dir().join("status.json"));
        let _ = std::fs::remove_file(&lock);
        let _ = std::fs::remove_dir_all(&output);
        let mut worker = account
            .command(&["run"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let entered = spin_until(&lock);
        let called = spin_until(&output);
        inside.push(millis(called - entered));
        std::thread::sleep(Duration::from_millis(500));
        worker.kill().unwrap();
        worker.wait().unwrap();
    }
    note(
        "OS start and end of the binary, ms (median of 5)",
        median(os_start),
    );
    report.judge(
        "program entry to the first pulse call (median of 5)",
        median(inside),
        50.0,
        "ms",
    );
}

/// The `fgosd pulse` process while it reads a project that does not answer.
fn pulse_role() {
    let mut account = Account::new("budget-pulse");
    let project = account.project("one", 'a');
    #[cfg(unix)]
    {
        // An activation record that never answers holds the role before it becomes the host.
        let record = project
            .join(".fgos")
            .join("installation")
            .join("activation.json");
        std::fs::remove_file(&record).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(record)
            .status()
            .unwrap();
        assert!(made.success());
    }
    // Windows has no exec: the role stays and waits for the host.
    #[cfg(windows)]
    std::fs::write(project.join("hang"), "30").unwrap();
    account.start_guard();
    let pid = wait_for("the pulse", Duration::from_secs(10), || {
        let pid = account.status()?.running.first()?.process.pid;
        alive(pid).map(|_| pid)
    });
    std::thread::sleep(Duration::from_secs(1));
    note("fgosd pulse private memory, MiB", memory(pid) as f64 / MIB);
    note("fgosd pulse CPU, seconds", cpu(pid));
}

/// Ten thousand turns of what a turn of guard and worker does with the library (decide, read the files, write the
/// status), with a fake clock and no process started.
fn growth(report: &mut Report) {
    let account = account_with_projects("budget-leak");
    let machine: &Machine = &account.machine;
    let mut pulses = Pulses::default();
    let mut supervisor = Supervisor::default();
    let mut writer = StatusWriter::default();
    let mut projects: BTreeMap<String, ProjectStatus> = BTreeMap::new();
    // Each running pulse and the turns it still takes.
    let mut running: BTreeMap<String, u32> = BTreeMap::new();
    let (mut now, mut started, mut early) = (0, 0_u64, 0);
    for turn in 1..=10_000_u64 {
        let wanted: Wanted = machine.read_wanted().0;
        let (entries, problems) = machine.read_entries();
        let listed: Vec<String> = entries.iter().map(|entry| entry.stem.clone()).collect();
        running.retain(|_, left| {
            *left -= 1;
            *left > 0
        });
        let names: Vec<String> = running.keys().cloned().collect();
        let decision = pulses.decide(Wish::Run, &listed, &names, now);
        for stem in decision.start {
            started += 1;
            let row = projects.entry(stem.clone()).or_default();
            row.last_start_ms = Some(now);
            row.last_start_at = Some(format!("turn {turn}"));
            row.note = None;
            running.insert(stem, 3);
        }
        supervisor.decide(
            Seen {
                wanted: &wanted,
                own_file: Some("digest"),
                child: Child::Alive { ready: true },
                lock_held: false,
            },
            now,
        );
        let status = Status {
            turns: turn,
            projects: projects.clone(),
            running: running
                .keys()
                .map(|stem| RunningPulse {
                    project: stem.clone(),
                    process: fgos_fgosd::files::ProcessRef {
                        pid: 1,
                        start_time: "0".into(),
                    },
                    started_ms: now,
                })
                .collect(),
            problems,
            ..Status::default()
        };
        writer.write(machine, &status).unwrap();
        now += decision.wake_in.max(1);
        if turn == 1_000 {
            early = memory(std::process::id());
        }
    }
    let late = memory(std::process::id());
    note("pulse starts replayed", started);
    assert!(started > 1_000, "the replay pulses: {started}");
    note("memory at turn 1,000, MiB", early as f64 / MIB);
    report.judge(
        "growth from turn 1,000 to turn 10,000",
        late.saturating_sub(early) as f64 / KIB,
        256.0,
        "KiB",
    );
}

#[test]
#[cfg_attr(debug_assertions, ignore = "the budget is measured on a release build")]
fn the_daemon_stays_inside_its_budget_with_twenty_projects() {
    let mut report = Report::default();
    // First, while this process has started nothing that could move its own memory.
    growth(&mut report);
    // The budget's "5 MB" is of the file a release ships.
    report.judge(
        "size of the binary",
        std::fs::metadata(FGOSD).unwrap().len() as f64 / MIB,
        5.0,
        "MiB",
    );
    entry_to_first_pulse(&mut report);
    both_roles(&mut report);
    pulse_role();
    assert!(report.over.is_empty(), "{}", report.over.join("\n"));
}
