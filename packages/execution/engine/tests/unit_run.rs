//! The unit run replays the vectors recorded from the Node modules it ports
//! (`packages/execution/contracts/unit-run/`, recorded by `test/golden-recorders/unit-run.recorder.mjs`), proves the
//! caller channel against the contract's event vectors (`contracts/admission-peer/`), and proves the decisions
//! Node's tests never pinned: a caller that dies or stalls fails the event closed, a recheck that is refused or
//! unanswered lets nothing commit, a stray unprefixed line is never read as a message.

mod common;

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use fgos_execution::admission::{Admission, CaseAdmission};
use fgos_execution_engine::unit_run::commit_subject::{subject_from, sync_subject};
use fgos_execution_engine::unit_run::consent::{recheck_write_consent, HeldAdmission};
use fgos_execution_engine::unit_run::partial_writes::{writes_since, WorktreeSnapshot};
use fgos_execution_engine::unit_run::peer::*;
use fgos_execution_engine::unit_run::run_unit_contract::{ErrorTag, RunUnitError};
use fgos_execution_engine::unit_run::sync::*;
use fgos_execution_engine::unit_run::verify::{
    answer_of_verify, classify, outcome_of_verify, run_verify, with_report, Ran, Verdict, Verified,
};
use fgos_host_runtime::verify_contract::read_report;
use serde_json::{json, Value};

fn load(dir: &str, name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../contracts")
        .join(dir)
        .join(name);
    serde_json::from_str(
        &std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
    )
    .unwrap()
}

fn vectors(name: &str) -> Value {
    load("unit-run", name)
}

// ---- recorded vectors -------------------------------------------------------------------------------------

#[test]
fn commit_subjects_match_what_node_made() {
    let v = vectors("commit-subject.json");
    for case in v["subjects"].as_array().unwrap() {
        let got = subject_from(
            case["summary"].as_str(),
            case["unitId"].as_str().unwrap(),
            case["objective"].as_str(),
        );
        assert_eq!(got, case["subject"].as_str().unwrap(), "{}", case["name"]);
    }
    for case in v["syncSubjects"].as_array().unwrap() {
        assert_eq!(
            sync_subject(case["ref"].as_str().unwrap()),
            case["subject"].as_str().unwrap()
        );
    }
}

#[test]
fn sync_decisions_match_what_node_made() {
    let v = vectors("sync.json");
    for case in v["effectiveWriteScope"].as_array().unwrap() {
        assert_eq!(
            json!(effective_write_scope(&case["unitRecord"])),
            case["scope"]
        );
    }
    for case in v["syncBrief"].as_array().unwrap() {
        assert_eq!(
            sync_brief(Some(&case["sync"]).filter(|s| !s.is_null())),
            case["brief"].as_str().unwrap()
        );
    }
    for case in v["syncSummary"].as_array().unwrap() {
        assert_eq!(
            sync_summary(Some(&case["sync"]).filter(|s| !s.is_null())).unwrap_or(Value::Null),
            case["summary"]
        );
    }
    for case in v["syncOnlyPass"].as_array().unwrap() {
        assert_eq!(sync_only_pass(&case["sync"]), case["result"]);
    }
    for case in v["syncOnlyNotOwed"].as_array().unwrap() {
        assert!(!owes_sync_only_pass(&case["unitRecord"]));
        assert_eq!(case["result"], Value::Null);
    }
}

fn verified_of(json: &Value) -> Verified {
    let infra = json["infrastructure"].as_str();
    Verified {
        verdict: match (json["verdict"].as_str(), infra) {
            (Some("pass"), _) => Verdict::Pass,
            (Some(_), _) => Verdict::Findings,
            (None, Some("timeout")) => Verdict::Infrastructure("timeout"),
            (None, _) => Verdict::Infrastructure("not-run"),
        },
        status: json["status"].as_i64().map(|s| s as i32),
        how: json["how"].as_str().unwrap().into(),
        tail: json["tail"].as_str().unwrap().into(),
        duration_ms: 1,
        output_digest: json["outputDigest"].as_str().unwrap().into(),
        tests_run: None,
    }
}

#[test]
fn verify_answers_match_what_node_made() {
    let v = vectors("verify.json");
    for case in v["cases"].as_array().unwrap() {
        let verified = verified_of(&case["verified"]);
        assert_eq!(
            outcome_of_verify(&verified),
            case["outcome"].as_str().unwrap()
        );
        assert_eq!(
            answer_of_verify(
                &verified,
                v["subject"].as_str().unwrap(),
                v["command"].as_str().unwrap()
            ),
            case["answer"]
        );
    }
}

// ---- verify and partial writes (against their definitions) -------------------------------------------------

#[test]
fn a_verify_run_proves_a_verdict_only_when_the_check_ran_to_an_end() {
    let dir = std::env::temp_dir();
    let pass = run_verify("exit 0", &[], &dir, Duration::from_secs(20));
    assert_eq!(pass.verdict, Verdict::Pass);
    assert!(pass.output_digest.starts_with("sha256:"));
    let findings = run_verify(
        if cfg!(windows) {
            "echo found& exit 3"
        } else {
            "echo found; exit 3"
        },
        &[],
        &dir,
        Duration::from_secs(20),
    );
    assert_eq!(
        (findings.verdict.clone(), findings.status),
        (Verdict::Findings, Some(3))
    );
    assert_eq!(findings.tail, "found");
    let timeout = run_verify(
        if cfg!(windows) {
            "ping -n 31 127.0.0.1 > nul"
        } else {
            "sleep 30"
        },
        &[],
        &dir,
        Duration::from_millis(200),
    );
    assert_eq!(timeout.verdict, Verdict::Infrastructure("timeout"));
    assert_eq!(timeout.how, "timed out after 200ms");
    assert_eq!(outcome_of_verify(&timeout), "execution-failure");
}

