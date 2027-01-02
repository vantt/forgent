//! `fgos coding verify` over real repositories and real check processes: checks run in order in the worktree with
//! the merge base for `{base}`, the evidence is keyed by tree, base and policy, and a dirty tree, a tree a check
//! changes, an unresolvable base, no checks and a nested call are refused by code.
#![cfg(unix)]

use fgos_coding::branch_point::BuildEnv;
use fgos_coding::checks::{ladder, Ladder, Moments};
use fgos_coding::settings::{Moment, VerifyCheck};
use fgos_coding::test::outcome::{Status, TestResult};
use fgos_coding::test::run::ChildSpec;
use fgos_coding::test::store::{self, RunRow};
use fgos_coding::verify::{render_text, verify, Verified, VerifyInput, VerifyPorts, EVIDENCE_DIR};
use fgos_host_runtime::verify_contract::{read_check_report, CheckRead};
use fgos_process::test_support::Scratch;
use serde_json::json;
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

/// A report line naming `failing` in the suite `suite`; `whole` says whether that is all of the red.
fn report_line(suite: &str, failing: &[&str], whole: bool) -> String {
    let failing: Vec<serde_json::Value> = failing
        .iter()
        .map(|name| json!({"adapter": "x", "suite": suite, "classname": "", "name": name}))
        .collect();
    json!({"testsRun": 1, "failing": failing, "namesAreWholeFailure": whole}).to_string()
}

/// A shell command that writes the check's report, naming `failing` as the whole of its red.
fn report(failing: &[&str]) -> String {
    format!(
        "printf '%s\\n' '{}' >> \"$FGOS_VERIFY_REPORT\"",
        report_line("s", failing, true)
    )
}

/// A list without moments: every check is a group of its own.
fn run(repo: &Path, base: &str, checks: &[VerifyCheck], nested: bool) -> Result<Verified, String> {
    let ladder = Ladder {
        groups: checks.iter().map(|c| vec![c.clone()]).collect(),
        ..Ladder::default()
    };
    run_ladder(repo, base, &ladder, nested)
}

/// Runs a check with its output only in the copies the verify reads: what a fixture prints must not reach the log
/// of a real verify that runs this test, where it would read as that verify's own failure.
fn spawn_captured(spec: &ChildSpec) -> i32 {
    let out = std::process::Command::new(&spec.program)
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .envs(spec.env.iter().cloned())
        .output()
        .unwrap();
    for (path, bytes) in [
        (&spec.stdout_copy, out.stdout),
        (&spec.stderr_copy, out.stderr),
    ] {
        if let Some(path) = path {
            fs::write(path, bytes).unwrap();
        }
    }
    out.status.code().unwrap_or(1)
}

fn run_ladder(repo: &Path, base: &str, ladder: &Ladder, nested: bool) -> Result<Verified, String> {
    run_with_env(repo, base, ladder, nested, &BuildEnv::default())
}

fn run_with_env(
    repo: &Path,
    base: &str,
    ladder: &Ladder,
    nested: bool,
    build_env: &BuildEnv,
) -> Result<Verified, String> {
    run_handed(repo, base, ladder, nested, build_env, None)
}

