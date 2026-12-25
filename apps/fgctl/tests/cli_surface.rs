//! The `fgctl` command surface as a user or an agent meets it: a child
//! process with its own HOME and state directories, so nothing of the real
//! machine is read or written.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A scratch directory removed on drop, without a new dev-dependency.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgctl-surface-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        Scratch(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fgctl(home: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgctl"));
    command
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .env("FGOS_STATE_ROOT", home.join("state").join("fgos"));
    for name in ["FGOS_STATE_HOME", "FGCTL_FROM", "FGCTL_VERSION"] {
        command.env_remove(name);
    }
    command.output().expect("spawn fgctl")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn version_flag_prints_one_identifying_line_and_exits_zero() {
    let dir = Scratch::new("version");
    let out = fgctl(dir.path(), &["--version"]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    assert!(stdout.starts_with("fgctl "), "{stdout}");
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    assert_eq!(text(&fgctl(dir.path(), &["version"]).stdout), stdout);
}

#[test]
fn version_json_is_a_bare_object_with_name_and_version() {
    let dir = Scratch::new("version-json");
    let out = fgctl(dir.path(), &["version", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json on stdout");
    assert_eq!(value["name"], "fgctl");
    assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
    assert!(value.get("commit").is_some() && value.get("commitTime").is_some());
}

#[test]
fn every_verb_answers_help_on_stdout_with_exit_zero() {
    let dir = Scratch::new("help");
    for verb in [
        "stage", "status", "init", "upgrade", "repair", "verify", "version",
    ] {
        let out = fgctl(dir.path(), &[verb, "--help"]);
        assert_eq!(out.status.code(), Some(0), "{verb}: {}", text(&out.stderr));
        let stdout = text(&out.stdout);
        for field in ["Changes on disk", "Examples", "Exit codes", "Next"] {
            assert!(
                stdout.contains(field),
                "{verb} help lacks `{field}`:\n{stdout}"
            );
        }
        assert!(
            text(&out.stderr).is_empty(),
            "{verb}: {}",
            text(&out.stderr)
        );
    }
    for args in [&["--help"][..], &["help"], &["-h"], &["help", "upgrade"]] {
        let out = fgctl(dir.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        assert!(!out.stdout.is_empty(), "{args:?}");
    }
}

/// The status numbers of the one exit-code table every Rust door reads, taken
/// from the file itself so the help text is checked against the table and not
/// against a copy.
fn exit_code_table() -> (i64, i64) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/host-runtime/contracts/exit-codes.v1.json"
    );
    let table: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("exit-code table"))
            .expect("exit-code table json");
    let code = |name: &str| table["categories"][name].as_i64().expect(name);
    (code("precondition"), code("validation"))
}

#[test]
fn help_names_the_exit_codes_the_table_gives_to_not_ready_and_an_unreadable_pin() {
    let dir = Scratch::new("exit-codes");
    let (precondition, validation) = exit_code_table();
    let not_ready = format!("{precondition} activated but not ready");
    let unreadable_pin = format!("{validation} usage error, or unreadable pin");

    let overview = text(&fgctl(dir.path(), &["--help"]).stdout);
    assert!(
        overview.contains(&format!("{precondition} activated but not ready")),
        "{overview}"
    );
    assert!(
        overview.contains(&format!("{validation} usage error or unreadable pin")),
        "{overview}"
    );

    let init = text(&fgctl(dir.path(), &["init", "--help"]).stdout);
    assert!(init.contains(&not_ready), "{init}");
    assert!(init.contains(&unreadable_pin), "{init}");

    let upgrade = text(&fgctl(dir.path(), &["upgrade", "--help"]).stdout);
    assert!(upgrade.contains(&not_ready), "{upgrade}");
}

#[test]
fn upgrade_inside_a_release_run_with_no_source_is_refused_before_any_download() {
    let dir = Scratch::new("release-run-upgrade");
    let conflict = {
        let table: serde_json::Value = serde_json::from_str(include_str!(
            "../../../packages/host-runtime/contracts/exit-codes.v1.json"
        ))
        .unwrap();
        table["categories"]["conflict"].as_i64().unwrap() as i32
    };
    let run = |extra: &[(&str, &str)]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fgctl"));
        command
            .args(["upgrade"])
            .current_dir(dir.path())
            .env("HOME", dir.path())
            .env("XDG_STATE_HOME", dir.path().join("state"))
            .env("FGOS_STATE_ROOT", dir.path().join("state").join("fgos"))
            .env("FGOS_RELEASE_RUN", "1")
            .env_remove("FGCTL_FROM")
            .env_remove("FGCTL_VERSION")
            .env("FGCTL_ASSET_BASE_URL", "http://127.0.0.1:9");
        for (name, value) in extra {
            command.env(name, value);
        }
        command.output().expect("spawn fgctl")
    };

    let refused = run(&[("FGCTL_VERSION", "v1.2.3")]);
    assert_eq!(
        refused.status.code(),
        Some(conflict),
        "{}",
        text(&refused.stderr)
    );
    let stderr = text(&refused.stderr);
    assert!(stderr.contains("release-run-needs-source"), "{stderr}");
    assert!(stderr.contains("release.stage"), "{stderr}");
    assert!(!stderr.contains("downloading"), "{stderr}");
    assert!(refused.stdout.is_empty(), "{}", text(&refused.stdout));

    // A named source passes the refusal; here it then stops at the missing workspace.
    let named = run(&[("FGCTL_FROM", "/nonexistent-release-tree")]);
    assert!(
        !text(&named.stderr).contains("release-run-needs-source"),
        "{}",
        text(&named.stderr)
    );
}