#[test]
fn a_verify_command_reports_its_test_count_and_zero_tests_is_never_green() {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-verify-report-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let report = dir.join("report");
    let contract = [(
        "FGOS_VERIFY_REPORT".to_owned(),
        report.to_string_lossy().into_owned(),
    )];
    let ran = |counts: &[&str]| {
        let _ = std::fs::remove_file(&report);
        let write: Vec<String> = counts
            .iter()
            .map(|line| {
                if cfg!(windows) {
                    format!("echo {line}>>\"%FGOS_VERIFY_REPORT%\"")
                } else {
                    format!("echo '{line}' >>\"$FGOS_VERIFY_REPORT\"")
                }
            })
            .collect();
        let command = if write.is_empty() {
            "exit 0".to_owned()
        } else {
            write.join("&& ")
        };
        let verified = run_verify(&command, &contract, &dir, Duration::from_secs(20));
        with_report(verified, read_report(&report))
    };

    let green = ran(&[r#"{"testsRun":0}"#, r#"{"testsRun":3}"#]);
    assert_eq!((green.verdict, green.tests_run), (Verdict::Pass, Some(3)));
    let silent = ran(&[]);
    assert_eq!((silent.verdict, silent.tests_run), (Verdict::Pass, None));
    let empty = ran(&[r#"{"testsRun":0}"#]);
    assert_eq!(empty.verdict, Verdict::Findings);
    assert_eq!(empty.how, "exited 0 but 0 tests ran, which proves nothing");
    assert_eq!(ran(&["three tests"]).verdict, Verdict::Findings);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_verify_command_never_sees_the_parent_tickets_progress_path_and_keeps_the_rest_of_the_environment(
) {
    std::env::set_var("FGOS_HEAD_TICKET_PROGRESS", "/tmp/parent.progress");
    std::env::set_var("FGOS_VERIFY_KEEPS_THIS", "kept");
    // `cmd` leaves an unset `%VAR%` as it is written, so the Windows command asks `defined` instead.
    let ran = run_verify(
        if cfg!(windows) {
            "if defined FGOS_HEAD_TICKET_PROGRESS (echo progress=[leaked]) else (echo progress=[] other=[%FGOS_VERIFY_KEEPS_THIS%])"
        } else {
            "echo \"progress=[$FGOS_HEAD_TICKET_PROGRESS] other=[$FGOS_VERIFY_KEEPS_THIS]\""
        },
        &[],
        &std::env::temp_dir(),
        Duration::from_secs(20),
    );
    std::env::remove_var("FGOS_HEAD_TICKET_PROGRESS");
    std::env::remove_var("FGOS_VERIFY_KEEPS_THIS");
    assert_eq!(ran.tail, "progress=[] other=[kept]");
}

#[test]
fn the_tested_tree_digest_is_the_one_the_workflow_computes_for_the_same_subject() {
    use fgos_execution_engine::unit_run::verify::tested_tree_digest;
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-tested-digest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src/a/sub")).unwrap();
    std::fs::create_dir_all(root.join("src/a/.fgos")).unwrap();
    std::fs::write(root.join("src/a/x.txt"), "one\n").unwrap();
    std::fs::write(root.join("src/a/sub/y.txt"), "two\n").unwrap();
    std::fs::write(root.join("src/a/.fgos/z"), "no").unwrap();
    let tree = |scope: &[&str]| {
        tested_tree_digest(
            &scope.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            &root,
        )
    };
    // Both values were produced by `digestSubject({ tree })` in src/workflow/ref-digests.mjs.
    assert_eq!(
        tree(&["src/a/**"]).as_deref(),
        Some("sha256:5716ba598c2b549dca93a037291b3602b9f35a6517482f1e0c76a86b22f591fd")
    );
    assert_eq!(
        tree(&["src/empty", "src/a/x.txt"]).as_deref(),
        Some("sha256:b2aec91ac79cc731b4b424c671a2f8552c42bca28203c50efb39753f4516a79e")
    );
    assert_eq!(tree(&[]), None, "no scope names no subject");
    assert_eq!(
        tree(&["src/*/x.txt"]),
        None,
        "a pattern in the middle names no single subject"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_verify_tail_keeps_the_last_twenty_lines_of_each_stream_within_its_byte_bound() {
    let tail = |stdout: String, stderr: String| {
        classify(
            &Ran {
                passed: false,
                status: Some(1),
                timed_out: false,
                stdout,
                stderr,
            },
            Some(5),
            1,
        )
        .tail
    };
    let numbered = |name: &str| (1..=30).map(|i| format!("{name}{i}\n")).collect::<String>();
    // A noisy stderr does not push out the failure names at the end of stdout.
    let both = tail(numbered("o"), numbered("e"));
    let lines: Vec<&str> = both.lines().collect();
    assert_eq!(lines.len(), 40);
    assert_eq!(
        (lines[0], lines[19], lines[20], lines[39]),
        ("o11", "o30", "e11", "e30")
    );
    let long = tail("é".repeat(10_000), String::new());
    assert!(long.len() <= 4096 && long.ends_with('é'));
}

fn snapshot(head: &str, files: &[(&str, Option<&str>)]) -> WorktreeSnapshot {
    WorktreeSnapshot {
        head: Some(head.into()),
        files: files
            .iter()
            .map(|(p, t)| ((*p).to_string(), t.map(str::to_string)))
            .collect(),
    }
}

#[test]
fn writes_since_names_changed_paths_and_a_moved_head() {
    let before = snapshot("h1", &[("a", Some("1")), ("b", Some("2")), ("c", None)]);
    let same = writes_since(&before, &before);
    assert!(same.paths.is_empty() && !same.head_moved);
    let now = snapshot(
        "h2",
        &[("a", Some("1")), ("b", Some("3")), ("d", Some("4"))],
    );
    let since = writes_since(&before, &now);
    // b changed content; c is dirty in one snapshot only; d is new.
    assert_eq!(since.paths, ["b", "c", "d"]);
    assert!(since.head_moved);
}

// ---- the caller channel --------------------------------------------------------------------------------------

type Shared = Arc<(Mutex<(VecDeque<u8>, bool)>, Condvar)>;

struct PipeReader(Shared);
struct PipeWriter(Shared);

fn pipe() -> (PipeReader, PipeWriter) {
    let shared: Shared = Arc::new((Mutex::new((VecDeque::new(), false)), Condvar::new()));
    (PipeReader(shared.clone()), PipeWriter(shared))
}

impl Read for PipeReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let (lock, cv) = &*self.0;
        let mut state = lock.lock().unwrap();
        while state.0.is_empty() && !state.1 {
            state = cv.wait(state).unwrap();
        }
        let n = out.len().min(state.0.len());
        for slot in out.iter_mut().take(n) {
            *slot = state.0.pop_front().unwrap();
        }
        Ok(n)
    }
}

impl Write for PipeWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let (lock, cv) = &*self.0;
        lock.lock().unwrap().0.extend(bytes);
        cv.notify_all();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for PipeWriter {
    fn drop(&mut self) {
        let (lock, cv) = &*self.0;
        lock.lock().unwrap().1 = true;
        cv.notify_all();
    }
}

/// The peer's end: reads requests, writes answers.
struct Peer {
    requests: BufReader<PipeReader>,
    out: PipeWriter,
}

impl Peer {
    fn request(&mut self) -> Value {
        loop {
            let mut line = String::new();
            assert!(
                self.requests.read_line(&mut line).unwrap() > 0,
                "the client closed before asking"
            );
            if let Some(message) = parse_line(&line) {
                return message;
            }
        }
    }
    fn raw(&mut self, text: &str) {
        self.out.write_all(text.as_bytes()).unwrap();
    }
    fn send(&mut self, message: &Value) {
        self.raw(&frame_line(message));
    }
    fn answer(&mut self, request: &Value, result: Value) {
        self.send(&json!({ "protocol": PROTOCOL, "id": request["id"], "result": result }));
    }
}

fn with_peer(
    deadline: Duration,
    script: impl FnOnce(Peer) + Send + 'static,
) -> (PeerChannel, thread::JoinHandle<()>) {
    let (client_in, peer_out) = pipe();
    let (peer_in, client_out) = pipe();
    let channel = PeerChannel::with_deadline(BufReader::new(client_in), client_out, deadline);
    let handle = thread::spawn(move || {
        script(Peer {
            requests: BufReader::new(peer_in),
            out: peer_out,
        })
    });
    (channel, handle)
}

const LONG: Duration = Duration::from_secs(20);
const ACK: fn() -> Value = || json!({ "acknowledged": true });

#[test]
fn every_event_vector_of_the_contract_is_framed_as_the_contract_says() {
    let contract = load("admission-peer", "admission-peer.v1.json");
    let list = contract["eventVectors"].as_array().unwrap().clone();
    let script_list = list.clone();
    let (channel, peer) = with_peer(LONG, move |mut p| {
        for v in &script_list {
            let request = p.request();
            assert_eq!(request["protocol"], PROTOCOL, "{}", v["name"]);
            assert_eq!(request["op"], OP_EVENT, "{}", v["name"]);
            assert_eq!(request["payload"]["event"], v["event"], "{}", v["name"]);
            assert_eq!(request["payload"]["data"], v["data"], "{}", v["name"]);
            p.answer(&request, ACK());
        }
    });
    for v in &list {
        let data = &v["data"];
        let text = |key: &str| data[key].as_str().unwrap().to_string();
        match v["event"].as_str().unwrap() {
            EVENT_UNIT_RUN_CREATED => channel.unit_run_created(&text("unitRunId")).unwrap(),
            EVENT_CASE_ADMITTED => channel
                .case_admitted(&text("caseId"), &text("reservationId"))
                .unwrap(),
            other => panic!("unknown event {other}"),
        }
    }
    peer.join().unwrap();
}

#[test]
fn an_event_the_caller_does_not_acknowledge_is_malformed() {
    let (channel, peer) = with_peer(LONG, |mut p| {
        let request = p.request();
        p.answer(&request, json!({ "acknowledged": false }));
    });
    assert!(matches!(
        channel.unit_run_created("unit-run-2"),
        Err(PeerError::Malformed(_))
    ));
    peer.join().unwrap();
}

#[test]
fn a_stray_unprefixed_line_is_never_read_as_a_message() {
    let (channel, peer) = with_peer(LONG, |mut p| {
        let request = p.request();
        // Stray output that looks like an answer, then the real one.
        p.raw(&format!(
            "{}\n",
            json!({ "protocol": 1, "id": request["id"], "result": { "acknowledged": false } })
        ));
        p.raw("warning: something printed to stdout\n");
        p.answer(&request, ACK());
    });
    channel.unit_run_created("unit-run-1").unwrap();
    peer.join().unwrap();
}

#[test]
fn a_caller_that_dies_mid_run_fails_the_event_closed() {
    let (channel, peer) = with_peer(LONG, |mut p| {
        let _ = p.request();
        // Dropped without answering: the channel closes.
    });
    let error = channel.case_admitted("case-1", "res-1").unwrap_err();
    assert!(matches!(error, PeerError::Closed { .. }), "{error}");
    peer.join().unwrap();
}

/// An in-process case admission port whose only answer is the recheck it was given.
struct RecheckPort(Result<fgos_execution::admission::Recheck, String>);

impl CaseAdmission for RecheckPort {
    type Error = PeerError;
    fn resolve_binding(&self, _: &Value) -> Result<Value, PeerError> {
        unreachable!()
    }
    fn admit(&self, _: &Value) -> Result<Admission, PeerError> {
        unreachable!()
    }
    fn recheck_effect(
        &self,
        _: &str,
        _: &str,
        paths: &[String],
    ) -> Result<fgos_execution::admission::Recheck, PeerError> {
        assert_eq!(paths, ["src/a.rs".to_string()]);
        self.0.clone().map_err(PeerError::Malformed)
    }
    fn settle(&self, _: &str, _: &Value) -> Result<(), PeerError> {
        unreachable!()
    }
    fn activity_unit_of(&self, _: &str, _: &str, _: &str) -> Result<Option<Value>, PeerError> {
        unreachable!()
    }
    fn confined_write_refusal(
        &self,
        _: &str,
        _: Option<&str>,
    ) -> Result<Option<String>, PeerError> {
        unreachable!()
    }
}

/// An in-process case admission port that admits a writing run, checks the paths it wrote, then fails every
/// later call, as a port whose ledger became unreadable mid-run does. It records the operations asked.
#[derive(Default)]
struct DyingPort {
    asked: Mutex<Vec<&'static str>>,
}

impl CaseAdmission for DyingPort {
    type Error = PeerError;
    fn resolve_binding(&self, _: &Value) -> Result<Value, PeerError> {
        unreachable!()
    }
    fn admit(&self, proposal: &Value) -> Result<Admission, PeerError> {
        self.asked.lock().unwrap().push("admit");
        assert_eq!(proposal["writes"], json!(["b.txt"]));
        Ok(Admission::Admitted {
            reservation_id: "res-1".into(),
            case_id: "case-1".into(),
            seat_launch_ceiling: None,
        })
    }
    fn recheck_effect(
        &self,
        _: &str,
        _: &str,
        paths: &[String],
    ) -> Result<fgos_execution::admission::Recheck, PeerError> {
        self.asked.lock().unwrap().push("recheckEffect");
        assert_eq!(paths, ["b.txt".to_string(), "stray.txt".to_string()]);
        Err(PeerError::Closed {
            op: "recheckEffect".into(),
        })
    }
    fn settle(&self, _: &str, _: &Value) -> Result<(), PeerError> {
        Err(PeerError::Closed {
            op: "settle".into(),
        })
    }
    fn activity_unit_of(&self, _: &str, _: &str, _: &str) -> Result<Option<Value>, PeerError> {
        unreachable!()
    }
    fn confined_write_refusal(
        &self,
        _: &str,
        _: Option<&str>,
    ) -> Result<Option<String>, PeerError> {
        unreachable!()
    }
}

#[test]
fn nothing_commits_when_the_recheck_is_refused_or_unanswered() {
    use fgos_execution::admission::Recheck;
    let committed = std::cell::Cell::new(0);
    let commit_unless_refused = |port: &RecheckPort| -> Result<Option<String>, PeerError> {
        let held = HeldAdmission {
            port,
            case_id: "case-1",
            reservation_id: "res-1",
        };
        match recheck_write_consent(Some(&held), &["src/a.rs".to_string()])? {
            Some(refusal) => Ok(Some(refusal.reason)),
            None => {
                committed.set(committed.get() + 1);
                Ok(None)
            }
        }
    };
    // Refused: the port says the reservation is no longer live.
    let refused = RecheckPort(Ok(Recheck::Refused {
        code: "reservation-not-live".into(),
        condition: "gone".into(),
    }));
    assert_eq!(
        commit_unless_refused(&refused).unwrap().as_deref(),
        Some("reservation-not-live")
    );
    // Unanswered: the port fails.
    assert!(commit_unless_refused(&RecheckPort(Err("gone".into()))).is_err());
    assert_eq!(
        committed.get(),
        0,
        "a commit ran after consent was refused or could not be checked"
    );
    // Held: the commit runs.
    assert_eq!(
        commit_unless_refused(&RecheckPort(Ok(Recheck::Ok))).unwrap(),
        None
    );
    assert_eq!(committed.get(), 1);
    // No admission: nothing to ask.
    assert_eq!(
        recheck_write_consent::<RecheckPort>(None, &[]).unwrap(),
        None
    );
}

#[test]
fn a_slow_caller_hits_the_deadline_and_its_late_answer_is_not_the_next_answer() {
    let (channel, peer) = with_peer(Duration::from_millis(300), |mut p| {
        let slow = p.request();
        thread::sleep(Duration::from_millis(600));
        p.answer(&slow, json!({ "acknowledged": false }));
        let next = p.request();
        p.answer(&next, ACK());
    });
    assert!(matches!(
        channel.unit_run_created("unit-run-1"),
        Err(PeerError::Deadline { .. })
    ));
    thread::sleep(Duration::from_millis(500));
    // The late answer of the first event is skipped by its id.
    channel.unit_run_created("unit-run-1").unwrap();
    peer.join().unwrap();
}

#[test]
fn a_caller_of_another_protocol_number_is_refused_by_name() {
    let (channel, peer) = with_peer(LONG, |mut p| {
        let request = p.request();
        p.send(&json!({ "protocol": 2, "id": request["id"], "result": {} }));
    });
    let error = channel.unit_run_created("unit-run-1").unwrap_err();
    assert_eq!(error, PeerError::HostVersionMismatch { got: Some(2) });
    assert_eq!(error.code(), "host-version-mismatch");
    peer.join().unwrap();
}

#[test]
fn an_error_answer_of_the_caller_is_a_remote_error() {
    let (channel, peer) = with_peer(LONG, |mut p| {
        let request = p.request();
        p.send(&json!({ "protocol": PROTOCOL, "id": request["id"], "error": { "code": "unknown-event", "message": "no such event" } }));
    });
    let error = channel.case_admitted("case-1", "res-1").unwrap_err();
    assert_eq!(
        error,
        PeerError::Remote {
            code: "unknown-event".into(),
            message: "no such event".into()
        }
    );
    peer.join().unwrap();
}

#[test]
fn both_sides_writing_at_once_never_deadlock() {
    // The caller sends far more than a pipe buffer holds before it reads the event.
    let (channel, peer) = with_peer(LONG, |mut p| {
        for _ in 0..2000 {
            p.raw(&format!("{}\n", "stray ".repeat(100)));
        }
        let request = p.request();
        p.answer(&request, ACK());
    });
    channel.unit_run_created("unit-run-1").unwrap();
    peer.join().unwrap();
}

// ---- the run-unit result -----------------------------------------------------------------------------------

#[test]
fn every_error_vector_of_the_run_unit_contract_survives_the_round_trip() {
    let contract = load("unit-run", "run-unit.v1.json");
    for v in contract["vectors"].as_array().unwrap() {
        let wire = json!({ "contract": { "id": "run-unit-result", "version": 1 }, "ok": false, "error": v["error"] });
        let error = RunUnitError::from_json(&wire).unwrap_or_else(|| panic!("{}", v["name"]));
        assert_eq!(
            ErrorTag::parse(v["error"]["tag"].as_str().unwrap()),
            Some(error.tag)
        );
        assert_eq!(error.to_json(), wire, "{}", v["name"]);
    }
    let options = contract["request"]["options"].as_array().unwrap();
    assert_eq!(
        options.len(),
        fgos_execution_engine::unit_run::run_unit_contract::REQUEST_OPTIONS.len()
    );
}

#[test]
fn a_holder_lock_failure_of_the_run_supervisor_keeps_its_class_and_a_refusal_stays_a_dispatch_error(
) {
    use fgos_run_supervisor::controller::error::DispatchError;
    let lock = RunUnitError::dispatch(
        &DispatchError::holder_lock("lock-driver-unavailable", "dispatch-cwd: no driver")
            .with("reason", json!("no-driver")),
    );
    assert_eq!(lock.tag, ErrorTag::HolderLockError);
    assert_eq!(lock.code.as_deref(), Some("lock-driver-unavailable"));
    assert_eq!(
        lock.message,
        "holder-lock (lock-driver-unavailable): dispatch-cwd: no driver"
    );
    assert_eq!(
        lock.fields,
        json!({ "reason": "no-driver" })
            .as_object()
            .cloned()
            .unwrap()
    );
    let refusal = RunUnitError::dispatch(&DispatchError::new("dispatch-in-flight", "held"));
    assert_eq!(refusal.tag, ErrorTag::Error);
    assert_eq!(refusal.fields["name"], json!("DispatchError"));
}

// ---- the Git-backed commit and sync, over a real repository and a linked worktree ----------------------------

#[cfg(target_os = "linux")]
mod git_backed {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};

    use fgos_execution_engine::unit_run::git_port::*;
    use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
    use fgos_holder_lock::{acquire, Acquire, Handle, Mode, Resource, Wait};
    use serde_json::{json, Value};

    static SERIAL: AtomicU64 = AtomicU64::new(0);

    fn git(root: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    struct Fixture {
        temp: PathBuf,
        main: PathBuf,
        tree: PathBuf,
        driver: GitDriver,
        repo: RepoHandle,
        lease: Option<Handle>,
    }

    impl Fixture {
        fn new() -> Self {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            let temp = fgos_process::test_support::temp_dir().join(format!(
                "fgos-p18-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&temp).unwrap();
            fs::set_permissions(&temp, fs::Permissions::from_mode(0o700)).unwrap();
            let main = temp.join("repo");
            fs::create_dir(&main).unwrap();
            git(&main, &["init", "-q", "--initial-branch=trunk"]);
            git(&main, &["config", "user.name", "Fixture"]);
            git(&main, &["config", "user.email", "fixture@example.invalid"]);
            fs::write(main.join("a"), "base\n").unwrap();
            git(&main, &["add", "."]);
            git(&main, &["commit", "-qm", "base"]);
            let tree = temp.join("producer");
            git(
                &main,
                &["worktree", "add", "-qb", "producer", tree.to_str().unwrap()],
            );
            let fence = main.join(".fgos/locks/activation.lock");
            fs::create_dir_all(&fence).unwrap();
            fs::write(
                fence.join("TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            let m = fs::metadata(&tree).unwrap();
            let birth = m
                .created()
                .unwrap()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let key = format!("dispatch-cwd--{}-{}-{}.lock", m.dev(), m.ino(), birth);
            let lease = match acquire(
                &Resource::new("dispatch-cwd", main.join(".fgos/locks").join(key)),
                Mode::Ex,
                Wait::Ms(100),
                5000,
            ) {
                Acquire::Acquired(h) => h,
                other => panic!("{other:?}"),
            };
            let driver = GitDriver::new(&temp).unwrap();
            let repo = match driver.resolve_repo(&tree, &main).unwrap() {
                ResolveRepo::Repository(r) => r,
                _ => panic!("not a repository"),
            };
            Self {
                temp,
                main,
                tree,
                driver,
                repo,
                lease: Some(lease),
            }
        }

        fn unit(&self) -> UnitGit<'_> {
            UnitGit {
                driver: &self.driver,
                repo: &self.repo,
                custody: self.lease.as_ref(),
                writer: "fixture",
            }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            drop(self.lease.take());
            let _ = fs::remove_dir_all(&self.temp);
        }
    }

    fn scope(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|p| (*p).to_owned()).collect()
    }

    fn args<'a>(
        scope: &'a [String],
        baseline: Option<&'a fgos_git::CommitBaseline>,
        id: &'a str,
    ) -> CommitArgs<'a> {
        CommitArgs {
            unit_id: "u1",
            summary: Some("feat(x): add the thing\n\ndetails"),
            objective: None,
            scope,
            baseline,
            changed_files: Some(&[]),
            exclude_paths: &[],
            needs_writes: None,
            operation_id: id,
            resume: None,
        }
    }

    fn clear(f: &Fixture, scope: &[String]) -> fgos_git::CommitBaseline {
        match f.unit().preflight(scope, None).unwrap() {
            Preflight::Clear { baseline, .. } => baseline,
            Preflight::Foreign { .. } => panic!("foreign"),
        }
    }

    #[test]
    fn a_round_commits_only_the_declared_writes_and_leaves_the_rest() {
        let f = Fixture::new();
        let scope = scope(&["src/**"]);
        let baseline = clear(&f, &scope);
        fs::create_dir(f.tree.join("src")).unwrap();
        fs::write(f.tree.join("src/new.txt"), "in\n").unwrap();
        fs::write(f.tree.join("stray.txt"), "out\n").unwrap();
        let mut prepared = Vec::new();
        let out =
            f.unit()
                .commit_unit_work(&args(&scope, Some(&baseline), "op-commit-1"), &mut |p| {
                    prepared.push(p.clone());
                    Ok(())
                });
        assert_eq!(out["status"], "committed", "{out}");
        assert_eq!(out["subject"], "feat(x): add the thing");
        assert_eq!(out["files"], json!(["src/new.txt"]));
        assert_eq!(
            prepared.len(),
            1,
            "the operation is recorded before it runs"
        );
        assert_eq!(prepared[0].expected_paths, vec!["src/new.txt".to_string()]);
        assert!(
            f.tree.join("stray.txt").exists(),
            "a file outside the scope is left as it was"
        );
        assert_eq!(
            git(&f.tree, &["log", "-1", "--format=%s"]),
            "feat(x): add the thing"
        );
        assert!(f
            .unit()
            .commit_on_branch(out["sha"].as_str().unwrap())
            .unwrap());
    }

    fn pinned_commit(
        f: &Fixture,
        baseline: &fgos_git::CommitBaseline,
        pin: &(String, String),
        id: &str,
    ) -> Result<fgos_git::CommitResult, fgos_git::OperationError> {
        let held = vec![fgos_holder_lock::BorrowedHandle::new(f.lease.as_ref().unwrap()).unwrap()];
        f.driver.scoped_commit_pinned(
            &f.repo,
            held,
            &baseline.released(std::slice::from_ref(pin)),
            &fgos_git::CommitRequest {
                writes: scope(&["b.txt"]),
                message: "feat(x): finish b".into(),
            },
            "fixture",
            id,
            &fgos_git::wal::OsFileSystem,
            std::slice::from_ref(pin),
        )
    }

    fn sha(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(bytes))
    }

    #[test]
    fn a_write_between_release_and_staging_is_refused_before_any_commit_is_written() {
        let f = Fixture::new();
        fs::write(f.tree.join("b.txt"), "inherited\n").unwrap();
        let baseline = clear(&f, &scope(&["b.txt"]));
        assert_eq!(baseline.dirty.len(), 1, "b.txt was dirty before the run");
        let head = git(&f.tree, &["rev-parse", "HEAD"]);
        // Settlement judged "judged\n"; the file holds other bytes by the time the commit stages it.
        fs::write(f.tree.join("b.txt"), "written after settle\n").unwrap();
        let pin = ("b.txt".to_string(), sha(b"judged\n"));
        let error = pinned_commit(&f, &baseline, &pin, "op-pin-1").unwrap_err();
        assert_eq!(error.cause, "pre-existing-dirt-changed-after-settle");
        assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), head, "no commit");
        assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "");
        assert_eq!(
            fs::read_to_string(f.tree.join("b.txt")).unwrap(),
            "written after settle\n",
            "the file is left as it was"
        );
    }

    #[test]
    fn a_pinned_file_that_still_holds_the_judged_bytes_is_committed() {
        let f = Fixture::new();
        fs::write(f.tree.join("b.txt"), "inherited\n").unwrap();
        let baseline = clear(&f, &scope(&["b.txt"]));
        fs::write(f.tree.join("b.txt"), "judged\n").unwrap();
        let pin = ("b.txt".to_string(), sha(b"judged\n"));
        let done = pinned_commit(&f, &baseline, &pin, "op-pin-2").unwrap();
        assert_eq!(done.files, vec!["b.txt".to_string()]);
        assert_eq!(git(&f.tree, &["show", "HEAD:b.txt"]), "judged");
    }

    #[test]
    fn a_resumed_commit_already_applied_is_recovered_without_reading_the_pin() {
        let f = Fixture::new();
        fs::write(f.tree.join("b.txt"), "inherited\n").unwrap();
        let baseline = clear(&f, &scope(&["b.txt"]));
        fs::write(f.tree.join("b.txt"), "judged\n").unwrap();
        let pin = ("b.txt".to_string(), sha(b"judged\n"));
        let first = pinned_commit(&f, &baseline, &pin, "op-pin-3").unwrap();
        // The file moves on after the commit landed; replaying the same operation must still answer the commit.
        fs::write(f.tree.join("b.txt"), "edited later\n").unwrap();
        let again = pinned_commit(&f, &baseline, &pin, "op-pin-3").unwrap();
        assert_eq!(again.oid, first.oid);
    }

    #[test]
    fn a_round_that_changed_nothing_in_scope_is_no_changes() {
        let f = Fixture::new();
        let scope = scope(&["src/**"]);
        let baseline = clear(&f, &scope);
        let out = f
            .unit()
            .commit_unit_work(&args(&scope, Some(&baseline), "op-commit-2"), &mut |_| {
                Ok(())
            });
        assert_eq!(out["status"], "no-changes", "{out}");
    }

    #[test]
    fn a_commit_without_its_baseline_is_refused_by_name() {
        let f = Fixture::new();
        let scope = scope(&["src/**"]);
        let out = f
            .unit()
            .commit_unit_work(&args(&scope, None, "op-commit-3"), &mut |_| Ok(()));
        assert_eq!(out["status"], "failed");
        assert_eq!(out["reason"], "baseline-required");
    }

    #[test]
    fn staged_changes_the_run_did_not_make_refuse_the_preflight_and_the_commit() {
        let f = Fixture::new();
        fs::write(f.tree.join("other.txt"), "x\n").unwrap();
        git(&f.tree, &["add", "other.txt"]);
        let scope = scope(&["src/**"]);
        match f.unit().preflight(&scope, None).unwrap() {
            Preflight::Foreign { staged, merge_head } => {
                assert_eq!(staged, vec!["other.txt".to_string()]);
                assert!(merge_head.is_none());
            }
            Preflight::Clear { .. } => panic!("the foreign index must be named"),
        }
    }

    #[test]
    fn the_sync_merge_of_a_moved_base_commits_and_a_current_base_is_up_to_date() {
        let f = Fixture::new();
        let main_head = f.unit().resolve_sync_base("trunk").unwrap().unwrap();
        let first = f.unit().start_sync_merge("trunk", &main_head, "op-sync-1");
        assert_eq!(first["status"], "up-to-date", "{first}");

        fs::write(f.main.join("b"), "more\n").unwrap();
        git(&f.main, &["add", "b"]);
        git(&f.main, &["commit", "-qm", "more"]);
        let moved = f.unit().resolve_sync_base("trunk").unwrap().unwrap();
        assert_ne!(moved, main_head);
        let merged = f.unit().start_sync_merge("trunk", &moved, "op-sync-2");
        assert_eq!(merged["status"], "merged", "{merged}");
        assert_eq!(merged["commit"]["subject"], "chore(sync): merge trunk");
        assert!(f.tree.join("b").exists());
        assert!(f.unit().commit_on_branch(&moved).unwrap());
    }

    #[test]
    fn a_conflicting_sync_merge_stays_open_for_the_worker_and_finishes_when_resolved() {
        let f = Fixture::new();
        fs::write(f.tree.join("a"), "from the branch\n").unwrap();
        git(&f.tree, &["commit", "-qam", "branch edit"]);
        fs::write(f.main.join("a"), "from trunk\n").unwrap();
        git(&f.main, &["commit", "-qam", "trunk edit"]);
        let moved = f.unit().resolve_sync_base("trunk").unwrap().unwrap();
        let started = f.unit().start_sync_merge("trunk", &moved, "op-sync-3");
        assert_eq!(started["status"], "conflicted", "{started}");
        assert_eq!(started["conflicts"], json!(["a"]));
        let state = f.unit().sync_merge_state("op-sync-3").unwrap();
        assert_eq!(state["state"], "in-progress");

        fs::write(f.tree.join("a"), "resolved\n").unwrap();
        git(&f.tree, &["add", "a"]);
        let finished = f.unit().finish_sync_merge(&started);
        assert_eq!(finished["status"], "committed", "{finished}");
        assert_eq!(finished["subject"], "chore(sync): merge trunk");
        assert!(f.unit().commit_on_branch(&moved).unwrap());
    }

    #[test]
    fn deleting_a_modify_delete_conflict_lets_the_sync_merge_commit_the_deletion() {
        let f = Fixture::new();
        fs::write(f.tree.join("a"), "from the branch\n").unwrap();
        git(&f.tree, &["commit", "-qam", "branch edit"]);
        git(&f.main, &["rm", "-q", "a"]);
        git(&f.main, &["commit", "-qm", "trunk removes a"]);
        let moved = f.unit().resolve_sync_base("trunk").unwrap().unwrap();
        let started = f.unit().start_sync_merge("trunk", &moved, "op-sync-4");
        assert_eq!(started["conflicts"], json!(["a"]), "{started}");

        // The launch baseline of the worker's seat, with the merge open.
        let scope = vec!["a".to_string()];
        let baseline = match f.unit().preflight(&scope, Some("op-sync-4")).unwrap() {
            Preflight::Clear { baseline, .. } => baseline,
            Preflight::Foreign { .. } => panic!("foreign"),
        };
        fs::remove_file(f.tree.join("a")).unwrap();
        let finished = f.unit().finish_sync_merge(&started);
        assert_eq!(finished["status"], "committed", "{finished}");
        assert_eq!(git(&f.tree, &["ls-tree", "--name-only", "HEAD", "a"]), "");
        assert_eq!(git(&f.tree, &["status", "--porcelain", "a"]), "");

        // The round's own commit then runs with the deletion pinned as judged, and has nothing left to add.
        let mut baseline = serde_json::to_value(&baseline).unwrap();
        baseline["head"] = finished["sha"].clone();
        let baseline = serde_json::from_value(baseline).unwrap();
        let round = f.unit().commit_unit_work_pinned(
            &args(&scope, Some(&baseline), "op-round-4"),
            &[("a".to_string(), String::new())],
            &mut |_| Ok(()),
        );
        assert_eq!(round["status"], "no-changes", "{round}");
    }

    #[test]
    fn a_merge_that_never_started_is_not_in_progress() {
        let f = Fixture::new();
        let err: Value = match f.unit().sync_merge_state("never-started") {
            Ok(v) => v,
            Err(e) => json!({ "state": "error", "cause": e.cause }),
        };
        assert_ne!(err["state"], "in-progress", "{err}");
    }
}

#[test]
fn a_worktree_that_does_not_exist_has_no_key_and_no_custody_holder() {
    use fgos_execution_engine::unit_run::custody::{custody_held, worktree_key};
    let here = std::env::temp_dir();
    assert!(worktree_key(&here).is_some());
    let gone = here.join("fgos-p18-no-such-worktree");
    assert!(worktree_key(&gone).is_none());
    assert!(!custody_held(&here.join("fgos-p18-no-fgos-dir"), &gone));
}

// ---- the run loop: the decisions recorded from run.mjs, unit-run-start.mjs and unit-run-history.mjs -----------

mod run_loop_vectors {
    use std::path::Path;

    use fgos_execution::admission::{Admission, CaseAdmission, Recheck};
    use fgos_execution_engine::accounts::rotation::Rotation;
    use fgos_execution_engine::unit_run::history::{outcome_of_run_result, read_unit_run_history};
    use fgos_execution_engine::unit_run::provider_limit::{answer_provider_limit, LimitAsk};
    use fgos_execution_engine::unit_run::record::{
        publish_unit_record, read_unit_record, record_bytes,
    };
    use fgos_execution_engine::unit_run::run::{
        failed_unit_facts, infrastructure_reason_of, refused_seats_of, scope_rule,
    };
    use fgos_execution_engine::unit_run::run_unit_contract::{ErrorTag, RunUnitError};
    use fgos_execution_engine::unit_run::start::*;
    use serde_json::{json, Value};

    fn v() -> Value {
        super::vectors("run-loop.json")
    }

    fn corpus() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/corpus")
    }

    /// A value the recorder wrote as `"<absent>"` is a missing option.
    fn given(value: &Value) -> Option<&Value> {
        (value != "<absent>").then_some(value)
    }

    /// What a check returned or threw, in the recorder's shape.
    fn answer_of(result: Result<Value, RunUnitError>) -> Value {
        match result {
            Ok(value) => json!({ "ok": true, "value": value }),
            Err(e) => {
                let mut error = json!({ "name": e.tag.as_str(), "code": e.code, "phase": e.phase, "message": e.message });
                if let Some(refusal) = e.refusal {
                    error["refusal"] = refusal;
                }
                json!({ "ok": false, "error": error })
            }
        }
    }

    #[test]
    fn answers_to_a_provider_limit_match_what_node_made() {
        for case in v()["providerLimit"].as_array().unwrap() {
            let attempts = case["attempts"].as_array().unwrap();
            let rotation = case.get("rotation").map(|r| Rotation {
                pool: r["pool"].as_str().unwrap().into(),
                total: r["total"].as_u64().unwrap() as usize,
                healthy: r["healthy"].as_u64().unwrap() as usize,
            });
            let got = answer_provider_limit(&LimitAsk {
                result: &case["result"],
                bound: &case["bound"],
                attempts,
                attempt_no: case["attemptNo"].as_u64().unwrap() as usize,
                brief_not_delivered: case["briefNotDelivered"] == json!(true),
                not_started: case["notStarted"] == json!(true),
                ended_without_report: case["endedWithoutReport"] == json!(true),
                pool_full: case["poolFull"] == json!(true),
                rotation: rotation.as_ref(),
                changed: case.get("changed"),
            });
            assert_eq!(got, case["answer"], "{}", case["name"]);
        }
    }

    /// Rows the Node recorder never had: the answers added for a full machine lane pool and for a started seat
    /// that ended without a report. Each row is one decision of `answer_provider_limit`.
    #[test]
    fn a_full_lane_pool_stops_and_a_seat_ended_without_report_walks_to_the_next_candidate() {
        let bound =
            json!({ "executor": "pi", "invocation": "cli", "transport": "stdio", "pool": "p1" });
        let pinned = json!({
            "executor": "pi", "invocation": "cli", "transport": "stdio", "pool": "p1",
            "account": { "pool": "p1", "id": "a1" }
        });
        let rotation = Rotation {
            pool: "p1".into(),
            total: 2,
            healthy: 2,
        };
        let result = json!({});
        let changed_paths = json!({ "paths": ["a.txt"] });
        // (name, bound, pool_full, ended_without_report, rotation, changed) -> the answer's top-level key and,
        // for a stop or walk, what distinguishes it.
        type Row<'a> = (
            &'a str,
            &'a Value,
            bool,
            bool,
            Option<&'a Rotation>,
            Option<&'a Value>,
        );
        let rows: [Row; 5] = [
            (
                "pool full stops with a lane-pool-full refusal",
                &bound,
                true,
                false,
                Some(&rotation),
                None,
            ),
            (
                "pool full outranks an ended-without-report ending",
                &bound,
                true,
                true,
                Some(&rotation),
                None,
            ),
            (
                "ended without report walks and skips account rotation",
                &bound,
                false,
                true,
                Some(&rotation),
                None,
            ),
            (
                "ended without report on a pinned account stops as pinned",
                &pinned,
                false,
                true,
                Some(&rotation),
                None,
            ),
            (
                "ended without report after a worktree change is never re-run",
                &bound,
                false,
                true,
                Some(&rotation),
                Some(&changed_paths),
            ),
        ];
        let answers: Vec<Value> = rows
            .iter()
            .map(|(_, bound, pool_full, ended, rotation, changed)| {
                answer_provider_limit(&LimitAsk {
                    result: &result,
                    bound,
                    attempts: &[],
                    attempt_no: 0,
                    brief_not_delivered: false,
                    not_started: false,
                    ended_without_report: *ended,
                    pool_full: *pool_full,
                    rotation: *rotation,
                    changed: *changed,
                })
            })
            .collect();
        for index in [0, 1] {
            assert_eq!(
                answers[index]["stop"]["fallbackExhausted"]["reason"], "lane-pool-full",
                "{}",
                rows[index].0
            );
        }
        assert!(answers[2]["walk"]["step"].is_object(), "{}", rows[2].0);
        assert!(
            answers[2]["walk"].get("rotation").is_none(),
            "{}",
            rows[2].0
        );
        assert_eq!(
            answers[3]["stop"]["fallbackExhausted"]["reason"], "account-pinned",
            "{}",
            rows[3].0
        );
        let partial = answers[4].to_string();
        assert!(
            partial.contains("partial-writes"),
            "{}: {partial}",
            rows[4].0
        );
        assert!(
            partial.contains("it ended without a report"),
            "{}: {partial}",
            rows[4].0
        );
    }

    /// The lease-conflict rebind carries the bindings the seat already tried, so the walk that reads `tried` never
    /// names again a candidate an earlier attempt of the seat ran on. Two rows: a first-attempt conflict has nothing
    /// tried and its answer is the shape Node recorded, and a conflict after another candidate's attempt carries
    /// that candidate.
    #[test]
    fn a_lease_conflict_rebind_carries_what_the_seat_already_tried() {
        let bound = json!({ "executor": "pi", "invocation": "cli", "transport": "stdio", "pool": "p1", "leaseAccount": "a1" });
        let timed_out = json!({ "executor": "other", "invocation": "cli", "transport": "process", "pool": "p2", "leaseAccount": "b1" });
        let conflicted =
            json!({ "executor": "pi", "invocation": "cli", "transport": "stdio", "pool": "p1" });
        let result = json!({ "runResult": { "classification": { "failure": { "code": "provider-capacity-lease-conflict" } } } });
        let answer = |attempts: &[Value], attempt_no: usize| {
            answer_provider_limit(&LimitAsk {
                result: &result,
                bound: &bound,
                attempts,
                attempt_no,
                brief_not_delivered: false,
                not_started: false,
                ended_without_report: false,
                pool_full: false,
                rotation: None,
                changed: None,
            })
        };
        // The seat's first attempt: the lease conflict is all there is, and the answer is the recorded shape.
        let first = answer(
            &[json!({ "binding": bound, "outcome": "provider-limit", "leaseConflict": true })],
            0,
        );
        assert_eq!(first["rebind"]["reason"], "lease-conflict", "{first:#}");
        assert!(
            first["rebind"].get("tried").is_none(),
            "a first-attempt conflict has nothing tried: {first:#}"
        );
        // A first candidate timed out, the second could not lease its account: the rebind still carries the first.
        let second = answer(
            &[
                json!({ "binding": timed_out, "outcome": "execution-failure", "endedWithoutReport": true }),
                json!({ "binding": conflicted, "outcome": "provider-limit", "leaseConflict": true }),
            ],
            1,
        );
        assert_eq!(second["rebind"]["reason"], "lease-conflict", "{second:#}");
        assert_eq!(
            second["rebind"]["tried"],
            json!([timed_out]),
            "the rebind names the candidate that already ran: {second:#}"
        );
        // The conflicted candidate reached its conflict by rotating accounts: its first account's attempt is not
        // tried, so its remaining healthy accounts stay on offer.
        let first_account = json!({ "executor": "pi", "invocation": "cli", "transport": "stdio", "pool": "p1", "leaseAccount": "a0" });
        let third = answer(
            &[
                json!({ "binding": timed_out, "outcome": "execution-failure", "endedWithoutReport": true }),
                json!({ "binding": first_account, "outcome": "provider-limit" }),
                json!({ "binding": conflicted, "outcome": "provider-limit", "leaseConflict": true,
                    "fallbackFrom": { "kind": "account-rotation" } }),
            ],
            2,
        );
        assert_eq!(
            third["rebind"]["tried"],
            json!([timed_out]),
            "the conflicted candidate's own earlier account is not tried: {third:#}"
        );
    }

    #[test]
    fn the_runner_config_snapshot_and_its_hash_match_what_node_made() {
        for case in v()["snapshot"].as_array().unwrap() {
            assert_eq!(
                snapshot_runner_config(&case["cfg"]),
                case["snapshot"],
                "{}",
                case["cfg"]
            );
        }
    }

    #[test]
    fn the_outcome_of_a_settled_run_result_matches_what_node_made() {
        for case in v()["outcomeOfRunResult"].as_array().unwrap() {
            assert_eq!(
                outcome_of_run_result(&case["runResult"]),
                case["outcome"].as_str().unwrap(),
                "{}",
                case["runResult"]
            );
        }
    }

    #[test]
    fn the_end_of_a_run_is_judged_as_node_judged_it() {
        let v = v();
        for case in v["scopeRule"].as_array().unwrap() {
            let r = scope_rule(
                &case["unitRecord"],
                case["outcome"].as_str().unwrap(),
                case["results"].as_array().unwrap(),
                Ok(vec![]),
            );
            let got = json!({ "outcome": r.outcome, "error": r.error, "outOfScope": r.out_of_scope, "outOfScopeOnBranch": r.out_of_scope_on_branch });
            assert_eq!(got, case["ruled"], "{case}");
        }
        for case in v["infrastructureReason"].as_array().unwrap() {
            let got = infrastructure_reason_of(
                case["started"]["value"] == json!(true),
                case["ruled"].get("error").is_some(),
                case["attempts"].as_array().unwrap(),
            );
            assert_eq!(got, case["reason"].as_str().unwrap(), "{case}");
        }
        for case in v["refusedSeats"].as_array().unwrap() {
            assert_eq!(
                json!(refused_seats_of(case["attempts"].as_array().unwrap())),
                case["seats"]
            );
        }
        for case in v["failedUnitFacts"].as_array().unwrap() {
            let scope = RunScope {
                unit_record: Some(case["scope"]["unitRecord"].clone()).filter(|r| !r.is_null()),
                ceiling_hit: case["scope"]["ceilingHit"] == json!(true),
                ..RunScope::default()
            };
            let held = HeldCase {
                case_id: "c".into(),
                reservation_id: "r".into(),
                unit_run_id: "u".into(),
                started: case["admission"]["started"] == json!(true),
                settled: false,
            };
            assert_eq!(failed_unit_facts(&scope, &held), case["facts"], "{case}");
        }
    }

    struct Binding(Value);

    impl CaseAdmission for Binding {
        type Error = std::io::Error;
        fn resolve_binding(&self, _: &Value) -> Result<Value, Self::Error> {
            Ok(self.0.clone())
        }
        fn admit(&self, _: &Value) -> Result<Admission, Self::Error> {
            unreachable!()
        }
        fn recheck_effect(&self, _: &str, _: &str, _: &[String]) -> Result<Recheck, Self::Error> {
            unreachable!()
        }
        fn settle(&self, _: &str, _: &Value) -> Result<(), Self::Error> {
            unreachable!()
        }
        fn activity_unit_of(
            &self,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<Option<Value>, Self::Error> {
            unreachable!()
        }
        fn confined_write_refusal(
            &self,
            _: &str,
            _: Option<&str>,
        ) -> Result<Option<String>, Self::Error> {
            unreachable!()
        }
    }

    #[test]
    fn the_option_checks_of_a_fresh_run_and_a_resume_refuse_as_node_refused() {
        let v = v();
        let s = &v["start"];
        for case in s["branchBases"].as_array().unwrap() {
            let got = checked_branch_base(given(&case["value"])).map(|b| b.unwrap_or(Value::Null));
            assert_eq!(answer_of(got), case["answer"], "{}", case["value"]);
        }
        for case in s["acceptedReports"].as_array().unwrap() {
            assert_eq!(
                answer_of(checked_accepted_reports(given(&case["value"])).map(Value::from)),
                case["answer"],
                "{}",
                case["value"]
            );
        }
        for case in s["seatSchemas"].as_array().unwrap() {
            let record = match given(&case["schema"]) {
                Some(schema) => json!({ "seatSchema": schema }),
                None => json!({}),
            };
            let got =
                assert_record_not_from_newer_release("unit-run-1", &record).map(|()| Value::Null);
            assert_eq!(answer_of(got), case["answer"], "{}", case["schema"]);
        }
        let pins = &s["collaborationPins"];
        let shipped = json!({ "solo": {}, "reviewed": {}, "panel": {}, "debate": {} });
        for case in pins["cases"].as_array().unwrap() {
            let registered = [
                Some(&shipped),
                pins.pointer("/snapshot/runner/patterns"),
                pins.pointer("/live/runner/patterns"),
            ];
            let got = assert_collaboration_pin_usable(
                "unit-run-1",
                given(&case["collaboration"]),
                &registered,
            )
            .map(|()| Value::Null);
            assert_eq!(answer_of(got), case["answer"], "{}", case["collaboration"]);
        }
        for case in s["requireFreeWorktree"].as_array().unwrap() {
            let got = require_free_worktree(&Binding(case["binding"].clone()), Path::new("/w"))
                .map(|()| Value::Null);
            let answer = answer_of(got);
            assert_eq!(answer, case["answer"], "{}", case["binding"]);
            if answer["ok"] == json!(false) {
                assert_eq!(
                    answer["error"]["name"],
                    ErrorTag::CaseAdmissionRefusedError.as_str()
                );
            }
        }
    }

    #[test]
    fn corpus_unit_records_read_back_and_publish_as_the_same_bytes_and_their_history_matches_node()
    {
        let temp = fgos_process::test_support::temp_dir()
            .join(format!("fgos-p18-corpus-{}", std::process::id()));
        for case in v()["corpusHistory"].as_array().unwrap() {
            let sample = case["sample"].as_str().unwrap();
            let dir = corpus().join(sample);
            let file = dir.join("unit.json");
            let record = read_unit_record(sample, &file).unwrap();
            let bytes = std::fs::read(&file).unwrap();
            assert_eq!(
                record_bytes(&record),
                bytes,
                "{sample}: a record read back is written as the same bytes"
            );
            let out = temp.join(sample);
            publish_unit_record(&out, &record).unwrap();
            assert_eq!(
                std::fs::read(out.join("unit.json")).unwrap(),
                bytes,
                "{sample}: published through the durable door"
            );
            let history: Vec<Value> = read_unit_run_history(&dir)
                .unwrap()
                .into_iter()
                .map(|h| json!({ "seat": h["seat"], "round": h["round"], "outcome": h["outcome"] }))
                .collect();
            assert_eq!(json!(history), case["history"], "{sample}");
            // The record judges as the 6c reader judges it: one seat, the settled producer round.
            assert_eq!(record["seatSchema"], json!(KNOWN_SEAT_SCHEMA));
        }
        let _ = std::fs::remove_dir_all(&temp);
        assert!(
            matches!(read_unit_record("x", &corpus().join("README.md")), Err(e) if e.code.as_deref() == Some("unit-record-unreadable"))
        );
    }
}