/// [`run_with_env`] with the report the caller hands the verify.
fn run_handed(
    repo: &Path,
    base: &str,
    ladder: &Ladder,
    nested: bool,
    build_env: &BuildEnv,
    report: Option<&Path>,
) -> Result<Verified, String> {
    let now = || "2026-12-17T00:00:00.000Z".to_owned();
    let checkout = |path: &Path, tip: &str| {
        git(
            repo,
            &["worktree", "add", "--detach", path.to_str().unwrap(), tip],
        );
        Ok(())
    };
    let remove_checkout = |path: &Path, _tip: &str| {
        git(
            repo,
            &["worktree", "remove", "--force", path.to_str().unwrap()],
        );
        Ok(())
    };
    verify(
        &VerifyInput {
            root: repo,
            main: repo,
            base,
            moment: "before-land",
            dirty: false,
            ladder,
            tests_digest: "tests-digest",
            build_env,
            report,
        },
        &VerifyPorts {
            spawn: &spawn_captured,
            now: &now,
            nested,
            checks_to_stderr: false,
            checkout: &checkout,
            remove_checkout: &remove_checkout,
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
    let path = verified.path.clone().unwrap();
    assert_eq!(
        path,
        repo.join(EVIDENCE_DIR)
            .join(&tree)
            .join(format!("{merge_base}-{}.json", &digest[..12]))
    );
    let written: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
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
    let parent = |v: &Verified| v.path.as_ref().unwrap().parent().map(Path::to_path_buf);
    assert_eq!(parent(&first), parent(&other_base));
    for verified in [&first, &other_base, &other_policy] {
        assert!(verified.path.as_ref().unwrap().exists());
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

fn argvs(ladder: &Ladder) -> Vec<String> {
    let checks = ladder.groups.iter().flatten();
    checks.map(|c| c.run.join(" ")).collect()
}

#[test]
fn a_rust_project_with_no_checks_runs_the_default_ladder_in_order_and_declared_checks_replace_it() {
    let (_repo_scratch, repo) = rust_project("[workspace]\n", &[]);
    let defaults = ladder(&repo, Vec::new(), Moments::before_land(None)).unwrap();
    let merge_base = git(&repo, &["rev-parse", "main"]);
    let seen = std::cell::RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| {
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
            moment: "before-land",
            dirty: false,
            ladder: &defaults,
            tests_digest: "t",
            build_env: &BuildEnv::default(),
            report: None,
        },
        &VerifyPorts {
            spawn: &spawn,
            now: &now,
            nested: false,
            checks_to_stderr: false,
            checkout: &|_, _| Err("every check is green".to_owned()),
            remove_checkout: &|_, _| Ok(()),
        },
    )
    .unwrap();
    assert_eq!(
        *seen.borrow(),
        [
            "cargo check --locked --workspace --all-targets".to_owned(),
            "cargo clippy --locked --workspace --all-targets -- -D warnings".to_owned(),
            "cargo build --locked --workspace".to_owned(),
            format!("fgos coding test run --base {merge_base} --compile-cache"),
        ]
    );
    assert_eq!(verified.evidence["checks"][3]["name"], "tests");
    let own = vec![check("own", "true")];
    let declared = ladder(&repo, own.clone(), Moments::before_land(None)).unwrap();
    assert_eq!(declared.groups, [own]);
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
    let clippy = &ladder(&repo, Vec::new(), Moments::before_land(None))
        .unwrap()
        .groups[1][0];
    assert_eq!(clippy.name, "clippy");
    assert_eq!(clippy.run.join(" "), line);
}

#[test]
fn no_language_and_no_checks_is_refused_and_a_node_only_project_gets_no_default_checks() {
    let (_scratch, repo, _) = repo();
    assert!(ladder(&repo, Vec::new(), Moments::before_land(None))
        .unwrap()
        .groups
        .is_empty());
    assert_eq!(
        run(&repo, "main", &[], false),
        Err("verify-checks-undeclared".into())
    );
    fs::write(repo.join("package.json"), "{}\n").unwrap();
    assert!(argvs(&ladder(&repo, Vec::new(), Moments::before_land(None)).unwrap()).is_empty());
}

#[test]
fn a_rust_project_without_a_lint_baseline_is_proposed_one_and_nothing_is_written() {
    let (_bare_scratch, bare) = rust_project("[workspace]\n", &[]);
    let proposals = ladder(&bare, Vec::new(), Moments::before_land(None))
        .unwrap()
        .proposals;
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
            ladder(&repo, Vec::new(), Moments::before_land(None))
                .unwrap()
                .proposals
                .is_empty(),
            "{cargo}"
        );
    }
}

fn groups(of: &[&[&str]]) -> Option<Moment> {
    Some(Moment::Groups(
        of.iter()
            .map(|g| g.iter().map(|n| (*n).to_owned()).collect())
            .collect(),
    ))
}

#[test]
fn every_check_of_a_group_runs_and_a_red_group_stops_the_later_ones() {
    let (_scratch, repo, log) = repo();
    let mark = |name: &str| check(name, &format!("echo {name} >> {}", log.display()));
    let red = |name: &str| {
        // Red only on the branch (b.txt), so a new red.
        let script = format!(
            "echo {name} >> {}; test ! -f b.txt || {{ {}; exit 1; }}",
            log.display(),
            report(&["x"])
        );
        check(name, &script)
    };
    let ladder = Ladder {
        groups: vec![
            vec![red("one"), mark("two"), red("three")],
            vec![mark("four")],
            vec![mark("five")],
        ],
        ..Ladder::default()
    };
    let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
    // The two red checks ran once more at the branch point; the green one did not.
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        "one\ntwo\nthree\none\nthree\n"
    );
    assert_eq!(verified.evidence["passed"], false);
    assert_eq!(verified.evidence["checks"].as_array().unwrap().len(), 3);
    assert_eq!(verified.not_started, ["four", "five"]);
    let text = render_text(&verified);
    assert!(
        text.contains("four: not started\nfive: not started\n"),
        "{text}"
    );
}

#[test]
fn grouping_is_part_of_the_policy_and_groups_of_one_are_the_flat_list() {
    let (_scratch, repo, _) = repo();
    let digest = |groups: Vec<Vec<VerifyCheck>>| {
        let ladder = Ladder {
            groups,
            ..Ladder::default()
        };
        run_ladder(&repo, "main", &ladder, false).unwrap().evidence["checksDigest"].clone()
    };
    let (one, two) = (check("one", "true"), check("two", "true"));
    let flat = run(&repo, "main", &[one.clone(), two.clone()], false).unwrap();
    assert_eq!(
        digest(vec![vec![one.clone()], vec![two.clone()]]),
        flat.evidence["checksDigest"]
    );
    // The sha256 of the canonical JSON of the flat list, as a release before moments wrote it.
    assert_eq!(
        flat.evidence["checksDigest"],
        "27d0a21cd81ed148d122c10cd8ed8be56d0a40f66570dd68746f7a5c67690140"
    );
    assert_ne!(digest(vec![vec![one, two]]), flat.evidence["checksDigest"]);
}

