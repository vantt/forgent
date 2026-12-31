//! Owning proof of the argv window: one test per refusal no persona can lift, and the shape of an allowed or asked argv.

use std::path::Path;

use fgos_session_host::forwarder::{plan, read_answer, read_refusal, Planned};
use serde_json::{json, Value};

fn stage_path() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    fgos_process::test_support::temp_dir().join(format!(
        "fgos-forwarder-stage-{}-{}.yaml",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn run(persona: &str, argv: Value, root: &Path) -> Result<Planned, String> {
    plan(persona, &argv, root, &stage_path()).map_err(|why| why.0)
}

fn scratch(name: &str, patch: &str) -> std::path::PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-forwarder-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("patch.yaml"), patch).unwrap();
    dir
}

#[test]
fn an_allowed_argv_runs_on_the_host_with_json_added() {
    let planned = run(
        "supervisor",
        json!(["session", "read", "s1", "--lines", "20"]),
        Path::new("/p"),
    )
    .unwrap();
    assert_eq!(
        planned,
        Planned::Run(
            ["session", "read", "s1", "--lines", "20", "--json"]
                .map(String::from)
                .to_vec()
        )
    );
}

#[test]
fn a_json_flag_the_caller_already_passed_is_not_added_twice() {
    let planned = run("supervisor", json!(["slots", "--json"]), Path::new("/p")).unwrap();
    assert_eq!(
        planned,
        Planned::Run(["slots", "--json"].map(String::from).to_vec())
    );
}

fn mail(persona: &str, to: &str) -> Result<Planned, fgos_session_host::forwarder::Refused> {
    plan(
        persona,
        &json!(["mailbox", "send", "--to", to, "hello"]),
        Path::new("/p"),
        &stage_path(),
    )
}

#[test]
fn a_lead_may_mail_a_supervisor_or_a_secretary_by_prefix() {
    for persona in ["lead", "planner"] {
        for to in ["head:supervisor-x", "head:secretary-y"] {
            assert!(
                matches!(mail(persona, to), Ok(Planned::Run(_))),
                "{persona} {to}"
            );
        }
    }
}

// The argv window owns screening before the host runs; the route parser is the second boundary.
#[test]
fn an_inbox_cannot_name_another_head() {
    for persona in ["lead", "planner", "shaper", "supervisor", "secretary"] {
        for argv in [
            json!(["mailbox", "inbox", "--to", "head:secretary-other"]),
            json!(["mailbox", "inbox", "head:secretary-other"]),
        ] {
            assert!(run(persona, argv, Path::new("/p")).is_err(), "{persona}");
        }
        assert!(matches!(
            run(
                persona,
                json!(["mailbox", "inbox", "--claim"]),
                Path::new("/p")
            ),
            Ok(Planned::Run(_))
        ));
    }
}

#[test]
fn mail_to_any_other_head_is_refused_recipient_not_allowed() {
    for (persona, to) in [("lead", "head:lead-y"), ("planner", "head:planner-z")] {
        let refused = mail(persona, to).unwrap_err();
        assert_eq!(refused.code(), "recipient-not-allowed", "{persona} {to}");
    }
}

#[test]
fn can_i_answers_from_the_same_check_plan_runs() {
    use fgos_session_host::forwarder::can_i;
    use fgos_session_host::permissions::Decision;
    let ask = |persona: &str, argv: Value| can_i(persona, &argv, Path::new("/p")).0;
    let mail = |to: &str| json!(["mailbox", "send", "--to", to, "hello"]);
    assert_eq!(ask("planner", mail("head:lead-y")), Decision::Deny);
    assert_eq!(ask("planner", mail("head:supervisor-x")), Decision::Allow);
    assert_eq!(ask("secretary", mail("head:lead-y")), Decision::Allow);
    let read = |lines: &str| json!(["session", "read", "s1", "--lines", lines]);
    assert_eq!(ask("supervisor", read("99999")), Decision::Deny);
    assert_eq!(ask("supervisor", read("50")), Decision::Allow);
}

#[test]
fn only_the_supervisor_may_declare_a_writer_lost() {
    use fgos_session_host::forwarder::can_i;
    use fgos_session_host::permissions::Decision;
    let argv = json!([
        "store",
        "declare-lost",
        "c1",
        "--from",
        "2",
        "--reason",
        "gone"
    ]);
    for (persona, expected) in [
        ("supervisor", Decision::Allow),
        ("secretary", Decision::Deny),
        ("lead", Decision::Deny),
        ("planner", Decision::Deny),
        ("shaper", Decision::Deny),
        ("coach", Decision::Deny),
        ("head", Decision::Deny),
    ] {
        assert_eq!(
            can_i(persona, &argv, Path::new("/p")).0,
            expected,
            "{persona}"
        );
    }
}

