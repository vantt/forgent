//! `fgos coding verify` over real repositories and real check processes: checks run in order in the worktree with
//! the merge base for `{base}`, the evidence is keyed by tree, base and policy, and a dirty tree, a tree a check
//! changes, an unresolvable base, no checks and a nested call are refused by code.
#![cfg(unix)]

use fgos_coding::settings::VerifyCheck;
use fgos_coding::test::run::spawn_child;
use fgos_coding::verify::{ladder, verify, Verified, VerifyInput, VerifyPorts, EVIDENCE_DIR};
use fgos_process::test_support::Scratch;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// A repository with a commit on `main` and one more on branch `work`; `.fgos/runtime/` is ignored. Also a log
/// file outside it the checks append to.
fn repo() -> (Scratch, PathBuf, PathBuf) {
    let root = Scratch::new("fgos-coding-verify-");
    fs::create_dir_all(root.join("repo")).unwrap();
    let repo = root.join("repo");
    git(&repo, &["init", "-q", "-b", "main"]);
    fs::write(repo.join(".gitignore"), ".fgos/runtime/\n").unwrap();
    fs::write(repo.join("a.txt"), "a\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    git(&repo, &["checkout", "-q", "-b", "work"]);
    fs::write(repo.join("b.txt"), "b\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "work"]);
    let log = root.join("log");
    (root, repo, log)
}

fn check(name: &str, script: &str) -> VerifyCheck {
    VerifyCheck {
        name: name.into(),
        run: vec!["sh".into(), "-c".into(), script.into(), "check".into()],
    }
}

fn run(repo: &Path, base: &str, checks: &[VerifyCheck], nested: bool) -> Result<Verified, String> {
    let now = || "2026-12-17T00:00:00.000Z".to_owned();
    verify(
        &VerifyInput {
            root: repo,
            main: repo,
            base,
            checks,
            proposals: &[],
            tests_digest: "tests-digest",
        },
        &VerifyPorts {
            spawn: &spawn_child,
            now: &now,
            nested,
            checks_to_stderr: false,
        },
    )
    .map_err(|r| r.code.to_owned())
}

#[test]
fn a_clean_tree_runs_matching_checks_in_order_and_records_evidence_keyed_by_its_tree() {
    let (_scratch, repo, log) = repo();
    let checks = [
        check("one", &format!("echo one >> {}", log.display())),
        check("two", &format!("echo two >> {}", log.display())),
    ];
    let verified = run(&repo, "main", &checks, false).unwrap();
    assert_eq!(fs::read_to_string(&log).unwrap(), "one\ntwo\n");
    let e = &verified.evidence;
    let tree = git(&repo, &["rev-parse", "HEAD^{tree}"]);
    let merge_base = git(&repo, &["rev-parse", "main"]);
    assert_eq!(e["tree"], tree.as_str());
    assert_eq!(e["head"], git(&repo, &["rev-parse", "HEAD"]).as_str());
    assert_eq!(e["mergeBase"], merge_base.as_str());
    assert_eq!(e["passed"], true);
    assert_eq!(e["testsDigest"], "tests-digest");
    assert_eq!(e["checks"][1]["name"], "two");
    let digest = e["checksDigest"].as_str().unwrap();
    assert_eq!(
        verified.path,
        repo.join(EVIDENCE_DIR)
            .join(&tree)
            .join(format!("{merge_base}-{}.json", &digest[..12]))
    );
    let written: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&verified.path).unwrap()).unwrap();
    assert_eq!(&written, e);
}

#[test]
fn evidence_for_another_base_or_policy_never_replaces_an_earlier_record_of_the_same_tree() {
    let (_scratch, repo, log) = repo();
    let first = run(&repo, "main", &[check("one", "true")], false).unwrap();
    let other_base = run(&repo, "HEAD", &[check("one", "true")], false).unwrap();
    let other_policy = run(
        &repo,
        "main",
        &[check("one", &format!("true {}", log.display()))],
        false,
    )
    .unwrap();
    assert_ne!(first.path, other_base.path);
    assert_ne!(first.path, other_policy.path);
    assert_eq!(first.path.parent(), other_base.path.parent());
    for verified in [&first, &other_base, &other_policy] {
        assert!(verified.path.exists());
    }
}