#[test]
fn a_written_moment_overrides_defaults_by_name_and_warns_about_what_it_leaves_out() {
    let (_scratch, repo) = rust_project("[workspace]\n", &[]);
    let declared = vec![
        check("clippy", "own-clippy"),
        check("lint", "own-lint"),
        check("idle", "true"),
    ];
    let own = ladder(
        &repo,
        declared.clone(),
        Moments::before_land(groups(&[&["lint", "clippy"], &["tests"]])),
    )
    .unwrap();
    assert_eq!(own.groups[0], [declared[1].clone(), declared[0].clone()]);
    assert_eq!(
        own.groups[1][0].run.join(" "),
        "fgos coding test run --base {base} --compile-cache"
    );
    assert_eq!(
        own.warnings,
        [
            "verify.checks: no moment runs \"idle\"",
            "verify.moments.before-land: default checks that do not run: check, build",
        ]
    );
    assert!(own.proposals.is_empty());
}

#[test]
fn the_default_order_keeps_the_defaults_a_project_did_not_override() {
    let (_scratch, repo) = rust_project("[workspace]\n", &[]);
    let declared = vec![check("build", "own-build")];
    let kept = ladder(
        &repo,
        declared.clone(),
        Moments::before_land(Some(Moment::Default)),
    )
    .unwrap();
    let ran: Vec<&str> = kept.groups.iter().map(|g| g[0].name.as_str()).collect();
    assert_eq!(ran, ["check", "clippy", "build", "tests"]);
    assert_eq!(kept.groups[2], declared);
    assert_eq!(
        kept.groups[0],
        ladder(&repo, Vec::new(), Moments::before_land(None))
            .unwrap()
            .groups[0]
    );
    assert!(kept.warnings.is_empty());
    assert_eq!(kept.proposals.len(), 1);
}

#[test]
fn a_moment_naming_an_unknown_check_is_refused() {
    let (_scratch, repo) = rust_project("[workspace]\n", &[]);
    let refused = ladder(
        &repo,
        Vec::new(),
        Moments::before_land(groups(&[&["check", "nope"]])),
    )
    .unwrap_err();
    assert_eq!(
        refused,
        "verify.moments.before-land: no check is named \"nope\""
    );
}

#[test]
fn a_check_is_handed_the_merge_base_the_changed_files_and_a_report() {
    let (_scratch, repo, log) = repo();
    let script = format!(
        "{{ echo \"$FGOS_VERIFY_BASE\"; cat \"$FGOS_VERIFY_CHANGED_FILES\"; \
         echo '{{\"testsRun\":1}}' >> \"$FGOS_VERIFY_REPORT\" && echo reported; }} > {}",
        log.display()
    );
    run(&repo, "main", &[check("env", &script)], false).unwrap();
    let merge_base = git(&repo, &["rev-parse", "main"]);
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        format!("{merge_base}\nb.txt\nreported\n")
    );
}

/// Owns the comparison of a red check with the branch point: the verdict per origin, that only red checks run there,
/// and that trunk red neither fails the branch nor keeps the later groups from running.
#[test]
fn a_red_check_fails_the_branch_only_when_the_branch_point_does_not_have_it_too() {
    let (_scratch, repo, log) = repo();
    let ran = |name: &str, script: &str| {
        check(name, &format!("echo {name} >> {}; {script}", log.display()))
    };
    let ladder = Ladder {
        groups: vec![
            vec![
                ran("green", "true"),
                ran("trunk", &format!("{}; exit 1", report(&["alpha"]))),
            ],
            vec![ran("later", "true")],
        ],
        ..Ladder::default()
    };
    let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
    assert_eq!(verified.evidence["passed"], true);
    assert_eq!(verified.evidence["checks"][1]["origin"], "inherited");
    assert_eq!(verified.evidence["checks"][1]["failing"][0], "alpha");
    assert!(verified.not_started.is_empty());
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        "green\ntrunk\ntrunk\nlater\n"
    );
    let text = render_text(&verified);
    assert!(
        text.contains("-- trunk red") && text.contains("(passed; trunk red: trunk)"),
        "{text}"
    );

    // b.txt is only on the branch: green at the branch point, a further failing name, and a red naming nothing.
    for (script, origin) in [
        (
            format!("test ! -f b.txt || {{ {}; exit 1; }}", report(&["gone"])),
            "introduced",
        ),
        (
            format!(
                "if test -f b.txt; then {}; else {}; fi; exit 1",
                report(&["alpha", "beta"]),
                report(&["alpha"])
            ),
            "introduced",
        ),
        // A check that writes no report is red without names.
        ("echo 'not ok 1 - alpha'; exit 1".to_owned(), "incomplete"),
    ] {
        let script = script.as_str();
        let ladder = Ladder {
            groups: vec![vec![check("red", script)], vec![check("later", "true")]],
            ..Ladder::default()
        };
        let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
        assert_eq!(verified.evidence["passed"], false, "{script}");
        assert_eq!(verified.evidence["checks"][0]["origin"], origin, "{script}");
        assert_eq!(verified.not_started, ["later"], "{script}");
        // Only a red whose names are its whole failure is run again at the branch point, and the evidence says so.
        let skipped: &[&str] = if origin == "incomplete" {
            &["red"]
        } else {
            &[]
        };
        let point = &verified.evidence["branchPoint"];
        assert_eq!(point["skipped"], serde_json::json!(skipped), "{script}");
        assert!(point["seconds"].is_number(), "{script}");
        assert!(
            render_text(&verified).contains("branch point: "),
            "{script}"
        );
    }
}

