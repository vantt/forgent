//! The `send` and read-only `inbox` verbs over a real record.
#![cfg(unix)]
use crate::common;

use crate::common::limits;
use crate::common::record::{key, name_of, register, send_req, TempFgos, T0};
use fgos_mailbox::adapters::version::VersionSources;
use fgos_mailbox::adapters::NudgeChannel;
use fgos_mailbox::nudge::Nudge;
use fgos_mailbox::record::{Reported, Wait};
use fgos_mailbox::verbs::{inbox, inbox_claim, send_with};
use fgos_mailbox_core::record_error_text;

/// Version sources that read nothing: no Claude config directory and a
/// Codex program that does not exist.
fn no_versions() -> VersionSources {
    VersionSources {
        claude_sessions: None,
        codex_program: "/nonexistent/codex".into(),
        max_read_bytes: common::hook_limits().hook.max_read_bytes,
    }
}

/// `verbs::send` judging versions and channels by the adapters contract as measured on this platform.
fn send(
    record: &fgos_mailbox::record::Record,
    req: fgos_mailbox_core::SendRequest<'_>,
    wait: Wait,
    now: fgos_mailbox_core::Timestamp,
    limits: &fgos_mailbox_core::Limits,
    versions: &VersionSources,
    nudge: &dyn Nudge,
) -> fgos_mailbox::verbs::SendAnswer {
    send_with(
        record,
        req,
        wait,
        now,
        limits,
        versions,
        nudge,
        common::tested_here(),
    )
}

/// A nudge channel that never delivers: these tests are about the report.
struct NeverNudge;

impl Nudge for NeverNudge {
    fn nudge(
        &self,
        _: NudgeChannel,
        _: &fgos_mailbox_core::WriterKey,
        _: &fgos_process::facts::Record,
    ) -> Result<(), String> {
        Err("no channel in this test".to_string())
    }
}

/// A record holding one registered head; returns its name.
fn with_head(fgos: &TempFgos, writer: &str) -> String {
    let record = fgos.record();
    let held = record
        .hold(Wait::Try, T0, &limits(), |state, ids| {
            Reported::changing(register(state, writer, T0, &limits(), ids))
        })
        .unwrap();
    name_of(&held.value.value)
}

#[test]
fn send_records_the_mail_and_answers_with_the_delivery_report() {
    let fgos = TempFgos::new("verb-send");
    let name = with_head(&fgos, "head-a");

    let answer = send(
        &fgos.record(),
        send_req("sender-x", &name, "hi"),
        Wait::Try,
        T0,
        &limits(),
        &no_versions(),
        &NeverNudge,
    );

    assert!(answer.recorded);
    let lines: Vec<&str> = answer.text.lines().collect();
    assert!(lines[0].starts_with("recorded ") && lines[0].ends_with(&format!(" for {name}")));
    assert_eq!(lines[1], "queued: it sees it at its next tool call.");
    let pending = inbox(&fgos.record(), &key("head-a"), Wait::Try, T0, &limits()).unwrap();
    assert_eq!(pending.lines().count(), 1);
}

#[test]
fn a_refused_send_records_no_mail_and_answers_with_the_refusal_text() {
    let fgos = TempFgos::new("verb-refused");
    let name = with_head(&fgos, "head-a");

    let answer = send(
        &fgos.record(),
        send_req("head-a", &name, "me"),
        Wait::Try,
        T0,
        &limits(),
        &no_versions(),
        &NeverNudge,
    );

    assert!(!answer.recorded);
    assert_eq!(answer.text, "Refused: self.");
    assert_eq!(
        inbox(&fgos.record(), &key("head-a"), Wait::Try, T0, &limits()).unwrap(),
        "No pending mail."
    );
}

#[test]
fn inbox_lists_pending_mail_with_its_state_and_never_writes_the_snapshot() {
    let fgos = TempFgos::new("verb-inbox");
    let name = with_head(&fgos, "head-a");
    let sent = send(
        &fgos.record(),
        send_req("sender-x", &name, "hi"),
        Wait::Try,
        T0,
        &limits(),
        &no_versions(),
        &NeverNudge,
    );
    assert!(sent.recorded);
    let snapshot = fgos.paths().snapshot();
    let bytes = std::fs::read(&snapshot).unwrap();
    let mtime = std::fs::metadata(&snapshot).unwrap().modified().unwrap();

    let listed = inbox(&fgos.record(), &key("head-a"), Wait::Try, T0, &limits()).unwrap();

    let line = listed.lines().next().unwrap();
    assert!(
        line.contains(" mail from=") && line.ends_with(" state=recorded offers=0"),
        "{line}"
    );
    assert_eq!(std::fs::read(&snapshot).unwrap(), bytes);
    assert_eq!(
        std::fs::metadata(&snapshot).unwrap().modified().unwrap(),
        mtime
    );
    assert_eq!(
        inbox(&fgos.record(), &key("no-binding"), Wait::Try, T0, &limits()).unwrap(),
        "This session has no mailbox address yet; it gets one at its first hook."
    );
}

