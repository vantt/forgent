//! The pack lane, host to pack: `fgos coding ...` over the fixture release of `pack_release.rs`, which ships a stub
//! pack. These are the wiring proofs of the new boundary; the doors' own refusals are owned by `invocation_doors.rs`
//! and `routing.rs`, the manifest reader by `packages/host-runtime/rust/tests/packs.rs`, the pack rows by
//! `packages/session-host/rust/tests/permissions_packs.rs`, and the pack's own verbs by `domains/coding/rust/tests/`.
//! The fixture pack declares a permission row; no process proof reads it back yet, because `fgos can-i` outside a
//! head is refused by admission (backlog row p-24hbfnvlnd).
#![cfg(unix)]

use crate::pack_release::{stderr, Scene};
use std::path::Path;

#[test]
fn the_coding_prefix_execs_the_pack_named_by_the_manifest_with_the_rest_of_argv_the_root_and_the_pinned_state_root(
) {
    let scene = Scene::new(true);
    let output = scene.host(&[
        "coding",
        "authority",
        "locate",
        "atomic write",
        "--limit",
        "2",
    ]);
    assert_eq!(output.status.code(), Some(7), "{}", stderr(&output));
    assert_eq!(
        scene.stub("argv").unwrap(),
        [
            "authority",
            "locate",
            "atomic write",
            "--limit",
            "2",
            "--dir",
            scene.project().to_str().unwrap(),
        ]
    );
    let env = scene.stub("env").unwrap();
    assert_eq!(
        Path::new(&env[0]).canonicalize().unwrap(),
        Path::new(env!("CARGO_BIN_EXE_fgos"))
            .canonicalize()
            .unwrap(),
        "the pack calls back into the host that ran it"
    );
    assert_eq!(env[1], scene.root.join("state").to_str().unwrap());

    // A `--dir` the caller names is passed as given, never doubled.
    let dir = scene.project();
    let output = scene.host(&[
        "coding",
        "authority",
        "check",
        "--all",
        "--dir",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(7), "{}", stderr(&output));
    assert_eq!(
        scene.stub("argv").unwrap(),
        [
            "authority",
            "check",
            "--all",
            "--dir",
            dir.to_str().unwrap()
        ]
    );
}

#[test]
fn a_pack_not_shipped_or_a_verb_sub_or_flag_the_pack_does_not_declare_is_refused_by_name_before_anything_runs(
) {
    let unshipped = Scene::new(false);
    let output = unshipped.host(&["coding", "authority", "locate", "x"]);
    assert_eq!(
        output.status.code(),
        Some(fgos_host_runtime::exit_codes::precondition())
    );
    assert!(
        stderr(&output).contains("pack-not-shipped"),
        "{}",
        stderr(&output)
    );

    let scene = Scene::new(true);
    for (args, said) in [
        (
            vec!["coding"],
            "coding requires a subcommand. Available: authority, plan, verify",
        ),
        (
            vec!["coding", "nope"],
            "unknown coding subcommand \"nope\". Available: authority, plan, verify",
        ),
        (
            vec!["coding", "authority", "nope"],
            "unknown coding authority subcommand \"nope\". Available: check, locate",
        ),
        (
            vec!["coding", "authority", "check", "--limit", "2"],
            "unknown flag \"--limit\" for \"fgos coding authority check\"",
        ),
        // The root door refuses an empty `--dir` for a pack verb as for any verb that is not lenient.
        (
            vec!["coding", "authority", "check", "--all", "--dir", ""],
            "dir",
        ),
    ] {
        let output = scene.host(&args);
        assert_eq!(
            output.status.code(),
            Some(fgos_host_runtime::exit_codes::validation()),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(said),
            "{args:?}: {}",
            stderr(&output)
        );
    }
    assert_eq!(unshipped.stub("argv"), None);
    assert_eq!(scene.stub("argv"), None, "no refused call reached the pack");
}

#[test]
fn the_resolved_root_is_passed_before_double_dash_so_runner_args_reach_the_pack_unchanged() {
    let scene = Scene::new(true);
    let output = scene.host(&[
        "coding",
        "verify",
        "--base",
        "main",
        "--",
        "--test-concurrency",
        "2",
        "--dir",
        "elsewhere",
    ]);
    assert_eq!(output.status.code(), Some(7), "{}", stderr(&output));
    assert_eq!(
        scene.stub("argv").unwrap(),
        [
            "verify",
            "--base",
            "main",
            "--dir",
            scene.project().to_str().unwrap(),
            "--",
            "--test-concurrency",
            "2",
            "--dir",
            "elsewhere",
        ]
    );
}

#[test]
fn a_pack_verb_without_sub_verbs_checks_its_own_parameters() {
    let scene = Scene::new(true);
    let output = scene.host(&["coding", "verify", "--nope", "x"]);
    assert_eq!(
        output.status.code(),
        Some(fgos_host_runtime::exit_codes::validation()),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("unknown flag \"--nope\""),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        scene.stub("argv"),
        None,
        "the refused call never reached the pack"
    );
}
