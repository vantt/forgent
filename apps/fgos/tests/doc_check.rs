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

/// Whose call it is: an agent's own run, the hook of an agent's commit, or a person at a shell.
#[derive(Clone, Copy)]
enum Caller {
    /// A session id in the environment, as inside an agent's session.
    Session,
    /// The commit door named the agent it commits for (`FGOS_COMMIT_FOR`), with no session id: the runner.
    CommitDoor,
    /// Neither.
    Person,
}

/// A call of the binary with its own home and state root, in `dir`.
fn run_as(caller: Caller, dir: &Path, root: &Path, args: &[&str]) -> Output {
    let mut call = Command::new(fgos_bin());
    call.current_dir(dir)
        .env_clear()
        .env("HOME", root.join("home"))
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("FGOS_STATE_ROOT", root.join("state"));
    match caller {
        Caller::Session => call.env("FGOS_SESSION_ID", SESSION),
        Caller::CommitDoor => call.env("FGOS_COMMIT_FOR", "worker-1"),
        Caller::Person => &mut call,
    };
    call.args(args).output().unwrap()
}

fn run_in(dir: &Path, root: &Path, args: &[&str]) -> Output {
    run_as(Caller::Session, dir, root, args)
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

    // Staged: the index's text of the staged paths, whatever the working tree holds on top of it.
    git(&project.project(), &["add", "docs/guide.md", "docs/new.md"]);
    let staged = project.run(&["doc", "check", "--staged", "--json"]);
    assert_eq!(
        targets(&data_of(&staged)["findings"]),
        ["also-gone.md", "nowhere.md"]
    );
    // An unstaged edit that mends the break is not what the commit would hold: the staged break still refuses.
    project.write("docs/new.md", "# New\n\nMended.\n");
    let mixed = project.run(&["doc", "check", "--staged", "--json"]);
    assert_eq!(mixed.status.code(), Some(1), "{mixed:?}");
    assert_eq!(
        targets(&data_of(&mixed)["findings"]),
        ["also-gone.md", "nowhere.md"],
        "the index's text is judged"
    );
    // And an unstaged edit that breaks a link is not judged: the staged text is clean.
    git(&project.project(), &["add", "docs/new.md"]);
    project.write("docs/new.md", "# New\n\n[break](nowhere-again.md)\n");
    let clean_index = data_of(&project.run(&["doc", "check", "--staged", "--json"]));
    assert_eq!(
        targets(&clean_index["findings"]),
        ["also-gone.md"],
        "{clean_index}"
    );

    // One scope at a time.
    let two = project.run(&["doc", "check", "--all", "--staged"]);
    assert_eq!(two.status.code(), Some(4), "{two:?}");
}

// ---- the `commit` moment through the binary ---------------------------------------------------------------------

impl Project {
    fn run_as(&self, caller: Caller, args: &[&str]) -> Output {
        run_as(caller, &self.project(), &self.root, args)
    }

    fn save_ticket(&self, target: &str) {
        self.write(
            ".fgos-doc/tickets/t-0123456789ab.json",
            &format!(
                r#"{{"v":1,"id":"t-0123456789ab","decision":"create","target":{{"path":"{target}"}},"alsoEdits":[]}}"#
            ),
        );
    }
}

/// A project whose guide is committed, and a new document staged.
fn project_with_a_staged_new_file() -> Project {
    let project = Project::new();
    project.write("docs/guide.md", "# Guide\n\ntext\n");
    project.commit_all();
    project.write("docs/new.md", "# New\n\nA claim nobody located.\n");
    git(&project.project(), &["add", "docs/new.md"]);
    project
}