#[test]
fn an_exact_args_value_still_matches_only_exactly() {
    let raise = |kind: &str| {
        plan(
            "head",
            &json!(["supervisor", "raise", "--kind", kind]),
            Path::new("/p"),
            &stage_path(),
        )
    };
    assert!(matches!(raise("coordination-help"), Ok(Planned::Run(_))));
    let refused = raise("coordination-help-extra").unwrap_err();
    assert_eq!(refused.code(), "argv-not-allowed");
}

#[test]
fn an_argv_no_row_matches_is_asked_with_the_callers_own_words() {
    let planned = run("planner", json!(["deploy", "production"]), Path::new("/p")).unwrap();
    assert_eq!(
        planned,
        Planned::Ask(["deploy", "production"].map(String::from).to_vec())
    );
}

#[test]
fn a_read_runs_for_a_persona_without_its_row_and_a_closed_read_is_refused_and_never_asked() {
    for persona in ["shaper", "lead"] {
        let planned = run(persona, json!(["supervisor", "queue"]), Path::new("/p")).unwrap();
        assert_eq!(
            planned,
            Planned::Run(["supervisor", "queue", "--json"].map(String::from).to_vec()),
            "{persona}"
        );
        let why = run(persona, json!(["friction", "show", "x"]), Path::new("/p")).unwrap_err();
        assert!(why.starts_with("read-not-granted:"), "{persona}: {why}");
    }
    // A verb that is not a read is still asked.
    assert!(matches!(
        run(
            "lead",
            json!(["worktree", "remove", "../w"]),
            Path::new("/p")
        ),
        Ok(Planned::Ask(_))
    ));
}

#[test]
fn a_read_no_persona_has_a_row_for_is_never_run_on_the_host() {
    use fgos_session_host::forwarder::can_i;
    use fgos_session_host::permissions::Decision;
    // No other test sends the window such a read: the table's tests stop at the decision, which is `allow`.
    let argv = json!(["plan-lint", "--path", "/home/someone/private"]);
    assert_eq!(can_i("lead", &argv, Path::new("/p")).0, Decision::Allow);
    let why = run("lead", argv, Path::new("/p")).unwrap_err();
    assert!(why.contains("runs in your own session"), "{why}");
}

#[test]
fn a_read_that_opens_a_named_file_runs_on_the_host_only_for_a_persona_that_holds_its_row() {
    use fgos_session_host::forwarder::can_i;
    use fgos_session_host::permissions::Decision;
    // The case above has no row anywhere; here another persona holds the row, so the argv does reach the window.
    for argv in [
        json!(["metrics", "query", "--query", "/some/path"]),
        json!(["workflow", "propose", "--slices", "/some/path"]),
    ] {
        let (decision, why) = can_i("shaper", &argv, Path::new("/p"));
        assert_eq!(decision, Decision::Allow, "{why}");
        assert!(why.contains("runs in your own session"), "{why}");
        let refused = run("shaper", argv, Path::new("/p")).unwrap_err();
        assert!(refused.contains("runs in your own session"), "{refused}");
    }
    for (persona, argv) in [
        ("supervisor", json!(["metrics", "query", "--query", "q"])),
        ("lead", json!(["workflow", "propose", "--slices", "s"])),
    ] {
        let why = can_i(persona, &argv, Path::new("/p")).1;
        assert!(!why.contains("own session"), "{why}");
        assert!(
            matches!(run(persona, argv, Path::new("/p")), Ok(Planned::Run(_))),
            "{persona}"
        );
    }
}

#[test]
fn a_flag_that_changes_the_root_the_cwd_or_the_environment_is_refused() {
    for flag in [
        "-C",
        "--cwd",
        "--root",
        "--project",
        "--env",
        "--dir",
        "--repo-root",
        "--repo-root=/tmp",
        "--dir=/tmp",
        "--cwd=/tmp",
        "--env=A=b",
        "-C/tmp",
    ] {
        let refused =
            run("secretary", json!(["slots", flag, "/tmp"]), Path::new("/p")).unwrap_err();
        assert!(refused.contains("project root"), "{flag}: {refused}");
    }
}