#[test]
fn a_red_with_a_part_that_names_no_test_is_never_the_trunks_red() {
    let (_scratch, repo, _log) = repo();
    // One check, two runners: the first fails as on the trunk. b.txt is only on the branch, where the second one
    // fails without naming a test and says so on its report line. The log is never read.
    let script = format!(
        "{}; test -f b.txt && echo '{{\"testsRun\":0}}' >> \"$FGOS_VERIFY_REPORT\"; exit 1",
        report(&["alpha"])
    );
    let ladder = Ladder {
        groups: vec![vec![check("two-runners", &script)]],
        ..Ladder::default()
    };
    let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
    assert_eq!(verified.evidence["checks"][0]["origin"], "incomplete");
    assert_eq!(verified.evidence["passed"], false);
    assert_eq!(verified.evidence["checks"][0]["failing"], json!(["alpha"]));
}

#[test]
fn a_red_that_ends_in_another_exit_status_than_the_branch_points_is_never_the_trunks_red() {
    let (_scratch, repo, _log) = repo();
    // A composite check: the first runner fails as on the trunk; on the branch the second one fails too, writing no
    // line at all, and the check ends with its status.
    let script = format!("{}; r=1; test -f b.txt && r=3; exit $r", report(&["alpha"]));
    let ladder = Ladder {
        groups: vec![vec![check("two-runners", &script)]],
        ..Ladder::default()
    };
    let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
    assert_eq!(verified.evidence["checks"][0]["origin"], "incomplete");
    assert_eq!(verified.evidence["passed"], false);
}