#[test]
fn the_first_failing_check_stops_the_rest_and_evidence_records_failed() {
    let (_scratch, repo, log) = repo();
    let checks = [
        check("one", "exit 3"),
        check("two", &format!("echo two >> {}", log.display())),
    ];
    let verified = run(&repo, "main", &checks, false).unwrap();
    assert_eq!(verified.evidence["passed"], false);
    assert_eq!(verified.evidence["checks"].as_array().unwrap().len(), 1);
    assert_eq!(verified.evidence["checks"][0]["exit"], 3);
    assert!(!log.exists(), "a check after the failing one ran");
}

#[test]
fn a_dirty_or_untracked_tree_is_refused_before_any_check_runs() {
    let (_scratch, repo, log) = repo();
    let checks = [check("one", &format!("echo one >> {}", log.display()))];
    fs::write(repo.join("untracked.txt"), "u\n").unwrap();
    assert_eq!(
        run(&repo, "main", &checks, false),
        Err("verify-tree-dirty".into())
    );
    fs::remove_file(repo.join("untracked.txt")).unwrap();
    fs::write(repo.join("a.txt"), "changed\n").unwrap();
    assert_eq!(
        run(&repo, "main", &checks, false),
        Err("verify-tree-dirty".into())
    );
    assert!(!log.exists());
}

#[test]
fn a_check_that_changes_the_tree_voids_the_evidence() {
    let (_scratch, repo, _) = repo();
    let checks = [check("writes", "echo x > a.txt")];
    assert_eq!(
        run(&repo, "main", &checks, false),
        Err("verify-tree-changed".into())
    );
    assert!(!repo.join(EVIDENCE_DIR).exists());
}

#[test]
fn an_unresolvable_base_and_empty_checks_are_refused_by_code() {
    let (_scratch, repo, _) = repo();
    assert_eq!(
        run(&repo, "no-such-ref", &[check("one", "true")], false),
        Err("verify-base-unresolvable".into())
    );
    assert_eq!(
        run(&repo, "main", &[], false),
        Err("verify-checks-undeclared".into())
    );
}

#[test]
fn the_base_word_is_replaced_by_the_merge_base_sha() {
    let (_scratch, repo, log) = repo();
    let checks = [VerifyCheck {
        name: "base".into(),
        run: vec![
            "sh".into(),
            "-c".into(),
            format!("echo \"$1\" > {}", log.display()),
            "check".into(),
            "{base}".into(),
        ],
    }];
    let verified = run(&repo, "main", &checks, false).unwrap();
    let merge_base = git(&repo, &["rev-parse", "main"]);
    assert_eq!(fs::read_to_string(&log).unwrap().trim(), merge_base);
    assert_eq!(
        verified.evidence["checks"][0]["argv"][4],
        merge_base.as_str()
    );
}

#[test]
fn verify_called_from_inside_a_check_is_refused() {
    let (_scratch, repo, _) = repo();
    assert_eq!(
        run(&repo, "main", &[check("one", "true")], true),
        Err("verify-nested".into())
    );
}

/// A project whose only marker is `cargo_toml`, committed on `work`; the ladder reads it.
fn rust_project(cargo_toml: &str, extra: &[(&str, &str)]) -> (Scratch, PathBuf) {
    let (scratch, repo, _) = repo();
    fs::write(repo.join("Cargo.toml"), cargo_toml).unwrap();
    for (name, text) in extra {
        fs::write(repo.join(name), text).unwrap();
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "rust"]);
    (scratch, repo)
}

fn argvs(checks: &[VerifyCheck]) -> Vec<String> {
    checks.iter().map(|c| c.run.join(" ")).collect()
}