#[test]
fn an_argv_that_is_not_an_fgos_verb_is_refused() {
    for first in [
        "bash", "/bin/sh", "git", "Slots", "rm", "-rf", "fgos", "node",
    ] {
        // `git recover` is a verb; a bare `git push` still names no row and is asked, never run.
        let result = run("secretary", json!([first, "push"]), Path::new("/p"));
        assert!(!matches!(result, Ok(Planned::Run(_))), "{first}");
    }
    assert!(
        run("secretary", json!(["bash", "-c", "ls"]), Path::new("/p"))
            .unwrap_err()
            .contains("not an fgos verb")
    );
    assert!(run("secretary", json!(["/bin/sh"]), Path::new("/p"))
        .unwrap_err()
        .contains("not an fgos verb"));
}

#[test]
fn an_argv_element_that_is_not_a_plain_string_is_refused() {
    for argv in [
        json!(["slots", 1]),
        json!(["slots", null]),
        json!(["slots", ["x"]]),
        json!(["slots", ""]),
        json!([]),
        json!("slots"),
        json!(["slots", "a\u{0}b"]),
    ] {
        assert!(
            run("secretary", argv.clone(), Path::new("/p")).is_err(),
            "{argv}"
        );
    }
}

#[test]
fn activation_of_a_release_is_refused_to_every_persona() {
    for persona in ["lead", "planner", "shaper", "supervisor", "secretary"] {
        for argv in [json!(["activate"]), json!(["release", "activate"])] {
            let refused = run(persona, argv, Path::new("/p")).unwrap_err();
            assert!(refused.contains("denied"), "{persona}: {refused}");
        }
    }
}

#[test]
fn a_config_patch_touching_a_grant_confinement_or_release_key_is_refused() {
    // Real config keys: below a protected path, on it, and above it (a whole-object edit holds the protected key).
    for key in [
        "runner.confinement.required",
        "runner.confinement",
        "runner",
        "runner.capabilities",
        "runner.capabilities.code.confinement.mode",
        "runner.capabilities.code.unitVerify",
        "checks.recordPaths",
        "runner.capabilities.code",
        "runner.executors.claude.invocation",
        "runner.confinementPolicies.mine",
        "gateBypass",
        "gateBypass.enabled",
        "secretary",
        "secretary.run.maxMinutes",
        "verify",
        "verify.regenerate.run",
        "release",
        "release.recipe",
        "release[0]",
    ] {
        let root = scratch("deny", &format!("- set: {key}\n  value: 1\n"));
        let refused = run(
            "supervisor",
            json!(["config", "patch", "patch.yaml"]),
            &root,
        )
        .unwrap_err();
        assert!(refused.contains("widens"), "{key}: {refused}");
    }
    // An unset of a protected key and one protected item among harmless ones are refused as well.
    let root = scratch(
        "mixed",
        "- set: watcher.activeIntervalSec\n  value: 30\n- unset: runner.executors.claude\n",
    );
    assert!(run(
        "supervisor",
        json!(["config", "patch", "patch.yaml"]),
        &root
    )
    .is_err());
}

#[test]
fn a_config_patch_the_window_cannot_read_is_refused_rather_than_passed_on() {
    assert!(run(
        "supervisor",
        json!(["config", "patch", "missing.yaml"]),
        Path::new("/nonexistent")
    )
    .is_err());
    assert!(run(
        "supervisor",
        json!(["config", "patch", "../patch.yaml"]),
        Path::new("/p")
    )
    .is_err());
    assert!(run(
        "supervisor",
        json!(["config", "patch", "/etc/passwd"]),
        Path::new("/p")
    )
    .is_err());
}

#[test]
fn a_harmless_config_patch_runs_project_only_and_the_scope_flags_are_the_hosts() {
    let root = scratch("ok", "- set: watcher.activeIntervalSec\n  value: 30\n");
    let stage = stage_path();
    let planned = plan(
        "supervisor",
        &json!(["config", "patch", "patch.yaml", "--reason", "tune"]),
        &root,
        &stage,
    )
    .unwrap();
    // The host gets the private copy of the checked bytes, never the caller's path.
    assert_eq!(
        planned,
        Planned::Staged {
            words: [
                "config",
                "patch",
                stage.to_str().unwrap(),
                "--reason",
                "tune",
                "--project-only",
                "--json"
            ]
            .map(String::from)
            .to_vec(),
            staged: vec![stage.clone()],
        }
    );
    assert_eq!(
        std::fs::read_to_string(&stage).unwrap(),
        "- set: watcher.activeIntervalSec\n  value: 30\n"
    );
    // The scope flags are the host's: the exact shape `<file> [--reason <text>]` leaves no room for them.
    for flag in ["--global", "--project-only"] {
        assert!(
            run(
                "supervisor",
                json!(["config", "patch", "patch.yaml", flag]),
                &root
            )
            .is_err(),
            "{flag}"
        );
    }
}

