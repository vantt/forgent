//! `fgos internal supervise` in `terminal` mode against a fake herdr that keeps one real pane: the
//! supervisor listens, launches the gate into the pane through terminal-control, hands over the locks,
//! types the brief through the agent protocol, watches, and releases the slot through the
//! `release-slot` step. The gate is the real one, running under a pty as in a pane.
#![cfg(target_os = "linux")]

use std::fs;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::support::herdr::{FakeHerdr, Verdict};
use crate::support::supervisor::*;
use crate::support::*;
use serde_json::{json, Value};

const LIMIT: Duration = Duration::from_secs(90);
const STEP: Duration = Duration::from_secs(40);
/// The idle limit of a test that types a brief first: the idle clock also runs while the brief is still on its way,
/// which takes several seconds on a busy machine.
const IDLE_MS: u64 = 15_000;

fn release_slot_item() -> Value {
    json!({"stepId": "release-slot", "builtin": true, "disposition": {"onSuccess": "close", "onFailure": "retain"}})
}

/// A terminal attempt over `herdr`: the slot already allocated, the brief on disk, an agent that waits.
fn terminal_run(name: &str, herdr: &FakeHerdr, agent_script: &str, grace_ms: u64) -> SupRun {
    terminal_run_with(name, herdr, agent_script, grace_ms, |_| {})
}

/// `terminal_run` with the deadlines (or anything else of the options) a test sets.
fn terminal_run_with(
    name: &str,
    herdr: &FakeHerdr,
    agent_script: &str,
    grace_ms: u64,
    tune: impl FnOnce(&mut RunOpts),
) -> SupRun {
    terminal_run_shaped(name, herdr, agent_script, grace_ms, tune, |_| {}, |_| {})
}

/// `terminal_run_with` that also lets a test set a field of the envelope's `terminal` section.
fn terminal_run_shaped(
    name: &str,
    herdr: &FakeHerdr,
    agent_script: &str,
    grace_ms: u64,
    tune: impl FnOnce(&mut RunOpts),
    shape_terminal: impl FnOnce(&mut Value),
    shape_envelope: impl FnOnce(&mut Value),
) -> SupRun {
    let dir = sup_dir(name);
    let mut opts = RunOpts::agent(0);
    opts.preferred = "linux-pgroup".into();
    opts.grace_ms = grace_ms;
    tune(&mut opts);
    opts.steps = vec![
        shell_step(
            &dir,
            "settle-attempt",
            &format!("echo settle >> {}/order", dir.display()),
            10_000,
        ),
        release_slot_item(),
    ];
    let socket = herdr.go_socket().to_string_lossy().into_owned();
    let script = agent_script.replace("{dir}", &dir.to_string_lossy());
    let run = SupRun::new_with(name, &opts, |e| {
        let attempt_id = e["attemptId"].as_str().unwrap().to_string();
        e["mode"] = json!("terminal");
        e["agentProtocol"]["mode"] = json!("terminal");
        e["slot"] = json!({"key": attempt_id, "groupKey": "g"});
        e["terminal"] = json!({"socketPath": socket, "exitCommand": null, "orphanSettleMs": 300});
        shape_terminal(&mut e["terminal"]);
        shape_envelope(e);
        e["identity"] = json!({"writerId": format!("att-{attempt_id}"), "parentWriterId": null});
        e["launch"]["command"] = json!("/bin/sh");
        e["launch"]["args"] = json!(["-c", script]);
        e["launch"]["briefPath"] = json!(dir.join("brief.md"));
    });
    // The controller prepares both capture files before handing a terminal attempt over.
    let envelope = run.json("envelope.json").unwrap();
    for stream in ["stdout", "stderr"] {
        fs::write(envelope["launch"]["capture"][stream].as_str().unwrap(), "").unwrap();
    }
    fs::write(
        run.path("brief.md"),
        "Do the thing and write result-1.json.\n",
    )
    .unwrap();
    herdr.allocate(&run.attempt_id);
    run
}

