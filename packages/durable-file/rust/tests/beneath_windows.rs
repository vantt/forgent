//! Open-beneath on real Windows directories: a link at every position, an escape, a wrong type, the revision, the
//! identity and the atomic replace. The Unix counterparts are `beneath.rs` and `dir_replace.rs`.
#![cfg(windows)]
use fgos_durable_file::{
    ensure_dir_beneath, open_beneath, open_dir_beneath, BeneathError, BeneathRefusal, Dir,
};
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::fs;
use std::os::windows::fs::{symlink_dir, symlink_file};
use std::path::{Path, PathBuf};

fn tree(name: &str) -> PathBuf {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-beneath-win-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("root/.fgos/sub")).unwrap();
    fs::create_dir_all(root.join("outside")).unwrap();
    fs::write(root.join("root/.fgos/config.yaml"), b"a: 1\n").unwrap();
    fs::write(root.join("outside/secret.yaml"), b"s: 1\n").unwrap();
    root
}

/// A directory junction (`mklink /J`), which needs no privilege.
fn junction(link: &Path, target: &Path) {
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap();
    assert!(status.status.success(), "{status:?}");
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Missing,
    Opened,
    Refused(BeneathRefusal),
}

fn outcome(root: &Path, relative: &str) -> Outcome {
    match open_beneath(root, Path::new(relative)) {
        Ok(None) => Outcome::Missing,
        Ok(Some(_)) => Outcome::Opened,
        Err(BeneathError::Refused(why)) => Outcome::Refused(why),
        Err(other) => panic!("unexpected io error for {relative}: {other}"),
    }
}