#[test]
fn a_send_and_an_inbox_whose_record_failed_answer_with_the_record_error_text() {
    let fgos = TempFgos::new("verb-record-error");
    let name = with_head(&fgos, "head-a");
    let snapshot = fgos.paths().snapshot();
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&snapshot).unwrap()).unwrap();
    value["schema_version"] = (fgos_mailbox_core::SNAPSHOT_SCHEMA_VERSION + 1).into();
    std::fs::write(&snapshot, serde_json::to_vec(&value).unwrap()).unwrap();
    let expected = record_error_text("snapshot-newer");

    let answer = send(
        &fgos.record(),
        send_req("sender-x", &name, "hi"),
        Wait::Try,
        T0,
        &limits(),
        &no_versions(),
        &NeverNudge,
    );
    assert!(!answer.recorded);
    assert_eq!(answer.text, expected);
    assert_eq!(
        inbox(&fgos.record(), &key("head-a"), Wait::Try, T0, &limits()),
        Err(expected)
    );
}

/// Registers a head of `cli` whose process record is `head`; its name.
fn with_cli_head(fgos: &TempFgos, writer: &str, cli: &str, head: &str) -> String {
    let record = fgos.record();
    let held = record
        .hold(Wait::Try, T0, &limits(), |state, ids| {
            let req = fgos_mailbox_core::RegisterRequest {
                key: key(writer),
                cli: fgos_mailbox_core::Cli::new(cli).unwrap(),
                project: "forgent".to_string(),
                own_suffix: None,
                head: head.to_string(),
            };
            Reported::changing(state.register(req, None, T0, &limits(), ids).unwrap())
        })
        .unwrap();
    name_of(&held.value.value)
}

/// A child process standing in for a recipient's head; killed on drop.
struct Child(std::process::Child);

impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Child {
    fn spawn() -> Self {
        Self(
            std::process::Command::new("sleep")
                .arg("60")
                .spawn()
                .unwrap(),
        )
    }

    fn head_text(&self) -> String {
        let record = fgos_process::facts::identity_of(fgos_process::ProcId(self.0.id()))
            .unwrap()
            .to_record();
        fgos_mailbox::head::head_text(&record)
    }
}

/// An executable script in `dir` that prints `line` (after `delay`
/// seconds) for `--version`.
fn codex_program(dir: &std::path::Path, line: &str, delay: u32) -> std::path::PathBuf {
    let path = dir.join(format!("codex-{delay}"));
    fgos_process::test_support::install_script(
        &path,
        format!("#!/bin/sh\nsleep {delay}\necho '{line}'\n").as_bytes(),
    );
    path
}

fn report_of(fgos: &TempFgos, to: &str, versions: &VersionSources) -> Vec<String> {
    let answer = send(
        &fgos.record(),
        send_req("sender-x", to, "hi"),
        Wait::Try,
        T0,
        &limits(),
        versions,
        &NeverNudge,
    );
    assert!(answer.recorded, "{}", answer.text);
    answer.text.lines().map(String::from).collect()
}

/// A copy of the system shell named `name` inside `<dir>/<parent>/`, spawned.
fn spawn_named_copy(dir: &std::path::Path, parent: &str, name: &str) -> Child {
    let folder = dir.join(parent);
    std::fs::create_dir_all(&folder).unwrap();
    let copy = folder.join(name);
    // `install` writes the executed copy in its own process: a file this process writes can be
    // held open by a child another test thread forks, and exec then fails with ETXTBSY.
    let installed = std::process::Command::new("install")
        .args(["-m", "700"])
        .arg(std::fs::canonicalize("/bin/sh").unwrap())
        .arg(&copy)
        .status()
        .unwrap();
    assert!(installed.success());
    // The shell blocks reading its piped stdin until killed or the pipe closes; it runs under any name.
    Child(
        std::process::Command::new(copy)
            .args(["-c", "read line"])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap(),
    )
}

#[test]
fn a_claude_head_without_a_session_file_takes_its_version_from_the_executable_it_runs() {
    let fgos = TempFgos::new("verb-version-exe");
    let cli = fgos_mailbox_core::Cli::new("claude").unwrap();
    let read =
        |head: &str| fgos_mailbox::adapters::version::recipient_version(&cli, head, &no_versions());

    let versioned = spawn_named_copy(&fgos.scratch(), "versions", "9.8.7");
    assert_eq!(read(&versioned.head_text()).as_deref(), Some("9.8.7"));

    // A start time of another process generation: the pid is not the head.
    let mut record = fgos_process::facts::identity_of(fgos_process::ProcId(versioned.0.id()))
        .unwrap()
        .to_record();
    record.start_time = Some("1".into());
    assert_eq!(read(&fgos_mailbox::head::head_text(&record)), None);

    // An executable that is not a versioned binary names no version.
    let unversioned = spawn_named_copy(&fgos.scratch(), "versions", "latest");
    assert_eq!(read(&unversioned.head_text()), None);
    let elsewhere = spawn_named_copy(&fgos.scratch(), "bin", "9.8.7");
    assert_eq!(read(&elsewhere.head_text()), None);
}