fn agent_pid(run: &SupRun) -> i32 {
    run.json("agent-binding.json")
        .and_then(|a| a["agent"]["pid"].as_i64())
        .expect("agent pid") as i32
}

fn kill_agent(run: &SupRun) {
    // SAFETY: SIGTERM to the agent the gate reported; a pid that is gone is harmless.
    unsafe { libc::kill(agent_pid(run), libc::SIGTERM) };
}

fn write_result(run: &SupRun) {
    fs::create_dir_all(&run.outbox).unwrap();
    fs::write(
        run.outbox.join("result-1.json"),
        json!({"status": "ok"}).to_string(),
    )
    .unwrap();
}

/// Past the prompt: the brief typed, the agent shown working.
fn brief_taken(herdr: &FakeHerdr, run: &SupRun) {
    wait_until(STEP, "the gate to report the agent", || {
        run.json("agent-binding.json").is_some()
    });
    herdr.wait_sent(2, STEP);
    herdr.set_explain(Verdict::Working);
}

fn pane_closes(herdr: &FakeHerdr) -> Vec<String> {
    herdr.calls_starting("pane close")
}

#[test]
fn a_full_lifecycle_launches_briefs_waits_for_the_result_and_closes_the_pane_once() {
    let herdr = FakeHerdr::new("life");
    let mut run = terminal_run("tlife", &herdr, "sleep 600", 3_000);
    let supervisor = run.start_with_env(&herdr.env());

    brief_taken(&herdr, &run);
    let sent = herdr.sent();
    assert_eq!(sent[0]["kind"], "text");
    assert_eq!(sent[0]["text"], "Do the thing and write result-1.json.");
    assert_eq!(sent[1], json!({"kind": "keys", "keys": ["Enter"]}));

    write_result(&run);
    herdr.wait_sent(3, STEP);
    assert_eq!(
        herdr.sent()[2],
        json!({"kind": "prompt", "text": "/exit"}),
        "the adapter's exit command follows the result"
    );
    kill_agent(&run);

    let (code, line) = finish(supervisor, LIMIT);
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["result"], "closed");
    assert_eq!(line["outcome"], "exited");

    let binding = run.json("supervisor-binding.json").expect("binding");
    assert_eq!(binding["attemptId"], run.attempt_id.as_str());
    assert!(
        run.json("attempt.lock.predecessor.json").is_some(),
        "the domain was declared on the lock"
    );
    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(receipt["outcome"], "exited");
    assert_eq!(receipt["outboxPresent"], true);
    assert_eq!(receipt["gateExit"]["stoppedBy"], "agent");
    assert!(receipt.get("reason").is_none());

    assert_eq!(fs::read_to_string(run.path("order")).unwrap(), "settle\n");
    let release = run
        .json("steps/release-slot.json")
        .expect("release-slot receipt");
    assert_eq!(release["detail"]["disposition"], "close");
    assert_eq!(
        pane_closes(&herdr),
        vec!["pane close fk:p1".to_string()],
        "exactly one pane close, for this key's pane"
    );
    assert!(
        herdr.calls_starting("tab close").is_empty(),
        "no tab is ever closed"
    );
    assert!(
        !herdr.go_socket().exists(),
        "the attempt socket is gone with the supervisor"
    );
    assert!(lock_is_free(&run.path("attempt.lock")));
}