#[test]
fn a_test_run_side_that_fails_without_naming_a_test_says_so() {
    let (_scratch, repo, _log) = repo();
    fs::create_dir_all(repo.join(".fgos")).unwrap();
    fs::create_dir_all(repo.join("test")).unwrap();
    fs::write(repo.join("test/a.test.mjs"), "\n").unwrap();
    fs::write(
        repo.join(".fgos/config.yaml"),
        "startContext:\n  languages: [node]\nverify:\n  tests:\n    node:\n      run: [sh, -c, 'exit 1', runner]\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
        .args(["test", "run"])
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .env_remove("FGOS_TEST_ONLY_NAMES")
        .env("FGOS_FULL_SUITE_QUEUE", "off")
        .env("FGOS_STATE_HOME", repo.with_extension("state"))
        .current_dir(&repo)
        .output()
        .unwrap();
    assert!(!output.status.success());
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(
        said.lines()
            .any(|line| line == "check failure without test names: node"),
        "{said}"
    );
}

#[test]
fn moments_by_name_each_pack_moment_has_its_own_default_order() {
    let (_scratch, repo) = rust_project("[workspace]\n", &[]);
    let order = |name| {
        let moment = Moments {
            name,
            order: None,
            old_key: false,
            others: Vec::new(),
        };
        let resolved = ladder(&repo, Vec::new(), moment).unwrap();
        assert!(resolved.warnings.is_empty(), "{:?}", resolved.warnings);
        argvs(&resolved)
    };
    let tests = "fgos coding test run --scope";
    assert_eq!(
        order("after-unit"),
        [format!("{tests} own --base {{base}}")]
    );
    assert_eq!(
        order("after-phase"),
        [format!("{tests} affected --base {{base}}")]
    );
    let build = [
        "cargo check --locked --workspace --all-targets",
        "cargo clippy --locked --workspace --all-targets -- -D warnings",
        "cargo build --locked --workspace",
    ];
    assert_eq!(order("before-land")[..3], build);
    assert_eq!(
        order("before-land")[3],
        "fgos coding test run --base {base} --compile-cache"
    );
    assert_eq!(order("before-release")[..3], build);
    assert_eq!(
        order("before-release")[3],
        format!("{tests} all --base {{base}} --compile-cache")
    );
}

#[test]
fn a_named_moment_runs_exactly_its_own_groups_and_has_no_pack_order() {
    let (_scratch, repo) = rust_project("[workspace]\n", &[]);
    let declared = vec![check("own", "true")];
    let quick = Moments {
        name: "quick",
        order: groups(&[&["own"]]),
        old_key: false,
        others: Vec::new(),
    };
    let ran = ladder(&repo, declared.clone(), quick).unwrap();
    assert_eq!(ran.groups, std::slice::from_ref(&declared));
    assert!(ran.warnings.is_empty(), "{:?}", ran.warnings);
    let bare = Moments {
        name: "quick",
        order: Some(Moment::Default),
        old_key: false,
        others: Vec::new(),
    };
    let refused = ladder(&repo, declared, bare).unwrap_err();
    assert!(refused.starts_with("verify.moments.quick: "), "{refused}");
}

/// A red check, red on both sides, that appends to `log` where its two build variables point and what
/// `$TOOL_CACHE` holds before it writes there.
fn cache_probe(log: &Path) -> Ladder {
    let script = format!(
        "{}; test -f b.txt || {{ echo \"$TOOL_CACHE\" \"$CARGO_TARGET_DIR\" \
         \"$(cat \"$TOOL_CACHE/kept\" 2>/dev/null)\" >> {}; echo seen > \"$TOOL_CACHE/kept\"; }}; exit 1",
        report(&["alpha"]),
        log.display()
    );
    Ladder {
        groups: vec![vec![check("probe", &script)]],
        ..Ladder::default()
    }
}

/// The last line of the probe, and whether the evidence calls the run warm.
fn probed(repo: &Path, log: &Path, build_env: &BuildEnv) -> (Vec<String>, bool, Vec<String>) {
    let verified = run_with_env(repo, "main", &cache_probe(log), false, build_env).unwrap();
    assert_eq!(verified.evidence["checks"][0]["origin"], "inherited");
    let text = fs::read_to_string(log).unwrap();
    let line = text.lines().last().unwrap().split(' ');
    (
        line.map(str::to_owned).collect(),
        verified.evidence["branchPoint"]["warm"] == true,
        verified.notes,
    )
}

fn tool_cache() -> BuildEnv {
    let gate = vec!["CARGO_TARGET_DIR".to_owned()];
    BuildEnv::new(Some(vec!["TOOL_CACHE".to_owned()]), &[], gate).unwrap()
}

/// Owns where the branch-point run builds: warm in the persistent directory, cold when it cannot be, never in the
/// directory the branch builds in.
#[test]
fn the_branch_point_run_keeps_its_declared_directories_and_is_cold_when_it_cannot() {
    let (scratch, repo, log) = repo();
    let persistent = repo.join(".fgos/runtime/branch-point/TOOL_CACHE");
    let fixed = scratch.join("repo-worktrees/verify-base");
    let inside = |dir: &str| Path::new(dir).starts_with(scratch.join("repo-worktrees"));

    let (first, warm, _) = probed(&repo, &log, &tool_cache());
    assert!(warm);
    assert_eq!(Path::new(&first[0]), persistent);
    // A variable a gate points at the branch's directory is overridden though the project names no cache for it.
    assert!(inside(&first[1]), "{first:?}");
    assert_eq!(first[2], "");
    assert!(!fixed.exists());

    // A run that died left a checkout at the fixed path: it is replaced, and the directory is the same one.
    git(
        &repo,
        &[
            "worktree",
            "add",
            "--detach",
            fixed.to_str().unwrap(),
            "HEAD",
        ],
    );
    let (second, warm, _) = probed(&repo, &log, &tool_cache());
    assert!(warm);
    assert_eq!(second[2], "seen");
    assert!(!fixed.exists());

    // What no verify left there stays: a checkout on a branch, or at a commit that is in no trunk. The run is cold and
    // says which path to clear.
    let outside = git(
        &repo,
        &["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", "mine"],
    );
    for on in [&["-b", "kept"][..], &["--detach"][..]] {
        let at = if on[0] == "-b" { "HEAD" } else { &outside };
        let mut args = vec!["worktree", "add"];
        args.extend_from_slice(on);
        args.extend([fixed.to_str().unwrap(), at]);
        git(&repo, &args);
        let (cold, warm, notes) = probed(&repo, &log, &tool_cache());
        assert!(!warm && inside(&cold[0]), "{cold:?}");
        assert!(fixed.exists(), "{on:?}");
        let remedy = format!("fgos worktree remove {}", fixed.display());
        assert!(notes.iter().any(|n| n.contains(&remedy)), "{notes:?}");
        git(
            &repo,
            &["worktree", "remove", "--force", fixed.to_str().unwrap()],
        );
    }

    // Held by another verify: cold, with a directory of its own inside its own checkout.
    let lock = fgos_holder_lock::Resource::new(
        "branch-point",
        repo.join(".fgos/runtime/branch-point/.lock"),
    );
    let held = fgos_holder_lock::acquire(
        &lock,
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Try,
        fgos_holder_lock::DEFAULT_KILL_WAIT_MS,
    );
    assert!(matches!(held, fgos_holder_lock::Acquire::Acquired(_)));
    let (busy, warm, notes) = probed(&repo, &log, &tool_cache());
    assert!(!warm);
    assert!(inside(&busy[0]) && busy[2].is_empty(), "{busy:?}");
    assert!(notes.iter().any(|n| n.contains("cold")), "{notes:?}");
    drop(held);

    // A directory that cannot be used: cold too.
    fs::remove_dir_all(&persistent).unwrap();
    fs::write(&persistent, "").unwrap();
    let (unusable, warm, _) = probed(&repo, &log, &tool_cache());
    assert!(!warm && inside(&unusable[0]), "{unusable:?}");
}

#[test]
fn with_the_warm_directories_off_the_branch_point_run_still_gets_cold_ones_of_its_own() {
    let (scratch, repo, log) = repo();
    let gate = vec!["TOOL_CACHE".to_owned()];
    let off = BuildEnv::new(Some(Vec::new()), &["CARGO_TARGET_DIR"], gate).unwrap();
    let (seen, warm, notes) = probed(&repo, &log, &off);
    assert!(!warm && notes.is_empty(), "{notes:?}");
    for dir in &seen[..2] {
        assert!(
            Path::new(dir).starts_with(scratch.join("repo-worktrees")),
            "{seen:?}"
        );
    }
    assert!(!repo.join(".fgos/runtime/branch-point").exists());
    // Unnamed, the toolchains' variables are the cache; a name that is none is refused.
    let unnamed = BuildEnv::new(None, &["CARGO_TARGET_DIR"], Vec::new()).unwrap();
    assert_eq!(unnamed.warm, ["CARGO_TARGET_DIR"]);
    assert!(unnamed.cold.is_empty());
    assert!(BuildEnv::new(Some(vec!["a/b".to_owned()]), &[], Vec::new()).is_err());
}

#[test]
fn a_later_warm_run_keeps_the_dependencies_and_builds_the_projects_own_crate_again() {
    let (scratch, repo, _) = repo();
    let manifest = |name: &str, more: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n{more}")
    };
    let dep = scratch.join("dep");
    fs::create_dir_all(dep.join("src")).unwrap();
    fs::write(dep.join("Cargo.toml"), manifest("dep", "[workspace]\n")).unwrap();
    fs::write(dep.join("src/lib.rs"), "pub fn one() {}\n").unwrap();
    // The project's own crate, on the trunk, depending on one that no checkout rewrites.
    git(&repo, &["checkout", "-q", "main"]);
    fs::create_dir_all(repo.join("src")).unwrap();
    let uses = format!(
        "[dependencies]\ndep = {{ path = \"{}\" }}\n[workspace]\n",
        dep.display()
    );
    fs::write(repo.join("Cargo.toml"), manifest("own", &uses)).unwrap();
    fs::write(repo.join("src/lib.rs"), "pub fn two() { dep::one() }\n").unwrap();
    let cargo = env!("CARGO");
    let locked = Command::new(cargo)
        .args(["generate-lockfile", "--offline", "-q"])
        .current_dir(&repo)
        .status()
        .unwrap();
    assert!(locked.success());
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "crate"]);
    git(&repo, &["checkout", "-q", "work"]);
    git(&repo, &["merge", "-q", "--no-edit", "main"]);

    let log = scratch.join("build.log");
    let script = format!(
        "{}; test -f b.txt || {cargo} build --offline --color never 2>> {}; exit 1",
        report(&["alpha"]),
        log.display()
    );
    let ladder = Ladder {
        groups: vec![vec![check("build", &script)]],
        ..Ladder::default()
    };
    let build_env = BuildEnv::new(None, &["CARGO_TARGET_DIR"], Vec::new()).unwrap();
    let compiled = |name: &str| {
        let text = fs::read_to_string(&log).unwrap();
        text.matches(&format!("Compiling {name} ")).count()
    };
    let verify = || run_with_env(&repo, "main", &ladder, false, &build_env).unwrap();
    verify();
    assert_eq!((compiled("dep"), compiled("own")), (1, 1));
    // Another merge base.
    git(&repo, &["checkout", "-q", "main"]);
    fs::write(repo.join("trunk.txt"), "t\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "trunk moves"]);
    git(&repo, &["checkout", "-q", "work"]);
    git(&repo, &["merge", "-q", "--no-edit", "main"]);
    let again = verify();
    assert_eq!(again.evidence["branchPoint"]["warm"], true);
    assert_eq!((compiled("dep"), compiled("own")), (1, 2));
}