#[test]
fn a_pi_or_omp_heads_version_is_the_package_version_behind_the_script_or_binary_its_process_runs() {
    use fgos_mailbox::adapters::version::launch_version;
    let fgos = TempFgos::new("verb-version-package");
    let cap = common::hook_limits().hook.max_read_bytes;
    let args = |script: &std::path::Path| vec!["node".to_string(), script.display().to_string()];

    // pi: `node <package>/dist/cli.js`, the version sits in the package manifest.
    let pi = fgos.scratch().join("pi-pkg");
    std::fs::create_dir_all(pi.join("dist")).unwrap();
    std::fs::write(
        pi.join("package.json"),
        r#"{"name":"pi","version":"1.3.0"}"#,
    )
    .unwrap();
    std::fs::write(pi.join("dist/cli.js"), "").unwrap();
    let node = std::path::Path::new("/usr/bin/node");
    assert_eq!(
        launch_version(Some(node), &args(&pi.join("dist/cli.js")), cap).as_deref(),
        Some("1.3.0")
    );

    // A manifest above the executable (a home directory above node) does not
    // outrank the script's own package.
    let home = fgos.scratch().join("home-tree");
    std::fs::create_dir_all(home.join(".nvm/bin")).unwrap();
    std::fs::write(home.join("package.json"), r#"{"version":"9.9.9"}"#).unwrap();
    std::fs::write(home.join(".nvm/bin/node"), "").unwrap();
    assert_eq!(
        launch_version(
            Some(&home.join(".nvm/bin/node")),
            &args(&pi.join("dist/cli.js")),
            cap
        )
        .as_deref(),
        Some("1.3.0")
    );

    // omp: its own binary sits in a package, or in a versioned directory.
    let omp = fgos.scratch().join("omp-pkg");
    std::fs::create_dir_all(omp.join("bin")).unwrap();
    std::fs::write(omp.join("package.json"), r#"{"version":"18.11.2"}"#).unwrap();
    std::fs::write(omp.join("bin/omp"), "").unwrap();
    assert_eq!(
        launch_version(Some(&omp.join("bin/omp")), &[], cap).as_deref(),
        Some("18.11.2")
    );
    assert_eq!(
        launch_version(Some(std::path::Path::new("/x/versions/18.12.6")), &[], cap).as_deref(),
        Some("18.12.6")
    );

    // An unknown layout, a manifest without a plain version, and a relative
    // script path name no version.
    let bare = fgos.scratch().join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    std::fs::write(bare.join("package.json"), r#"{"version":"next"}"#).unwrap();
    std::fs::write(bare.join("cli.js"), "").unwrap();
    assert_eq!(
        launch_version(Some(node), &args(&bare.join("cli.js")), cap),
        None
    );
    assert_eq!(
        launch_version(Some(node), &["node".into(), "cli.js".into()], cap),
        None
    );
    assert_eq!(launch_version(None, &[], cap), None);

    // Through the process facts of a live head: `sh` standing in for node,
    // given the pi script; and the same layout for the omp cli name.
    let script = pi.join("dist/cli.js");
    let head = Child(
        std::process::Command::new("sh")
            .args(["-c", "sleep 60; :", "sh"])
            .arg(&script)
            .spawn()
            .unwrap(),
    );
    for cli in ["pi", "omp"] {
        let cli = fgos_mailbox_core::Cli::new(cli).unwrap();
        assert_eq!(
            fgos_mailbox::adapters::version::recipient_version(
                &cli,
                &head.head_text(),
                &no_versions()
            )
            .as_deref(),
            Some("1.3.0")
        );
    }
}

#[test]
fn a_claude_heads_version_is_the_version_field_of_its_session_file_read_through_identity() {
    let fgos = TempFgos::new("verb-version-session");
    let cli = fgos_mailbox_core::Cli::new("claude").unwrap();
    let head = Child::spawn();
    let pid = head.0.id();
    let sessions = fgos.scratch().join("sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    std::fs::write(
        sessions.join(format!("{pid}.json")),
        format!(r#"{{"pid":{pid},"sessionId":"s","version":"2.1.308"}}"#),
    )
    .unwrap();
    let versions = VersionSources {
        claude_sessions: Some(sessions.clone()),
        ..no_versions()
    };
    assert_eq!(
        fgos_mailbox::adapters::version::recipient_version(&cli, &head.head_text(), &versions)
            .as_deref(),
        Some("2.1.308")
    );
}

#[test]
fn send_adds_the_untested_version_clause_from_the_recipients_version() {
    let fgos = TempFgos::new("verb-version-untested");
    let head = Child::spawn();
    let name = with_cli_head(&fgos, "head-a", "claude", &head.head_text());
    let sessions = fgos.scratch().join("sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let pid = head.0.id();
    let session = |version: &str| {
        std::fs::write(
            sessions.join(format!("{pid}.json")),
            format!(r#"{{"pid":{pid},"sessionId":"s","version":"{version}"}}"#),
        )
        .unwrap();
    };
    let versions = VersionSources {
        claude_sessions: Some(sessions.clone()),
        ..no_versions()
    };

    session("9.9.9");
    let lines = report_of(&fgos, &name, &versions);
    assert_eq!(lines.len(), 3);
    assert!(lines[2].contains("9.9.9 is not one"), "{}", lines[2]);

    let contract: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::contracts_dir().join(common::ADAPTERS_CONTRACT)).unwrap(),
    )
    .unwrap();
    let listed: Vec<&str> = contract["testedAgainst"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["cli"] == "claude")
        .map(|entry| entry["version"].as_str().unwrap())
        .collect();
    assert!(
        listed.contains(&"2.1.309") && listed.contains(&"2.1.314"),
        "{listed:?}"
    );
    for version in listed {
        session(version);
        assert_eq!(
            report_of(&fgos, &name, &versions).len(),
            2,
            "tested version {version} adds nothing"
        );
    }

    let codex_name = with_cli_head(&fgos, "head-b", "codex", "{}");
    let codex = VersionSources {
        codex_program: codex_program(&fgos.scratch(), "codex-cli 0.999.0", 0),
        ..no_versions()
    };
    assert!(report_of(&fgos, &codex_name, &codex)[2].contains("0.999.0 is not one"));
    let tested = VersionSources {
        codex_program: codex_program(&fgos.scratch().join(".."), "codex-cli 0.161.0", 0),
        ..no_versions()
    };
    assert_eq!(report_of(&fgos, &codex_name, &tested).len(), 2);
}

#[test]
fn send_adds_the_unknown_version_clause_when_no_version_can_be_read() {
    let fgos = TempFgos::new("verb-version-unknown");
    let head = Child::spawn();
    let name = with_cli_head(&fgos, "head-a", "claude", &head.head_text());
    let unknown = "Its CLI version could not be read; the hook still delivers, but nothing beyond that is verified.";

    // No Claude config directory known, and a session file of another pid.
    assert_eq!(report_of(&fgos, &name, &no_versions())[2], unknown);
    let sessions = fgos.scratch().join("sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    std::fs::write(
        sessions.join(format!("{}.json", head.0.id())),
        r#"{"pid":1,"version":"2.1.308"}"#,
    )
    .unwrap();
    let versions = VersionSources {
        claude_sessions: Some(sessions),
        ..no_versions()
    };
    assert_eq!(report_of(&fgos, &name, &versions)[2], unknown);

    // A Codex program that answers too late is given up on, and so is one
    // that prints something else.
    let codex_name = with_cli_head(&fgos, "head-b", "codex", "{}");
    let slow = VersionSources {
        codex_program: codex_program(&fgos.scratch(), "codex-cli 0.161.0", 5),
        ..no_versions()
    };
    let started = std::time::Instant::now();
    assert_eq!(report_of(&fgos, &codex_name, &slow)[2], unknown);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(4),
        "{:?}",
        started.elapsed()
    );
    let odd = VersionSources {
        codex_program: codex_program(&fgos.scratch(), "something else", 0),
        ..no_versions()
    };
    assert_eq!(report_of(&fgos, &codex_name, &odd)[2], unknown);
}

#[test]
fn inbox_claim_claims_emits_and_finishes_like_a_drain_and_a_failed_write_never_finishes() {
    let fgos = TempFgos::new("verb-inbox-claim");
    let name = with_head(&fgos, "head-a");
    let first = send(
        &fgos.record(),
        send_req("sender-x", &name, "first"),
        Wait::Try,
        T0,
        &limits(),
        &no_versions(),
        &NeverNudge,
    );
    let second = send(
        &fgos.record(),
        send_req("sender-x", &name, "second"),
        Wait::Try,
        T0,
        &limits(),
        &no_versions(),
        &NeverNudge,
    );
    assert!(first.recorded && second.recorded);
    let clock = || T0;

    // A failed write: the claim stays in flight, never finished.
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("closed"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let failed = inbox_claim(
        &fgos.record(),
        &key("head-a"),
        Wait::Try,
        &clock,
        &limits(),
        &|_, _, _| None,
        &mut Broken,
    )
    .unwrap();
    assert_eq!(failed.claimed.len(), 2);
    assert!(!failed.written && !failed.finished);
    let listed = inbox(&fgos.record(), &key("head-a"), Wait::Try, T0, &limits()).unwrap();
    assert!(
        listed.lines().all(|l| l.contains("state=in-flight")),
        "{listed}"
    );

    // After the in-flight deadline the same items are claimed again and finished.
    let later = T0.plus_secs(limits().in_flight_ttl_sec + 1);
    let clock = move || later;
    let mut out = Vec::new();
    let done = inbox_claim(
        &fgos.record(),
        &key("head-a"),
        Wait::Try,
        &clock,
        &limits(),
        &|_, _, _| None,
        &mut out,
    )
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(done.claimed, failed.claimed);
    assert!(done.written && done.finished);
    assert!(text.contains("| first") && text.contains("| second") && text.ends_with('\n'));
    assert!(text.contains(r#"attempt="2""#), "{text}");
    assert_eq!(
        inbox(&fgos.record(), &key("head-a"), Wait::Try, later, &limits()).unwrap(),
        "No pending mail."
    );
    let mut out = Vec::new();
    inbox_claim(
        &fgos.record(),
        &key("head-a"),
        Wait::Try,
        &clock,
        &limits(),
        &|_, _, _| None,
        &mut out,
    )
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "No pending mail.\n");
}

#[test]
fn inbox_claim_offers_every_pending_mail_once() {
    let fgos = TempFgos::new("verb-inbox-claim-all");
    let name = with_head(&fgos, "head-a");
    for body in ["first", "second", "third"] {
        assert!(
            send(
                &fgos.record(),
                send_req("sender-x", &name, body),
                Wait::Try,
                T0,
                &limits(),
                &no_versions(),
                &NeverNudge,
            )
            .recorded
        );
    }
    let clock = || T0;
    let mut out = Vec::new();
    let done = inbox_claim(
        &fgos.record(),
        &key("head-a"),
        Wait::Try,
        &clock,
        &limits(),
        &|_, _, _| None,
        &mut out,
    )
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(done.claimed.len(), 3);
    assert!(done.written && done.finished);
    for body in ["first", "second", "third"] {
        assert_eq!(text.matches(&format!("| {body}")).count(), 1, "{text}");
    }
    assert_eq!(text.matches(r#"attempt="1""#).count(), 3, "{text}");
    let mut again = Vec::new();
    inbox_claim(
        &fgos.record(),
        &key("head-a"),
        Wait::Try,
        &clock,
        &limits(),
        &|_, _, _| None,
        &mut again,
    )
    .unwrap();
    assert_eq!(String::from_utf8(again).unwrap(), "No pending mail.\n");
}

#[test]
fn inbox_claim_of_an_unregistered_caller_answers_no_address() {
    let fgos = TempFgos::new("verb-inbox-claim-none");
    let runner = fgos_identity::mint_attempt_writer_id("asgn-1").unwrap();
    with_head(&fgos, &runner);
    let clock = || T0;
    let no_address = "This session has no mailbox address yet; it gets one at its first hook.\n";
    for caller in ["no-binding", runner.as_str()] {
        let mut out = Vec::new();
        let answer = inbox_claim(
            &fgos.record(),
            &key(caller),
            Wait::Try,
            &clock,
            &limits(),
            &|_, _, _| None,
            &mut out,
        )
        .unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), no_address, "{caller}");
        assert!(answer.claimed.is_empty() && answer.written);
    }
}

#[test]
fn heads_lists_every_head_not_judged_dead_with_its_name_cli_and_liveness_and_writes_nothing() {
    use fgos_mailbox::verbs::heads;
    use fgos_mailbox_core::Liveness;
    let fgos = TempFgos::new("verb-heads");
    let live = Child::spawn();
    let live_name = with_cli_head(&fgos, "head-live", "codex", &live.head_text());
    let dead = Child::spawn();
    with_cli_head(&fgos, "head-dead", "claude", &dead.head_text());
    drop(dead);
    let unknown_name = with_cli_head(&fgos, "head-unknown", "claude", "not a process record");
    let before = std::fs::read(fgos.paths().snapshot()).unwrap();

    let listed = heads(&fgos.fgos_dir(), &limits()).unwrap();

    let rows: Vec<(String, String, String, Liveness)> = listed
        .iter()
        .map(|h| {
            (
                h.key.as_str().to_string(),
                h.name.as_str().to_string(),
                h.cli.as_str().to_string(),
                h.liveness,
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            (
                "head-live".to_string(),
                live_name,
                "codex".to_string(),
                Liveness::Alive
            ),
            (
                "head-unknown".to_string(),
                unknown_name,
                "claude".to_string(),
                Liveness::Unknown
            ),
        ]
    );
    assert_eq!(std::fs::read(fgos.paths().snapshot()).unwrap(), before);
}

#[test]
fn heads_never_lists_a_runner_attempt_key() {
    use fgos_mailbox::verbs::heads;
    let fgos = TempFgos::new("verb-heads-runner");
    let live = Child::spawn();
    with_cli_head(&fgos, "att-0123456789abcdef", "claude", &live.head_text());

    assert!(heads(&fgos.fgos_dir(), &limits()).unwrap().is_empty());
}

#[test]
fn status_reports_each_signal_from_a_record_seeded_through_the_stores_own_holds_and_creates_nothing(
) {
    use fgos_mailbox::verbs::status;
    use fgos_mailbox_core::{Checkpoint, Timestamp};
    let at = |secs: u64| Timestamp::from_millis(T0.as_millis() + secs * 1000);
    let fgos = TempFgos::new("verb-status");

    let none = status(&fgos.fgos_dir(), T0, &limits());
    assert_eq!(none.json["record"], "none");
    assert!(none.record_ok);
    assert!(
        !fgos.fgos_dir().join("runtime").exists(),
        "status created nothing"
    );

    let name = with_head(&fgos, "head-a");
    // A runner attempt's binding and a dead head are not heads, for status
    // as for list.
    let gone = Child::spawn();
    with_cli_head(&fgos, "head-dead", "claude", &gone.head_text());
    drop(gone);
    let live = Child::spawn();
    with_cli_head(&fgos, "att-0123456789abcdef", "claude", &live.head_text());
    let record = fgos.record();
    for (secs, body) in [(0, "one"), (0, "two")] {
        record
            .send(
                send_req("sender-x", &name, body),
                Wait::Try,
                at(secs),
                &limits(),
            )
            .unwrap();
    }
    record
        .hold(Wait::Try, at(5), &limits(), |state, ids| {
            let generation = state.binding(&key("head-a")).unwrap().generation;
            let claim = state.claim(
                &key("head-a"),
                generation,
                Checkpoint::Step,
                at(5),
                &limits(),
                ids,
            );
            state.finish(&key("head-a"), generation, &claim.token.unwrap(), at(5));
            Reported::changing(())
        })
        .unwrap();
    record
        .send(
            send_req("sender-x", &name, "three"),
            Wait::Try,
            at(10),
            &limits(),
        )
        .unwrap();
    record
        .send(
            send_req("sender-x", "nobody", "lost"),
            Wait::Try,
            at(11),
            &limits(),
        )
        .unwrap();
    let before = std::fs::read(fgos.paths().snapshot()).unwrap();

    let answer = status(&fgos.fgos_dir(), at(60), &limits());

    let json = &answer.json;
    assert_eq!(json["record"], "ok");
    assert_eq!(json["recordBytes"], before.len() as u64);
    assert_eq!(json["heads"], 1);
    let s = &json["signals"];
    assert_eq!(
        s["offerLatencyMs"],
        serde_json::json!({ "n": 2, "p50": 5000, "p95": 5000, "max": 5000 })
    );
    assert_eq!(s["refusals"], serde_json::json!({ "unknown-name": 1 }));
    assert_eq!(s["offers"], serde_json::json!({ "max": 1, "repeated": 0 }));
    assert_eq!(
        s["queue"],
        serde_json::json!({ "pending": 1, "oldestAgeMs": 50_000 })
    );
    assert_eq!(
        s["undrained"],
        serde_json::json!([{ "name": name, "pending": 1, "lastDrainAgeMs": 55_000 }])
    );
    assert_eq!(
        s["offeredUnanswered"],
        serde_json::json!({ "offered": 2, "unanswered": 2 })
    );
    assert_eq!(json["hookOutcome"], serde_json::Value::Null);
    assert!(
        answer.text.contains("offered and never answered: 2 of 2"),
        "{}",
        answer.text
    );
    assert_eq!(
        std::fs::read(fgos.paths().snapshot()).unwrap(),
        before,
        "status wrote nothing"
    );
    assert_eq!(
        s["ack"],
        serde_json::json!({ "awaiting": 0, "acked": 0, "overdue": 0, "overdueIds": [] })
    );

    // Three acknowledgement requests: one answered, one whose deadline passed
    // unanswered, one still inside its deadline.
    let flagged = |body: &str, secs: u64, deadline: u64| {
        let mut req = send_req("sender-x", &name, body);
        req.need_ack = Some(deadline);
        record
            .send(req, Wait::Try, at(secs), &limits())
            .unwrap()
            .value
            .unwrap()
            .id
    };
    let answered = flagged("answered", 70, 600);
    let late = flagged("late", 70, 120);
    flagged("inside", 70, 600);
    record
        .hold(Wait::Try, at(75), &limits(), |state, _| {
            assert!(state.mark_acked(&answered, None));
            Reported::changing(())
        })
        .unwrap();
    let before = std::fs::read(fgos.paths().snapshot()).unwrap();
    let answer = status(&fgos.fgos_dir(), at(70 + 130), &limits());
    assert_eq!(
        answer.json["signals"]["ack"],
        serde_json::json!({
            "awaiting": 1,
            "acked": 1,
            "overdue": 1,
            "overdueIds": [late.as_str()],
        })
    );
    assert!(
        answer.text.contains(&format!(
            "acknowledgement requests: awaiting=1 acknowledged=1 overdue=1 ({})",
            late.as_str()
        )),
        "{}",
        answer.text
    );
    assert_eq!(
        std::fs::read(fgos.paths().snapshot()).unwrap(),
        before,
        "status judged the deadline without writing it"
    );

    // Delay and loss per route, over a record of its own: a mail is in one route only, and
    // waiting mail no binding can take is counted apart from role mail that waits for a holder.
    use fgos_mailbox::record::IngestBatch;
    use fgos_mailbox_core::{Liveness, Recipient, RegisterRequest, RemoteMail, StoredHead};
    drop(fgos);
    let fgos = TempFgos::new("verb-status-routes");
    let mut short = limits();
    short.record.ttl_sec = 600;
    let target = with_head(&fgos, "head-r");
    let silent = with_head(&fgos, "head-x");
    let replaced = with_head(&fgos, "head-g");
    let record = fgos.record();
    let empty = serde_json::json!({ "n": 0, "waiting": 0, "expired": 0 });
    let none = status(&fgos.fgos_dir(), T0, &short);
    for route in ["inbound", "woken", "wakeDropped", "notWoken"] {
        assert_eq!(none.json["signals"]["byRoute"][route], empty, "{route}");
    }
    assert_eq!(none.json["signals"]["unreachable"], 0);
    assert_eq!(none.json["signals"]["awaitingRoleHolder"], 0);

    let post = |req: fgos_mailbox_core::SendRequest<'_>, secs: u64| {
        record
            .send(req, Wait::Try, at(secs), &short)
            .unwrap()
            .value
            .unwrap();
    };
    let mut never_read = send_req("s-expired", &silent, "expires");
    never_read.wake = true;
    post(never_read, 0);
    let mut woken = send_req("s-woken", &target, "woken");
    woken.wake = true;
    post(woken, 0);
    let mut dropped = send_req("s-dropped", &target, "dropped");
    dropped.wake = true;
    dropped.stop_drains = Default::default();
    post(dropped, 1);
    post(send_req("s-plain", &target, "plain"), 2);
    // Mail from another machine whose wake took effect: inbound only, not woken.
    let (from, to) = (key("s-remote"), key("head-r"));
    let clis = common::tested_here().stop_drains();
    let no_clis = Default::default();
    let mails = [RemoteMail {
        machine: "peer",
        id: "m1",
        from: &from,
        handle: None,
        to: &to,
        body: "from afar",
        max_body_bytes: 2048,
        wake: true,
        ack_within_sec: None,
        reply_to: None,
        stop_drains: &clis,
        nudge_clis: &no_clis,
    }];
    record
        .ingest(
            &IngestBatch {
                mails: &mails,
                drops: &[],
                refusals: &[],
                cursor: &Default::default(),
            },
            Wait::Try,
            at(3),
            &short,
        )
        .unwrap();
    record
        .hold(Wait::Try, at(4), &short, |state, ids| {
            let generation = state.binding(&key("head-r")).unwrap().generation;
            let claim = state.claim(
                &key("head-r"),
                generation,
                Checkpoint::Step,
                at(4),
                &short,
                ids,
            );
            state.finish(&key("head-r"), generation, &claim.token.unwrap(), at(4));
            Reported::changing(())
        })
        .unwrap();
    // These sends are past the first mail's record TTL, so it expires.
    post(send_req("s-old", &replaced, "old generation"), 610);
    let mut for_role = send_req("s-role", &replaced, "old role");
    for_role.to = Recipient::Role {
        role: "lead:x".to_string(),
        key: key("head-g"),
    };
    post(for_role, 611);
    post(send_req("s-fresh", &target, "still reachable"), 612);
    record
        .hold(Wait::Try, at(613), &short, |state, ids| {
            let judged = StoredHead {
                same_head: false,
                liveness: Liveness::Dead,
            };
            let req = RegisterRequest {
                key: key("head-g"),
                cli: fgos_mailbox_core::Cli::new("claude").unwrap(),
                project: "forgent".to_string(),
                own_suffix: None,
                head: "a-new-head-of-head-g".to_string(),
            };
            state
                .register(req, Some(judged), at(613), &short, ids)
                .unwrap();
            Reported::changing(())
        })
        .unwrap();
    let before = std::fs::read(fgos.paths().snapshot()).unwrap();

    let answer = status(&fgos.fgos_dir(), at(650), &short);

    let one = |ms: u64, waiting: u64, expired: u64| {
        serde_json::json!({
            "n": 1, "p50": ms, "p95": ms, "max": ms, "waiting": waiting, "expired": expired
        })
    };
    let s = &answer.json["signals"];
    assert_eq!(
        s["byRoute"],
        serde_json::json!({
            "inbound": one(1000, 0, 0),
            "woken": one(4000, 0, 1),
            "wakeDropped": one(3000, 0, 0),
            "notWoken": one(2000, 3, 0),
        })
    );
    assert_eq!(s["unreachable"], 1);
    assert_eq!(s["awaitingRoleHolder"], 1);
    for line in [
        "route inbound (ms): n=1 p50=1000 p95=1000 max=1000 waiting=0 expired=0",
        "route woken (ms): n=1 p50=4000 p95=4000 max=4000 waiting=0 expired=1",
        "route wakeDropped (ms): n=1 p50=3000 p95=3000 max=3000 waiting=0 expired=0",
        "route notWoken (ms): n=1 p50=2000 p95=2000 max=2000 waiting=3 expired=0",
        "waiting mail nobody can receive: 1",
        "role mail waiting for a holder: 1",
    ] {
        assert!(answer.text.lines().any(|l| l == line), "{}", answer.text);
    }
    assert_eq!(
        std::fs::read(fgos.paths().snapshot()).unwrap(),
        before,
        "status wrote nothing"
    );
}

/// A nudge that records the keys it was asked for and succeeds.
#[derive(Default)]
struct RecordingNudge(std::sync::Mutex<Vec<String>>);

impl Nudge for RecordingNudge {
    fn nudge(
        &self,
        channel: NudgeChannel,
        key: &fgos_mailbox_core::WriterKey,
        _: &fgos_process::facts::Record,
    ) -> Result<(), String> {
        assert_eq!(channel, NudgeChannel::CodexQueue);
        self.0.lock().unwrap().push(key.as_str().to_string());
        Ok(())
    }
}

/// A record holding one registered Codex head; returns its name.
fn with_codex_head(fgos: &TempFgos, writer: &str) -> String {
    let record = fgos.record();
    let held = record
        .hold(Wait::Try, T0, &limits(), |state, ids| {
            let req = fgos_mailbox_core::RegisterRequest {
                key: key(writer),
                cli: fgos_mailbox_core::Cli::new("codex").unwrap(),
                project: "forgent".to_string(),
                own_suffix: None,
                head: format!("head-of-{writer}"),
            };
            Reported::changing(state.register(req, None, T0, &limits(), ids).unwrap())
        })
        .unwrap();
    name_of(&held.value.value)
}

fn wake_req<'a>(to: &str, body: &'a str) -> fgos_mailbox_core::SendRequest<'a> {
    let mut req = send_req("sender-x", to, body);
    req.wake = true;
    req.nudge_clis = [fgos_mailbox_core::Cli::new("codex").unwrap()]
        .into_iter()
        .collect();
    req
}

#[cfg(target_os = "linux")]
#[test]
fn a_wake_to_a_codex_head_nudges_it_once_and_an_unread_wake_adds_no_second_nudge() {
    let fgos = TempFgos::new("verb-nudge");
    let name = with_codex_head(&fgos, "head-c");
    let program = fgos.fgos_dir().join("codex-version");
    fgos_process::test_support::install_script(&program, b"#!/bin/sh\necho 'codex-cli 0.161.0'\n");
    let versions = VersionSources {
        codex_program: program,
        ..no_versions()
    };
    let nudge = RecordingNudge::default();
    let go = |body: &str| {
        send(
            &fgos.record(),
            wake_req(&name, body),
            Wait::Try,
            T0,
            &limits(),
            &versions,
            &nudge,
        )
    };

    let first = go("one");
    let second = go("two");

    assert!(
        first
            .text
            .ends_with("Its idle session was nudged to read it now."),
        "{}",
        first.text
    );
    assert!(
        second
            .text
            .ends_with("An earlier nudge to it is still unread, so none was added."),
        "{}",
        second.text
    );
    assert_eq!(
        *nudge.0.lock().unwrap(),
        ["head-c"],
        "one nudge for two unread wakes"
    );
}

#[test]
fn a_wake_whose_recipient_version_is_unreadable_is_not_pushed_and_goes_to_the_typed_channel() {
    // The typed channel exists on Linux alone; elsewhere an unreadable version leaves no channel at all.
    let (refusal, asked) = if cfg!(target_os = "linux") {
        ("composer-not-empty", vec![NudgeChannel::Typed])
    } else {
        ("version-unreadable", Vec::new())
    };
    let fgos = TempFgos::new("verb-nudge-version");
    let name = with_codex_head(&fgos, "head-c");
    // Records nothing but the channel asked for, and refuses it.
    struct Refusing(std::sync::Mutex<Vec<NudgeChannel>>);
    impl Nudge for Refusing {
        fn nudge(
            &self,
            channel: NudgeChannel,
            _: &fgos_mailbox_core::WriterKey,
            _: &fgos_process::facts::Record,
        ) -> Result<(), String> {
            self.0.lock().unwrap().push(channel);
            Err("composer-not-empty".into())
        }
    }
    let nudge = Refusing(Default::default());

    let answer = send(
        &fgos.record(),
        wake_req(&name, "hi"),
        Wait::Try,
        T0,
        &limits(),
        &no_versions(),
        &nudge,
    );

    assert!(answer.recorded);
    assert!(
        answer
            .text
            .contains(&format!("could not be nudged ({refusal})")),
        "{}",
        answer.text
    );
    assert_eq!(*nudge.0.lock().unwrap(), asked);
}