#[test]
fn a_pane_whose_shell_never_becomes_ready_ends_as_not_started_and_the_steps_still_run() {
    let herdr = FakeHerdr::new("stuck");
    herdr.set_flag("shell-stuck", true);
    let mut run = terminal_run_shaped(
        "tstuck",
        &herdr,
        "sleep 600",
        3_000,
        |_| {},
        |terminal| terminal["shellReadyTimeoutMs"] = json!(2_000),
        |_| {},
    );
    let supervisor = run.start_with_env(&herdr.env());

    let (code, line) = finish(supervisor, LIMIT);
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["outcome"], "abandoned-not-started");
    assert_eq!(
        run.json("start-refused.json").expect("start-refused")["code"],
        "terminal-launch-not-started"
    );
    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(receipt["outcome"], "abandoned-not-started");
    assert_eq!(
        receipt["reason"],
        "start-refused:terminal-launch-not-started"
    );
    assert!(
        run.json("agent-binding.json").is_none() && run.json("supervisor-binding.json").is_none(),
        "no gate was bound"
    );
    assert!(
        run.json("steps/release-slot.json").is_some(),
        "the steps still run"
    );
    let runs = herdr.calls_starting("pane run");
    assert!(
        !runs.is_empty() && runs.iter().all(|c| c.contains("fgos-ok-")),
        "only probes were typed: {runs:?}"
    );
    assert!(
        !herdr.dir.join("script.pid").exists(),
        "the launcher was never typed: only probes ran"
    );
}

#[test]
fn an_attempt_that_cannot_go_on_closes_the_captured_pane_and_names_why() {
    let herdr = FakeHerdr::new("blocked");
    herdr.set_explain(Verdict::Blocked);
    let mut run = terminal_run("tblocked", &herdr, "sleep 600", 3_000);
    let supervisor = run.start_with_env(&herdr.env());

    let (code, line) = finish(supervisor, LIMIT);
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["result"], "closed");
    assert!(
        herdr.sent().is_empty(),
        "nothing is typed at a pane that waits for a person"
    );

    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(receipt["outcome"], "cancelled");
    assert_eq!(receipt["reason"], "terminal:needs-human");
    assert_eq!(run.json("stop-requested.json").unwrap()["cause"], "cancel");
    let release = run
        .json("steps/release-slot.json")
        .expect("release-slot receipt");
    assert_eq!(release["detail"]["disposition"], "close");
    assert_eq!(pane_closes(&herdr), vec!["pane close fk:p1".to_string()]);
    assert!(
        run.json("agent-binding.json").is_some(),
        "the gate did start the agent before the supervisor judged the screen"
    );
}

#[test]
fn a_cli_that_opens_its_first_run_setup_ends_as_needs_setup_and_nothing_is_typed() {
    let herdr = FakeHerdr::new("setup");
    herdr.set_explain(Verdict::Idle);
    let setup = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../agent-protocol/contracts/fixtures/terminal/omp/setup-wizard.txt"
    ))
    .unwrap();
    fs::write(herdr.dir.join("screen.txt"), setup).unwrap();
    let mut run = terminal_run_with("tsetup", &herdr, "sleep 600", 3_000, |opts| {
        opts.cli = "omp".into()
    });
    let supervisor = run.start_with_env(&herdr.env());

    let (code, _) = finish(supervisor, LIMIT);
    assert_eq!(code, 0, "{}", run.log());
    assert!(
        herdr.sent().is_empty(),
        "nothing is typed at a setup screen"
    );
    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(receipt["outcome"], "cancelled");
    assert_eq!(receipt["reason"], "terminal:needs-setup");
}

/// An agent child that makes its own process group the terminal's foreground, as a CLI's tool can.
const TAKES_THE_FOREGROUND: &str = "python3 -c 'import os, signal, time\n\
os.setpgid(0, 0)\n\
signal.signal(signal.SIGTTOU, signal.SIG_IGN)\n\
tty = os.open(\"/dev/tty\", os.O_RDWR)\n\
os.tcsetpgrp(tty, os.getpgrp())\n\
open(\"{dir}/took-foreground.pid\", \"w\").write(str(os.getpid()))\n\
time.sleep(600)' & sleep 600";

