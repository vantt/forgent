//! Measures SQLite against this repository's real events, in a stand-in schema. Everything it writes lives in a
//! scratch directory (`scratch/` here, or `STORE_MEASURE_DIR`), removed at the end; the repository it reads is
//! only fetched from.

mod db;
mod fair;
mod kill_queue;
mod processes;
mod queue;
mod reads;
mod scratch;
mod today;

use std::time::Instant;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The one-minute load average, written beside every number.
pub fn load() -> String {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|t| t.split_whitespace().next().map(str::to_owned))
        .unwrap_or_else(|| "?".into())
}

pub fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

/// One line of the closing table: a number against its target.
pub struct Verdict {
    pub number: String,
    pub target: &'static str,
    pub measured: String,
    /// One-minute load averages at the start and the end of the measurement.
    pub load: (String, String),
    pub met: bool,
}

impl Verdict {
    /// A target met under load is met; a miss under a load of 4 or more is not judged.
    fn word(&self) -> &'static str {
        let idle = [&self.load.0, &self.load.1]
            .iter()
            .all(|l| l.parse::<f64>().is_ok_and(|l| l < 4.0));
        match (self.met, idle) {
            (true, _) => "met",
            (false, true) => "MISSED (idle: measure again)",
            (false, false) => "not judged (missed under load)",
        }
    }
}

pub fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("read-once") => today::read_once(rest),
        Some("writer") => processes::writer(rest),
        Some("crash-writer") => processes::crash_writer(rest),
        Some("ro-probe") => processes::ro_probe(rest),
        Some("again") => again(),
        Some("queue") => queue::measure(rest),
        Some("queue-writer") => queue::writer(rest),
        Some("queue-kills") => kill_queue::run(),
        Some("queue-member") => kill_queue::member(rest),
        None => run(),
        Some(other) => Err(format!("unknown argument {other}").into()),
    }
}

/// The timed steps with a target only (3 and 4, the latter three times), to repeat them at a quieter moment.
fn again() -> Res<()> {
    let scratch = scratch::Scratch::create()?;
    let real = db::convert(&scratch, true)?;
    real.print();
    println!("\n## Step 3 again, load {}", load());
    reads::measure(&scratch, &real.path)?;
    println!("\n## Step 4 again, three times");
    for _ in 0..3 {
        processes::eight_writers(&scratch, &real.path)?;
    }
    Ok(())
}

fn run() -> Res<()> {
    let scratch = scratch::Scratch::create()?;
    println!(
        "host cores: {}, load at start: {}",
        std::thread::available_parallelism()?,
        load()
    );

    println!("\n## Step 8: conversion and export (builds the databases the other steps read)");
    let without = db::convert(&scratch, false)?;
    let with = db::convert(&scratch, true)?;
    without.print();
    with.print();
    let real = with.path.clone();

    let mut verdicts = Vec::new();

    println!("\n## Step 1: today's whole read (crate functions, one fresh process per sample)");
    today::measure(&scratch)?;

    println!("\n## Step 3: criteria 1 and 15");
    verdicts.extend(reads::measure(&scratch, &real)?);

    println!("\n## Step 4: eight processes, 150 events each (criterion 16)");
    verdicts.push(processes::eight_writers(&scratch, &real)?);

    println!("\n## Step 5: kill between write and commit, 200 times");
    processes::kills(&scratch, &real)?;

    println!("\n## Step 6: full refold");
    reads::refold(&real)?;

    println!("\n## Step 7: read-only mount");
    processes::read_only_mount(&scratch, &real)?;

    println!("\n## Table");
    println!("| number | target | measured | load | verdict |\n|---|---|---|---|---|");
    for v in &verdicts {
        println!(
            "| {} | {} | {} | {}..{} | {} |",
            v.number,
            v.target,
            v.measured,
            v.load.0,
            v.load.1,
            v.word()
        );
    }
    println!(
        "| criterion 16, export equals source byte for byte | equal | {} | - | {} |",
        if with.ok() && without.ok() {
            "equal with and without the legacy ref"
        } else {
            "DIFFERENT"
        },
        if with.ok() && without.ok() {
            "met"
        } else {
            "MISSED"
        }
    );
    println!("\nload at end: {}", load());
    let ok = with.ok() && without.ok() && with.legacy > 0;
    if !ok {
        return Err("byte comparison or legacy read failed".into());
    }
    Ok(())
}
