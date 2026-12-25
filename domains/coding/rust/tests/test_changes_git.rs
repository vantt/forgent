//! Changed paths read from a real repository through the git adapter: the four sources of a branch's change, both
//! halves of a rename, an unresolvable base, and the paths between two commits.

use fgos_coding::test::changes::{collect_changed, collect_range, status_clean, Change};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static REPOS: AtomicUsize = AtomicUsize::new(0);

fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn write(repo: &Path, file: &str, text: &str) {
    let path = repo.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A repository on `main` with three files, and a branch `work` checked out from it.
fn repo() -> PathBuf {
    let repo = fgos_process::test_support::temp_dir().join(format!(
        "fgos-coding-changes-{}-{}",
        std::process::id(),
        REPOS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&repo);
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    write(&repo, "a.txt", "a\n");
    write(
        &repo,
        "moved.txt",
        "a file long enough to be found again after a rename\n",
    );
    write(&repo, "staged.txt", "s\n");
    write(&repo, ".gitignore", "ignored.txt\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    git(&repo, &["checkout", "-q", "-b", "work"]);
    repo
}

fn has(changes: &[Change], path: &str, status: &str, source: &str) -> bool {
    changes
        .iter()
        .any(|c| c.path == path && c.status == status && c.source == source)
}

#[test]
fn changed_paths_come_from_four_sources_and_keep_both_rename_halves() {
    let repo = repo();
    git(&repo, &["mv", "moved.txt", "renamed.txt"]);
    write(&repo, "committed.txt", "c\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "work"]);
    write(&repo, "staged.txt", "s2\n");
    git(&repo, &["add", "staged.txt"]);
    write(&repo, "a.txt", "a2\n");
    write(&repo, "new.txt", "n\n");
    write(&repo, "ignored.txt", "i\n");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&repo, repo.join("node_modules")).unwrap();

    let collected = collect_changed(&repo, "main").unwrap();
    assert_eq!(collected.merge_base, git(&repo, &["rev-parse", "main"]));
    let c = &collected.changes;
    assert!(has(c, "committed.txt", "A", "committed"), "{c:?}");
    assert!(has(c, "staged.txt", "M", "staged"), "{c:?}");
    assert!(has(c, "a.txt", "M", "unstaged"), "{c:?}");
    assert!(has(c, "new.txt", "A", "untracked"), "{c:?}");
    let old = c
        .iter()
        .find(|x| x.path == "moved.txt")
        .expect("the old half");
    assert_eq!(
        (old.status.as_str(), old.renamed_to.as_deref()),
        ("D", Some("renamed.txt"))
    );
    let new = c
        .iter()
        .find(|x| x.path == "renamed.txt")
        .expect("the new half");
    assert_eq!(new.renamed_from.as_deref(), Some("moved.txt"));
    assert!(
        !c.iter()
            .any(|x| x.path == "ignored.txt" || x.path == "node_modules"),
        "{c:?}"
    );

    let dirty = status_clean(&repo).unwrap();
    assert!(
        dirty.contains(&"new.txt".to_owned()) && dirty.contains(&"a.txt".to_owned()),
        "{dirty:?}"
    );
    assert!(!dirty.contains(&"node_modules".to_owned()), "{dirty:?}");
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn an_unresolvable_base_is_an_error_not_an_empty_change() {
    let repo = repo();
    assert_eq!(
        collect_changed(&repo, "no-such-ref").unwrap_err(),
        "invalid or unresolvable base \"no-such-ref\""
    );
    let clean = collect_changed(&repo, "main").unwrap();
    assert!(clean.changes.is_empty(), "{:?}", clean.changes);
    assert!(status_clean(&repo).unwrap().is_empty());
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn a_range_lists_both_halves_of_a_rename() {
    let repo = repo();
    git(&repo, &["mv", "moved.txt", "renamed.txt"]);
    git(&repo, &["commit", "-q", "-m", "rename"]);
    let changes = collect_range(&repo, "main", "work").unwrap();
    assert!(has(&changes, "renamed.txt", "R", "range"), "{changes:?}");
    assert!(has(&changes, "moved.txt", "D", "range"), "{changes:?}");
    let error = collect_range(&repo, "nope", "work").unwrap_err();
    assert!(
        error.starts_with("cannot read the changes from nope to work: "),
        "{error}"
    );
    let _ = fs::remove_dir_all(&repo);
}
