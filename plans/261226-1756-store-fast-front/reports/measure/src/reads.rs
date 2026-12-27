//! Reading kept state at the real and at double size, and a full refold.

use crate::{
    db::{self, digest, ledger_events, PROJECT, WORK},
    load, median, ms,
    scratch::Scratch,
    today::fold,
    Res, Verdict,
};
use rusqlite::{Connection, OpenFlags};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

const ALL: &str = "SELECT id, status, area, open, body FROM state WHERE ledger = ?1";
const OPEN: &str = "SELECT id, status, area, open, body FROM state WHERE ledger = ?1 AND open = 1";

/// One read as a command does it: open the database, take the rows, decode each body.
fn read(path: &Path, sql: &str, ledger: &str) -> Res<usize> {
    let db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let mut statement = db.prepare(sql)?;
    let mut rows = statement.query([ledger])?;
    let mut count = 0;
    while let Some(row) = rows.next()? {
        let body: Vec<u8> = row.get(4)?;
        std::hint::black_box(serde_json::from_slice::<serde_json::Value>(&body)?);
        count += 1;
    }
    Ok(count)
}

fn p95(path: &Path, sql: &str, ledger: &str, reads: usize) -> Res<f64> {
    let mut times = Vec::with_capacity(reads);
    for _ in 0..reads {
        let started = Instant::now();
        read(path, sql, ledger)?;
        times.push(ms(started));
    }
    times.sort_by(f64::total_cmp);
    Ok(times[(reads * 95).div_ceil(100) - 1])
}

/// Every event once more under a second clone id, on the same items.
fn history_doubled(real: &Path, to: &Path) -> Res<()> {
    let db = db::copy(real, to)?;
    let origins: Vec<String> = db
        .prepare("SELECT DISTINCT origin FROM events")?
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    for origin in origins {
        let second = &digest([origin.as_bytes()].into_iter())[..32];
        db.execute(
            "INSERT INTO events SELECT ledger, ?2, seq, ord + (SELECT max(ord) + 1 FROM events), type, scope, v,
             schema_version, ts, src, seen, h, payload FROM events WHERE origin = ?1",
            [origin.as_str(), second],
        )?;
    }
    db.execute_batch(
        "INSERT INTO legacy (file, line, raw, newline) SELECT file, line, raw, newline FROM legacy;
         PRAGMA wal_checkpoint(TRUNCATE)",
    )?;
    Ok(())
}

/// Every closed row once more under a new id.
fn closed_doubled(real: &Path, to: &Path) -> Res<()> {
    let db = db::copy(real, to)?;
    db.execute_batch(
        "INSERT INTO state SELECT ledger, id || '-again', status, area, open, body FROM state WHERE open = 0;
         PRAGMA wal_checkpoint(TRUNCATE)",
    )?;
    Ok(())
}

fn spread(values: &[f64]) -> f64 {
    let low = values.iter().copied().fold(f64::MAX, f64::min);
    let high = values.iter().copied().fold(0.0, f64::max);
    high / low - 1.0
}

/// Five runs of `reads` reads at each of the two sizes, alternating; more reads while one size scatters.
fn judge(label: &str, sql: &str, ledger: &str, real: &Path, double: &Path) -> Res<Verdict> {
    let mut reads = 200;
    loop {
        let start = load();
        let (mut one, mut two) = (Vec::new(), Vec::new());
        for _ in 0..5 {
            one.push(p95(real, sql, ledger, reads)?);
            two.push(p95(double, sql, ledger, reads)?);
        }
        let scatter = spread(&one).max(spread(&two));
        let (small, large) = (median(one.clone()), median(two.clone()));
        // More reads, but no more than keeps the five runs within about 90 s.
        let more = (reads * 5)
            .min(1000)
            .min((90_000.0 / (5.0 * (small + large))) as usize);
        if scatter > 0.10 && more > reads * 3 / 2 {
            println!(
                "  {label}: runs of one size differ by {:.0}% at {reads} reads (load {}); taking {more}",
                scatter * 100.0,
                load()
            );
            reads = more;
            continue;
        }
        let growth = large / small - 1.0;
        let met = small < 100.0 && large < 100.0 && growth <= 0.10;
        println!(
            "  {label}: rows {} -> {}; median p95 {small:.3} ms -> {large:.3} ms, growth {:+.1}% \
             ({reads} reads per run, scatter {:.0}%, load {start}..{}): {}",
            read(real, sql, ledger)?,
            read(double, sql, ledger)?,
            growth * 100.0,
            scatter * 100.0,
            load(),
            if met { "met" } else { "MISSED" }
        );
        println!("      p95 per run, real {one:.3?}, double {two:.3?}");
        return Ok(Verdict {
            number: label.to_owned(),
            target: "p95 < 100 ms, growth <= 10%",
            measured: format!(
                "{small:.2} -> {large:.2} ms, {:+.1}% (scatter {:.0}%, {reads} reads)",
                growth * 100.0,
                scatter * 100.0
            ),
            load: (start, load()),
            met,
        });
    }
}

pub fn measure(scratch: &Scratch, real: &Path) -> Res<Vec<Verdict>> {
    let dir: PathBuf = scratch.dir("db")?;
    let history = dir.join("history.sqlite");
    let closed = dir.join("closed.sqlite");
    history_doubled(real, &history)?;
    closed_doubled(real, &closed)?;
    let db = db::open(real)?;
    let plan: String = db.query_row(&format!("EXPLAIN QUERY PLAN {OPEN}"), [PROJECT], |r| {
        r.get(3)
    })?;
    println!("open-entry query plan: {plan}");
    for (name, path) in [("real", real), ("history doubled", &history)] {
        let events: i64 =
            db::open(path)?.query_row("SELECT count(*) FROM events", [], |r| r.get(0))?;
        println!(
            "{name}: {events} events, {} bytes",
            std::fs::metadata(path)?.len()
        );
    }
    drop(db);
    let mut verdicts = Vec::new();
    for (set, ledger) in [("work items", WORK), ("supervision queue", PROJECT)] {
        verdicts.push(judge(
            &format!("criterion 1, {set}, history doubled"),
            ALL,
            ledger,
            real,
            &history,
        )?);
        verdicts.push(judge(
            &format!("criterion 15, {set}, closed entries doubled"),
            OPEN,
            ledger,
            real,
            &closed,
        )?);
    }
    Ok(verdicts)
}

pub fn refold(real: &Path) -> Res<()> {
    for (ledger, how) in [
        (PROJECT, "stand-in fold that reads every payload"),
        (WORK, "work-item View, the owner's public fold"),
    ] {
        let mut total = Vec::new();
        let mut events = 0;
        for _ in 0..3 {
            let started = Instant::now();
            let db = db::open(real)?;
            let rows = ledger_events(&db, ledger)?;
            fold(ledger, &rows)?;
            total.push(ms(started));
            events = rows.len();
        }
        println!(
            "  {ledger}: {events} events, {:.0} ms (median of 3; {how}); load {}",
            median(total),
            load()
        );
    }
    Ok(())
}
