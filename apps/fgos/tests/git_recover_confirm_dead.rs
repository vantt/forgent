#![cfg(all(target_os = "linux", target_arch = "x86_64"))]
// `fgos git recover --confirm-writer-dead <id>` as a process: the owner's confirmation settles the unfinished Git
// operation of a writer Identity cannot prove dead, and is refused for a caller under an agent CLI and for the
// caller's own writer. The recovery itself (what is settled, what is kept, the wording) is owned by
// `packages/git/rust/tests/incidents.rs`; this file proves only the host's decision about who may confirm.
#![allow(dead_code)] // the shared fixture serves other test files too
include!("../../../packages/git/rust/tests/support/land.rs");

use serde_json::Value;
use std::process::Stdio;
use std::time::{Duration, Instant};

const DEAD_WRITER: &str = "forgotten-session";
const OWN_WRITER: &str = "owner-session";
const CONFIRM: &str = "--confirm-writer-dead";

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

/// A ScopedCommit that `writer` began and never finished.
fn interrupt_scoped_commit_as(f: &Fixture, id: &str, writer: &str) {
    use fgos_git::wal::*;
    let baseline = f.driver.preflight_commit(&f.repo, vec![], None).unwrap();
    let request = CommitRequest {
        writes: vec!["a".into()],
        message: "interrupted commit".into(),
    };
    let wal = Wal::open(&f.repo).unwrap();
    let kind = OperationKind::ScopedCommit(Box::new(ScopedCommitIntent {
        worktree: baseline.worktree.clone(),
        baseline: serde_json::to_string(&baseline).unwrap(),
        request: serde_json::to_string(&request).unwrap(),
        paths: vec!["a".into()].into(),
        tree: baseline.head.clone(),
        retired_cutover_grant: None,
    }));
    struct AnyAuthority;
    impl PublicationAuthority for AnyAuthority {
        fn validate_publication_borrow(&self, _i: &Intent) -> WalResult<()> {
            Ok(())
        }
    }
    let intent = Intent {
        request_digest: canonical_digest(&(&baseline, &request, writer)).unwrap(),
        kind,
        repo_identity: wal.repository_identity().into(),
        resource_set: vec![format!("worktree:{}", baseline.worktree)],
        authority_binding: baseline.authority.clone(),
        writer_identity: writer.into(),
        object_format: f.repo.object_format(),
        expected: Tip::Oid(baseline.head.clone()),
        next: Tip::Oid(baseline.head.clone()),
    };
    let Begin::Created(chain) = wal.begin(id, intent, &AnyAuthority).unwrap() else {
        panic!("wal begin failed");
    };
    let chain = wal.append(&chain, Phase::Prepared).unwrap();
    wal.append(
        &chain,
        Phase::TargetAttempt {
            prior_target_attempt: None,
            expected: chain.intent().expected.clone(),
            next: chain.intent().next.clone(),
        },
    )
    .unwrap();
}

/// `fgos git recover --json <extra>` as the writer `OWN_WRITER`; the answer's JSON and exit code.
struct Answer {
    json: Value,
    /// Everything the call printed (stdout and stderr), a refusal's text included.
    text: String,
    code: i32,
}

/// The environment of the owner's call: the state root of the fixture and the writer `OWN_WRITER`.
fn as_own_writer<'a>(command: &'a mut Command, f: &Fixture) -> &'a mut Command {
    command
        .current_dir(&f.main)
        .env("FGOS_STATE_ROOT", f.temp.join("state"))
        .env_remove("FGOS_STATE_HOME")
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_PARENT_WRITER_ID")
        .env_remove("FGOS_PIDNS_ANCHOR")
        .env("HOME", &f.temp)
        .env("FGOS_SESSION_ID", OWN_WRITER)
        .env_remove("CODEX_THREAD_ID")
        .env_remove("PI_SESSION_ID")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .stdin(Stdio::null())
}

fn parse(stdout: &[u8], stderr: &[u8], code: i32) -> Answer {
    let stdout = String::from_utf8_lossy(stdout).into_owned();
    let stderr = String::from_utf8_lossy(stderr).into_owned();
    let json = serde_json::from_str(stdout.trim()).unwrap_or(Value::Null);
    let text = format!("stdout:\n{stdout}\nstderr:\n{stderr}");
    Answer { json, text, code }
}

