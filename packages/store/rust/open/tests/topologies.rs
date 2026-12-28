//! Which store a checkout opens: a linked worktree shares the one of its main clone, a submodule has its own, and a
//! checkout whose git directory is a file is refused before anything is made.
#![cfg(unix)]
mod common;

use common::*;
use fgos_store_open::{open_for_writing, OpenError};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn init(world: &World, dir: &Path, machine: &str, options: &[&str]) {
    let mut args = vec!["init", "-q"];
    args.extend(options);
    args.push(dir.to_str().unwrap());
    git(&world.root, &args);
    git(dir, &["config", "fgos.machineid", machine]);
    git(
        dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "--allow-empty",
            "-qm",
            "seed",
        ],
    );
}

fn submodule(superproject: &Path, source: &str, name: &str) {
    git(
        superproject,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            source,
            name,
        ],
    );
}

fn common_dir(dir: &Path) -> PathBuf {
    let named = git(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    fs::canonicalize(named).unwrap()
}

fn store_of(dir: &Path) -> PathBuf {
    common_dir(dir).join("fgos/events")
}

fn written(dir: &Path, key: &str) -> (String, Vec<String>) {
    let mut store = write_to(dir);
    append(&mut store, key);
    assert!(
        store_of(dir).join("store.db").is_file(),
        "{}",
        dir.display()
    );
    (store.clone_id().unwrap().unwrap(), keys(&mut store))
}

#[test]
fn a_linked_worktree_writes_the_store_of_its_main_clone() {
    let world = World::new();
    let main = world.root.join("main");
    init(&world, &main, "machine-a", &[]);
    let linked = world.root.join("linked");
    git(
        &main,
        &[
            "worktree",
            "add",
            "--detach",
            "-q",
            linked.to_str().unwrap(),
        ],
    );
    let (clone_id, _) = written(&main, "one");
    let (same, keys) = written(&linked, "two");
    assert_eq!(store_of(&linked), store_of(&main));
    assert_eq!(same, clone_id);
    assert_eq!(keys, ["one", "two"]);
}

#[test]
fn a_submodule_has_a_store_of_its_own() {
    let world = World::new();
    let superproject = world.root.join("super");
    init(&world, &superproject, "machine-a", &[]);
    let sub = superproject.join("mod");
    init(&world, &sub, "machine-b", &[]);
    submodule(&superproject, "./mod", "mod");
    let (own, _) = written(&sub, "one");
    let (outer, keys) = written(&superproject, "two");
    assert_ne!(store_of(&sub), store_of(&superproject));
    assert_ne!(own, outer);
    assert_eq!(keys, ["two"]);
}

#[test]
fn a_checkout_whose_git_directory_is_a_file_is_refused_before_anything_is_made() {
    let world = World::new();
    let admin = world.root.join("separate-admin");
    let separate = world.root.join("separate");
    let option = format!("--separate-git-dir={}", admin.display());
    init(&world, &separate, "machine-a", &[&option]);
    let superproject = world.root.join("super");
    init(&world, &superproject, "machine-a", &[]);
    let source = world.root.join("source");
    init(&world, &source, "machine-a", &[]);
    submodule(&superproject, source.to_str().unwrap(), "absorbed");
    let absorbed = superproject.join("absorbed");
    for dir in [&separate, &absorbed] {
        match open_for_writing(dir, setup(dir), writer()) {
            Err(OpenError::Failed(error)) => assert!(
                error.detail.contains("trusted-main-gitfile-unsupported"),
                "{}",
                error.detail
            ),
            Err(other) => panic!("{}: {other}", dir.display()),
            Ok(_) => panic!("{} was opened", dir.display()),
        }
        assert!(!store_of(dir).exists(), "{}", dir.display());
    }
}

#[test]
fn a_bare_repository_holds_its_store_and_a_worktree_of_it_is_not_trusted() {
    let world = World::new();
    let source = world.root.join("source");
    init(&world, &source, "machine-a", &[]);
    let bare = world.root.join("bare.git");
    let (from, to) = (source.to_str().unwrap(), bare.to_str().unwrap());
    git(&world.root, &["clone", "-q", "--bare", from, to]);
    git(&bare, &["config", "fgos.machineid", "machine-b"]);
    let worktree = world.root.join("bare-worktree");
    let at = worktree.to_str().unwrap();
    git(&bare, &["worktree", "add", "--detach", "-q", at]);
    match open_for_writing(&worktree, setup(&source), writer()) {
        Err(OpenError::Failed(error)) => assert!(
            error.detail.contains("untrusted-worktree"),
            "{}",
            error.detail
        ),
        Err(other) => panic!("{other}"),
        Ok(_) => panic!("opened"),
    }
    assert!(!store_of(&bare).exists());
    let mut store = open_for_writing(&bare, setup(&source), writer())
        .unwrap()
        .expect("a repository");
    append(&mut store, "one");
    assert!(store_of(&bare).join("store.db").is_file());
}