#[test]
fn every_position_of_a_link_escape_or_odd_type_is_named() {
    let base = tree("table");
    let root = base.join("root");
    junction(&root.join("junction-dir"), &base.join("outside"));
    symlink_file(
        base.join("outside/secret.yaml"),
        root.join(".fgos/linked.yaml"),
    )
    .unwrap();
    symlink_dir(base.join("outside"), root.join("linked-dir")).unwrap();
    let table: [(&str, Outcome); 12] = [
        (".fgos/config.yaml", Outcome::Opened),
        ("./.fgos/config.yaml", Outcome::Opened),
        (".fgos/absent.yaml", Outcome::Missing),
        ("nodir/config.yaml", Outcome::Missing),
        (
            ".fgos/linked.yaml",
            Outcome::Refused(BeneathRefusal::Symlink),
        ),
        (
            "linked-dir/secret.yaml",
            Outcome::Refused(BeneathRefusal::Symlink),
        ),
        (
            "junction-dir/secret.yaml",
            Outcome::Refused(BeneathRefusal::Symlink),
        ),
        (".fgos/sub", Outcome::Refused(BeneathRefusal::NotRegular)),
        (
            ".fgos/config.yaml/child",
            Outcome::Refused(BeneathRefusal::NotRegular),
        ),
        (
            "../outside/secret.yaml",
            Outcome::Refused(BeneathRefusal::Escape),
        ),
        ("", Outcome::Refused(BeneathRefusal::Escape)),
        (".", Outcome::Refused(BeneathRefusal::Escape)),
    ];
    for (relative, want) in table {
        assert_eq!(outcome(&root, relative), want, "{relative}");
    }
    // An absolute path is an escape on its own, and a link as the root is refused as a link.
    let absolute = base.join("outside/secret.yaml");
    assert_eq!(
        outcome(&root, absolute.to_str().unwrap()),
        Outcome::Refused(BeneathRefusal::Escape)
    );
    junction(&base.join("root-junction"), &root);
    assert_eq!(
        outcome(&base.join("root-junction"), ".fgos/config.yaml"),
        Outcome::Refused(BeneathRefusal::Symlink)
    );
    assert_eq!(
        outcome(&base.join("no-root"), ".fgos/config.yaml"),
        Outcome::Missing
    );
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn read_returns_the_bytes_the_sha256_of_exactly_those_bytes_and_honours_the_bound() {
    let base = tree("read");
    let root = base.join("root");
    let opened = open_beneath(&root, Path::new(".fgos/config.yaml"))
        .unwrap()
        .unwrap();
    let read = opened.read(5).unwrap();
    assert_eq!(read.bytes, b"a: 1\n");
    assert_eq!(read.revision, format!("{:x}", Sha256::digest(b"a: 1\n")));
    let over = open_beneath(&root, Path::new(".fgos/config.yaml"))
        .unwrap()
        .unwrap();
    assert!(matches!(
        over.read(4),
        Err(BeneathError::Refused(BeneathRefusal::TooLarge))
    ));
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn a_file_being_read_can_be_replaced_by_rename_and_the_read_keeps_the_old_bytes() {
    let base = tree("rename");
    let root = base.join("root");
    let opened = open_beneath(&root, Path::new(".fgos/config.yaml"))
        .unwrap()
        .unwrap();
    fs::write(root.join(".fgos/new.yaml"), b"b: 2\n").unwrap();
    fs::rename(root.join(".fgos/new.yaml"), root.join(".fgos/config.yaml")).unwrap();
    assert_eq!(opened.read(64).unwrap().bytes, b"a: 1\n");
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn the_identity_belongs_to_the_directory_and_differs_between_directories() {
    let base = tree("identity");
    let root = base.join("root");
    let opened = open_beneath(&root, Path::new(".fgos/config.yaml"))
        .unwrap()
        .unwrap();
    let fgos = open_dir_beneath(&root, Path::new(".fgos"))
        .unwrap()
        .unwrap();
    let sub = open_dir_beneath(&root, Path::new(".fgos/sub"))
        .unwrap()
        .unwrap();
    assert_eq!(opened.parent_identity(), fgos.identity().unwrap());
    assert_ne!(fgos.identity().unwrap(), sub.identity().unwrap());
    assert!(open_dir_beneath(&root, Path::new("nodir"))
        .unwrap()
        .is_none());
    // Open handles hold their directories: release them before the tree is removed.
    drop((opened, fgos, sub));
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn ensure_dir_creates_the_missing_directories_keeps_existing_ones_and_never_follows_a_link() {
    let base = tree("ensure");
    let root = base.join("root");
    let made = ensure_dir_beneath(&root, Path::new(".fgos/private/deep"), 0o700).unwrap();
    assert!(root.join(".fgos/private/deep").is_dir());
    let again = ensure_dir_beneath(&root, Path::new(".fgos/private/deep"), 0o700).unwrap();
    assert_eq!(made.identity().unwrap(), again.identity().unwrap());
    drop((made, again));
    junction(&root.join("hop"), &base.join("outside"));
    assert!(matches!(
        ensure_dir_beneath(&root, Path::new("hop/inside"), 0o700),
        Err(BeneathError::Refused(BeneathRefusal::Symlink))
    ));
    assert!(!base.join("outside/inside").exists());
    assert!(matches!(
        ensure_dir_beneath(&base.join("no-root"), Path::new("x"), 0o700),
        Err(BeneathError::Io(_))
    ));
    fs::remove_dir_all(&base).unwrap();
}

fn names(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    found
}

#[test]
fn a_replace_swaps_the_content_atomically_leaves_no_temporary_and_refuses_anything_but_a_plain_name(
) {
    let base = tree("replace");
    let root = base.join("root");
    let dir = Dir::open(&root.join(".fgos")).unwrap().unwrap();
    dir.replace(OsStr::new("config.yaml"), b"b: 2\n", 0o600)
        .unwrap();
    assert_eq!(fs::read(root.join(".fgos/config.yaml")).unwrap(), b"b: 2\n");
    dir.replace(OsStr::new("fresh.yaml"), b"c: 3\n", 0o600)
        .unwrap();
    assert_eq!(
        names(&root.join(".fgos")),
        ["config.yaml", "fresh.yaml", "sub"]
    );
    for bad in ["", ".", "..", "a\\b", "a/b"] {
        let error = dir.replace(OsStr::new(bad), b"x", 0o600).unwrap_err();
        assert_eq!(error.step, "name-check", "{bad:?}");
    }
    assert_eq!(
        dir.file_mode(OsStr::new("config.yaml")).unwrap(),
        Some(0o600)
    );
    assert_eq!(dir.file_mode(OsStr::new("absent")).unwrap(), None);
    assert!(matches!(
        dir.file_mode(OsStr::new("sub")),
        Err(BeneathError::Refused(BeneathRefusal::NotRegular))
    ));
    drop(dir);
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn a_directory_held_open_cannot_be_swapped_for_a_link_so_a_replace_lands_in_it() {
    let base = tree("held");
    let root = base.join("root");
    let dir = Dir::open(&root.join(".fgos")).unwrap().unwrap();
    // The held directory refuses to be renamed away, which is what stops a swap for a link.
    assert!(fs::rename(root.join(".fgos"), root.join(".fgos-moved")).is_err());
    dir.replace(OsStr::new("config.yaml"), b"b: 2\n", 0o600)
        .unwrap();
    assert_eq!(fs::read(root.join(".fgos/config.yaml")).unwrap(), b"b: 2\n");
    assert!(!base.join("outside/config.yaml").exists());
    drop(dir);
    fs::remove_dir_all(&base).unwrap();
}