#[test]
fn a_brief_the_pane_refuses_because_its_shell_holds_the_foreground_ends_the_attempt_with_that_reason_and_logs_the_terminal_facts(
) {
    let herdr = FakeHerdr::new("shellfg");
    // Not at the prompt yet: the supervisor waits while the test takes the agent out of the foreground.
    herdr.set_explain(Verdict::Working);
    let mut run = terminal_run("tshellfg", &herdr, TAKES_THE_FOREGROUND, 3_000);
    let supervisor = run.start_with_env(&herdr.env());

    wait_until(
        STEP,
        "the agent's child to take the terminal foreground",
        || {
            run.json("agent-binding.json").is_some()
                && fs::read_to_string(run.path("took-foreground.pid"))
                    .is_ok_and(|pid| !pid.is_empty())
        },
    );
    let taker: i32 = fs::read_to_string(run.path("took-foreground.pid"))
        .unwrap()
        .parse()
        .unwrap();
    herdr.set_flag("no-process", true);
    herdr.set_explain(Verdict::Idle);

    let (code, line) = finish(supervisor, LIMIT);
    // The child leads a group of its own, outside the gate's: end it here.
    // SAFETY: SIGKILL to the process this test's agent script started.
    unsafe { libc::kill(taker, libc::SIGKILL) };
    assert_eq!(code, 0, "{}", run.log());
    assert!(
        herdr.sent().is_empty(),
        "nothing is typed at a pane whose shell holds the foreground: {:?}",
        herdr.sent()
    );
    assert_eq!(line["outcome"], "cancelled");
    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(receipt["outcome"], "cancelled");
    assert_eq!(receipt["reason"], "terminal:foreground-not-agent");
    assert_eq!(run.json("stop-requested.json").unwrap()["cause"], "cancel");

    // The log names who holds the terminal and where every process of the launch stands.
    let gate = run.json("supervisor-binding.json").unwrap()["gate"]["pid"]
        .as_u64()
        .unwrap();
    let log = run.log();
    let facts = log
        .lines()
        .find(|l| l.contains("pane foreground facts:"))
        .unwrap_or_else(|| panic!("no foreground facts in the log: {log}"));
    assert!(
        facts.contains(&format!("terminal foreground group {taker};")),
        "{facts}"
    );
    assert!(
        facts.contains(&format!("{gate} gate (")),
        "the gate is listed: {facts}"
    );
    let taker_entry = format!("{taker} (python3) S pgid {taker} sid ");
    assert!(
        facts.contains(&taker_entry),
        "the child is listed with its own group: {facts}"
    );
    let members = facts
        .split("members of that group by the OS: [")
        .nth(1)
        .unwrap_or_else(|| panic!("the OS's foreground group members are listed: {facts}"));
    assert!(
        members.contains(&format!("{taker} (python3) S")),
        "the foreground group's member is listed: {facts}"
    );
    // The refusal also carries the pane's own answer.
    assert!(
        log.contains("pane answered foreground group "),
        "the pane's answer is in the refusal: {log}"
    );
}

