//! A domain pack's ticket row at the head request socket: `<pack> <verb> --worktree <path>` runs outside the cage as
//! a ticket, and a ticket whose supervisor died is settled with its step stopped. A file of its own: the pack loader
//! is read once per process. The release check tests of `head_request.rs` own the ticket, gate and environment code
//! this shares.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::io::BufRead;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::{facts, ProcId};
use fgos_run_supervisor::go_channel::{read_frame, write_frame};
#[cfg(target_os = "linux")]
use fgos_run_supervisor::head_request::runner_session_members;
use fgos_run_supervisor::head_request::{
    reap_release_checkouts, settle_dead_runner, BusyWait, Config, HeadRequests, HoldError,
    PublishRefusal, Settled,
};
use fgos_session_host::permissions::{self, PackRows};
use serde_json::{json, Value};

/// The shape the coding pack gives its verify, under a demo pack.
fn loader() -> Vec<(String, Result<PackRows, String>)> {
    let rows = BTreeMap::from([
        (
            "head".to_string(),
            vec![json!({"prefix": "demo verify", "decision": "deny"})],
        ),
        (
            "lead".to_string(),
            vec![
                json!({"prefix": "demo verify", "decision": "allow", "ticket": {"flags": ["base"]}}),
            ],
        ),
    ]);
    vec![(
        "demo".to_string(),
        Ok(PackRows {
            pack: "demo".to_string(),
            rows,
            reads: Vec::new(),
        }),
    )]
}

/// The host: config and question doors, and the pack verb, whose behaviour the file `$OUT/mode` picks.
const HOST: &str = r#"#!/bin/sh
case "$1" in
config) echo '{"data":{"value":{}}}';;
mailbox) echo "$*" >> "$OUT/wake";;
internal) cat >/dev/null
  [ "$2" = head-questions ] && echo asked >> "$OUT/questions"
  echo '{"v":1,"protocol":1,"result":"done","data":{"id":"q-x"}}';;
