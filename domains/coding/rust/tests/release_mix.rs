//! Two releases live side by side until every machine has taken the new one: the active release reads what the new
//! runner prints and the new pack reports, and the new code judges a tree that still has the old runner.
#![cfg(unix)]

use crate::support::old_release_reader::{failing_tests, has_unnamed_failure, read_report, Report};
use fgos_coding::branch_point::BuildEnv;
use fgos_coding::checks::Ladder;
use fgos_coding::settings::VerifyCheck;
use fgos_coding::test::run::ChildSpec;
use fgos_coding::verify::{verify, Verified, VerifyInput, VerifyPorts};
use fgos_process::test_support::Scratch;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PACK: &str = env!("CARGO_BIN_EXE_fgos-coding");

/// The runner of an older tree: TAP on its output and the failing files in a list, with no JUnit file.
const OLD_REPORTER: &str = "tap";

/// Runs `command` as the pack and its checks run in a project of their own: nothing of the caller's verify or
/// queue reaches them.
fn run_apart(command: &mut Command, state: &Path) -> Output {
    for name in [
        "FGOS_CONFINED",
        "FGOS_HEAD_REQUEST_SOCKET",
        "FGOS_RELEASE_BASE",
        "FGOS_TEST_ONLY_NAMES",
        "FGOS_TEST_ONLY_IDS",
        "FGOS_VERIFY_SCOPE",
        "FGOS_VERIFY_MOMENT",
        "NODE_TEST_CONTEXT",
    ] {
        command.env_remove(name);
    }
    command
        .env("FGOS_FULL_SUITE_QUEUE", "off")
        .env("FGOS_STATE_HOME", state)
        .output()
        .unwrap()
}

fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}");
}