#[test]
fn a_session_attempt_holds_its_role_and_records_its_pane_and_generation_through_a_blocked_screen_and_ends_only_when_its_pane_goes(
) {
    let herdr = FakeHerdr::new("session");
    let mut run = terminal_run_shaped(
        "tsession",
        &herdr,
        "sleep 600",
        500,
        |_| {},
        |_| {},
        |envelope| {
            envelope["session"] = json!({
                "role": "head:planner-probe",
                "verbs": [],
                "persona": "planner",
                "name": "probe",
                "gen": 3,
            });
            // A session has no settle step: the answer of a head is not a result.
            envelope["steps"].as_array_mut().unwrap().remove(0);
        },
    );
    let state_root = herdr.state_root.clone();
    fs::write(state_root.join("machine-id"), "fg-abc234\n").unwrap();
    let supervisor = run.start_with_env(&herdr.env());

    brief_taken(&herdr, &run);
    let resolve = || {
        fgos_identity::directory::resolve(
            &state_root,
            "head:planner-probe",
            &fgos_process::facts::judge_here,
            None,
            &fgos_identity::directory::NoTerminal,
        )
    };
    wait_until(STEP, "the session to hold its role in Identity", || {
        resolve().is_ok()
    });
    // The brief is delivered once the agent shows work; nothing on disk marks it, so give the protocol time.
    std::thread::sleep(Duration::from_secs(4));
    // A permission dialog all day is what a head shows; on a worker it would end the attempt as blocked.
    herdr.set_explain(Verdict::Blocked);
    std::thread::sleep(Duration::from_secs(3));
    assert!(
        run.json("receipt.json").is_none(),
        "a blocked screen does not end a session attempt: {}",
        run.log()
    );
    assert!(
        resolve()
            .expect("still holds the role")
            .id
            .ends_with(&format!("/att-{}", run.attempt_id)),
        "the role is held by the attempt's writer id"
    );
    // The record carries the slot the head was placed in and which head of its lineage it is, and the pane alone
    // finds it.
    let held = resolve().unwrap();
    let ids = held
        .ids
        .clone()
        .expect("the supervisor records identifier groups");
    let head = ids.head.expect("head group");
    assert_eq!(
        (head.persona.as_str(), head.name.as_str(), head.gen),
        ("planner", "probe", 3)
    );
    let terminal = ids.terminal.expect("terminal group");
    assert_eq!(terminal.key.as_deref(), Some(run.attempt_id.as_str()));
    assert!(terminal.tab_id.is_some(), "{terminal:?}");
    let by_pane = fgos_identity::directory::resolve(
        &state_root,
        &terminal.pane_id,
        &fgos_process::facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .expect("the pane resolves the session");
    assert_eq!(by_pane.id, held.id);

    herdr.set_flag("gone", true);
    let (code, line) = finish(supervisor, LIMIT);
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["outcome"], "carrier-lost");
    assert_eq!(
        run.json("steps/release-slot.json").unwrap()["detail"]["disposition"],
        "retain"
    );
    assert!(
        run.json("steps/settle-attempt.json").is_none(),
        "no settle step runs for a session"
    );
}

#[test]
fn a_pane_that_disappears_is_a_lost_carrier_and_nothing_is_closed() {
    let herdr = FakeHerdr::new("gone");
    let mut run = terminal_run("tgone", &herdr, "sleep 600", 500);
    let supervisor = run.start_with_env(&herdr.env());

    brief_taken(&herdr, &run);
    let agent = agent_pid(&run);
    herdr.set_flag("gone", true);

    let (code, line) = finish(supervisor, LIMIT);
    // The gate's own group is ended by the supervisor; the agent sits in a group of its own.
    // SAFETY: SIGKILL to the agent the gate reported.
    unsafe { libc::kill(agent, libc::SIGKILL) };
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["outcome"], "carrier-lost");
    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(receipt["outcome"], "carrier-lost");
    assert!(
        receipt.get("gateExit").is_none(),
        "the gate published nothing"
    );
    assert!(
        pane_closes(&herdr).is_empty(),
        "a lost carrier closes nothing"
    );
    assert_eq!(
        run.json("steps/release-slot.json").unwrap()["detail"]["disposition"],
        "retain"
    );
}

