//! The `test` and `verify` verbs through the pack's binary: one wiring proof each, over a throwaway project whose
//! `.fgos/config.yaml` declares a stub runner and the checks.
#![cfg(unix)]

use crate::support::keep_list;
use fgos_process::test_support::Scratch;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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

/// A committed project with one Node test file, a stub runner that writes its arguments to `<project>.args`, and
/// the checks given. No `package.json` marks it Node, so the project says its language.
fn project(checks: &str) -> (Scratch, PathBuf) {
    let base = Scratch::new("fgos-coding-verbs-");
    let root = base.join("project");
    fs::create_dir_all(root.join(".fgos")).unwrap();
    fs::create_dir_all(root.join("test")).unwrap();
    let args_file = root.with_extension("args");
    fs::write(root.join(".gitignore"), ".fgos/runtime/\n").unwrap();
    fs::write(root.join("test/a.test.mjs"), "\n").unwrap();
    fs::write(
        root.join(".fgos/config.yaml"),
        format!(
            "startContext:\n  languages: [node]\nverify:\n  tests:\n    node:\n      run: [sh, -c, 'echo \"$@\" > {}', runner]\n  checks: {checks}\n",
            args_file.display()
        ),
    )
    .unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    (base, root)
}

/// A commit beyond `main`, so a red check is the branch's to answer for.
fn on_a_branch(root: &Path) {
    git(root, &["checkout", "-q", "-b", "work"]);
    fs::write(root.join("b.txt"), "b\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "work"]);
}

fn coding(root: &Path, args: &[&str]) -> Output {
    coding_command(root).args(args).output().unwrap()
}

/// `fgos-coding` in `root`, cut off from what the run that runs this test set for itself: a release run exports its
/// base commit, which a fixture repository does not have.
fn coding_command(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgos-coding"));
    command
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .env_remove("FGOS_RELEASE_BASE")
        .env_remove("FGOS_CODING_VERIFY_DEPTH")
        .env_remove("FGOS_TEST_ONLY_NAMES")
        .env("FGOS_FULL_SUITE_QUEUE", "off")
        .env("FGOS_STATE_HOME", root.with_extension("state"))
        .current_dir(root);
    command
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn test_plan_json_answers_the_node_shape_in_an_envelope() {
    let (_scratch, root) = project("[]");
    let output = coding(&root, &["test", "plan", "--json"]);
    assert!(output.status.success(), "{}", said(&output));
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["contract"], "fgos.v1", "{envelope}");
    assert_eq!(envelope["data"]["full"], true);
    assert_eq!(
        envelope["data"]["why"],
        "no change against main: the trunk tip itself, so the whole suite"
    );
    assert_eq!(
        envelope["data"]["allTests"],
        serde_json::json!(["test/a.test.mjs"])
    );
}

#[test]
fn test_run_passes_runner_args_after_double_dash_unchanged() {
    let (_scratch, root) = project("[]");
    let output = coding(&root, &["test", "run", "--", "--x", "--base", "y z"]);
    assert!(output.status.success(), "{}", said(&output));
    // A whole run gives the runner no files: only the arguments after `--`.
    assert_eq!(
        fs::read_to_string(root.with_extension("args")).unwrap(),
        "--x --base y z\n"
    );
}

#[test]
fn a_run_takes_the_compile_cache_flag_and_every_scope_is_served() {
    // The flag table and the verb meet only in the binary.
    let (_scratch, root) = project("[]");
    let asked = coding(&root, &["test", "run", "--compile-cache"]);
    assert!(asked.status.success(), "{}", said(&asked));
    for scope in ["own", "affected", "all"] {
        let served = coding(&root, &["test", "run", "--scope", scope]);
        assert!(served.status.success(), "{}", said(&served));
    }
}

/// The names a checks-only run hands down narrow the run, and the runner's own environment no longer carries them.
#[test]
fn test_run_narrows_to_the_names_in_the_environment_and_hands_none_to_its_children() {
    let (_scratch, root) = project("[]");
    fs::write(root.join("test/a.test.mjs"), "test('breaks', () => {});\n").unwrap();
    fs::write(root.join("test/b.test.mjs"), "test('other', () => {});\n").unwrap();
    let seen = root.with_extension("seen");
    let config = root.join(".fgos/config.yaml");
    let text = fs::read_to_string(&config).unwrap().replace(
        "echo \"$@\" >",
        &format!(
            "echo \"${{FGOS_TEST_ONLY_NAMES-unset}}\" > {}; echo \"$@\" >",
            seen.display()
        ),
    );
    fs::write(&config, text).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "tests"]);
    let output = Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
        .args(["test", "run"])
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .env("FGOS_FULL_SUITE_QUEUE", "off")
        .env("FGOS_STATE_HOME", root.with_extension("state"))
        .env("FGOS_TEST_ONLY_NAMES", r#"["breaks"]"#)
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", said(&output));
    assert_eq!(
        fs::read_to_string(root.with_extension("args")).unwrap(),
        "--test-name-pattern=^breaks$ test/a.test.mjs\n"
    );
    assert_eq!(fs::read_to_string(seen).unwrap(), "unset\n");
}