/// A Node project whose tests `a` and `b` share one file: `a` is red on `main`, and on branch `work` the module
/// the file imports answers `b_holds`. `reporter` is what its runner hands `node --test`.
fn project(reporter: &str, b_holds: bool) -> (Scratch, PathBuf) {
    let scratch = Scratch::new("fgos-coding-release-mix-");
    let root = scratch.join("repo");
    fs::create_dir_all(root.join(".fgos")).unwrap();
    fs::create_dir_all(root.join("test")).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    let write = |path: &str, text: &str| fs::write(root.join(path), text).unwrap();
    write(".gitignore", ".fgos/runtime/\n");
    write(
        ".fgos/config.yaml",
        "startContext:\n  languages: [node]\nverify:\n  tests:\n    node:\n      run: [sh, runner.sh]\n",
    );
    // The tree's runner names its JUnit file to its reporter only where it writes one.
    let junit = match reporter {
        OLD_REPORTER => "",
        _ => "$FGOS_TEST_JUNIT_TO",
    };
    write(
        "runner.sh",
        &format!(
            "FGOS_RUNNER_JUNIT=\"{junit}\" node --test --test-reporter={reporter} \"$@\"; status=$?\n\
             if [ {reporter} = {OLD_REPORTER} ] && [ $status -ne 0 ]; then\n\
             echo \"$PWD/test/a.test.mjs\" >> \"$FGOS_TEST_FAILED_FILES_TO\"; fi\n\
             if [ -n \"$FAILED_COPY\" ]; then cp \"$FGOS_TEST_FAILED_FILES_TO\" \"$FAILED_COPY\"; fi\n\
             echo '{{\"testsRun\":2}}' >> \"$FGOS_VERIFY_REPORT\"; exit $status\n"
        ),
    );
    write("lib.mjs", "export const holds = true;\n");
    write(
        "test/a.test.mjs",
        "import test from 'node:test';\nimport assert from 'node:assert';\nimport { holds } from '../lib.mjs';\n\
         test('a', () => assert.fail('red on the trunk'));\ntest('b', () => assert.ok(holds));\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "trunk"]);
    git(&root, &["checkout", "-q", "-b", "work"]);
    write(
        "lib.mjs",
        &format!("// changed on the branch\nexport const holds = {b_holds};\n"),
    );
    git(&root, &["commit", "-q", "-am", "work"]);
    (scratch, root)
}

/// The reporter of this tree's runner, which writes the JUnit file and the list of failing files.
fn new_reporter() -> String {
    format!(
        "file://{}/../../../scripts/run-tests.mjs",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// `verify` of the branch with one check, the built pack's own test run.
fn verified(scratch: &Scratch, root: &Path) -> Verified {
    let ladder = Ladder {
        groups: vec![vec![VerifyCheck {
            name: "tests".into(),
            run: [PACK, "test", "run", "--base", "{base}"]
                .map(str::to_owned)
                .to_vec(),
        }]],
        ..Ladder::default()
    };
    let state = scratch.join("state");
    let spawn = |spec: &ChildSpec| {
        let mut command = Command::new(&spec.program);
        command.args(&spec.args).current_dir(&spec.cwd);
        command.envs(spec.env.iter().cloned());
        run_apart(&mut command, &state).status.code().unwrap_or(1)
    };
    let checkout = |path: &Path, tip: &str| {
        git(
            root,
            &["worktree", "add", "--detach", path.to_str().unwrap(), tip],
        );
        Ok(())
    };
    let remove_checkout = |path: &Path, _tip: &str| {
        git(
            root,
            &["worktree", "remove", "--force", path.to_str().unwrap()],
        );
        Ok(())
    };
    let now = || "2026-12-17T00:00:00.000Z".to_owned();
    verify(
        &VerifyInput {
            root,
            main: root,
            base: "main",
            moment: "before-land",
            dirty: false,
            ladder: &ladder,
            tests_digest: "tests-digest",
            build_env: &BuildEnv::default(),
            report: None,
        },
        &VerifyPorts {
            spawn: &spawn,
            now: &now,
            nested: false,
            checks_to_stderr: false,
            checkout: &checkout,
            remove_checkout: &remove_checkout,
        },
    )
    .unwrap()
}

#[test]
fn release_mix_a_tree_with_the_old_runner_never_reads_a_new_red_as_the_trunks() {
    let (scratch, root) = project(OLD_REPORTER, false);
    let verified = verified(&scratch, &root);
    assert_eq!(verified.evidence["passed"], false, "{}", verified.evidence);
    assert_eq!(verified.evidence["checks"][0]["origin"], "incomplete");
}

#[test]
fn release_mix_a_tree_with_the_new_runner_tells_the_new_red_from_the_trunks() {
    for (b_holds, origin) in [(false, "introduced"), (true, "inherited")] {
        let (scratch, root) = project(&new_reporter(), b_holds);
        let verified = verified(&scratch, &root);
        assert_eq!(
            verified.evidence["checks"][0]["origin"], origin,
            "{}",
            verified.evidence
        );
    }
}

#[test]
fn release_mix_the_active_release_reads_the_new_runner_and_the_new_report() {
    let (scratch, root) = project(&new_reporter(), false);
    let report = scratch.join("report");
    let failed = scratch.join("failed");
    let mut command = Command::new(PACK);
    command
        .args(["test", "run", "--base", "main"])
        .current_dir(&root)
        .env("FGOS_VERIFY_REPORT", &report)
        .env("FAILED_COPY", &failed);
    let output = run_apart(&mut command, &scratch.join("state"));
    assert!(!output.status.success());
    let said = String::from_utf8_lossy(&output.stdout);
    assert_eq!(failing_tests(said.as_bytes()), ["a", "b"], "{said}");
    assert!(!has_unnamed_failure(said.as_bytes()), "{said}");
    assert_eq!(read_report(&report), Report::Ran(2));
    let listed = fs::read_to_string(failed).unwrap();
    assert!(listed.contains("test/a.test.mjs"), "{listed}");
}
