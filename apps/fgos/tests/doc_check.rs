//! `fgos doc check` as a process, the wiring proof over the documentation rules: the corpus of this repository
//! checks the way `scripts/doc-health.mjs` recorded, and in a project that is not fgOS (no governance document) the
//! scopes of a call pick the documents, a finding already in the base version is `old` and does not refuse, and a
//! new one does. What each rule finds is owned by the `fgos-documentation` crate's tests; this file proves the
//! binary over them.
#![cfg(target_os = "linux")]

use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000ee";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

/// A call of the binary with its own home and state root, in `dir`.
fn run_in(dir: &Path, root: &Path, args: &[&str]) -> Output {
    Command::new(fgos_bin())
        .current_dir(dir)
        .env_clear()
        .env("HOME", root.join("home"))
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("FGOS_STATE_ROOT", root.join("state"))
        .env("FGOS_SESSION_ID", SESSION)
        .args(args)
        .output()
        .unwrap()
}

fn data_of(out: &Output) -> Value {
    let envelope: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
    envelope["data"].clone()
}

#[test]
fn the_corpus_of_this_repository_checks_clean_as_the_script_recorded() {
    let repo = fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
    let scratch = fgos_process::test_support::temp_dir()
        .join(format!("fgos-doc-check-corpus-{}", std::process::id()));
    fs::create_dir_all(scratch.join("home")).unwrap();
    fs::create_dir_all(scratch.join("state")).unwrap();
    fs::set_permissions(scratch.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
    let out = run_in(&repo, &scratch, &["doc", "check", "--all", "--json"]);
    let _ = fs::remove_dir_all(&scratch);
    let data = data_of(&out);
    let vectors: Value = serde_json::from_str(include_str!(
        "../../../packages/documentation/contracts/doc-checks-vectors.v1.json"
    ))
    .unwrap();
    assert_eq!(
        data["findings"], vectors["corpus"]["findings"],
        "the script found nothing in the corpus, and the host finds the same: {data}"
    );
    assert_eq!(data["warnings"], vectors["corpus"]["warnings"], "{data}");
    assert!(
        data["counts"]["files"].as_u64().unwrap() > 0,
        "the population is not empty: {data}"
    );
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}

/// A project that is not fgOS: a repository with a `docs/` tree and the `.fgos` marks of an initialised project.
struct Project {
    root: PathBuf,
}

impl Project {
    fn new() -> Self {
        static SCENES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-doc-check-{}-{}",
            std::process::id(),
            SCENES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        git(&root, &["init", "-q", "-b", "main", "project"]);
        let project = root.join("project");
        git(&project, &["config", "fgos.machineid", "m-test"]);
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let locks = project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [root.join("state"), project.join(".git/fgos"), locks] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        fs::write(project.join(".gitignore"), ".fgos/\n").unwrap();
        Self { root }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn write(&self, path: &str, text: &str) {
        let at = self.project().join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }

    fn commit_all(&self) {
        git(&self.project(), &["add", "-A"]);
        git(&self.project(), &["commit", "-q", "-m", "state"]);
    }

    fn run(&self, args: &[&str]) -> Output {
        run_in(&self.project(), &self.root, args)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn targets(rows: &Value) -> Vec<String> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|f| f["target"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn in_a_project_that_is_not_fgos_the_scopes_pick_documents_and_only_a_new_finding_refuses() {
    let project = Project::new();
    project.write("docs/guide.md", "# Guide\n\n[old break](gone.md)\n");
    project.write("docs/other.md", "# Other\n");
    project.commit_all();

    // Nothing changed: nothing to check, and nothing refused.
    let clean = project.run(&["doc", "check", "--json"]);
    assert_eq!(clean.status.code(), Some(0), "{clean:?}");
    assert_eq!(data_of(&clean)["counts"]["files"], 0);

    // The whole corpus counts the old break, since `--all` has no base to compare with.
    let all = project.run(&["doc", "check", "--all", "--json"]);
    assert_eq!(all.status.code(), Some(1), "{all:?}");
    assert_eq!(targets(&data_of(&all)["findings"]), ["gone.md"]);

    // An edit that adds a break: the new one refuses, the one that was there before is reported as old. Rules that
    // describe fgOS's own documents are not run: the backticked path and the verb are never findings here.
    project.write(
        "docs/guide.md",
        "# Guide\n\n[old break](gone.md)\n\nA new paragraph with `src/nowhere.rs` and `fgos nonsense`.\n[new break](also-gone.md)\n",
    );
    let edited = project.run(&["doc", "check", "--json"]);
    assert_eq!(edited.status.code(), Some(1), "{edited:?}");
    let data = data_of(&edited);
    assert_eq!(targets(&data["findings"]), ["also-gone.md"], "{data}");
    assert_eq!(targets(&data["old"]), ["gone.md"], "{data}");
    let text = project.run(&["doc", "check"]);
    let shown = String::from_utf8_lossy(&text.stdout);
    assert!(
        shown.contains("docs/guide.md:6: unresolved-link"),
        "{shown}"
    );
    assert!(
        shown.contains("old (not counted): docs/guide.md:3"),
        "{shown}"
    );

    // The same edit named by path, and against a base that is not HEAD.
    let named = project.run(&["doc", "check", "--json", "--", "docs/guide.md"]);
    assert_eq!(targets(&data_of(&named)["findings"]), ["also-gone.md"]);
    let before = project.run(&["doc", "check", "--diff", "HEAD", "--json"]);
    assert_eq!(targets(&data_of(&before)["findings"]), ["also-gone.md"]);
    let unknown = project.run(&["doc", "check", "--diff", "no-such-ref", "--json"]);
    assert_eq!(unknown.status.code(), Some(4), "{unknown:?}");

    // A new, untracked document is a change too.
    project.write("docs/new.md", "# New\n\n[break](nowhere.md)\n");
    let added = data_of(&project.run(&["doc", "check", "--json"]));
    assert_eq!(
        targets(&added["findings"]),
        ["also-gone.md", "nowhere.md"],
        "{added}"
    );

    // Staged: the index's documents, judged on the working tree's text; an unstaged edit on top is refused.
    git(&project.project(), &["add", "docs/guide.md", "docs/new.md"]);
    let staged = project.run(&["doc", "check", "--staged", "--json"]);
    assert_eq!(
        targets(&data_of(&staged)["findings"]),
        ["also-gone.md", "nowhere.md"]
    );
    project.write("docs/new.md", "# New\n\n[break](nowhere.md)\n\nMore.\n");
    let mixed = project.run(&["doc", "check", "--staged", "--json"]);
    assert_eq!(mixed.status.code(), Some(4), "{mixed:?}");
    assert!(
        String::from_utf8_lossy(&mixed.stderr).contains("docs/new.md"),
        "{mixed:?}"
    );

    // One scope at a time.
    let two = project.run(&["doc", "check", "--all", "--staged"]);
    assert_eq!(two.status.code(), Some(4), "{two:?}");
}