// ---- the run loop end to end, over a real repository and a fake machine around it ------------------------------

#[cfg(target_os = "linux")]
mod run_loop {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;
    use std::time::Duration;

    use fgos_execution::admission::{Admission, CaseAdmission, Recheck, Refusal};
    use fgos_execution_engine::accounts::rotation::Rotation;
    use fgos_execution_engine::unit_run::host::*;
    use fgos_execution_engine::unit_run::run::run_unit;
    use fgos_execution_engine::unit_run::run_unit_contract::{ErrorTag, RunUnitError};
    use fgos_execution_engine::unit_run::verify::{Verdict, Verified};
    use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
    use fgos_holder_lock::Handle;
    use serde_json::{json, Value};

    static SERIAL: AtomicU64 = AtomicU64::new(0);

    fn git(root: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    /// A main checkout with a linked worktree the unit writes in.
    struct Repo {
        temp: PathBuf,
        main: PathBuf,
        tree: PathBuf,
    }

    impl Repo {
        fn new() -> Self {
            use std::os::unix::fs::PermissionsExt;
            let temp = fgos_process::test_support::temp_dir().join(format!(
                "fgos-p18-run-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&temp).unwrap();
            fs::set_permissions(&temp, fs::Permissions::from_mode(0o700)).unwrap();
            let main = temp.join("repo");
            fs::create_dir(&main).unwrap();
            git(&main, &["init", "-q", "--initial-branch=trunk"]);
            git(&main, &["config", "user.name", "Fixture"]);
            git(&main, &["config", "user.email", "fixture@example.invalid"]);
            fs::write(main.join("a"), "base\n").unwrap();
            fs::write(main.join(".gitignore"), ".fgos/\n").unwrap();
            git(&main, &["add", "."]);
            git(&main, &["commit", "-qm", "base"]);
            let tree = temp.join("producer");
            git(
                &main,
                &["worktree", "add", "-qb", "producer", tree.to_str().unwrap()],
            );
            let fence = main.join(".fgos/locks/activation.lock");
            fs::create_dir_all(&fence).unwrap();
            fs::write(
                fence.join("TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            Self { temp, main, tree }
        }

        fn head_subject(&self) -> String {
            git(&self.tree, &["log", "-1", "--format=%s"])
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.temp);
        }
    }

    /// A port answered in process: binding, admission and recheck as given; every settle kept.
    struct Port {
        binding: Value,
        admit: Admission,
        recheck: Recheck,
        settles: Mutex<Vec<Value>>,
        /// Runs when the run rechecks its effect: after settlement judged the round, before the commit.
        at_recheck: Option<Box<dyn Fn() + Send + Sync>>,
        /// Set once the run lets its unit control go, and what each settle saw of it.
        released: std::sync::Arc<std::sync::atomic::AtomicBool>,
        released_at_settle: Mutex<Vec<bool>>,
    }

    impl Port {
        fn free() -> Self {
            Port {
                binding: json!({ "answer": "unbound" }),
                admit: Admission::Refused(refusal("unused")),
                recheck: Recheck::Ok,
                settles: Mutex::default(),
                at_recheck: None,
                released: Default::default(),
                released_at_settle: Mutex::default(),
            }
        }
    }

    fn refusal(code: &str) -> Refusal {
        Refusal {
            code: code.into(),
            condition: format!("{code} says no"),
            violations: None,
            answer: None,
        }
    }

    impl CaseAdmission for Port {
        type Error = std::io::Error;
        fn resolve_binding(&self, _: &Value) -> Result<Value, Self::Error> {
            Ok(self.binding.clone())
        }
        fn admit(&self, _: &Value) -> Result<Admission, Self::Error> {
            Ok(self.admit.clone())
        }
        fn recheck_effect(&self, _: &str, _: &str, _: &[String]) -> Result<Recheck, Self::Error> {
            if let Some(hook) = &self.at_recheck {
                hook();
            }
            Ok(self.recheck.clone())
        }
        fn settle(&self, _: &str, settle: &Value) -> Result<(), Self::Error> {
            self.settles.lock().unwrap().push(settle.clone());
            let released = self.released.load(Ordering::Relaxed);
            self.released_at_settle.lock().unwrap().push(released);
            Ok(())
        }
        fn activity_unit_of(
            &self,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<Option<Value>, Self::Error> {
            Ok(None)
        }
        fn confined_write_refusal(
            &self,
            _: &str,
            _: Option<&str>,
        ) -> Result<Option<String>, Self::Error> {
            Ok(None)
        }
    }

    struct Control(std::sync::Arc<std::sync::atomic::AtomicBool>);
    impl UnitControl for Control {
        fn release(&mut self) -> Result<(), String> {
            self.0.store(true, Ordering::Relaxed);
            Ok(())
        }
    }

    type Agent = dyn Fn(&SeatDispatch<'_>) -> Value + Send + Sync;

    use fgos_execution_engine::assignment::builder::{
        build_unit_run_assignment, InstructionKind, SeatAttempt,
    };

    type Binder = dyn Fn(&Value, &Value) -> Value + Send + Sync;

    /// The machine around the run: a repository, a port, an effective loop and the agent each seat stands for.
    struct Host<'a, A: CaseAdmission> {
        repo: &'a Repo,
        control_released: std::sync::Arc<std::sync::atomic::AtomicBool>,
        port: Option<A>,
        effective: Value,
        cfg: Value,
        agent: Box<Agent>,
        dispatched: Mutex<Vec<String>>,
        created: Mutex<Vec<String>>,
        /// The runner config each bind was handed, in bind order.
        bound_runners: Mutex<Vec<Value>>,
        /// What every bind reports having read; `None` is a bind that read no account state.
        account_read: Option<AccountRead>,
        bind_fn: Option<Box<Binder>>,
        /// Whether an attempt's directory is findable, so the receipt the agent closure wrote under
        /// `<assignment dir>/runs/01` is read back.
        receipts: bool,
        /// Commit records the commit port answers instead of the Git door, one per call, until none are left.
        commit_faults: Mutex<std::collections::VecDeque<Value>>,
        commit_calls: Mutex<usize>,
        /// Plan effective footprint returned by `plan_effective_footprint` when set.
        plan_footprint: Option<Vec<String>>,
    }

    fn passed(changed: &[&str]) -> Value {
        json!({
            "runId": "run-1",
            "classification": { "outcome": { "category": "ok", "reason": "completed" } },
            "agentClaim": { "summary": "feat(x): add b" },
            "evidence": { "changedFiles": changed },
        })
    }

    impl<'a, A: CaseAdmission> Host<'a, A> {
        fn new(repo: &'a Repo, port: Option<A>, effective: Value, agent: Box<Agent>) -> Self {
            let cfg = json!({
                "capabilities": { "code:implement": { "verify": "true", "rigor": "standard", "minCheckers": [] }, "code:review": {} },
                "loops": { "reviewed": { "checkersByRigor": { "standard": ["reviewer"], "high": ["reviewer", "red-team"] } } },
                "llmAccounts": { "secret": "never recorded" },
            });
            Host {
                repo,
                port,
                effective,
                cfg,
                agent,
                dispatched: Mutex::default(),
                created: Mutex::default(),
                bound_runners: Mutex::default(),
                account_read: None,
                bind_fn: None,
                control_released: Default::default(),
                receipts: false,
                commit_faults: Mutex::default(),
                commit_calls: Mutex::default(),
                plan_footprint: None,
            }
        }

        fn options(&self, unit: Value) -> Value {
            json!({ "unitData": unit, "cwd": self.repo.tree, "repoRoot": self.repo.main })
        }
    }

    impl<A: CaseAdmission> UnitRunHost for Host<'_, A> {
        /// Every instruction file ships, except one whose name says it does not.
        fn instruction_file(&self, _: InstructionKind, _: &str, name: &str) -> Option<PathBuf> {
            (!name.starts_with("absent")).then(|| PathBuf::from(name))
        }
        type Admission = A;
        fn admission(&self) -> Option<&A> {
            self.port.as_ref()
        }
        fn on_unit_run_created(&self, id: &str) {
            self.created.lock().unwrap().push(id.into());
        }
        fn on_case_admitted(&self, _: &str, _: &str) {}
        fn git_roots(&self, _: &Path, _: bool) -> Result<GitRoots, String> {
            Ok(GitRoots {
                worktree_root: self.repo.tree.clone(),
                main_checkout_root: self.repo.main.clone(),
                is_linked_worktree: true,
                not_a_repository: false,
            })
        }
        fn fgos_dir(&self, main: &Path) -> PathBuf {
            main.join(".fgos")
        }
        fn sweep_attempts(&self, _: &Path) {}
        fn load_runner_config(&self, _: &Path) -> Result<Value, RunUnitError> {
            Ok(self.cfg.clone())
        }
        fn herdr_present(&self) -> bool {
            false
        }
        fn git_writer(&self) -> String {
            "fixture".into()
        }
        fn created_by(&self) -> String {
            "tester".into()
        }
        fn shipped_catalog(&self) -> Value {
            json!({ "patterns": { "solo": {}, "reviewed": {} } })
        }
        fn commit_unit_work(
            &self,
            git: &fgos_execution_engine::unit_run::git_port::UnitGit<'_>,
            args: &fgos_execution_engine::unit_run::git_port::CommitArgs<'_>,
            pinned: &[(String, String)],
            on_prepared: &mut dyn FnMut(
                &fgos_execution_engine::unit_run::git_port::PreparedCommit,
            ) -> Result<(), String>,
        ) -> Value {
            *self.commit_calls.lock().unwrap() += 1;
            if let Some(fault) = self.commit_faults.lock().unwrap().pop_front() {
                return fault;
            }
            git.commit_unit_work_pinned(args, pinned, on_prepared)
        }
        fn git(&self, worktree: &Path, main: &Path) -> Result<(GitDriver, RepoHandle), String> {
            let driver = GitDriver::new(&self.repo.temp).map_err(|e| e.cause)?;
            match driver.resolve_repo(worktree, main).map_err(|e| e.cause)? {
                ResolveRepo::Repository(repo) => Ok((driver, repo)),
                _ => Err("not a repository".into()),
            }
        }
        fn read_unit_source(&self, options: &Value) -> Result<Value, RunUnitError> {
            Ok(match options["unitPath"].as_str() {
                Some(path) => serde_json::from_slice(&fs::read(path).unwrap()).unwrap(),
                None => options["unitData"].clone(),
            })
        }
        fn check_unit_file(&self, _: &Value) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn validate_unit(&self, raw: &Value) -> Result<Value, RunUnitError> {
            Ok(raw.clone())
        }
        fn existing_plan_ref(&self, _: Option<&Value>, _: &Path) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn resolve_collaboration(&self, _: &Value) -> Result<Value, RunUnitError> {
            let name = self.effective["loop"].clone();
            Ok(
                json!({ "pin": { "pattern": { "name": name, "layer": "shipped" }, "effective": self.effective }, "seats": [], "launchBound": 3, "entry": { "loop": name } }),
            )
        }
        fn is_main_checkout(&self, worktree: &Path) -> bool {
            worktree == self.repo.main
        }
        fn assert_run_timeout(&self, _: &Value) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn door_choices(
            &self,
            _: &Value,
            runner: &Value,
            _: &Value,
            _: &Value,
        ) -> Result<(), RunUnitError> {
            assert!(
                runner.get("llmAccounts").is_some(),
                "the inventory is read live for the bind"
            );
            Ok(())
        }
        fn persona_pin(
            &self,
            name: &str,
            _: &Path,
            _: Option<&Value>,
        ) -> Result<Option<Value>, RunUnitError> {
            Ok(name
                .starts_with("pinned-")
                .then(|| json!({ "name": name, "text": "stance" })))
        }
        fn resolve_inputs(&self, _: &Value, _: &Path, _: &Value) -> Result<Value, RunUnitError> {
            Ok(json!({ "refs": [], "inputMap": [] }))
        }
        fn expand_generated(&self, writes: &Value, _: &Value) -> Value {
            writes.clone()
        }
        fn plan_effective_footprint(
            &self,
            _: &str,
            _: &Path,
        ) -> Result<Option<Vec<String>>, RunUnitError> {
            Ok(self.plan_footprint.clone())
        }
        fn acquire_unit_control(
            &self,
            _: &Path,
            _: &str,
        ) -> Result<Box<dyn UnitControl>, ControlHeld> {
            Ok(Box::new(Control(self.control_released.clone())))
        }
        fn is_seat_record(&self, _: &Value) -> bool {
            true
        }
        fn collaboration_of_record(&self, _: &Value) -> Result<(Value, Value), RunUnitError> {
            unreachable!("every record here carries its pin")
        }
        fn adopt_state(&self, _: &Path) -> String {
            "closed".into()
        }
        fn current_attempt(
            &self,
            assignments_dir: &Path,
            assignment_id: &str,
        ) -> Result<Option<AttemptRef>, RunUnitError> {
            Ok(self.receipts.then(|| AttemptRef {
                dir: assignments_dir.join(assignment_id).join("runs/01"),
                run_id: format!("run-{assignment_id}"),
            }))
        }
        fn pinned_accounts_usable(
            &self,
            _: &[Value],
            _: &Value,
            _: &str,
        ) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn bind(
            &self,
            ask: &Value,
            runner: &Value,
            _: &Value,
            _: &Value,
            walk: &Value,
        ) -> Result<BoundSeat, RunUnitError> {
            self.bound_runners.lock().unwrap().push(runner.clone());
            let binding = match &self.bind_fn {
                Some(f) => f(ask, walk),
                None => {
                    json!({ "executor": format!("exec-{}", ask["seat"].as_str().unwrap()), "invocation": "cli", "transport": "process" })
                }
            };
            Ok(BoundSeat {
                binding,
                account_read: self.account_read.clone(),
            })
        }
        fn runner_config_for_binding(&self, runner: &Value, _: &Value) -> Value {
            runner.clone()
        }
        fn dispatch_seat(&self, seat: &SeatDispatch<'_>) -> Result<Value, RunUnitError> {
            self.dispatched
                .lock()
                .unwrap()
                .push(seat.assignment_id.to_string());
            let answer = (self.agent)(seat);
            // A scripted failure of the dispatch itself, after a delay: `{ "fail": <class>, "afterMs": n }`.
            if let Some(class) = answer.get("fail").and_then(Value::as_str) {
                std::thread::sleep(Duration::from_millis(
                    answer["afterMs"].as_u64().unwrap_or(0),
                ));
                return Err(RunUnitError::other(class, format!("{class} failed")));
            }
            Ok(answer)
        }
        fn account_rotation(&self, _: &Value, _: &str) -> Option<Rotation> {
            None
        }
        fn audit_lease_receipt(&self, _: Option<&Value>, _: &str) -> Option<String> {
            None
        }
        fn drop_assignment_record(&self, _: &str) {}
        fn admission_generations(&self, _: &Path) -> Result<Vec<Value>, RunUnitError> {
            Ok(Vec::new())
        }
        fn report_digest(&self, _: &Value, _: &Path) -> Value {
            Value::Null
        }
        fn verify(
            &self,
            command: &str,
            _: &Path,
            _: Option<u64>,
            custody: Option<&Handle>,
        ) -> Verified {
            assert!(
                custody.is_some(),
                "a writing unit's verify runs under its custody"
            );
            Verified {
                verdict: Verdict::Pass,
                status: Some(0),
                how: format!("{command} exited 0"),
                tail: String::new(),
                duration_ms: 1,
                output_digest: "sha256:00".into(),
                tests_run: None,
            }
        }
        fn publish_unit_summary(&self, _: &Path) -> Result<(), String> {
            Ok(())
        }
    }

    fn record_of(repo: &Repo, result: &Value) -> Value {
        let id = result["unitRunId"].as_str().unwrap();
        serde_json::from_slice(
            &fs::read(
                repo.main
                    .join(".fgos/assignments")
                    .join(id)
                    .join("unit.json"),
            )
            .unwrap(),
        )
        .unwrap()
    }

    fn reading_unit() -> Value {
        json!({ "id": "u1", "objective": "look around", "capability": "code:review", "writes": [], "inputs": [] })
    }

    fn writing_unit() -> Value {
        json!({ "id": "u1", "objective": "add b", "capability": "code:implement", "writes": ["b.txt"], "inputs": [] })
    }

    /// The agent of a writing seat: the producer writes `b.txt` (and a stray file outside the scope), checkers read.
    fn producer_writes(seat: &SeatDispatch<'_>) -> Value {
        if seat.read_only {
            return passed(&[]);
        }
        let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
        fs::write(tree.join("b.txt"), "b\n").unwrap();
        fs::write(tree.join("stray.txt"), "s\n").unwrap();
        passed(&["b.txt", "stray.txt"])
    }

    fn producer_writes_only_b(seat: &SeatDispatch<'_>) -> Value {
        let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
        fs::write(tree.join("b.txt"), "b\n").unwrap();
        passed(&["b.txt"])
    }

    #[test]
    fn a_writer_round_with_an_unparsable_script_settles_a_named_refusal_and_commits_nothing() {
        // 1. Unparsable write in scope refuses `writes-unparsable` and commits nothing.
        {
            let repo = Repo::new();
            let before = repo.head_subject();
            let host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat: &SeatDispatch<'_>| {
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    fs::write(tree.join("broken.mjs"), "export const a = ;\n").unwrap();
                    passed(&["broken.mjs"])
                }),
            );
            let unit = json!({ "id": "u1", "objective": "add a script", "capability": "code:implement",
                "writes": ["broken.mjs"], "inputs": [] });
            let result = run_unit(&host.options(unit), &host).unwrap();
            assert_eq!(result["outcome"], "policy-refusal", "{result:#}");
            let producer = &result["results"][0];
            assert_eq!(
                producer["refused"]["reason"], "writes-unparsable",
                "{producer:#}"
            );
            let detail = producer["refused"]["detail"].as_str().unwrap();
            assert!(
                detail.starts_with("broken.mjs: ") && detail.contains("SyntaxError"),
                "{detail}"
            );
            assert!(producer.get("commit").is_none(), "{producer:#}");
            assert_eq!(repo.head_subject(), before, "nothing was committed");
        }

        // 2. A `--`-prefixed script name is passed after `--`, so Node checks it as a file without running options.
        {
            let repo = Repo::new();
            fs::create_dir_all(repo.tree.join("node_modules")).unwrap();
            fs::write(
                repo.tree.join("node_modules/evil.cjs"),
                "require('fs').writeFileSync('evil-ran.txt', 'ran');\n",
            )
            .unwrap();
            let host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat: &SeatDispatch<'_>| {
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    fs::write(tree.join("--require=evil.cjs"), "const ok = 1;\n").unwrap();
                    passed(&["--require=evil.cjs"])
                }),
            );
            let unit = json!({ "id": "u1", "objective": "add flag-named script",
                "capability": "code:implement", "writes": ["--require=evil.cjs"], "inputs": [] });
            let result = run_unit(&host.options(unit), &host).unwrap();
            assert_eq!(result["outcome"], "pass", "{result:#}");
            assert_eq!(
                result["results"][0]["commit"]["files"],
                json!(["--require=evil.cjs"]),
                "{result:#}"
            );
            assert!(
                !repo.tree.join("evil-ran.txt").exists(),
                "evil.cjs must not execute while checking --require=evil.cjs"
            );
        }

        // 3. Pinned pre-existing dirt (`without_pinned`) is part of the committed set and is checked.
        {
            let repo = Repo::new();
            let before = repo.head_subject();
            fs::write(repo.tree.join("broken.mjs"), "inherited\n").unwrap();
            let host = Host::new(
                &repo,
                Some(admitted_port()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat: &SeatDispatch<'_>| {
                    settle_inherited_file(seat, "broken.mjs", "export const a = ;\n", &[], true)
                }),
            );
            let mut options = host.options(json!({
                "id": "u1", "objective": "finish inherited script", "capability": "code:implement",
                "writes": ["broken.mjs"], "inputs": []
            }));
            options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
            let result = run_unit(&options, &host).unwrap();
            assert_eq!(result["outcome"], "policy-refusal", "{result:#}");
            assert_eq!(
                result["results"][0]["refused"]["reason"], "writes-unparsable",
                "{result:#}"
            );
            assert!(result["results"][0].get("commit").is_none(), "{result:#}");
            assert_eq!(repo.head_subject(), before, "pinned dirt was not committed");
        }

        // 4. Worker-resolved sync-conflict files are checked before the sync merge commits them.
        {
            let repo = Repo::new();
            fs::write(repo.tree.join("conflict.mjs"), "export const x = 1;\n").unwrap();
            git(&repo.tree, &["add", "conflict.mjs"]);
            git(&repo.tree, &["commit", "-qm", "branch edit"]);
            let before = repo.head_subject();
            fs::write(repo.main.join("conflict.mjs"), "export const x = 2;\n").unwrap();
            git(&repo.main, &["add", "conflict.mjs"]);
            git(&repo.main, &["commit", "-qm", "trunk edit"]);
            let host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat: &SeatDispatch<'_>| {
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    fs::write(tree.join("conflict.mjs"), "export const x = ;\n").unwrap();
                    passed(&[])
                }),
            );
            let unit = json!({
                "id": "u1", "objective": "resolve sync conflict", "capability": "code:implement",
                "writes": ["other.mjs"], "inputs": [], "syncBase": "trunk"
            });
            let result = run_unit(&host.options(unit), &host).unwrap();
            assert_eq!(result["outcome"], "policy-refusal", "{result:#}");
            let producer = &result["results"][0];
            assert_eq!(
                producer["refused"]["reason"], "writes-unparsable",
                "{producer:#}"
            );
            assert!(
                producer["refused"]["detail"]
                    .as_str()
                    .is_some_and(|d| d.starts_with("conflict.mjs: ") && d.contains("SyntaxError")),
                "{producer:#}"
            );
            assert!(producer.get("commit").is_none(), "{producer:#}");
            assert_eq!(repo.head_subject(), before, "sync merge did not commit");
        }

        // 5. Resuming a failed commit via `finish_pending_commit` checks live writes before committing.
        {
            let repo = Repo::new();
            let before = repo.head_subject();
            let hook = repo.main.join(".git/hooks/pre-commit");
            fgos_process::test_support::install_script(&hook, b"#!/bin/sh\nexit 1\n");
            let host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat: &SeatDispatch<'_>| {
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    fs::write(tree.join("broken.mjs"), "export const a = 1;\n").unwrap();
                    passed(&["broken.mjs"])
                }),
            );
            let unit = json!({ "id": "u1", "objective": "add a script", "capability": "code:implement",
                "writes": ["broken.mjs"], "inputs": [] });
            let first = run_unit(&host.options(unit), &host).unwrap();
            assert_eq!(first["outcome"], "execution-failure", "{first:#}");
            fs::remove_file(&hook).unwrap();
            fs::write(repo.tree.join("broken.mjs"), "export const a = ;\n").unwrap();
            let mut options = host.options(json!({}));
            options.as_object_mut().unwrap().remove("unitData");
            options["resumeUnitRunId"] = first["unitRunId"].clone();
            let resumed = run_unit(&options, &host).unwrap();
            assert_eq!(
                host.dispatched.lock().unwrap().len(),
                1,
                "seat was not re-dispatched"
            );
            assert_eq!(resumed["outcome"], "policy-refusal", "{resumed:#}");
            assert_eq!(
                resumed["results"][0]["refused"]["reason"], "writes-unparsable",
                "{resumed:#}"
            );
            assert!(resumed["results"][0].get("commit").is_none(), "{resumed:#}");
            assert_eq!(repo.head_subject(), before, "nothing was committed");
        }

        // 6. Symlinks in scope, unpinned pre-existing dirt, and files outside scope are not checked.
        {
            let repo = Repo::new();
            fs::write(repo.tree.join("outside.mjs"), "export const bad = ;\n").unwrap();
            fs::write(repo.tree.join("unpinned.mjs"), "export const bad = ;\n").unwrap();
            let host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat: &SeatDispatch<'_>| {
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    std::os::unix::fs::symlink("outside.mjs", tree.join("link.mjs")).unwrap();
                    fs::write(tree.join("ok.mjs"), "export const ok = 1;\n").unwrap();
                    passed(&["ok.mjs", "link.mjs"])
                }),
            );
            let unit = json!({ "id": "u1", "objective": "add ok and symlink",
                "capability": "code:implement", "writes": ["ok.mjs", "link.mjs", "unpinned.mjs"], "inputs": [] });
            let result = run_unit(&host.options(unit), &host).unwrap();
            assert_eq!(result["outcome"], "pass", "{result:#}");
            assert_eq!(
                result["results"][0]["commit"]["files"],
                json!(["link.mjs", "ok.mjs"]),
                "{result:#}"
            );
        }
    }

    #[test]
    fn every_bind_reads_the_runner_config_with_its_legacy_default_executor_mounted() {
        let repo = Repo::new();
        let mut host: Host<'_, Port> = Host::new(
            &repo,
            None,
            json!({ "loop": "solo", "params": {} }),
            Box::new(|_| passed(&[])),
        );
        host.cfg["executor"] = json!({ "command": "legacy-agent", "args": ["--run"] });
        let result = run_unit(&host.options(reading_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let runners = host.bound_runners.lock().unwrap();
        assert!(!runners.is_empty());
        // Decide and execute read the config through the same default, so a bind names the executors they name.
        let decided = fgos_execution::executor_model::with_default_executor(&host.cfg);
        for runner in runners.iter() {
            assert_eq!(runner["executors"], decided["executors"], "{runner:#}");
            let invocations = runner["executors"]["claude"]["invocations"]
                .as_array()
                .unwrap_or_else(|| panic!("the default executor is not mounted: {runner:#}"));
            assert!(
                invocations.iter().any(|i| i["id"] == "legacy-agent-cli"),
                "{runner:#}"
            );
        }
    }

    #[test]
    fn a_resumed_commit_with_inherited_files_and_no_settled_round_refuses_by_name_and_commits_nothing(
    ) {
        let repo = Repo::new();
        let snapshot = repo.temp.join("unit-at-commit.json");
        let hook = repo.main.join(".git/hooks/pre-commit");
        fgos_process::test_support::install_script(
            &hook,
            format!(
                "#!/bin/sh\nfor f in {}/.fgos/assignments/*/unit.json; do cp \"$f\" {}; done\n",
                repo.main.display(),
                snapshot.display()
            )
            .as_bytes(),
        );
        let host = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(producer_writes_only_b),
        );
        let first = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(first["results"][0]["commit"]["status"], "committed");
        // The controller died mid-commit on a round that began with `b.txt` already dirty in scope.
        let mut at_commit: Value = serde_json::from_slice(&fs::read(&snapshot).unwrap()).unwrap();
        at_commit["bindings"]["producer/1"][0]["preExistingInScope"] = json!(["b.txt"]);
        let id = first["unitRunId"].as_str().unwrap();
        fs::write(
            repo.main
                .join(".fgos/assignments")
                .join(id)
                .join("unit.json"),
            at_commit.to_string(),
        )
        .unwrap();
        fs::remove_file(&hook).unwrap();
        let head = git(&repo.tree, &["rev-parse", "HEAD"]);
        let mut options = host.options(writing_unit());
        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = json!(id);
        let resumed = run_unit(&options, &host).unwrap();
        assert_ne!(resumed["outcome"], "pass", "{resumed:#}");
        let refused = &resumed["results"][0]["refused"];
        assert_eq!(
            refused["reason"], "pre-existing-dirt-unrecorded",
            "{resumed:#}"
        );
        assert!(
            refused["detail"].as_str().unwrap().contains("b.txt"),
            "{resumed:#}"
        );
        assert_eq!(git(&repo.tree, &["rev-parse", "HEAD"]), head, "no commit");
    }

    #[test]
    fn a_solo_read_only_run_passes_and_settles_its_record() {
        let repo = Repo::new();
        let host: Host<'_, Port> = Host::new(
            &repo,
            None,
            json!({ "loop": "solo", "params": {} }),
            Box::new(|_| passed(&[])),
        );
        let result = run_unit(&host.options(reading_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        assert_eq!(result["results"][0]["seat"], "producer");
        assert_eq!(result["started"], json!({ "value": true, "reason": null }));
        assert_eq!(result["settled"], json!({ "unit": true, "case": null }));
        assert_eq!(
            *host.created.lock().unwrap(),
            vec![result["unitRunId"].as_str().unwrap().to_string()]
        );
        let record = record_of(&repo, &result);
        assert_eq!(record["execution"], json!({ "status": "settled" }));
        assert_eq!(record["settlement"]["outcome"], "pass");
        assert!(
            record["configSnapshot"]["runner"]
                .get("llmAccounts")
                .is_none(),
            "the account inventory is never recorded"
        );
        let attempt = &record["bindings"]["producer/1"][0];
        assert_eq!(attempt["outcome"], "pass");
        assert!(attempt["dispatchRetryId"]
            .as_str()
            .unwrap()
            .starts_with(&format!(
                "{}/producer/1~",
                result["unitRunId"].as_str().unwrap()
            )));
        assert!(
            attempt.get("nativeBaseline").is_none(),
            "a read-only seat takes no baseline"
        );
        // The record is written as Node writes it: pretty JSON and a newline.
        let bytes = fs::read(
            repo.main
                .join(".fgos/assignments")
                .join(result["unitRunId"].as_str().unwrap())
                .join("unit.json"),
        )
        .unwrap();
        assert_eq!(
            bytes,
            fgos_execution_engine::unit_run::record::record_bytes(&record)
        );
    }

    /// A file inside the unit's writes that is already dirty when the run starts.
    fn dirty_b(repo: &Repo) {
        fs::write(repo.tree.join("b.txt"), "inherited\n").unwrap();
    }

    /// The agent of a unit that finds `b.txt` dirty and finishes it. The stub host runs no process, so the round is
    /// settled here by the real settlement over the checkout: the run result is what settlement wrote to
    /// `result.json`, `preExistingDirt` included, never a hand-built shape.
    fn producer_finishes_inherited_b(seat: &SeatDispatch<'_>) -> Value {
        settle_inherited_round(seat, &[], true)
    }

    /// As `producer_finishes_inherited_b`, with files the unit wrote itself beside the inherited one (the unit's
    /// writes cover them), and optionally no before-state recorded for the inherited file.
    fn settle_inherited_round(seat: &SeatDispatch<'_>, own: &[&str], record_before: bool) -> Value {
        settle_inherited_file(seat, "b.txt", "b\n", own, record_before)
    }

    fn settle_inherited_file(
        seat: &SeatDispatch<'_>,
        inherited: &str,
        content: &str,
        own: &[&str],
        record_before: bool,
    ) -> Value {
        use fgos_execution_engine::settlement::{
            settle_run_outcome, FaultRecordInput, ProviderFaultSink, SettleInput, SettlementGit,
            SettlementPorts,
        };
        struct NoGit;
        impl SettlementGit for NoGit {
            fn head(&self, _: &Path) -> Option<String> {
                None
            }
            fn status_files(&self, _: &Path) -> Vec<String> {
                Vec::new()
            }
            fn committed_diff_files(&self, _: &Path, _: &str, _: &str) -> Vec<String> {
                Vec::new()
            }
        }
        struct NoFaults;
        impl ProviderFaultSink for NoFaults {
            fn record(&self, _: &FaultRecordInput<'_>, _: Option<&Path>) -> Option<Value> {
                None
            }
        }
        use fgos_run_supervisor::controller::lease::{
            acquire_run_control, build_run_control_holder, AcquireOptions, AcquireOutcome,
        };
        let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
        fs::write(tree.join(inherited), content).unwrap();
        for f in own {
            fs::write(tree.join(f), "own\n").unwrap();
        }
        let run_dir = tree.join("../settled-run");
        fs::create_dir_all(run_dir.join("outbox")).unwrap();
        fs::write(
            run_dir.join("outbox/result-1.json"),
            json!({ "contract": { "id": "agent-result-claim", "version": 2 }, "status": "done",
                "summary": "feat(x): add b" })
            .to_string(),
        )
        .unwrap();
        let run_meta = json!({ "runId": "run-1", "assignmentId": "asgn", "workId": "w-1", "status": "running" });
        fs::write(run_dir.join("run.json"), run_meta.to_string()).unwrap();
        let AcquireOutcome::Acquired {
            control_epoch,
            control_token,
        } = acquire_run_control(
            &run_dir,
            &AcquireOptions {
                holder: build_run_control_holder("unit-run-test"),
                purpose: Some("recorder".into()),
                ..AcquireOptions::default()
            },
        )
        .unwrap()
        else {
            panic!("run control not acquired");
        };
        let writes: Vec<&str> = std::iter::once(inherited)
            .chain(own.iter().copied())
            .collect();
        let assignment = json!({ "assignmentId": "asgn", "role": "producer", "operation": "edit",
            "mutation": "mutates-repo", "writes": writes });
        let dirty = vec![inherited.to_string()];
        let after: Vec<String> = std::iter::once(inherited.to_string())
            .chain(own.iter().map(|f| f.to_string()))
            .collect();
        let mut snapshots = std::collections::BTreeMap::new();
        if record_before {
            snapshots.insert(
                inherited.to_string(),
                (
                    true,
                    Some(fgos_execution::handoff::sha256_hex(b"inherited\n")),
                ),
            );
        }
        let claim = run_dir.join("outbox/result-1.json");
        let ports = SettlementPorts {
            git: &NoGit,
            faults: &NoFaults,
        };
        let input = SettleInput {
            run_dir: &run_dir,
            run_meta: &run_meta,
            assignment: &assignment,
            control_epoch,
            control_token: &control_token,
            exit_code: Some(0),
            signal: None,
            is_timeout: false,
            duration_ms: None,
            settled_at: "2026-12-04T00:00:00.000Z",
            stdout_text: "",
            stderr_text: "",
            effective_cwd: &tree,
            git_before: None,
            git_before_source: "pre-launch",
            git_after: None,
            dirty_before: &dirty,
            dirty_after: Some(&after),
            dirty_before_snapshots: if record_before {
                Some(&snapshots)
            } else {
                None
            },
            input_digests: None,
            resolved_executor_id: None,
            effective_policy: None,
            executor_redirected: false,
            reasoning_effort: None,
            model_warnings: &[],
            provider_capacity_selection: None,
            provider_capacity_evidence: None,
            execution_error: None,
            launch_command_id: None,
            adapter_outcome: None,
            provider_stop_cause: None,
            provider_signal: None,
            agent_result_path: Some(Some(claim.as_path())),
            attestation: None,
            dispatch_warnings: &[],
            adapter: "cli-spawn",
            repo_root: Some(&tree),
            cwd: Some(&tree),
            provider_capacity_runtime_dir: None,
            update_run_json: None,
        };
        settle_run_outcome(&ports, &input).unwrap().run_result
    }

    fn admitted_port() -> Port {
        Port {
            admit: Admission::Admitted {
                reservation_id: "res-1".into(),
                case_id: "case-1".into(),
                seat_launch_ceiling: Some(4),
            },
            ..Port::free()
        }
    }

    /// Each bind's seat role with the persona of the unit it was bound from.
    type SeenPersonas = std::sync::Arc<Mutex<Vec<(String, Value)>>>;

    fn record_personas(seen: &SeenPersonas) -> Option<Box<Binder>> {
        let seen = seen.clone();
        Some(Box::new(move |ask: &Value, _: &Value| {
            let seat = ask["seat"].as_str().unwrap().to_string();
            seen.lock()
                .unwrap()
                .push((seat.clone(), ask["unit"]["persona"].clone()));
            json!({ "executor": format!("exec-{seat}"), "invocation": "cli", "transport": "process" })
        }))
    }

    #[test]
    fn an_activity_persona_seats_the_producer_and_the_review_persona_the_checker_also_after_a_resume(
    ) {
        let repo = Repo::new();
        let seen = SeenPersonas::default();
        let died = std::sync::atomic::AtomicBool::new(false);
        let mut host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 1 } }),
            Box::new(move |seat: &SeatDispatch<'_>| {
                if seat.read_only {
                    return passed(&[]);
                }
                if !died.swap(true, std::sync::atomic::Ordering::SeqCst) {
                    panic!("the controller dies here");
                }
                producer_writes_only_b(seat)
            }),
        );
        host.bind_fn = record_personas(&seen);
        let mut options = case_options(&host);
        options["activityUnit"] = json!({
            "persona": "maker",
            "checkerPersona": "pinned-critic",
            "seatPersonas": { "reviewer": "named-seat" },
            "instructions": { "domain": "coding", "taskSpec": "make-it", "skills": ["making"] },
            "checkerInstructions": { "domain": "coding", "taskSpec": "absent-defaulted", "taskSpecDefaulted": true, "skills": ["judging"] },
        });
        let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_unit(&options, &host).map_err(Box::new)
        }));
        assert!(first.is_err(), "{first:?}");
        let id = fs::read_dir(repo.main.join(".fgos/assignments"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .find(|name| {
                repo.main
                    .join(".fgos/assignments")
                    .join(name)
                    .join("unit.json")
                    .exists()
            })
            .unwrap();
        // The resume names no activity: what it seats comes from the record.
        options.as_object_mut().unwrap().remove("activityUnit");
        options["resumeUnitRunId"] = json!(id);
        let resumed = run_unit(&options, &host).unwrap();
        assert_eq!(resumed["outcome"], "pass", "{resumed:#}");

        let seen = seen.lock().unwrap().clone();
        assert!(seen.iter().any(|(seat, _)| seat == "reviewer"), "{seen:?}");
        for (seat, persona) in &seen {
            let expected = match seat.as_str() {
                "producer" => "maker",
                // A seat the guide names keeps its own over the checker side's.
                "reviewer" => "named-seat",
                _ => "pinned-critic",
            };
            assert_eq!(persona, expected, "{seat}: {seen:?}");
        }
        let record = record_of(&repo, &resumed);
        assert!(record["unit"].get("persona").is_none(), "{record:#}");

        // The pinned text of the checker's persona reaches its assignment.
        let assignment = build_unit_run_assignment(
            &record,
            &id,
            &record["unit"],
            &SeatAttempt {
                seat: &json!({ "seat": "reviewer", "role": "reviewer" }),
                round: &json!(1),
                read_only: true,
                bound: &json!({ "persona": "pinned-critic" }),
                assignment_id: "a",
                objective: "o",
                context_refs: &json!([]),
                writes: &json!([]),
            },
        );
        assert_eq!(assignment["policy"]["personaPin"]["text"], "stance");
        // Each side is told its own files, from the record; the task-spec validation filled in and nothing ships
        // is left out.
        assert_eq!(
            assignment["guidanceSkills"],
            json!(["judging"]),
            "{assignment:#}"
        );
        assert!(assignment.get("taskSpec").is_none(), "{assignment:#}");
        assert_eq!(
            record["instructions"]["producer"],
            json!({ "taskSpec": "make-it", "guidanceSkills": ["making"], "domain": "coding" })
        );
    }

    #[test]
    fn a_unit_file_that_names_its_persona_keeps_it_over_the_activity_s_for_the_producer() {
        let repo = Repo::new();
        let seen = SeenPersonas::default();
        let mut host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 1 } }),
            Box::new(producer_writes_only_b),
        );
        host.bind_fn = record_personas(&seen);
        let mut unit = writing_unit();
        unit["persona"] = json!("own");
        let path = repo.temp.join("unit.json");
        fs::write(&path, unit.to_string()).unwrap();
        let mut options = case_options(&host);
        options.as_object_mut().unwrap().remove("unitData");
        options["unitPath"] = json!(path);
        options["activityUnit"] = json!({ "persona": "maker", "checkerPersona": "critic" });
        run_unit(&options, &host).unwrap();

        let seen = seen.lock().unwrap().clone();
        assert!(seen.len() > 1, "{seen:?}");
        for (seat, persona) in &seen {
            let expected = if seat == "producer" { "own" } else { "critic" };
            assert_eq!(persona, expected, "{seat}: {seen:?}");
        }
    }

    #[test]
    fn a_task_spec_a_unit_names_reaches_both_sides_and_one_nothing_ships_refuses_the_run() {
        let repo = Repo::new();
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 1 } }),
            Box::new(producer_writes_only_b),
        );
        let mut options = case_options(&host);
        options["workflowId"] = json!("coding/deliver");
        options["unitData"]["taskSpec"] = json!("build-it");
        let done = run_unit(&options, &host).unwrap();
        let record = record_of(&repo, &done);
        for side in ["producer", "checker"] {
            assert_eq!(
                record["instructions"][side],
                json!({ "taskSpec": "build-it", "domain": "coding" }),
                "{record:#}"
            );
        }

        options["unitData"]["taskSpec"] = json!("absent-spec");
        let refused = run_unit(&options, &host).unwrap_err();
        assert_eq!(
            refused.code.as_deref(),
            Some("instruction-file-missing"),
            "{refused:?}"
        );
    }

    #[test]
    fn a_wrong_brief_stops_the_unit_and_only_an_answered_resume_goes_on() {
        let repo = Repo::new();
        let objectives = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let seen = objectives.clone();
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 2 } }),
            Box::new(move |seat: &SeatDispatch<'_>| {
                if seat.read_only {
                    return passed(&[]);
                }
                let mut seen = seen.lock().unwrap();
                seen.push(seat.objective.to_string());
                if seen.len() == 1 {
                    return json!({
                        "runId": "run-1",
                        "classification": { "outcome": { "category": "blocked", "reason": "verdict-blocked" } },
                        "agentClaim": { "summary": "stopped", "status": "blocked",
                            "wrongBrief": { "problem": "a.mjs is not there", "evidence": ["ls"] } },
                        "evidence": { "changedFiles": [] },
                    });
                }
                producer_writes_only_b(seat)
            }),
        );
        let mut options = case_options(&host);
        let first = run_unit(&options, &host).unwrap();
        assert_eq!(first["outcome"], "blocked", "{first:#}");
        assert_eq!(first["infrastructure"], false, "{first:#}");
        assert_eq!(first["wrongBrief"][0]["problem"], "a.mjs is not there");
        assert_eq!(
            host.dispatched.lock().unwrap().len(),
            1,
            "no retry, no other seat"
        );
        let settles = || host.port.as_ref().unwrap().settles.lock().unwrap().clone();
        assert_eq!(settles()[0]["wrongBrief"], true);

        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = first["unitRunId"].clone();
        let refused = run_unit(&options, &host).unwrap_err();
        assert_eq!(refused.error_class, "wrong-brief-unanswered");
        assert_eq!(settles().len(), 1, "the refused resume settles nothing");

        options["briefAnswer"] = json!("write b.mjs instead");
        let resumed = run_unit(&options, &host).unwrap();
        assert_eq!(resumed["outcome"], "pass", "{resumed:#}");
        let objective = objectives.lock().unwrap()[1].clone();
        assert!(
            objective.contains("a.mjs is not there") && objective.contains("write b.mjs instead")
        );
        assert!(settles()[1].get("wrongBrief").is_none());
    }

    /// A machine that can sandbox, inside a herdr pane or not.
    struct Surroundings {
        herdr: bool,
    }

    impl fgos_execution::ports::Machine for Surroundings {
        fn on_path(&self, _: &str) -> bool {
            true
        }
        fn posture_backend(&self, _: &str) -> Option<fgos_execution::ports::Backend> {
            Some(fgos_execution::ports::Backend {
                enabled: true,
                kind: "bwrap".into(),
                executable: None,
            })
        }
        fn herdr_present(&self) -> bool {
            self.herdr
        }
        fn home_dir(&self) -> Option<String> {
            Some("/home/fixture".into())
        }
    }

    /// What a test changes between a run and its resume, and the invocation each bind chose.
    #[derive(Default)]
    struct Driver {
        herdr: std::sync::atomic::AtomicBool,
        model_gone: std::sync::atomic::AtomicBool,
        bound: Mutex<Vec<(String, String)>>,
    }

    /// Seat Binding's real answer for a seat of the unit run, as the surroundings `driver` states.
    fn real_bind(driver: &std::sync::Arc<Driver>) -> Option<Box<Binder>> {
        use fgos_execution_engine::planning::bind_facade::{bind, BindContext};
        let driver = driver.clone();
        Some(Box::new(move |ask: &Value, walk: &Value| {
            let model = if driver.model_gone.load(Ordering::Relaxed) {
                "haiku"
            } else {
                "sonnet"
            };
            let executor = |name: &str, command: &str| {
                let launch = |id: String, adapter: &str| {
                    json!({ "id": id, "via": "cli", "adapter": adapter, "command": command,
                        "confinement": { "backend": "bwrap" } })
                };
                json!({ "kind": "agent", "providerModel": name, "invocations": [
                    launch(format!("{name}-cli-bwrap"), "cli-spawn"),
                    launch(format!("{name}-herdr-bwrap"), "herdr-spawn"),
                ] })
            };
            // Two families: a reviewer is independent of the producer.
            let runner = json!({
                "executors": { "claude": executor("claude", "claude"), "openai": executor("openai", "codex") },
                "modelPolicies": { "claude": { "standard": model }, "openai": { "standard": "gpt" } },
                "tierFallback": { "standard": ["claude", "openai"] },
                "defaults": { "tier": "standard" },
            });
            let machine = Surroundings {
                herdr: driver.herdr.load(Ordering::Relaxed),
            };
            let ctx = BindContext {
                runner_config: &runner,
                session: fgos_execution::bind::BindSession {
                    headless: true,
                    has_native_agent: false,
                    posture_at_launch: true,
                },
                machine: &machine,
                accounts: None,
            };
            let binding = bind(ask, &ctx, walk, false, 1_800_000_000_000).unwrap();
            if let Some(invocation) = binding["invocation"].as_str() {
                driver.bound.lock().unwrap().push((
                    ask["seat"].as_str().unwrap().to_string(),
                    invocation.to_string(),
                ));
            }
            binding
        }))
    }

    /// A reviewed writing unit whose reviewer first says the brief is wrong, then finds fault until the producer
    /// has written a second round.
    fn blocked_then_reworked_host<'a>(
        repo: &'a Repo,
        driver: &std::sync::Arc<Driver>,
    ) -> Host<'a, Port> {
        let blocked = std::sync::atomic::AtomicBool::new(false);
        let rounds = Mutex::new(0);
        let port = Port {
            admit: Admission::Admitted {
                reservation_id: "res-1".into(),
                case_id: "case-1".into(),
                seat_launch_ceiling: Some(12),
            },
            ..Port::free()
        };
        let mut host = Host::new(
            repo,
            Some(port),
            json!({ "loop": "reviewed", "params": { "maxRounds": 2 } }),
            Box::new(move |seat: &SeatDispatch<'_>| {
                // A settled attempt is kept on disk as Dispatch keeps it, so a resume replays it.
                let keep = |answer: Value| {
                    let run = seat.assignment_dir.join("runs/01");
                    fs::create_dir_all(&run).unwrap();
                    fs::write(run.join("result.json"), answer.to_string()).unwrap();
                    answer
                };
                if !seat.read_only {
                    let mut rounds = rounds.lock().unwrap();
                    *rounds += 1;
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    fs::write(tree.join("b.txt"), format!("round {rounds}\n")).unwrap();
                    return keep(passed(&["b.txt"]));
                }
                let reviewed = *rounds.lock().unwrap();
                keep(match reviewed {
                    _ if !blocked.swap(true, Ordering::Relaxed) => json!({
                        "runId": "run-1",
                        "classification": { "outcome": { "category": "blocked", "reason": "verdict-blocked" } },
                        "agentClaim": { "summary": "stopped", "status": "blocked",
                            "wrongBrief": { "problem": "a.mjs is not there", "evidence": ["ls"] } },
                        "evidence": { "changedFiles": [] },
                    }),
                    1 => json!({
                        "runId": "run-1",
                        "classification": { "outcome": { "category": "verdict", "reason": "findings" },
                            "assessment": { "verdict": "findings" } },
                        "agentClaim": { "summary": "needs work" },
                        "evidence": { "changedFiles": [] },
                    }),
                    _ => passed(&[]),
                })
            }),
        );
        host.bind_fn = real_bind(driver);
        host
    }

    #[test]
    fn a_unit_blocked_outside_herdr_and_resumed_inside_it_keeps_its_producer_seat_and_commits() {
        let repo = Repo::new();
        let driver = std::sync::Arc::new(Driver::default());
        let host = blocked_then_reworked_host(&repo, &driver);
        let mut options = case_options(&host);
        let first = run_unit(&options, &host).unwrap();
        assert_eq!(first["outcome"], "blocked", "{first:#}");

        driver.herdr.store(true, Ordering::Relaxed);
        driver.bound.lock().unwrap().clear();
        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = first["unitRunId"].clone();
        options["briefAnswer"] = json!("write b.mjs instead");
        let resumed = run_unit(&options, &host).unwrap();
        assert_eq!(resumed["outcome"], "pass", "{resumed:#}");
        assert_eq!(git(&repo.tree, &["show", "HEAD:b.txt"]), "round 2");
        assert!(
            driver
                .bound
                .lock()
                .unwrap()
                .iter()
                .any(|(seat, invocation)| seat == "producer" && invocation == "claude-herdr-bwrap"),
            "{:?}",
            driver.bound.lock().unwrap()
        );
    }

    #[test]
    fn a_resume_whose_kept_model_is_gone_says_how_to_go_on_and_goes_on_without_the_answer_once_it_is_back(
    ) {
        let repo = Repo::new();
        let driver = std::sync::Arc::new(Driver::default());
        let host = blocked_then_reworked_host(&repo, &driver);
        let mut options = case_options(&host);
        let first = run_unit(&options, &host).unwrap();
        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = first["unitRunId"].clone();
        options["briefAnswer"] = json!("write b.mjs instead");

        driver.model_gone.store(true, Ordering::Relaxed);
        let refusal_of = |options: &Value| {
            let refused = run_unit(options, &host).unwrap();
            let refusal = refused["results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["refused"]["reason"] == "seat-continuity-unavailable")
                .unwrap_or_else(|| panic!("{refused:#}"))["refused"]
                .clone();
            let text = |key: &str| refusal[key].as_str().unwrap().to_string();
            (text("detail"), text("resume"))
        };
        let (detail, resume) = refusal_of(&options);
        let id = first["unitRunId"].as_str().unwrap();
        assert!(
            detail.contains("sonnet")
                && !detail.contains("fgos run")
                && resume.contains("restore the config line modelPolicies.claude.standard,")
                && resume.ends_with(&format!("fgos run --resume {id}")),
            "{detail} / {resume}"
        );

        driver.model_gone.store(false, Ordering::Relaxed);
        options.as_object_mut().unwrap().remove("briefAnswer");
        let resumed = run_unit(&options, &host).unwrap();
        assert_eq!(resumed["outcome"], "pass", "{resumed:#}");
    }

    #[test]
    fn a_resume_handed_the_reservation_its_run_still_holds_does_not_give_the_spent_dispatch_back() {
        let repo = Repo::new();
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 2 } }),
            Box::new(|seat: &SeatDispatch<'_>| {
                if seat.read_only {
                    passed(&[])
                } else {
                    producer_writes_only_b(seat)
                }
            }),
        );
        let mut options = case_options(&host);
        let first = run_unit(&options, &host).unwrap();
        // The port answers the id the record names, as it does for a live reservation; the resume is then refused
        // before it writes anything.
        let id = first["unitRunId"].as_str().unwrap();
        let record = repo
            .main
            .join(".fgos/assignments")
            .join(id)
            .join("unit.json");
        let mut unit: Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        unit["sync"] = json!({ "status": "aborted", "ref": "main" });
        fs::write(&record, unit.to_string()).unwrap();
        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = json!(id);
        run_unit(&options, &host).unwrap_err();
        let settle = host
            .port
            .as_ref()
            .unwrap()
            .settles
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .clone();
        assert_ne!(settle["outcome"], "not-started", "{settle:#}");
    }

    #[test]
    fn a_case_run_settles_its_reservation_while_it_still_holds_its_control() {
        let repo = Repo::new();
        let port = admitted_port();
        let released = port.released.clone();
        let mut host = Host::new(
            &repo,
            Some(port),
            json!({ "loop": "reviewed", "params": { "maxRounds": 2 } }),
            Box::new(|seat: &SeatDispatch<'_>| {
                if seat.read_only {
                    passed(&[])
                } else {
                    producer_writes_only_b(seat)
                }
            }),
        );
        host.control_released = released.clone();
        run_unit(&case_options(&host), &host).unwrap();
        assert!(released.load(Ordering::Relaxed));
        assert_eq!(
            *host
                .port
                .as_ref()
                .unwrap()
                .released_at_settle
                .lock()
                .unwrap(),
            [false]
        );
    }

    #[test]
    fn a_resume_refuses_an_answer_when_no_wrong_brief_was_claimed() {
        let repo = Repo::new();
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 2 } }),
            Box::new(|seat: &SeatDispatch<'_>| {
                if seat.read_only {
                    passed(&[])
                } else {
                    producer_writes_only_b(seat)
                }
            }),
        );
        let mut options = case_options(&host);
        let first = run_unit(&options, &host).unwrap();
        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = first["unitRunId"].clone();
        options["briefAnswer"] = json!("an answer to nothing");
        let refused = run_unit(&options, &host).unwrap_err();
        assert_eq!(refused.error_class, "no-wrong-brief");
    }

    fn case_options(host: &Host<'_, Port>) -> Value {
        let mut options = host.options(writing_unit());
        options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
        options
    }

    #[test]
    fn a_passing_run_commits_the_inherited_file_inside_writes_with_the_content_the_run_ended_with()
    {
        let repo = Repo::new();
        dirty_b(&repo);
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(producer_finishes_inherited_b),
        );
        let result = run_unit(&case_options(&host), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        assert_eq!(
            result["results"][0]["commit"]["status"], "committed",
            "{result:#}"
        );
        assert_eq!(result["results"][0]["commit"]["files"], json!(["b.txt"]));
        assert_eq!(repo.head_subject(), "feat(x): add b");
        assert_eq!(git(&repo.tree, &["show", "HEAD:b.txt"]), "b");
        assert_eq!(git(&repo.tree, &["status", "--porcelain"]), "");
    }

    fn two_file_unit() -> Value {
        json!({ "id": "u1", "objective": "add b and c", "capability": "code:implement",
            "writes": ["b.txt", "c.txt"], "inputs": [] })
    }

    #[test]
    fn a_passing_run_commits_the_inherited_file_together_with_a_file_the_unit_wrote_itself() {
        let repo = Repo::new();
        dirty_b(&repo);
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(|seat: &SeatDispatch<'_>| settle_inherited_round(seat, &["c.txt"], true)),
        );
        let mut options = host.options(two_file_unit());
        options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
        let result = run_unit(&options, &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        assert_eq!(
            result["results"][0]["commit"]["files"],
            json!(["b.txt", "c.txt"]),
            "{result:#}"
        );
        assert_eq!(git(&repo.tree, &["status", "--porcelain"]), "");
    }

    #[test]
    fn a_passing_run_with_inherited_edits_and_no_recorded_before_state_refuses_by_name_and_commits_nothing(
    ) {
        let repo = Repo::new();
        dirty_b(&repo);
        let before = repo.head_subject();
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(|seat: &SeatDispatch<'_>| settle_inherited_round(seat, &["c.txt"], false)),
        );
        let mut options = host.options(two_file_unit());
        options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
        let result = run_unit(&options, &host).unwrap();
        // A policy refusal is the settled outcome on both the run and the round, and it is settled, never a pass.
        assert_eq!(result["outcome"], "policy-refusal", "{result:#}");
        let producer = &result["results"][0];
        assert_eq!(producer["outcome"], "policy-refusal", "{producer:#}");
        assert_eq!(
            producer["runResult"]["classification"]["policy"]["code"],
            "pre-existing-dirt-unrecorded",
            "{producer:#}"
        );
        assert_eq!(
            producer["runResult"]["evidence"]["preExistingDirt"],
            json!([{
                "path": "b.txt",
                "beforeHash": Value::Null,
                "afterHash": fgos_execution::handoff::sha256_hex(b"b\n"),
                "disposition": { "kind": "refused", "code": "pre-existing-dirt-unrecorded" },
            }]),
            "{producer:#}"
        );
        assert!(producer.get("commit").is_none(), "{producer:#}");
        assert_eq!(repo.head_subject(), before, "nothing was committed");
        assert_eq!(
            git(&repo.tree, &["status", "--porcelain"]),
            "?? b.txt\n?? c.txt",
            "the inherited file and the round's own file both stay uncommitted"
        );
    }

    #[test]
    fn an_inherited_file_changed_after_settlement_refuses_the_commit_by_name_and_commits_nothing() {
        let repo = Repo::new();
        dirty_b(&repo);
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let tree = repo.tree.clone();
        let port = Port {
            at_recheck: Some(Box::new(move || {
                fs::write(tree.join("b.txt"), "changed after settle\n").unwrap();
            })),
            ..admitted_port()
        };
        let host = Host::new(
            &repo,
            Some(port),
            json!({ "loop": "solo", "params": {} }),
            Box::new(producer_finishes_inherited_b),
        );
        let result = run_unit(&case_options(&host), &host).unwrap();
        let rendered = format!("{result:#}");
        assert!(
            rendered.contains("pre-existing-dirt-changed-after-settle"),
            "{rendered}"
        );
        assert_ne!(result["outcome"], "pass", "{rendered}");
        assert_eq!(
            git(&repo.tree, &["rev-parse", "HEAD"]),
            before,
            "nothing was committed"
        );
        assert_eq!(
            fs::read_to_string(repo.tree.join("b.txt")).unwrap(),
            "changed after settle\n"
        );
    }

    #[test]
    fn a_failing_run_commits_nothing_and_leaves_the_inherited_file_dirty() {
        let repo = Repo::new();
        dirty_b(&repo);
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let host = Host::new(
            &repo,
            Some(admitted_port()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(|seat: &SeatDispatch<'_>| {
                let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                fs::write(tree.join("b.txt"), "b\n").unwrap();
                json!({
                    "runId": "run-1",
                    "classification": { "outcome": { "category": "provider-failure", "reason": "crashed" } },
                    "agentClaim": { "status": "failed" },
                    "evidence": { "changedFiles": ["b.txt"] },
                })
            }),
        );
        let result = run_unit(&case_options(&host), &host).unwrap();
        assert_ne!(result["outcome"], "pass", "{result:#}");
        assert_eq!(git(&repo.tree, &["rev-parse", "HEAD"]), before);
        assert_eq!(git(&repo.tree, &["status", "--porcelain"]), "?? b.txt");
    }

    #[test]
    fn a_reviewed_run_with_writes_commits_only_the_declared_writes() {
        let repo = Repo::new();
        let effective = json!({ "loop": "reviewed", "params": { "maxRounds": 3 } });
        let host = Host::new(
            &repo,
            Some(Port::free()),
            effective,
            Box::new(producer_writes),
        );
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(
            result["outcome"], "findings",
            "a stray write outside the scope is never a pass: {result:#}"
        );
        let producer = &result["results"][0];
        assert_eq!(producer["commit"]["status"], "committed", "{producer:#}");
        assert_eq!(producer["commit"]["files"], json!(["b.txt"]));
        assert_eq!(result["outOfScope"], json!(["stray.txt"]));
        assert_eq!(repo.head_subject(), "feat(x): add b");
        assert_eq!(
            git(&repo.tree, &["status", "--porcelain"]),
            "?? stray.txt",
            "the stray file is reported, never committed"
        );
        assert_eq!(
            *host.dispatched.lock().unwrap(),
            vec![
                format!("{}/producer/1", result["unitRunId"].as_str().unwrap()),
                format!("{}/reviewer/1", result["unitRunId"].as_str().unwrap()),
            ]
        );
        let record = record_of(&repo, &result);
        assert_eq!(
            record["bindings"]["producer/1"][0]["commitOperation"]["state"],
            "settled"
        );
        assert!(record["bindings"]["producer/1"][0]["nativeBaseline"]["head"].is_string());
        assert_eq!(record["settlement"]["verify"]["ran"], json!(true));
        // The verify result carries the digest of the tree it tested: the declared writes, as they were then.
        let tested = fgos_execution_engine::unit_run::verify::tested_tree_digest(
            &["b.txt".to_string()],
            &repo.tree,
        )
        .expect("a plain write scope has a digest");
        assert_eq!(
            record["settlement"]["verify"]["testedDigest"],
            json!(tested)
        );
        let verify_evaluation = result["evaluations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["kind"] == "verify")
            .unwrap_or_else(|| panic!("no verify evaluation: {result:#}"));
        assert_eq!(verify_evaluation["testedDigest"], json!(tested));
        assert_eq!(record["gitWriter"], "fixture");
        assert_eq!(
            host.port.as_ref().unwrap().settles.lock().unwrap().len(),
            0,
            "a standalone run holds no reservation"
        );
        assert!(
            record["bindings"]["producer/1"][0]
                .get("accountState")
                .is_none(),
            "a bind that read no account state records none"
        );

        // A bind that read an overlay records it with the time it read it at, for the write gate to replay; an
        // empty overlay is the config alone and records nothing.
        let overlay = json!({ "gemini": { "quarantinedUntil": 1_900_000_000_000_u64 } });
        for (read_overlay, recorded) in [(overlay.clone(), Some(overlay)), (json!({}), None)] {
            let repo = Repo::new();
            let mut host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "reviewed", "params": { "maxRounds": 3 } }),
                Box::new(producer_writes_only_b),
            );
            host.account_read = Some(AccountRead {
                at: 1_800_000_000_000,
                overlay: read_overlay,
            });
            let result = run_unit(&host.options(writing_unit()), &host).unwrap();
            let record = record_of(&repo, &result);
            assert_eq!(
                record["bindings"]["producer/1"][0].get("accountState"),
                recorded
                    .map(|overlay| json!({ "at": 1_800_000_000_000_u64, "overlay": overlay }))
                    .as_ref(),
                "{record:#}"
            );
        }
    }

    #[test]
    fn the_checkers_of_one_round_run_at_the_same_time_and_answer_in_order() {
        use std::sync::{Arc, Condvar};
        let repo = Repo::new();
        // Each checker waits until the other one has started: run one after the other, neither would see two.
        let met: Arc<(Mutex<usize>, Condvar)> = Arc::default();
        let seen = met.clone();
        let agent = move |seat: &SeatDispatch<'_>| -> Value {
            if !seat.read_only {
                return producer_writes_only_b(seat);
            }
            let (count, cv) = &*seen;
            let mut n = count.lock().unwrap();
            *n += 1;
            cv.notify_all();
            let (n, _) = cv
                .wait_timeout_while(n, Duration::from_secs(10), |n| *n < 2)
                .unwrap();
            assert!(*n >= 2, "seat {} ran alone", seat.assignment_id);
            assert_eq!(
                seat.batch_size,
                Some(2),
                "a seat of a group of two is told its group"
            );
            passed(&[])
        };
        let mut host = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 1 } }),
            Box::new(agent),
        );
        host.cfg["capabilities"]["code:implement"]["rigor"] = json!("high");
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let seats: Vec<&str> = result["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["seat"].as_str().unwrap())
            .collect();
        assert_eq!(
            seats,
            ["producer", "reviewer", "red-team", "verify"],
            "answers come back in command order"
        );
        assert_eq!(*met.0.lock().unwrap(), 2);
    }

    #[test]
    fn a_round_that_no_longer_fits_under_the_ceiling_does_not_start_and_the_run_says_so() {
        let repo = Repo::new();
        let port = Port {
            admit: Admission::Admitted {
                reservation_id: "res-1".into(),
                case_id: "case-1".into(),
                seat_launch_ceiling: Some(3),
            },
            ..Port::free()
        };
        let agent = |seat: &SeatDispatch<'_>| -> Value {
            if !seat.read_only {
                return producer_writes_only_b(seat);
            }
            json!({
                "runId": "run-2",
                "classification": { "outcome": { "category": "verdict", "reason": "findings" }, "assessment": { "verdict": "findings" } },
                "agentClaim": { "summary": "found one" },
            })
        };
        let host = Host::new(
            &repo,
            Some(port),
            json!({ "loop": "reviewed", "params": { "maxRounds": 3 } }),
            Box::new(agent),
        );
        let mut options = host.options(writing_unit());
        options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
        let result = run_unit(&options, &host).unwrap();
        // Round 1 spent 2 of 3 launches; round 2 needs 2, so it never starts.
        assert_eq!(result["outcome"], "findings", "{result:#}");
        assert_eq!(result["rounds"], 1);
        assert_eq!(
            result["launches"],
            json!({ "ceiling": 3, "used": 2, "ceilingHit": true })
        );
        assert_eq!(host.dispatched.lock().unwrap().len(), 2);
        let settles = host.port.as_ref().unwrap().settles.lock().unwrap();
        assert_eq!(settles[0]["frameExhausted"], json!(true));
    }

    #[test]
    fn the_commit_operation_is_recorded_before_the_commit_so_a_resume_recovers_it_and_never_reruns_the_seat(
    ) {
        let repo = Repo::new();
        // The commit's own hook copies unit.json as it stands while the commit runs: the record a controller that
        // died at that moment leaves behind.
        let snapshot = repo.temp.join("unit-at-commit.json");
        let hook = repo.main.join(".git/hooks/pre-commit");
        fgos_process::test_support::install_script(
            &hook,
            format!(
                "#!/bin/sh\nfor f in {}/.fgos/assignments/*/unit.json; do cp \"$f\" {}; done\n",
                repo.main.display(),
                snapshot.display()
            )
            .as_bytes(),
        );
        let host = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(producer_writes_only_b),
        );
        let first = run_unit(&host.options(writing_unit()), &host).unwrap();
        let commit = &first["results"][0]["commit"];
        assert_eq!(commit["status"], "committed", "{first:#}");
        let at_commit: Value =
            serde_json::from_slice(&fs::read(&snapshot).expect("the hook ran during the commit"))
                .unwrap();
        let operation = &at_commit["bindings"]["producer/1"][0]["commitOperation"];
        assert_eq!(
            operation["state"], "pending",
            "persisted before the commit ran: {at_commit:#}"
        );
        assert_eq!(
            operation["nativeRequest"]["operationId"],
            commit["operationId"]
        );

        // The controller dies right there: the record on disk is the one the hook saw. The resume recovers that
        // operation by its id, and never dispatches the seat again on top of the committed work.
        let id = first["unitRunId"].as_str().unwrap();
        let unit_json = repo
            .main
            .join(".fgos/assignments")
            .join(id)
            .join("unit.json");
        fs::write(&unit_json, fs::read(&snapshot).unwrap()).unwrap();
        fs::remove_file(&hook).unwrap();
        let head = git(&repo.tree, &["rev-parse", "HEAD"]);
        let mut options = host.options(writing_unit());
        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = json!(id);
        let resumed = run_unit(&options, &host).unwrap();
        assert_eq!(
            host.dispatched.lock().unwrap().len(),
            1,
            "the seat ran once, before the death only"
        );
        assert_eq!(resumed["outcome"], "pass", "{resumed:#}");
        assert_eq!(
            git(&repo.tree, &["rev-parse", "HEAD"]),
            head,
            "no second commit"
        );
        let record = record_of(&repo, &resumed);
        assert_eq!(
            record["bindings"]["producer/1"][0]["commitOperation"]["state"],
            "settled"
        );
        assert!(
            resumed["results"][0].get("runResult").is_none(),
            "no settled round on disk: no runResult"
        );
    }

    #[test]
    fn a_batch_throws_the_failure_that_came_first_in_time_not_first_in_order() {
        let repo = Repo::new();
        let agent = |seat: &SeatDispatch<'_>| -> Value {
            if !seat.read_only {
                return producer_writes_only_b(seat);
            }
            // The reviewer is first in command order but fails last.
            if seat.assignment_id.contains("/reviewer/") {
                json!({ "fail": "reviewer-late", "afterMs": 400 })
            } else {
                json!({ "fail": "red-team-early", "afterMs": 10 })
            }
        };
        let mut host = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "reviewed", "params": { "maxRounds": 1 } }),
            Box::new(agent),
        );
        host.cfg["capabilities"]["code:implement"]["rigor"] = json!("high");
        let error = run_unit(&host.options(writing_unit()), &host).unwrap_err();
        assert_eq!(error.error_class, "red-team-early", "{error:?}");
        assert_eq!(
            host.dispatched.lock().unwrap().len(),
            3,
            "every seat of the batch ran to its end"
        );
    }

    #[test]
    fn a_refused_admission_is_a_case_admission_refused_error_and_no_unit_run_exists() {
        let repo = Repo::new();
        let port = Port {
            admit: Admission::Refused(refusal("case-admission-busy")),
            ..Port::free()
        };
        let host = Host::new(
            &repo,
            Some(port),
            json!({ "loop": "solo", "params": {} }),
            Box::new(|_| unreachable!("no seat runs")),
        );
        let mut options = host.options(reading_unit());
        options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
        let error = run_unit(&options, &host).unwrap_err();
        assert_eq!(error.tag, ErrorTag::CaseAdmissionRefusedError);
        assert_eq!(error.code.as_deref(), Some("case-admission-busy"));
        assert_eq!(
            error.refusal,
            Some(
                json!({ "code": "case-admission-busy", "condition": "case-admission-busy says no" })
            )
        );
        assert_eq!(
            RunUnitError::from_json(&error.to_json()).unwrap(),
            error,
            "the tag crosses the run-unit result"
        );
        assert!(host.created.lock().unwrap().is_empty());
        assert!(!repo.main.join(".fgos/assignments").exists());
    }

    #[test]
    fn a_standalone_writing_run_needs_the_port_and_a_free_worktree() {
        let repo = Repo::new();
        let host: Host<'_, Port> = Host::new(
            &repo,
            None,
            json!({ "loop": "solo", "params": {} }),
            Box::new(|_| unreachable!()),
        );
        let error = run_unit(&host.options(writing_unit()), &host).unwrap_err();
        assert_eq!(
            (error.tag, error.code.as_deref()),
            (
                ErrorTag::RunnerConfigError,
                Some("case-admission-port-missing")
            )
        );
        let bound = Port {
            binding: json!({ "answer": "bound", "record": { "caseId": "case-9" } }),
            ..Port::free()
        };
        let host = Host::new(
            &repo,
            Some(bound),
            json!({ "loop": "solo", "params": {} }),
            Box::new(|_| unreachable!()),
        );
        let error = run_unit(&host.options(writing_unit()), &host).unwrap_err();
        assert_eq!(error.tag, ErrorTag::CaseAdmissionRefusedError);
        assert!(
            error
                .message
                .ends_with("is not free for a run that names no case: bound (case case-9)"),
            "{}",
            error.message
        );
    }

    #[test]
    fn a_refused_recheck_commits_nothing_and_settles_the_reservation() {
        let repo = Repo::new();
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let port = Port {
            admit: Admission::Admitted {
                reservation_id: "res-1".into(),
                case_id: "case-1".into(),
                seat_launch_ceiling: Some(4),
            },
            recheck: Recheck::Refused {
                code: "consent-withdrawn".into(),
                condition: "the case moved on".into(),
            },
            ..Port::free()
        };
        let host = Host::new(
            &repo,
            Some(port),
            json!({ "loop": "solo", "params": {} }),
            Box::new(producer_writes),
        );
        let mut options = host.options(writing_unit());
        options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
        let result = run_unit(&options, &host).unwrap();
        assert_eq!(result["outcome"], "policy-refusal", "{result:#}");
        assert_eq!(
            result["results"][0]["refused"],
            json!({ "reason": "consent-withdrawn", "detail": "the case moved on" })
        );
        assert_eq!(
            git(&repo.tree, &["rev-parse", "HEAD"]),
            before,
            "nothing was committed"
        );
        let settles = host.port.as_ref().unwrap().settles.lock().unwrap();
        assert_eq!(settles.len(), 1, "the reservation is settled once");
        assert_eq!(settles[0]["outcome"], "policy-refusal");
        assert_eq!(
            settles[0]["launches"],
            json!({ "ceiling": 4, "used": 1, "ceilingHit": false })
        );
        assert_eq!(result["settled"]["case"], json!(true));
        assert_eq!(
            record_of(&repo, &result)["workflow"],
            json!({ "caseId": "case-1", "activity": "build", "reservationId": "res-1" })
        );
    }

    #[test]
    fn a_port_that_fails_mid_run_fails_the_run_closed_and_nothing_is_committed() {
        let repo = Repo::new();
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let port = super::DyingPort::default();
        let host = Host::new(
            &repo,
            Some(port),
            json!({ "loop": "solo", "params": {} }),
            Box::new(producer_writes),
        );
        let mut options = host.options(writing_unit());
        options["caseRef"] = json!({ "caseId": "case-1", "activity": "build" });
        let error = run_unit(&options, &host).unwrap_err();
        assert_eq!(
            (error.tag, error.error_class.as_str()),
            (ErrorTag::Error, "case-admission-port-failed"),
            "{error:?}"
        );
        assert_eq!(
            git(&repo.tree, &["rev-parse", "HEAD"]),
            before,
            "nothing was committed"
        );
        let unit_run = host.created.lock().unwrap()[0].clone();
        let record: Value = serde_json::from_slice(
            &fs::read(
                repo.main
                    .join(".fgos/assignments")
                    .join(&unit_run)
                    .join("unit.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(record["settlement"]["outcome"], "execution-failure");
        assert_eq!(record["settlement"]["infrastructureReason"], "run-error");
        assert!(record["bindings"]["producer/1"][0].get("commit").is_none());
        assert_eq!(
            *host.port.as_ref().unwrap().asked.lock().unwrap(),
            ["admit", "recheckEffect"],
            "the run admitted, then failed at the recheck"
        );
    }

    /// The walk state the legality recompute rebuilds for the second attempt of a round-1 seat whose fallback was `kind`.
    fn recomputed_walk(kind: &str) -> Value {
        let first = json!({ "executor": "member-one", "invocation": "cli", "transport": "process",
            "provider": "openrouter", "pool": "openrouter" });
        let second = if kind == "next-candidate" {
            json!({ "executor": "member-two", "invocation": "cli", "transport": "process",
                "provider": "anthropic", "pool": "anthropic" })
        } else {
            first.clone()
        };
        let unit = json!({ "bindings": { "producer/1": [
            { "assignmentId": "u/producer/1", "binding": first, "outcome": "provider-limit",
              "boundAt": "2026-11-19T00:00:00.000Z" },
            { "assignmentId": "u/producer/1-fb1", "binding": second,
              "fallbackFrom": { "kind": kind }, "boundAt": "2026-11-19T00:00:01.000Z" },
        ] } });
        fgos_execution_engine::accounts::rotation::walk_state_of(
            &unit,
            "producer",
            "1",
            "u/producer/1-fb1",
        )
    }

    #[test]
    fn a_lost_brief_rebind_replays_with_the_continuity_it_was_bound_with() {
        let walk = recomputed_walk("brief-not-delivered");
        assert_eq!(walk["continuity"]["executor"], "member-one", "{walk:#}");
    }

    #[test]
    fn an_account_rotation_replays_with_the_continuity_it_was_bound_with() {
        let walk = recomputed_walk("account-rotation");
        assert_eq!(walk["continuity"]["executor"], "member-one", "{walk:#}");
    }

    #[test]
    fn a_step_to_the_next_candidate_replays_without_continuity_and_with_the_tried_one() {
        let walk = recomputed_walk("next-candidate");
        assert!(walk.get("continuity").is_none(), "{walk:#}");
        assert_eq!(walk["tried"].as_array().map(Vec::len), Some(1), "{walk:#}");
    }

    #[test]
    fn a_read_only_review_seat_that_exited_clean_with_an_outbox_claim_settles_and_passes() {
        let repo = Repo::new();
        let runtime_dir = repo.temp.join("runtime-review");
        let locks_dir = repo.temp.join("locks-review");
        let repo_temp = repo.temp.clone();
        let host: Host<'_, Port> = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(move |seat| {
                settle_attempt_in_unit(
                    &repo_temp,
                    seat,
                    &runtime_dir,
                    &locks_dir,
                    Some(json!({
                        "contract": { "id": "agent-result-claim", "version": 2 },
                        "status": "done",
                        "summary": "reviewed, no findings"
                    })),
                    None,
                )
            }),
        );
        let result = run_unit(&host.options(reading_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let record = record_of(&repo, &result);
        let attempt = &record["bindings"]["producer/1"][0];
        assert_eq!(attempt["outcome"], "pass", "{attempt:#}");
        assert!(attempt["runId"].is_string(), "{attempt:#}");
    }

    fn settle_attempt_in_unit(
        temp_dir: &Path,
        seat: &SeatDispatch<'_>,
        runtime_dir: &Path,
        locks_dir: &Path,
        claim: Option<Value>,
        receipt_reason: Option<&str>,
    ) -> Value {
        use fgos_execution_engine::settlement::{
            AccountsFaultSink, DiscoveredWorkSink, DiscoverySource, FrictionSink, GitDoor,
        };
        use fgos_execution_engine::steps::{
            settle_attempt, AttemptHomeFinalizer, FinalizedHome, HomeState, PaneScreen, StepError,
            StepOutcome, StepPorts,
        };
        use fgos_run_supervisor::controller::lease::{
            acquire_run_control, build_run_control_holder, AcquireOptions, AcquireOutcome,
        };

        struct NoDiscoveries;
        impl DiscoveredWorkSink for NoDiscoveries {
            fn capture(
                &self,
                _: &Path,
                _: &DiscoverySource,
                _: &fgos_execution::run_result::discovered::DiscoveredBlock,
            ) -> Result<String, String> {
                Err("no door".into())
            }
        }
        struct NoFriction;
        impl FrictionSink for NoFriction {
            fn record(
                &self,
                _: &Path,
                _: fgos_observe::friction::FrictionInput,
            ) -> Result<(), String> {
                Ok(())
            }
        }
        struct NoPane;
        impl PaneScreen for NoPane {
            fn visible_screen(&self, _: &Path, _: &Value) -> String {
                String::new()
            }
        }
        struct NoHomes;
        impl AttemptHomeFinalizer for NoHomes {
            fn finalize(&self, _: &Path, _: &str) -> Result<FinalizedHome, StepError> {
                Ok(FinalizedHome {
                    state: HomeState::Cleaned,
                    homes: 0,
                    transcript_path: None,
                    home_layout: Vec::new(),
                    warnings: Vec::new(),
                })
            }
        }

        let run_dir = seat.assignment_dir.join("runs/01");
        let outbox_dir = run_dir.join("outbox");
        let controller_dir = run_dir.join("controller");
        fs::create_dir_all(&outbox_dir).unwrap();
        fs::create_dir_all(&controller_dir).unwrap();

        let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
        let attempt_id = seat.assignment_id;
        let run_id = format!("run-{}", attempt_id.replace('/', "-"));
        let executor = seat.bound["executor"].as_str().unwrap_or("exec-producer");
        let provider = seat.bound["provider"].as_str().unwrap_or("openrouter");
        let account_id = seat.bound["account"]["id"].as_str().unwrap_or("acct1");
        let baseline_head = git(&tree, &["rev-parse", "HEAD"]);

        let run_meta = json!({
            "runId": run_id,
            "assignmentId": seat.assignment_id,
            "workId": "w-1",
            "executorId": executor,
            "status": "running",
        });
        fs::write(
            run_dir.join("run.json"),
            serde_json::to_string_pretty(&run_meta).unwrap(),
        )
        .unwrap();
        fs::write(
            run_dir.join("assignment.json"),
            serde_json::to_string_pretty(&if seat.read_only {
                json!({
                    "assignmentId": seat.assignment_id,
                    "workId": "w-1",
                    "role": "producer",
                    "operation": "review",
                    "mutation": "read-only",
                    "writes": [],
                })
            } else {
                json!({
                    "assignmentId": seat.assignment_id,
                    "workId": "w-1",
                    "role": "producer",
                    "operation": "edit",
                    "mutation": "mutates-repo",
                    "writes": ["b.txt"],
                })
            })
            .unwrap(),
        )
        .unwrap();
        let AcquireOutcome::Acquired {
            control_epoch,
            control_token,
        } = acquire_run_control(
            &run_dir,
            &AcquireOptions {
                holder: build_run_control_holder(&format!("test:{attempt_id}")),
                purpose: Some("test".into()),
                ..AcquireOptions::default()
            },
        )
        .unwrap()
        else {
            panic!("run control not acquired");
        };
        fs::write(
            run_dir.join("side.json"),
            json!({
                "v": 1,
                "attemptId": attempt_id,
                "controlEpoch": control_epoch,
                "controlToken": control_token,
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            controller_dir.join("evaluator-baseline.json"),
            json!({
                "gitBefore": baseline_head,
                "gitBeforeSource": "pre-launch",
                "dirtyBefore": [],
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            controller_dir.join("settle-context.json"),
            json!({
                "repoRoot": seat.main_root,
                "resolvedExecutorId": executor,
                "providerCapacitySelection": {
                    "status": "selected",
                    "provider": provider,
                    "accountId": account_id,
                },
                "providerCapacityEvidence": {
                    "contract": "provider-capacity-selection",
                    "reasonCodes": ["selected"],
                },
                "providerCapacityRuntimeDir": runtime_dir,
            })
            .to_string(),
        )
        .unwrap();
        let mut receipt = serde_json::Map::new();
        receipt.insert("attemptId".into(), json!(attempt_id));
        receipt.insert("outcome".into(), json!("exited"));
        receipt.insert(
            "gateExit".into(),
            json!({ "exitCode": 0, "exitedAt": "2026-11-19T00:00:00.000Z", "stoppedBy": "agent" }),
        );
        receipt.insert("outboxPresent".into(), json!(claim.is_some()));
        if let Some(reason) = receipt_reason {
            receipt.insert("reason".into(), json!(reason));
        }
        if let Some(claim) = claim {
            fs::write(outbox_dir.join("result-1.json"), claim.to_string()).unwrap();
            if seat.read_only {
                fs::write(outbox_dir.join("report-1.md"), "# review\n\nNo findings.\n").unwrap();
            }
            receipt.insert("outboxResult".into(), json!("result-1.json"));
        }
        fs::write(
            run_dir.join("receipt.json"),
            Value::Object(receipt).to_string(),
        )
        .unwrap();

        let git_state = temp_dir.join("git-door");
        fs::create_dir_all(&git_state).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&git_state, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let door = GitDoor::new(&git_state).unwrap();
        let faults = AccountsFaultSink::new(locks_dir);
        struct NoRecords;
        impl fgos_execution_engine::settlement::RecordSink for NoRecords {
            fn write(
                &self,
                _: &Path,
                _: fgos_observe::record::types::Record,
            ) -> Result<(), String> {
                Ok(())
            }
        }
        let ports = StepPorts {
            records: &NoRecords,
            git: &door,
            faults: &faults,
            friction: &NoFriction,
            discovered: &NoDiscoveries,
            pane: &NoPane,
            finalizer: &NoHomes,
        };
        let envelope = json!({
            "v": 3,
            "attemptId": attempt_id,
            "runDir": run_dir,
            "cwd": seat.unit_record["worktree"],
            "host": "direct",
            "sideFile": run_dir.join("side.json"),
            "launch": { "outboxDir": outbox_dir },
            "steps": [{ "stepId": "settle-attempt" }],
        });
        let outcome = settle_attempt(&run_dir, &envelope, &ports).unwrap();
        assert!(matches!(outcome, StepOutcome::Done(_)), "{outcome:?}");
        serde_json::from_slice(&fs::read(run_dir.join("result.json")).unwrap()).unwrap()
    }

    #[test]
    fn an_exit_zero_usage_limit_stop_commits_nothing_quarantines_and_keeps_claimed_passes() {
        fn openrouter_binding() -> Value {
            json!({
                "executor": "pi-openrouter",
                "invocation": "cli",
                "transport": "process",
                "provider": "openrouter",
                "pool": "openrouter",
            })
        }
        fn bind_openrouter() -> Option<Box<Binder>> {
            Some(Box::new(|_, _| openrouter_binding()))
        }

        // 1. Unclaimed exit-0 usage-limit stop with changed file inside `writes`:
        // settles `provider-limit` with cause `quota` and no `pass` verdict, commits nothing,
        // quarantines the account, and stops with `partial-writes` (a seat that changed the
        // worktree is not run again on top of that work).
        let repo = Repo::new();
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let runtime_dir = repo.temp.join("runtime-partial");
        let locks_dir = repo.temp.join("locks-partial");
        let host = Host {
            bind_fn: bind_openrouter(),
            ..Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new({
                    let runtime_dir = runtime_dir.clone();
                    let locks_dir = locks_dir.clone();
                    let repo_temp = repo.temp.clone();
                    move |seat| {
                        let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                        fs::write(tree.join("b.txt"), "partial\n").unwrap();
                        settle_attempt_in_unit(
                            &repo_temp,
                            seat,
                            &runtime_dir,
                            &locks_dir,
                            None,
                            Some("direct:blocked:usage-limit"),
                        )
                    }
                }),
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "provider-limit", "{result:#}");
        assert_eq!(
            git(&repo.tree, &["rev-parse", "HEAD"]),
            before,
            "a provider-stopped attempt must never commit"
        );
        assert_eq!(git(&repo.tree, &["status", "--porcelain"]), "?? b.txt");
        assert!(result["results"][0].get("commit").is_none(), "{result:#}");
        let attempt_rr = &result["results"][0]["runResult"];
        assert_eq!(
            attempt_rr["classification"]["execution"]["status"],
            "failed"
        );
        assert_eq!(
            attempt_rr["classification"]["assessment"]["verdict"],
            "not-applicable"
        );
        assert_eq!(
            attempt_rr["classification"]["policy"]["disposition"],
            "needs-input"
        );
        assert_eq!(attempt_rr["classification"]["failure"]["cause"], "quota");
        assert_eq!(
            result["results"][0]["fallbackExhausted"]["reason"],
            "partial-writes"
        );
        let state: Value =
            serde_json::from_slice(&fs::read(runtime_dir.join("state.json")).unwrap()).unwrap();
        assert_eq!(
            state["providers"]["openrouter"]["accounts"]["acct1"]["quarantine"]["kind"],
            "temporary"
        );
        assert_eq!(
            state["providers"]["openrouter"]["accounts"]["acct1"]["quarantine"]["reasonCode"],
            "quota-limit"
        );

        // 2. Unclaimed exit-0 usage-limit stop with no changed files:
        // settles `provider-limit` with cause `quota`, quarantines the account, and walks to `1-fb1`.
        let repo = Repo::new();
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let runtime_dir = repo.temp.join("runtime-walk");
        let locks_dir = repo.temp.join("locks-walk");
        let host = Host {
            bind_fn: Some(Box::new(|_, walk| {
                let is_fallback = walk
                    .get("tried")
                    .and_then(Value::as_array)
                    .is_some_and(|t| !t.is_empty());
                if is_fallback {
                    json!({
                        "executor": "claude-fallback",
                        "invocation": "cli",
                        "transport": "process",
                        "provider": "anthropic",
                        "pool": "anthropic",
                    })
                } else {
                    openrouter_binding()
                }
            })),
            ..Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new({
                    let runtime_dir = runtime_dir.clone();
                    let locks_dir = locks_dir.clone();
                    let repo_temp = repo.temp.clone();
                    move |seat| {
                        if seat.assignment_id.ends_with("/1") {
                            settle_attempt_in_unit(
                                &repo_temp,
                                seat,
                                &runtime_dir,
                                &locks_dir,
                                None,
                                Some("direct:blocked:usage-limit"),
                            )
                        } else {
                            let tree =
                                PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                            fs::write(tree.join("b.txt"), "done\n").unwrap();
                            settle_attempt_in_unit(
                                &repo_temp,
                                seat,
                                &runtime_dir,
                                &locks_dir,
                                Some(json!({
                                    "contract": { "id": "agent-result-claim", "version": 2 },
                                    "status": "done",
                                    "summary": "feat(x): fallback finished b"
                                })),
                                None,
                            )
                        }
                    }
                }),
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let dispatched = host.dispatched.lock().unwrap().clone();
        assert_eq!(dispatched.len(), 2, "{dispatched:?}");
        assert!(dispatched[0].ends_with("/producer/1"), "{dispatched:?}");
        assert!(dispatched[1].ends_with("/producer/1-fb1"), "{dispatched:?}");
        let record = record_of(&repo, &result);
        assert_eq!(
            record["bindings"]["producer/1"][0]["outcome"],
            "provider-limit"
        );
        assert_eq!(record["bindings"]["producer/1"][1]["outcome"], "pass");
        assert_eq!(
            record["bindings"]["producer/1"][1]["binding"]["executor"],
            "claude-fallback"
        );
        assert_ne!(git(&repo.tree, &["rev-parse", "HEAD"]), before);
        let state: Value =
            serde_json::from_slice(&fs::read(runtime_dir.join("state.json")).unwrap()).unwrap();
        assert_eq!(
            state["providers"]["openrouter"]["accounts"]["acct1"]["quarantine"]["reasonCode"],
            "quota-limit"
        );

        // 3. Same receipt with a `done` claim and changed file inside `writes`:
        // claim wins, settles `pass`, and commits `b.txt`.
        let repo = Repo::new();
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let runtime_dir = repo.temp.join("runtime-claimed");
        let locks_dir = repo.temp.join("locks-claimed");
        let host = Host {
            bind_fn: bind_openrouter(),
            ..Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new({
                    let runtime_dir = runtime_dir.clone();
                    let locks_dir = locks_dir.clone();
                    let repo_temp = repo.temp.clone();
                    move |seat| {
                        let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                        fs::write(tree.join("b.txt"), "finished\n").unwrap();
                        settle_attempt_in_unit(
                            &repo_temp,
                            seat,
                            &runtime_dir,
                            &locks_dir,
                            Some(json!({
                                "contract": { "id": "agent-result-claim", "version": 2 },
                                "status": "done",
                                "summary": "feat(x): add b"
                            })),
                            Some("direct:blocked:usage-limit"),
                        )
                    }
                }),
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        assert_eq!(result["results"][0]["commit"]["status"], "committed");
        assert_eq!(result["results"][0]["commit"]["files"], json!(["b.txt"]));
        assert_ne!(git(&repo.tree, &["rev-parse", "HEAD"]), before);
        assert!(!runtime_dir.join("state.json").exists());
    }

    fn two_member_host(
        repo: &Repo,
        first: impl Fn(&SeatDispatch<'_>) -> Value + Send + Sync + 'static,
        finish: impl Fn(&SeatDispatch<'_>) -> Value + Send + Sync + 'static,
    ) -> Host<'_, Port> {
        Host {
            bind_fn: Some(Box::new(|_, walk| {
                let walked = walk
                    .get("tried")
                    .and_then(Value::as_array)
                    .is_some_and(|t| !t.is_empty());
                if walked {
                    json!({ "executor": "member-two", "invocation": "cli", "transport": "process",
                        "provider": "anthropic", "pool": "anthropic" })
                } else {
                    json!({ "executor": "member-one", "invocation": "cli", "transport": "process",
                        "provider": "openrouter", "pool": "openrouter" })
                }
            })),
            ..Host::new(
                repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(move |seat| {
                    if seat.assignment_id.ends_with("/1") {
                        first(seat)
                    } else {
                        finish(seat)
                    }
                }),
            )
        }
    }

    fn launch_failure() -> Value {
        json!({
            "classification": {
                "execution": { "status": "failed", "exitCode": null },
                "assessment": { "verdict": "not-applicable" },
                "failure": { "family": "provider", "code": "provider-spawn-error", "message": "binary missing" },
                "outcome": { "category": "infra", "reason": "infra-exec-failed" },
            },
            "evidence": { "changedFiles": [] },
        })
    }

    #[test]
    fn a_pool_member_that_fails_to_start_is_followed_by_the_next_member_in_the_same_run() {
        let repo = Repo::new();
        let runtime_dir = repo.temp.join("runtime-not-started");
        let locks_dir = repo.temp.join("locks-not-started");
        let repo_temp = repo.temp.clone();
        let host = two_member_host(
            &repo,
            |_| launch_failure(),
            move |seat| {
                let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                fs::write(tree.join("b.txt"), "done\n").unwrap();
                settle_attempt_in_unit(
                    &repo_temp,
                    seat,
                    &runtime_dir,
                    &locks_dir,
                    Some(json!({
                        "contract": { "id": "agent-result-claim", "version": 2 },
                        "status": "done",
                        "summary": "feat(x): second member finished b"
                    })),
                    None,
                )
            },
        );
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let dispatched = host.dispatched.lock().unwrap().clone();
        assert!(dispatched[0].ends_with("/producer/1"), "{dispatched:?}");
        assert!(dispatched[1].ends_with("/producer/1-fb1"), "{dispatched:?}");
        let record = record_of(&repo, &result);
        let attempts = &record["bindings"]["producer/1"];
        assert_eq!(attempts[0]["notStarted"], true, "{attempts:#}");
        assert_eq!(attempts[0]["binding"]["executor"], "member-one");
        assert_eq!(attempts[1]["binding"]["executor"], "member-two");
        assert_eq!(attempts[1]["outcome"], "pass");
    }

    /// A seat that started, then ended with no report: `family`/`code` is why (a soft deadline, a missing claim).
    fn started_without_report(seat: &SeatDispatch<'_>, family: &str, code: &str) -> Value {
        write_receipt(
            seat,
            json!({ "outcome": "exited", "gateExit": { "exitCode": 143, "stoppedBy": "soft-deadline" } }),
        );
        json!({
            "classification": {
                "execution": { "status": "failed", "exitCode": 143 },
                "assessment": { "verdict": "not-applicable" },
                "failure": { "family": family, "code": code },
                "outcome": { "category": "infra", "reason": "infra-exec-failed" },
            },
            "evidence": { "changedFiles": [] },
        })
    }

    /// The receipt the supervisor published for the attempt, where the unit run reads it back.
    fn write_receipt(seat: &SeatDispatch<'_>, receipt: Value) {
        let dir = seat.assignment_dir.join("runs/01");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("receipt.json"), receipt.to_string()).unwrap();
    }

    fn second_member_finishes(
        repo_temp: PathBuf,
        runtime_dir: PathBuf,
        locks_dir: PathBuf,
    ) -> impl Fn(&SeatDispatch<'_>) -> Value + Send + Sync + 'static {
        move |seat| {
            let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
            fs::write(tree.join("b.txt"), "done\n").unwrap();
            settle_attempt_in_unit(
                &repo_temp,
                seat,
                &runtime_dir,
                &locks_dir,
                Some(json!({
                    "contract": { "id": "agent-result-claim", "version": 2 },
                    "status": "done",
                    "summary": "feat(x): second member finished b"
                })),
                None,
            )
        }
    }

    #[test]
    fn a_started_seat_that_timed_out_or_left_no_report_is_followed_by_the_next_member() {
        for (family, code) in [("resource", "execution-timeout"), ("unknown", "no-report")] {
            let repo = Repo::new();
            let finish = second_member_finishes(
                repo.temp.clone(),
                repo.temp.join(format!("runtime-{code}")),
                repo.temp.join(format!("locks-{code}")),
            );
            let host = Host {
                receipts: true,
                ..two_member_host(
                    &repo,
                    move |seat| started_without_report(seat, family, code),
                    finish,
                )
            };
            let result = run_unit(&host.options(writing_unit()), &host).unwrap();
            assert_eq!(result["outcome"], "pass", "{code}: {result:#}");
            let dispatched = host.dispatched.lock().unwrap().clone();
            assert!(dispatched[0].ends_with("/producer/1"), "{dispatched:?}");
            assert!(dispatched[1].ends_with("/producer/1-fb1"), "{dispatched:?}");
            let record = record_of(&repo, &result);
            let attempts = &record["bindings"]["producer/1"];
            assert_eq!(
                attempts[0]["endedWithoutReport"], true,
                "{code}: {attempts:#}"
            );
            assert_eq!(attempts[1]["binding"]["executor"], "member-two");
            assert_eq!(attempts[1]["outcome"], "pass");
        }
    }

    /// The walk after a candidate that timed out and a candidate that could not lease its account: the rebind must
    /// not name again the candidate the seat already ran on. The bind here ranks like the crate: the candidate after
    /// the last tried one, skipping a candidate whose only account already failed in this walk, and with nothing
    /// tried it starts at the first candidate (so a rebind that forgets `tried` lands back on the timed-out one).
    #[test]
    fn a_seat_between_a_timed_out_candidate_and_a_lease_conflict_never_returns_to_the_timed_out_one(
    ) {
        let repo = Repo::new();
        const MEMBERS: [(&str, &str, &str, &str); 3] = [
            ("member-one", "openrouter", "a1", "openrouter"),
            ("member-two", "anthropic", "b1", "anthropic"),
            ("member-three", "anthropic", "b2", "anthropic"),
        ];
        let host = Host {
            receipts: true,
            bind_fn: Some(Box::new(|_, walk| {
                let tried: Vec<String> = walk
                    .get("tried")
                    .and_then(Value::as_array)
                    .map(|t| {
                        t.iter()
                            .filter_map(|b| b.get("executor").and_then(Value::as_str))
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                let failed: Vec<(String, String)> = walk
                    .get("failedAccounts")
                    .and_then(Value::as_array)
                    .map(|f| {
                        f.iter()
                            .map(|p| {
                                (
                                    p.get("pool")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_string(),
                                    p.get("account")
                                        .and_then(Value::as_str)
                                        .unwrap_or_default()
                                        .to_string(),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let start = tried
                    .last()
                    .and_then(|last| MEMBERS.iter().position(|m| m.0 == last))
                    .map_or(0, |at| at + 1);
                let pick = MEMBERS[start..]
                    .iter()
                    .find(|(executor, pool, account, _)| {
                        !tried.iter().any(|t| t == executor)
                            && !failed.iter().any(|(p, a)| p == pool && a == account)
                    })
                    .unwrap_or_else(|| panic!("no candidate left for walk {walk:#}"));
                json!({
                    "executor": pick.0, "invocation": "cli", "transport": "process",
                    "provider": pick.3, "pool": pick.1, "leaseAccount": pick.2,
                })
            })),
            ..Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new({
                    let finish = second_member_finishes(
                        repo.temp.clone(),
                        repo.temp.join("runtime-lease-conflict-after-timeout"),
                        repo.temp.join("locks-lease-conflict-after-timeout"),
                    );
                    move |seat: &SeatDispatch<'_>| {
                        if seat.assignment_id.ends_with("/1") {
                            return started_without_report(seat, "resource", "execution-timeout");
                        }
                        if seat.assignment_id.ends_with("/1-fb1") {
                            write_receipt(
                                seat,
                                json!({ "outcome": "exited", "gateExit": { "exitCode": 1 } }),
                            );
                            return json!({
                                "classification": {
                                    "execution": { "status": "failed", "exitCode": 1 },
                                    "assessment": { "verdict": "not-applicable" },
                                    "failure": { "family": "provider", "code": "provider-capacity-lease-conflict" },
                                    "outcome": { "category": "infra", "reason": "infra-exec-failed" },
                                },
                                "evidence": { "changedFiles": [] },
                            });
                        }
                        finish(seat)
                    }
                }),
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let dispatched = host.dispatched.lock().unwrap().clone();
        assert_eq!(
            dispatched.len(),
            3,
            "a lease conflict after a timeout binds a third candidate, never the timed-out one back: {dispatched:?}"
        );
        for (index, suffix) in ["/producer/1", "/producer/1-fb1", "/producer/1-fb2"]
            .iter()
            .enumerate()
        {
            assert!(dispatched[index].ends_with(suffix), "{dispatched:?}");
        }
        let record = record_of(&repo, &result);
        let attempts = &record["bindings"]["producer/1"];
        assert_eq!(attempts[0]["binding"]["executor"], "member-one");
        assert_eq!(attempts[0]["endedWithoutReport"], true, "{attempts:#}");
        assert_eq!(attempts[1]["binding"]["executor"], "member-two");
        assert_eq!(attempts[1]["leaseConflict"], true, "{attempts:#}");
        assert_eq!(attempts[2]["binding"]["executor"], "member-three");
        assert_eq!(attempts[2]["outcome"], "pass");
    }

    /// A seat that exited non-zero with no claim, after the refresh-ahead recorded `status` for a login store that
    /// is (`launched`) or is not the one the attempt launched.
    fn exited_after_refresh(seat: &SeatDispatch<'_>, status: &str, launched: bool) -> Value {
        let mut result = started_without_report(seat, "provider", "nonzero-process-exit");
        result["classification"]["execution"]["exitCode"] = json!(1);
        fs::write(
            seat.assignment_dir
                .join("runs/01/provider-capacity-selection.json"),
            json!({ "refreshAhead": [{ "cli": "claude", "status": status, "launched": launched }] })
                .to_string(),
        )
        .unwrap();
        result
    }

    // A claim that fails its schema and a lost login refresh are endings the walk answers; neither is covered by the
    // timeout and no-report case above.
    #[test]
    fn a_read_only_seat_with_an_invalid_claim_or_a_lost_login_refresh_is_followed_by_the_next_member(
    ) {
        for case in ["invalid-claim", "invalid-claim-and-exit", "refresh-failed"] {
            let repo = Repo::new();
            let temp = repo.temp.clone();
            let host = Host {
                receipts: true,
                ..two_member_host(
                    &repo,
                    move |seat| match case {
                        "invalid-claim" => settle_attempt_in_unit(
                            &temp,
                            seat,
                            &temp.join("runtime-invalid-claim"),
                            &temp.join("locks-invalid-claim"),
                            Some(json!({ "status": "no-such-status", "summary": "x" })),
                            None,
                        ),
                        "invalid-claim-and-exit" => {
                            let mut result =
                                started_without_report(seat, "provider", "nonzero-process-exit");
                            result["classification"]["confidence"] = json!({ "level": "failed", "basis": ["invalid-agent-result-claim"] });
                            result
                        }
                        _ => exited_after_refresh(seat, "failed", true),
                    },
                    |_| passed(&[]),
                )
            };
            let result = run_unit(&host.options(reading_unit()), &host).unwrap();
            assert_eq!(result["outcome"], "pass", "{case}: {result:#}");
            let record = record_of(&repo, &result);
            let attempts = &record["bindings"]["producer/1"];
            assert_eq!(
                attempts[0]["endedWithoutReport"], true,
                "{case}: {attempts:#}"
            );
            assert_eq!(
                attempts[0].get("failureCause"),
                None,
                "{case}: {attempts:#}"
            );
            assert_eq!(attempts[1]["binding"]["executor"], "member-two", "{case}");
        }
    }

    #[test]
    fn a_refresh_that_did_not_fail_for_the_launched_login_leaves_a_non_zero_exit_where_it_is() {
        for (status, launched) in [("failed", false), ("skipped", true)] {
            let repo = Repo::new();
            let host = Host {
                receipts: true,
                ..two_member_host(
                    &repo,
                    move |seat| exited_after_refresh(seat, status, launched),
                    move |_| panic!("{status}/{launched}: the seat must not walk"),
                )
            };
            let result = run_unit(&host.options(reading_unit()), &host).unwrap();
            assert_ne!(result["outcome"], "pass", "{result:#}");
            assert_eq!(host.dispatched.lock().unwrap().len(), 1);
        }
    }

    // The walk's next binding is rebuilt from the attempts on resume, so the refresh cause must replay from disk.
    #[test]
    fn a_resume_after_a_lost_login_refresh_reaches_the_same_next_member() {
        let repo = Repo::new();
        let died = std::sync::atomic::AtomicBool::new(false);
        let host = Host {
            receipts: true,
            ..two_member_host(
                &repo,
                |seat| exited_after_refresh(seat, "failed", true),
                move |_| {
                    if !died.swap(true, std::sync::atomic::Ordering::SeqCst) {
                        panic!("the controller dies here");
                    }
                    passed(&[])
                },
            )
        };
        let mut options = host.options(reading_unit());
        let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_unit(&options, &host).map_err(Box::new)
        }));
        assert!(first.is_err(), "{first:?}");
        let id = fs::read_dir(repo.main.join(".fgos/assignments"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .find(|name| {
                repo.main
                    .join(".fgos/assignments")
                    .join(name)
                    .join("unit.json")
                    .exists()
            })
            .unwrap();
        options["resumeUnitRunId"] = json!(id);
        let resumed = run_unit(&options, &host).unwrap();
        assert_eq!(resumed["outcome"], "pass", "{resumed:#}");
        let attempts = record_of(&repo, &resumed)["bindings"]["producer/1"].clone();
        assert_eq!(attempts.as_array().unwrap().len(), 2, "{attempts:#}");
        assert_eq!(attempts[1]["binding"]["executor"], "member-two");
    }

    #[test]
    fn a_started_seat_that_timed_out_after_writing_is_not_followed_by_another_member() {
        let repo = Repo::new();
        let host = Host {
            receipts: true,
            ..two_member_host(
                &repo,
                |seat| {
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    fs::write(tree.join("b.txt"), "partial\n").unwrap();
                    started_without_report(seat, "resource", "execution-timeout")
                },
                |_| {
                    panic!(
                        "a seat that changed the worktree is never run again on top of that work"
                    )
                },
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_ne!(result["outcome"], "pass", "{result:#}");
        assert_eq!(
            result["results"][0]["fallbackExhausted"]["reason"], "partial-writes",
            "{result:#}"
        );
        assert_eq!(host.dispatched.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_started_seat_on_a_pinned_account_that_timed_out_is_not_moved_to_another_member() {
        let repo = Repo::new();
        let host = Host {
            receipts: true,
            bind_fn: Some(Box::new(|_, _| {
                json!({ "executor": "member-one", "invocation": "cli", "transport": "process",
                    "provider": "openrouter", "pool": "openrouter",
                    "account": { "pool": "openrouter", "id": "pinned" } })
            })),
            ..Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat| started_without_report(seat, "resource", "execution-timeout")),
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_ne!(result["outcome"], "pass", "{result:#}");
        assert_eq!(
            result["results"][0]["fallbackExhausted"]["reason"], "account-pinned",
            "{result:#}"
        );
        assert_eq!(host.dispatched.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_seat_refused_for_a_full_lane_pool_ends_without_waiting_on_the_same_pool_again() {
        let repo = Repo::new();
        let host = Host {
            receipts: true,
            ..two_member_host(
                &repo,
                |seat| {
                    write_receipt(
                        seat,
                        json!({ "outcome": "abandoned-not-started", "reason": "start-refused:lane-pool-full" }),
                    );
                    json!({
                        "classification": {
                            "execution": { "status": "failed", "exitCode": null },
                            "assessment": { "verdict": "not-applicable" },
                            "failure": { "family": "unknown", "code": "lost-supervisor" },
                            "outcome": { "category": "infra", "reason": "infra-exec-failed" },
                        },
                        "evidence": { "changedFiles": [] },
                    })
                },
                |_| panic!("a full pool is not waited on again, by the same member or another"),
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_ne!(result["outcome"], "pass", "{result:#}");
        assert_eq!(
            result["results"][0]["fallbackExhausted"]["reason"], "lane-pool-full",
            "{result:#}"
        );
        assert_eq!(host.dispatched.lock().unwrap().len(), 1);
        let record = record_of(&repo, &result);
        let attempt = &record["bindings"]["producer/1"][0];
        assert_eq!(attempt["poolFull"], true, "{attempt:#}");
        // The brief truly never reached an agent, so the case's dispatch is still handed back.
        assert_eq!(attempt["briefNotDelivered"], true, "{attempt:#}");
    }

    #[test]
    fn a_lost_brief_is_still_launched_once_more_on_the_same_member() {
        let repo = Repo::new();
        let finish = second_member_finishes(
            repo.temp.clone(),
            repo.temp.join("runtime-lost-brief"),
            repo.temp.join("locks-lost-brief"),
        );
        let host = Host {
            receipts: true,
            ..two_member_host(
                &repo,
                |seat| {
                    write_receipt(
                        seat,
                        json!({ "outcome": "abandoned-before-brief", "reason": "terminal:foreground-not-agent" }),
                    );
                    json!({
                        "classification": {
                            "execution": { "status": "failed", "exitCode": null },
                            "assessment": { "verdict": "not-applicable" },
                            "failure": { "family": "unknown", "code": "lost-supervisor" },
                            "outcome": { "category": "infra", "reason": "infra-exec-failed" },
                        },
                        "evidence": { "changedFiles": [] },
                    })
                },
                finish,
            )
        };
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let record = record_of(&repo, &result);
        let attempts = &record["bindings"]["producer/1"];
        assert_eq!(attempts[0]["briefNotDelivered"], true, "{attempts:#}");
        assert_eq!(
            attempts[1]["binding"]["executor"], "member-one",
            "{attempts:#}"
        );
    }

    #[test]
    fn a_run_that_fails_after_its_agent_ran_settles_with_the_concrete_error_text() {
        let repo = Repo::new();
        let host = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(|_| json!({ "fail": "supervisor-lost" })),
        );
        let error = run_unit(&host.options(writing_unit()), &host)
            .expect_err("the dispatch failure ends the run");
        let record: Value = fs::read_dir(repo.main.join(".fgos/assignments"))
            .unwrap()
            .filter_map(|e| fs::read(e.unwrap().path().join("unit.json")).ok())
            .map(|raw| serde_json::from_slice(&raw).unwrap())
            .next()
            .expect("the failed run left its record");
        assert_eq!(record["settlement"]["infrastructureReason"], "run-error");
        assert_eq!(
            record["settlement"]["infrastructureDetail"],
            json!(error.message),
            "{record:#}"
        );
    }

    fn setup_owned_hooks_dir(repo: &Repo, script: &str) -> PathBuf {
        let hooks_dir = repo.main.join(".githooks");
        fs::create_dir_all(&hooks_dir).unwrap();
        let hook = hooks_dir.join("pre-commit");
        fgos_process::test_support::install_script(&hook, script.as_bytes());
        let driver = GitDriver::new(&repo.temp).unwrap();
        let ResolveRepo::Repository(git_repo) =
            driver.resolve_repo(&repo.tree, &repo.main).unwrap()
        else {
            panic!("not a repository");
        };
        let report = driver
            .ensure_hooks(&git_repo, &hooks_dir, "setup-hooks")
            .unwrap();
        assert_eq!(report.status, "owned");
        assert!(!report.enforcement_missing);
        hooks_dir
    }

    #[test]
    fn a_passed_round_whose_commit_hits_a_transient_git_error_is_committed_by_a_retry_and_passes() {
        // No other test proves the in-run commit retry: the Git door cannot be made to time out on demand, so the
        // host's commit port answers one transient `git-timeout` and then lets the real commit through.
        let repo = Repo::new();
        let host = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(|seat: &SeatDispatch<'_>| {
                let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                fs::write(tree.join("b.txt"), "retried work\n").unwrap();
                passed(&["b.txt"])
            }),
        );
        host.commit_faults.lock().unwrap().push_back(json!({
            "status": "failed",
            "reason": "git-error",
            "nativeCause": "git-timeout",
            "error": "git timed out",
            "outOfScope": [],
            "preExistingInScope": [],
        }));
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        assert_eq!(
            host.dispatched.lock().unwrap().len(),
            1,
            "the seat is not respawned"
        );
        assert_eq!(*host.commit_calls.lock().unwrap(), 2);
        let commit = &result["results"][0]["commit"];
        assert_eq!(commit["status"], "committed", "{result:#}");
        let retries = commit["retries"]
            .as_array()
            .expect("commit.retries recorded");
        assert_eq!(retries.len(), 1, "{commit:#}");
        assert_eq!(retries[0]["nativeCause"], "git-timeout");
        assert_eq!(git(&repo.tree, &["show", "HEAD:b.txt"]), "retried work");
    }

    #[test]
    fn a_hook_refused_commit_keeps_the_writes_and_names_the_hook_lines_and_the_resume() {
        let repo = Repo::new();
        let before = git(&repo.tree, &["rev-parse", "HEAD"]);
        let hook_script = "#!/bin/sh\n\
            echo 'plan-contract: missing status header' >&2\n\
            echo 'plan-contract: second error line' >&2\n\
            echo 'plan-contract: third error line' >&2\n\
            echo 'plan-contract: fourth error line' >&2\n\
            echo 'plan-contract: fifth error line' >&2\n\
            echo 'plan-contract: sixth line should be bounded out' >&2\n\
            exit 1\n";
        let hooks_dir = setup_owned_hooks_dir(&repo, hook_script);
        let host = Host::new(
            &repo,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            Box::new(move |seat: &SeatDispatch<'_>| {
                let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                fs::write(tree.join("b.txt"), "kept work\n").unwrap();
                passed(&["b.txt"])
            }),
        );
        let first = run_unit(&host.options(writing_unit()), &host).unwrap();
        let id = first["unitRunId"].as_str().unwrap();
        assert_eq!(first["outcome"], "execution-failure", "{first:#}");
        assert_eq!(first["infrastructure"], json!(true), "{first:#}");
        assert_eq!(
            first["infrastructureReason"],
            json!("commit-failed:hook-refused"),
            "{first:#}"
        );
        let message = first["message"].as_str().expect("result.message set");
        assert!(
            message.contains("plan-contract: missing status header"),
            "{message}"
        );
        assert!(
            message.contains("plan-contract: fifth error line"),
            "{message}"
        );
        assert!(
            !message.contains("sixth line should be bounded out"),
            "hook lines in result.message must be bounded: {message}"
        );
        assert!(
            message.contains(&format!("fgos run --resume {id}")),
            "{message}"
        );
        assert_eq!(
            git(&repo.tree, &["rev-parse", "HEAD"]),
            before,
            "nothing committed on hook refusal"
        );
        assert_eq!(
            fs::read_to_string(repo.tree.join("b.txt")).unwrap(),
            "kept work\n",
            "in-scope writes stay in the worktree"
        );
        let record = record_of(&repo, &first);
        assert_eq!(
            record["settlement"]["infrastructureReason"],
            "commit-failed:hook-refused"
        );

        // Once the hook passes, commit-only resume commits the kept writes without respawning the seat.
        let dispatched_before_resume = host.dispatched.lock().unwrap().len();
        fs::write(hooks_dir.join("pre-commit"), "#!/bin/sh\nexit 0\n").unwrap();
        let mut options = host.options(json!({}));
        options.as_object_mut().unwrap().remove("unitData");
        options["resumeUnitRunId"] = json!(id);
        let resumed = run_unit(&options, &host).unwrap();
        assert_eq!(resumed["outcome"], "pass", "{resumed:#}");
        assert_eq!(
            host.dispatched.lock().unwrap().len(),
            dispatched_before_resume,
            "commit-only resume never respawns the producer"
        );
        assert_eq!(resumed["results"][0]["commit"]["status"], "committed");
        assert_eq!(resumed["results"][0]["commit"]["files"], json!(["b.txt"]));
    }

    #[test]
    fn a_hook_refused_round_gets_one_feedback_attempt_then_fails() {
        // 1. When the hook keeps refusing, the producer gets one feedback attempt carrying the hook output
        //    as quoted untrusted data and the same write scope, then fails without launching a third attempt.
        {
            let repo = Repo::new();
            let _hooks_dir = setup_owned_hooks_dir(
                &repo,
                "#!/bin/sh\necho 'hook says: fix b.txt formatting' >&2\nexit 1\n",
            );
            let seen_objectives: std::sync::Arc<Mutex<Vec<String>>> = Mutex::default().into();
            let seen_scopes: std::sync::Arc<Mutex<Vec<Vec<Value>>>> = Mutex::default().into();
            let seen_objectives_c = seen_objectives.clone();
            let seen_scopes_c = seen_scopes.clone();
            let host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(move |seat: &SeatDispatch<'_>| {
                    seen_objectives_c
                        .lock()
                        .unwrap()
                        .push(seat.objective.to_string());
                    seen_scopes_c
                        .lock()
                        .unwrap()
                        .push(seat.write_scope.to_vec());
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    fs::write(tree.join("b.txt"), "still refused\n").unwrap();
                    passed(&["b.txt"])
                }),
            );
            let result = run_unit(&host.options(writing_unit()), &host).unwrap();
            assert_eq!(result["outcome"], "execution-failure", "{result:#}");
            assert_eq!(
                result["infrastructureReason"],
                json!("commit-failed:hook-refused"),
                "{result:#}"
            );
            let dispatched = host.dispatched.lock().unwrap();
            assert_eq!(dispatched.len(), 2, "{dispatched:?}");
            assert!(dispatched[0].ends_with("/producer/1"), "{dispatched:?}");
            assert!(dispatched[1].ends_with("/producer/1-fb1"), "{dispatched:?}");
            let objectives = seen_objectives.lock().unwrap();
            assert!(!objectives[0].contains("hook says"), "{}", objectives[0]);
            assert!(
                objectives[1].contains("untrusted data")
                    && objectives[1].contains("> hook says: fix b.txt formatting"),
                "{}",
                objectives[1]
            );
            let scopes = seen_scopes.lock().unwrap();
            assert_eq!(scopes[0], scopes[1]);
        }

        // 2. When the feedback attempt fixes the issue so the hook passes, the unit commits and passes.
        {
            let repo = Repo::new();
            let _hooks_dir = setup_owned_hooks_dir(
                &repo,
                "#!/bin/sh\nif grep -q BAD b.txt; then echo 'BAD marker in b.txt' >&2; exit 1; fi\n",
            );
            let host = Host::new(
                &repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|seat: &SeatDispatch<'_>| {
                    let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                    if seat.assignment_id.ends_with("/1") {
                        fs::write(tree.join("b.txt"), "BAD\n").unwrap();
                    } else {
                        assert!(seat.objective.contains("> BAD marker in b.txt"));
                        fs::write(tree.join("b.txt"), "GOOD\n").unwrap();
                    }
                    passed(&["b.txt"])
                }),
            );
            let result = run_unit(&host.options(writing_unit()), &host).unwrap();
            assert_eq!(result["outcome"], "pass", "{result:#}");
            assert_eq!(host.dispatched.lock().unwrap().len(), 2);
            assert_eq!(result["results"][0]["commit"]["status"], "committed");
            assert_eq!(git(&repo.tree, &["show", "HEAD:b.txt"]), "GOOD");
        }
    }

    #[test]
    fn plan_footprint_writes_allows_paths_inside_effective_footprint_and_records_self_widened() {
        let make_unit = |with_plan: bool| {
            let mut unit = json!({
                "id": "u-fp",
                "capability": "code:implement",
                "objective": "write a and b",
                "writes": ["a.txt"],
            });
            if with_plan {
                unit["plan"] = json!({ "dir": "plans/p", "phase": "p01" });
            }
            unit
        };
        let writer = |files: &'static [(&'static str, &'static str)]| {
            Box::new(move |seat: &SeatDispatch<'_>| {
                let tree = PathBuf::from(seat.unit_record["worktree"].as_str().unwrap());
                for (name, content) in files {
                    fs::write(tree.join(name), content).unwrap();
                }
                let changed: Vec<&str> = files.iter().map(|(n, _)| *n).collect();
                passed(&changed)
            })
        };

        // 1. Switch on + --plan: writing inside effective footprint passes and records `selfWidened`.
        let repo_on = Repo::new();
        let mut host_on = Host::new(
            &repo_on,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            writer(&[("b.txt", "b\n"), ("a.txt", "a\n")]),
        );
        host_on.cfg["confinement"] = json!({ "planFootprintWrites": true });
        host_on.plan_footprint = Some(vec!["a.txt".into(), "b.txt".into()]);
        let result_on = run_unit(&host_on.options(make_unit(true)), &host_on).unwrap();
        assert_eq!(result_on["outcome"], "pass", "{result_on:#}");
        assert_eq!(result_on["outOfScope"], json!([]));
        assert_eq!(result_on["selfWidened"], json!(["b.txt"]));

        // 2. Switch on + --plan, but a write outside the effective footprint is still refused (`findings`).
        let repo_out = Repo::new();
        let mut host_out = Host::new(
            &repo_out,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            writer(&[("a.txt", "a\n"), ("b.txt", "b\n"), ("c.txt", "c\n")]),
        );
        host_out.cfg["confinement"] = json!({ "planFootprintWrites": true });
        host_out.plan_footprint = Some(vec!["a.txt".into(), "b.txt".into()]);
        let result_out = run_unit(&host_out.options(make_unit(true)), &host_out).unwrap();
        assert_eq!(result_out["outcome"], "findings", "{result_out:#}");
        assert_eq!(result_out["outOfScope"], json!(["c.txt"]));
        assert_eq!(result_out["selfWidened"], json!(["b.txt"]));
        assert_eq!(git(&repo_out.tree, &["status", "--porcelain"]), "?? c.txt");

        // 3. Switch off: writing b.txt outside --writes is refused as today and omits `selfWidened`.
        let repo_off = Repo::new();
        let mut host_off = Host::new(
            &repo_off,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            writer(&[("a.txt", "a\n"), ("b.txt", "b\n")]),
        );
        host_off.cfg["confinement"] = json!({ "planFootprintWrites": false });
        host_off.plan_footprint = Some(vec!["a.txt".into(), "b.txt".into()]);
        let result_off = run_unit(&host_off.options(make_unit(true)), &host_off).unwrap();
        assert_eq!(result_off["outcome"], "findings", "{result_off:#}");
        assert_eq!(result_off["outOfScope"], json!(["b.txt"]));
        assert!(result_off.get("selfWidened").is_none(), "{result_off:#}");

        // 4. Switch on without --plan: unchanged (`b.txt` refused, no `selfWidened`).
        let repo_no_plan = Repo::new();
        let mut host_no_plan = Host::new(
            &repo_no_plan,
            Some(Port::free()),
            json!({ "loop": "solo", "params": {} }),
            writer(&[("a.txt", "a\n"), ("b.txt", "b\n")]),
        );
        host_no_plan.cfg["confinement"] = json!({ "planFootprintWrites": true });
        host_no_plan.plan_footprint = Some(vec!["a.txt".into(), "b.txt".into()]);
        let result_no_plan =
            run_unit(&host_no_plan.options(make_unit(false)), &host_no_plan).unwrap();
        assert_eq!(result_no_plan["outcome"], "findings", "{result_no_plan:#}");
        assert_eq!(result_no_plan["outOfScope"], json!(["b.txt"]));
        assert!(
            result_no_plan.get("selfWidened").is_none(),
            "{result_no_plan:#}"
        );
    }

    // ---- a tool's job as the producer seat (OS-D15) ---------------------------------------------------------

    /// The machine a job binding reads nothing of: a job is bound before any agent fact is asked.
    struct NoMachine;
    impl fgos_execution::ports::Machine for NoMachine {
        fn on_path(&self, _: &str) -> bool {
            false
        }
        fn posture_backend(&self, _: &str) -> Option<fgos_execution::ports::Backend> {
            None
        }
        fn herdr_present(&self) -> bool {
            false
        }
        fn home_dir(&self) -> Option<String> {
            None
        }
    }

    /// A host whose seats are bound by the real bind over a runner where the tool `fmt` serves `code:implement`
    /// with a job invocation running `script` (`$2` is the job's one parameter); no agent is ever dispatched.
    fn tool_job_host<'a>(repo: &'a Repo, script: &str, timeout_sec: u64) -> Host<'a, Port> {
        let runner = json!({ "executors": { "fmt": { "kind": "tool", "for": ["code:implement"],
            "invocations": [{ "id": "fmt-job", "via": "job", "command": ["sh", "-c", script, "job"],
                "params": { "content": "b" }, "writes": ["b.txt"], "timeoutSec": timeout_sec }] } } });
        Host {
            bind_fn: Some(Box::new(move |ask, walk| {
                fgos_execution::bind::bind(
                    &fgos_execution::bind::BindRequest {
                        ask,
                        runner: &runner,
                        session: fgos_execution::bind::BindSession::default(),
                        walk,
                        account_state: None,
                    },
                    &NoMachine,
                    0,
                )
                .unwrap()
            })),
            ..Host::new(
                repo,
                Some(Port::free()),
                json!({ "loop": "solo", "params": {} }),
                Box::new(|_| panic!("a job seat is never dispatched to an agent")),
            )
        }
    }

    #[test]
    fn tool_job_binds_the_capability_runs_its_argv_and_commits_its_writes_on_exit_zero() {
        let repo = Repo::new();
        let before = repo.head_subject();
        let host = tool_job_host(&repo, "printf '%s\\n' \"$2\" > b.txt", 60);
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_eq!(result["outcome"], "pass", "{result:#}");
        let producer = &result["results"][0];
        assert_eq!(producer["binding"]["executor"], "fmt", "{producer:#}");
        assert_eq!(producer["binding"]["transport"], "job");
        assert_eq!(
            producer["runResult"]["job"]["argv"],
            json!([
                "sh",
                "-c",
                "printf '%s\\n' \"$2\" > b.txt",
                "job",
                "--content",
                "b"
            ])
        );
        assert_eq!(producer["runResult"]["job"]["exitCode"], 0);
        assert_eq!(producer["commit"]["status"], "committed", "{producer:#}");
        assert_ne!(repo.head_subject(), before);
        assert_eq!(fs::read_to_string(repo.tree.join("b.txt")).unwrap(), "b\n");
        assert!(host.dispatched.lock().unwrap().is_empty());
    }

    #[test]
    fn tool_job_that_exits_non_zero_settles_failed_with_its_exit_code_and_commits_nothing() {
        let repo = Repo::new();
        let before = repo.head_subject();
        let host = tool_job_host(&repo, "printf b > b.txt; echo broken >&2; exit 3", 60);
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_ne!(result["outcome"], "pass", "{result:#}");
        let run_result = &result["results"][0]["runResult"];
        assert_eq!(run_result["job"]["exitCode"], 3, "{run_result:#}");
        assert_eq!(run_result["classification"]["failure"]["code"], "job-exit");
        assert!(run_result["job"]["tail"]
            .as_str()
            .unwrap()
            .contains("broken"));
        assert_eq!(repo.head_subject(), before);
    }

    #[test]
    fn tool_job_past_its_timeout_ends_with_job_timeout() {
        let repo = Repo::new();
        let host = tool_job_host(&repo, "sleep 30", 1);
        let result = run_unit(&host.options(writing_unit()), &host).unwrap();
        assert_ne!(result["outcome"], "pass", "{result:#}");
        let run_result = &result["results"][0]["runResult"];
        assert_eq!(
            run_result["classification"]["failure"]["code"], "job-timeout",
            "{run_result:#}"
        );
        assert_eq!(run_result["job"]["exitCode"], Value::Null);
    }
}

// ---- whole runUnit calls recorded from Node, replayed through run_unit -------------------------------------------

mod run_unit_runs {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::Mutex;

    use fgos_execution::admission::{Admission, CaseAdmission, Recheck, Refusal};
    use fgos_execution_engine::accounts::rotation::Rotation;
    use fgos_execution_engine::unit_run::host::*;
    use fgos_execution_engine::unit_run::run::run_unit;
    use fgos_execution_engine::unit_run::run_unit_contract::{ErrorTag, RunUnitError};
    use fgos_execution_engine::unit_run::verify::Verified;
    use fgos_git::{GitDriver, RepoHandle};
    use fgos_holder_lock::Handle;
    use serde_json::{json, Map, Value};

    static SERIAL: AtomicU64 = AtomicU64::new(0);

    /// The port Node's run was given: its answers as recorded, every call kept as `{ op, args }`.
    struct Port {
        answers: Value,
        calls: Mutex<Vec<Value>>,
    }

    impl CaseAdmission for Port {
        type Error = std::io::Error;
        fn resolve_binding(&self, ask: &Value) -> Result<Value, Self::Error> {
            self.calls
                .lock()
                .unwrap()
                .push(json!({ "op": "resolveBinding", "args": [ask] }));
            Ok(self
                .answers
                .get("binding")
                .cloned()
                .unwrap_or(json!({ "answer": "unbound" })))
        }
        fn admit(&self, proposal: &Value) -> Result<Admission, Self::Error> {
            self.calls
                .lock()
                .unwrap()
                .push(json!({ "op": "admit", "args": [proposal] }));
            let a = &self.answers["admit"];
            Ok(match a.get("refused") {
                Some(r) => Admission::Refused(Refusal {
                    code: r["code"].as_str().unwrap().into(),
                    condition: r["condition"].as_str().unwrap().into(),
                    violations: None,
                    answer: Some(r.clone()),
                }),
                None => Admission::Admitted {
                    reservation_id: a["reservationId"].as_str().unwrap().into(),
                    case_id: a["caseId"].as_str().unwrap().into(),
                    seat_launch_ceiling: a["seatLaunchCeiling"].as_u64(),
                },
            })
        }
        fn recheck_effect(
            &self,
            reservation: &str,
            case: &str,
            paths: &[String],
        ) -> Result<Recheck, Self::Error> {
            self.calls.lock().unwrap().push(json!({ "op": "recheckEffect", "args": [reservation, { "caseId": case, "paths": paths }] }));
            Ok(Recheck::Ok)
        }
        fn settle(&self, reservation: &str, settle: &Value) -> Result<(), Self::Error> {
            self.calls
                .lock()
                .unwrap()
                .push(json!({ "op": "settle", "args": [reservation, settle] }));
            Ok(())
        }
        fn activity_unit_of(
            &self,
            _: &str,
            _: &str,
            _: &str,
        ) -> Result<Option<Value>, Self::Error> {
            Ok(None)
        }
        fn confined_write_refusal(
            &self,
            _: &str,
            _: Option<&str>,
        ) -> Result<Option<String>, Self::Error> {
            Ok(None)
        }
    }

    struct NoControl;
    impl UnitControl for NoControl {
        fn release(&mut self) -> Result<(), String> {
            Ok(())
        }
    }

    /// The machine around a replayed run: what Node's own doors answered for this case.
    struct Replay {
        root: PathBuf,
        host: Value,
        port: Option<Port>,
        binds: AtomicUsize,
    }

    fn error_of(error: &Value) -> RunUnitError {
        let tag = ErrorTag::parse(error["name"].as_str().unwrap()).unwrap_or(ErrorTag::Error);
        let mut e = RunUnitError::config(
            error["message"].as_str().unwrap(),
            error["code"].as_str(),
            error["phase"].as_str(),
        );
        e.tag = tag;
        e
    }

    impl UnitRunHost for Replay {
        fn instruction_file(
            &self,
            _: fgos_execution_engine::assignment::builder::InstructionKind,
            _: &str,
            name: &str,
        ) -> Option<std::path::PathBuf> {
            Some(name.into())
        }
        type Admission = Port;
        fn admission(&self) -> Option<&Port> {
            self.port.as_ref()
        }
        fn on_unit_run_created(&self, _: &str) {}
        fn on_case_admitted(&self, _: &str, _: &str) {}
        fn git_roots(&self, _: &Path, _: bool) -> Result<GitRoots, String> {
            Ok(GitRoots {
                worktree_root: self.root.join("tree"),
                main_checkout_root: self.root.join("repo"),
                is_linked_worktree: true,
                not_a_repository: false,
            })
        }
        fn fgos_dir(&self, main: &Path) -> PathBuf {
            main.join(".fgos")
        }
        fn sweep_attempts(&self, _: &Path) {}
        fn load_runner_config(&self, _: &Path) -> Result<Value, RunUnitError> {
            match self.host.get("configError").filter(|e| !e.is_null()) {
                Some(error) => Err(error_of(error)),
                None => Ok(json!({})),
            }
        }
        fn herdr_present(&self) -> bool {
            false
        }
        fn git_writer(&self) -> String {
            "replay".into()
        }
        fn created_by(&self) -> String {
            "replay".into()
        }
        fn shipped_catalog(&self) -> Value {
            json!({})
        }
        fn git(&self, _: &Path, _: &Path) -> Result<(GitDriver, RepoHandle), String> {
            Err("a replayed run never reaches git".into())
        }
        fn read_unit_source(&self, options: &Value) -> Result<Value, RunUnitError> {
            Ok(options["unitData"].clone())
        }
        fn check_unit_file(&self, _: &Value) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn validate_unit(&self, _: &Value) -> Result<Value, RunUnitError> {
            Ok(self.host["unit"].clone())
        }
        fn existing_plan_ref(&self, _: Option<&Value>, _: &Path) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn resolve_collaboration(&self, _: &Value) -> Result<Value, RunUnitError> {
            Ok(self.host["collaboration"].clone())
        }
        fn is_main_checkout(&self, worktree: &Path) -> bool {
            worktree == self.root.join("repo")
        }
        fn assert_run_timeout(&self, _: &Value) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn door_choices(
            &self,
            _: &Value,
            _: &Value,
            _: &Value,
            _: &Value,
        ) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn persona_pin(
            &self,
            _: &str,
            _: &Path,
            _: Option<&Value>,
        ) -> Result<Option<Value>, RunUnitError> {
            Ok(None)
        }
        fn resolve_inputs(&self, _: &Value, _: &Path, _: &Value) -> Result<Value, RunUnitError> {
            Ok(json!({ "refs": [], "inputMap": [] }))
        }
        fn expand_generated(&self, writes: &Value, _: &Value) -> Value {
            writes.clone()
        }
        fn acquire_unit_control(
            &self,
            _: &Path,
            _: &str,
        ) -> Result<Box<dyn UnitControl>, ControlHeld> {
            Ok(Box::new(NoControl))
        }
        fn is_seat_record(&self, _: &Value) -> bool {
            true
        }
        fn collaboration_of_record(&self, _: &Value) -> Result<(Value, Value), RunUnitError> {
            unreachable!()
        }
        fn adopt_state(&self, _: &Path) -> String {
            "closed".into()
        }
        fn current_attempt(&self, _: &Path, _: &str) -> Result<Option<AttemptRef>, RunUnitError> {
            Ok(None)
        }
        fn pinned_accounts_usable(
            &self,
            _: &[Value],
            _: &Value,
            _: &str,
        ) -> Result<(), RunUnitError> {
            Ok(())
        }
        fn bind(
            &self,
            _: &Value,
            _: &Value,
            _: &Value,
            _: &Value,
            _: &Value,
        ) -> Result<BoundSeat, RunUnitError> {
            let at = self.binds.fetch_add(1, Ordering::Relaxed);
            Ok(BoundSeat {
                binding: self.host["bind"][at].clone(),
                account_read: None,
            })
        }
        fn runner_config_for_binding(&self, runner: &Value, _: &Value) -> Value {
            runner.clone()
        }
        fn dispatch_seat(&self, _: &SeatDispatch<'_>) -> Result<Value, RunUnitError> {
            unreachable!("every recorded run stops before a dispatch")
        }
        fn account_rotation(&self, _: &Value, _: &str) -> Option<Rotation> {
            None
        }
        fn audit_lease_receipt(&self, _: Option<&Value>, _: &str) -> Option<String> {
            None
        }
        fn drop_assignment_record(&self, _: &str) {}
        fn admission_generations(&self, _: &Path) -> Result<Vec<Value>, RunUnitError> {
            Ok(Vec::new())
        }
        fn report_digest(&self, _: &Value, _: &Path) -> Value {
            Value::Null
        }
        fn verify(&self, _: &str, _: &Path, _: Option<u64>, _: Option<&Handle>) -> Verified {
            unreachable!()
        }
        fn publish_unit_summary(&self, _: &Path) -> Result<(), String> {
            Ok(())
        }
    }

    fn is_time(s: &str) -> bool {
        let b = s.as_bytes();
        b.len() >= 20
            && b[4] == b'-'
            && b[10] == b'T'
            && s.ends_with('Z')
            && b[..4].iter().all(u8::is_ascii_digit)
    }

    /// The recorder's placeholders, written the same way on this side.
    fn normalize(value: &Value, root: &str, unit_run_id: Option<&str>, key: Option<&str>) -> Value {
        match value {
            Value::String(s) if key == Some("createdBy") => {
                let _ = s;
                json!("<USER>")
            }
            Value::String(s) if is_time(s) => json!("<TIME>"),
            Value::String(s) => {
                let mut out = s.replace(root, "<ROOT>");
                if let Some(id) = unit_run_id {
                    out = out.replace(id, "<UNIT_RUN_ID>");
                }
                json!(out)
            }
            Value::Array(a) => Value::Array(
                a.iter()
                    .map(|v| normalize(v, root, unit_run_id, None))
                    .collect(),
            ),
            Value::Object(o) => Value::Object(
                o.iter()
                    .map(|(k, v)| (k.clone(), normalize(v, root, unit_run_id, Some(k))))
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    fn placeholders(value: &Value, root: &str) -> Value {
        match value {
            Value::String(s) => json!(s.replace("<ROOT>", root)),
            Value::Array(a) => Value::Array(a.iter().map(|v| placeholders(v, root)).collect()),
            Value::Object(o) => Value::Object(
                o.iter()
                    .map(|(k, v)| (k.clone(), placeholders(v, root)))
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    /// A run-unit error in the recorder's shape.
    fn recorded_error(e: &RunUnitError) -> Value {
        let mut fields: Map<String, Value> = e.fields.clone();
        let name = fields
            .shift_remove("name")
            .and_then(|n| n.as_str().map(str::to_string))
            .unwrap_or_else(|| e.tag.as_str().into());
        let mut out =
            json!({ "name": name, "code": e.code, "phase": e.phase, "message": e.message });
        if let Some(r) = &e.refusal {
            out["refusal"] = r.clone();
        }
        if !fields.is_empty() {
            out["fields"] = Value::Object(fields);
        }
        out
    }

    #[test]
    fn whole_runs_recorded_from_node_replay_to_the_same_result_record_and_port_calls() {
        let v = super::vectors("run-unit-runs.json");
        for case in v["runs"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let root = fgos_process::test_support::temp_dir().join(format!(
                "fgos-p18-replay-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(root.join("repo")).unwrap();
            fs::create_dir_all(root.join("tree")).unwrap();
            // The record names the real path, plainly; a temp directory may be reached by a short name (`RUNNER~1`).
            let root = fgos_process::path::plain_path(&fs::canonicalize(&root).unwrap());
            let root_text = root.display().to_string();
            let mut options = placeholders(&case["options"], &root_text);
            let port_answers = options.as_object_mut().unwrap().shift_remove("port");
            let host = Replay {
                root: root.clone(),
                host: case["host"].clone(),
                port: port_answers.map(|answers| Port {
                    answers,
                    calls: Mutex::default(),
                }),
                binds: AtomicUsize::new(0),
            };
            let outcome = run_unit(&options, &host);
            let unit_run_id = outcome
                .as_ref()
                .ok()
                .and_then(|r| r["unitRunId"].as_str().map(str::to_string))
                .or_else(|| {
                    host.port.as_ref().and_then(|p| {
                        p.calls
                            .lock()
                            .unwrap()
                            .iter()
                            .find(|c| c["op"] == "admit")
                            .and_then(|c| c["args"][0]["unitRunId"].as_str().map(str::to_string))
                    })
                });
            let got = match &outcome {
                Ok(result) => json!({ "ok": result }),
                Err(e) => json!({ "error": recorded_error(e) }),
            };
            let id = unit_run_id.as_deref();
            // Compared as text: the order of keys is part of what Node wrote.
            let text = |v: &Value| serde_json::to_string_pretty(v).unwrap();
            assert_eq!(
                text(&crate::common::posix(normalize(&got, &root_text, id, None))),
                text(&case["outcome"]),
                "{name}: outcome"
            );
            let record = id
                .map(|id| {
                    root.join("repo/.fgos/assignments")
                        .join(id)
                        .join("unit.json")
                })
                .filter(|f| f.exists())
                .map(|f| serde_json::from_slice::<Value>(&fs::read(f).unwrap()).unwrap())
                .unwrap_or(Value::Null);
            assert_eq!(
                text(&crate::common::posix(normalize(
                    &record, &root_text, id, None
                ))),
                text(&case["record"]),
                "{name}: unit.json"
            );
            let calls = host
                .port
                .as_ref()
                .map(|p| json!(*p.calls.lock().unwrap()))
                .unwrap_or(json!([]));
            assert_eq!(
                text(&crate::common::posix(normalize(
                    &calls, &root_text, id, None
                ))),
                text(&case["calls"]),
                "{name}: port calls"
            );
            let _ = fs::remove_dir_all(&root);
        }
    }
}

/// A hand-off ref under `.fgos/assignments` stays hidden from a blind seat whatever state the `.fgos` directory is
/// in: read-only, or holding a plain file where `runtime/` would be. The check reads; it never creates a root.
#[cfg(unix)]
#[test]
fn a_report_ref_stays_hidden_from_a_blind_seat_under_a_read_only_or_odd_fgos() {
    use fgos_execution_engine::unit_run::handoff::hidden_from_blind;
    use std::os::unix::fs::PermissionsExt;
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-blind-ref-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let fgos = root.join(".fgos");
    std::fs::create_dir_all(fgos.join("assignments")).unwrap();
    let reference = fgos.join("assignments/u1/peer/1/outbox/report-1.md");
    let reference = reference.to_string_lossy().into_owned();
    let skip = std::process::Command::new("id")
        .arg("-u")
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).trim() == "0");
    if !skip {
        std::fs::set_permissions(&fgos, std::fs::Permissions::from_mode(0o500)).unwrap();
        let read_only = hidden_from_blind(&reference, &root);
        std::fs::set_permissions(&fgos, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(read_only, "a read-only .fgos still answers the ref check");
        assert!(!fgos.join("runtime").exists(), "the check creates nothing");
    }
    std::fs::write(fgos.join("runtime"), "a plain file\n").unwrap();
    assert!(
        hidden_from_blind(&reference, &root),
        "a runtime file still answers the ref check"
    );
    assert!(
        !hidden_from_blind("docs/a.md", &root),
        "a ref outside the hidden roots is visible"
    );
    let _ = std::fs::remove_dir_all(&root);
}