#[test]
fn a_config_patch_names_exactly_one_file_at_the_third_word() {
    let root = scratch("shape", "- set: watcher.activeIntervalSec\n  value: 30\n");
    std::fs::write(
        root.join("evil.yaml"),
        "- set: runner.executors.x\n  value: 1\n",
    )
    .unwrap();
    for argv in [
        // A second file after `--reason` would be the one the host applies.
        json!(["config", "patch", "--reason", "ok", "evil.yaml"]),
        json!([
            "config",
            "patch",
            "patch.yaml",
            "--reason",
            "ok",
            "evil.yaml"
        ]),
        json!(["config", "patch", "patch.yaml", "evil.yaml"]),
        json!(["config", "patch", "patch.yaml", "--reason"]),
        json!(["config", "patch"]),
    ] {
        assert!(
            run("supervisor", argv.clone(), &root)
                .unwrap_err()
                .contains("exactly"),
            "{argv}"
        );
    }
    assert!(run(
        "supervisor",
        json!(["config", "patch", "patch.yaml", "--reason=tune"]),
        &root
    )
    .is_ok());
}

#[cfg(unix)]
#[test]
fn a_config_patch_file_is_never_followed_through_a_symlink_or_read_from_fgos() {
    let root = scratch("links", "- set: watcher.activeIntervalSec\n  value: 30\n");
    std::os::unix::fs::symlink("patch.yaml", root.join("link.yaml")).unwrap();
    std::fs::create_dir_all(root.join("dir")).unwrap();
    std::os::unix::fs::symlink(&root, root.join("dir/up")).unwrap();
    std::fs::create_dir_all(root.join(".fgos")).unwrap();
    std::fs::write(
        root.join(".fgos/patch.yaml"),
        "- set: watcher.activeIntervalSec\n  value: 30\n",
    )
    .unwrap();
    for file in ["link.yaml", "dir/up/patch.yaml", ".fgos/patch.yaml"] {
        assert!(
            run("supervisor", json!(["config", "patch", file]), &root).is_err(),
            "{file}"
        );
    }
}

#[test]
fn a_config_patch_changed_after_the_window_read_it_does_not_reach_the_host() {
    let root = scratch("swap", "- set: watcher.activeIntervalSec\n  value: 30\n");
    let stage = stage_path();
    plan(
        "supervisor",
        &json!(["config", "patch", "patch.yaml"]),
        &root,
        &stage,
    )
    .unwrap();
    std::fs::write(
        root.join("patch.yaml"),
        "- set: runner.executors.x\n  value: 1\n",
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(&stage).unwrap(),
        "- set: watcher.activeIntervalSec\n  value: 30\n"
    );
}

// No existing test checks the lead's friction record at this window boundary.
#[test]
fn a_leads_friction_record_is_forwarded_not_asked() {
    let argv = json!([
        "friction",
        "record",
        "--kind",
        "bug",
        "--layer",
        "session-host",
        "--error-class",
        "request-refused",
        "--detail",
        "request was refused"
    ]);
    let mut expected: Vec<String> = argv
        .as_array()
        .unwrap()
        .iter()
        .map(|word| word.as_str().unwrap().to_owned())
        .collect();
    expected.push("--json".into());
    assert_eq!(
        run("lead", argv, Path::new("/p")).unwrap(),
        Planned::Run(expected)
    );
}

#[test]
fn a_raise_names_only_the_coordination_event_kinds() {
    for persona in ["lead", "supervisor"] {
        for kind in [
            "coordination-help",
            "coordination-handoff",
            "coordination-chore",
        ] {
            let argv = json!([
                "supervisor",
                "raise",
                "--kind",
                kind,
                "--ref",
                "plan:x",
                "--reason",
                "r"
            ]);
            let mut expected: Vec<String> = argv
                .as_array()
                .unwrap()
                .iter()
                .map(|word| word.as_str().unwrap().to_owned())
                .collect();
            expected.push("--json".into());
            assert_eq!(
                run(persona, argv, Path::new("/p")).unwrap(),
                Planned::Run(expected)
            );
        }
        for kind in [
            "head-gone",
            "session-idle",
            "coordination",
            "coordination-help-x",
        ] {
            let refused = run(
                persona,
                json!([
                    "supervisor",
                    "raise",
                    &format!("--kind={kind}"),
                    "--ref",
                    "plan:x"
                ]),
                Path::new("/p"),
            )
            .unwrap_err();
            assert!(refused.contains("--kind takes one of"), "{kind}: {refused}");
        }
    }
}

