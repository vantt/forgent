//! Converts a copy of real data into a new database and compares, byte for byte, what the database gives back with
//! the event lines the older form holds: every `events.jsonl` behind an event ref, and the open and closed files of a
//! clone. The old lines are read with plain Git, apart from the store's own reader.
//!
//! `cargo run --release -p fgos-store-open --example split-parity -- <copy>`, where `<copy>` is a clone or a bare
//! repository holding fetched event refs. Never point it at a repository in use: it is for a copy. It changes no
//! event, ref or store file; the database it makes is in the temporary directory and is removed.

use fgos_store_core::{envelope::line, ledger::LedgerId, ports::local::LocalStorage};
use fgos_store_open::{import_copy, Layout};
use fgos_store_sqlite::SqliteStorage;
use std::{
    collections::BTreeSet,
    error::Error,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

fn git(copy: &Path, args: &[&str], input: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(copy)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().ok_or("no input")?;
    let input = input.to_owned();
    let writing = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child.wait_with_output()?;
    writing.join().map_err(|_| "git input")??;
    if !out.status.success() {
        return Err(format!("git {args:?} failed").into());
    }
    Ok(out.stdout)
}

/// The event lines of a ledger kept by the new store: batch markers and old branch and local ledgers are not.
fn take(bytes: &[u8], lines: &mut BTreeSet<Vec<u8>>) -> Result<(), Box<dyn Error>> {
    for raw in bytes.split_inclusive(|b| *b == b'\n') {
        let value: serde_json::Value = serde_json::from_slice(raw)?;
        let kept = value["stream"]
            .as_str()
            .and_then(|name| LedgerId::parse(name).ok())
            .is_some_and(|ledger| ledger.is_project());
        if value.get("kind").is_none() && kept {
            lines.insert(raw.to_vec());
        }
    }
    Ok(())
}

fn old_lines(copy: &Path) -> Result<BTreeSet<Vec<u8>>, Box<dyn Error>> {
    let mut lines = BTreeSet::new();
    let refs = String::from_utf8(git(
        copy,
        &["for-each-ref", "--format=%(refname)", "refs/fgos/"],
        "",
    )?)?;
    let events: Vec<&str> = refs
        .lines()
        .filter(|name| {
            name.starts_with("refs/fgos/events/")
                || (name.starts_with("refs/fgos/remotes/") && name.contains("/events/"))
        })
        .collect();
    let commits = String::from_utf8(git(
        copy,
        &["rev-list", "--stdin"],
        &(events.join("\n") + "\n"),
    )?)?;
    let asked: String = commits
        .lines()
        .map(|c| format!("{c}:events.jsonl\n"))
        .collect();
    let answer = git(copy, &["cat-file", "--batch"], &asked)?;
    let mut rest = answer.as_slice();
    while !rest.is_empty() {
        let end = rest
            .iter()
            .position(|b| *b == b'\n')
            .ok_or("no header line")?;
        let header = std::str::from_utf8(&rest[..end])?;
        rest = &rest[end + 1..];
        // A merge commit holds no events file.
        if header.ends_with(" missing") {
            continue;
        }
        let size: usize = header.rsplit(' ').next().ok_or("no size")?.parse()?;
        take(&rest[..size], &mut lines)?;
        rest = &rest[size + 1..];
    }
    let common = String::from_utf8(git(
        copy,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        "",
    )?)?;
    let root = Layout::new(Path::new(common.trim()))?.root;
    let mut files = Vec::new();
    for ledger in fs::read_dir(&root).into_iter().flatten() {
        let ledger = ledger?.path();
        files.push(ledger.join("active.jsonl"));
        for closed in fs::read_dir(ledger.join("closed")).into_iter().flatten() {
            files.push(closed?.path());
        }
    }
    for file in files.iter().filter(|f| f.is_file()) {
        take(&fs::read(file)?, &mut lines)?;
    }
    Ok(lines)
}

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
        let events = db.events(ledger)?;
        println!("{ledger}: {} events", events.len());
        for event in &events {
            new.insert(line(event)?);
        }
    }

    let started = Instant::now();
    let old = old_lines(&copy)?;
    println!(
        "old: {} event lines read in {:.1} s",
        old.len(),
        started.elapsed().as_secs_f64()
    );
    let bytes: usize = old.iter().map(Vec::len).sum();
    let (only_old, only_new) = (old.difference(&new).count(), new.difference(&old).count());
    fs::remove_dir_all(&work)?;
    if only_old != 0 || only_new != 0 {
        return Err(format!("differ: {only_old} only old, {only_new} only new").into());
    }
    println!("equal: {} events, {bytes} bytes, byte for byte", old.len());
    Ok(())
}