#[test]
fn a_rust_project_with_no_checks_runs_the_default_ladder_in_order_and_declared_checks_replace_it() {
    let (_repo_scratch, repo) = rust_project("[workspace]\n", &[]);
    let defaults = ladder(&repo, Vec::new()).unwrap();
    let merge_base = git(&repo, &["rev-parse", "main"]);
    let seen = std::cell::RefCell::new(Vec::new());
    let spawn = |spec: &fgos_coding::test::run::ChildSpec| {
        seen.borrow_mut()
            .push(format!("{} {}", spec.program, spec.args.join(" ")));
        0
    };
    let now = || "2026-12-17T00:00:00.000Z".to_owned();
    let verified = verify(
        &VerifyInput {
            root: &repo,
            main: &repo,
            base: "main",
            checks: &defaults.checks,
            proposals: &defaults.proposals,
            tests_digest: "t",
        },
        &VerifyPorts {
            spawn: &spawn,
            now: &now,
            nested: false,
            checks_to_stderr: false,
        },
    )
    .unwrap();
    assert_eq!(
        *seen.borrow(),
        [
            "cargo check --locked --workspace --all-targets".to_owned(),
            "cargo clippy --locked --workspace --all-targets -- -D warnings".to_owned(),
            "cargo build --locked --workspace".to_owned(),
            format!("fgos coding test run --base {merge_base}"),
        ]
    );
    assert_eq!(verified.evidence["checks"][3]["name"], "tests");
    let own = vec![check("own", "true")];
    let declared = ladder(&repo, own.clone()).unwrap();
    assert_eq!(declared.checks, own);
    assert!(declared.proposals.is_empty());
}

#[test]
fn the_default_clippy_argv_is_the_cargo_clippy_step_of_ci() {
    let (_repo_scratch, repo) = rust_project("[workspace]\n", &[]);
    let ci = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.github/workflows/ci.yml"),
    )
    .unwrap();
    let line = ci
        .lines()
        .skip_while(|l| l.trim() != "- name: cargo clippy")
        .nth(1)
        .and_then(|l| l.trim().strip_prefix("run: "))
        .expect("the cargo clippy step of ci.yml");
    let clippy = &ladder(&repo, Vec::new()).unwrap().checks[1];
    assert_eq!(clippy.name, "clippy");
    assert_eq!(clippy.run.join(" "), line);
}

#[test]
fn no_language_and_no_checks_is_refused_and_a_node_only_project_gets_no_default_checks() {
    let (_scratch, repo, _) = repo();
    assert!(ladder(&repo, Vec::new()).unwrap().checks.is_empty());
    assert_eq!(
        run(&repo, "main", &[], false),
        Err("verify-checks-undeclared".into())
    );
    fs::write(repo.join("package.json"), "{}\n").unwrap();
    assert!(argvs(&ladder(&repo, Vec::new()).unwrap().checks).is_empty());
}

#[test]
fn a_rust_project_without_a_lint_baseline_is_proposed_one_and_nothing_is_written() {
    let (_bare_scratch, bare) = rust_project("[workspace]\n", &[]);
    let proposals = ladder(&bare, Vec::new()).unwrap().proposals;
    assert_eq!(proposals.len(), 1);
    assert!(proposals[0].contains("lint baseline"), "{proposals:?}");
    assert_eq!(git(&bare, &["status", "--porcelain"]), "");
    let mut verified = run(&bare, "main", &[check("one", "true")], false).unwrap();
    assert!(verified.proposals.is_empty());
    verified.proposals = proposals;
    assert!(fgos_coding::verify::render_text(&verified).contains("lint baseline: "));

    for (cargo, extra) in [
        ("[workspace]\n", vec![("clippy.toml", "")]),
        ("[workspace]\n", vec![(".clippy.toml", "")]),
        (
            "[workspace]\n[workspace.lints.clippy]\nall = \"warn\"\n",
            vec![],
        ),
        (
            "[package]\nname = \"x\"\n[lints]\nworkspace = true\n",
            vec![],
        ),
    ] {
        let (_repo_scratch, repo) = rust_project(cargo, &extra);
        assert!(
            ladder(&repo, Vec::new()).unwrap().proposals.is_empty(),
            "{cargo}"
        );
    }
}
