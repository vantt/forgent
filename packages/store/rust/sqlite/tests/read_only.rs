//! Reading where nothing can be written: no lock, no new file, and nothing that is only in the log is missed.
#![cfg(unix)]
mod common;

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use common::{database, input, ledger, refill, scratch, store};
use fgos_store_core::ports::{ledger::Ledger, local::LocalStorage};
use fgos_store_sqlite::SqliteStorage;

/// Takes the write permission from the directory and its files, as a read-only mount does, until dropped.
struct ReadOnly(Vec<(PathBuf, fs::Permissions)>);

impl ReadOnly {
    fn new(dir: &Path) -> Self {
        let mut saved = Vec::new();
        let files = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
        for path in files.filter(|p| p.is_file()).chain([dir.to_owned()]) {
            let before = fs::metadata(&path).unwrap().permissions();
            let mode = before.mode() & 0o555;
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
            saved.push((path, before));
        }
        Self(saved)
    }
}

impl Drop for ReadOnly {
    fn drop(&mut self) {
        for (path, permissions) in self.0.drain(..).rev() {
            let _ = fs::set_permissions(path, permissions);
        }
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn count(dir: &Path) -> usize {
    SqliteStorage::open_read_only(&database(dir), refill())
        .unwrap()
        .expect("a written store")
        .events(&ledger())
        .unwrap()
        .len()
}

fn append(dir: &Path, key: &str) {
    store(dir)
        .ledger(&ledger())
        .unwrap()
        .append(&[input(key)])
        .unwrap();
}

#[test]
fn a_store_never_written_reads_as_absent_and_nothing_is_made() {
    let dir = scratch("never");
    assert!(SqliteStorage::open_read_only(&database(&dir), refill())
        .unwrap()
        .is_none());
    assert!(names(&dir).is_empty());
}

#[test]
fn a_closed_store_reads_on_a_read_only_directory() {
    let dir = scratch("closed");
    append(&dir, "one");
    let before = names(&dir);
    assert!(
        before.iter().any(|n| n.ends_with("-wal")),
        "the log stays after the last close: {before:?}"
    );
    let _read_only = ReadOnly::new(&dir);
    assert_eq!(count(&dir), 1);
    assert_eq!(names(&dir), before);
}

#[test]
fn what_is_only_in_the_log_is_read() {
    let dir = scratch("in-log");
    let mut open = store(&dir);
    let mut sample = open.ledger(&ledger()).unwrap();
    sample.append(&[input("one")]).unwrap();
    sample.append(&[input("two")]).unwrap();
    let _read_only = ReadOnly::new(&dir);
    assert_eq!(count(&dir), 2);
}

#[test]
fn a_database_without_its_log_reads_on_a_read_only_directory() {
    let dir = scratch("source");
    append(&dir, "one");
    let copy = scratch("alone");
    fs::copy(database(&dir), database(&copy)).unwrap();
    let _read_only = ReadOnly::new(&copy);
    // The last close wrote the log into the database.
    assert_eq!(count(&copy), 1);
    assert_eq!(names(&copy), ["store.sqlite"]);
}
