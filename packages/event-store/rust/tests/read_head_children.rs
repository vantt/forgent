// Requires a Git write (seals and publishes history onto Git refs).
// Named gap (Windows; backlog p-emr6bbfm2i, the three files p-nej3s66fjl): this test counts the Git children the store starts by putting a `git` wrapper script first on
// PATH; a Windows process search finds `git.exe` and never a script of that name, so the wrapper sees no call.
#![cfg(any(target_os = "linux", target_os = "macos"))]
//! An Event Store read observes HEAD in the listing that reads the event refs: an attached HEAD costs
//! no separate HEAD children; a detached or unborn HEAD keeps the two-child observation.
mod common;
mod reader_support;
use fgos_event_store::{
    cursor::Cursor,
    layout::StreamId,
    legacy_import::write_readiness,
    read::{read, ReadRequest},
};
use reader_support::*;
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::{Mutex, OnceLock},
};

static PATH_SET: OnceLock<()> = OnceLock::new();
/// How many tests hold the logging `git` right now; its directory goes when the last one lets go.
static HOLDERS: Mutex<usize> = Mutex::new(0);

fn bin_dir() -> PathBuf {
    fgos_process::test_support::temp_dir().join(format!("es-read-head-bin-{}", std::process::id()))
}
fn log_path() -> PathBuf {
    bin_dir().join("argv.log")
}

/// Holds the logging `git` for one test; the last holder to drop removes its directory.
struct LoggingGit;
impl Drop for LoggingGit {
    fn drop(&mut self) {
        let mut holders = HOLDERS.lock().unwrap_or_else(|e| e.into_inner());
        *holders -= 1;
        if *holders == 0 {
            let _ = fs::remove_dir_all(bin_dir());
        }
    }
}

/// A `git` that records `<argv>` ahead of the real one on PATH, installed before any driver exists.
fn logging_git() -> LoggingGit {
    let mut holders = HOLDERS.lock().unwrap_or_else(|e| e.into_inner());
    if *holders == 0 {
        let dir = bin_dir();
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let real = Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout;
        let real = String::from_utf8(real).unwrap().trim().to_owned();
        let script = dir.join("git");
        fgos_process::test_support::install_script(
            &script,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{real}' \"$@\"\n",
                log_path().display()
            )
            .as_bytes(),
        );
        PATH_SET.get_or_init(|| {
            let mut paths = vec![dir];
            paths.extend(std::env::split_paths(
                &std::env::var_os("PATH").unwrap_or_default(),
            ));
            std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
        });
    }
    *holders += 1;
    LoggingGit
}
fn logged_lines() -> usize {
    fs::read_to_string(log_path())
        .map(|l| l.lines().count())
        .unwrap_or(0)
}
/// Subcommands of the children run against `f`'s repository after the first `from` logged lines.
fn children(f: &Fixture, from: usize) -> Vec<String> {
    let tag = format!("--git-dir={}", f.repo.git_dir().display());
    fs::read_to_string(log_path())
        .unwrap_or_default()
        .lines()
        .skip(from)
        .filter_map(|l| {
            let mut words = l.split(' ').skip_while(|w| *w != tag).skip(1);
            loop {
                match words.next()? {
                    "-c" => {
                        words.next()?;
                    }
                    option if option.starts_with('-') => {}
                    verb => return Some(verb.to_owned()),
                }
            }
        })
        .collect()
}
fn git(f: &Fixture, args: &[&str]) {
    assert!(
        Command::new("/usr/bin/git")
            .arg("-C")
            .arg(f.root.join("repo"))
            .args(args)
            .status()
            .unwrap()
            .success(),
        "{args:?}"
    );
}
fn commit(f: &Fixture) {
    git(
        f,
        &[
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "one",
        ],
    );
}
/// One read; the children it ran, after a first read that settles one-time validation.
fn read_children(f: &Fixture) -> Vec<String> {
    let streams = [StreamId::parse("project").unwrap()];
    let own = "d".repeat(32);
    let one = || {
        read(
            &f.driver,
            &f.repo,
            ReadRequest {
                layout: &f.layout,
                origin: &own,
                machine: "test-aa",
                streams: &streams,
                cursor: &Cursor::default(),
                folded: &[],
                project: true,
            },
        )
        .unwrap()
    };
    one();
    let from = logged_lines();
    one();
    children(f, from)
}
fn head_children(names: &[String]) -> usize {
    names.iter().filter(|n| *n == "symbolic-ref").count()
        + names.iter().filter(|n| *n == "rev-parse").count()
}