#[test]
fn an_agents_commit_that_adds_a_file_with_no_ticket_is_refused_with_the_way_out_and_a_ticket_lets_it_through() {
    // The runner (the commit door names the agent, no session id) and `git commit` inside an agent session.
    for caller in [Caller::CommitDoor, Caller::Session] {
        let project = project_with_a_staged_new_file();
        let refused = project.run_as(caller, &["doc", "check", "--staged"]);
        assert_eq!(refused.status.code(), Some(1), "{refused:?}");
        let text = String::from_utf8_lossy(&refused.stdout);
        let block: Vec<&str> = text
            .lines()
            .take_while(|line| !line.starts_with("doc check:"))
            .collect();
        assert!(
            block.len() <= 20 && block.join("\n").len() <= 2000,
            "{text}"
        );
        assert!(
            block
                .iter()
                .any(|l| l.contains("docs/new.md is a new file and no ticket names it")),
            "{text}"
        );
        for command in ["fgos doc locate ", "fgos doc ticket ", "fgos doc check "] {
            assert!(text.contains(command), "{command}: {text}");
        }
        // A ticket for another file is not this file's ticket; the one for this file is.
        project.save_ticket("docs/elsewhere.md");
        assert_eq!(
            project
                .run_as(caller, &["doc", "check", "--staged"])
                .status
                .code(),
            Some(1)
        );
        project.save_ticket("docs/new.md");
        let allowed = project.run_as(caller, &["doc", "check", "--staged", "--json"]);
        assert_eq!(allowed.status.code(), Some(0), "{allowed:?}");
        let data = data_of(&allowed);
        assert_eq!(data["commit"]["passed"], true, "{data}");
        assert_eq!(data["commit"]["changes"][0]["kind"], "new-file");
    }
}

#[test]
fn a_persons_commit_with_no_ticket_is_recorded_not_refused_but_a_dead_link_still_refuses_it() {
    let project = project_with_a_staged_new_file();
    let person = project.run_as(Caller::Person, &["doc", "check", "--staged"]);
    assert_eq!(person.status.code(), Some(0), "{person:?}");
    let text = String::from_utf8_lossy(&person.stdout);
    assert!(
        text.contains("recorded, not refused: target-matches"),
        "{text}"
    );
    let data = data_of(&project.run_as(Caller::Person, &["doc", "check", "--staged", "--json"]));
    assert_eq!(data["commit"]["committer"], "person");
    // The link rule refuses everyone.
    project.write("docs/new.md", "# New\n\n[break](nowhere.md)\n");
    git(&project.project(), &["add", "docs/new.md"]);
    let broken = project.run_as(Caller::Person, &["doc", "check", "--staged"]);
    assert_eq!(broken.status.code(), Some(1), "{broken:?}");
}

#[test]
fn a_merge_runs_the_link_rules_and_none_of_the_checks_that_need_a_ticket() {
    let project = project_with_a_staged_new_file();
    let head = Command::new("git")
        .arg("-C")
        .arg(project.project())
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    fs::write(
        project.project().join(".git/MERGE_HEAD"),
        String::from_utf8(head.stdout).unwrap(),
    )
    .unwrap();
    let merged = project.run_as(Caller::CommitDoor, &["doc", "check", "--staged", "--json"]);
    assert_eq!(merged.status.code(), Some(0), "{merged:?}");
    assert_eq!(data_of(&merged)["commit"]["merge"], true);
    // A dead link in a merge still refuses.
    project.write("docs/new.md", "# New\n\n[break](nowhere.md)\n");
    git(&project.project(), &["add", "docs/new.md"]);
    let broken = project.run_as(Caller::CommitDoor, &["doc", "check", "--staged"]);
    assert_eq!(broken.status.code(), Some(1), "{broken:?}");
}

#[test]
fn a_new_section_of_a_file_the_default_branch_holds_needs_a_ticket_for_that_heading_and_an_edit_inside_a_section_needs_none(
) {
    let project = Project::new();
    project.write("docs/guide.md", "# Guide\n\n## Rules\n\ntext\n");
    project.commit_all();
    project.write("docs/guide.md", "# Guide\n\n## Rules\n\ntext, said better\n");
    git(&project.project(), &["add", "docs/guide.md"]);
    let inside = project.run_as(Caller::CommitDoor, &["doc", "check", "--staged"]);
    assert_eq!(inside.status.code(), Some(0), "{inside:?}");
    project.write(
        "docs/guide.md",
        "# Guide\n\n## Rules\n\ntext\n\n## Reclaim\n\nA claim.\n",
    );
    git(&project.project(), &["add", "docs/guide.md"]);
    let refused = project.run_as(Caller::CommitDoor, &["doc", "check", "--staged"]);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stdout).contains("is a new section of docs/guide.md"),
        "{refused:?}"
    );
    project.write(
        ".fgos-doc/tickets/t-0123456789ab.json",
        r#"{"v":1,"id":"t-0123456789ab","decision":"grow","target":{"path":"docs/guide.md","section":["Reclaim"]},"alsoEdits":[]}"#,
    );
    assert_eq!(
        project
            .run_as(Caller::CommitDoor, &["doc", "check", "--staged"])
            .status
            .code(),
        Some(0)
    );
}