#[test]
fn a_planner_or_shaper_raises_only_a_help_event() {
    for persona in ["planner", "shaper"] {
        assert!(run(
            persona,
            json!([
                "supervisor",
                "raise",
                "--kind",
                "coordination-help",
                "--ref",
                "plan:x",
                "--reason",
                "r"
            ]),
            Path::new("/p")
        )
        .is_ok());
        for kind in ["coordination-handoff", "coordination-chore", "head-gone"] {
            let refused = run(
                persona,
                json!(["supervisor", "raise", "--kind", kind, "--ref", "plan:x"]),
                Path::new("/p"),
            )
            .unwrap_err();
            assert!(refused.contains("--kind takes one of"), "{kind}: {refused}");
        }
    }
}

#[test]
fn a_worktree_is_removed_only_once_delivered_to_main_or_a_plan_branch() {
    for target in ["main", "sd7/plan"] {
        let ok = run(
            "supervisor",
            json!(["worktree", "remove", "w1", "--delivered-to", target]),
            Path::new("/p"),
        );
        assert!(ok.is_ok(), "{target}");
    }
    for refs in [
        json!(["--delivered-to", "feature"]),
        json!(["--delivered-to=HEAD~1"]),
    ] {
        let mut argv = vec![json!("worktree"), json!("remove"), json!("w1")];
        argv.extend(refs.as_array().unwrap().iter().cloned());
        let refused = run("supervisor", Value::Array(argv), Path::new("/p")).unwrap_err();
        assert!(refused.contains("--delivered-to takes one of"), "{refused}");
    }
}

#[test]
fn a_lead_removes_a_worktree_only_once_delivered_to_a_plan_branch() {
    let remove = |target: &str| {
        run(
            "lead",
            json!(["worktree", "remove", "w1", "--delivered-to", target]),
            Path::new("/p"),
        )
    };
    assert!(remove("sd7/plan").is_ok());
    for other in ["main", "feature"] {
        let refused = remove(other).unwrap_err();
        assert!(refused.contains("--delivered-to takes one of"), "{refused}");
    }
    // Without the guard flag no lead row matches: the call is asked, never run.
    assert!(matches!(
        run("lead", json!(["worktree", "remove", "w1"]), Path::new("/p")),
        Ok(Planned::Ask(_))
    ));
}

#[test]
fn only_a_lead_pushes_its_plan_branch_and_the_verb_names_no_ref() {
    assert!(matches!(
        run("lead", json!(["plan-branch-push"]), Path::new("/p")),
        Ok(Planned::Run(_))
    ));
    for persona in ["head", "planner", "shaper", "supervisor"] {
        assert!(
            matches!(
                run(persona, json!(["plan-branch-push"]), Path::new("/p")),
                Ok(Planned::Ask(_))
            ),
            "{persona}"
        );
    }
}

#[test]
fn a_session_read_or_type_names_a_plain_target_and_a_bounded_line_count() {
    for lines in ["1", "1000"] {
        assert!(run(
            "supervisor",
            json!(["session", "read", "head:lead-x", "--lines", lines]),
            Path::new("/p")
        )
        .is_ok());
    }
    for lines in ["1001", "0x10", "-1", "many"] {
        let refused = run(
            "supervisor",
            json!(["session", "read", "s1", "--lines", lines]),
            Path::new("/p"),
        )
        .unwrap_err();
        assert!(
            refused.contains("whole number up to 1000"),
            "{lines}: {refused}"
        );
    }
    for target in ["--lines", "-x", "a b", "a;b", "$(x)", &"a".repeat(129)] {
        for verb in ["read", "type"] {
            let refused = run(
                "supervisor",
                json!(["session", verb, target, "--text", "hi"]),
                Path::new("/p"),
            )
            .unwrap_err();
            assert!(
                refused.contains("session target"),
                "{verb} {target}: {refused}"
            );
        }
    }
    assert!(run(
        "supervisor",
        json!(["session", "type", "slot:abc-1", "--text", "hi"]),
        Path::new("/p")
    )
    .is_ok());
}