/// The call from a process no agent CLI is the ancestor of: it runs from a shell that exits at once, so the call is
/// re-parented away from this test's own ancestors, which may themselves be an agent CLI.
fn recover_as_owner(f: &Fixture, extra: &[&str]) -> Answer {
    let out = f.temp.join("owner.out");
    let err = f.temp.join("owner.err");
    let rc = f.temp.join("owner.rc");
    let _ = fs::remove_file(&out);
    let _ = fs::remove_file(&err);
    let _ = fs::remove_file(&rc);
    let script =
        r#"( sleep 1; "$@" > "$OUT" 2> "$ERR"; echo $? > "$RC" ) < /dev/null > /dev/null 2>&1 &"#;
    let mut shell = Command::new("sh");
    as_own_writer(&mut shell, f)
        .arg("-c")
        .arg(script)
        .arg("sh")
        .arg(fgos_bin())
        .args(["git", "recover", "--json"])
        .args(extra)
        .env("OUT", &out)
        .env("ERR", &err)
        .env("RC", &rc);
    assert!(shell.status().unwrap().success());
    let until = Instant::now() + Duration::from_secs(60);
    while !rc.exists() {
        assert!(Instant::now() < until, "the owner's call never finished");
        std::thread::sleep(Duration::from_millis(100));
    }
    let code = fs::read_to_string(&rc).unwrap().trim().parse().unwrap();
    parse(&fs::read(&out).unwrap(), &fs::read(&err).unwrap(), code)
}

/// The call from under a process the kernel names `claude`: a copy of the shell, which runs fgos as its child.
fn recover_under_agent(f: &Fixture, extra: &[&str]) -> Answer {
    let agent = f.temp.join("claude");
    // Written under another name and renamed into place, so the executed path was never opened for writing.
    let staging = f.temp.join("claude.tmp");
    fs::copy("/bin/sh", &staging).unwrap();
    fs::rename(&staging, &agent).unwrap();
    let mut shell = Command::new(&agent);
    as_own_writer(&mut shell, f)
        .arg("-c")
        .arg(r#""$@""#)
        .arg("claude")
        .arg(fgos_bin())
        .args(["git", "recover", "--json"])
        .args(extra);
    // A parallel test thread can fork while the copy's write handle is still open, so that child holds the file
    // writable and exec fails with ETXTBSY until the child execs; the file is ready, so retry briefly.
    let mut tries = 0;
    let out = loop {
        match shell.output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && tries < 20 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(50));
            }
            other => break other.unwrap(),
        }
    };
    parse(&out.stdout, &out.stderr, out.status.code().unwrap_or(-1))
}

