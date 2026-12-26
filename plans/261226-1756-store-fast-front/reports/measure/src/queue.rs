//! Today's queue lock, no queue lock and the fair queue, in interleaved rounds, with every write stamped.

use crate::{db, fair::Ticket, load, processes, scratch::Scratch, Res};
use fgos_holder_lock::{Acquire, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS};
use rusqlite::{params, TransactionBehavior};
use std::{io::Write, path::Path};

pub const WRITERS: usize = 8;
pub const EVENTS: usize = 150;
const VARIANTS: [&str; 3] = ["lock", "bare", "fair"];
const NAMES: [&str; 3] = ["(a) today's queue lock", "(b) bare", "(c) fair queue"];

/// `CLOCK_MONOTONIC` in nanoseconds: comparable between processes.
pub fn now() -> u64 {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the clock exists and the pointer is to a live value.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

/// One write: asked for the turn, got the queue (`bare`: at once), got SQLite's write lock, inserted, committed.
#[derive(Clone, Copy)]
struct Stamp {
    asked: u64,
    queued: u64,
    begun: u64,
    inserted: u64,
    committed: u64,
}

fn span(from: u64, to: u64) -> f64 {
    to.saturating_sub(from) as f64 / 1e6
}

impl Stamp {
    /// Waiting for the turn: the queue and SQLite's write lock.
    fn wait(&self) -> f64 {
        span(self.asked, self.begun)
    }
    fn whole(&self) -> f64 {
        span(self.asked, self.committed)
    }
}

/// Child: `queue-writer <db> <n> <lock|bare|fair> <dir>`.
pub fn writer(args: &[String]) -> Res<()> {
    let [path, number, variant, dir] = args else {
        return Err("queue-writer <db> <n> <variant> <dir>".into());
    };
    let number: usize = number.parse()?;
    let dir = Path::new(dir);
    let mut db = db::open(Path::new(path))?;
    let payloads = processes::payloads(&db)?;
    let origin = format!("writer-{number}");
    let resource = Resource::new("measure-queue", dir.join("queue.lock"));
    let (tickets, guard) = (dir.join("tickets"), dir.join("guard.lock"));
    let mut go = String::new();
    std::io::stdin().read_line(&mut go)?;
    let mut report = String::new();
    for seq in 1..=EVENTS {
        let payload = &payloads[(number * EVENTS + seq) % payloads.len()];
        let asked = now();
        let (mut held, mut ticket) = (None, None);
        match variant.as_str() {
            "lock" => match fgos_holder_lock::acquire(
                &resource,
                Mode::Ex,
                Wait::Ms(60_000),
                DEFAULT_KILL_WAIT_MS,
            ) {
                Acquire::Acquired(handle) => held = Some(handle),
                _ => return Err("queue lock not granted".into()),
            },
            "fair" => {
                let place = Ticket::take(&tickets, &guard)?;
                place.wait()?;
                ticket = Some(place);
            }
            _ => {}
        }
        let queued = now();
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let begun = now();
        processes::insert(&tx, &origin, seq as i64, payload)?;
        tx.execute(
            "INSERT OR REPLACE INTO state VALUES ('project:measure', ?1, 'open', 'measure', 1, ?2)",
            params![origin, payload],
        )?;
        let inserted = now();
        tx.commit()?;
        let committed = now();
        drop(held);
        drop(ticket);
        report.push_str(&format!(
            "{asked} {queued} {begun} {inserted} {committed}\n"
        ));
    }
    print!("{report}");
    Ok(())
}

/// Microseconds some task of the host was stalled on `resource` so far.
fn pressure(resource: &str) -> u64 {
    std::fs::read_to_string(format!("/proc/pressure/{resource}"))
        .ok()
        .and_then(|t| t.lines().next()?.rsplit('=').next()?.parse().ok())
        .unwrap_or(0)
}

struct Run {
    writes: Vec<Stamp>,
    total: f64,
}

fn run_once(scratch: &Scratch, real: &Path, variant: &str, round: usize) -> Res<Run> {
    let dir = scratch.dir(&format!("queue-{variant}-{round}"))?;
    std::fs::create_dir_all(dir.join("tickets"))?;
    let path = dir.join("db.sqlite");
    drop(db::copy(real, &path)?);
    // The copy's dirty pages must not be written back during the timed run.
    std::fs::File::open(&path)?.sync_all()?;
    let (path_text, dir_text) = (path.display().to_string(), dir.display().to_string());
    let mut children = (0..WRITERS)
        .map(|n| {
            processes::spawn(&[
                "queue-writer",
                &path_text,
                &n.to_string(),
                variant,
                &dir_text,
            ])
        })
        .collect::<Res<Vec<_>>>()?;
    std::thread::sleep(std::time::Duration::from_millis(500));
    let started = now();
    for child in &mut children {
        child.stdin.take().ok_or("no stdin")?.write_all(b"go\n")?;
    }
    // Read all children at once, so none blocks on a full pipe.
    let outputs = children
        .into_iter()
        .map(|c| std::thread::spawn(move || c.wait_with_output()))
        .collect::<Vec<_>>();
    let mut writes = Vec::new();
    for output in outputs {
        let out = output.join().map_err(|_| "reader panicked")??;
        if !out.status.success() {
            return Err(format!("a {variant} writer failed").into());
        }
        for line in String::from_utf8(out.stdout)?.lines() {
            let v = line
                .split(' ')
                .map(str::parse)
                .collect::<Result<Vec<u64>, _>>()?;
            writes.push(Stamp {
                asked: v[0],
                queued: v[1],
                begun: v[2],
                inserted: v[3],
                committed: v[4],
            });
        }
    }
    let total = span(started, writes.iter().map(|w| w.committed).max().unwrap_or(0));
    let there: i64 = db::open(&path)?.query_row(
        "SELECT count(*) FROM events WHERE ledger = 'project:measure'",
        [],
        |r| r.get(0),
    )?;
    if there as usize != WRITERS * EVENTS || writes.len() != WRITERS * EVENTS {
        return Err(format!("{variant}: {there} events there").into());
    }
    std::fs::remove_dir_all(&dir)?;
    Ok(Run { writes, total })
}

fn p99(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[(values.len() * 99).div_ceil(100) - 1]
}

fn max(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(0.0, f64::max)
}

/// The most writes that asked after one write and still got SQLite's write lock before it.
fn overtaken(writes: &[Stamp]) -> usize {
    let mut by_turn: Vec<&Stamp> = writes.iter().collect();
    by_turn.sort_by_key(|w| w.begun);
    let mut asked: Vec<u64> = Vec::new();
    let mut most = 0;
    for w in by_turn {
        let at = asked.partition_point(|a| *a <= w.asked);
        most = most.max(asked.len() - at);
        asked.insert(at, w.asked);
    }
    most
}

/// What the longest wait of a run was made of: the time others spent committing, the rest of their time holding
/// SQLite's write lock, and the time nobody held it (handover: wake-up and scheduling, or an unfair sleeper).
fn longest_wait(writes: &[Stamp]) -> (f64, f64, f64, f64, usize) {
    let w = writes
        .iter()
        .max_by(|a, b| a.wait().total_cmp(&b.wait()))
        .expect("no writes");
    let overlap = |from: u64, to: u64| span(from.max(w.asked), to.min(w.begun));
    let (mut commit, mut other, mut count) = (0.0, 0.0, 0);
    for o in writes {
        let c = overlap(o.inserted, o.committed);
        let i = overlap(o.begun, o.inserted);
        if c + i > 0.0 {
            count += 1;
        }
        commit += c;
        other += i;
    }
    (w.wait(), commit, other, (w.wait() - commit - other).max(0.0), count)
}

/// `queue [rounds]`: the three variants, one after another in every round, starting with a different one each time.
pub fn measure(args: &[String]) -> Res<()> {
    let rounds: usize = args.first().map_or(Ok(10), |a| a.parse())?;
    let scratch = Scratch::create()?;
    let real = db::convert(&scratch, true)?;
    real.print();
    let mut all: [Vec<Run>; 3] = Default::default();
    println!("\n| round | variant | wait max | wait p99 | in-tx max | commit max | whole max | whole p99 | total | overtaken | longest wait = commits + other tx + nobody (writes) | io/cpu stall ms | load |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for round in 0..rounds {
        for step in 0..3 {
            let at = (round + step) % 3;
            let before = (load(), pressure("io"), pressure("cpu"));
            let run = run_once(&scratch, &real.path, VARIANTS[at], round)?;
            let w = &run.writes;
            let (wait, commit, other, gap, count) = longest_wait(w);
            println!(
                "| {} | {} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {} | {wait:.0} = {commit:.0} + {other:.0} + {gap:.0} ({count}) | {}/{} | {}..{} |",
                round + 1,
                NAMES[at],
                max(w.iter().map(Stamp::wait)),
                p99(w.iter().map(Stamp::wait).collect()),
                max(w.iter().map(|w| span(w.begun, w.committed))),
                max(w.iter().map(|w| span(w.inserted, w.committed))),
                max(w.iter().map(Stamp::whole)),
                p99(w.iter().map(Stamp::whole).collect()),
                run.total,
                overtaken(w),
                (pressure("io") - before.1) / 1000,
                (pressure("cpu") - before.2) / 1000,
                before.0,
                load(),
            );
            all[at].push(run);
        }
    }
    println!("\n## All {rounds} rounds");
    println!("| variant | wait max | wait p99 | waits >= 1 s | in-tx p99 / max | whole max | whole p99 | total median / max | overtaken max |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for (at, runs) in all.iter().enumerate() {
        let w = || runs.iter().flat_map(|r| &r.writes);
        let tx = || w().map(|w| span(w.begun, w.committed));
        println!(
            "| {} | {:.0} | {:.0} | {} of {} | {:.1} / {:.0} | {:.0} | {:.0} | {:.0} / {:.0} | {} |",
            NAMES[at],
            max(w().map(Stamp::wait)),
            p99(w().map(Stamp::wait).collect()),
            w().filter(|w| w.wait() >= 1000.0).count(),
            w().count(),
            p99(tx().collect()),
            max(tx()),
            max(w().map(Stamp::whole)),
            p99(w().map(Stamp::whole).collect()),
            crate::median(runs.iter().map(|r| r.total).collect()),
            max(runs.iter().map(|r| r.total)),
            runs.iter().map(|r| overtaken(&r.writes)).max().unwrap_or(0),
        );
        // The queue and SQLite's own lock apart.
        println!(
            "|   of which queue max {:.0}, BEGIN max {:.0}, insert max {:.0}, commit max {:.0} |",
            max(w().map(|w| span(w.asked, w.queued))),
            max(w().map(|w| span(w.queued, w.begun))),
            max(w().map(|w| span(w.begun, w.inserted))),
            max(w().map(|w| span(w.inserted, w.committed))),
        );
    }
    Ok(())
}