#[test]
fn an_unknown_flag_is_a_usage_refusal_and_runner_args_pass_after_double_dash() {
    let (_scratch, root) = project("[]");
    let refused = coding(&root, &["test", "run", "--nope"]);
    assert_eq!(refused.status.code(), Some(4), "{}", said(&refused));
    assert!(
        said(&refused).contains("unknown flag \"--nope\""),
        "{}",
        said(&refused)
    );
    let passed = coding(&root, &["test", "run", "--only", "node", "--", "--nope"]);
    assert!(passed.status.success(), "{}", said(&passed));
    assert_eq!(
        fs::read_to_string(root.with_extension("args")).unwrap(),
        "--nope\n"
    );
}

/// The comparison of a branch's failing tests runs them in a tree that does not differ from the base: the branch's
/// changed paths choose what it tests there, not the whole workspace, and a crate only the branch has reaches no cargo.
#[test]
fn test_run_without_a_diff_selects_by_the_named_paths_of_the_compared_change() {
    use std::os::unix::fs::PermissionsExt;
    let base = Scratch::new("fgos-coding-verbs-");
    let root = base.join("project");
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(".gitignore", ".fgos/runtime/\ntarget/\nCargo.lock\n");
    write(".fgos/config.yaml", "startContext:\n  languages: [rust]\n");
    write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for name in ["one", "two"] {
        write(
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n"),
        );
        write(&format!("crates/{name}/src/lib.rs"), "\n");
    }
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    // A `cargo` that reads the graph for real and records what a test run was given.
    let seen = base.join("cargo-args");
    let bin = base.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let stub = format!(
        "#!/bin/sh\ncase \"$1\" in metadata|-V) exec '{}' \"$@\";; esac\necho \"$@\" > '{}'\n",
        env!("CARGO"),
        seen.display()
    );
    fs::write(bin.join("cargo"), stub).unwrap();
    fs::set_permissions(bin.join("cargo"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let list = base.join("changed-files");
    let new_crate = "crates/one/src/lib.rs\ncrates/fresh/Cargo.toml\ncrates/fresh/src/lib.rs\n";
    fs::write(&list, new_crate).unwrap();
    let run = |names: Option<&str>| {
        let mut child = coding_command(&root);
        child
            .args(["test", "run"])
            .env("FGOS_VERIFY_CHANGED_FILES", &list)
            .env("PATH", &path);
        if let Some(names) = names {
            child.env("FGOS_TEST_ONLY_NAMES", names);
        }
        let output = child.output().unwrap();
        assert!(output.status.success(), "{}", said(&output));
        fs::read_to_string(&seen).unwrap()
    };
    // `two` passed here with a whole list that nothing below reaches. A crate with no such list would run too.
    keep_list(&root, "rust", "two", &["crates/two/"], false);
    assert_eq!(
        run(Some(r#"["breaks"]"#)),
        "test --no-fail-fast -p one -- --exact breaks\n"
    );
    // A new directory under the crates that holds no crate: the branch ran the whole workspace for it, so this does.
    let crateless = "crates/one/src/lib.rs\ncrates/new-js/src/a.mjs\n";
    fs::write(&list, crateless).unwrap();
    assert_eq!(
        run(Some(r#"["breaks"]"#)),
        "test --no-fail-fast --workspace -- --exact breaks\n"
    );
    // No names to narrow to: the trunk tip itself, so the whole suite.
    assert_eq!(run(None), "test --no-fail-fast --workspace\n");
}

#[test]
fn verify_exits_one_on_a_failing_check_and_zero_on_a_passing_one() {
    let (_passing_scratch, passing) = project("[{name: ok, run: [echo, noise-from-a-check]}]");
    let output = coding(&passing, &["verify", "--base", "main", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    // With --json the whole stdout is one envelope: what a check prints goes to stderr.
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("noise-from-a-check"),
        "{}",
        said(&output)
    );
    assert_eq!(envelope["data"]["passed"], true);
    assert_eq!(envelope["data"]["checks"][0]["name"], "ok");
    // The answer names the evidence file under the checkout; the file itself does not name itself.
    let path = envelope["data"]["evidencePath"].as_str().unwrap();
    let evidence: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert!(Path::new(path).starts_with(
        fs::canonicalize(&passing)
            .unwrap()
            .join(".fgos/runtime/coding/verify")
            .join(evidence["tree"].as_str().unwrap())
    ));
    assert_eq!(evidence.get("evidencePath"), None);
    let (_failing_scratch, failing) = project("[{name: no, run: ['false']}]");
    on_a_branch(&failing);
    let output = coding(&failing, &["verify"]);
    assert_eq!(output.status.code(), Some(1), "{}", said(&output));
    let (_none_scratch, none) = project("[]");
    let output = coding(&none, &["verify"]);
    assert_eq!(output.status.code(), Some(2), "{}", said(&output));
    assert!(
        said(&output).contains("verify-checks-undeclared"),
        "{}",
        said(&output)
    );
}

#[test]
fn verify_runs_the_written_land_moment_and_names_what_did_not_start() {
    let checks = "[{name: a, run: ['false']}, {name: b, run: ['true']}, {name: c, run: ['true']}]";
    let (_scratch, root) = project(&format!("{checks}\n  moments:\n    land: [[a, b], [c]]"));
    on_a_branch(&root);
    let output = coding(&root, &["verify", "--json"]);
    assert_eq!(output.status.code(), Some(1), "{}", said(&output));
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["data"]["checks"][1]["name"], "b");
    assert_eq!(envelope["data"]["notStarted"], serde_json::json!(["c"]));
    assert_eq!(envelope["data"]["moment"], "before-land");
    assert_eq!(
        envelope["data"]["warnings"],
        serde_json::json!([
            "\"land\" is the old name of the moment before-land; write before-land"
        ])
    );

    let (_unknown_scratch, unknown) = project(&format!("{checks}\n  moments:\n    land: [[zz]]"));
    let output = coding(&unknown, &["verify"]);
    assert_eq!(output.status.code(), Some(2), "{}", said(&output));
    assert!(
        said(&output).contains("settings-invalid: verify.moments.land: no check is named \"zz\""),
        "{}",
        said(&output)
    );
}

#[test]
fn verify_runs_the_moment_the_caller_names_and_refuses_one_nobody_writes() {
    let checks = "[{name: a, run: ['true']}, {name: b, run: ['true']}]";
    let (_scratch, root) = project(&format!(
        "{checks}\n  moments:\n    land: [[a]]\n    quick: [[b]]"
    ));
    let output = coding(&root, &["verify", "--moment", "quick", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["data"]["moment"], "quick");
    assert_eq!(envelope["data"]["checks"].as_array().unwrap().len(), 1);
    assert_eq!(envelope["data"]["checks"][0]["name"], "b");

    let output = coding(&root, &["verify", "--moment", "release"]);
    assert_eq!(output.status.code(), Some(2), "{}", said(&output));
    assert!(
        said(&output).contains(
            "verify-moment-unknown: no moment is named \"release\"; verify.moments has: after-unit, after-phase, before-land, before-release, quick"
        ),
        "{}",
        said(&output)
    );
}

#[test]
fn moments_by_name_every_d15_moment_runs_through_one_verb_and_tells_its_checks() {
    // Each check appends what it was told to a file outside the tree.
    let checks = "[{name: tell, run: [sh, -c, 'echo \"$FGOS_VERIFY_MOMENT $FGOS_VERIFY_SCOPE\" >> \"$0.told\"', '{root}']}]";
    let (_scratch, root) = project(checks);
    let config = root.join(".fgos/config.yaml");
    let told = root.with_extension("seen");
    let written = fs::read_to_string(&config).unwrap().replace(
        "'{root}']}]",
        &format!(
            "'{}']}}]\n  moments:\n    after-unit: [[tell]]\n    after-phase: [[tell]]\n    land: [[tell]]\n    before-release: [[tell]]",
            told.display()
        ),
    );
    fs::write(&config, written).unwrap();
    git(&root, &["commit", "-q", "-am", "moments"]);
    on_a_branch(&root);

    for (asked, moment) in [
        (Some("after-unit"), "after-unit"),
        (Some("after-phase"), "after-phase"),
        (None, "before-land"),
        (Some("land"), "before-land"),
        (Some("before-release"), "before-release"),
    ] {
        let mut args = vec!["verify", "--json"];
        args.extend(asked.iter().flat_map(|name| ["--moment", name]));
        let output = coding(&root, &args);
        assert_eq!(output.status.code(), Some(0), "{}", said(&output));
        let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(envelope["data"]["moment"], moment, "{asked:?}");
    }
    assert_eq!(
        fs::read_to_string(told.with_extension("seen.told")).unwrap(),
        "after-unit unit\nafter-phase branch\nbefore-land branch\nbefore-land branch\nbefore-release branch\n"
    );
}

#[test]
fn verify_dirty_is_a_flag_of_the_binary_after_a_unit_and_refused_before_a_land() {
    let (_scratch, root) =
        project("[{name: t, run: [sh, -c, 'test -f new.txt']}]\n  moments:\n    after-unit: [[t]]");
    on_a_branch(&root);
    fs::write(root.join("new.txt"), "not committed\n").unwrap();

    let output = coding(
        &root,
        &["verify", "--moment", "after-unit", "--dirty", "--json"],
    );
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["data"]["dirty"], serde_json::json!(["new.txt"]));

    let refused = coding(&root, &["verify", "--dirty"]);
    assert!(
        said(&refused).contains("verify-dirty-moment"),
        "{}",
        said(&refused)
    );
}

/// `worktree create` leaves a linked worktree with no `.fgos`: it is still the project, so `verify` runs its checks
/// there on the main checkout's policy, while a directory of no project is refused.
#[test]
fn verify_runs_in_a_linked_worktree_that_has_no_fgos_directory() {
    let (scratch, root) = project("[{name: here, run: [sh, -c, 'test -f b.txt']}]");
    // The store is the main checkout's alone: no commit carries it into a worktree.
    git(&root, &["rm", "-q", "-r", "--cached", ".fgos"]);
    fs::write(root.join(".gitignore"), ".fgos/\n").unwrap();
    git(&root, &["commit", "-q", "-am", "untrack the store"]);
    let linked = scratch.join("linked");
    let path = linked.to_str().unwrap();
    git(&root, &["worktree", "add", "-q", "-b", "work", path]);
    fs::write(linked.join("b.txt"), "b\n").unwrap();
    git(&linked, &["add", "-A"]);
    git(&linked, &["commit", "-q", "-m", "work"]);
    assert!(!linked.join(".fgos").exists());

    let output = coding(&linked, &["verify", "--json"]);
    assert!(output.status.success(), "{}", said(&output));
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["data"]["passed"], true, "{envelope}");

    let outside = scratch.join("outside");
    fs::create_dir_all(&outside).unwrap();
    let refused = coding(&outside, &["verify"]);
    assert!(!refused.status.success());
    assert!(
        said(&refused).contains("no project here"),
        "{}",
        said(&refused)
    );
}