#[test]
fn only_new_words_on_the_screen_keep_a_working_agent_from_idling_never_a_spinner_or_a_clock() {
    let herdr = FakeHerdr::new("alive");
    let mut run = terminal_run_with("talive", &herdr, "sleep 600", 500, |opts| {
        opts.idle_ms = Some(IDLE_MS)
    });
    let supervisor = run.start_with_env(&herdr.env());

    brief_taken(&herdr, &run);
    let screen = herdr.dir.join("screen.txt");
    // More than an idle period of new output: the agent is making progress.
    for line in 0..(IDLE_MS / 400 + 2) as u8 {
        let words: String = (0..=line)
            .map(|n| {
                format!(
                    "step {}{}\n",
                    (b'a' + n / 26) as char,
                    (b'a' + n % 26) as char
                )
            })
            .collect();
        fs::write(&screen, words).unwrap();
        std::thread::sleep(Duration::from_millis(400));
    }
    assert!(
        run.json("stop-requested.json").is_none(),
        "an agent writing new words is not idle: {}",
        run.log()
    );
    let calls = herdr.calls();
    let typed = calls
        .iter()
        .position(|c| c.starts_with("pane send-keys"))
        .expect("the brief was submitted");
    assert!(
        calls[typed..]
            .iter()
            .all(|c| !c.starts_with("pane process-info")),
        "the watch never reads the pane's processes: {calls:?}"
    );

    // Still reported working, but only the spinner and the elapsed clock move: a stuck turn.
    let frames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    for tick in 0..(IDLE_MS / 500 + 20) {
        if run.json("stop-requested.json").is_some() {
            break;
        }
        fs::write(
            &screen,
            format!(
                "{} Working ({}s, 1.{}k tokens)\n",
                frames[tick as usize % frames.len()],
                30 + tick,
                tick
            ),
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(500));
    }
    let (code, line) = finish(supervisor, LIMIT);
    // SAFETY: SIGKILL to the agent the gate reported; a pid that is gone is harmless.
    unsafe { libc::kill(agent_pid(&run), libc::SIGKILL) };
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["outcome"], "timeout");
    let stop = run.json("stop-requested.json").expect("stop request");
    assert_eq!(
        stop["cause"], "idle",
        "a redrawing spinner is not progress: {stop}"
    );
}

#[test]
fn a_pane_that_cannot_be_read_is_blind_time_that_runs_to_the_deadline_never_idle() {
    let herdr = FakeHerdr::new("blind");
    let mut run = terminal_run_with("tblind", &herdr, "sleep 600", 500, |opts| {
        opts.idle_ms = Some(IDLE_MS);
        // Far enough past the last readable screen that idle time, had it accrued blind, would have stopped it first.
        opts.soft_ms = Some(3 * IDLE_MS);
    });
    let supervisor = run.start_with_env(&herdr.env());

    brief_taken(&herdr, &run);
    // Let the adapter confirm the delivery first, with the agent working and writing; only then does the pane stop answering.
    fs::write(herdr.dir.join("agent-status"), "working").unwrap();
    for word in ["reading", "planning", "editing", "testing", "writing"] {
        fs::write(herdr.dir.join("screen.txt"), word).unwrap();
        std::thread::sleep(Duration::from_millis(400));
    }
    herdr.set_flag("unreadable", true);

    let (code, line) = finish(supervisor, LIMIT);
    let agent = agent_pid(&run);
    // SAFETY: SIGKILL to the agent the gate reported; a pid that is gone is harmless.
    unsafe { libc::kill(agent, libc::SIGKILL) };
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["outcome"], "timeout");
    let stop = run.json("stop-requested.json").expect("stop request");
    assert_eq!(
        stop["cause"], "soft-deadline",
        "idle time must not accrue while nothing can be read: {stop}"
    );
}

/// A working pane agent stopped at its soft deadline while its screen shows `screen`; the receipt it leaves.
fn receipt_of_a_deadline_stop(name: &str, screen: &str) -> Value {
    let herdr = FakeHerdr::new(name);
    // The soft deadline is an absolute instant counted from the envelope, so it also spends the supervisor's and
    // the gate's start. The screen is therefore in place before anything starts and shows from the moment the
    // brief is typed on, and the margin covers a slow start on a loaded machine: the stop never depends on how
    // far the run got by a fixed time.
    fs::write(herdr.dir.join("screen.after-brief.txt"), screen).unwrap();
    let mut run = terminal_run_with(&format!("t{name}"), &herdr, "sleep 600", 500, |opts| {
        opts.soft_ms = Some(12_000)
    });
    let supervisor = run.start_with_env(&herdr.env());
    brief_taken(&herdr, &run);
    let (code, line) = finish(supervisor, LIMIT);
    // SAFETY: SIGKILL to the agent the gate reported; a pid that is gone is harmless.
    unsafe { libc::kill(agent_pid(&run), libc::SIGKILL) };
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["outcome"], "timeout");
    assert_eq!(
        run.json("steps/release-slot.json")
            .expect("release-slot receipt")["detail"]["disposition"],
        "close",
        "the stopped worker output is captured, so the slot closes"
    );
    assert_eq!(pane_closes(&herdr).len(), 1, "the stopped pane closes once");
    run.json("receipt.json").expect("receipt")
}

