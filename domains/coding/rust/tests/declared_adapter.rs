//! The adapter a project declares, through the pack's binary. Until it is built: it is registered under its name and
//! refuses to run.
#![cfg(unix)]

use fgos_process::test_support::Scratch;
use std::fs;
use std::process::{Command, Output};

#[test]
fn a_declared_adapter_is_a_name_of_only_and_refuses_to_run_until_it_is_built() {
    // No other test has a project that declares an adapter.
    let base = Scratch::new("fgos-coding-declared-");
    let root = base.join("project");
    fs::create_dir_all(root.join(".fgos")).unwrap();
    fs::write(
        root.join(".fgos/config.yaml"),
        "startContext:\n  languages: []\nverify:\n  tests:\n    adapters:\n      shell:\n        list: [sh, -c, 'exit 0']\n        run: [sh, -c, 'exit 0']\n",
    )
    .unwrap();
    let git = |args: &[&str]| {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    let coding = |args: &[&str]| -> Output {
        Command::new(env!("CARGO_BIN_EXE_fgos-coding"))
            .args(args)
            .env_remove("FGOS_CONFINED")
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .env_remove("FGOS_RELEASE_BASE")
            .env_remove("FGOS_TEST_ONLY_NAMES")
            .env("FGOS_FULL_SUITE_QUEUE", "off")
            .env("FGOS_STATE_HOME", base.join("state"))
            .current_dir(&root)
            .output()
            .unwrap()
    };
    let said = |output: &Output| String::from_utf8_lossy(&output.stderr).into_owned();
    for only in [&["--only", "shell"][..], &[]] {
        let refused = coding(&[&["test", "run"], only].concat());
        assert_eq!(refused.status.code(), Some(2), "{}", said(&refused));
        assert!(
            said(&refused).contains("\"shell\" is not built yet"),
            "{}",
            said(&refused)
        );
    }
    let unknown = coding(&["test", "run", "--only", "nope"]);
    assert_eq!(unknown.status.code(), Some(4), "{}", said(&unknown));
    assert!(said(&unknown).contains("(shell)"), "{}", said(&unknown));
}
