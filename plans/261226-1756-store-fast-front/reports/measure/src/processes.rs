//! The steps that need processes of their own: eight writers, killed writers and the read-only mount.

use crate::{db, load, ms, scratch::Scratch, Res, Verdict};
use fgos_holder_lock::{Acquire, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS};
use rusqlite::{params, Connection, OpenFlags, TransactionBehavior};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, Command, Stdio},
    time::Instant,
};

const WRITERS: usize = 8;
const EVENTS: usize = 150;

pub(crate) fn insert(db: &Connection, origin: &str, seq: i64, payload: &[u8]) -> rusqlite::Result<usize> {
    db.execute(
        "INSERT INTO events VALUES ('project:measure', ?1, ?2, ?2, 'measure.written', 'project', 4, 1,
         '2026-01-01T00:00:00.000Z', 'measure', '{}', '', ?3)",
        params![origin, seq, payload],
    )
}

pub(crate) fn payloads(db: &Connection) -> Res<Vec<Vec<u8>>> {
    let mut statement = db.prepare(
        "SELECT payload FROM events WHERE ledger IN ('project', 'project:work-item') ORDER BY ledger, ord LIMIT 1200",
    )?;
    let rows = statement.query_map([], |r| r.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(crate) fn spawn(args: &[&str]) -> Res<Child> {
    Ok(Command::new(std::env::current_exe()?)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?)
}

/// Child process: waits for `go`, writes, and prints one line per write: lock wait and whole write, in ms.
/// Arguments: database, writer number, lock path or `-` for no queue lock.
pub fn writer(args: &[String]) -> Res<()> {
    let [path, number, lock] = args else {
        return Err("writer <db> <n> <lock|->".into());
    };
    let number: usize = number.parse()?;
    let mut db = db::open(Path::new(path))?;
    let payloads = payloads(&db)?;
    let origin = format!("writer-{number}");
    let resource = Resource::new("measure-queue", lock.as_str());
    let mut go = String::new();
    std::io::stdin().read_line(&mut go)?;
    let mut report = String::new();
    let mut failed = 0;
    for seq in 1..=EVENTS {
        let payload = &payloads[(number * EVENTS + seq) % payloads.len()];
        let started = Instant::now();
        let held = if lock == "-" {
            None
        } else {
            match fgos_holder_lock::acquire(
                &resource,
                Mode::Ex,
                Wait::Ms(60_000),
                DEFAULT_KILL_WAIT_MS,
            ) {
                Acquire::Acquired(handle) => Some(handle),
                Acquire::Unavailable { reason, detail } => {
                    return Err(format!("queue lock: {}: {detail}", reason.as_str()).into())
                }
                _ => return Err("queue lock not granted within 60 s".into()),
            }
        };
        let waited = ms(started);
        let written = (|| -> rusqlite::Result<()> {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            insert(&tx, &origin, seq as i64, payload)?;
            tx.execute(
                "INSERT OR REPLACE INTO state VALUES ('project:measure', ?1, 'open', 'measure', 1, ?2)",
                params![origin, payload],
            )?;
            tx.commit()
        })();
        let whole = ms(started);
        drop(held);
        match written {
            Ok(()) => report.push_str(&format!("{waited} {whole}\n")),
            Err(error) => {
                failed += 1;
                eprintln!("writer {number}: {error}");
            }
        }
    }
    println!("{report}failed {failed}");
    Ok(())
}

pub fn eight_writers(scratch: &Scratch, real: &Path) -> Res<Verdict> {
    let dir = scratch.dir("writers")?;
    let mut judged = None;
    for (label, queued) in [
        ("behind the queue lock (judged)", true),
        ("bare (reported only)", false),
    ] {
        let path = dir.join(format!("{queued}.sqlite"));
        drop(db::copy(real, &path)?);
        let lock = if queued {
            dir.join("queue.lock").display().to_string()
        } else {
            "-".into()
        };
        let path_text = path.display().to_string();
        let before = load();
        let mut children = (0..WRITERS)
            .map(|n| spawn(&["writer", &path_text, &n.to_string(), &lock]))
            .collect::<Res<Vec<_>>>()?;
        std::thread::sleep(std::time::Duration::from_millis(500));
        let started = Instant::now();
        for child in &mut children {
            child.stdin.take().ok_or("no stdin")?.write_all(b"go\n")?;
        }
        let (mut waits, mut wholes, mut failed) = (Vec::new(), Vec::new(), 0usize);
        for child in children {
            let out = child.wait_with_output()?;
            if !out.status.success() {
                return Err("a writer process failed".into());
            }
            for line in String::from_utf8(out.stdout)?.lines() {
                match line.split_once(' ') {
                    Some(("failed", n)) => failed += n.parse::<usize>()?,
                    Some((wait, whole)) => {
                        waits.push(wait.parse::<f64>()?);
                        wholes.push(whole.parse::<f64>()?);
                    }
                    None => {}
                }
            }
        }
        let elapsed = ms(started);
        waits.sort_by(f64::total_cmp);
        wholes.sort_by(f64::total_cmp);
        let there: i64 = db::open(&path)?.query_row(
            "SELECT count(*) FROM events WHERE ledger = 'project:measure'",
            [],
            |r| r.get(0),
        )?;
        let max = wholes.last().copied().unwrap_or(f64::NAN);
        let p99 = wholes[(wholes.len() * 99).div_ceil(100) - 1];
        let met = there as usize == WRITERS * EVENTS && failed == 0 && max < 1000.0;
        println!(
            "  {label}: {there}/{} events there, {failed} failed; longest lock wait {:.1} ms, longest whole write \
             {max:.1} ms, p99 {p99:.1} ms, run {elapsed:.0} ms; load {before}..{}: {}",
            WRITERS * EVENTS,
            waits.last().copied().unwrap_or(0.0),
            load(),
            if met { "met" } else { "MISSED" }
        );
        if queued {
            if there as usize != WRITERS * EVENTS || failed != 0 {
                return Err("an event of the run behind the queue lock is not there".into());
            }
            judged = Some(Verdict {
                number: "criterion 16, eight writers behind the queue lock".into(),
                target: "1200 events there, no wait over 1 s",
                measured: format!("{there} there, longest whole write {max:.0} ms"),
                load: (before, load()),
                met,
            });
        }
    }
    judged.ok_or_else(|| "no judged run".into())
}

/// Child process: commits one event and says so, leaves a large second transaction open and says so, then waits
/// to be killed. Arguments: database, iteration.
pub fn crash_writer(args: &[String]) -> Res<()> {
    let [path, iteration] = args else {
        return Err("crash-writer <db> <i>".into());
    };
    let iteration: i64 = iteration.parse()?;
    let mut db = db::open(Path::new(path))?;
    insert(&db, "acked", iteration, b"{}")?;
    println!("acked");
    // A small page cache pushes uncommitted pages into the WAL before the kill.
    db.execute_batch("PRAGMA cache_size=8")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let payload = vec![b'x'; 2048];
    for n in 0..100 {
        insert(&tx, "pending", iteration * 1000 + n, &payload)?;
    }
    println!("pending");
    std::io::stdout().flush()?;
    let mut never = String::new();
    std::io::stdin().read_line(&mut never)?;
    tx.commit()?;
    Ok(())
}

pub fn kills(scratch: &Scratch, real: &Path) -> Res<()> {
    let path = scratch.dir("kills")?.join("db.sqlite");
    drop(db::copy(real, &path)?);
    let path_text = path.display().to_string();
    let (mut damaged, mut lost, mut leaked) = (0, 0, 0);
    let started = Instant::now();
    for i in 1..=200i64 {
        let mut child = spawn(&["crash-writer", &path_text, &i.to_string()])?;
        let mut lines = BufReader::new(child.stdout.take().ok_or("no stdout")?).lines();
        for expected in ["acked", "pending"] {
            if lines.next().transpose()?.as_deref() != Some(expected) {
                return Err(format!("writer {i} did not reach {expected}").into());
            }
        }
        child.kill()?;
        child.wait()?;
        let db = db::open(&path)?;
        let check: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        damaged += usize::from(check != "ok");
        let count = |origin: &str| -> rusqlite::Result<i64> {
            db.query_row(
                "SELECT count(*) FROM events WHERE ledger = 'project:measure' AND origin = ?1",
                [origin],
                |r| r.get(0),
            )
        };
        lost += usize::from(count("acked")? != i);
        leaked += usize::from(count("pending")? != 0);
    }
    println!(
        "  200 kills in {:.0} ms: integrity failures {damaged}, checks missing an acknowledged event {lost}, \
         checks showing an uncommitted row {leaked}; load {}",
        ms(started),
        load()
    );
    if damaged + lost + leaked > 0 {
        return Err("a killed writer damaged or lost data".into());
    }
    Ok(())
}

/// Child process: open for reading and count, plainly or as `immutable`.
pub fn ro_probe(args: &[String]) -> Res<()> {
    let [path, mode] = args else {
        return Err("ro-probe <db> <plain|immutable>".into());
    };
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
    let uri = if mode == "immutable" {
        format!("file:{path}?immutable=1")
    } else {
        format!("file:{path}")
    };
    let answer = Connection::open_with_flags(uri, flags)
        .and_then(|db| db.query_row("SELECT count(*) FROM events", [], |r| r.get::<_, i64>(0)));
    match answer {
        Ok(count) => println!("read {count} events"),
        Err(error) => println!("refused: {error}"),
    }
    Ok(())
}

pub fn read_only_mount(scratch: &Scratch, real: &Path) -> Res<()> {
    // `with`: copied while a writer holds the database, so its -wal and -shm files exist and hold one event the
    // main file does not. `without`: a checkpointed database alone.
    let source = scratch.dir("ro-source")?.join("db.sqlite");
    let writer = db::copy(real, &source)?;
    writer.execute_batch("PRAGMA wal_autocheckpoint=0")?;
    insert(&writer, "only-in-wal", 1, b"{}")?;
    let with = scratch.dir("ro-with")?;
    for suffix in ["", "-wal", "-shm"] {
        std::fs::copy(
            format!("{}{suffix}", source.display()),
            with.join(format!("db.sqlite{suffix}")),
        )?;
    }
    let without = scratch.dir("ro-without")?;
    std::fs::copy(real, without.join("db.sqlite"))?;
    let exe = std::env::current_exe()?;
    for (label, dir) in [("with -wal and -shm", &with), ("without them", &without)] {
        for mode in ["plain", "immutable"] {
            // `unshare` makes the mount by hand; where the host refuses that to a plain user, `bwrap` may be allowed.
            let mut by_hand = Command::new("unshare");
            by_hand
                .args(["--user", "--map-root-user", "--mount", "sh", "-c"])
                .arg(
                    "mount --bind \"$1\" \"$1\" && mount -o remount,bind,ro \"$1\" && \
                     { if touch \"$1/probe\" 2>/dev/null; then echo 'mount is writable'; else \
                     \"$2\" ro-probe \"$1/db.sqlite\" \"$3\"; fi; }",
                )
                .arg("sh")
                .arg(dir)
                .arg(&exe)
                .arg(mode);
            let mut bwrap = Command::new("bwrap");
            bwrap
                .args(["--dev-bind", "/", "/", "--ro-bind"])
                .arg(dir)
                .arg(dir)
                .arg(&exe)
                .arg("ro-probe")
                .arg(dir.join("db.sqlite"))
                .arg(mode);
            for (mounter, mut command) in [("unshare", by_hand), ("bwrap", bwrap)] {
                let out = command.output()?;
                println!(
                    "  {label}, {mode} open, {mounter}: {}{}",
                    String::from_utf8_lossy(&out.stdout).trim(),
                    String::from_utf8_lossy(&out.stderr).trim()
                );
            }
        }
    }
    println!(
        "  events in the database: {} in the main file, one more in the -wal",
        {
            let db = db::open(real)?;
            db.query_row::<i64, _, _>("SELECT count(*) FROM events", [], |r| r.get(0))?
        }
    );
    Ok(())
}
