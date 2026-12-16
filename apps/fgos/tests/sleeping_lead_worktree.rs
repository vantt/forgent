#![cfg(unix)]
// A lead that sleeps keeps its phase worktree, `<plan dir name>-p<NN>`, and its unlanded work. Nothing holds the
// worktree while the lead is asleep, so it is safe only through the checkout door's refusals: this proves, on a real
// temporary repository, that a land on trunk and the supervisor's cleanup (`worktree remove --delivered-to`) leave a
// committed-but-unlanded change and an uncommitted one in place, and that the lead skill's lookup in
// `git worktree list` finds the same directory when the lead wakes.

// The checkout fixture shared with the execution crate's own tests, loaded from this file so the process-wide
// `HOME`/npm writes it makes stay inside this binary (see `Cargo.toml`).
#[path = "../../../packages/execution/checkout/tests/common/mod.rs"]
mod common;

use crate::common::{git, Fixture};
use fgos_checkout::{remove_worktree, Context, WorkRemove};
use std::fs;
use std::path::Path;

const PLAN_DIR: &str = "261129-0719-stop-wake-never-fire";
const PHASE: &str = "03";

fn cleanup(f: &Fixture, path: &Path) -> Result<(), String> {
    remove_worktree(&WorkRemove {
        ctx: Context {
            repo_root: f.repo.clone(),
            state_root: f.state.clone(),
            writer: "fixture".into(),
        },
        path: path.into(),
        delivered_to: Some("trunk".into()),
        retain_to: None,
    })
    .map(|_| ())
    .map_err(|e| e.message)
}

/// The lead skill's lookup: the registered worktree whose directory is `<plan dir name>-p<NN>`.
fn registered(f: &Fixture, name: &str) -> Option<String> {
    git(&f.repo, &["worktree", "list", "--porcelain"])
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .find(|path| path.ends_with(&format!("/{name}")))
        .map(str::to_owned)
}

#[test]
fn a_slept_lead_finds_its_committed_and_uncommitted_changes_in_its_phase_worktree_after_a_land_and_cleanup(
) {
    let f = Fixture::new();
    let name = format!("{PLAN_DIR}-p{PHASE}");
    let path = f.root.join(&name);
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &format!("{PLAN_DIR}/p{PHASE}"),
            path.to_str().unwrap(),
            "trunk",
        ],
    );
    // Before sleeping: one committed change that is not landed, one that is not even committed.
    fs::write(path.join("committed.txt"), "committed\n").unwrap();
    git(&path, &["add", "committed.txt"]);
    git(&path, &["commit", "-qm", "work before sleeping"]);
    let unlanded = git(&path, &["rev-parse", "HEAD"]);
    fs::write(path.join("uncommitted.txt"), "uncommitted\n").unwrap();
    assert_eq!(
        git(&path, &["status", "--porcelain"]),
        "?? uncommitted.txt",
        "the loose file must be present and untracked before the commit that follows"
    );

    // While it sleeps: another branch lands on trunk, then the supervisor cleans up delivered worktrees.
    fs::write(f.repo.join("landed.txt"), "landed\n").unwrap();
    git(&f.repo, &["add", "landed.txt"]);
    git(&f.repo, &["commit", "-qm", "another branch lands"]);
    let refusal = cleanup(&f, &path).unwrap_err();
    assert!(refusal.contains("worktree-dirty-preserved"), "{refusal}");

    // Commit the loose file: the worktree is clean but its tip is not on trunk, so the door still refuses.
    git(&path, &["add", "uncommitted.txt"]);
    git(&path, &["commit", "-qm", "second change"]);
    let refusal = cleanup(&f, &path).unwrap_err();
    assert!(refusal.contains("worktree-delivery-unproven"), "{refusal}");

    // On waking: both changes are still there, and the lookup finds the very same directory to reuse.
    assert_eq!(
        fs::read_to_string(path.join("committed.txt")).unwrap(),
        "committed\n"
    );
    assert_eq!(
        fs::read_to_string(path.join("uncommitted.txt")).unwrap(),
        "uncommitted\n"
    );
    git(&path, &["merge-base", "--is-ancestor", &unlanded, "HEAD"]);
    assert_eq!(
        registered(&f, &name).map(|p| fs::canonicalize(p).unwrap()),
        Some(fs::canonicalize(&path).unwrap())
    );
    assert_eq!(registered(&f, &format!("{PLAN_DIR}-p04")), None);
}