demo)
  echo "$*" > "$OUT/argv"; pwd > "$OUT/cwd"; printf %s "$TMPDIR" > "$OUT/tmpdir"
  printf %s "$CARGO_TARGET_DIR" > "$OUT/target"
  cat "$OUT"/.fgos/runtime/head-tickets/lead-old/*.json > "$OUT/seen-old" 2>/dev/null
  echo "noise from a check" >&2
  case "$(cat "$OUT/mode" 2>/dev/null)" in
  cargo) cargo build --offline 2> "$OUT/cargo-log" || exit 2
    ran=$(cargo run -q --offline) || exit 2
    printf '{"contract":"fgos.v1","data":{"passed":true,"ran":"%s"}}\n' "$ran"; exit 0;;
  red) printf '{\n "contract": "fgos.v1",\n "data": {"passed": false}\n}\n'; exit 1;;
  refused) echo "fgos: error: verify-tree-dirty: the worktree is not its HEAD" >&2; exit 2;;
  hold) while [ ! -e "$OUT/go" ]; do sleep 0.05; done;;
  esac
  printf '{\n "contract": "fgos.v1",\n "data": {"passed": true, "checks": [{"name": "ok", "exit": 0}]}\n}\n';;
esac
"#;

/// The fixed parent of the steps' private `TMPDIR`s.
fn tmp_parent() -> PathBuf {
    // SAFETY: getuid has no failure mode.
    PathBuf::from(format!("/var/tmp/fgos-v-{}", unsafe { libc::getuid() }))
}

fn worktrees_of(project: &Path) -> PathBuf {
    PathBuf::from(format!("{}-worktrees", project.display()))
}

struct Served {
    dir: PathBuf,
    worktree: PathBuf,
    socket: PathBuf,
    stop: Arc<AtomicBool>,
    pump: Option<JoinHandle<()>>,
    /// Every line the supervisor logged.
    logged: Arc<Mutex<Vec<String>>>,
}

impl Drop for Served {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(pump) = self.pump.take() {
            let _ = pump.join();
        }
        let _ = fs::remove_dir_all(&self.worktree);
        let _ = fs::remove_dir_all(worktrees_of(&self.dir));
        let _ = fs::remove_dir_all(&self.dir);
    }
}

impl Served {
    fn ticket_file(&self, head: &str, id: &str) -> PathBuf {
        self.dir
            .join(".fgos/runtime/head-tickets")
            .join(head)
            .join(format!("{id}.json"))
    }

    fn said(&self, name: &str) -> String {
        fs::read_to_string(self.dir.join(name))
            .unwrap_or_default()
            .trim()
            .to_string()
    }

    fn ask(&self, id: &str, words: &[&str]) -> Value {
        ask(
            &self.socket,
            &json!({"type": "REQUEST", "id": id, "verb": "fgos", "args": {"argv": words}}),
        )
    }

    /// Asks for the verify of the linked worktree and waits for the ticket to settle.
    fn verify(&self, id: &str) -> Value {
        let worktree = self.worktree.to_string_lossy().into_owned();
        let reply = self.ask(
            id,
            &["demo", "verify", "--base", "main", "--worktree", &worktree],
        );
        assert_eq!(reply["result"], "done", "{reply}");
        assert_eq!(reply["data"], json!({"ticket": id, "state": "running"}));
        settled(&self.ticket_file("lead-x", id))
    }
}

fn ask(socket: &Path, frame: &Value) -> Value {
    let mut stream = UnixStream::connect(socket).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .unwrap();
    write_frame(&mut stream, frame).unwrap();
    read_frame(&mut stream).expect("a REPLY frame")
}

fn stored(file: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap()
}

fn until(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn settled(file: &Path) -> Value {
    until("the ticket did not settle", || {
        fs::read_to_string(file)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|ticket| ticket["state"] != "running")
    });
    stored(file)
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn unused() -> PublishRefusal {
    PublishRefusal {
        code: "unused".into(),
        detail: String::new(),
    }
}

/// A supervisor of `head:<persona>-x` over a repository with one linked worktree and the stub host.
fn serve(name: &str, persona: &str) -> Served {
    permissions::install_pack_loader(loader);
    let dir = std::env::temp_dir().join(format!("fgos-head-verb-{name}-{}", std::process::id()));
    let worktree = PathBuf::from(format!("{}-wt", dir.display()));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&worktree);
    fs::create_dir_all(&dir).unwrap();
    let dir = fs::canonicalize(dir).unwrap();
    git(&dir, &["init", "-q"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "x"]);
    git(
        &dir,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &worktree.to_string_lossy(),
        ],
    );
    let worktree = fs::canonicalize(worktree).unwrap();
    let script = dir.join("host.sh");
    fgos_process::test_support::install_script(&script, HOST.as_bytes());

    let socket = dir.join("req.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let logged = Arc::new(Mutex::new(Vec::new()));
    let lines = logged.clone();
    let server = HeadRequests::new(Config {
        run_dir: dir.clone(),
        host_bin: script.to_string_lossy().into_owned(),
        request_host_bin: None,
        check_records: Arc::new(fgos_run_supervisor::route::NoCheckRecords),
        cwd: dir.clone(),
        worktree: None,
        project_root: dir.clone(),
        // The toolchain's own places, so a step that builds with cargo finds it.
        env: ["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"]
            .into_iter()
            .filter_map(|name| Some((name.to_string(), std::env::var(name).ok()?)))
            .chain([("OUT".to_string(), dir.to_string_lossy().into_owned())])
            .collect(),
        lock_root: dir.join("gate-state/locks"),
        persona: persona.to_string(),
        role: format!("head:{persona}-x"),
        machine_name: "m".to_string(),
        writes: Vec::new(),
        verb_timeout: Duration::from_secs(10),
        busy_wait: BusyWait::real(),
        holds_role: Box::new(|| Ok(true)),
        pending_rotation: Box::new(|| Ok(None)),
        registered: Box::new(|| Ok(true)),
        take_role: Box::new(|_| Ok(())),
        bind_session: Box::new(|_, _| {
            Err(HoldError {
                code: "unused".into(),
                detail: String::new(),
            })
        }),
        caller_under_gate: Box::new(|_| Ok(())),
        catch_up: Box::new(|_| Ok(())),
        path_clean: Box::new(|_, _| Err(unused())),
        path_oid: Box::new(|_, _| Err(unused())),
        publish_write: Box::new(|_, _| Err(unused())),
        save_commit: Box::new(|_, _, _| Err(unused())),
        log: Box::new(move |line| lines.lock().unwrap().push(line.to_string())),
    });
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = stop.clone();
    let pump = std::thread::spawn(move || {
        while !stop_flag.load(Ordering::SeqCst) {
            server.poll(&listener);
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    Served {
        dir,
        worktree,
        socket,
        stop,
        pump: Some(pump),
        logged,
    }
}

#[test]
fn a_lead_gets_a_ticket_at_once_and_the_verbs_own_answer_settles_it() {
    let served = serve("answer", "lead");
    let tip = git(&served.worktree, &["rev-parse", "HEAD"]);
    let done = served.verify("ok1");
    assert_eq!(done["state"], "done", "{done}");
    assert_eq!(done["verb"], "demo verify");
    assert_eq!(done["exit"], 0);
    assert_eq!(
        done["result"],
        json!({"passed": true, "checks": [{"name": "ok", "exit": 0}]})
    );
    // `ticket` shows the answer from the same ticket, as it does for a release check.
    let tickets = served.ticket_file("lead-x", "ok1");
    let shown =
        fgos_run_supervisor::head_ticket::view(&done, tickets.parent().unwrap(), true, 0, &|_| {
            Value::Null
        });
    assert_eq!(shown["result"], done["result"]);
    assert_eq!(served.said("argv"), "demo verify --base main --json");
    // The settled ticket mails its head, so a lead that ended its turn to wait is woken.
    until("the head was not woken", || {
        served.said("wake")
            == "mailbox send --wake --to head:lead-x -- ticket ok1 (demo verify) done; read it with fgos ticket wait ok1"
    });
    assert_eq!(Path::new(&served.said("cwd")), served.worktree);
    assert_eq!(Path::new(&served.said("target")), build_dirs(&served).gate);
    // The worktree is only read: nothing made in it, and its tip is where it was.
    assert!(!served.worktree.join(".fgos").exists());
    assert_eq!(git(&served.worktree, &["status", "--porcelain"]), "");
    assert_eq!(git(&served.worktree, &["rev-parse", "HEAD"]), tip);

    fs::write(served.dir.join("mode"), "red").unwrap();
    let red = served.verify("red1");
    assert_eq!(
        (red["state"].as_str(), red["exit"].as_i64()),
        (Some("done"), Some(1)),
        "{red}"
    );
    assert_eq!(red["result"], json!({"passed": false}));

    fs::write(served.dir.join("mode"), "refused").unwrap();
    let refused = served.verify("no1");
    assert_eq!(refused["state"], "failed", "{refused}");
    assert_eq!(refused["code"], "verify-tree-dirty", "{refused}");
    assert_eq!(
        refused["message"], "the worktree is not its HEAD",
        "{refused}"
    );
}

#[test]
fn the_step_holds_the_gate_seat_and_its_private_tmpdir_is_gone_afterwards() {
    let served = serve("seat", "lead");
    fs::write(served.dir.join("mode"), "hold").unwrap();
    let worktree = served.worktree.to_string_lossy().into_owned();
    let reply = served.ask("held", &["demo", "verify", "--worktree", &worktree]);
    assert_eq!(reply["result"], "done", "{reply}");
    until("the step did not start", || {
        !served.said("tmpdir").is_empty()
    });
    let holder = stored(
        &served
            .dir
            .join("gate-state/locks")
            .join(fgos_run_supervisor::lanes::GATE_POOL)
            .join("0.holder.json"),
    );
    assert_eq!(holder["ticket"], "held", "{holder}");
    let running = stored(&served.ticket_file("lead-x", "held"));
    assert_eq!(running["gate"], true, "{running}");
    let tmp = PathBuf::from(served.said("tmpdir"));
    assert_eq!(running["tmpDir"].as_str(), tmp.to_str(), "{running}");
    // Short, under the fixed parent of this user, private.
    assert_eq!(tmp.parent(), Some(tmp_parent().as_path()));
    assert_eq!(tmp.file_name().unwrap().len(), 8);
    assert_eq!(
        fs::metadata(&tmp).unwrap().permissions().mode() & 0o777,
        0o700
    );
    // One worktree has one verify at a time: its build directory is its own.
    let second = served.ask("again", &["demo", "verify", "--worktree", &worktree]);
    assert_eq!(second["code"], "verify-worktree-busy", "{second}");
    assert!(
        second.to_string().contains("ticket held of head:lead-x"),
        "{second}"
    );
    assert!(!served.ticket_file("lead-x", "again").exists());
    fs::write(served.dir.join("go"), "").unwrap();
    let done = settled(&served.ticket_file("lead-x", "held"));
    assert_eq!(done["state"], "done", "{done}");
    assert!(!tmp.exists(), "the step's TMPDIR stayed");
    assert_eq!(served.verify("after")["state"], "done");
}

#[test]
fn every_refusal_writes_no_ticket_and_asks_the_owner_nothing() {
    let served = serve("refusals", "lead");
    let linked = served.worktree.to_string_lossy().into_owned();
    let main = served.dir.to_string_lossy().into_owned();
    let unregistered = served.dir.join("elsewhere");
    fs::create_dir_all(&unregistered).unwrap();
    let unregistered = unregistered.to_string_lossy().into_owned();
    let cases: [(&str, Vec<&str>, &str); 5] = [
        ("main", vec!["--worktree", &main], "verb-failed"),
        (
            "unregistered",
            vec!["--worktree", &unregistered],
            "verb-failed",
        ),
        ("missing", vec!["--base", "main"], "argv-not-allowed"),
        (
            "unknown",
            vec!["--worktree", &linked, "--checks", "x"],
            "argv-not-allowed",
        ),
        (
            "repeated",
            vec!["--worktree", &linked, "--base", "a", "--base", "b"],
            "argv-not-allowed",
        ),
    ];
    for (id, tail, code) in cases {
        let words: Vec<&str> = ["demo", "verify"].into_iter().chain(tail).collect();
        let reply = served.ask(id, &words);
        assert_eq!(reply["code"], code, "{id}: {reply}");
    }
    for persona in ["supervisor", "secretary", "shaper", "planner"] {
        let other = serve(&format!("refusals-{persona}"), persona);
        let linked = other.worktree.to_string_lossy().into_owned();
        let reply = other.ask("r", &["demo", "verify", "--worktree", &linked]);
        assert_eq!(reply["code"], "argv-not-allowed", "{persona}: {reply}");
        assert!(
            !other.dir.join(".fgos/runtime/head-tickets").exists(),
            "{persona}"
        );
        assert!(!other.dir.join("questions").exists(), "{persona}");
    }
    assert!(!served.dir.join(".fgos/runtime/head-tickets").exists());
    assert!(!served.dir.join("questions").exists());
    assert!(!served.dir.join("argv").exists(), "the verb ran");
}

/// A supervisor that died mid-step: the record of a dead session leader, and the pid of the process its session
/// still holds (the step that outlived it).
fn dead_runner_with_a_live_step() -> (Value, u32) {
    let mut command = Command::new("sh");
    command
        .args(["-c", "sleep 300 >/dev/null 2>&1 & echo $!; exec sleep 300"])
        .stdout(Stdio::piped());
    // SAFETY: setsid is async-signal-safe.
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut leader = command.spawn().unwrap();
    let mut line = String::new();
    std::io::BufReader::new(leader.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let step: u32 = line.trim().parse().unwrap();
    let record = facts::identity_of(ProcId(leader.id()))
        .unwrap()
        .to_record()
        .to_json();
    let _ = leader.kill();
    let _ = leader.wait();
    (record, step)
}

fn stopped(pid: u32) -> bool {
    facts::relation_of(ProcId(pid)).is_none_or(|relation| relation.is_gone())
}

/// A step that outlasts the stop: asked to end, a generation starts its successor and stays until it is killed, so
/// every sweep leaves a newer process of the session behind. The chain ends by itself after twelve generations.
const SUCCEEDING_STEP: &str = r#"#!/bin/sh
trap '[ "$2" -lt 12 ] && sh "$0" "$1" $(($2 + 1)) &' TERM
: > "$1"
n=0
while [ "$n" -lt 600 ]; do sleep 0.05 & wait $!; n=$((n + 1)); done
"#;

#[cfg(target_os = "linux")]
#[test]
fn a_tmpdir_is_kept_while_a_process_of_the_step_could_not_be_stopped() {
    let served = serve("unstopped", "lead");
    let script = served.dir.join("step.sh");
    fs::write(&script, SUCCEEDING_STEP).unwrap();
    let ready = served.dir.join("ready");
    let (file, tmp, first) = dead_ticket(&served.dir, "lead-x", "stays");
    let _ = Command::new("kill").arg(first.to_string()).status();
    // The same dead supervisor shape, with the succeeding step as what its session still holds.
    let mut command = Command::new("sh");
    command
        .args(["-c", r#"sh "$0" "$1" 0 >/dev/null 2>&1 & exec sleep 300"#])
        .args([&script, &ready]);
    // SAFETY: setsid is async-signal-safe.
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut leader = command.spawn().unwrap();
    until("the step did not set its trap", || ready.exists());
    let runner = facts::identity_of(ProcId(leader.id()))
        .unwrap()
        .to_record()
        .to_json();
    let _ = leader.kill();
    let _ = leader.wait();
    let mut ticket = stored(&file);
    ticket["runner"] = runner.clone();
    fs::write(&file, ticket.to_string()).unwrap();

    let reply = ask(
        &served.socket,
        &json!({"type": "REQUEST", "id": "r1", "verb": "ticket", "args": {"id": "stays"}}),
    );
    let kept = tmp.is_dir();
    // End the chain before judging, so a failed assertion leaves no process behind.
    until("the step's processes still run", || {
        let left = runner_session_members(&runner);
        for process in &left {
            let _ = signal_by_identity(process, Signal::Kill);
        }
        left.is_empty()
    });
    let _ = fs::remove_dir_all(&tmp);
    assert_eq!(reply["result"], "done", "{reply}");
    let logged = served.logged.lock().unwrap().clone();
    assert!(
        logged
            .iter()
            .any(|line| line.contains("stays.json") && line.contains("still run")),
        "the process that could not be stopped was not reported: {logged:?}"
    );
    assert!(
        kept,
        "the TMPDIR of a step that still ran was removed: {logged:?}"
    );
    assert_eq!(stored(&file)["code"], "runner-gone");
}

/// A `running` gate ticket of a dead supervisor under `root`, with a real step and a real private `TMPDIR`.
fn dead_ticket(root: &Path, head: &str, id: &str) -> (PathBuf, PathBuf, u32) {
    let tmp = tmp_parent().join(format!("t{}-{id}", std::process::id()));
    fs::create_dir_all(tmp.join("inside")).unwrap();
    let (runner, step) = dead_runner_with_a_live_step();
    let dir = root.join(".fgos/runtime/head-tickets").join(head);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{id}.json"));
    let ticket = json!({"id": id, "verb": "demo verify", "state": "running", "runner": runner,
        "startedAt": "2026-12-01T00:00:00.000Z", "gate": true, "tmpDir": tmp});
    fs::write(&file, ticket.to_string()).unwrap();
    (file, tmp, step)
}

fn assert_settled_and_stopped(file: &Path, tmp: &Path, step: u32) {
    let ticket = stored(file);
    assert_eq!(
        (ticket["state"].as_str(), ticket["code"].as_str()),
        (Some("failed"), Some("runner-gone")),
        "{ticket}"
    );
    assert!(ticket["message"].is_string(), "{ticket}");
    until("the orphaned step still runs", || stopped(step));
    assert!(!tmp.exists(), "the step's TMPDIR stayed");
}

#[test]
fn a_dead_supervisors_ticket_is_settled_on_read_with_its_step_stopped() {
    let served = serve("dead-read", "lead");
    let (file, tmp, step) = dead_ticket(&served.dir, "lead-x", "gone");
    assert!(!stopped(step));
    let reply = ask(
        &served.socket,
        &json!({"type": "REQUEST", "id": "r1", "verb": "ticket", "args": {"id": "gone"}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    assert_settled_and_stopped(&file, &tmp, step);
}

#[test]
fn the_next_gate_holder_settles_a_dead_ticket_of_any_head_before_its_own_step() {
    let served = serve("dead-gate", "lead");
    let tip = git(&served.worktree, &["rev-parse", "HEAD"]);
    let (file, tmp, step) = dead_ticket(&served.dir, "lead-old", "old");
    // Another head's, under a linked worktree of the project.
    let other = PathBuf::from(format!("{}-other", served.dir.display()));
    let _ = fs::remove_dir_all(&other);
    git(
        &served.dir,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &other.to_string_lossy(),
        ],
    );
    let (linked_file, linked_tmp, linked_step) = dead_ticket(&other, "lead-wt", "wt");
    let done = served.verify("next");
    assert_eq!(done["state"], "done", "{done}");
    let seen: Value = serde_json::from_str(&served.said("seen-old")).unwrap();
    assert_eq!(seen["code"], "runner-gone", "settled before the step ran");
    assert_settled_and_stopped(&file, &tmp, step);
    assert_settled_and_stopped(&linked_file, &linked_tmp, linked_step);
    assert_eq!(git(&served.worktree, &["rev-parse", "HEAD"]), tip);
    assert!(served.worktree.is_dir());
    let _ = fs::remove_dir_all(&other);
}

#[test]
fn settling_removes_a_tmpdir_only_when_it_is_a_real_directory_under_the_fixed_parent() {
    let served = serve("guards", "lead");
    let outside = served.dir.join("keep");
    fs::create_dir_all(&outside).unwrap();
    let parent = tmp_parent();
    fs::create_dir_all(&parent).unwrap();
    let link = parent.join(format!("l{}", std::process::id()));
    let _ = fs::remove_file(&link);
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    for (id, named) in [("out", &outside), ("link", &link)] {
        let (file, own, step) = dead_ticket(&served.dir, "lead-x", id);
        let mut ticket = stored(&file);
        ticket["tmpDir"] = json!(named);
        fs::write(&file, ticket.to_string()).unwrap();
        let kept = settle_dead_runner(&file, &ticket).unwrap();
        assert!(matches!(kept, Settled::Stored(Some(_))), "{id}: {kept:?}");
        assert_eq!(stored(&file)["code"], "runner-gone", "{id}");
        assert!(outside.is_dir(), "{id}");
        until("the orphaned step still runs", || stopped(step));
        let _ = fs::remove_dir_all(own);
    }
    assert!(
        fs::symlink_metadata(&link).is_ok(),
        "the symlink was removed"
    );
    let _ = fs::remove_file(&link);
    // The reaper that `recover` and the keeper run finds a dead gate ticket too, with no checkout to reap.
    let (file, tmp, step) = dead_ticket(&served.dir, "lead-x", "reaped");
    let report = reap_release_checkouts(&served.dir, &[], &|_, _| panic!("no checkout to remove"));
    assert!(report.settled_tickets.contains(&file), "{report:?}");
    assert_settled_and_stopped(&file, &tmp, step);
}

fn build_dirs(served: &Served) -> fgos_convention::WorktreeBuildDirectories {
    fgos_convention::worktree_build_directories(&worktrees_of(&served.dir), &served.worktree)
        .unwrap()
}

/// A tiny cargo project at `tree` whose program prints a function only `name` has, through a path crate that is not
/// a member of its workspace.
fn cargo_tree(tree: &Path, name: &str) {
    let manifest = |package: &str| {
        format!("[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n")
    };
    fs::create_dir_all(tree.join("src")).unwrap();
    fs::create_dir_all(tree.join("dep/src")).unwrap();
    fs::write(
        tree.join("Cargo.toml"),
        format!(
            "{}[workspace]\nexclude = [\"dep\"]\n[dependencies]\ndep = {{ path = \"dep\" }}\n",
            manifest("tiny")
        ),
    )
    .unwrap();
    fs::write(tree.join("dep/Cargo.toml"), manifest("dep")).unwrap();
    fs::write(
        tree.join("dep/src/lib.rs"),
        format!("pub fn dep_{name}() -> &'static str {{ \"{name}\" }}\n"),
    )
    .unwrap();
    fs::write(
        tree.join("src/lib.rs"),
        format!("pub fn only_{name}() -> &'static str {{ \"{name}\" }}\n"),
    )
    .unwrap();
    fs::write(
        tree.join("src/main.rs"),
        format!("fn main() {{ print!(\"{{}}-{{}}\", tiny::only_{name}(), dep::dep_{name}()); }}\n"),
    )
    .unwrap();
}

// No other test proves this: only a real cargo shows that the verify of one worktree cannot take another tree's crates
// for its own.
#[test]
fn a_ticketed_verify_runs_its_own_worktrees_code_whatever_another_tree_built() {
    let served = serve("own-build", "lead");
    let other = served.dir.join("other-tree");
    // The worktree is written before the other tree is built, so its sources are older than every artifact of it.
    cargo_tree(&served.worktree, "b");
    cargo_tree(&other, "a");
    for target in [
        served
            .dir
            .join(&fgos_convention::build_directory("release").path),
        build_dirs(&served).workers,
    ] {
        let built = Command::new("cargo")
            .args(["build", "-q", "--offline"])
            .env("CARGO_TARGET_DIR", &target)
            .current_dir(&other)
            .status()
            .unwrap();
        assert!(built.success());
    }
    fs::write(served.dir.join("mode"), "cargo").unwrap();
    let first = served.verify("own1");
    assert_eq!(first["result"]["ran"], "b-b", "{first}");
    let second = served.verify("own2");
    assert_eq!(second["result"]["ran"], "b-b", "{second}");
    assert!(
        !served.said("cargo-log").contains("Compiling"),
        "{}",
        served.said("cargo-log")
    );
    // A gate directory that is a checkout is never built into.
    fs::create_dir_all(build_dirs(&served).gate.join(".git")).unwrap();
    let refused = served.verify("own3");
    assert_eq!(refused["state"], "failed", "{refused}");
    assert!(
        refused.to_string().contains("build-directory-unusable"),
        "{refused}"
    );
}