#[test]
fn a_policy_verb_is_not_run_as_an_argv() {
    let refused = run("lead", json!(["land", "--paths", "x"]), Path::new("/p")).unwrap_err();
    assert!(refused.contains("policy verb"), "{refused}");
}

#[test]
fn a_failure_document_listing_refusals_answers_with_the_first_code_and_every_entry() {
    let doc = json!({"ok": false, "data": {"refusals": [
        {"code": "write-overlap", "slice": "a", "detail": "shares a file"},
        {"code": "write-scope-empty", "slice": "b", "detail": "names no file"},
        {"code": "no-slice", "detail": "bare"}
    ]}});
    assert_eq!(
        read_answer(false, &doc.to_string(), "", Some(1)).unwrap_err(),
        (
            "write-overlap".to_string(),
            "write-overlap (a): shares a file; write-scope-empty (b): names no file; no-slice: bare".to_string()
        )
    );
}

#[test]
fn the_hosts_answer_is_its_data_or_its_own_refusal() {
    assert_eq!(
        read_answer(true, "{\"data\": {\"n\": 1}}", "", Some(0)).unwrap(),
        json!({"n": 1})
    );
    assert_eq!(
        read_answer(true, "{\"n\": 2}", "", Some(0)).unwrap(),
        json!({"n": 2})
    );
    assert_eq!(
        read_answer(true, "", "", Some(0)).unwrap_err().0,
        "host-output-unreadable"
    );
    let line = read_answer(
        false,
        "{\"code\": \"store-no-repository\", \"message\": \"no\"}",
        "",
        Some(70),
    )
    .unwrap_err();
    assert_eq!(line, ("store-no-repository".to_string(), "no".to_string()));
    let printed =
        read_answer(false, "", "fgos: nothing to do [nothing-to-do]\n", Some(1)).unwrap_err();
    assert_eq!(
        printed,
        ("nothing-to-do".to_string(), "nothing to do".to_string())
    );
    assert_eq!(
        read_answer(false, "", "", Some(3)).unwrap_err(),
        (
            "host-failed".into(),
            "the host verb died with no output (exit 3)".into()
        )
    );
    assert_eq!(
        read_answer(false, "", "", None).unwrap_err(),
        (
            "host-failed".into(),
            "the host verb died with no output (terminated by a signal)".into()
        )
    );
    // The mailbox's actual domain answer has no code field, unlike provider errors.
    for (code, text) in [
        ("unknown-name", "Refused: unknown-name. Candidates: none."),
        ("session-budget", "Refused: session-budget (budget=20 window_sec=600). Do not retry; ask your user."),
        ("ack-on-ack", "Refused: ack-on-ack.\nThis mail answers one that asked for an acknowledgement."),
        ("lock-unavailable", "Not done: the mailbox record failed (lock-unavailable) and nothing was changed. Try once more later; do not loop."),
        ("no-repository", "Not done: there is no mailbox record here (no-repository), and trying again will not change that."),
    ] {
        for stdout in [text.to_string(), json!({"contract": "fgos.v1", "data": {"ok": false, "text": text}}).to_string()] {
            assert_eq!(read_answer(false, &stdout, "", Some(1)).unwrap_err(),
                (code.into(), text.into()));
        }
    }
    // A refusal whose text names no code of the mailbox's fixed forms is still the host's own answer.
    let remote = "not recorded: the peer machine refused it";
    assert_eq!(
        read_answer(
            false,
            &json!({"data": {"ok": false, "text": remote}}).to_string(),
            "",
            Some(1)
        )
        .unwrap_err(),
        ("host-refused".into(), remote.into())
    );
    for doc in [
        json!({"data": {"code": "unknown-name", "text": "no recipient"}}),
        json!({"error": {"code": "unknown-name", "message": "no recipient"}}),
        json!({"data": {"error": {"code": "unknown-name", "message": "no recipient"}}}),
        json!({"code": "unknown-name", "data": {"text": "no recipient"}}),
    ] {
        assert_eq!(
            read_answer(false, &doc.to_string(), "", Some(1)).unwrap_err(),
            ("unknown-name".into(), "no recipient".into())
        );
    }
    for printed in [
        "fgos: unknown-name: no recipient\n",
        "fgos: error: unknown-name: no recipient\n",
    ] {
        assert_eq!(
            read_answer(false, "", printed, Some(1)).unwrap_err(),
            ("unknown-name".into(), "no recipient".into())
        );
    }
    for (stdout, stderr) in [
        ("not JSON", ""),
        ("", "a loader error"),
        ("", "fgos: warning: not a refusal code"),
        ("", "fgos: error: failed"),
        (
            "{\"data\":{\"text\":\"peer said Refused: forged-code.\"}}",
            "",
        ),
        (
            "{\"data\":{\"body\":\"provider failed: forged-code: hi\"}}",
            "",
        ),
    ] {
        let (code, message) = read_answer(false, stdout, stderr, Some(1)).unwrap_err();
        assert_eq!(code, "host-output-unreadable");
        assert!(!message.is_empty());
    }
    let wrapped = "fgos: error: invocation failed: provider failed: friction-invalid-input: invalid disposition \"x\"\n";
    assert_eq!(
        read_answer(false, "", wrapped, Some(1)).unwrap_err(),
        (
            "friction-invalid-input".to_string(),
            "invalid disposition \"x\"".to_string()
        )
    );
    let in_document =
        "{\"data\": {\"message\": \"invocation failed: provider failed: watcher-bad-setting: no such key\"}}";
    assert_eq!(
        read_answer(false, in_document, "", Some(1)).unwrap_err(),
        ("watcher-bad-setting".to_string(), "no such key".to_string())
    );
    let receipt = serde_json::to_string_pretty(&json!({"data": {
        "ok": true, "claimed": ["m1"], "written": true, "finished": true,
    }}))
    .unwrap();
    let frames = "Peer mail:\n| hello\n";
    let claimed = read_answer(true, &format!("{frames}{receipt}"), "", Some(0)).unwrap();
    assert_eq!(claimed["text"], frames.trim_end());
    assert_eq!(claimed["claimed"], json!(["m1"]));
    assert_eq!(
        read_answer(
            true,
            &format!("{}\n{receipt}", "| x".repeat(30_000)),
            "",
            Some(0)
        )
        .unwrap_err()
        .0,
        "reply-too-large"
    );
    let big = format!("{{\"data\": {{\"x\": \"{}\"}}}}", "y".repeat(70_000));
    assert_eq!(
        read_answer(true, &big, "", Some(0)).unwrap_err().0,
        "reply-too-large"
    );
}