#[test]
fn unknown_verb_exits_four_and_suggests_the_closest_verb() {
    let dir = Scratch::new("unknown-verb");
    let out = fgctl(dir.path(), &["upgrde"]);
    assert_eq!(out.status.code(), Some(4));
    let stderr = text(&out.stderr);
    assert!(stderr.contains("did you mean `fgctl upgrade`"), "{stderr}");
    assert!(out.stdout.is_empty());

    let far = fgctl(dir.path(), &["bogus"]);
    assert_eq!(far.status.code(), Some(4));
    assert!(
        text(&far.stderr).contains("fgctl --help"),
        "{}",
        text(&far.stderr)
    );
}

#[test]
fn unknown_flag_and_missing_value_exit_four_and_name_the_verb_help() {
    let dir = Scratch::new("unknown-flag");
    let out = fgctl(dir.path(), &["init", "--overide-pin", "x"]);
    assert_eq!(out.status.code(), Some(4));
    let stderr = text(&out.stderr);
    assert!(stderr.contains("did you mean `--override-pin`"), "{stderr}");
    assert!(stderr.contains("fgctl init --help"), "{stderr}");

    let missing = fgctl(dir.path(), &["stage", "--from"]);
    assert_eq!(missing.status.code(), Some(4));
    assert!(
        text(&missing.stderr).contains("--from needs a value"),
        "{}",
        text(&missing.stderr)
    );

    let repeated = fgctl(dir.path(), &["upgrade", "--from", "a", "--from", "b"]);
    assert_eq!(repeated.status.code(), Some(4));
    assert!(
        text(&repeated.stderr).contains("more than once"),
        "{}",
        text(&repeated.stderr)
    );

    let required = fgctl(dir.path(), &["stage"]);
    assert_eq!(required.status.code(), Some(4));
    assert!(
        text(&required.stderr).contains("--from"),
        "{}",
        text(&required.stderr)
    );
}

#[test]
fn no_arguments_print_task_ordered_get_started_and_exit_zero() {
    let dir = Scratch::new("no-args");
    let out = fgctl(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Get started"), "{stdout}");
    let init = stdout.find("fgctl init").expect("init step");
    let run = stdout.find("fgos run").expect("run step");
    assert!(init < run, "{stdout}");
    assert!(stdout.contains("fgos doctor --json"), "{stdout}");
}

#[test]
fn a_digest_only_pin_with_nothing_staged_names_three_ways_out() {
    let dir = Scratch::new("digest-only-pin");
    // A bare repository skeleton is enough for the workspace root to resolve.
    let git_dir = dir.path().join(".git");
    for sub in ["objects", "refs"] {
        std::fs::create_dir_all(git_dir.join(sub)).unwrap();
    }
    std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::create_dir_all(dir.path().join(".fgos")).unwrap();
    std::fs::write(
        dir.path().join(".fgos").join("distribution.json"),
        r#"{"schemaVersion":1,"projectRuntime":{"policy":"exact-digest","artifactDigest":"sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}}"#,
    )
    .unwrap();

    let out = fgctl(dir.path(), &["init"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stderr));
    let stderr = text(&out.stderr);
    assert!(stderr.contains("0123456789ab"), "{stderr}");
    for way in [
        "fgctl init --from <release>",
        "FGCTL_VERSION=<tag> fgctl init",
        "fgctl init --override-pin <reason> --from <staged release>",
    ] {
        assert!(stderr.contains(way), "missing `{way}`:\n{stderr}");
    }
}

#[test]
fn init_refuses_a_committed_pin_it_cannot_read_instead_of_treating_it_as_unpinned() {
    let dir = Scratch::new("unreadable-pin");
    let git_dir = dir.path().join(".git");
    for sub in ["objects", "refs"] {
        std::fs::create_dir_all(git_dir.join(sub)).unwrap();
    }
    std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::create_dir_all(dir.path().join(".fgos")).unwrap();
    std::fs::write(
        dir.path().join(".fgos").join("distribution.json"),
        "{ not json",
    )
    .unwrap();

    let out = fgctl(dir.path(), &["init"]);
    assert_eq!(out.status.code(), Some(4), "{}", text(&out.stderr));
    let stderr = text(&out.stderr);
    assert!(
        stderr.contains("the committed pin is unreadable: .fgos/distribution.json"),
        "{stderr}"
    );
    assert!(stderr.contains("fgctl upgrade"), "{stderr}");
    assert!(out.stdout.is_empty(), "{}", text(&out.stdout));
}

#[test]
fn status_names_the_drift_between_the_active_release_and_the_pin_before_its_result_line() {
    const ACTIVATION: &str = include_str!(
        "../../../packages/distribution/rust/tests/goldens/activation-binding-minimal.json"
    );
    let dir = Scratch::new("status-drift");
    let git_dir = dir.path().join(".git");
    for sub in ["objects", "refs"] {
        std::fs::create_dir_all(git_dir.join(sub)).unwrap();
    }
    std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    let installation = dir.path().join(".fgos").join("installation");
    std::fs::create_dir_all(&installation).unwrap();
    let mut activation: serde_json::Value = serde_json::from_str(ACTIVATION).unwrap();
    activation["pinOverrideReason"] = "trying the next build".into();
    std::fs::write(installation.join("activation.json"), activation.to_string()).unwrap();
    std::fs::write(
        dir.path().join(".fgos").join("distribution.json"),
        r#"{"schemaVersion":1,"projectRuntime":{"policy":"exact-digest","artifactDigest":"sha256:ffffffffffff1111"}}"#,
    )
    .unwrap();

    let out = fgctl(dir.path(), &["status"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines[lines.len() - 2],
        "active 08e33ffd77cc != pin ffffffffffff (override: trying the next build)",
        "{stdout}"
    );
    assert_eq!(lines[lines.len() - 1], "active 08e33ffd77cc", "{stdout}");
}