#[test]
fn a_deadline_stop_names_a_provider_stop_on_the_screen_and_keeps_the_timeout_outcome() {
    let trust_dialog = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../agent-protocol/contracts/fixtures/terminal/claude/trust-dialog.txt"
    ))
    .unwrap();
    let cases = [
        // Strict provider wordings on a working pane: the caller must be able to move to another account.
        (
            "dlimit",
            "working...\nERROR: You've hit your usage limit. try again at 7:18 PM.\n".to_string(),
        ),
        (
            "dlogin",
            "working...\nNot logged in \u{b7} Please run /login\n".to_string(),
        ),
        (
            "dapierror",
            "working...\n\u{2718} Cloud Code Assist API error (404): { \"error\": { \"code\": 404,\n".to_string(),
        ),
        (
            "d429",
            "working...\n\u{2718} Cloud Code Assist API error (429): { \"error\": { \"code\": 429,\n".to_string(),
        ),
        // The agent may have been working: its own prose about a rate limit, or a dialog, names nothing.
        (
            "dprose",
            "I will add retry handling because of the rate limit\nstill working\n".to_string(),
        ),
        ("dtrust", trust_dialog),
    ];
    let receipts: Vec<Value> = std::thread::scope(|scope| {
        let runs: Vec<_> = cases
            .iter()
            .map(|(name, screen)| scope.spawn(|| receipt_of_a_deadline_stop(name, screen)))
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    assert_eq!(receipts[0]["gateExit"]["stoppedBy"], "soft-deadline");
    assert_eq!(receipts[0]["reason"], "terminal:blocked:usage-limit");
    assert_eq!(receipts[1]["reason"], "terminal:blocked:login");
    assert_eq!(receipts[2]["reason"], "terminal:blocked:provider-error");
    assert_eq!(receipts[3]["reason"], "terminal:blocked:usage-limit");
    // The signal is read from the same screen as the reason.
    assert_eq!(
        receipts[0]["providerSignal"],
        json!({"resetHint": "try again at 7:18 PM"})
    );
    assert!(
        receipts[1].get("providerSignal").is_none(),
        "{}",
        receipts[1]
    );
    assert_eq!(receipts[2]["providerSignal"], json!({"status": 404}));
    assert_eq!(receipts[3]["providerSignal"], json!({"status": 429}));
    for quiet in &receipts[4..] {
        assert!(quiet.get("reason").is_none(), "{quiet}");
        assert!(quiet.get("providerSignal").is_none(), "{quiet}");
    }
}

#[test]
fn a_launch_that_proves_nothing_sends_no_go_and_the_gate_finds_the_socket_closed() {
    let herdr = FakeHerdr::new("unknown");
    herdr.set_flag("no-process", true);
    let mut run = terminal_run(
        "tunknown",
        &herdr,
        "echo ran > {dir}/agent.ran; sleep 600",
        3_000,
    );
    let supervisor = run.start_with_env(&herdr.env());

    let (code, line) = finish(supervisor, LIMIT);
    assert_eq!(code, 0, "{}", run.log());
    assert_eq!(line["outcome"], "abandoned-not-started");
    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(
        receipt["reason"],
        "start-refused:terminal-launch-not-started"
    );
    assert!(
        run.json("supervisor-binding.json").is_none(),
        "no GO was ever prepared"
    );
    assert!(!herdr.go_socket().exists(), "the listening socket is gone");

    // The gate was started in the pane anyway and meets a socket that no longer answers.
    let script: i32 = fs::read_to_string(herdr.dir.join("script.pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    wait_until(STEP, "the pane's gate to leave", || !alive(script as u32));
    assert!(!run.path("agent.ran").exists(), "no agent ran");
    assert!(run.json("gate-exit.json").is_none());
    assert_eq!(
        run.json("steps/release-slot.json").unwrap()["detail"]["disposition"],
        "retain"
    );
    assert!(pane_closes(&herdr).is_empty());
}

#[test]
fn a_supervisor_killed_after_the_brief_leaves_the_gate_running_and_adopt_releases_the_slot() {
    let herdr = FakeHerdr::new("kill");
    let mut run = terminal_run("tkill", &herdr, "sleep 600", 3_000);
    let mut supervisor = run.start_with_env(&herdr.env());

    brief_taken(&herdr, &run);
    // The confirm loop looks once per poll; after this the brief is confirmed and BRIEF_DELIVERED is out.
    std::thread::sleep(Duration::from_millis(2_000));
    supervisor.kill().unwrap();
    let _ = supervisor.wait();
    let agent = agent_pid(&run);
    assert!(alive(agent as u32), "the agent outlives its supervisor");
    assert!(
        !lock_is_free(&run.path("attempt.lock")),
        "the gate holds the lock the supervisor handed over"
    );

    write_result(&run);
    wait_until(STEP, "the orphaned gate to end the domain", || {
        run.json("gate-exit.json").is_some()
    });
    let exit = run.json("gate-exit.json").unwrap();
    assert_eq!(exit["stoppedBy"], "orphan");
    assert_eq!(exit["cause"], "orphan-result");
    wait_until(STEP, "the lock to be free", || {
        lock_is_free(&run.path("attempt.lock"))
    });
    assert!(
        pane_closes(&herdr).is_empty(),
        "nobody has released the slot yet"
    );

    let out = Command::new(internal_harness())
        .args(["internal", "adopt", "--protocol", "1", "--run-dir"])
        .arg(&run.dir)
        .env_clear()
        .envs(herdr.env())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let receipt = run.json("receipt.json").expect("receipt");
    assert_eq!(receipt["synthesizedBy"], "adopt");
    assert_eq!(receipt["outcome"], "exited");
    assert_eq!(
        run.json("steps/release-slot.json").unwrap()["detail"]["disposition"],
        "close"
    );
    assert_eq!(pane_closes(&herdr), vec!["pane close fk:p1".to_string()]);
    assert!(run.json("closed.json").is_some());
}

#[test]
fn a_fifo_named_like_a_result_does_not_stop_the_orphaned_gate_from_enforcing_the_hard_ceiling() {
    let herdr = FakeHerdr::new("fifo-ceiling");
    let mut run = terminal_run_with("tfifo", &herdr, "sleep 600", 1_000, |opts| {
        // The brief is typed and the supervisor killed before the ceiling fires. That takes several seconds on a
        // busy machine, and a ceiling that fires first stops the agent with nothing typed.
        opts.ceiling_in_ms = 20_000
    });
    let mut supervisor = run.start_with_env(&herdr.env());

    brief_taken(&herdr, &run);
    std::thread::sleep(Duration::from_millis(2_000));
    supervisor.kill().unwrap();
    let _ = supervisor.wait();
    fs::create_dir_all(&run.outbox).unwrap();
    let fifo = std::ffi::CString::new(run.outbox.join("result-1.json").to_str().unwrap()).unwrap();
    // SAFETY: a valid NUL-terminated path in the attempt's own outbox.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);

    wait_until(
        STEP,
        "the gate to enforce the ceiling past a FIFO result",
        || run.json("gate-exit.json").is_some(),
    );
    assert_eq!(
        run.json("gate-exit.json").unwrap()["stoppedBy"],
        "hard-ceiling"
    );
    assert!(!alive(agent_pid(&run) as u32), "the agent is gone");
}