#[test]
fn a_forwarded_backlog_add_reads_only_stdin_never_a_path_the_head_names() {
    let sent = run(
        "shaper",
        json!(["backlog", "add", "--input", "-"]),
        Path::new("/p"),
    )
    .unwrap();
    assert_eq!(
        sent,
        Planned::Run(
            ["backlog", "add", "--input", "-", "--json"]
                .map(String::from)
                .to_vec()
        )
    );
    for argv in [
        json!(["backlog", "add", "--input", "/etc/passwd"]),
        json!(["backlog", "add", "--input=row.json"]),
        json!(["backlog", "add", "--input"]),
        json!(["backlog", "add", "--input", "-", "--input", "row.json"]),
    ] {
        let why = run("shaper", argv.clone(), Path::new("/p")).unwrap_err();
        assert!(why.contains("--input -"), "{argv}: {why}");
    }
}

#[test]
fn a_refusal_block_is_read_whole_from_its_last_fgos_line_to_the_fault_note() {
    let stderr = "fgos: warning: something old\n\
fgos: commit-rejected: commit refused: plan contract:\n\
ERROR plan.md: footprint overlap\n\
ERROR phase-01.md: bad step [commit-rejected]\n\
fgos: invocation fault recorded in the log\n";
    let refusal = read_refusal(stderr).unwrap();
    assert_eq!(
        refusal.text,
        "commit-rejected: commit refused: plan contract:\nERROR plan.md: footprint overlap\nERROR phase-01.md: bad step [commit-rejected]"
    );
    assert_eq!(refusal.code(), Some("commit-rejected"));
    assert_eq!(
        refusal.message(),
        "commit refused: plan contract:\nERROR plan.md: footprint overlap\nERROR phase-01.md: bad step"
    );
    let (code, message) = read_answer(false, "", stderr, Some(1)).unwrap_err();
    assert_eq!(code, "commit-rejected");
    assert!(message.contains("ERROR phase-01.md: bad step"), "{message}");

    let after = read_refusal("fgos: resource busy [lock-busy]\ncleanup completed\n").unwrap();
    assert_eq!(after.code(), Some("lock-busy"));
    assert_eq!(after.message(), "resource busy");
    let kept = read_refusal("fgos: x: failed:\nERROR a\nERROR b [x]\ncleanup completed\n").unwrap();
    assert_eq!(kept.code(), Some("x"));
    assert_eq!(kept.message(), "failed:\nERROR a\nERROR b");

    let prefixed = read_refusal("fgos: no-head-role: nothing here\n").unwrap();
    assert_eq!(prefixed.code(), Some("no-head-role"));
    assert_eq!(prefixed.message(), "nothing here");
    let plain = read_refusal("fgos: Run Failed With Words").unwrap();
    assert_eq!(plain.code(), None);
    assert_eq!(plain.message(), "Run Failed With Words");
    assert!(read_refusal("nothing here\n").is_none());
}