/// A ladder of one check, and the commit the branch point of the fixture repository is.
fn one_check(repo: &Path, script: &str) -> (Ladder, String) {
    let ladder = Ladder {
        groups: vec![vec![check("tests", script)]],
        ..Ladder::default()
    };
    (ladder, git(repo, &["rev-parse", "main"]))
}

/// Keeps what a run at `commit` said of the test `name`, as a run of the pack does.
fn keep_result(repo: &Path, commit: &str, clean: bool, name: &str, status: Status) {
    let run = RunRow {
        commit: Some(commit.to_owned()),
        clean,
        tests: vec![TestResult::new("x", "s", "", name, status)],
        ..RunRow::default()
    };
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    store::record(repo, &run, 30, now).unwrap();
}

#[test]
fn compare_at_base_a_kept_result_of_a_clean_run_there_answers_without_running_it_again() {
    for (kept, clean, origin, runs) in [
        (Status::Failed, true, "inherited", 1),
        (Status::Passed, true, "introduced", 1),
        (Status::Flaky, true, "introduced", 1),
        // A run on a tree that was not that commit says nothing of it: the check runs there.
        (Status::Passed, false, "inherited", 2),
    ] {
        let (_scratch, repo, log) = repo();
        let (ladder, base) = one_check(
            &repo,
            &format!(
                "echo ran >> {}; {}; exit 1",
                log.display(),
                report(&["alpha"])
            ),
        );
        keep_result(&repo, &base, clean, "alpha", kept);
        let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
        assert_eq!(verified.evidence["checks"][0]["origin"], origin, "{kept:?}");
        let ran = fs::read_to_string(&log).unwrap().lines().count();
        assert_eq!(ran, runs, "{kept:?} {clean}");
    }

    // A result of another commit, the branch's own among them, is not one of the branch point.
    let (_scratch, repo, log) = repo();
    let (ladder, _) = one_check(
        &repo,
        &format!(
            "echo ran >> {}; {}; exit 1",
            log.display(),
            report(&["alpha"])
        ),
    );
    let head = git(&repo, &["rev-parse", "HEAD"]);
    keep_result(&repo, &head, true, "alpha", Status::Passed);
    let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
    assert_eq!(verified.evidence["checks"][0]["origin"], "inherited");
    assert_eq!(fs::read_to_string(&log).unwrap().lines().count(), 2);
}