#[test]
fn an_attached_head_is_read_in_the_tip_listing_with_no_separate_head_children() {
    let _git = logging_git();
    let f = Fixture::new();
    commit(&f);
    let names = read_children(&f);
    assert_eq!(
        names.iter().filter(|n| *n == "for-each-ref").count(),
        1,
        "{names:?}"
    );
    assert_eq!(head_children(&names), 0, "{names:?}");
}

#[test]
fn a_detached_head_keeps_the_two_child_observation() {
    let _git = logging_git();
    let f = Fixture::new();
    commit(&f);
    git(&f, &["checkout", "-q", "--detach"]);
    let names = read_children(&f);
    assert!(names.iter().any(|n| n == "for-each-ref"), "{names:?}");
    assert_eq!(head_children(&names), 2, "{names:?}");
}

#[test]
fn an_unborn_head_keeps_the_two_child_observation() {
    let _git = logging_git();
    let f = Fixture::new();
    let names = read_children(&f);
    assert!(names.iter().any(|n| n == "for-each-ref"), "{names:?}");
    assert_eq!(head_children(&names), 2, "{names:?}");
}

#[test]
fn write_admission_of_a_commit_without_legacy_directories_reads_the_roots_in_one_object_child() {
    let _git = logging_git();
    let f = Fixture::new();
    commit(&f);
    let from = logged_lines();
    write_readiness(&f.driver, &f.repo, "origin").unwrap();
    let names = children(&f, from);
    assert_eq!(
        names.iter().filter(|n| *n == "cat-file").count(),
        1,
        "{names:?}"
    );
    assert!(!names.iter().any(|n| n == "ls-tree"), "{names:?}");
}

fn admit_children(f: &Fixture) -> Vec<String> {
    let from = logged_lines();
    write_readiness(&f.driver, &f.repo, "origin").unwrap();
    children(f, from)
}
fn count(names: &[String], verb: &str) -> usize {
    names.iter().filter(|n| *n == verb).count()
}

#[test]
fn write_admission_of_an_attached_head_observes_head_in_the_ref_listing_alone() {
    let _git = logging_git();
    let f = Fixture::new();
    commit(&f);
    let names = admit_children(&f);
    assert_eq!(count(&names, "for-each-ref"), 1, "{names:?}");
    assert_eq!(count(&names, "symbolic-ref"), 0, "{names:?}");
}

#[test]
fn write_admission_of_a_detached_head_adds_the_two_child_observation_to_the_listing() {
    let _git = logging_git();
    let f = Fixture::new();
    commit(&f);
    git(&f, &["checkout", "-q", "--detach"]);
    let names = admit_children(&f);
    assert_eq!(count(&names, "for-each-ref"), 1, "{names:?}");
    assert_eq!(count(&names, "symbolic-ref"), 1, "{names:?}");
}

#[test]
fn write_admission_of_an_unborn_head_adds_the_two_child_observation_to_the_listing() {
    let _git = logging_git();
    let f = Fixture::new();
    let names = admit_children(&f);
    // The unborn observation itself lists the branches once more.
    assert_eq!(count(&names, "for-each-ref"), 2, "{names:?}");
    assert_eq!(count(&names, "symbolic-ref"), 1, "{names:?}");
}