fn kept_ids(answer: &Answer) -> Vec<String> {
    answer.json["data"]["kept"]
        .as_array()
        .map(|kept| {
            kept.iter()
                .map(|k| k["operationId"].as_str().unwrap().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_owner_naming_a_writer_dead_settles_what_plain_recover_keeps() {
    let f = Fixture::new();
    interrupt_scoped_commit_as(&f, "forgotten-commit", DEAD_WRITER);

    let plain = recover_as_owner(&f, &[]);
    assert_eq!(kept_ids(&plain), ["forgotten-commit"], "{}", plain.text);

    let confirmed = recover_as_owner(&f, &[CONFIRM, DEAD_WRITER]);
    assert_eq!(confirmed.code, 0, "{}", confirmed.text);
    assert!(kept_ids(&confirmed).is_empty(), "{}", confirmed.text);
    let message = confirmed.json["data"]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("missing data.message:\n{}", confirmed.text));
    assert!(
        message.contains(DEAD_WRITER) && message.contains(OWN_WRITER),
        "{message}\n{}",
        confirmed.text
    );
}

#[test]
fn a_caller_under_an_agent_cli_cannot_confirm_a_writer_dead() {
    let f = Fixture::new();
    interrupt_scoped_commit_as(&f, "forgotten-commit", DEAD_WRITER);

    let refused = recover_under_agent(&f, &[CONFIRM, DEAD_WRITER]);
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(
        refused
            .text
            .contains("only the owner confirms a dead writer"),
        "{}",
        refused.text
    );
    let after = recover_as_owner(&f, &[]);
    assert_eq!(kept_ids(&after), ["forgotten-commit"], "{}", after.text);
}

#[test]
fn nobody_confirms_the_callers_own_writer_dead() {
    let f = Fixture::new();
    interrupt_scoped_commit_as(&f, "own-commit", OWN_WRITER);

    let refused = recover_as_owner(&f, &[CONFIRM, OWN_WRITER]);
    assert_ne!(refused.code, 0, "{}", refused.text);
    assert!(refused.text.contains("own writer"), "{}", refused.text);
}

fn dead_runner_json() -> Value {
    let mut child = Command::new("sleep").arg("60").spawn().unwrap();
    let tuple = fgos_process::facts::identity_of(fgos_process::ProcId(child.id())).unwrap();
    let _ = child.kill();
    let _ = child.wait();
    tuple.to_record().to_json()
}

fn live_runner_json() -> (std::process::Child, Value) {
    let child = Command::new("sleep").arg("60").spawn().unwrap();
    let tuple = fgos_process::facts::identity_of(fgos_process::ProcId(child.id())).unwrap();
    (child, tuple.to_record().to_json())
}

fn add_check_worktree(main: &Path, path: &Path, rev: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let status = Command::new("git")
        .args(["-C"])
        .arg(main)
        .args(["worktree", "add", "-q", "--detach"])
        .arg(path)
        .arg(rev)
        .status()
        .unwrap();
    assert!(status.success(), "git worktree add failed");
}

fn write_release_ticket(main: &Path, role: &str, id: &str, value: &Value) -> PathBuf {
    let dir = main.join(".fgos/runtime/head-tickets").join(role);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{id}.json"));
    fs::write(&file, value.to_string()).unwrap();
    file
}

#[test]
fn git_recover_reaps_leftover_checkouts_and_settles_dead_tickets_leaving_live_untouched() {
    let f = Fixture::new();
    let tip = git(&f.main, &["rev-parse", "HEAD"]);
    let name = f.main.file_name().unwrap().to_string_lossy().into_owned();
    let worktrees = f.main.parent().unwrap().join(format!("{name}-worktrees"));

    // 1. Settled ticket with result.tip -> removed through worktree door.
    let settled_co = worktrees.join("release-check-chk-settled1");
    add_check_worktree(&f.main, &settled_co, &tip);
    write_release_ticket(
        &f.main,
        "lead-x",
        "settled1",
        &serde_json::json!({
            "id": "settled1",
            "verb": "release check",
            "state": "done",
            "startedAt": "2026-12-01T00:00:00.000Z",
            "endedAt": "2026-12-01T00:01:00.000Z",
            "result": {"green": true, "tip": tip, "checks": []}
        }),
    );

    // 2. Dead runner running ticket with checkout and no result -> settled runner-gone + removed via HEAD.
    let dead_co = worktrees.join("release-check-dead1");
    add_check_worktree(&f.main, &dead_co, &tip);
    let dead_ticket = write_release_ticket(
        &f.main,
        "secretary-miu",
        "dead1",
        &serde_json::json!({
            "id": "dead1",
            "verb": "release run",
            "state": "running",
            "runner": dead_runner_json(),
            "startedAt": "2026-12-01T00:00:00.000Z"
        }),
    );

    // 3. Dead runner running ticket without checkout -> settled runner-gone.
    let dead_no_co_ticket = write_release_ticket(
        &f.main,
        "lead-x",
        "dead-no-co",
        &serde_json::json!({
            "id": "dead-no-co",
            "verb": "release check",
            "state": "running",
            "runner": dead_runner_json(),
            "startedAt": "2026-12-01T00:00:00.000Z"
        }),
    );

    // 4. Live runner running ticket with checkout -> never touched.
    let (mut live_child, live_runner) = live_runner_json();
    let live_co = worktrees.join("release-check-chk-live1");
    add_check_worktree(&f.main, &live_co, &tip);
    let live_ticket = write_release_ticket(
        &f.main,
        "lead-live",
        "live1",
        &serde_json::json!({
            "id": "live1",
            "verb": "release check",
            "state": "running",
            "runner": live_runner,
            "startedAt": "2026-12-01T00:00:00.000Z"
        }),
    );

    // 5. Checkout with no readable ticket -> named in result and left alone.
    let unreadable_co = worktrees.join("release-check-chk-unreadable");
    add_check_worktree(&f.main, &unreadable_co, &tip);

    // 6. Checkout matched by two tickets across role folders -> named ambiguous, never removed, never settled.
    let ambig_co = worktrees.join("release-check-chk-ambig");
    add_check_worktree(&f.main, &ambig_co, &tip);
    let ambig_a = write_release_ticket(
        &f.main,
        "lead-a",
        "ambig",
        &serde_json::json!({
            "id": "ambig",
            "verb": "release check",
            "state": "running",
            "runner": dead_runner_json(),
            "startedAt": "2026-12-01T00:00:00.000Z"
        }),
    );
    let ambig_b = write_release_ticket(
        &f.main,
        "lead-b",
        "ambig",
        &serde_json::json!({
            "id": "ambig",
            "verb": "release check",
            "state": "running",
            "startedAt": "2026-12-01T00:00:00.000Z"
        }),
    );

    // 7. A dead running ticket recorded under a linked worktree of the project -> settled by the same reaper.
    let linked = f.main.parent().unwrap().join(format!("{name}-linked-wt"));
    add_check_worktree(&f.main, &linked, &tip);
    let linked_co = f
        .main
        .parent()
        .unwrap()
        .join(format!("{name}-linked-wt-worktrees"))
        .join("release-check-chk-linked-dead");
    add_check_worktree(&f.main, &linked_co, &tip);
    let linked_ticket = write_release_ticket(
        &linked,
        "lead-linked",
        "linked-dead",
        &serde_json::json!({
            "id": "linked-dead",
            "verb": "release check",
            "state": "running",
            "runner": dead_runner_json(),
            "startedAt": "2026-12-01T00:00:00.000Z"
        }),
    );

    let recovered = recover_as_owner(&f, &[]);
    assert_eq!(recovered.code, 0, "{}", recovered.text);

    assert!(!settled_co.exists(), "settled checkout must be removed");
    assert!(!dead_co.exists(), "dead runner checkout must be removed");
    assert!(
        !linked_co.exists(),
        "the checkout next to the linked worktree must be removed"
    );
    assert!(live_co.exists(), "live runner checkout must remain");
    assert!(
        unreadable_co.exists(),
        "unreadable ticket checkout must be left alone"
    );
    assert!(ambig_co.exists(), "ambiguous checkout must be left alone");

    let listing = git(&f.main, &["worktree", "list", "--porcelain"]);
    assert!(!listing.contains("release-check-chk-settled1"), "{listing}");
    assert!(!listing.contains("release-check-dead1"), "{listing}");
    assert!(listing.contains("release-check-chk-live1"), "{listing}");
    assert!(listing.contains("release-check-chk-ambig"), "{listing}");

    for file in [&dead_ticket, &dead_no_co_ticket, &ambig_a, &linked_ticket] {
        let val: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(val["state"], "failed", "{val}");
        assert_eq!(val["code"], "runner-gone", "{val}");
        assert!(val["endedAt"].as_str().is_some(), "{val}");
    }
    let live_val: Value = serde_json::from_str(&fs::read_to_string(&live_ticket).unwrap()).unwrap();
    assert_eq!(live_val["state"], "running", "{live_val}");
    let unjudged: Value = serde_json::from_str(&fs::read_to_string(&ambig_b).unwrap()).unwrap();
    assert_eq!(
        unjudged["state"], "running",
        "a ticket with no runner field must never settle: {unjudged}"
    );

    let reap = &recovered.json["data"]["releaseCheckouts"];
    let removed_arr = reap["removedCheckouts"].as_array().unwrap_or_else(|| {
        panic!(
            "missing data.releaseCheckouts.removedCheckouts:\n{}",
            recovered.text
        )
    });
    assert_eq!(removed_arr.len(), 3, "{reap}\n{}", recovered.text);
    let settled_arr = reap["settledTickets"].as_array().unwrap_or_else(|| {
        panic!(
            "missing data.releaseCheckouts.settledTickets:\n{}",
            recovered.text
        )
    });
    assert_eq!(settled_arr.len(), 4, "{reap}\n{}", recovered.text);
    let unreadable_arr = reap["unreadableTickets"].as_array().unwrap_or_else(|| {
        panic!(
            "missing data.releaseCheckouts.unreadableTickets:\n{}",
            recovered.text
        )
    });
    assert_eq!(unreadable_arr.len(), 1, "{reap}\n{}", recovered.text);
    let ambiguous_arr = reap["ambiguousTickets"].as_array().unwrap_or_else(|| {
        panic!(
            "missing data.releaseCheckouts.ambiguousTickets:\n{}",
            recovered.text
        )
    });
    assert_eq!(ambiguous_arr.len(), 1, "{reap}\n{}", recovered.text);
    let skipped_arr = reap["skippedTickets"].as_array().unwrap_or_else(|| {
        panic!(
            "missing data.releaseCheckouts.skippedTickets:\n{}",
            recovered.text
        )
    });
    assert_eq!(skipped_arr.len(), 1, "{reap}\n{}", recovered.text);
    assert_eq!(
        skipped_arr[0]["reason"], "the ticket has no runner field",
        "{reap}"
    );
    assert!(
        reap["errors"]
            .as_array()
            .unwrap_or_else(|| {
                panic!("missing data.releaseCheckouts.errors:\n{}", recovered.text)
            })
            .is_empty(),
        "{reap}\n{}",
        recovered.text
    );
    let message = recovered.json["data"]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("missing data.message:\n{}", recovered.text));
    assert!(
        message.contains("removed leftover release checkouts")
            && message.contains("settled dead release tickets")
            && message.contains("unreadable tickets")
            && message.contains("ambiguous tickets")
            && message.contains("release tickets left alone"),
        "{message}\n{}",
        recovered.text
    );

    let _ = live_child.kill();
    let _ = live_child.wait();
}
