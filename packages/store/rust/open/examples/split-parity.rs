//! Converts a copy of real data into a new database and compares, byte for byte, what the database gives back with
//! what the older release's reader gives for the same copy.
//!
//! `cargo run --release -p fgos-store-open --example split-parity -- <copy>`, where `<copy>` is a clone or a bare
//! repository holding fetched event refs. Never point it at a repository in use: it is for a copy. It changes no
//! event, ref or store file; the database it makes is in the temporary directory and is removed.

use fgos_git::{GitDriver, ResolveRepo};
use fgos_store::{
    layout::{Layout, StreamId},
    read::{read_without_concurrent_pairs, ReadRequest},
};
use fgos_store_core::{envelope::line, ledger::LedgerId, ports::local::LocalStorage};
use fgos_store_open::import_copy;
use fgos_store_sqlite::SqliteStorage;
use std::{
    collections::BTreeSet, error::Error, fs, path::PathBuf, process::Command, time::Instant,
};

fn main() -> Result<(), Box<dyn Error>> {
    let copy = PathBuf::from(std::env::args_os().nth(1).ok_or("name the copy")?).canonicalize()?;
    let work = std::env::temp_dir().join(format!("split-parity-{}", std::process::id()));
    let state = work.join("state");
    fs::create_dir_all(&state)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for dir in [&work, &state] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        }
    }
    let database = work.join("parity.db");

    let started = Instant::now();
    let imported = import_copy(&copy, &database, Some(&state))?;
    println!(
        "new: {} events read and written in {:.1} s",
        imported.events,
        started.elapsed().as_secs_f64()
    );
    for skipped in &imported.skipped {
        println!("skipped: {skipped}");
    }
    let db = SqliteStorage::open_read_only(&database, Vec::new())?.ok_or("no database was made")?;
    let ledgers: Vec<LedgerId> = db.ledgers()?;
    let mut new: BTreeSet<Vec<u8>> = BTreeSet::new();
    for ledger in &ledgers {
        for event in db.events(ledger)? {
            new.insert(line(&event)?);
        }
    }

    let driver = GitDriver::new(&state).map_err(|e| e.cause)?;
    let ResolveRepo::Repository(repo) = driver.resolve_repo(&copy, &copy).map_err(|e| e.cause)?
    else {
        return Err("the copy is not a repository".into());
    };
    let machine = String::from_utf8(
        Command::new("git")
            .arg("-C")
            .arg(&copy)
            .args(["config", "--default", "split-parity", "fgos.machineid"])
            .output()?
            .stdout,
    )?;
    let layout = Layout::from_common_dir(Some(repo.common_dir()))?;
    let streams = ledgers
        .iter()
        .map(|ledger| StreamId::parse(ledger.as_str()))
        .collect::<Result<Vec<_>, _>>()?;
    let started = Instant::now();
    let answer = read_without_concurrent_pairs(
        &driver,
        &repo,
        ReadRequest {
            machine: machine.trim(),
            layout: &layout,
            // No event of the copy is taken for one this process wrote.
            origin: "00000000000000000000000000000000",
            streams: &streams,
            cursor: &Default::default(),
            folded: &[],
            project: false,
        },
    )?;
    println!(
        "old: {} events read in {:.1} s",
        answer.events.len(),
        started.elapsed().as_secs_f64()
    );
    if !answer.deferred.is_empty() || !answer.skipped_mirrors.is_empty() {
        return Err(format!(
            "the old read left out {} events and {:?}",
            answer.deferred.len(),
            answer.skipped_mirrors
        )
        .into());
    }
    let mut old: BTreeSet<Vec<u8>> = BTreeSet::new();
    for event in &answer.events {
        old.insert(line(event)?);
    }
    let bytes: usize = old.iter().map(Vec::len).sum();
    let (only_old, only_new) = (old.difference(&new).count(), new.difference(&old).count());
    for ledger in &ledgers {
        println!("{ledger}: {} events", db.events(ledger)?.len());
    }
    fs::remove_dir_all(&work)?;
    if only_old != 0 || only_new != 0 {
        return Err(format!("differ: {only_old} only old, {only_new} only new").into());
    }
    println!("equal: {} events, {bytes} bytes, byte for byte", old.len());
    Ok(())
}
