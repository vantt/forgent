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

/// `fgos session list` shows a head retired for sleep as `sleeping`, with the instant it wakes. The join rules are owned
/// by `test/session-host/head-list.test.mjs`; this proves only the verb over a placement record, with a host that lists
/// no live session.
#[test]
fn session_list_shows_a_slept_head_as_sleeping_with_its_wake_instant() {
    let f = Fixture::new();
    let lineage = f.repo.join(".fgos/runtime/session-rotation/lead-p03");
    fs::create_dir_all(&lineage).unwrap();
    fs::write(
        lineage.join("placement.json"),
        r#"{"role":"head:lead-p03","persona":"lead","gen":1,"placement":{"key":"head-lead-p03-1"},"startedAt":"2026-11-26T12:00:00Z","retiredReason":"sleep","retiredAt":"2026-11-26T13:00:00Z","wakeAt":"2026-11-27T12:00:00Z","plan":"plans/261129-0719-stop-wake-never-fire","phase":"03"}"#,
    )
    .unwrap();
    let host = f.root.join("host-stub");
    fs::write(&host, "#!/bin/sh\necho '{\"data\":{\"sessions\":[]}}'\n").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&host, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bin/fgos.mjs");
    let out = std::process::Command::new("node")
        .arg(entry)
        .args(["session", "list", "--json"])
        .current_dir(&f.repo)
        .env("FGOS_HOST_BIN", &host)
        // The verb runs as an unconfined caller even when the test runs inside a confined agent.
        .env_remove("FGOS_CONFINED")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let answer: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    let rows = answer["data"]
        .as_array()
        .or_else(|| answer["data"]["heads"].as_array())
        .or_else(|| answer.as_array())
        .unwrap_or_else(|| panic!("no head rows in {text}"));
    let row = rows
        .iter()
        .find(|row| row["role"] == "head:lead-p03")
        .unwrap_or_else(|| panic!("no row for the slept head in {text}"));
    assert_eq!(row["state"], "sleeping", "{text}");
    assert_eq!(row["wakeAt"], "2026-11-27T12:00:00Z", "{text}");
}