#[test]
fn compare_at_base_is_handed_the_red_tests_by_name_and_by_full_identity() {
    let (_scratch, repo, log) = repo();
    let (ladder, _) = one_check(
        &repo,
        &format!(
            "test -f b.txt || echo \"$FGOS_TEST_ONLY_NAMES $FGOS_TEST_ONLY_IDS\" >> {}; {}; exit 1",
            log.display(),
            report(&["alpha"])
        ),
    );
    run_ladder(&repo, "main", &ladder, false).unwrap();
    let said = fs::read_to_string(&log).unwrap();
    let (names, ids) = said.trim().split_once(' ').unwrap();
    assert_eq!(names, r#"["alpha"]"#, "an older runner reads names");
    let ids: serde_json::Value = serde_json::from_str(ids).unwrap();
    assert_eq!(
        ids,
        json!([{"adapter": "x", "suite": "s", "classname": "", "name": "alpha"}])
    );
}

#[test]
fn compare_at_base_a_flaky_or_missing_test_there_never_makes_the_red_the_trunks() {
    // Red there by another test, while the branch's red test only passed on its second run.
    let test = |name: &str| json!({"adapter": "x", "suite": "s", "classname": "", "name": name});
    let flaky = json!({"testsRun": 2, "failing": [test("beta")], "namesAreWholeFailure": true,
        "flaky": [test("alpha")]});
    // A listed test that gave no result there: its other names are not the whole of that red.
    let missing = report_line("s", &["alpha"], false);
    for (there, origin) in [(flaky.to_string(), "introduced"), (missing, "incomplete")] {
        let (_scratch, repo, _log) = repo();
        let (ladder, _) = one_check(
            &repo,
            &format!(
                "if test -f b.txt; then {}; else printf '%s\\n' '{there}' >> \"$FGOS_VERIFY_REPORT\"; fi; exit 1",
                report(&["alpha"])
            ),
        );
        let verified = run_ladder(&repo, "main", &ladder, false).unwrap();
        assert_eq!(verified.evidence["checks"][0]["origin"], origin, "{there}");
        assert_eq!(verified.evidence["passed"], false, "{there}");
    }
}

#[test]
fn evidence_names_the_tests_that_did_not_simply_pass_and_hands_the_totals_on() {
    let (scratch, repo, _log) = repo();
    let test = |suite: &str, name: &str| json!({"adapter": "x", "suite": suite, "classname": "", "name": name});
    let line =
        |value: serde_json::Value| format!("printf '%s\\n' '{value}' >> \"$FGOS_VERIFY_REPORT\"");
    let first = json!({"testsRun": 3, "namesAreWholeFailure": true, "missingJudged": true,
        "skipped": [test("s", "later")], "flaky": [test("s", "shaky")]});
    let second = json!({"testsRun": 2, "namesAreWholeFailure": true, "missingJudged": true,
        "skipped": [test("s", "later")], "deferred": [test("slow", "")], "missing": [test("s", "gone")]});
    let ladder = Ladder {
        groups: vec![
            vec![check("one", &line(first))],
            vec![check("two", &line(second))],
            vec![check("lint", "true")],
        ],
        ..Ladder::default()
    };
    let handed = scratch.join("handed");
    let verified = run_handed(
        &repo,
        "main",
        &ladder,
        false,
        &BuildEnv::default(),
        Some(&handed),
    )
    .unwrap();
    let tests = &verified.evidence["tests"];
    assert_eq!(tests["ran"], 5);
    for (kind, name) in [
        ("skipped", "x s::later"),
        ("deferred", "x slow"),
        ("flaky", "x s::shaky"),
        ("missing", "x s::gone"),
    ] {
        assert_eq!(tests[kind], json!({"count": 1, "names": [name]}), "{kind}");
    }
    assert_eq!(tests["unreportedChecks"], json!(["lint"]));
    let text = render_text(&verified);
    assert!(
        text.contains("skipped: 1: x s::later\n") && text.contains("missing: 1: x s::gone\n"),
        "{text}"
    );
    let CheckRead::Reported(total) = read_check_report(&handed) else {
        panic!("no total was handed on");
    };
    assert_eq!(total.tests_run, 5);
    assert_eq!(total.names.skipped.len(), 1);
    assert_eq!(total.names.missing.len(), 1);
}

/// [`run_ladder`] at a moment of the caller's, on the tree as it stands when `dirty`.
fn run_moment(repo: &Path, moment: &str, dirty: bool, script: &str) -> Result<Verified, String> {
    let ladder = Ladder {
        groups: vec![vec![check("tests", script)]],
        ..Ladder::default()
    };
    let now = || "2026-12-17T00:00:00.000Z".to_owned();
    let no_checkout = |_: &Path, _: &str| Err("no checkout here".to_owned());
    verify(
        &VerifyInput {
            root: repo,
            main: repo,
            base: "main",
            moment,
            dirty,
            ladder: &ladder,
            tests_digest: "tests-digest",
            build_env: &BuildEnv::default(),
            report: None,
        },
        &VerifyPorts {
            spawn: &spawn_captured,
            now: &now,
            nested: false,
            checks_to_stderr: false,
            checkout: &no_checkout,
            remove_checkout: &no_checkout,
        },
    )
    .map_err(|r| r.code.to_owned())
}

#[test]
fn an_uncommitted_tree_is_verified_after_a_unit_or_a_phase_under_a_name_of_its_content() {
    let (_scratch, repo, log) = repo();
    fs::write(repo.join("a.txt"), "edited\n").unwrap();
    fs::write(repo.join("new.txt"), "new\n").unwrap();
    let listed = format!("cat \"$FGOS_VERIFY_CHANGED_FILES\" > {}", log.display());
    let tree = git(&repo, &["rev-parse", "HEAD^{tree}"]);

    assert_eq!(
        run_moment(&repo, "after-unit", false, "true").unwrap_err(),
        "verify-tree-dirty"
    );
    assert_eq!(
        run_moment(&repo, "before-land", true, "true").unwrap_err(),
        "verify-dirty-moment"
    );

    let first = run_moment(&repo, "after-unit", true, &listed).unwrap();
    assert_eq!(fs::read_to_string(&log).unwrap(), "a.txt\nb.txt\nnew.txt\n");
    assert_eq!(first.evidence["passed"], true);
    assert_eq!(first.evidence["dirty"], json!(["a.txt", "new.txt"]));
    let path = first.path.unwrap();
    assert!(path.exists());
    assert!(!path.starts_with(repo.join(EVIDENCE_DIR).join(&tree)));

    // Other content, another place.
    fs::write(repo.join("new.txt"), "newer\n").unwrap();
    let second = run_moment(&repo, "after-phase", true, "true").unwrap();
    assert_ne!(second.path.unwrap().parent(), path.parent());

    // A check that changes an already uncommitted file changes the tree it verifies.
    assert_eq!(
        run_moment(&repo, "after-unit", true, "echo more >> new.txt").unwrap_err(),
        "verify-tree-changed"
    );
}

#[test]
fn an_uncommitted_red_on_the_branch_point_commit_is_compared_with_that_commit() {
    let (_scratch, repo, _log) = repo();
    git(&repo, &["checkout", "-q", "main"]);
    fs::write(repo.join("a.txt"), "edited\n").unwrap();
    let head = git(&repo, &["rev-parse", "HEAD"]);
    keep_result(&repo, &head, true, "alpha", Status::Failed);
    let script = format!("{}; exit 1", report(&["alpha"]));
    let verified = run_moment(&repo, "after-unit", true, &script).unwrap();
    assert_eq!(verified.evidence["checks"][0]["origin"], "inherited");
}

#[test]
fn a_unit_verify_that_cannot_write_its_evidence_or_make_a_checkout_still_answers() {
    let (_scratch, repo, _log) = repo();
    // A file where the evidence directory goes, as a worker that may not write there.
    fs::create_dir_all(repo.join(".fgos/runtime/coding")).unwrap();
    fs::write(repo.join(EVIDENCE_DIR), "").unwrap();
    let verified = run_moment(&repo, "after-unit", false, "true").unwrap();
    assert_eq!(verified.evidence["passed"], true);
    assert_eq!(verified.path, None);
    assert!(verified.notes[0].starts_with("no evidence written: "));

    let red = format!("{}; exit 1", report(&["alpha"]));
    let verified = run_moment(&repo, "after-phase", false, &red).unwrap();
    assert_eq!(verified.evidence["passed"], false);
    assert!(verified
        .notes
        .iter()
        .any(|n| n.contains("no checkout here")));

    assert_eq!(
        run_moment(&repo, "before-land", false, "true").unwrap_err(),
        "verify-evidence-unwritable"
    );
}