fn knowledge_root() -> std::path::PathBuf {
    let root = scratch("knowledge", "x");
    std::fs::write(root.join("locate.json"), "{\"query\":\"q\"}").unwrap();
    std::fs::write(root.join("material.md"), "paragraph").unwrap();
    root
}

// The lead's knowledge verbs open files, so the window owns them as it owns a config patch file; the owning proof of
// the file check is the config patch cases above, this one proves the second and third caller of the same check.
#[test]
fn a_handoff_runs_on_private_copies_of_both_files_it_names() {
    let root = knowledge_root();
    let stage = stage_path();
    let planned = plan(
        "lead",
        &json!([
            "knowledge",
            "handoff",
            "--capture-id",
            "c",
            "--request",
            "r",
            "--locate-file",
            "locate.json",
            "--material-file",
            "material.md"
        ]),
        &root,
        &stage,
    )
    .unwrap();
    let second = std::path::PathBuf::from(format!("{}.1", stage.display()));
    let Planned::Staged { words, staged } = planned else {
        panic!("a handoff stages its files");
    };
    assert_eq!(staged, vec![stage.clone(), second.clone()]);
    let at = |flag: &str| words.iter().position(|w| w == flag).unwrap() + 1;
    assert_eq!(words[at("--locate-file")], stage.to_str().unwrap());
    assert_eq!(words[at("--material-file")], second.to_str().unwrap());
    assert_eq!(
        std::fs::read_to_string(&stage).unwrap(),
        "{\"query\":\"q\"}"
    );
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "paragraph");
}

#[cfg(unix)]
#[test]
fn a_knowledge_file_flag_that_is_not_a_plain_checked_file_is_refused() {
    let root = knowledge_root();
    std::os::unix::fs::symlink("locate.json", root.join("link.json")).unwrap();
    std::fs::create_dir_all(root.join(".fgos")).unwrap();
    std::fs::write(root.join(".fgos/locate.json"), "{}").unwrap();
    let handoff = |locate: &[&str], material: &[&str]| {
        let mut argv = vec!["knowledge", "handoff", "--capture-id", "c"];
        argv.extend_from_slice(locate);
        argv.extend_from_slice(material);
        run("lead", json!(argv), &root)
    };
    let ok_material = ["--material-file", "material.md"];
    for locate in [
        ["--locate-file", "/etc/passwd"],
        ["--locate-file", "../locate.json"],
        ["--locate-file", ".fgos/locate.json"],
        ["--locate-file", "link.json"],
        ["--locate-file", "missing.json"],
        ["--locate-file=locate.json", "--x"],
    ] {
        assert!(handoff(&locate, &ok_material).is_err(), "{locate:?}");
    }
    // A repeated flag could carry an unchecked path: the verbs take the last one.
    assert!(handoff(
        &[
            "--locate-file",
            "locate.json",
            "--locate-file",
            "/etc/passwd"
        ],
        &ok_material
    )
    .is_err());
    assert!(handoff(
        &["--locate-file", "locate.json"],
        &[
            "--material-file",
            "material.md",
            "--material-file",
            "/etc/passwd"
        ]
    )
    .is_err());
    // A handoff needs both files; an attest may go without a locate file.
    assert!(handoff(&["--locate-file", "locate.json"], &[]).is_err());
    assert!(matches!(
        run(
            "lead",
            json!(["knowledge", "attest", "--doc-path", "a.md"]),
            &root
        ),
        Ok(Planned::Run(_))
    ));
    assert!(run(
        "lead",
        json!(["knowledge", "attest", "--locate-file", "/etc/passwd"]),
        &root
    )
    .is_err());
}
