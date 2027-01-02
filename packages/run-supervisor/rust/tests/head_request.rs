//! The head request socket's wire contract and its enforcement
//! (`packages/run-supervisor/contracts/head-request.v1.json`): who may connect, what a frame may be, which
//! checks come in which order, one request at a time, a bounded verb, and the route child that runs it.
//! The route child is a script standing in for the host binary; what the verb itself does is the Node
//! payload's own proof. A wrong uid cannot be produced unprivileged, so that predicate is unit-tested in
//! `src/head_request.rs`.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use fgos_identity::resolve::{HeadRef, WriterKey, ENV_ORDER};
use fgos_process::{facts, ProcId};
use fgos_run_supervisor::go_channel::{read_frame, write_frame, MAX_FRAME_BYTES};
use fgos_run_supervisor::head_request::{
    identity_bind, identity_holds, identity_pending_rotation, identity_registered, identity_take,
    release_on_request, store_final_ticket, BusyWait, CatchUpRefusal, Config, HeadRequests,
    HoldError, PublishRefusal, Served as ReleaseServed, Unattended, WritePublisher, BIND_VERB,
    MAX_REQUEST_BYTES, MAX_REQUEST_VALUES, WRITE_VERB,
};
use serde_json::{json, Value};

struct Served {
    dir: PathBuf,
    socket: PathBuf,
    log: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    pump: Option<JoinHandle<()>>,
    /// The longest one `poll` call took: the supervisor's tick must never wait on a request.
    slowest_poll: Arc<Mutex<Duration>>,
}

impl Drop for Served {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(pump) = self.pump.take() {
            let _ = pump.join();
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A server over a script that stands in for the host binary, polled the way the supervisor's tick polls it.
fn serve(
    name: &str,
    script_body: &str,
    holds: Result<bool, String>,
    verbs: &[&str],
    timeout: Duration,
) -> Served {
    serve_with(
        name,
        script_body,
        holds,
        Identity::default(),
        verbs,
        timeout,
    )
}

/// What the answered verb asks Identity: is the attempt registered, and the move of the role (counted); and the gate
/// a session write's caller must run under, checked for real (by default this test process, the one that connects).
struct Identity {
    registered: Result<bool, String>,
    /// What the pending-rotation check answers when the role is not held: the predecessor's name, or none.
    pending: Option<String>,
    take: Result<(), String>,
    took: Arc<Mutex<u32>>,
    gate: HeadRef,
    publish: Publish,
}

/// The publish port of a session write, stubbed: what the catch-up answers, whether the path is clean, what the
/// publish answers, and the calls it got in order (`catch up`, `clean <path>`, `publish <path>`) with the file's content
/// at the moment of each.
#[derive(Clone)]
struct Publish {
    caught_up: Result<(), CatchUpRefusal>,
    clean: Result<bool, PublishRefusal>,
    /// Content a commit landing during the catch-up puts in the file (the catch-up fast-forwards the checkout).
    landed_by_catch_up: Option<String>,
    /// A file (path, content) a commit landing during the catch-up creates.
    landed_by_catch_up_at: Option<(String, String)>,
    /// Content another writer puts in the file while the publish waits.
    edited_during_publish: Option<String>,
    commit: Result<String, PublishRefusal>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl Default for Publish {
    fn default() -> Publish {
        Publish {
            caught_up: Ok(()),
            clean: Ok(true),
            landed_by_catch_up: None,
            landed_by_catch_up_at: None,
            edited_during_publish: None,
            commit: Ok("c0ffee".to_string()),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

/// The port of a server whose test sends no session write.
/// A 40-hex stand-in for a blob id: equal content gives an equal id.
fn stub_oid(content: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:040x}", hasher.finish())
}

// Why no existing test proves it: the socket proofs serve no host refusal, so none sees what reaches the question or
// that its answer comes before the grant.
#[test]
fn the_hosts_refusal_of_a_path_precedes_the_grant_and_is_asked_only_about_a_plain_relative_path() {
    let asked = std::cell::RefCell::new(Vec::new());
    let code = |path: &str| {
        let args = json!({"path": path, "content": "x"});
        let host = |rel: &str| {
            asked.borrow_mut().push(rel.to_owned());
            Some(fgos_run_supervisor::head_request::PathRefusal {
                code: "host-code",
                detail: "why".into(),
            })
        };
        fgos_run_supervisor::head_request::granted_write(&[], host, &args)
            .unwrap_err()
            .code
    };
    for path in ["/etc/passwd", "../up.md", "a//b.md", "a\\b.md", ""] {
        assert_eq!(code(path), "path-invalid", "{path}");
    }
    assert_eq!(code("a/b.md"), "host-code");
    assert_eq!(*asked.borrow(), ["a/b.md"]);
}

fn no_publisher() -> WritePublisher {
    WritePublisher {
        refuses_write: Arc::new(|_, _| unreachable!("no session write in this test")),
        catch_up: Arc::new(|_, _| unreachable!("no session write in this test")),
        path_clean: Arc::new(|_, _| unreachable!("no session write in this test")),
        path_oid: Arc::new(|_, _| unreachable!("no session write in this test")),
        publish: Arc::new(|_, _, _, _| unreachable!("no session write in this test")),
        save: Arc::new(|_, _, _, _| unreachable!("no session save in this test")),
        check_records: Arc::new(fgos_run_supervisor::route::NoCheckRecords),
    }
}

fn refusal(code: &str, detail: &str) -> PublishRefusal {
    PublishRefusal {
        code: code.to_string(),
        detail: detail.to_string(),
    }
}

fn head_of(pid: u32) -> HeadRef {
    HeadRef {
        pid,
        start_time: facts::identity_of(ProcId(pid)).unwrap().start_time,
    }
}

impl Default for Identity {
    fn default() -> Identity {
        Identity {
            registered: Ok(true),
            pending: None,
            take: Ok(()),
            took: Arc::new(Mutex::new(0)),
            gate: head_of(std::process::id()),
            publish: Publish::default(),
        }
    }
}

fn serve_with(
    name: &str,
    script_body: &str,
    holds: Result<bool, String>,
    identity: Identity,
    verbs: &[&str],
    timeout: Duration,
) -> Served {
    serve_config(name, script_body, holds, identity, verbs, timeout, |cfg| {
        cfg
    })
}

fn serve_config(
    name: &str,
    script_body: &str,
    holds: Result<bool, String>,
    identity: Identity,
    // What a test once granted by list; the persona of the table decides now (a secretary here).
    _verbs: &[&str],
    timeout: Duration,
    configure: impl FnOnce(Config) -> Config,
) -> Served {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-req-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("host.sh");
    fgos_process::test_support::install_script(
        &script,
        format!("#!/bin/sh\n{script_body}\n").as_bytes(),
    );

    let socket = dir.join("req.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    let server = HeadRequests::new(configure(Config {
        run_dir: dir.clone(),
        host_bin: script.to_string_lossy().into_owned(),
        request_host_bin: None,
        check_records: std::sync::Arc::new(fgos_run_supervisor::route::NoCheckRecords),
        cwd: dir.clone(),
        worktree: None,
        project_root: dir.clone(),
        env: BTreeMap::from([("OUT".to_string(), dir.to_string_lossy().into_owned())]),
        lock_root: dir.join("gate-state/locks"),
        persona: "secretary".to_string(),
        role: "head:secretary-miu".to_string(),
        machine_name: "fg-server2".to_string(),
        writes: GRANTED_WRITES.iter().map(|w| w.to_string()).collect(),
        verb_timeout: timeout,
        busy_wait: BusyWait::real(),
        holds_role: Box::new(move || {
            holds.clone().map_err(|code| HoldError {
                code,
                detail: "internal identity text".into(),
            })
        }),
        pending_rotation: Box::new({
            let pending = identity.pending.clone();
            move || Ok(pending.clone())
        }),
        registered: Box::new({
            let registered = identity.registered.clone();
            move || {
                registered.clone().map_err(|code| HoldError {
                    code,
                    detail: "internal identity text".into(),
                })
            }
        }),
        take_role: Box::new({
            let (take, took) = (identity.take.clone(), identity.took.clone());
            move |_take| {
                *took.lock().unwrap() += 1;
                take.clone().map_err(|code| HoldError {
                    code,
                    detail: "internal identity text".into(),
                })
            }
        }),
        bind_session: Box::new(|_, _| {
            Err(HoldError {
                code: "not-in-this-test".into(),
                detail: String::new(),
            })
        }),
        caller_under_gate: Box::new({
            let gate = identity.gate.clone();
            move |peer| {
                fgos_identity::directory::caller_under_head(&gate, peer.unwrap()).map_err(|r| {
                    HoldError {
                        code: r.reason.to_string(),
                        detail: r.detail,
                    }
                })
            }
        }),
        catch_up: Box::new({
            let publish = identity.publish.clone();
            move |root| {
                publish.calls.lock().unwrap().push("catch up".into());
                if let Some(landed) = &publish.landed_by_catch_up {
                    fs::write(root.join("docs/backlog.md"), landed).unwrap();
                }
                if let Some((path, landed)) = &publish.landed_by_catch_up_at {
                    fs::write(root.join(path), landed).unwrap();
                }
                publish.caught_up.clone()
            }
        }),
        path_clean: Box::new({
            let publish = identity.publish.clone();
            move |root, path| {
                let seen = fs::read_to_string(root.join(path)).unwrap_or_default();
                publish
                    .calls
                    .lock()
                    .unwrap()
                    .push(format!("clean {path} {seen:?}"));
                publish.clean.clone()
            }
        }),
        // The stub's blob id of a file is a hex digest of its content, so a test names the id it read.
        // Like the real adapter, it refuses a symlink or a non-file, so a test shows the request checks the granted
        // path before reading its content.
        path_oid: Box::new(|root, path| {
            let file = root.join(path);
            if !fs::symlink_metadata(&file)
                .map(|m| m.is_file())
                .unwrap_or(false)
            {
                return Err(PublishRefusal {
                    code: "write-path-unreadable".into(),
                    detail: format!("{path} is not a regular file"),
                });
            }
            Ok(stub_oid(&fs::read_to_string(file).unwrap_or_default()))
        }),
        publish_write: Box::new({
            let publish = identity.publish.clone();
            move |root, path| {
                let seen = fs::read_to_string(root.join(path)).unwrap_or_default();
                publish
                    .calls
                    .lock()
                    .unwrap()
                    .push(format!("publish {path} {seen:?}"));
                if let Some(edit) = &publish.edited_during_publish {
                    fs::write(root.join(path), edit).unwrap();
                }
                publish.commit.clone()
            }
        }),
        save_commit: Box::new({
            let publish = identity.publish.clone();
            move |_, paths, message| {
                publish
                    .calls
                    .lock()
                    .unwrap()
                    .push(format!("save {paths:?} {message:?}"));
                publish
                    .commit
                    .clone()
                    .map(|commit| json!({"commit": commit, "paths": paths}))
            }
        }),
        log: Box::new(move |line| sink.lock().unwrap().push(line.to_string())),
    }));
    let stop = Arc::new(AtomicBool::new(false));
    let slowest = Arc::new(Mutex::new(Duration::ZERO));
    let (stop_flag, slowest_poll) = (stop.clone(), slowest.clone());
    let pump = std::thread::spawn(move || {
        while !stop_flag.load(Ordering::SeqCst) {
            let at = Instant::now();
            server.poll(&listener);
            let took = at.elapsed();
            let mut worst = slowest_poll.lock().unwrap();
            *worst = (*worst).max(took);
            drop(worst);
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    Served {
        dir,
        socket,
        log,
        stop,
        pump: Some(pump),
        slowest_poll: slowest,
    }
}

/// The writes grant of every test server: a granted file, a granted directory, a file behind a symlinked directory,
/// a symlink as the file itself, a file that does not exist, a directory whose plain files may be created, and the
/// same grant over a symlinked directory.
const GRANTED_WRITES: [&str; 7] = [
    "docs/backlog.md",
    "plans",
    "link/backlog.md",
    "docs/leaf.md",
    "docs/missing.md",
    "plans/backlog/*",
    "link/*",
];

/// The release directory name the activation record's artifactDigest selects.
fn digest_of(digit: &str) -> String {
    format!("sha256:{}", digit.repeat(64))
}

#[test]
fn live_requests_pick_up_activation_but_dev_hosts_stay_pinned_and_bad_activation_falls_back() {
    // This owns release selection at the socket boundary; the payload proof owns nested host calls.
    for dev in [false, true] {
        let name = if dev { "release-dev" } else { "release-live" };
        let server = serve_config(
            name,
            "echo '{\"result\":\"done\",\"data\":{\"release\":\"dev\"}}'",
            Ok(true),
            Identity::default(),
            &["session start"],
            Duration::from_secs(5),
            |mut cfg| {
                let project = cfg.cwd.clone();
                for (release, digit) in [("one", "1"), ("two", "2")] {
                    let bin = project
                        .join("state/releases")
                        .join(digest_of(digit))
                        .join("bin");
                    fs::create_dir_all(&bin).unwrap();
                    let host = bin.join("fgos");
                    fgos_process::test_support::install_script(&host, format!("#!/bin/sh\necho '{{\"result\":\"done\",\"data\":{{\"release\":\"{release}\"}}}}'\n").as_bytes());
                }
                let installation = project.join(".fgos/installation");
                fs::create_dir_all(&installation).unwrap();
                fs::write(
                    installation.join("activation.json"),
                    json!({"status":"ready", "artifactDigest":digest_of("1"), "releasePath":project.join("state/releases").join(digest_of("1"))})
                        .to_string(),
                )
                .unwrap();
                if !dev {
                    cfg.host_bin = project
                        .join("state/releases")
                        .join(digest_of("1"))
                        .join("bin/fgos")
                        .to_string_lossy()
                        .into_owned();
                }
                cfg.request_host_bin =
                    Some(fgos_run_supervisor::head_request::request_host_bin_in(
                        &project,
                        &cfg.host_bin,
                        &project.join("state/releases"),
                    ));
                cfg
            },
        );
        assert_eq!(
            ask(&server.socket, "session start")["data"]["release"],
            if dev { "dev" } else { "one" }
        );
        let record = server.dir.join(".fgos/installation/activation.json");
        fs::write(
            &record,
            json!({"status":"ready", "artifactDigest":digest_of("2"), "releasePath":server.dir.join("state/releases").join(digest_of("2"))})
                .to_string(),
        )
        .unwrap();
        assert_eq!(
            ask(&server.socket, "session start")["data"]["release"],
            if dev { "dev" } else { "two" }
        );
        for bad in [
            "not json".to_string(),
            json!({"status":"ready", "artifactDigest":digest_of("3"), "releasePath":server.dir.join("state/releases").join(digest_of("3"))})
                .to_string(),
        ] {
            fs::write(&record, bad).unwrap();
            assert_eq!(
                ask(&server.socket, "session start")["data"]["release"],
                if dev { "dev" } else { "one" }
            );
        }
        // Reply precedes the normal request log, but the fallback log always precedes the reply.
        assert_eq!(
            server
                .log
                .lock()
                .unwrap()
                .iter()
                .filter(|line| line.starts_with("head-request r1 release-fallback: "))
                .count(),
            if dev { 0 } else { 2 }
        );
    }
}

const DONE_LINE: &str = r#"cat > "$OUT/stdin.json"; echo "$@" > "$OUT/argv"; echo '{"v":1,"protocol":1,"result":"done","data":{"key":"head-planner-x-1"}}'"#;

fn granted(name: &str, body: &str) -> Served {
    serve(
        name,
        body,
        Ok(true),
        &["session start"],
        Duration::from_secs(20),
    )
}

fn request(socket: &Path, frame: &Value) -> Value {
    let mut stream = UnixStream::connect(socket).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .unwrap();
    write_frame(&mut stream, frame).unwrap();
    read_frame(&mut stream).expect("a REPLY frame")
}

fn ask(socket: &Path, verb: &str) -> Value {
    request(
        socket,
        &json!({"type": "REQUEST", "id": "r1", "verb": verb, "args": {"persona": "planner", "name": "x"}}),
    )
}

/// One `fgos` argv frame, the head's window to the host.
fn ask_argv(socket: &Path, argv: &[&str]) -> Value {
    request(
        socket,
        &json!({"type": "REQUEST", "id": "r1", "verb": "fgos", "args": {"argv": argv}}),
    )
}

/// One `can-i` frame: what the table says about an argv.
fn can_i(socket: &Path, argv: &[&str]) -> Value {
    request(
        socket,
        &json!({"type": "REQUEST", "id": "r1", "verb": "can-i", "args": {"argv": argv}}),
    )
}

fn wait_for_log(served: &Served, needle: &str) -> Vec<String> {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let lines = served.log.lock().unwrap().clone();
        if lines.iter().any(|l| l.contains(needle)) || Instant::now() > until {
            return lines;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_granted_request_runs_the_route_child_and_returns_its_line() {
    let served = granted("granted", DONE_LINE);
    let reply = ask(&served.socket, "session start");
    assert_eq!(reply["type"], "REPLY");
    assert_eq!(reply["id"], "r1");
    assert_eq!(reply["result"], "done");
    assert_eq!(reply["data"]["key"], "head-planner-x-1");
    let argv = fs::read_to_string(served.dir.join("argv")).unwrap();
    assert!(
        argv.starts_with("internal head-relay --protocol 1 --run-dir "),
        "{argv}"
    );
    let stdin: Value =
        serde_json::from_str(&fs::read_to_string(served.dir.join("stdin.json")).unwrap()).unwrap();
    assert_eq!(stdin["verb"], "session start");
    assert_eq!(stdin["args"]["persona"], "planner");
    // One log line per request, never its arguments.
    let lines = wait_for_log(&served, "done");
    assert_eq!(lines, vec!["head-request r1 session start done -"]);
}

fn serve_stdin_host(name: &str) -> Served {
    serve_config(
        name,
        "cat > \"$OUT/stdin\"; echo \"$@\" > \"$OUT/argv\"; echo '{\"data\":{\"id\":\"p-aaaaaaaaaa\",\"warnings\":[]}}'",
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "shaper".into();
            cfg.role = "head:shaper-x".into();
            cfg
        },
    )
}

fn ask_argv_with_stdin(socket: &Path, argv: &[&str], stdin: &str) -> Value {
    request(
        socket,
        &json!({"type": "REQUEST", "id": "r1", "verb": "fgos", "args": {"argv": argv, "stdin": stdin}}),
    )
}

#[test]
fn a_forwarded_requests_stdin_reaches_the_host_childs_stdin_and_the_table_still_decides_the_argv() {
    let served = serve_stdin_host("forward-stdin");
    let body = "{\"title\":\"a row\"}\n";
    let reply = ask_argv_with_stdin(&served.socket, &["backlog", "add", "--input", "-"], body);
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"]["id"], "p-aaaaaaaaaa");
    assert_eq!(fs::read_to_string(served.dir.join("stdin")).unwrap(), body);
    assert_eq!(
        fs::read_to_string(served.dir.join("argv")).unwrap().trim(),
        "backlog add --input - --json"
    );
    let verdict = can_i(&served.socket, &["backlog", "add", "--input", "-"]);
    assert_eq!(verdict["data"]["decision"], "allow", "{verdict}");
}

// The test above proves stdin reaches the host for `backlog add`; no test proves the table lets each text command of
// `backlog set` through with a text a shell would mangle.
#[test]
fn each_text_command_of_a_row_reaches_the_host_through_a_heads_window_with_its_text_unchanged() {
    let text = "`git log` $HOME $(x)\n\n| a |\n|---|\n\n```sh\n# not a heading\n```\n";
    for (name, flags) in [
        ("append", &["--append-note"][..]),
        ("rewrite", &["--rewrite", "why"][..]),
        ("replace", &["--replace", "done-when"][..]),
    ] {
        let served = serve_stdin_host(&format!("row-text-{name}"));
        let mut argv = vec!["backlog", "set", "p-aaaaaaaaaa"];
        argv.extend_from_slice(flags);
        let body = if name == "replace" {
            json!({"old": "a", "new": text}).to_string()
        } else {
            text.to_owned()
        };
        let reply = ask_argv_with_stdin(&served.socket, &argv, &body);
        assert_eq!(reply["result"], "done", "{name}: {reply}");
        assert_eq!(fs::read_to_string(served.dir.join("stdin")).unwrap(), body);
        assert_eq!(
            fs::read_to_string(served.dir.join("argv")).unwrap().trim(),
            format!("{} --json", argv.join(" "))
        );
    }
}

// No existing test proves the window's private copies are removed after the host answers; a handoff has two of them.
#[test]
fn a_handoffs_private_file_copies_reach_the_host_and_are_gone_after_it_answers_or_fails() {
    for (name, ending) in [
        ("ok", "echo '{\"data\":{\"ok\":true}}'"),
        ("fail", "exit 3"),
    ] {
        let served = serve_config(
            &format!("handoff-copies-{name}"),
            &format!(
                "echo \"$@\" > \"$OUT/argv\"; for a in \"$@\"; do case \"$a\" in */window-file-*) cat \"$a\" >> \"$OUT/seen\";; esac; done; {ending}"
            ),
            Ok(true),
            Identity::default(),
            &[],
            Duration::from_secs(5),
            |mut cfg| {
                cfg.persona = "lead".into();
                cfg.role = "head:lead-x".into();
                cfg
            },
        );
        fs::write(served.dir.join("locate.json"), "LOCATE").unwrap();
        fs::write(served.dir.join("material.md"), "MATERIAL").unwrap();
        let reply = ask_argv(
            &served.socket,
            &[
                "knowledge",
                "handoff",
                "--capture-id",
                "c",
                "--request",
                "r",
                "--locate-file",
                "locate.json",
                "--material-file",
                "material.md",
            ],
        );
        assert_eq!(
            reply["result"],
            if name == "ok" { "done" } else { "refused" },
            "{reply}"
        );
        assert_eq!(
            fs::read_to_string(served.dir.join("seen")).unwrap(),
            "LOCATEMATERIAL"
        );
        let left: Vec<_> = fs::read_dir(&served.dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("window-file-"))
            .collect();
        assert!(left.is_empty(), "{name}: {left:?}");
    }
}

#[test]
fn a_forwarded_requests_stdin_over_the_cap_or_not_a_string_is_refused_and_nothing_runs() {
    let served = serve_stdin_host("forward-stdin-over");
    let argv = ["backlog", "add", "--input", "-"];
    // A body over the cap makes a frame over the GO limit, which only a `session write` may send: the request is
    // refused before the host starts, and the reply names the request's own id.
    let frame = json!({"type": "REQUEST", "id": "r1", "verb": "fgos",
        "args": {"argv": argv, "stdin": "x".repeat(64 * 1024 + 1)}})
    .to_string();
    let mut stream = UnixStream::connect(&served.socket).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .unwrap();
    stream
        .write_all(&(frame.len() as u32).to_be_bytes())
        .unwrap();
    stream.write_all(frame.as_bytes()).unwrap();
    let over = read_frame(&mut stream).expect("a REPLY frame");
    assert_eq!(over["result"], "refused", "{over}");
    assert_eq!(over["code"], "bad-frame", "{over}");
    drop(stream);
    let not_text = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "r1", "verb": "fgos", "args": {"argv": argv, "stdin": 7}}),
    );
    assert_eq!(not_text["code"], "bad-args", "{not_text}");
    assert!(
        !served.dir.join("argv").exists(),
        "the host was never started"
    );
    let at_cap = ask_argv_with_stdin(&served.socket, &argv, &"x".repeat(60 * 1024));
    assert_eq!(at_cap["result"], "done", "{at_cap}");
}

#[test]
fn a_rotation_frame_preserves_decimal_exponent_and_integer_numbers_for_the_route() {
    // The existing route wiring proof uses strings only; it cannot observe the bounded decoder's
    // arbitrary-precision number handling. Send raw JSON so the exponent reaches that decoder as written.
    let served = serve(
        "rotation-numbers",
        DONE_LINE,
        Ok(true),
        &["session rotate"],
        Duration::from_secs(20),
    );
    let body = br#"{"type":"REQUEST","id":"r1","verb":"session rotate","args":{"measure":{"fraction":0.33},"exponent":1e-3,"integer":42,"large":18446744073709551616}}"#;
    let mut stream = UnixStream::connect(&served.socket).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .unwrap();
    stream
        .write_all(&(body.len() as u32).to_be_bytes())
        .unwrap();
    stream.write_all(body).unwrap();
    let reply = read_frame(&mut stream).expect("a REPLY frame");
    assert_eq!(reply["result"], "done", "{reply}");
    let routed_text = fs::read_to_string(served.dir.join("stdin.json")).unwrap();
    assert!(
        !routed_text.contains("$serde_json::private::Number"),
        "the route must receive number tokens, not serde's private map: {routed_text}"
    );
    let routed: Value = serde_json::from_str(&routed_text).unwrap();
    let args = &routed["args"];
    for number in [
        &args["measure"]["fraction"],
        &args["exponent"],
        &args["integer"],
        &args["large"],
    ] {
        assert!(number.is_number(), "not a JSON number: {number}");
    }
    assert_eq!(args["measure"]["fraction"].as_f64(), Some(0.33));
    assert_eq!(args["exponent"].as_f64(), Some(0.001));
    assert_eq!(args["integer"].as_u64(), Some(42));
    let expected_large: Value = serde_json::from_str("18446744073709551616").unwrap();
    assert_eq!(args["large"], expected_large);
}

#[test]
fn an_answer_too_large_for_one_reply_frame_is_refused_by_name_and_never_dropped() {
    // The route's line (kept up to 65536 bytes) just fits; the reply around the same data does not.
    let served = granted(
        "too-large",
        r#"cat > /dev/null; printf '{"v":1,"protocol":1,"result":"done","data":{"big":"%s"}}\n' "$(head -c 65480 /dev/zero | tr '\0' a)""#,
    );
    let reply = ask(&served.socket, "session start");
    assert_eq!(reply["result"], "refused", "{reply}");
    assert_eq!(reply["code"], "reply-too-large");
    assert!(
        reply["detail"].as_str().unwrap().contains("bytes"),
        "{reply}"
    );
    wait_for_log(&served, "refused reply-too-large");
}

#[test]
fn a_role_identity_does_not_give_this_session_is_refused_before_the_verb_is_looked_at() {
    for holds in [Ok(false), Err("machine-id-missing".to_string())] {
        let failed = holds.is_err();
        let served = serve(
            "role",
            DONE_LINE,
            holds,
            &["session start"],
            Duration::from_secs(5),
        );
        let reply = ask(&served.socket, "not even a verb");
        assert_eq!(reply["result"], "refused");
        assert_eq!(reply["code"], "role-not-held");
        assert!(!served.dir.join("argv").exists(), "no route child ran");
        if failed {
            // The client is told Identity's code only; its text goes to the log.
            assert_eq!(reply["detail"], "machine-id-missing");
            let lines = wait_for_log(&served, "internal identity text");
            assert!(
                lines
                    .iter()
                    .any(|l| l
                        == "head-request r1 identity machine-id-missing: internal identity text"),
                "{lines:?}"
            );
        } else {
            assert!(reply.get("detail").is_none());
        }
    }
}

#[test]
fn a_verb_the_envelope_does_not_grant_is_refused() {
    let served = granted("verb", DONE_LINE);
    // Only a lead creates a worktree; the table has no such row for the secretary.
    let reply = ask(&served.socket, "worktree create");
    assert_eq!(reply["code"], "verb-not-granted");
    let detail = "worktree create is not in the grant of head:secretary-miu (secretary)";
    assert_eq!(
        reply["detail"], detail,
        "names the verb and the role: {reply}"
    );
    assert!(!served.dir.join("argv").exists());
    assert_eq!(
        wait_for_log(&served, "refused"),
        vec![format!(
            "head-request r1 worktree create refused verb-not-granted: {detail}"
        )]
    );
}

#[test]
fn an_oversize_or_malformed_frame_gets_bad_frame_and_the_connection_closes() {
    let served = granted("frame", DONE_LINE);
    let mut oversize = UnixStream::connect(&served.socket).unwrap();
    oversize
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    oversize
        .write_all(&((MAX_REQUEST_BYTES + 1) as u32).to_be_bytes())
        .unwrap();
    let reply = read_frame(&mut oversize).expect("a refusal");
    assert_eq!(
        (reply["result"].as_str(), reply["code"].as_str()),
        (Some("refused"), Some("bad-frame"))
    );
    assert_eq!(
        reply["detail"],
        format!(
            "the frame is {} bytes and a request holds at most {MAX_REQUEST_BYTES}",
            MAX_REQUEST_BYTES + 1
        ),
        "the refusal names the size sent and the limit it hit"
    );
    assert!(
        read_frame(&mut oversize).is_err(),
        "closed after the refusal"
    );
    for frame in [
        json!({"type": "HELLO", "id": "r1", "verb": "session start", "args": {}}),
        json!({"type": "REQUEST", "id": "bad id!", "verb": "session start", "args": {}}),
        json!({"type": "REQUEST", "id": "r1", "verb": "session start", "args": []}),
    ] {
        assert_eq!(
            request(&served.socket, &frame)["code"],
            "bad-frame",
            "{frame}"
        );
    }
    assert!(!served.dir.join("argv").exists());
}

#[test]
fn a_second_request_while_one_runs_is_busy_and_the_tick_is_never_held() {
    let served = granted(
        "busy",
        r#"cat > /dev/null; sleep 1; echo '{"v":1,"protocol":1,"result":"done","data":{}}'"#,
    );
    let socket = served.socket.clone();
    let first = std::thread::spawn(move || ask(&socket, "session start"));
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(ask(&served.socket, "session start")["code"], "busy");
    assert_eq!(first.join().unwrap()["result"], "done");
    assert!(
        *served.slowest_poll.lock().unwrap() < Duration::from_millis(250),
        "a pending request held the supervisor's poll"
    );
    // After it ended the next one runs again.
    assert_eq!(ask(&served.socket, "session start")["result"], "done");
}

/// A long verb (`land`, `run`) answers a ticket at once: the route child starts its runner detached and exits, so the
/// reply comes long before the verb limit while the runner goes on and finishes after the request is over.
///
/// The route child here is a shell that forks the runner and exits. `run_bounded_command` kills the route child's
/// process group when the child exits, so a runner that has not yet called `setsid` when the child exits dies with
/// it. A real runner leaves the group before its spawner returns (Node's `detached: true` is `setsid` in the child);
/// this script must do the same, so it answers only after the runner wrote `runner-started` from inside its own
/// session. Without that wait the test raced the scheduler: any delay between the fork and `setsid` (a loaded
/// machine) lost the runner and failed the test after its 10 s wait.
#[test]
fn a_ticket_verb_answers_at_once_while_its_detached_runner_outlives_the_route_child() {
    let served = serve(
        "ticket",
        r#"cat > /dev/null; (perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV' sh -c 'touch "$0/runner-started"; sleep 2; echo finished > "$0/runner-done"' "$OUT" >/dev/null 2>&1 </dev/null &); n=0; while [ ! -e "$OUT/runner-started" ] && [ $n -lt 200 ]; do n=$((n+1)); sleep 0.05; done; echo '{"v":1,"protocol":1,"result":"done","data":{"ticket":"r1","state":"running"}}'"#,
        Ok(true),
        &["land"],
        Duration::from_secs(20),
    );
    let started = Instant::now();
    let reply = ask(&served.socket, "land");
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the reply waited for the runner: {:?}",
        started.elapsed()
    );
    assert_eq!(reply["result"], "done");
    assert_eq!(reply["data"]["state"], "running");
    assert!(!served.dir.join("runner-done").exists());
    let until = Instant::now() + Duration::from_secs(10);
    while !served.dir.join("runner-done").exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        served.dir.join("runner-done").exists(),
        "the runner did not survive the route child"
    );
}

#[test]
fn a_verb_that_outlives_its_limit_is_killed_and_refused_verb_timeout() {
    let served = serve(
        "timeout",
        "cat > /dev/null; sleep 30",
        Ok(true),
        &["session start"],
        Duration::from_millis(400),
    );
    let started = Instant::now();
    let reply = ask(&served.socket, "session start");
    assert_eq!(reply["code"], "verb-timeout");
    assert!(started.elapsed() < Duration::from_secs(10));
    // Only `workflow propose` is given longer than one verb timeout.
    use fgos_run_supervisor::head_request::verb_timeout_factor;
    assert_eq!(verb_timeout_factor(&["workflow", "propose", "--json"]), 3);
    assert_eq!(verb_timeout_factor(&["workflow", "status"]), 1);
    assert_eq!(verb_timeout_factor(&["backlog", "add"]), 1);
    // And the supervisor waits that long for it: a host slower than one timeout still answers.
    let slow = serve_config(
        "slow-propose",
        "sleep 1; echo '{\"data\":{}}'",
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_millis(600),
        |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg
        },
    );
    let reply = ask_argv(&slow.socket, &["workflow", "propose"]);
    assert_eq!(reply["result"], "done", "{reply}");
}

#[test]
fn a_failing_route_child_is_verb_failed_with_its_own_code_in_the_detail() {
    let served = granted(
        "failed",
        r#"cat > /dev/null; echo '{"v":1,"protocol":1,"result":"error","code":"head-key-used","message":"x"}'; exit 70"#,
    );
    let reply = ask(&served.socket, "session start");
    assert_eq!(reply["result"], "refused");
    assert_eq!(reply["code"], "verb-failed");
    assert_eq!(reply["detail"], "head-key-used");
    // The route's own text reaches the client, on one line and bounded.
    assert_eq!(reply["message"], "x");

    let silent = granted("silent", "cat > /dev/null; exit 3");
    let reply = ask(&silent.socket, "session start");
    assert_eq!(reply["code"], "verb-failed");
    assert_eq!(reply["detail"], "the route ended with exit 3");
}

#[test]
fn a_refused_request_logs_its_detail_and_the_routes_message_on_one_line() {
    let served = granted(
        "detail-log",
        r#"cat > /dev/null; echo '{"v":1,"protocol":1,"result":"error","code":"worktree-admin-name-in-use","message":"the git admin name wt is taken\u000aby another worktree"}'; exit 70"#,
    );
    let reply = ask(&served.socket, "session start");
    assert_eq!(reply["detail"], "worktree-admin-name-in-use");
    let lines = wait_for_log(&served, "refused verb-failed");
    assert!(
        lines.contains(&"head-request r1 route worktree-admin-name-in-use: the git admin name wt is taken by another worktree".to_string()),
        "{lines:?}"
    );
    assert!(
        lines.contains(
            &"head-request r1 session start refused verb-failed: worktree-admin-name-in-use"
                .to_string()
        ),
        "{lines:?}"
    );
}

/// One host answer as the real host prints it: the pretty multi-line `{contract, generated_at, data_hash, data}`
/// envelope of `--json`, which a parser that reads only a last line cannot take.
fn envelope(data: &Value) -> String {
    serde_json::to_string_pretty(&json!({
        "contract": "fgos.v1",
        "generated_at": "2026-11-25T00:00:00Z",
        "data_hash": "sha256:0",
        "data": data,
    }))
    .unwrap()
}

/// The real `data` of `fgos config show --path release --json`: `{path, present, value, provenance, ...}`.
fn config_data(recipe: &Value) -> Value {
    if recipe.is_null() {
        json!({"path": "release", "present": false, "value": null, "provenance": null})
    } else {
        json!({"path": "release", "present": true, "value": recipe, "provenance": {"layer": "project"}})
    }
}

/// The real `data` of `fgos lock-status --json`: rows `{name, status, instances: [{status}]}`.
fn lock_data(merge_slot: &str) -> Value {
    json!({"locks": [
        {"name": "merge-slot", "status": merge_slot, "instances": [{"status": merge_slot}]},
        {"name": "main-checkout", "status": "free", "instances": []}
    ]})
}

/// A host script standing in for `config show --path release`, `lock-status` and the question route
/// (which keeps each question body in `$OUT/questions`).
fn release_host(recipe: &Value, merge_slot: &str) -> String {
    let config = envelope(&config_data(recipe));
    let locks = envelope(&lock_data(merge_slot));
    format!(
        "cat >> \"$OUT/questions\"; case \"$1\" in\nworktree) case \"$2\" in\ncreate) git -C \"$OUT\" worktree add -q --detach \"$3\" \"$6\" >&2 && git -C \"$3\" ls-files -z -- .fgos | git -C \"$3\" update-index --skip-worktree -z --stdin >&2 && rm -rf \"$3/.fgos\" || exit 1;;\nremove) git -C \"$OUT\" worktree remove --force \"$3\" >&2 || exit 1;;\nesac; echo '{{\"data\":{{\"done\":true}}}}';;\nconfig) cat <<'EOF'\n{config}\nEOF\n;;\nlock-status) cat <<'EOF'\n{locks}\nEOF\n;;\ninternal) echo '{{\"v\":1,\"protocol\":1,\"result\":\"done\",\"data\":{{\"id\":\"q-report\"}}}}';;\nesac"
    )
}

/// The release record the rule keeps under the project root.
fn write_release_state(dir: &Path, state: &Value) {
    let file = dir.join(".fgos/runtime/release/state.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, state.to_string()).unwrap();
}

fn read_release_state(dir: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(dir.join(".fgos/runtime/release/state.json")).unwrap())
        .unwrap()
}

/// Holds the release flock the way a live run does; the lock frees when the returned file drops.
fn hold_release_flock(dir: &Path) -> fs::File {
    use std::os::fd::AsRawFd;
    let file = dir.join(".fgos/runtime/release/lock");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let held = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(file)
        .unwrap();
    assert_eq!(
        unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0
    );
    held
}

/// The project root becomes a git repository with one commit, the trunk tip the release run compares.
fn commit_in(dir: &Path) -> String {
    for args in [
        &["init", "-q"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "x",
        ][..],
    ] {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap();
        assert!(status.success());
    }
    let out = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn settled_ticket(ticket: &Path) -> Value {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        let read: Option<Value> = fs::read_to_string(ticket)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok());
        match read {
            Some(t) if t["state"] != "running" => return t,
            _ if Instant::now() > until => panic!("the release run did not settle"),
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

#[test]
fn release_run_reads_the_merge_slot_out_of_the_hosts_pretty_envelopes_and_the_released_commit_out_of_its_own_record(
) {
    // The trunk tip is the commit the last release recorded: nothing new, whatever any host version says.
    let recipe = json!({"reversible": false, "apply": ["touch", "applied"]});
    let body = release_host(&recipe, "free");
    let served = serve("release-same", &body, Ok(true), &[], Duration::from_secs(5));
    let tip = commit_in(&served.dir);
    write_release_state(&served.dir, &json!({"released": tip}));
    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "same1", "verb": "release run", "args": {}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/same1.json"),
    );
    assert_eq!(settled["result"]["outcome"], "nothing-new", "{settled}");

    // A held merge slot, and one whose status is unknown, both refuse the release (a trunk with no record is new).
    write_release_state(&served.dir, &json!({}));
    for (id, status) in [("held1", "held"), ("unk1", "unknown")] {
        let body = release_host(&recipe, status);
        fs::write(served.dir.join("host.sh"), format!("#!/bin/sh\n{body}\n")).unwrap();
        request(
            &served.socket,
            &json!({"type": "REQUEST", "id": id, "verb": "release run", "args": {}}),
        );
        let settled = settled_ticket(&served.dir.join(format!(
            ".fgos/runtime/head-tickets/secretary-miu/{id}.json"
        )));
        assert_eq!(settled["code"], "land-in-progress", "{settled}");
    }
    assert!(!served.dir.join("applied").exists());
}

#[test]
fn an_irreversible_recipe_asks_apply_or_not_and_applies_nothing() {
    let recipe = json!({"reversible": false, "apply": ["touch", "applied"]});
    let body = release_host(&recipe, "free");
    let served = serve("release-ask", &body, Ok(true), &[], Duration::from_secs(5));
    commit_in(&served.dir);
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "ask1", "verb": "release run", "args": {}}),
    );
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/ask1.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");
    assert_eq!(settled["result"]["outcome"], "asked", "{settled}");
    let questions = fs::read_to_string(served.dir.join("questions")).unwrap();
    assert!(questions.contains("\"label\":\"Apply\""), "{questions}");
    assert!(
        questions.contains("The owner has `touch applied` run on fg-server2;"),
        "{questions}"
    );
    assert!(
        questions.contains("\"label\":\"Do not apply\""),
        "{questions}"
    );
    assert!(!served.dir.join("applied").exists());
}

#[test]
fn an_unset_recipe_ends_no_recipe() {
    let body = release_host(&Value::Null, "free");
    let served = serve(
        "release-unset",
        &body,
        Ok(true),
        &[],
        Duration::from_secs(5),
    );
    commit_in(&served.dir);
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "unset1", "verb": "release run", "args": {}}),
    );
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/unset1.json"),
    );
    assert_eq!(settled["code"], "no-recipe", "{settled}");
}

#[test]
fn the_rollback_refuses_without_a_step_in_flight_and_runs_when_a_dead_run_left_one() {
    let recipe = json!({"reversible": true, "apply": ["touch", "applied"], "rollback": ["touch", "rolled-back"]});
    let body = release_host(&recipe, "free");
    let served = serve(
        "release-rollback",
        &body,
        Ok(true),
        &[],
        Duration::from_secs(5),
    );
    commit_in(&served.dir);
    let tickets = served.dir.join(".fgos/runtime/head-tickets/secretary-miu");
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "rb1", "verb": "release run", "args": {"rollback": true}}),
    );
    let settled = settled_ticket(&tickets.join("rb1.json"));
    assert_eq!(settled["code"], "no-release-in-flight", "{settled}");
    assert!(!served.dir.join("rolled-back").exists());

    // The run that wrote the step is dead (the flock is free): the rollback runs and retires the step.
    write_release_state(&served.dir, &json!({"step": "probing", "released": "abc"}));
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "rb2", "verb": "release run", "args": {"rollback": true}}),
    );
    let settled = settled_ticket(&tickets.join("rb2.json"));
    assert_eq!(settled["code"], "rolled-back", "{settled}");
    assert!(served.dir.join("rolled-back").exists());
    assert_eq!(read_release_state(&served.dir), json!({"released": "abc"}));

    // A live run holds the flock: the rollback is refused, whatever the record says.
    write_release_state(&served.dir, &json!({"step": "applying"}));
    let held = hold_release_flock(&served.dir);
    let busy = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "rb3", "verb": "release run", "args": {"rollback": true}}),
    );
    assert_eq!(busy["code"], "release-in-progress", "{busy}");
    drop(held);
}

#[test]
fn one_release_runs_at_a_time_through_a_kernel_lock_the_death_of_its_holder_frees() {
    let recipe = json!({"reversible": false, "apply": ["touch", "applied"]});
    let body = release_host(&recipe, "free");
    let served = serve("release-lock", &body, Ok(true), &[], Duration::from_secs(5));
    commit_in(&served.dir);
    // An empty lock file nobody holds wedges nothing.
    let held = hold_release_flock(&served.dir);
    let busy = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "busy1", "verb": "release run", "args": {}}),
    );
    assert_eq!(busy["code"], "release-in-progress", "{busy}");
    let rollback = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "busy2", "verb": "release run", "args": {"rollback": true}}),
    );
    assert_eq!(rollback["code"], "release-in-progress", "{rollback}");
    // The holder lets go (or dies): the next request takes the lock.
    drop(held);
    let free = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "free1", "verb": "release run", "args": {}}),
    );
    assert_eq!(free["result"], "done", "{free}");
}

#[test]
fn release_run_answers_with_a_ticket_and_the_detached_run_rolls_back_on_a_failed_probe() {
    // The check records, outside its checkout, where it ran and what it inherited.
    let check = r#"pwd -P > "$OUT/check-cwd"; printf '%s' "$TMPDIR" > "$OUT/check-tmpdir"; printf '%s' "${FGOS_STATE_ROOT-absent}" > "$OUT/check-state-root"; cat .fgos/release-check-sentinel > "$OUT/check-sentinel"; cg=$(sed -n 's/^0:://p' /proc/self/cgroup); printf '%s' "$cg" > "$OUT/check-cgroup"; cat "/sys/fs/cgroup$cg/memory.max" > "$OUT/check-memory-max" 2>/dev/null; true"#;
    let recipe = json!({"reversible": true, "gate": {"memoryPercent": 60}, "checks": [["sh", "-c", check]], "apply": ["touch", "applied"], "probe": ["false"], "rollback": ["touch", "rolled-back"]});
    let body = release_host(&recipe, "free");
    let served = serve_config(
        "release",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            // A live state root the supervisor's step environment carries; the checks must still not inherit it.
            let live = cfg
                .run_dir
                .join("live-state")
                .to_string_lossy()
                .into_owned();
            cfg.env.insert("FGOS_STATE_ROOT".to_string(), live);
            cfg
        },
    );
    commit_in(&served.dir);
    // One committed file under .fgos: the fake door strips it from the checkout, so only the adapter can bring it back.
    fs::create_dir_all(served.dir.join(".fgos")).unwrap();
    fs::write(
        served.dir.join(".fgos/release-check-sentinel"),
        "committed-bytes",
    )
    .unwrap();
    for args in [
        &["add", "-f", ".fgos/release-check-sentinel"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "state",
        ][..],
    ] {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(&served.dir)
            .status()
            .unwrap();
        assert!(status.success());
    }
    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "rel1", "verb": "release run", "args": {}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"], json!({"ticket": "rel1", "state": "running"}));
    let ticket = served
        .dir
        .join(".fgos/runtime/head-tickets/secretary-miu/rel1.json");
    // The ticket carries the supervisor's own process identity before the reply, so a dead runner can be judged.
    let first: Value = serde_json::from_str(&fs::read_to_string(&ticket).unwrap()).unwrap();
    assert_eq!(first["runner"]["pid"], std::process::id(), "{first}");
    let settled = settled_ticket(&ticket);
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "rolled-back", "{settled}");
    assert!(served.dir.join("applied").exists());
    assert!(served.dir.join("rolled-back").exists());
    // The check ran in a checkout beside the project, with its own disk temp directory and without the live state
    // root the run was started with; the checkout is gone once the checks ended.
    let name = served
        .dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let worktrees = served
        .dir
        .parent()
        .unwrap()
        .join(format!("{name}-worktrees"));
    let checkout = worktrees.join("release-check-rel1");
    let ran_in = fs::read_to_string(served.dir.join("check-cwd")).unwrap();
    assert_eq!(
        Path::new(ran_in.trim()),
        fs::canonicalize(served.dir.parent().unwrap())
            .unwrap()
            .join(format!("{name}-worktrees"))
            .join("release-check-rel1")
    );
    assert_ne!(Path::new(ran_in.trim()), served.dir);
    assert_eq!(
        fs::read_to_string(served.dir.join("check-tmpdir")).unwrap(),
        checkout.join(".fgos/runtime/tmp").to_string_lossy()
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("check-state-root")).unwrap(),
        "absent"
    );
    // Where a user systemd manager made the step a scope of its own, that scope holds at most 60% of the machine's
    // RAM. A step only keeps a scope it inherited when the step could not make one: this test process already runs
    // inside an outer `fgos-gate-` scope, so the check's cgroup carries that name while its memory.max is whatever
    // the scope's maker set (usually `max`). The cap is therefore required only where the step's cgroup differs from
    // this process's own — the same field `check-cgroup` holds, the `0::` path of `/proc/self/cgroup`.
    let cgroup = fs::read_to_string(served.dir.join("check-cgroup")).unwrap();
    let own_cgroup = fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let own_cgroup = own_cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .unwrap_or_default()
        .trim();
    if cgroup.contains("fgos-gate-") && cgroup.trim() != own_cgroup {
        let cap: u64 = fs::read_to_string(served.dir.join("check-memory-max"))
            .unwrap()
            .trim()
            .parse()
            .expect("the gate step's scope has a numeric memory.max");
        let total_kib: u64 = fs::read_to_string("/proc/meminfo")
            .unwrap()
            .lines()
            .find_map(|line| line.strip_prefix("MemTotal:"))
            .and_then(|rest| rest.split_whitespace().next()?.parse().ok())
            .unwrap();
        let expected = total_kib * 1024 * 60 / 100;
        assert!(
            cap.abs_diff(expected) <= expected / 50,
            "memory.max {cap} is not 60% of RAM ({expected})"
        );
    }
    assert_eq!(
        fs::read_to_string(served.dir.join("check-sentinel")).unwrap(),
        "committed-bytes"
    );
    assert!(!checkout.exists(), "the check checkout was not removed");
    // The in-flight step is cleared, nothing was recorded as released, the flock is free again, and the run's
    // report was filed (the route answered each question).
    assert_eq!(read_release_state(&served.dir), json!({}));
    drop(hold_release_flock(&served.dir));
    assert!(fs::read_to_string(served.dir.join("questions"))
        .unwrap()
        .contains("release rolled back"),);
    // The same id is a used ticket, and an arg outside the verb's two is refused.
    let again = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "rel1", "verb": "release run", "args": {}}),
    );
    assert_eq!(again["code"], "ticket-used", "{again}");
    let bad = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "rel2", "verb": "release run", "args": {"apply": ["x"]}}),
    );
    assert_eq!(bad["code"], "bad-args", "{bad}");
}

/// A lead's request socket over a project that is a git repository with one linked worktree beside it.
fn serve_lead(name: &str, recipe: &Value) -> (Served, PathBuf) {
    serve_lead_hosting(name, &release_host(recipe, "free"))
}

fn serve_lead_hosting(name: &str, body: &str) -> (Served, PathBuf) {
    let served = serve_config(
        name,
        body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg.role = "head:lead-x".to_string();
            cfg
        },
    );
    commit_in(&served.dir);
    let worktree = PathBuf::from(format!("{}-wt", served.dir.display()));
    let _ = fs::remove_dir_all(&worktree);
    let status = std::process::Command::new("git")
        .args(["worktree", "add", "-q", "--detach"])
        .arg(&worktree)
        .current_dir(&served.dir)
        .status()
        .unwrap();
    assert!(status.success());
    let worktree = fs::canonicalize(worktree).unwrap();
    // One commit of its own, so the worktree's tip differs from the main checkout's.
    let status = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "worktree",
        ])
        .current_dir(&worktree)
        .status()
        .unwrap();
    assert!(status.success());
    (served, worktree)
}

fn check_request(socket: &Path, id: &str, args: &Value) -> Value {
    request(
        socket,
        &json!({"type": "REQUEST", "id": id, "verb": "release check", "args": args}),
    )
}

#[test]
fn release_check_runs_only_the_checks_in_the_named_worktree_and_a_red_check_is_an_answer() {
    let recipe = json!({
        "reversible": false,
        "checks": [["sh", "-c", "pwd > \"$OUT/check-cwd\""], ["false"]],
        "apply": ["touch", "applied"]
    });
    let (served, worktree) = serve_lead("release-check-run", &recipe);
    let reply = check_request(
        &served.socket,
        "chk1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(reply["data"], json!({"ticket": "chk1", "state": "running"}));
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/chk1.json"),
    );
    // A red check does not fail the ticket: it is the answer, and every check still ran.
    assert_eq!(settled["state"], "done", "{settled}");
    assert_eq!(settled["result"]["green"], false, "{settled}");
    assert_eq!(settled["exit"], 1, "red carries a non-zero exit: {settled}");
    let log = served
        .dir
        .join(".fgos/runtime/head-tickets/lead-x/chk1.log");
    assert_eq!(
        settled["result"]["checks"],
        json!([{"argv": ["sh", "-c", "pwd > \"$OUT/check-cwd\""], "exit": 0}, {"argv": ["false"], "exit": 1, "log": log, "origin": "incomplete"}])
    );
    // `false` names no failing test, so its red at the branch point is not comparable and is never "no new red".
    assert_eq!(settled["result"]["noNewRed"], false, "{settled}");
    // The checks ran in the check checkout of the worktree's committed tip, not in the worktree, and the checkout
    // is gone afterwards; the ticket names the tip it checked.
    let name = served.dir.file_name().unwrap().to_string_lossy();
    let checkout = fs::canonicalize(served.dir.parent().unwrap())
        .unwrap()
        .join(format!("{name}-worktrees"))
        .join("release-check-chk-chk1");
    let ran_in = fs::read_to_string(served.dir.join("check-cwd")).unwrap();
    assert_eq!(Path::new(ran_in.trim()), checkout);
    assert_ne!(Path::new(ran_in.trim()), worktree);
    assert!(!checkout.exists(), "the check checkout was not removed");
    let head_of = |dir: &Path| {
        let out = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(dir)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    assert_eq!(
        settled["result"]["tip"].as_str(),
        Some(head_of(&worktree).as_str()),
        "{settled}"
    );
    assert_ne!(
        head_of(&worktree),
        head_of(&served.dir),
        "the worktree tip must differ from main's"
    );
    // Nothing of the release itself was reached: no apply, no release record, no lock file, no question.
    assert!(!served.dir.join("applied").exists());
    // (The check's own build target directory is the one thing the release directory may hold.)
    let release_dir = served.dir.join(".fgos/runtime/release");
    let kept: Vec<_> = fs::read_dir(&release_dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| name != "cargo-target")
                .collect()
        })
        .unwrap_or_default();
    assert!(kept.is_empty(), "release records exist: {kept:?}");
    // The same id is a used ticket.
    let again = check_request(
        &served.socket,
        "chk1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(again["code"], "ticket-used", "{again}");
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_slow_check_checkout_creation_still_reaches_the_checks_while_other_host_calls_keep_the_verb_timeout(
) {
    let recipe = json!({"reversible": false, "checks": [["true"]], "apply": ["true"]});
    // The fixture's verb timeout is 5 s: the creation outlasts it, the removal never answers.
    let body = format!(
        "case \"$*\" in \"worktree create\"*) sleep 7;; \"worktree remove\"*) exec sleep 60;; esac\n{}",
        release_host(&recipe, "free")
    );
    let (served, worktree) = serve_lead_hosting("release-check-slow-checkout", &body);
    check_request(
        &served.socket,
        "slow1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/slow1.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");
    assert_eq!(settled["result"]["green"], true, "{settled}");
    let note = settled["result"]["note"].as_str().unwrap_or_default();
    assert!(
        note.contains("fgos worktree remove: the host gave no answer within 5 s"),
        "{settled}"
    );
    assert!(note.contains("run the request again"), "{settled}");
    let _ = fs::remove_dir_all(&worktree);
}

/// A shell command that writes the check's report, naming `failing` as the whole of its red.
fn report_of(failing: &[&str]) -> String {
    let failing: Vec<Value> = failing
        .iter()
        .map(|name| json!({"adapter": "x", "suite": "s", "classname": "", "name": name}))
        .collect();
    let line = json!({"testsRun": 1, "failing": failing, "namesAreWholeFailure": true});
    format!("printf '%s\\n' '{line}' >> \"$FGOS_VERIFY_REPORT\"")
}

#[test]
fn a_red_check_names_its_log_its_own_failing_tests_and_its_origin_at_the_branch_point_in_the_ticket(
) {
    let recipe = json!({
        "reversible": false,
        "checks": [
            ["sh", "-c", report_of(&["from a green check"])],
            ["sh", "-c", format!("echo \"only=$FGOS_TEST_ONLY_NAMES\"; {}; exit 1", report_of(&["breaks the frame", "m::t"]))]
        ],
        "apply": ["touch", "applied"]
    });
    let (served, worktree) = serve_lead("release-check-names", &recipe);
    let reply = check_request(
        &served.socket,
        "named",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/named.json"),
    );
    let checks = &settled["result"]["checks"];
    assert!(checks[0].get("log").is_none() && checks[0].get("failing").is_none());
    assert_eq!(
        checks[1]["failing"],
        json!(["breaks the frame", "m::t"]),
        "{settled}"
    );
    let log = PathBuf::from(
        checks[1]["log"]
            .as_str()
            .expect("a red check names its log"),
    );
    let logged = fs::read_to_string(log).unwrap();
    // The tip ran unnarrowed; the branch point got the tip's failing names.
    assert!(logged.contains("only=\n"), "{logged}");
    assert!(
        logged.contains(r#"only=["breaks the frame","m::t"]"#),
        "{logged}"
    );
    // The red check reran once at the branch point (main's HEAD), red there with the same names: inherited.
    assert!(checks[0].get("origin").is_none(), "{settled}");
    assert_eq!(checks[1]["origin"], "inherited", "{settled}");
    assert_eq!(settled["result"]["noNewRed"], true, "{settled}");
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_red_check_inside_release_run_names_its_log_and_failing_tests_in_the_ticket() {
    let recipe = json!({
        "reversible": false,
        "checks": [["sh", "-c", format!("{}; exit 1", report_of(&["breaks the frame"]))]],
        "apply": ["touch", "applied"]
    });
    let served = serve_config(
        "release-run-red",
        &release_host(&recipe, "free"),
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |cfg| cfg,
    );
    commit_in(&served.dir);
    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "run-red", "verb": "release run", "args": {}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/run-red.json"),
    );
    assert_eq!(settled["code"], "checks-failed", "{settled}");
    assert_eq!(
        settled["result"]["failing"],
        json!(["breaks the frame"]),
        "{settled}"
    );
    assert!(
        settled["result"]["log"].as_str().is_some(),
        "a red check names its log: {settled}"
    );
}

#[test]
fn the_files_verify_regenerate_declares_are_restored_before_a_check_checkout_is_removed_and_one_dirty_elsewhere_is_kept(
) {
    let recipe = json!({
        "reversible": false,
        "checks": [["sh", "-c", "for f in $(cat \"$OUT/target\"); do echo changed >> \"$f\"; done; chmod -x dir/a/run.sh 2>/dev/null || true"]],
        "apply": ["touch", "applied"]
    });
    let regen = envelope(
        &json!({"path": "verify.regenerate.files", "present": true, "value": [{"value": "./gen.json"}, {"value": "dir/**"}]}),
    );
    // The stand-in door refuses a checkout whose tracked files differ, like the real one, and records what it saw.
    let body = release_host(&recipe, "free")
        .replace(
            "remove) ",
            "remove) if [ -n \"$(git -C \"$3\" status --porcelain --untracked-files=no)\" ]; then echo worktree-dirty-preserved >&2; exit 1; fi; ",
        )
        .replace(
            "config) cat <<'EOF'\n",
            &format!("config) if [ \"$4\" = verify.regenerate.files ]; then cat <<'EOF'\n{regen}\nEOF\nexit 0; fi; cat <<'EOF'\n"),
        );
    let served = serve_config(
        "release-check-restore",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg.role = "head:lead-x".to_string();
            cfg
        },
    );
    let git = |dir: &Path, args: &[&str]| {
        let status = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    };
    commit_in(&served.dir);
    fs::write(served.dir.join("gen.json"), "{}\n").unwrap();
    fs::write(served.dir.join("other.txt"), "x\n").unwrap();
    fs::create_dir_all(served.dir.join("dir/a")).unwrap();
    fs::create_dir_all(served.dir.join("dir/b/c")).unwrap();
    fs::write(served.dir.join("dir/a/run.sh"), "#!/bin/sh\n").unwrap();
    fs::set_permissions(
        served.dir.join("dir/a/run.sh"),
        fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    fs::write(served.dir.join("dir/b/c/data.txt"), "data\n").unwrap();
    git(
        &served.dir,
        &[
            "add",
            "gen.json",
            "other.txt",
            "dir/a/run.sh",
            "dir/b/c/data.txt",
        ],
    );
    git(&served.dir, &["commit", "-q", "-m", "tracked"]);
    let worktree = PathBuf::from(format!("{}-wt", served.dir.display()));
    let _ = fs::remove_dir_all(&worktree);
    git(
        &served.dir,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            worktree.to_str().unwrap(),
        ],
    );
    let worktree = fs::canonicalize(worktree).unwrap();
    let name = served
        .dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let checkout_of = |id: &str| {
        fs::canonicalize(served.dir.parent().unwrap())
            .unwrap()
            .join(format!("{name}-worktrees"))
            .join(format!("release-check-chk-{id}"))
    };
    let ask = |id: &str, target: &str| {
        fs::write(served.dir.join("target"), target).unwrap();
        let reply = check_request(
            &served.socket,
            id,
            &json!({"worktree": worktree.to_string_lossy()}),
        );
        assert_eq!(reply["result"], "done", "{reply}");
        settled_ticket(
            &served
                .dir
                .join(format!(".fgos/runtime/head-tickets/lead-x/{id}.json")),
        )
    };

    // A check that rewrites the declared file leaves nothing dirty: the checkout is removed.
    let settled = ask("regen", "gen.json");
    assert_eq!(settled["state"], "done", "{settled}");
    assert!(settled["result"].get("note").is_none(), "{settled}");
    assert!(
        !checkout_of("regen").exists(),
        "the checkout was not removed"
    );

    // A directory entry restores every file under it, nested ones too, with the executable bit; a changed file
    // outside the declared set stays changed, so the checkout is kept.
    let settled = ask("tree", "dir/a/run.sh dir/b/c/data.txt other.txt");
    let note = settled["result"]["note"]
        .as_str()
        .expect("the kept checkout is named");
    assert!(
        note.contains(checkout_of("tree").to_str().unwrap()),
        "{note}"
    );
    let kept = checkout_of("tree");
    assert_eq!(
        fs::read_to_string(kept.join("dir/b/c/data.txt")).unwrap(),
        "data\n"
    );
    assert_eq!(
        fs::read_to_string(kept.join("dir/a/run.sh")).unwrap(),
        "#!/bin/sh\n"
    );
    assert_eq!(
        fs::metadata(kept.join("dir/a/run.sh"))
            .unwrap()
            .permissions()
            .mode()
            & 0o111,
        0o111,
        "the executable bit is restored"
    );
    assert_eq!(
        fs::read_to_string(kept.join("other.txt")).unwrap(),
        "x\nchanged\n"
    );

    // A check that rewrites any other tracked file leaves the checkout dirty: kept, and named.
    let settled = ask("other", "other.txt");
    let note = settled["result"]["note"]
        .as_str()
        .expect("the kept checkout is named");
    assert!(note.contains("was not removed"), "{note}");
    assert!(
        note.contains(checkout_of("other").to_str().unwrap()),
        "{note}"
    );
    assert!(checkout_of("other").exists());
    let _ = fs::remove_dir_all(&worktree);
    let log_lines = served.log.lock().unwrap().join("\n");
    assert!(
        !log_lines.contains("not a regular file"),
        "a directory entry is not reported as left: {log_lines}"
    );
}

/// Takes `flock` on the file named by `$1` and then becomes `sleep`, so one process holds it. `perl` stands in for the
/// `flock` command, which macOS does not ship; its `flock` is the same `flock(2)` call the code under test takes.
const SEAT_HOLDER_SCRIPT: &str = r#"exec perl -e 'use Fcntl ":flock"; $^F = 255; open(my $f, ">>", $ARGV[0]) or die; flock($f, LOCK_EX) or die; exec "sleep", "300"' "$1""#;

/// As `SEAT_HOLDER_SCRIPT` for the file named by `$0`, with the lock held by a background child that outlives the shell.
const QUEUE_HOLDER_SCRIPT: &str = r#"perl -e 'use Fcntl ":flock"; $^F = 255; open(my $f, ">>", $ARGV[0]) or die; flock($f, LOCK_EX) or die; exec "sleep", "300"' "$0" & exec sleep 300"#;

/// Hold seat `k` of the gate pool under `root` from a child process (`flock` on the seat file), so killing the
/// child is how its holder dies.
fn hold_gate_seat(root: &Path, k: u64) -> std::process::Child {
    let dir = root.join("locks/gate");
    fs::create_dir_all(&dir).unwrap();
    let seat = dir.join(format!("{k}.lock"));
    // The shell takes the lock on its own descriptor and becomes `sleep`, so one process holds the seat.
    let mut child = std::process::Command::new("sh")
        .arg("-c")
        .arg(SEAT_HOLDER_SCRIPT)
        .arg("sh")
        .arg(&seat)
        .spawn()
        .unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let probe = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&seat)
            .unwrap();
        use std::os::fd::AsRawFd;
        let free = unsafe { libc::flock(probe.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0;
        if !free {
            return child;
        }
        assert!(Instant::now() < until, "the holder never took the seat");
        drop(probe);
        let _ = child.try_wait();
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn gate_recipe(ceiling: u64, marker: &str) -> Value {
    json!({
        "reversible": false,
        "gate": {"ceiling": ceiling, "waitSec": 1},
        "checks": [["sh", "-c", format!("touch \"$OUT/{marker}\"")]],
        "apply": ["touch", "applied"]
    })
}

#[test]
fn a_second_gate_at_ceiling_one_is_refused_gate_lane_busy_after_the_wait_and_makes_no_checkout() {
    let (served, worktree) = serve_lead("gate-busy", &gate_recipe(1, "ran"));
    let root = served.dir.join("gate-state");
    let mut holder = hold_gate_seat(&root, 0);
    let started = Instant::now();
    check_request(
        &served.socket,
        "gb1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/gb1.json"),
    );
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "gate-lane-busy", "{settled}");
    assert!(
        started.elapsed() >= Duration::from_millis(900),
        "it waited its configured second"
    );
    let name = served.dir.file_name().unwrap().to_string_lossy();
    let checkouts = served
        .dir
        .parent()
        .unwrap()
        .join(format!("{name}-worktrees"));
    assert!(
        !checkouts.join("release-check-chk-gb1").exists(),
        "a refused gate makes no checkout"
    );
    assert!(
        !served.dir.join("ran").exists(),
        "a refused gate runs no check"
    );
    // The killed holder's seat is free again: the kernel freed it with the process.
    let _ = holder.kill();
    let _ = holder.wait();
    check_request(
        &served.socket,
        "gb2",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/gb2.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");
    assert!(served.dir.join("ran").exists());
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_free_gate_seat_goes_to_the_longest_waiting_live_check() {
    let (served, worktree) = serve_lead("gate-order", &gate_recipe(1, "ran"));
    let dir = served.dir.join("gate-state/locks/gate");
    fs::create_dir_all(&dir).unwrap();
    let mut waiter = std::process::Command::new("sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let runner = fgos_process::facts::identity_of(fgos_process::ProcId(waiter.id()))
        .unwrap()
        .to_record()
        .to_json();
    let now = fgos_host_runtime::civil_time::format_system_time_utc(std::time::SystemTime::now());
    fs::write(
        dir.join("earlier.waiting.json"),
        json!({"role": "head:lead-y", "ticket": "earlier", "since": now,
            "arrived": "2020-01-01T00:00:00.000Z", "runner": runner})
        .to_string(),
    )
    .unwrap();
    let ask = |id: &str| {
        check_request(
            &served.socket,
            id,
            &json!({"worktree": worktree.to_string_lossy()}),
        );
        settled_ticket(
            &served
                .dir
                .join(format!(".fgos/runtime/head-tickets/lead-x/{id}.json")),
        )
    };
    // The seat is free, but an earlier check is in line for it.
    let settled = ask("go1");
    assert_eq!(settled["code"], "gate-lane-busy", "{settled}");
    assert!(!served.dir.join("ran").exists());
    // Its process dies: the marker it left holds nothing, though it is still fresh.
    let _ = waiter.kill();
    let _ = waiter.wait();
    let settled = ask("go2");
    assert_eq!(settled["state"], "done", "{settled}");
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_release_run_at_ceiling_one_with_the_seat_held_is_refused_gate_lane_busy_and_makes_no_checkout()
{
    let body = release_host(&gate_recipe(1, "ran"), "free");
    let served = serve("gate-run", &body, Ok(true), &[], Duration::from_secs(5));
    commit_in(&served.dir);
    let root = served.dir.join("gate-state");
    let mut holder = hold_gate_seat(&root, 0);
    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "gr1", "verb": "release run", "args": {}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/gr1.json"),
    );
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "gate-lane-busy", "{settled}");
    let name = served.dir.file_name().unwrap().to_string_lossy();
    let checkouts = served
        .dir
        .parent()
        .unwrap()
        .join(format!("{name}-worktrees"));
    assert!(
        !checkouts.join("release-check-gr1").exists(),
        "a refused gate makes no checkout"
    );
    assert!(
        !served.dir.join("ran").exists(),
        "a refused gate runs no check"
    );
    assert!(
        !served.dir.join("applied").exists(),
        "a refused gate applies nothing"
    );
    let _ = holder.kill();
    let _ = holder.wait();
}

/// A floor no real disk meets, written into the served project's own config.
fn set_impossible_disk_floor(dir: &Path) {
    fs::create_dir_all(dir.join(".fgos")).unwrap();
    fs::write(
        dir.join(".fgos/config.yaml"),
        "supervisor:\n  diskFreeFloorGb: 100000000\n",
    )
    .unwrap();
}

#[test]
fn a_release_check_below_the_disk_floor_is_refused_capacity_held_and_makes_no_checkout() {
    let (served, worktree) = serve_lead("gate-floor", &gate_recipe(1, "ran"));
    set_impossible_disk_floor(&served.dir);
    check_request(
        &served.socket,
        "gf1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/gf1.json"),
    );
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "capacity-held", "{settled}");
    let message = settled["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("GiB free") && message.contains("floor 100000000 GiB"),
        "names the measured value and the floor: {settled}"
    );
    assert!(
        !served.dir.join("ran").exists(),
        "a held gate runs no check"
    );
    let name = served.dir.file_name().unwrap().to_string_lossy();
    let checkouts = served
        .dir
        .parent()
        .unwrap()
        .join(format!("{name}-worktrees"));
    assert!(
        !checkouts.join("release-check-chk-gf1").exists(),
        "a held gate makes no checkout"
    );
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn two_gates_at_ceiling_two_both_run_each_in_its_seats_own_build_directories() {
    let recipe = json!({
        "reversible": false,
        "gate": {"ceiling": 2, "waitSec": 1},
        "buildDirEnv": ["CARGO_TARGET_DIR", "TOOL_CACHE"],
        "checks": [["sh", "-c", "printf '%s\\n%s' \"$CARGO_TARGET_DIR\" \"$TOOL_CACHE\" > \"$OUT/dirs\""]],
        "apply": ["touch", "applied"]
    });
    let (served, worktree) = serve_lead("gate-two", &recipe);
    let root = fs::canonicalize(&served.dir).unwrap();
    let built = |id: &str| {
        check_request(
            &served.socket,
            id,
            &json!({"worktree": worktree.to_string_lossy(), "noReuse": true}),
        );
        let settled = settled_ticket(
            &served
                .dir
                .join(format!(".fgos/runtime/head-tickets/lead-x/{id}.json")),
        );
        assert_eq!(settled["state"], "done", "{settled}");
        let dirs = fs::read_to_string(served.dir.join("dirs")).unwrap();
        dirs.lines().map(PathBuf::from).collect::<Vec<_>>()
    };
    let of_seat = |seat: u64| {
        ["CARGO_TARGET_DIR", "TOOL_CACHE"]
            .map(|env| root.join(fgos_convention::gate_seat_directory(seat, env).unwrap()))
            .to_vec()
    };
    let mut holder = hold_gate_seat(&served.dir.join("gate-state"), 0);
    assert_eq!(built("gt1"), of_seat(1), "the second seat was free");
    let _ = holder.kill();
    let _ = holder.wait();
    assert_eq!(built("gt2"), of_seat(0));
    assert_eq!(
        of_seat(0)[0],
        root.join(&fgos_convention::build_directory("release").path)
    );
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_project_with_only_a_shell_names_its_own_build_directory_variable() {
    let recipe = json!({
        "reversible": false,
        "buildDirEnv": ["SHELL_CACHE"],
        "checks": [["sh", "-c", "printf '%s|%s' \"$SHELL_CACHE\" \"$CARGO_TARGET_DIR\" > \"$OUT/dirs\""]],
        "apply": ["touch", "applied"]
    });
    let (served, worktree) = serve_lead("gate-shell-only", &recipe);
    check_request(
        &served.socket,
        "sh1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/sh1.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");
    let expected = fs::canonicalize(&served.dir)
        .unwrap()
        .join(fgos_convention::gate_seat_directory(0, "SHELL_CACHE").unwrap());
    assert_eq!(
        fs::read_to_string(served.dir.join("dirs")).unwrap(),
        format!("{}|", expected.display())
    );
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_gate_child_and_head_request_host_scrub_calling_session_agent_variables() {
    // The step environment as a head's controller hands it over: the attempt's own writer id plus the calling
    // session's agent variables a gate child or host verb must not inherit.
    fn caller_env(mut cfg: Config) -> Config {
        for (k, v) in [
            ("CLAUDE_CONFIG_DIR", "/nonexistent"),
            ("CODEX_HOME", "/nonexistent-codex"),
            ("PI_CODING_AGENT_DIR", "/nonexistent-pi"),
            ("CLAUDE_PROJECT_DIR", "/caller-project"),
            ("CLAUDE_CODE_SESSION_ID", "parent-claude"),
            ("CODEX_THREAD_ID", "parent-codex"),
            ("PI_SESSION_ID", "parent-pi"),
            ("PI_SESSION_FILE", "/tmp/pi-session.jsonl"),
            ("FGOS_SESSION_ID", "parent-fgos"),
            ("FGOS_PARENT_WRITER_ID", "parent-writer"),
            ("FGOS_HEAD_REQUEST_SOCKET", "/tmp/caller-req.sock"),
            ("FGOS_CONFINED", "1"),
            ("HERDR_ENV", "1"),
            ("HERDR_SOCKET_PATH", "/tmp/caller-herdr.sock"),
            ("KEEP_ME", "ok"),
        ] {
            cfg.env.insert(k.to_string(), v.to_string());
        }
        cfg
    }
    let recipe = json!({
        "reversible": true,
        "checks": [["sh", "-c", "env > \"$OUT/gate-env.txt\""]],
        "apply": ["sh", "-c", "env > \"$OUT/apply-env.txt\""],
        "probe": ["sh", "-c", "env > \"$OUT/probe-env.txt\"; false"],
        "rollback": ["sh", "-c", "env > \"$OUT/rollback-env.txt\""]
    });
    let body = format!(
        "if [ \"$1\" = \"config\" ]; then env > \"$OUT/verb-env.txt\"; fi\n{}",
        release_host(&recipe, "free")
    );
    let served = serve_config(
        "gate-env-scrub",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg.role = "head:lead-x".to_string();
            caller_env(cfg)
        },
    );
    commit_in(&served.dir);
    let worktree = PathBuf::from(format!("{}-wt", served.dir.display()));
    let _ = fs::remove_dir_all(&worktree);
    assert!(std::process::Command::new("git")
        .args(["worktree", "add", "-q", "--detach"])
        .arg(&worktree)
        .current_dir(&served.dir)
        .status()
        .unwrap()
        .success());
    let worktree = fs::canonicalize(worktree).unwrap();

    let reply = check_request(
        &served.socket,
        "scrub-chk",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/scrub-chk.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");

    // A release run (the secretary's door, not the lead's) takes the apply, probe and rollback steps.
    let runner = serve_config(
        "gate-env-scrub-run",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        caller_env,
    );
    commit_in(&runner.dir);
    let run = request(
        &runner.socket,
        &json!({"type": "REQUEST", "id": "scrub-run", "verb": "release run", "args": {}}),
    );
    assert_eq!(run["result"], "done", "{run}");
    let ran = settled_ticket(
        &runner
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/scrub-run.json"),
    );
    assert_eq!(ran["code"], "rolled-back", "{ran}");

    let always_gone = [
        "CLAUDE_CONFIG_DIR=",
        "CODEX_HOME=",
        "PI_CODING_AGENT_DIR=",
        "CLAUDE_PROJECT_DIR=",
        "FGOS_HEAD_REQUEST_SOCKET=",
        "FGOS_CONFINED=",
    ];
    let session_ids = [
        "CLAUDE_CODE_SESSION_ID=",
        "CODEX_THREAD_ID=",
        "PI_SESSION_ID=",
        "PI_SESSION_FILE=",
        "FGOS_PARENT_WRITER_ID=",
    ];
    // The unbound verb and the apply/probe/rollback steps keep the step environment, the attempt's own writer id
    // included; the gate check loses every session id. (The verb keeps the other session ids only because this
    // test injects them into the step environment, where the launcher has already removed them in production.)
    for (dir, name, kept_id, drops_session_ids) in [
        (&served.dir, "verb-env.txt", true, false),
        (&runner.dir, "apply-env.txt", true, true),
        (&runner.dir, "probe-env.txt", true, true),
        (&runner.dir, "rollback-env.txt", true, true),
        (&served.dir, "gate-env.txt", false, true),
    ] {
        let path = dir.join(name);
        let env_text = fs::read_to_string(&path).unwrap();
        assert!(
            env_text.lines().any(|l| l == "KEEP_ME=ok"),
            "{}: {env_text}",
            path.display()
        );
        assert_eq!(
            env_text.lines().any(|l| l == "FGOS_SESSION_ID=parent-fgos"),
            kept_id,
            "{} FGOS_SESSION_ID: {env_text}",
            path.display()
        );
        let mut gone: Vec<&str> = always_gone.to_vec();
        if drops_session_ids {
            gone.extend(session_ids);
        }
        for scrubbed in gone {
            assert!(
                !env_text.lines().any(|l| l.starts_with(scrubbed)),
                "{} leaked {scrubbed}: {env_text}",
                path.display()
            );
        }
    }
    let gate_env = fs::read_to_string(served.dir.join("gate-env.txt")).unwrap();
    for herdr in ["HERDR_ENV=", "HERDR_SOCKET_PATH="] {
        assert!(
            !gate_env.lines().any(|l| l.starts_with(herdr)),
            "gate child leaked {herdr}: {gate_env}"
        );
    }
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_gate_check_sees_the_tips_committed_fgos_bytes_in_a_checkout_the_worktree_door_stripped() {
    let recipe = json!({
        "reversible": false,
        "checks": [["sh", "-c", "cat .fgos/rules.json > \"$OUT/seen-rules.txt\""]],
        "apply": ["touch", "applied"]
    });
    let served = serve_config(
        "gate-committed-fgos",
        &release_host(&recipe, "free"),
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg.role = "head:lead-x".to_string();
            cfg
        },
    );
    commit_in(&served.dir);
    fs::create_dir_all(served.dir.join(".fgos")).unwrap();
    fs::write(served.dir.join(".fgos/rules.json"), "committed-rules\n").unwrap();
    for args in [
        &["add", "-f", ".fgos/rules.json"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "tracked fgos rules",
        ][..],
    ] {
        assert!(std::process::Command::new("git")
            .args(args)
            .current_dir(&served.dir)
            .status()
            .unwrap()
            .success());
    }
    let worktree = PathBuf::from(format!("{}-wt", served.dir.display()));
    let _ = fs::remove_dir_all(&worktree);
    assert!(std::process::Command::new("git")
        .args(["worktree", "add", "-q", "--detach"])
        .arg(&worktree)
        .current_dir(&served.dir)
        .status()
        .unwrap()
        .success());
    let worktree = fs::canonicalize(worktree).unwrap();

    let reply = check_request(
        &served.socket,
        "committed-fgos-chk",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/committed-fgos-chk.json"),
    );
    let seen = fs::read_to_string(served.dir.join("seen-rules.txt"))
        .unwrap_or_else(|why| panic!("{why}: {settled}"));
    assert_eq!(seen, "committed-rules\n");
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn waiting_or_refused_gate_seat_names_the_holders_role_ticket_and_since_when() {
    let holder_recipe = json!({
        "reversible": false,
        "gate": {"ceiling": 1, "waitSec": 1},
        "checks": [[
            "sh",
            "-c",
            "touch \"$OUT/holder-entered\"; n=0; while [ ! -e \"$OUT/release-holder\" ] && [ $n -lt 200 ]; do n=$((n+1)); sleep 0.05; done"
        ]],
        "apply": ["touch", "applied"]
    });
    let (lead, worktree) = serve_lead("gate-holder-named", &holder_recipe);
    let shared_lock_root = lead.dir.join("gate-state/locks");

    // Second head (secretary) shares the machine's gate lock root and project.
    let sec_body = release_host(&gate_recipe(1, "sec-ran"), "free");
    let secretary = serve_config(
        "gate-waiter-named",
        &sec_body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.lock_root = shared_lock_root.clone();
            cfg
        },
    );
    commit_in(&secretary.dir);

    let hold_reply = check_request(
        &lead.socket,
        "hold-1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(hold_reply["result"], "done", "{hold_reply}");
    let entered = lead.dir.join("holder-entered");
    let until = Instant::now() + Duration::from_secs(10);
    while !entered.exists() {
        assert!(Instant::now() < until, "holder never entered check");
        std::thread::sleep(Duration::from_millis(20));
    }

    let holder_record_path = shared_lock_root.join("gate/0.holder.json");
    let holder_record: Value =
        serde_json::from_str(&fs::read_to_string(&holder_record_path).unwrap()).unwrap();
    assert_eq!(holder_record["role"], "head:lead-x", "{holder_record}");
    assert_eq!(holder_record["ticket"], "hold-1", "{holder_record}");
    let since = holder_record["since"]
        .as_str()
        .filter(|s| !s.is_empty())
        .expect("holder since timestamp")
        .to_string();

    let wait_reply = request(
        &secretary.socket,
        &json!({"type": "REQUEST", "id": "wait-2", "verb": "release run", "args": {}}),
    );
    assert_eq!(wait_reply["result"], "done", "{wait_reply}");

    let wait_ticket_path = secretary
        .dir
        .join(".fgos/runtime/head-tickets/secretary-miu/wait-2.json");
    let mut saw_waiting = false;
    let wait_deadline = Instant::now() + Duration::from_millis(900);
    while Instant::now() < wait_deadline {
        if let Ok(text) = fs::read_to_string(&wait_ticket_path) {
            if let Ok(t) = serde_json::from_str::<Value>(&text) {
                if t["state"] == "running" && t["code"] == "gate-lane-busy" {
                    let msg = t["message"].as_str().unwrap_or("");
                    assert!(
                        msg.contains("head:lead-x")
                            && msg.contains("hold-1")
                            && msg.contains(&since),
                        "wait ticket message must name holder role, ticket and since: {t}"
                    );
                    saw_waiting = true;
                    break;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    assert!(
        saw_waiting,
        "expected running wait ticket with holder details"
    );

    let settled_waiter = settled_ticket(&wait_ticket_path);
    assert_eq!(settled_waiter["state"], "failed", "{settled_waiter}");
    assert_eq!(settled_waiter["code"], "gate-lane-busy", "{settled_waiter}");
    let refused_msg = settled_waiter["message"].as_str().unwrap_or("");
    assert!(
        refused_msg.contains("head:lead-x")
            && refused_msg.contains("hold-1")
            && refused_msg.contains(&since),
        "refusal message must name holder role, ticket and since: {settled_waiter}"
    );

    fs::write(lead.dir.join("release-holder"), "go").unwrap();
    let settled_holder = settled_ticket(
        &lead
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/hold-1.json"),
    );
    assert_eq!(settled_holder["state"], "done", "{settled_holder}");
    assert!(
        !holder_record_path.exists(),
        "holder record must be cleared when gate seat drops"
    );

    let after_reply = request(
        &secretary.socket,
        &json!({"type": "REQUEST", "id": "after-3", "verb": "release run", "args": {}}),
    );
    assert_eq!(after_reply["result"], "done", "{after_reply}");
    let settled_after = settled_ticket(
        &secretary
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/after-3.json"),
    );
    assert_eq!(settled_after["state"], "done", "{settled_after}");
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn release_check_refuses_a_path_that_is_not_a_linked_worktree_of_the_project_and_any_other_argument(
) {
    let recipe = json!({"checks": [["true"]]});
    let (served, worktree) = serve_lead("release-check-refuse", &recipe);
    let outside = std::env::temp_dir();
    for (id, path) in [
        ("main1", served.dir.to_string_lossy().into_owned()),
        ("out1", outside.to_string_lossy().into_owned()),
        ("rel1", "relative/path".to_string()),
        ("gone1", format!("{}/missing", worktree.display())),
    ] {
        let reply = check_request(&served.socket, id, &json!({"worktree": path}));
        assert_eq!(reply["code"], "verb-failed", "{path}: {reply}");
        assert!(
            reply.to_string().contains("worktree-not-registered")
                || reply["detail"]
                    .to_string()
                    .contains("worktree-not-registered"),
            "{path}: {reply}"
        );
    }
    for (id, args) in [
        (
            "flag1",
            json!({"worktree": worktree.to_string_lossy(), "rollback": true}),
        ),
        (
            "keepbad1",
            json!({"worktree": worktree.to_string_lossy(), "keepCheckout": "yes"}),
        ),
        (
            "reusebad1",
            json!({"worktree": worktree.to_string_lossy(), "noReuse": "yes"}),
        ),
        ("none1", json!({})),
        ("num1", json!({"worktree": 3})),
    ] {
        let reply = check_request(&served.socket, id, &args);
        assert_eq!(reply["code"], "bad-args", "{reply}");
    }
    assert!(!served
        .dir
        .join(".fgos/runtime/head-tickets/lead-x/main1.json")
        .exists());
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn release_checks_carry_the_dedicated_release_cargo_target_never_the_land_target() {
    let recipe = json!({
        "reversible": false,
        "checks": [
            ["sh", "-c", "printf '%s' \"$CARGO_TARGET_DIR\" > \"$OUT/check-cargo-target\""],
            ["sh", "-c", "printf '%s' \"$CARGO_TARGET_DIR\" > \"$OUT/check-cargo-target-2\""]
        ],
        "apply": ["touch", "applied"]
    });
    let (served, worktree) = serve_lead("release-check-target", &recipe);
    let reply = check_request(
        &served.socket,
        "chk-keep",
        &json!({"worktree": worktree.to_string_lossy(), "keepCheckout": true}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/chk-keep.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");
    let expected_target = fs::canonicalize(&served.dir)
        .unwrap()
        .join(&fgos_convention::build_directory("release").path);
    let land_target = fs::canonicalize(&served.dir)
        .unwrap()
        .join(&fgos_convention::build_directory("land").path);
    assert_ne!(expected_target, land_target);
    for out in ["check-cargo-target", "check-cargo-target-2"] {
        assert_eq!(
            fs::read_to_string(served.dir.join(out)).unwrap(),
            expected_target.to_string_lossy(),
            "{out}"
        );
    }
    let name = served.dir.file_name().unwrap().to_string_lossy();
    let expected_checkout = fs::canonicalize(served.dir.parent().unwrap())
        .unwrap()
        .join(format!("{name}-worktrees"))
        .join("release-check-chk-chk-keep");
    assert!(
        expected_checkout.exists(),
        "kept check checkout must remain on disk"
    );
    assert_eq!(
        settled["result"]["checkout"].as_str(),
        Some(expected_checkout.to_string_lossy().as_ref()),
        "{settled}"
    );
    let _ = fs::remove_dir_all(&expected_checkout);
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_release_check_step_holds_the_release_build_target_open_while_it_runs_so_a_target_trim_reads_it_in_use(
) {
    use std::os::unix::fs::MetadataExt;
    let recipe = json!({
        "reversible": false,
        "checks": [["sh", "-c", "touch \"$OUT/step-started\"; n=0; while [ ! -e \"$OUT/step-release\" ] && [ $n -lt 400 ]; do n=$((n+1)); sleep 0.05; done"]],
        "apply": ["touch", "applied"]
    });
    let (served, worktree) = serve_lead("release-check-target-open", &recipe);
    let socket = served.socket.clone();
    let wt = worktree.to_string_lossy().into_owned();
    let request_thread =
        std::thread::spawn(move || check_request(&socket, "chk-open", &json!({"worktree": wt})));
    let started = served.dir.join("step-started");
    let deadline = Instant::now() + Duration::from_secs(20);
    while !started.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(started.exists(), "the check step never started");
    let target = fs::canonicalize(&served.dir)
        .unwrap()
        .join(&fgos_convention::build_directory("release").path);
    let meta =
        fs::metadata(&target).expect("the release target directory exists while the step runs");
    let users = facts::file_users(meta.dev(), meta.ino());
    fs::write(served.dir.join("step-release"), "").unwrap();
    let reply = request_thread.join().unwrap();
    assert_eq!(reply["result"], "done", "{reply}");
    assert!(
        users.is_some_and(|users| !users.is_empty()),
        "no process held the release target open while the step ran"
    );
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn release_run_checks_carry_the_dedicated_release_cargo_target_and_keep_checkout() {
    let recipe = json!({
        "reversible": false,
        "checks": [["sh", "-c", "printf '%s' \"$CARGO_TARGET_DIR\" > \"$OUT/run-cargo-target\""]],
        "apply": ["touch", "applied"]
    });
    let body = release_host(&recipe, "free");
    let served = serve_config(
        "release-run-target",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.env.insert(
                "CARGO_TARGET_DIR".to_string(),
                "/tmp/caller-target".to_string(),
            );
            cfg
        },
    );
    commit_in(&served.dir);
    let bad = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "badkeep", "verb": "release run", "args": {"keepCheckout": "yes"}}),
    );
    assert_eq!(bad["code"], "bad-args", "{bad}");

    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "run-keep", "verb": "release run", "args": {"keepCheckout": true}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/run-keep.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");
    let expected_target = fs::canonicalize(&served.dir)
        .unwrap()
        .join(&fgos_convention::build_directory("release").path);
    assert_eq!(
        fs::read_to_string(served.dir.join("run-cargo-target")).unwrap(),
        expected_target.to_string_lossy()
    );
    let name = served.dir.file_name().unwrap().to_string_lossy();
    let expected_checkout = fs::canonicalize(served.dir.parent().unwrap())
        .unwrap()
        .join(format!("{name}-worktrees"))
        .join("release-check-run-keep");
    assert!(
        expected_checkout.exists(),
        "kept release checkout must remain on disk"
    );
    assert_eq!(
        settled["result"]["checkout"].as_str(),
        Some(expected_checkout.to_string_lossy().as_ref()),
        "{settled}"
    );
    let _ = fs::remove_dir_all(&expected_checkout);
}

#[test]
fn release_run_stages_the_checked_tree_and_the_apply_takes_it_as_its_source() {
    let recipe = json!({
        "reversible": true,
        "checks": [["true"]],
        "stage": [["sh", "-c", "printf staged > \"$FGOS_RELEASE_STAGE_DIR/tree-file\"; printf '%s' \"$FGOS_RELEASE_STAGE_DIR\" > \"$OUT/stage-dir\"; pwd -P > \"$OUT/stage-cwd\""]],
        "apply": ["sh", "-c", "printf '%s' \"$FGCTL_FROM\" > \"$OUT/apply-from\"; printf '%s' \"$FGOS_RELEASE_RUN\" > \"$OUT/apply-run\"; cat \"$FGCTL_FROM/tree-file\" > \"$OUT/apply-tree\""],
        "rollback": ["true"]
    });
    let body = release_host(&recipe, "free");
    let served = serve_config(
        "release-stage",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |cfg| cfg,
    );
    commit_in(&served.dir);
    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "stg1", "verb": "release run", "args": {}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/stg1.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");
    let stage_dir = fs::read_to_string(served.dir.join("stage-dir")).unwrap();
    // The stage ran in the check checkout, and its directory lies outside it, under the project's runtime state.
    let ran_in = fs::read_to_string(served.dir.join("stage-cwd")).unwrap();
    assert!(ran_in.trim().ends_with("release-check-stg1"), "{ran_in}");
    assert!(
        Path::new(&stage_dir).starts_with(served.dir.join(".fgos/runtime")),
        "{stage_dir}"
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("apply-from")).unwrap(),
        stage_dir
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("apply-run")).unwrap(),
        "1"
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("apply-tree")).unwrap(),
        "staged"
    );
    assert!(
        !Path::new(&stage_dir).exists(),
        "the stage directory was not removed"
    );
}

#[test]
fn a_failing_stage_command_ends_the_run_before_apply_and_leaves_no_stage_directory() {
    let recipe = json!({
        "reversible": true,
        "checks": [["true"]],
        "stage": [["sh", "-c", "printf '%s' \"$FGOS_RELEASE_STAGE_DIR\" > \"$OUT/stage-dir\"; exit 3"]],
        "apply": ["touch", "applied"],
        "rollback": ["touch", "rolled-back"]
    });
    let body = release_host(&recipe, "free");
    let served = serve_config(
        "release-stage-red",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |cfg| cfg,
    );
    commit_in(&served.dir);
    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "stg2", "verb": "release run", "args": {}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/stg2.json"),
    );
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "checks-failed", "{settled}");
    assert!(!served.dir.join("applied").exists());
    assert!(!served.dir.join("rolled-back").exists());
    let stage_dir = fs::read_to_string(served.dir.join("stage-dir")).unwrap();
    assert!(!Path::new(&stage_dir).exists());
}

fn spawn_live_runner() -> (std::process::Child, Value) {
    let child = std::process::Command::new("sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let tuple = facts::identity_of(ProcId(child.id())).expect("live child identity");
    (child, tuple.to_record().to_json())
}

fn dead_runner_record() -> Value {
    let mut child = std::process::Command::new("sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let tuple = facts::identity_of(ProcId(child.id())).expect("child identity");
    let _ = child.kill();
    let _ = child.wait();
    tuple.to_record().to_json()
}

fn add_detached_worktree(repo: &Path, path: &Path, rev: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let status = std::process::Command::new("git")
        .args(["worktree", "add", "-q", "--detach"])
        .arg(path)
        .arg(rev)
        .current_dir(repo)
        .status()
        .unwrap();
    assert!(
        status.success(),
        "git worktree add failed for {}",
        path.display()
    );
}

fn write_ticket_json(dir: &Path, role: &str, id: &str, value: &Value) -> PathBuf {
    let role_dir = dir.join(".fgos/runtime/head-tickets").join(role);
    fs::create_dir_all(&role_dir).unwrap();
    let file = role_dir.join(format!("{id}.json"));
    fs::write(&file, value.to_string()).unwrap();
    file
}

fn iso_hours_ago(hours: u64) -> String {
    let then = std::time::SystemTime::now() - Duration::from_secs(hours * 3600);
    fgos_host_runtime::civil_time::format_system_time_utc(then)
}

fn release_host_recording_removals(recipe: &Value, merge_slot: &str) -> String {
    let base = release_host(recipe, merge_slot);
    base.replace(
        "remove) git -C \"$OUT\" worktree remove --force \"$3\" >&2 || exit 1;;",
        "remove) printf '%s\\t%s\\n' \"$3\" \"$5\" >> \"$OUT/removed-worktrees\"; git -C \"$OUT\" worktree remove --force \"$3\" >&2 || exit 1;;",
    )
}

#[test]
fn gate_start_reaps_settled_and_dead_checkouts_settles_dead_tickets_and_leaves_live_and_unreadable()
{
    let recipe = json!({
        "reversible": false,
        "checks": [["true"]],
        "apply": ["touch", "applied"]
    });
    let body = release_host_recording_removals(&recipe, "free");
    let served = serve_config(
        "reaper-check",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg.role = "head:lead-x".to_string();
            cfg
        },
    );
    let main_tip = commit_in(&served.dir);
    let worktree = PathBuf::from(format!("{}-wt", served.dir.display()));
    let _ = fs::remove_dir_all(&worktree);
    add_detached_worktree(&served.dir, &worktree, "HEAD");
    let worktree = fs::canonicalize(worktree).unwrap();

    let name = served
        .dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let checkouts = served
        .dir
        .parent()
        .unwrap()
        .join(format!("{name}-worktrees"));

    // 1. Settled ticket with tip in result: removed via --delivered-to <result.tip>.
    let settled_checkout = checkouts.join("release-check-chk-settled1");
    add_detached_worktree(&served.dir, &settled_checkout, &main_tip);
    write_ticket_json(
        &served.dir,
        "lead-old",
        "settled1",
        &json!({
            "id": "settled1",
            "verb": "release check",
            "state": "done",
            "startedAt": iso_hours_ago(1),
            "endedAt": iso_hours_ago(1),
            "result": {"green": true, "tip": main_tip, "checks": []}
        }),
    );

    // 2. Dead runner running ticket with leftover checkout and no result: settled runner-gone + removed via HEAD.
    let dead_checkout = checkouts.join("release-check-dead1");
    add_detached_worktree(&served.dir, &dead_checkout, &main_tip);
    let dead_ticket_file = write_ticket_json(
        &served.dir,
        "secretary-miu",
        "dead1",
        &json!({
            "id": "dead1",
            "verb": "release run",
            "state": "running",
            "runner": dead_runner_record(),
            "startedAt": iso_hours_ago(1)
        }),
    );

    // 3. Dead runner running ticket with no checkout: still settled runner-gone.
    let dead_no_checkout_file = write_ticket_json(
        &served.dir,
        "lead-old",
        "dead-no-co",
        &json!({
            "id": "dead-no-co",
            "verb": "release check",
            "state": "running",
            "runner": dead_runner_record(),
            "startedAt": iso_hours_ago(1)
        }),
    );

    // 4. Live runner running ticket with checkout: never touched.
    let (mut live_child, live_runner) = spawn_live_runner();
    let live_checkout = checkouts.join("release-check-chk-live1");
    add_detached_worktree(&served.dir, &live_checkout, &main_tip);
    let live_ticket_file = write_ticket_json(
        &served.dir,
        "lead-live",
        "live1",
        &json!({
            "id": "live1",
            "verb": "release check",
            "state": "running",
            "runner": live_runner,
            "startedAt": iso_hours_ago(0)
        }),
    );

    // 4b. Stage directories: one left by the dead run (removed), one of the live run (kept), one of a run with no
    // ticket (removed).
    let stage_parent = served.dir.join(".fgos/runtime/release");
    let dead_stage = stage_parent.join("stage-dead1");
    let orphan_stage = stage_parent.join("stage-no-ticket");
    let live_stage = stage_parent.join("stage-live2");
    for dir in [&dead_stage, &orphan_stage, &live_stage] {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("tree-file"), "staged").unwrap();
    }
    write_ticket_json(
        &served.dir,
        "lead-live",
        "live2",
        &json!({
            "id": "live2",
            "verb": "release run",
            "state": "running",
            "runner": live_runner,
            "startedAt": iso_hours_ago(0)
        }),
    );

    // 5. Checkout with no readable ticket: named in log and left alone.
    let unreadable_checkout = checkouts.join("release-check-chk-unreadable");
    add_detached_worktree(&served.dir, &unreadable_checkout, &main_tip);
    let role_dir = served.dir.join(".fgos/runtime/head-tickets/lead-old");
    fs::write(role_dir.join("unreadable.json"), "{not json").unwrap();

    // 6. Kept checkouts: fresh (<24h) stays, old (>=24h) is reaped.
    let kept_fresh = checkouts.join("release-check-chk-kept-fresh");
    add_detached_worktree(&served.dir, &kept_fresh, &main_tip);
    write_ticket_json(
        &served.dir,
        "lead-old",
        "kept-fresh",
        &json!({
            "id": "kept-fresh",
            "verb": "release check",
            "state": "done",
            "startedAt": iso_hours_ago(2),
            "endedAt": iso_hours_ago(1),
            "result": {"green": true, "tip": main_tip, "checks": [], "checkout": kept_fresh}
        }),
    );
    let kept_old = checkouts.join("release-check-chk-kept-old");
    add_detached_worktree(&served.dir, &kept_old, &main_tip);
    write_ticket_json(
        &served.dir,
        "lead-old",
        "kept-old",
        &json!({
            "id": "kept-old",
            "verb": "release check",
            "state": "done",
            "startedAt": iso_hours_ago(26),
            "endedAt": iso_hours_ago(25),
            "result": {"green": true, "tip": main_tip, "checks": [], "checkout": kept_old}
        }),
    );

    let reply = check_request(
        &served.socket,
        "chk-reap",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/chk-reap.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");

    assert!(
        !settled_checkout.exists(),
        "settled checkout must be reaped"
    );
    assert!(
        !dead_checkout.exists(),
        "dead runner checkout must be reaped"
    );
    assert!(
        !kept_old.exists(),
        "kept checkout older than 24h must be reaped"
    );
    assert!(
        live_checkout.exists(),
        "live runner checkout must never be touched"
    );
    assert!(
        unreadable_checkout.exists(),
        "unreadable ticket checkout must be left alone"
    );
    assert!(kept_fresh.exists(), "fresh kept checkout must stay for 24h");
    assert!(
        !dead_stage.exists(),
        "the stage directory of a dead run must be reaped"
    );
    assert!(
        !orphan_stage.exists(),
        "a stage directory with no running release ticket must be reaped"
    );
    assert!(
        live_stage.exists(),
        "the stage directory of a live run must never be touched"
    );

    for file in [&dead_ticket_file, &dead_no_checkout_file] {
        let updated: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(updated["state"], "failed", "{updated}");
        assert_eq!(updated["code"], "runner-gone", "{updated}");
        assert!(updated["endedAt"].as_str().is_some(), "{updated}");
    }
    let live_ticket: Value =
        serde_json::from_str(&fs::read_to_string(&live_ticket_file).unwrap()).unwrap();
    assert_eq!(live_ticket["state"], "running", "{live_ticket}");

    let removals = fs::read_to_string(served.dir.join("removed-worktrees")).unwrap();
    assert!(
        removals.contains(&format!("{}\t{main_tip}", settled_checkout.display())),
        "{removals}"
    );
    assert!(
        removals.contains(&format!("{}\t{main_tip}", dead_checkout.display())),
        "{removals}"
    );
    assert!(
        removals.contains(&format!("{}\t{main_tip}", kept_old.display())),
        "{removals}"
    );

    let log_lines = served.log.lock().unwrap().join("\n");
    assert!(
        log_lines.contains(&unreadable_checkout.display().to_string()),
        "{log_lines}"
    );

    let _ = live_child.kill();
    let _ = live_child.wait();
    let _ = fs::remove_dir_all(&checkouts);
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn reaper_settles_the_dead_ticket_of_an_ambiguous_checkout_names_the_unjudged_one_and_leaves_wrong_verb_checkouts_alone(
) {
    let recipe = json!({
        "reversible": false,
        "checks": [["true"]],
        "apply": ["touch", "applied"]
    });
    let body = release_host_recording_removals(&recipe, "free");
    let served = serve_config(
        "reaper-ambiguous",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg.role = "head:lead-x".to_string();
            cfg
        },
    );
    let main_tip = commit_in(&served.dir);
    let worktree = PathBuf::from(format!("{}-wt", served.dir.display()));
    let _ = fs::remove_dir_all(&worktree);
    add_detached_worktree(&served.dir, &worktree, "HEAD");
    let worktree = fs::canonicalize(worktree).unwrap();

    let name = served
        .dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let checkouts = served
        .dir
        .parent()
        .unwrap()
        .join(format!("{name}-worktrees"));

    // 1. Two matching `release check` tickets across role folders for `release-check-chk-dup`: one dead runner, one
    // with no runner field. The dead one is settled, the other is named skipped, and the checkout is named ambiguous
    // and left alone.
    let dup_checkout = checkouts.join("release-check-chk-dup");
    add_detached_worktree(&served.dir, &dup_checkout, &main_tip);
    let dup_a = write_ticket_json(
        &served.dir,
        "lead-a",
        "dup",
        &json!({
            "id": "dup",
            "verb": "release check",
            "state": "running",
            "runner": dead_runner_record(),
            "startedAt": iso_hours_ago(1)
        }),
    );
    let dup_b = write_ticket_json(
        &served.dir,
        "lead-b",
        "dup",
        &json!({
            "id": "dup",
            "verb": "release check",
            "state": "running",
            "startedAt": iso_hours_ago(1)
        }),
    );

    // 2. Wrong-verb tickets never match another verb's checkout:
    // a `release check` ticket with id `wrong1` does NOT match `release-check-wrong1` (`release run`'s path),
    // and a `release run` ticket with id `wrong2` does NOT match `release-check-chk-wrong2` (`release check`'s path).
    let wrong_run_path = checkouts.join("release-check-wrong1");
    add_detached_worktree(&served.dir, &wrong_run_path, &main_tip);
    write_ticket_json(
        &served.dir,
        "lead-a",
        "wrong1",
        &json!({
            "id": "wrong1",
            "verb": "release check",
            "state": "done",
            "startedAt": iso_hours_ago(1),
            "endedAt": iso_hours_ago(1),
            "result": {"green": true, "tip": main_tip, "checks": []}
        }),
    );
    let wrong_check_path = checkouts.join("release-check-chk-wrong2");
    add_detached_worktree(&served.dir, &wrong_check_path, &main_tip);
    write_ticket_json(
        &served.dir,
        "secretary-miu",
        "wrong2",
        &json!({
            "id": "wrong2",
            "verb": "release run",
            "state": "done",
            "startedAt": iso_hours_ago(1),
            "endedAt": iso_hours_ago(1),
            "result": {"outcome": "asked", "question": "q-1"}
        }),
    );

    let report =
        fgos_run_supervisor::head_request::reap_release_checkouts(&served.dir, &[], &|path, _| {
            Err(format!("unexpected removal of {}", path.display()))
        });
    assert_eq!(report.ambiguous_tickets, vec![dup_checkout.clone()]);
    assert_eq!(
        report.unreadable_tickets,
        vec![wrong_check_path.clone(), wrong_run_path.clone()]
    );
    assert!(report.removed_checkouts.is_empty(), "{report:?}");
    assert_eq!(report.settled_tickets, vec![dup_a.clone()], "{report:?}");
    assert_eq!(
        report
            .skipped_tickets
            .iter()
            .map(|s| (s.ticket.clone(), s.reason.clone()))
            .collect::<Vec<_>>(),
        vec![(dup_b.clone(), "the ticket has no runner field".to_string())],
        "{report:?}"
    );
    assert!(report.errors.is_empty(), "{report:?}");

    // Also run through a live gate start so the supervisor logs the ambiguous checkout and leaves everything alone.
    let reply = check_request(
        &served.socket,
        "chk-ambig-gate",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/chk-ambig-gate.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");

    assert!(dup_checkout.exists(), "ambiguous checkout must stay");
    assert!(wrong_run_path.exists(), "wrong-verb checkout must stay");
    assert!(wrong_check_path.exists(), "wrong-verb checkout must stay");
    let settled_dup: Value = serde_json::from_str(&fs::read_to_string(&dup_a).unwrap()).unwrap();
    assert_eq!(settled_dup["state"], "failed", "{settled_dup}");
    assert_eq!(settled_dup["code"], "runner-gone", "{settled_dup}");
    let unjudged_dup: Value = serde_json::from_str(&fs::read_to_string(&dup_b).unwrap()).unwrap();
    assert_eq!(
        unjudged_dup["state"], "running",
        "an unjudged ticket must never settle: {unjudged_dup}"
    );
    assert!(unjudged_dup.get("code").is_none(), "{unjudged_dup}");
    let log_lines = served.log.lock().unwrap().join("\n");
    assert!(
        log_lines.contains(&format!(
            "leftover checkout {} has ambiguous matching tickets; left alone",
            dup_checkout.display()
        )),
        "{log_lines}"
    );

    let _ = fs::remove_dir_all(&checkouts);
    let _ = fs::remove_dir_all(&worktree);
}

fn reap_scratch_project(tag: &str) -> PathBuf {
    let base = fgos_process::test_support::temp_dir()
        .join(format!("fgos-reap-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let project = base.join("proj");
    fs::create_dir_all(&project).unwrap();
    project
}

#[test]
fn reaper_settles_both_dead_tickets_of_one_checkout_and_removes_it() {
    let project = reap_scratch_project("two-dead");
    let checkout = project
        .parent()
        .unwrap()
        .join("proj-worktrees/release-check-chk-two");
    fs::create_dir_all(&checkout).unwrap();
    let dead = |id: &str| {
        json!({
            "id": id, "verb": "release check", "state": "running",
            "runner": dead_runner_record(), "startedAt": iso_hours_ago(1),
            "result": {"tip": "abc"}
        })
    };
    let in_main = write_ticket_json(&project, "lead-a", "two", &dead("two"));
    let in_linked = write_ticket_json(&project, "lead-b", "two", &dead("two"));

    let removed = std::sync::Mutex::new(Vec::new());
    let report =
        fgos_run_supervisor::head_request::reap_release_checkouts(&project, &[], &|path, tip| {
            removed
                .lock()
                .unwrap()
                .push((path.to_path_buf(), tip.to_string()));
            Ok(())
        });
    assert_eq!(report.settled_tickets.len(), 2, "{report:?}");
    assert!(report.settled_tickets.contains(&in_main), "{report:?}");
    assert!(report.settled_tickets.contains(&in_linked), "{report:?}");
    assert_eq!(
        report.removed_checkouts,
        vec![checkout.clone()],
        "{report:?}"
    );
    assert!(report.ambiguous_tickets.is_empty(), "{report:?}");
    assert!(report.errors.is_empty(), "{report:?}");
    assert_eq!(
        *removed.lock().unwrap(),
        vec![(checkout, "abc".to_string())]
    );
    for file in [&in_main, &in_linked] {
        let ticket: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(ticket["state"], "failed", "{ticket}");
        assert_eq!(ticket["code"], "runner-gone", "{ticket}");
    }
    let _ = fs::remove_dir_all(project.parent().unwrap());
}

/// A git project `<base>/proj` with one commit and a linked worktree `<base>/linked`, both canonical.
fn reap_git_project_with_linked(tag: &str) -> (PathBuf, PathBuf) {
    let project = reap_scratch_project(tag);
    commit_in(&project);
    let linked = project.parent().unwrap().join("linked");
    add_detached_worktree(&project, &linked, "HEAD");
    (
        fs::canonicalize(&project).unwrap(),
        fs::canonicalize(&linked).unwrap(),
    )
}

fn removing_checkout(
    removed: &std::sync::Mutex<Vec<PathBuf>>,
) -> impl Fn(&Path, &str) -> Result<(), String> + '_ {
    move |path, _tip| {
        removed.lock().unwrap().push(path.to_path_buf());
        fs::remove_dir_all(path).map_err(|e| e.to_string())
    }
}

fn dead_release_check_ticket(id: &str) -> Value {
    json!({
        "id": id, "verb": "release check", "state": "running",
        "runner": dead_runner_record(), "startedAt": iso_hours_ago(1),
        "result": {"tip": "abc"}
    })
}

#[test]
fn reaper_settles_a_dead_ticket_under_a_linked_worktree_and_removes_the_checkout_next_to_that_worktree(
) {
    let (project, linked) = reap_git_project_with_linked("linked-dead");
    let checkout = linked
        .parent()
        .unwrap()
        .join("linked-worktrees/release-check-chk-lk");
    fs::create_dir_all(&checkout).unwrap();
    let ticket = write_ticket_json(&linked, "lead-l", "lk", &dead_release_check_ticket("lk"));
    let removed = std::sync::Mutex::new(Vec::new());
    let report = fgos_run_supervisor::head_request::reap_release_checkouts(
        &project,
        std::slice::from_ref(&linked),
        &removing_checkout(&removed),
    );
    assert_eq!(report.settled_tickets, vec![ticket.clone()], "{report:?}");
    assert_eq!(
        report.removed_checkouts,
        vec![checkout.clone()],
        "{report:?}"
    );
    assert!(!checkout.exists());
    assert!(report.errors.is_empty(), "{report:?}");
    let value: Value = serde_json::from_str(&fs::read_to_string(&ticket).unwrap()).unwrap();
    assert_eq!(value["state"], "failed", "{value}");
    let _ = fs::remove_dir_all(project.parent().unwrap());
}

#[test]
fn reaper_matches_a_checkout_only_with_tickets_stored_under_the_same_root() {
    let (project, linked) = reap_git_project_with_linked("cross-root");
    let main_checkout = project
        .parent()
        .unwrap()
        .join("proj-worktrees/release-check-chk-x");
    fs::create_dir_all(&main_checkout).unwrap();
    write_ticket_json(&linked, "lead-l", "x", &dead_release_check_ticket("x"));
    let removed = std::sync::Mutex::new(Vec::new());
    let report = fgos_run_supervisor::head_request::reap_release_checkouts(
        &project,
        std::slice::from_ref(&linked),
        &removing_checkout(&removed),
    );
    assert!(main_checkout.exists(), "{report:?}");
    assert!(report.removed_checkouts.is_empty(), "{report:?}");
    assert_eq!(report.unreadable_tickets, vec![main_checkout], "{report:?}");
    let _ = fs::remove_dir_all(project.parent().unwrap());
}

#[test]
fn reaper_settles_a_dead_ticket_but_keeps_the_checkout_while_another_ticket_on_it_has_a_live_runner(
) {
    let project = reap_scratch_project("dead-and-live");
    let checkout = project
        .parent()
        .unwrap()
        .join("proj-worktrees/release-check-chk-mix");
    fs::create_dir_all(&checkout).unwrap();
    let (mut live_child, live_runner) = spawn_live_runner();
    let dead_file = write_ticket_json(&project, "lead-a", "mix", &dead_release_check_ticket("mix"));
    let live_file = write_ticket_json(
        &project,
        "lead-b",
        "mix",
        &json!({
            "id": "mix", "verb": "release check", "state": "running",
            "runner": live_runner, "startedAt": iso_hours_ago(1)
        }),
    );
    let removed = std::sync::Mutex::new(Vec::new());
    let report = fgos_run_supervisor::head_request::reap_release_checkouts(
        &project,
        &[],
        &removing_checkout(&removed),
    );
    let _ = live_child.kill();
    let _ = live_child.wait();
    assert_eq!(
        report.settled_tickets,
        vec![dead_file.clone()],
        "{report:?}"
    );
    assert!(report.removed_checkouts.is_empty(), "{report:?}");
    assert!(checkout.exists(), "a live runner's checkout must stay");
    assert!(report.errors.is_empty(), "{report:?}");
    let dead: Value = serde_json::from_str(&fs::read_to_string(&dead_file).unwrap()).unwrap();
    assert_eq!(dead["state"], "failed", "{dead}");
    let live: Value = serde_json::from_str(&fs::read_to_string(&live_file).unwrap()).unwrap();
    assert_eq!(live["state"], "running", "{live}");
    let _ = fs::remove_dir_all(project.parent().unwrap());
}

#[test]
fn two_reapers_started_from_the_main_root_and_a_linked_worktree_reap_one_checkout_once_without_error(
) {
    let (project, linked) = reap_git_project_with_linked("two-roots");
    let checkout = project
        .parent()
        .unwrap()
        .join("proj-worktrees/release-check-chk-race");
    fs::create_dir_all(&checkout).unwrap();
    let ticket = write_ticket_json(
        &project,
        "lead-a",
        "race",
        &dead_release_check_ticket("race"),
    );
    let removed = std::sync::Mutex::new(Vec::new());
    let barrier = std::sync::Barrier::new(2);
    let reports: Vec<_> = std::thread::scope(|scope| {
        let from_main = scope.spawn(|| {
            barrier.wait();
            fgos_run_supervisor::head_request::reap_release_checkouts(
                &project,
                std::slice::from_ref(&linked),
                &removing_checkout(&removed),
            )
        });
        let from_linked = scope.spawn(|| {
            barrier.wait();
            fgos_run_supervisor::head_request::reap_release_checkouts(
                &linked,
                std::slice::from_ref(&project),
                &removing_checkout(&removed),
            )
        });
        vec![from_main.join().unwrap(), from_linked.join().unwrap()]
    });
    for report in &reports {
        assert!(report.errors.is_empty(), "{reports:?}");
    }
    let settled: usize = reports.iter().map(|r| r.settled_tickets.len()).sum();
    assert_eq!(settled, 1, "{reports:?}");
    assert_eq!(
        *removed.lock().unwrap(),
        vec![checkout.clone()],
        "{reports:?}"
    );
    assert!(!checkout.exists());
    let value: Value = serde_json::from_str(&fs::read_to_string(&ticket).unwrap()).unwrap();
    assert_eq!(value["state"], "failed", "{value}");
    let _ = fs::remove_dir_all(project.parent().unwrap());
}

#[test]
fn reaper_skips_a_checkout_another_reaper_guards_without_error_and_reaps_it_once_the_guard_is_free()
{
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS};
    let project = reap_scratch_project("guard");
    let ticket_file = write_ticket_json(
        &project,
        "lead-a",
        "busy",
        &json!({
            "id": "busy", "verb": "release check", "state": "running",
            "runner": dead_runner_record(), "startedAt": iso_hours_ago(1)
        }),
    );
    let guard_file = fgos_run_supervisor::head_request::checkout_reap_guard_path(
        &project,
        &project
            .parent()
            .unwrap()
            .join("proj-worktrees/release-check-chk-busy"),
    );
    fs::create_dir_all(guard_file.parent().unwrap()).unwrap();
    let resource = Resource::new("release-checkout-reap", guard_file);
    let Acquire::Acquired(handle) = acquire(&resource, Mode::Ex, Wait::Try, DEFAULT_KILL_WAIT_MS)
    else {
        panic!("the test could not take the checkout guard");
    };

    let nothing = |_: &Path, _: &str| -> Result<(), String> { Ok(()) };
    let busy = fgos_run_supervisor::head_request::reap_release_checkouts(&project, &[], &nothing);
    assert!(busy.settled_tickets.is_empty(), "{busy:?}");
    assert!(busy.errors.is_empty(), "{busy:?}");
    assert_eq!(busy.skipped_tickets.len(), 1, "{busy:?}");
    assert_eq!(
        busy.skipped_tickets[0].reason,
        "another reaper holds the checkout guard"
    );

    drop(handle);
    let free = fgos_run_supervisor::head_request::reap_release_checkouts(&project, &[], &nothing);
    assert_eq!(free.settled_tickets, vec![ticket_file.clone()], "{free:?}");
    assert!(free.errors.is_empty(), "{free:?}");
    let again = fgos_run_supervisor::head_request::reap_release_checkouts(&project, &[], &nothing);
    assert!(again.settled_tickets.is_empty(), "{again:?}");
    assert!(again.errors.is_empty(), "{again:?}");
    let _ = fs::remove_dir_all(project.parent().unwrap());
}

#[test]
fn release_check_and_release_run_that_panic_in_live_supervisor_settle_runner_panicked_with_no_checkout_left(
) {
    let recipe = json!({
        "reversible": false,
        "checks": [["true"]],
        "apply": ["touch", "applied"]
    });
    let body = release_host(&recipe, "free");

    // 1. Live supervisor `release check` panicking on an existing `Config` port (`request_host_bin`)
    // after acquiring the gate seat: settles `failed` / `runner-panicked`, names the panic payload,
    // writes `endedAt`, leaves no checkout, and frees the gate seat on unwind.
    let check_calls = Arc::new(AtomicU32::new(0));
    let check_calls_port = check_calls.clone();
    let check_served = serve_config(
        "check-panic",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        move |mut cfg| {
            cfg.persona = "lead".to_string();
            cfg.role = "head:lead-x".to_string();
            let host = PathBuf::from(&cfg.host_bin);
            cfg.request_host_bin = Some(Box::new(move || {
                // Call 0: gate_settings inside take_gate; Call 1: ports.recipe() inside run_checks_in.
                if check_calls_port.fetch_add(1, Ordering::SeqCst) == 1 {
                    panic!("check port exploded inside live supervisor");
                }
                Ok(host.clone())
            }));
            cfg
        },
    );
    commit_in(&check_served.dir);
    let worktree = PathBuf::from(format!("{}-wt", check_served.dir.display()));
    let _ = fs::remove_dir_all(&worktree);
    add_detached_worktree(&check_served.dir, &worktree, "HEAD");
    let worktree = fs::canonicalize(worktree).unwrap();
    let check_name = check_served.dir.file_name().unwrap().to_string_lossy();
    let check_worktrees = check_served
        .dir
        .parent()
        .unwrap()
        .join(format!("{check_name}-worktrees"));

    let reply = check_request(
        &check_served.socket,
        "chk-panic",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &check_served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/chk-panic.json"),
    );
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "runner-panicked", "{settled}");
    assert!(
        settled["message"]
            .as_str()
            .is_some_and(|m| m.contains("check port exploded inside live supervisor")),
        "{settled}"
    );
    assert!(settled["endedAt"].as_str().is_some(), "{settled}");
    assert!(
        !check_worktrees.join("release-check-chk-chk-panic").exists(),
        "no check checkout may remain after panic"
    );

    // Gate seat dropped on unwind: a second check succeeds right away.
    let follow_up = check_request(
        &check_served.socket,
        "chk-after",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(follow_up["result"], "done", "{follow_up}");
    let after_ticket = settled_ticket(
        &check_served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/chk-after.json"),
    );
    assert_eq!(after_ticket["state"], "done", "{after_ticket}");
    let _ = fs::remove_dir_all(&check_worktrees);
    let _ = fs::remove_dir_all(&worktree);

    // 2. Live supervisor `release run` panicking after checks made and removed the checkout:
    // settles `failed` / `runner-panicked`, names the panic payload, writes `endedAt`,
    // leaves no checkout, and frees both the gate seat and the release lock on unwind.
    let run_served = serve_config(
        "run-panic",
        &body,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        move |mut cfg| {
            let host = PathBuf::from(&cfg.host_bin);
            let project_name = cfg
                .project_root
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let run_checkout = cfg
                .project_root
                .parent()
                .unwrap()
                .join(format!("{project_name}-worktrees/release-check-run-panic"));
            let checkout_seen = AtomicBool::new(false);
            let fired = AtomicBool::new(false);
            cfg.request_host_bin = Some(Box::new(move || {
                // The number of host calls before the checkout is removed is not fixed (gate settings,
                // recipe, land state, regenerated-file restore, ...). Panic once, on the first host call
                // made after the check checkout has existed and is gone again: that is ask_owner, inside
                // release::run after the checkout is cleaned up. Later runs must not panic again.
                if run_checkout.exists() {
                    checkout_seen.store(true, Ordering::SeqCst);
                } else if checkout_seen.load(Ordering::SeqCst)
                    && !fired.swap(true, Ordering::SeqCst)
                {
                    panic!("release runner exploded inside live supervisor");
                }
                Ok(host.clone())
            }));
            cfg
        },
    );
    commit_in(&run_served.dir);
    let run_name = run_served.dir.file_name().unwrap().to_string_lossy();
    let run_worktrees = run_served
        .dir
        .parent()
        .unwrap()
        .join(format!("{run_name}-worktrees"));

    let run_reply = request(
        &run_served.socket,
        &json!({"type": "REQUEST", "id": "run-panic", "verb": "release run", "args": {}}),
    );
    assert_eq!(run_reply["result"], "done", "{run_reply}");
    let run_settled = settled_ticket(
        &run_served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/run-panic.json"),
    );
    assert_eq!(run_settled["state"], "failed", "{run_settled}");
    assert_eq!(run_settled["code"], "runner-panicked", "{run_settled}");
    assert!(
        run_settled["message"]
            .as_str()
            .is_some_and(|m| m.contains("release runner exploded inside live supervisor")),
        "{run_settled}"
    );
    assert!(run_settled["endedAt"].as_str().is_some(), "{run_settled}");
    assert!(
        !run_worktrees.join("release-check-run-panic").exists(),
        "no release checkout may remain after panic"
    );

    // Release lock and gate seat both dropped on unwind: a second release run succeeds right away.
    let run_after = request(
        &run_served.socket,
        &json!({"type": "REQUEST", "id": "run-after", "verb": "release run", "args": {}}),
    );
    assert_eq!(run_after["result"], "done", "{run_after}");
    let run_after_settled = settled_ticket(
        &run_served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/run-after.json"),
    );
    assert_eq!(run_after_settled["state"], "done", "{run_after_settled}");
    let _ = fs::remove_dir_all(&run_worktrees);
}

#[test]
fn release_run_start_reaps_leftover_using_checkout_head_when_result_has_no_tip() {
    let recipe = json!({
        "reversible": false,
        "checks": [["true"]],
        "apply": ["touch", "applied"]
    });
    let body = release_host_recording_removals(&recipe, "free");
    let served = serve("reaper-run", &body, Ok(true), &[], Duration::from_secs(5));
    let tip = commit_in(&served.dir);
    let name = served
        .dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let checkouts = served
        .dir
        .parent()
        .unwrap()
        .join(format!("{name}-worktrees"));

    let settled_run_co = checkouts.join("release-check-settled-run");
    add_detached_worktree(&served.dir, &settled_run_co, &tip);
    write_ticket_json(
        &served.dir,
        "secretary-miu",
        "settled-run",
        &json!({
            "id": "settled-run",
            "verb": "release run",
            "state": "failed",
            "startedAt": iso_hours_ago(1),
            "endedAt": iso_hours_ago(1),
            "result": {"outcome": "checks-failed"}
        }),
    );

    let dead_run_co = checkouts.join("release-check-dead-run");
    add_detached_worktree(&served.dir, &dead_run_co, &tip);
    let dead_file = write_ticket_json(
        &served.dir,
        "secretary-miu",
        "dead-run",
        &json!({
            "id": "dead-run",
            "verb": "release run",
            "state": "running",
            "runner": dead_runner_record(),
            "startedAt": iso_hours_ago(1)
        }),
    );

    let reply = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "run-reap", "verb": "release run", "args": {}}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/run-reap.json"),
    );
    assert_eq!(settled["state"], "done", "{settled}");

    assert!(
        !settled_run_co.exists(),
        "settled release run checkout must be reaped"
    );
    assert!(
        !dead_run_co.exists(),
        "dead release run checkout must be reaped"
    );
    let dead_ticket: Value =
        serde_json::from_str(&fs::read_to_string(&dead_file).unwrap()).unwrap();
    assert_eq!(dead_ticket["state"], "failed", "{dead_ticket}");
    assert_eq!(dead_ticket["code"], "runner-gone", "{dead_ticket}");
    assert!(dead_ticket["endedAt"].as_str().is_some(), "{dead_ticket}");

    let removals = fs::read_to_string(served.dir.join("removed-worktrees")).unwrap();
    assert!(
        removals.contains(&format!("{}\t{tip}", settled_run_co.display())),
        "{removals}"
    );
    assert!(
        removals.contains(&format!("{}\t{tip}", dead_run_co.display())),
        "{removals}"
    );
    let _ = fs::remove_dir_all(&checkouts);
}

#[test]
fn release_check_is_the_leads_alone_and_every_other_head_is_refused_by_the_table() {
    for (persona, role, code) in [
        ("lead", "head:lead-x", "done"),
        ("supervisor", "head:supervisor-x", "verb-not-granted"),
        ("secretary", "head:secretary-miu", "verb-not-granted"),
        ("planner", "head:planner-x", "verb-not-granted"),
        ("shaper", "head:shaper-x", "verb-not-granted"),
    ] {
        let served = serve_config(
            "release-check-grant",
            &release_host(&json!({"checks": [["true"]]}), "free"),
            Ok(true),
            Identity::default(),
            &[],
            Duration::from_secs(5),
            |mut cfg| {
                cfg.persona = persona.to_string();
                cfg.role = role.to_string();
                cfg
            },
        );
        commit_in(&served.dir);
        let worktree = PathBuf::from(format!("{}-wt", served.dir.display()));
        let _ = fs::remove_dir_all(&worktree);
        assert!(std::process::Command::new("git")
            .args(["worktree", "add", "-q", "--detach"])
            .arg(&worktree)
            .current_dir(&served.dir)
            .status()
            .unwrap()
            .success());
        let reply = check_request(
            &served.socket,
            "g1",
            &json!({"worktree": fs::canonicalize(&worktree).unwrap().to_string_lossy()}),
        );
        if code == "done" {
            assert_eq!(reply["result"], "done", "{persona}: {reply}");
        } else {
            assert_eq!(reply["code"], code, "{persona}: {reply}");
        }
        let _ = fs::remove_dir_all(&worktree);
    }
}

#[test]
fn the_window_forwards_an_allowed_argv_asks_for_an_unmatched_one_refuses_a_denied_one_and_answers_can_i(
) {
    // The host stands in as a script: an `internal head-questions` call answers a question id, any other argv is
    // echoed to a file and answers one JSON document.
    let body = r#"cat > "$OUT/stdin.json"; echo "$@" >> "$OUT/argv"; case "$1" in internal) echo '{"v":1,"protocol":1,"result":"done","data":{"id":"q-asked1"}}';; *) echo '{"data":{"ran":true}}';; esac"#;
    let served = serve("window", body, Ok(true), &[], Duration::from_secs(5));
    // allow: the secretary may read a session; the host ran it with --json, once.
    let allowed = ask_argv(&served.socket, &["session", "read", "s1"]);
    assert_eq!(allowed["result"], "done", "{allowed}");
    assert_eq!(allowed["data"], json!({"ran": true}));
    assert_eq!(
        fs::read_to_string(served.dir.join("argv")).unwrap().trim(),
        "session read s1 --json"
    );
    // ask: no row decides it, so the owner is asked and the argv did not run.
    let asked = ask_argv(&served.socket, &["deploy", "production"]);
    assert_eq!(asked["code"], "asked", "{asked}");
    assert_eq!(asked["detail"], "q-asked1");
    let ran = fs::read_to_string(served.dir.join("argv")).unwrap();
    assert!(!ran.contains("deploy"), "{ran}");
    assert!(ran.contains("internal head-questions"), "{ran}");
    let filed = fs::read_to_string(served.dir.join("stdin.json")).unwrap();
    assert!(
        filed.contains("The owner runs `fgos deploy production` on fg-server2,"),
        "{filed}"
    );
    // deny: activation is refused to every persona, and a cwd flag is refused before the table is asked.
    let denied = ask_argv(&served.socket, &["release", "activate"]);
    assert_eq!(denied["code"], "argv-not-allowed", "{denied}");
    let moved = ask_argv(&served.socket, &["slots", "--cwd", "/tmp"]);
    assert_eq!(moved["code"], "argv-not-allowed", "{moved}");
    // can-i answers from the same table and runs nothing.
    let before = fs::read_to_string(served.dir.join("argv")).unwrap();
    for (argv, decision) in [
        (&["session", "read", "s1"][..], "allow"),
        (&["deploy", "production"][..], "ask"),
        (&["release", "activate"][..], "deny"),
    ] {
        let answer = can_i(&served.socket, argv);
        assert_eq!(answer["data"]["decision"], decision, "{argv:?}: {answer}");
    }
    assert_eq!(fs::read_to_string(served.dir.join("argv")).unwrap(), before);
}

#[test]
fn a_forwarded_verb_that_fails_with_several_lines_answers_its_error_line() {
    let body = r#"cat > /dev/null; echo 'fgos: commit refused: plan contract:' >&2; echo 'ERROR plan.md: footprint overlap [commit-rejected]' >&2; exit 1"#;
    let served = serve(
        "multiline-refusal",
        body,
        Ok(true),
        &[],
        Duration::from_secs(5),
    );
    let reply = ask_argv(&served.socket, &["session", "read", "s1"]);
    assert_eq!(reply["result"], "refused", "{reply}");
    let message = reply["message"].as_str().unwrap();
    assert!(
        message.contains("ERROR plan.md: footprint overlap"),
        "{message}"
    );
    assert!(message.contains('\n'), "{message}");
}

#[test]
fn a_forwarded_output_longer_than_the_relay_reads_is_refused_reply_too_large_unless_the_refusal_is_named(
) {
    // One whole JSON document of 300,012 bytes: cut where the relay stops reading, it would not parse.
    let long =
        r#"cat > /dev/null; printf '{"data":"'; head -c 300000 /dev/zero | tr '\0' a; echo '"}'"#;
    for (name, exit, code) in [
        ("long-output", "", "reply-too-large"),
        ("long-refused-output", "; exit 1", "reply-too-large"),
        (
            "long-named-refusal",
            "; echo 'fgos: no [plan-not-found]' >&2; exit 1",
            "plan-not-found",
        ),
    ] {
        let body = format!("{long}{exit}");
        let served = serve(name, &body, Ok(true), &[], Duration::from_secs(5));
        let reply = ask_argv(&served.socket, &["session", "read", "s1"]);
        assert_eq!(reply["code"], "verb-failed", "{name}: {reply}");
        assert_eq!(reply["detail"], code, "{name}: {reply}");
        if code == "reply-too-large" {
            let message = reply["message"].as_str().unwrap();
            assert!(message.contains("300012"), "{name}: {message}");
        }
    }
}

#[test]
fn a_forwarded_refusal_longer_than_the_bound_is_cut_to_1024_characters_without_dots() {
    let body = r#"cat > /dev/null; echo 'fgos: commit refused: plan contract:' >&2; i=0; while [ $i -lt 60 ]; do echo "ERROR plan.md: footprint overlap line $i padding padding padding" >&2; i=$((i+1)); done; exit 1"#;
    let served = serve("long-refusal", body, Ok(true), &[], Duration::from_secs(5));
    let reply = ask_argv(&served.socket, &["session", "read", "s1"]);
    assert_eq!(reply["result"], "refused", "{reply}");
    let message = reply["message"].as_str().unwrap();
    assert_eq!(message.chars().count(), 1024, "{message}");
    assert!(!message.ends_with("..."), "{message}");
}

#[test]
fn a_ticket_read_through_git_status_reaches_the_host_for_every_head() {
    for (persona, role) in [
        ("lead", "head:lead-x"),
        ("supervisor", "head:supervisor-x"),
        ("shaper", "head:shaper-x"),
    ] {
        let served = serve_config(
            "ticket-read",
            r#"cat > /dev/null; echo "$@" >> "$OUT/argv"; echo '{"data":{"ticket":{"record":{"id":"t1"}}}}'"#,
            Ok(true),
            Identity::default(),
            &[],
            Duration::from_secs(5),
            |mut cfg| {
                cfg.persona = persona.to_string();
                cfg.role = role.to_string();
                cfg
            },
        );
        let reply = ask_argv(&served.socket, &["git", "status", "t1"]);
        assert_eq!(reply["result"], "done", "{persona}: {reply}");
        assert_eq!(reply["data"]["ticket"]["record"]["id"], "t1");
        assert_eq!(
            fs::read_to_string(served.dir.join("argv")).unwrap().trim(),
            "git status t1 --json",
            "{persona}"
        );
    }
}

#[test]
fn a_catch_up_land_reaches_the_host_verb_for_the_supervisor_alone_and_carries_its_busy_answer_back()
{
    for (persona, role, expect) in [
        ("supervisor", "head:supervisor-x", "forwarded"),
        ("lead", "head:lead-x", "argv-not-allowed"),
        ("secretary", "head:secretary-x", "argv-not-allowed"),
    ] {
        let served = serve_config(
            "land-catch-up",
            r#"cat > /dev/null; echo "$@" >> "$OUT/argv"; echo '{"error":{"code":"lock-busy","message":"merge slot held"}}'; exit 1"#,
            Ok(true),
            Identity::default(),
            &[],
            Duration::from_secs(5),
            |mut cfg| {
                cfg.persona = persona.to_string();
                cfg.role = role.to_string();
                cfg
            },
        );
        let reply = ask_argv(&served.socket, &["land", "--catch-up"]);
        if expect == "forwarded" {
            assert_eq!(
                fs::read_to_string(served.dir.join("argv")).unwrap().trim(),
                "land --catch-up --json",
                "{persona}: {reply}"
            );
            assert_ne!(
                reply["result"], "done",
                "{persona}: the host's busy answer is not success: {reply}"
            );
            assert!(
                reply.to_string().contains("lock-busy"),
                "{persona}: {reply}"
            );
            // Any other flag with it is refused before the host runs.
            let other = ask_argv(&served.socket, &["land", "--catch-up", "--paths", "a"]);
            assert_eq!(other["code"], "argv-not-allowed", "{other}");
        } else {
            assert_eq!(reply["code"], expect, "{persona}: {reply}");
            assert!(!served.dir.join("argv").exists(), "{persona}: the host ran");
        }
    }
}

/// The built `fgos` host. A run of the tests of selected packages builds no binary of another package, so
/// the test builds it itself.
fn built_host() -> &'static Path {
    static HOST: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    HOST.get_or_init(|| {
        let out = std::process::Command::new(env!("CARGO"))
            .args(["build", "--locked", "-p", "fgos", "--bin", "fgos"])
            .arg("--message-format=json")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .stderr(std::process::Stdio::inherit())
            .output()
            .unwrap();
        assert!(out.status.success(), "fgos does not build");
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|message| message["target"]["name"] == "fgos")
            .find_map(|message| message["executable"].as_str().map(PathBuf::from))
            .expect("no binary fgos")
    })
}

// The ticket-read proof above uses a script host; this one runs the real `fgos git status <ticket>` through the
// socket against a release ticket stored under the head's own linked worktree (not the shared project root), for
// the two personas that may read it, and shows the read changes nothing.
#[test]
fn a_real_git_status_ticket_read_answers_record_journal_log_tail_and_processes_and_changes_nothing()
{
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let host = built_host();
    for (persona, role) in [
        ("lead", "head:lead-ticket-proof"),
        ("supervisor", "head:supervisor-ticket-proof"),
    ] {
        let served = serve(
            &format!("ticket-read-real-{persona}"),
            DONE_LINE,
            Ok(true),
            &[],
            Duration::from_secs(30),
        );
        let main = &served.dir;
        let home = main.join("home");
        fs::create_dir_all(&home).unwrap();
        commit_in(main);
        fs::create_dir_all(main.join(".git/fgos/events/locks")).unwrap();
        for path in [".git/fgos", ".git/fgos/events/locks"] {
            fs::set_permissions(main.join(path), fs::Permissions::from_mode(0o700)).unwrap();
        }
        fs::create_dir_all(main.join(".fgos")).unwrap();
        let worktree = main.join("linked");
        let added = std::process::Command::new("git")
            .args(["worktree", "add", "-q", "--detach"])
            .arg(&worktree)
            .current_dir(main)
            .output()
            .unwrap();
        assert!(
            added.status.success(),
            "{}",
            String::from_utf8_lossy(&added.stderr)
        );
        // A running release-check ticket whose runner is this test process, with a log that holds control bytes.
        let me = fgos_process::facts::self_identity().expect("own identity");
        let dir = worktree.join(".fgos/runtime/head-tickets/lead-ticket-proof");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("t1.json"),
            json!({"id": "t1", "verb": "release check", "state": "running",
                "runner": me.to_record().to_json(), "cwd": worktree})
            .to_string(),
        )
        .unwrap();
        fs::write(
            dir.join("t1.log"),
            "step one\n\u{1b}[31mstep two failed\u{1b}[0m\n",
        )
        .unwrap();
        let listing = || {
            let mut files: Vec<(PathBuf, Vec<u8>)> = fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().path())
                .map(|p| {
                    let bytes = fs::read(&p).unwrap();
                    (p, bytes)
                })
                .collect();
            files.sort();
            files
        };
        let before = listing();

        let state = main.join("state");
        fgos_identity::machine::mint_here(&state).unwrap();
        let mut envelope = session_envelope(&worktree, host);
        envelope["session"]["projectRoot"] = json!(main);
        envelope["session"]["role"] = json!(role);
        envelope["session"]["persona"] = json!(persona);
        envelope["steps"] = json!([{"env": {
            "PATH": std::env::var("PATH").unwrap(), "HOME": home, "FGOS_STATE_ROOT": state,
        }}]);
        register(&state, "att-own", &[role]);
        let (_, server) = HeadRequests::from_envelope(&envelope, main, &state, &no_publisher())
            .unwrap()
            .unwrap();
        let socket = main.join("project.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let client = std::thread::spawn(move || ask_argv(&socket, &["git", "status", "t1"]));
        while !client.is_finished() {
            server.poll(&listener);
            std::thread::sleep(Duration::from_millis(10));
        }
        let reply = client.join().unwrap();
        assert_eq!(reply["result"], "done", "{persona}: {reply}");
        let data = &reply["data"];
        let ticket = &data["ticket"];
        assert_eq!(ticket["head"], "lead-ticket-proof", "{persona}: {reply}");
        assert_eq!(ticket["record"]["id"], "t1");
        assert!(
            ticket["journal"]
                .as_str()
                .is_some_and(|j| j.starts_with("none for this verb")),
            "{persona}: {ticket}"
        );
        assert!(
            data["pendingOperations"].is_array() || data["pendingOperations"].is_object(),
            "{persona}: the journal part is read: {data}"
        );
        assert_eq!(
            ticket["log"]["tail"], "step one\n[31mstep two failed[0m\n",
            "{persona}"
        );
        assert_eq!(ticket["processes"]["runner"], "alive", "{persona}");
        assert!(ticket["processes"]["pids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["pid"] == std::process::id()));
        assert_eq!(
            before,
            listing(),
            "{persona}: the read changed the ticket directory"
        );
    }
}

// Why no existing test proves it: the close is proved at the door in the caller's own process; only the window shows a
// confined lead's close reading the trunk and writing the plan with its row through the real host.
#[test]
fn close_plan_runs_once_through_a_leads_request_window_and_closes_the_cited_row() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let host = built_host();
    let served = serve(
        "close-plan-window",
        DONE_LINE,
        Ok(true),
        &[],
        Duration::from_secs(60),
    );
    let main = &served.dir;
    let home = main.join("home");
    fs::create_dir_all(&home).unwrap();
    commit_in(main);
    fs::create_dir_all(main.join(".git/fgos/events/locks")).unwrap();
    for path in [".git/fgos", ".git/fgos/events/locks"] {
        fs::set_permissions(main.join(path), fs::Permissions::from_mode(0o700)).unwrap();
    }
    fs::create_dir_all(main.join(".fgos")).unwrap();
    // The rows' domain, which this bare project must declare itself: the built host runs no release.
    fs::create_dir_all(main.join("domains/coding")).unwrap();
    fs::write(
        main.join("domains/coding/compiled.json"),
        r#"{"registry":{"classification":{"kind":["task"]}}}"#,
    )
    .unwrap();
    let state = main.join("state");
    fgos_identity::machine::mint_here(&state).unwrap();
    let mut envelope = session_envelope(main, host);
    envelope["session"]["projectRoot"] = json!(main);
    envelope["session"]["role"] = json!("head:lead-close-proof");
    envelope["session"]["persona"] = json!("lead");
    envelope["steps"] = json!([{"env": {
        "PATH": std::env::var("PATH").unwrap(), "HOME": home, "FGOS_STATE_ROOT": state,
    }}]);
    register(&state, "att-own", &["head:lead-close-proof"]);
    let (_, server) = HeadRequests::from_envelope(&envelope, main, &state, &no_publisher())
        .unwrap()
        .unwrap();
    let socket = main.join("project.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let through = |frame: Value| {
        let socket = socket.clone();
        let client = std::thread::spawn(move || request(&socket, &frame));
        while !client.is_finished() {
            server.poll(&listener);
            std::thread::sleep(Duration::from_millis(10));
        }
        let reply = client.join().unwrap();
        assert_eq!(reply["result"], "done", "{reply}");
        reply["data"].clone()
    };

    let row =
        json!({"title": "A row", "why": "w", "doneWhen": "d", "notes": "n", "area": "platform"});
    let added = through(json!({"type": "REQUEST", "id": "r1", "verb": "fgos",
        "args": {"argv": ["backlog", "add", "--input", "-", "--json"], "stdin": row.to_string()}}));
    let added = added.get("data").unwrap_or(&added);
    let id = added["id"].as_str().unwrap_or_else(|| panic!("{added}"));

    let plan = main.join("plans/261231-0000-window");
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        format!("---\ncontract: plan-v1\nstatus: running\nsource:\n  - {id}\n---\n\n# Window\n"),
    )
    .unwrap();
    for step in [
        &["add", "plans/261231-0000-window"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "plan",
        ][..],
    ] {
        let status = std::process::Command::new("git")
            .args(step)
            .current_dir(main)
            .status()
            .unwrap();
        assert!(status.success());
    }

    let closed = through(json!({"type": "REQUEST", "id": "r2", "verb": "fgos",
        "args": {"argv": ["backlog", "set", "plan:261231-0000-window", "--status", "done", "--json"]}}));
    let closed = closed.get("data").unwrap_or(&closed);
    assert_eq!(closed["closed"], json!([id]), "{closed}");
}

// The argv-window proof above uses a script host and cannot observe store admission or topology.
// This owns the real host/store boundary from a linked checkout, including an untracked snapshot.
#[test]
fn a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched: running under the fgOS gate");
        return;
    }
    let host = built_host();
    // The last case is a head whose recorded root is the linked worktree itself: the verb still runs in the project.
    for (nested, from_worktree) in [(false, false), (true, false), (false, true)] {
        let served = serve(
            if nested {
                "forward-nested-project-store"
            } else {
                "forward-project-store"
            },
            DONE_LINE,
            Ok(true),
            &[],
            Duration::from_secs(30),
        );
        let main = &served.dir;
        // The child's HOME is the machine's global directory, never a project store: it must sit apart from
        // the project root this case serves (the invocation root door refuses a store under the home directory).
        let home = main.join("home");
        fs::create_dir_all(&home).unwrap();
        commit_in(main);
        fs::create_dir_all(main.join(".git/fgos/events/locks")).unwrap();
        for path in [".git/fgos", ".git/fgos/events/locks"] {
            fs::set_permissions(main.join(path), fs::Permissions::from_mode(0o700)).unwrap();
        }
        let worktree = main.join("linked");
        let added = std::process::Command::new("git")
            .args(["worktree", "add", "-q", "--detach"])
            .arg(&worktree)
            .current_dir(main)
            .output()
            .unwrap();
        assert!(
            added.status.success(),
            "{}",
            String::from_utf8_lossy(&added.stderr)
        );
        fs::create_dir_all(worktree.join(".fgos/installation")).unwrap();
        fs::write(
            worktree.join(".fgos/installation/snapshot.json"),
            "untouched\n",
        )
        .unwrap();
        let project = if nested {
            main.join("project")
        } else {
            main.clone()
        };
        fs::create_dir_all(project.join(".fgos")).unwrap();
        if nested {
            assert!(!main.join(".fgos").exists());
        }
        let state = main.join("state");
        fgos_identity::machine::mint_here(&state).unwrap();
        // Observe cwd at the real-host boundary: both nested and top-level projects share
        // Git's event log, so the event alone cannot distinguish their invocation roots.
        let launcher = main.join("real-host.sh");
        fgos_process::test_support::install_script(&launcher, b"#!/bin/sh\npwd > \"$CWD_RECORD\"\nprintf '%s\\n' \"$@\" > \"$CWD_RECORD.argv\"\nexec \"$REAL_HOST\" \"$@\"\n");
        let cwd_record = main.join("host-cwd");
        // Exercise the real envelope reader, not a test-only root override.
        let mut envelope = session_envelope(&worktree, &launcher);
        envelope["session"]["projectRoot"] =
            json!(if from_worktree { &worktree } else { &project });
        envelope["session"]["role"] = json!("head:lead-store-proof");
        envelope["session"]["persona"] = json!("lead");
        envelope["steps"] = json!([{"env": {
            "PATH": std::env::var("PATH").unwrap(), "HOME": home, "FGOS_STATE_ROOT": state,
            "REAL_HOST": host, "CWD_RECORD": cwd_record
        }}]);
        register(&state, "att-own", &["head:lead-store-proof"]);
        let (_, server) = HeadRequests::from_envelope(&envelope, main, &state, &no_publisher())
            .unwrap()
            .unwrap();
        let socket = main.join("project.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let worktree = served.dir.join("linked");
        let snapshot = worktree.join(".fgos");
        let before = std::process::Command::new("git")
            .args(["status", "--porcelain", "--untracked-files=all"])
            .current_dir(&worktree)
            .output()
            .unwrap();
        assert!(before.status.success());
        assert!(
            String::from_utf8_lossy(&before.stdout).contains("?? .fgos/installation/snapshot.json")
        );
        let client = std::thread::spawn(move || {
            ask_argv(
                &socket,
                &[
                    "supervisor",
                    "raise",
                    "--kind",
                    "coordination-help",
                    "--ref",
                    "plan:store-proof",
                    "--reason",
                    "linked checkout needs coordination",
                ],
            )
        });
        while !client.is_finished() {
            server.poll(&listener);
            std::thread::sleep(Duration::from_millis(10));
        }
        let reply = client.join().unwrap();
        assert_eq!(
            reply["result"], "done",
            "nested={nested} from_worktree={from_worktree}: {reply}"
        );
        assert_eq!(
            fs::read_to_string(&cwd_record).unwrap().trim(),
            project.to_str().unwrap()
        );
        // A forwarded `questions` verb keeps the head's own checkout: its refs are checked against the files of the
        // branch the planner or shaper works on, not the main checkout's.
        if from_worktree {
            // A ref that exists only on the head's own branch: a draft plan directory committed there.
            let draft = "plans/branch-only-draft";
            fs::create_dir_all(worktree.join(draft)).unwrap();
            fs::write(worktree.join(draft).join("plan.md"), "draft\n").unwrap();
            for step in [
                vec!["add", draft],
                vec![
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "commit",
                    "-m",
                    "draft",
                ],
            ] {
                let out = std::process::Command::new("git")
                    .args(&step)
                    .current_dir(&worktree)
                    .output()
                    .unwrap();
                assert!(
                    out.status.success(),
                    "{}",
                    String::from_utf8_lossy(&out.stderr)
                );
            }
            assert!(!served.dir.join(draft).exists(), "the ref is branch-only");
            // `questions ask` is a policy verb: its own request verb, run by the host's head-questions route.
            let argv_frame = |argv: Value| json!({"type": "REQUEST", "id": "r1", "verb": "fgos", "args": {"argv": argv}});
            let frames = [
                (argv_frame(json!(["questions", "list"])), "list"),
                (argv_frame(json!(["--json", "questions", "list"])), "list"),
                (
                    json!({"type": "REQUEST", "id": "r1", "verb": "questions ask",
                        "args": {"input": {"ref": "plan:branch-only-draft"}}}),
                    "head-questions",
                ),
            ];
            for (frame, host_word) in frames {
                let socket = main.join("project.sock");
                let sent = frame.clone();
                let client = std::thread::spawn(move || request(&socket, &sent));
                while !client.is_finished() {
                    server.poll(&listener);
                    std::thread::sleep(Duration::from_millis(10));
                }
                client.join().unwrap();
                assert_eq!(
                    fs::read_to_string(&cwd_record).unwrap().trim(),
                    worktree.to_str().unwrap(),
                    "a questions verb runs from the head's own worktree: {frame}"
                );
                let seen = fs::read_to_string(main.join("host-cwd.argv")).unwrap();
                assert!(
                    seen.lines().any(|word| word == host_word),
                    "the host received the questions verb: {seen:?} for {frame}"
                );
            }
        }
        // A test reads no file of the store: the host, asked from the project's root, answers what it kept.
        let asked = std::process::Command::new(host)
            .args(["supervisor", "queue", "--json"])
            .current_dir(&project)
            .envs([("HOME", &home), ("FGOS_STATE_ROOT", &state)])
            .output()
            .unwrap();
        let answered = String::from_utf8_lossy(&asked.stdout).into_owned();
        assert!(
            asked.status.success(),
            "{answered}{}",
            String::from_utf8_lossy(&asked.stderr)
        );
        let queue: Value = serde_json::from_str(&answered).unwrap();
        let stored = queue["data"]["events"]
            .as_array()
            .expect("queue events")
            .iter()
            .find(|event| event["ref"] == "plan:store-proof")
            .unwrap_or_else(|| panic!("the raised event is not in the store: {queue}"));
        assert_eq!(
            reply["data"]["id"], stored["id"],
            "the reply names the stored event"
        );
        assert!(
            stored
                .to_string()
                .contains("linked checkout needs coordination"),
            "{stored}"
        );
        assert_eq!(
            fs::read_to_string(snapshot.join("installation/snapshot.json")).unwrap(),
            "untouched\n"
        );
        assert_eq!(fs::read_dir(&snapshot).unwrap().count(), 1);
        assert_eq!(
            fs::read_dir(snapshot.join("installation")).unwrap().count(),
            1
        );
        let after = std::process::Command::new("git")
            .args(["status", "--porcelain", "--untracked-files=all"])
            .current_dir(&worktree)
            .output()
            .unwrap();
        assert!(after.status.success());
        assert_eq!(
            before.stdout, after.stdout,
            "the worktree snapshot must not change"
        );
    }
}

#[test]
fn a_planner_mailing_a_head_outside_its_row_is_refused_recipient_not_allowed() {
    let served = serve_config(
        "window-mail",
        DONE_LINE,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "planner".to_string();
            // Mail belongs to the head's bound CLI session, read from Identity's directory under this state root.
            let root = state_root("window-mail-identity", true);
            bind_mail_caller(&root, &cfg.role);
            cfg.env.insert(
                "FGOS_STATE_ROOT".to_string(),
                root.to_string_lossy().into_owned(),
            );
            cfg
        },
    );
    let refused = ask_argv(
        &served.socket,
        &["mailbox", "send", "--to", "head:lead-y", "hello"],
    );
    assert_eq!(refused["code"], "recipient-not-allowed", "{refused}");
    assert!(!served.dir.join("argv").exists(), "the host never ran it");
    let allowed = ask_argv(
        &served.socket,
        &["mailbox", "send", "--to", "head:supervisor-x", "hello"],
    );
    assert_eq!(allowed["result"], "done", "{allowed}");
}

/// A host that records every call (its argv, then its stdin) in `$OUT/calls.log` and answers done, except that its
/// `head-questions` route refuses a `questions ask` when `$OUT/refuse-ask` exists.
const RECORDING_HOST: &str = r#"cat > "$OUT/in.$$"
{ echo "ARGV $*"; cat "$OUT/in.$$"; echo; } >> "$OUT/calls.log"
if [ -e "$OUT/fail-raise" ] && [ "${1-}" = "supervisor" ] && [ "${2-}" = "raise" ]; then
  rm -f "$OUT/in.$$"
  : > "$OUT/raise-failed"
  echo '{"result":"error","code":"store-unavailable","message":"raise failed"}'
  exit 70
fi
if [ -e "$OUT/refuse-ask" ] && grep -q 'questions ask' "$OUT/in.$$"; then
  rm -f "$OUT/in.$$"
  echo '{"result":"error","code":"store-no-repository","message":"there is no repository"}'
  exit 70
fi
rm -f "$OUT/in.$$"
echo '{"v":1,"protocol":1,"result":"done","data":{"key":"ok"}}'"#;

/// A confined shaper whose mail resolves to a bound CLI session and whose host records every call.
fn serve_shaper(name: &str) -> Served {
    serve_config(
        name,
        RECORDING_HOST,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(10),
        |mut cfg| {
            cfg.persona = "shaper".into();
            cfg.role = "head:shaper-x".into();
            let root = state_root(&format!("{name}-identity"), true);
            bind_mail_caller(&root, &cfg.role);
            cfg.env.insert(
                "FGOS_STATE_ROOT".to_string(),
                root.to_string_lossy().into_owned(),
            );
            cfg
        },
    )
}

fn calls_after(served: &Served, needle: &str) -> String {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let calls = fs::read_to_string(served.dir.join("calls.log")).unwrap_or_default();
        if calls.contains(needle) || Instant::now() > until {
            return calls;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_confined_shaper_records_its_question_lands_its_own_branch_and_mails_the_secretary_and_the_supervisor(
) {
    let served = serve_shaper("shaper-acts");
    let frame = |id: &str, verb: &str, args: Value| {
        request(
            &served.socket,
            &json!({"type": "REQUEST", "id": id, "verb": verb, "args": args}),
        )
    };
    let asked = frame(
        "a1",
        "questions ask",
        json!({"ref": "discussion:topic#Q1", "input": {"headline": "Which door?"}}),
    );
    assert_eq!(asked["result"], "done", "{asked}");
    let landed = frame(
        "a2",
        "land",
        json!({"branch": "discussion/ds-aaaaaaaaaa-topic"}),
    );
    assert_eq!(landed["result"], "done", "{landed}");
    for (id, to) in [("a3", "head:secretary-miu"), ("a4", "head:supervisor-x")] {
        let mail = ask_argv(&served.socket, &["mailbox", "send", "--to", to, "settled"]);
        assert_eq!(mail["result"], "done", "{id}: {mail}");
    }
    let calls = fs::read_to_string(served.dir.join("calls.log")).unwrap();
    assert!(calls.contains("questions ask"), "{calls}");
    assert!(calls.contains("discussion/ds-aaaaaaaaaa-topic"), "{calls}");
    assert!(
        calls.contains("mailbox send --to head:secretary-miu"),
        "{calls}"
    );
    assert!(
        calls.contains("mailbox send --to head:supervisor-x"),
        "{calls}"
    );
    assert!(
        !calls.contains("supervisor raise"),
        "no door refused, so nothing was raised: {calls}"
    );
}

#[test]
fn a_door_that_refuses_a_shaper_raises_one_help_event_and_a_refused_question_is_mailed_to_the_secretary(
) {
    let served = serve_shaper("shaper-refused");
    // A refused read lost nothing and a refused recording stops no work: neither is raised.
    for argv in [
        ["session", "read", "other"],
        ["metrics", "record", "--nonsense"],
    ] {
        let refused = ask_argv(&served.socket, &argv);
        assert_ne!(refused["result"], "done", "{argv:?}: {refused}");
    }
    // `release run` is not a shaper row: refused by the table, twice, raised once.
    for _ in 0..2 {
        let refused = request(
            &served.socket,
            &json!({"type": "REQUEST", "id": "w1", "verb": "release run", "args": {}}),
        );
        assert_eq!(refused["code"], "verb-not-granted", "{refused}");
    }
    let calls = calls_after(&served, "supervisor raise");
    assert_eq!(calls.matches("ARGV supervisor raise").count(), 1, "{calls}");
    assert!(
        calls.contains(
            "--kind coordination-help --ref head:shaper-x --reason release run: verb-not-granted"
        ),
        "{calls}"
    );

    // A question the store refuses is raised, and mailed to the secretary with the original input.
    fs::write(served.dir.join("refuse-ask"), "").unwrap();
    let refused = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "q1", "verb": "questions ask",
            "args": {"input": {"headline": "Which door?"}}}),
    );
    assert_eq!(refused["code"], "verb-failed", "{refused}");
    let calls = calls_after(&served, "mailbox send");
    assert!(
        calls.contains("--reason questions ask: store-no-repository"),
        "{calls}"
    );
    assert!(
        calls.contains("mailbox send --wake --to head:secretary-miu"),
        "{calls}"
    );
    assert!(calls.contains("Which door?"), "{calls}");
    assert!(calls.contains("Recommendation: A."), "{calls}");
}

#[test]
fn a_failed_incident_raise_for_a_refused_shaper_is_retried_until_it_succeeds() {
    let served = serve_shaper("shaper-raise-retry");
    fs::write(served.dir.join("fail-raise"), "").unwrap();

    let refuse = |id: &str| {
        let refused = request(
            &served.socket,
            &json!({"type": "REQUEST", "id": id, "verb": "release run", "args": {}}),
        );
        assert_eq!(refused["code"], "verb-not-granted", "{refused}");
    };
    refuse("w1");
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        if served
            .log
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.contains("incident not raised"))
        {
            break;
        }
        assert!(
            Instant::now() <= until,
            "first failed raise did not log: {:?}",
            served.log.lock().unwrap()
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    // Once the raise door recovers, the next refusal retries and records the dedup key.
    fs::remove_file(served.dir.join("fail-raise")).unwrap();
    refuse("w2");
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let calls = fs::read_to_string(served.dir.join("calls.log")).unwrap_or_default();
        if calls.matches("ARGV supervisor raise").count() >= 2 {
            break;
        }
        assert!(
            Instant::now() <= until,
            "retried raise did not run: {calls}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    // A third identical refusal after success is deduplicated.
    refuse("w3");
    let mail = ask_argv(
        &served.socket,
        &["mailbox", "send", "--to", "head:secretary-miu", "after-w3"],
    );
    assert_eq!(mail["result"], "done", "{mail}");
    let calls = calls_after(&served, "after-w3");
    assert_eq!(calls.matches("ARGV supervisor raise").count(), 2, "{calls}");
}

#[test]
fn a_forwarded_backlog_verb_runs_as_the_bound_cli_session_of_its_heads_role_holder_not_the_attempt()
{
    let served = serve_config(
        "backlog-bound-caller",
        "cat > /dev/null; env > \"$OUT/env.txt\"; echo '{\"data\":{\"id\":\"p-aaaaaaaaaa\",\"warnings\":[]}}'",
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "shaper".into();
            cfg.role = "head:shaper-x".into();
            let root = state_root("backlog-bound-identity", true);
            bind_mail_caller(&root, &cfg.role);
            cfg.env.insert(
                "FGOS_STATE_ROOT".to_string(),
                root.to_string_lossy().into_owned(),
            );
            cfg.env
                .insert("FGOS_SESSION_ID".to_string(), "att-mail-caller".into());
            cfg
        },
    );
    let reply = ask_argv_with_stdin(
        &served.socket,
        &["backlog", "add", "--input", "-"],
        "{\"title\":\"a row\"}\n",
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let env = fs::read_to_string(served.dir.join("env.txt")).unwrap();
    assert!(
        env.lines().any(|l| l == "FGOS_SESSION_ID=cli-mail-caller"),
        "the verb runs as the bound session: {env}"
    );
    assert!(!env.contains("att-mail-caller"), "{env}");
}

#[test]
fn a_verb_that_only_forwards_is_not_a_verb_of_its_own_any_more() {
    let served = serve(
        "window-legacy",
        DONE_LINE,
        Ok(true),
        &[],
        Duration::from_secs(5),
    );
    let reply = ask(&served.socket, "supervisor raise");
    assert_eq!(reply["code"], "verb-not-granted", "{reply}");
    assert!(!served.dir.join("argv").exists(), "no route child ran");
}

#[test]
fn the_contract_names_exactly_the_refusal_codes_and_verbs_the_server_speaks() {
    let contract: Value =
        serde_json::from_str(include_str!("../../contracts/head-request.v1.json")).unwrap();
    let mut codes: Vec<&str> = contract["refusalCodes"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    codes.sort();
    assert_eq!(
        codes,
        [
            "argv-not-allowed",
            "asked",
            "bad-args",
            "bad-frame",
            "busy",
            "caller-not-under-gate",
            "footprint-change-refused",
            "head-restart-required",
            "land-branch-lead-only",
            "lock-busy",
            "not-a-file",
            "path-invalid",
            "path-not-granted",
            "path-outside-grant",
            "path-symlink",
            "peer-uid",
            "plan-not-own",
            "recipient-not-allowed",
            "release-in-progress",
            "reply-too-large",
            "role-not-held",
            "role-pending-rotation",
            "role-take-failed",
            "save-conflict-open",
            "save-failed",
            "save-needs-linked-worktree",
            "save-nothing-to-commit",
            "save-paths-not-committed",
            "session-bind-failed",
            "session-not-registered",
            "ticket-unknown",
            "ticket-used",
            "verb-failed",
            "verb-not-granted",
            "verb-timeout",
            "verify-worktree-busy",
            "write-base-stale",
            "write-branch-ahead",
            "write-catch-up-refused",
            "write-failed",
            "write-file-printed",
            "write-outside-footprint",
            "write-path-dirty",
            "write-path-unreadable"
        ]
    );
    let mut verbs: Vec<&str> = contract["verbs"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    verbs.sort();
    assert_eq!(
        verbs,
        [
            "can-i",
            "fgos",
            "land",
            "metrics record",
            "questions ack",
            "questions answer",
            "questions ask",
            "questions cancel",
            "questions click",
            "release check",
            "release run",
            "run",
            "session answered",
            "session bind session",
            "session finish",
            "session hold",
            "session restore role",
            "session rotate",
            "session save",
            "session start",
            "session stop",
            "session write",
            "supervisor done",
            "supervisor widen",
            "ticket",
            "workflow gate",
            "workflow start",
            "worktree create"
        ]
    );
    assert_eq!(
        contract["verbs"][fgos_run_supervisor::head_request::ANSWERED_VERB]["identity"],
        "registered-then-take"
    );
    assert_eq!(contract["framing"]["maxRequestBytes"], MAX_REQUEST_BYTES);
    assert_eq!(contract["framing"]["maxReplyBytes"], MAX_FRAME_BYTES);
    assert_eq!(contract["framing"]["maxRequestValues"], MAX_REQUEST_VALUES);
    assert_eq!(
        contract["run"]["verbTimeoutMs"],
        fgos_run_supervisor::head_request::VERB_TIMEOUT.as_millis() as u64
    );
}

// ---- Identity's side of the role check, against a real state root -----------------------------------

fn state_root(name: &str, machine_id: bool) -> PathBuf {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-id-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    if machine_id {
        fs::write(root.join("machine-id"), "fg-abc234\n").unwrap();
    }
    root
}

/// Registers a live session (this test process is its head) holding `role`, with a bound CLI session: the mail
/// caller a head request resolves for a `mailbox` verb.
fn bind_mail_caller(root: &Path, role: &str) {
    use fgos_identity::directory::{CliSessionIds, Entry, Ids};
    let info = fgos_identity::session_for(
        root,
        &WriterKey {
            source: "FGOS_SESSION_ID",
            value: "att-mail-caller",
        },
        None,
    )
    .unwrap()
    .info;
    let mut entry = Entry::new(
        info.id,
        info.handle,
        "claude".into(),
        None,
        None,
        vec![role.into()],
        fgos_identity::current::os_record(std::process::id()),
    );
    entry.ids = Some(Ids {
        cli_session: Some(CliSessionIds {
            source: "CLAUDE_CODE_SESSION_ID".into(),
            id: "cli-mail-caller".into(),
            name: None,
            name_source: None,
            socket: None,
            pid: None,
            start_time: None,
        }),
        ..Ids::default()
    });
    fgos_identity::directory::register(root, entry, false, &fgos_process::facts::judge_here)
        .unwrap();
}

/// Registers the attempt `writer_id` as a live session (this test process is its head) holding `roles`.
fn register(root: &Path, writer_id: &str, roles: &[&str]) {
    let pid = std::process::id();
    let head = HeadRef {
        pid,
        start_time: facts::identity_of(ProcId(pid)).unwrap().start_time,
    };
    let key = WriterKey {
        source: ENV_ORDER[0],
        value: writer_id,
    };
    let roles: Vec<String> = roles.iter().map(|r| r.to_string()).collect();
    fgos_identity::directory::register_writer(root, None, &key, &head, &roles, false, None)
        .unwrap_or_else(|r| panic!("register {writer_id}: {} {}", r.reason, r.detail));
}

#[test]
fn identity_gives_the_role_only_to_the_attempts_own_session_and_fails_closed_when_it_cannot_answer()
{
    let role = "head:planner-x";
    // (a) the attempt's own session holds the role.
    let own = state_root("own", true);
    register(&own, "att-own", &[role]);
    assert_eq!(identity_holds(&own, role, "att-own", None), Ok(true));
    // (b) another live session holds it, or nobody does.
    let other = state_root("other", true);
    register(&other, "att-other", &[role]);
    register(&other, "att-own", &[]);
    assert_eq!(identity_holds(&other, role, "att-own", None), Ok(false));
    assert_eq!(
        identity_holds(&other, role, "att-never-registered", None),
        Ok(false)
    );
    let none = state_root("none", true);
    register(&none, "att-own", &[]);
    assert_eq!(identity_holds(&none, role, "att-own", None), Ok(false));
    // (c) Identity cannot answer: an error with its refusal code, never a yes.
    let broken = state_root("broken", false);
    let err = identity_holds(&broken, role, "att-own", None).unwrap_err();
    assert!(err.code.starts_with("machine-id"), "{err:?}");
    assert!(!err.detail.is_empty());
}

#[test]
fn a_role_two_live_sessions_hold_is_refused_closed_with_the_identity_ambiguous_cause() {
    let role = "head:planner-x";
    let root = state_root("ambiguous", true);
    register(&root, "att-first", &[role]);
    register(&root, "att-own", &[]);
    // Give the second session the role without stripping the first: two live holders.
    let dir = fgos_identity::directory::directory(&root);
    let file = fs::read_dir(&dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .find(|p| fs::read_to_string(p).unwrap().contains("att-own"))
        .expect("the attempt's entry file");
    let mut entry: Value = serde_json::from_str(fs::read_to_string(&file).unwrap().trim()).unwrap();
    entry["roles"] = json!([role]);
    fs::write(&file, format!("{entry}\n")).unwrap();
    let err = identity_holds(&root, role, "att-own", None).unwrap_err();
    assert_eq!(err.code, "identity-ambiguous", "{err:?}");
    assert!(!err.detail.is_empty());
}

// ---- the envelope a server is built from ---------------------------------------------------------

fn session_envelope(dir: &Path, script: &Path) -> Value {
    json!({
        "hostBin": script,
        "cwd": dir,
        "identity": {"writerId": "att-own"},
        "session": {"role": "head:supervisor-x", "requestSocketPath": dir.join("req.sock")},
        "steps": [
            {"stepId": "release-slot", "builtin": true},
            {"stepId": "finalize-home", "env": {"OUT": dir, "FOO": "first"}},
            {"stepId": "cleanup-trust", "env": {"FOO": "second"}}
        ]
    })
}

#[test]
fn an_envelope_that_cannot_serve_a_socket_is_envelope_invalid_and_one_without_a_session_asks_for_none(
) {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-env-bad-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let root = state_root("env-bad", true);
    let script = dir.join("host.sh");
    let build = |shape: &dyn Fn(&mut Value)| {
        let mut envelope = session_envelope(&dir, &script);
        shape(&mut envelope);
        HeadRequests::from_envelope(&envelope, &dir, &root, &no_publisher())
    };
    let invalid = |result: Result<_, fgos_run_supervisor::head_request::EnvelopeError>,
                   needle: &str| {
        let err = result.err().expect("refused");
        assert_eq!(err.code, "envelope-invalid");
        assert!(err.why.contains(needle), "{}", err.why);
    };
    assert!(
        build(&|e| {
            e["session"]
                .as_object_mut()
                .unwrap()
                .remove("requestSocketPath");
        })
        .unwrap()
        .is_none(),
        "no socket path, no socket"
    );
    assert!(
        build(&|e| e["session"]["role"] = json!("head:nobody-x"))
            .unwrap()
            .is_none(),
        "a persona outside the head permission table gets no server and no error"
    );
    assert!(
        build(&|e| e["session"]["persona"] = json!("custom-agent"))
            .unwrap()
            .is_none(),
        "an explicit persona the table does not know gets no server either"
    );
    for root in [Value::Null, json!("relative/project"), json!(42), json!("")] {
        assert!(
            build(&|e| e["session"]["projectRoot"] = root.clone())
                .unwrap()
                .is_some(),
            "an unusable projectRoot falls back to cwd: {root}"
        );
    }
    invalid(
        build(&|e| e["session"]["writes"] = json!("docs/backlog.md")),
        "session.writes is not an array",
    );
    invalid(
        build(&|e| e["session"]["writes"] = json!(["docs/backlog.md", 1])),
        "session.writes holds an entry",
    );
    invalid(
        build(&|e| e["steps"] = json!([{"stepId": "release-slot", "builtin": true}])),
        "no process step",
    );
    invalid(
        build(&|e| {
            e["identity"] = json!({});
        }),
        "identity.writerId",
    );
    assert!(build(&|e| e["session"] = Value::Null).unwrap().is_none());
    assert!(
        build(&|e| {
            e["session"] = json!({"role": "head:planner-x"});
        })
        .unwrap()
        .is_none(),
        "no request socket path, no socket"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_server_built_from_an_envelope_runs_the_route_with_the_first_process_steps_environment_only() {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-env-ok-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("host.sh");
    fgos_process::test_support::install_script(
        &script,
        br#"#!/bin/sh
cat > "$OUT/stdin.json"
env > "$OUT/env.txt"
echo '{"v":1,"protocol":1,"result":"done","data":{"ok":true}}'
"#,
    );
    let root = state_root("env-ok", true);
    // A known id, and an alias that the short name in an owner question never reads.
    fs::write(root.join("machine-id"), "fg-server2-abc234\n").unwrap();
    fs::write(root.join("machine-alias"), "owners-alias\n").unwrap();
    let envelope = session_envelope(&dir, &script);
    // The attempt's own session holds the role in the real Identity, so the whole check runs unstubbed.
    register(&root, "att-own", &["head:supervisor-x"]);
    let (path, server) = HeadRequests::from_envelope(&envelope, &dir, &root, &no_publisher())
        .unwrap()
        .expect("a socket");
    assert_eq!(path, dir.join("req.sock"));
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let pump = std::thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            server.poll(&listener);
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    let reply = ask(&path, "session start");
    let env = fs::read_to_string(dir.join("env.txt")).unwrap();
    let asked = ask_argv(&path, &["deploy", "production"]);
    stop.store(true, Ordering::SeqCst);
    pump.join().unwrap();
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(asked["code"], "asked", "{asked}");
    let filed = fs::read_to_string(dir.join("stdin.json")).unwrap();
    assert!(
        filed.contains("The owner runs `fgos deploy production` on fg-server2,"),
        "{filed}"
    );
    assert!(env.lines().any(|l| l == "FOO=first"), "{env}");
    assert!(env.lines().any(|l| l.starts_with("OUT=")));
    assert!(
        !env.contains("second") && !env.lines().any(|l| l.starts_with("HOME=")),
        "nothing but the step environment: {env}"
    );

    // The same server with a state root Identity cannot read refuses closed and names only the code.
    let broken = state_root("env-broken", false);
    let (path, server) = HeadRequests::from_envelope(&envelope, &dir, &broken, &no_publisher())
        .unwrap()
        .unwrap();
    let _ = fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let pump = std::thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            server.poll(&listener);
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    let reply = ask(&path, "session start");
    stop.store(true, Ordering::SeqCst);
    pump.join().unwrap();
    assert_eq!(reply["code"], "role-not-held");
    assert!(
        reply["detail"].as_str().unwrap().starts_with("machine-id"),
        "{reply}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// ---- the successor's verb: registered, not yet holding the role ----------------------------------

const ANSWERED: &str = "session answered";

fn answered_server(name: &str, body: &str, identity: Identity) -> Served {
    // The role is held by the predecessor: the role check would refuse, the registered check must not.
    serve_with(
        name,
        body,
        Ok(false),
        identity,
        &[ANSWERED, "session start"],
        Duration::from_secs(20),
    )
}

#[test]
fn the_answered_verb_needs_only_a_registered_session_and_moves_the_role_after_the_route_says_done()
{
    let identity = Identity::default();
    let took = identity.took.clone();
    let served = answered_server("answered-ok", DONE_LINE, identity);
    let reply = ask(&served.socket, ANSWERED);
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(*took.lock().unwrap(), 1, "the role moves once, after done");
    // The log line follows the reply.
    assert_eq!(
        wait_for_log(&served, "done"),
        vec!["head-request r1 session answered done -"]
    );
    // Another verb of the same successor is still checked against the role it does not hold yet.
    let refused = ask(&served.socket, "session start");
    assert_eq!(refused["code"], "role-not-held");
    assert_eq!(
        *took.lock().unwrap(),
        1,
        "only the answered verb moves a role"
    );
}

#[test]
fn the_answered_verb_refuses_an_unregistered_session_and_never_runs_the_route_or_moves_the_role() {
    let identity = Identity {
        registered: Ok(false),
        ..Identity::default()
    };
    let took = identity.took.clone();
    let served = answered_server("answered-unregistered", DONE_LINE, identity);
    let reply = ask(&served.socket, ANSWERED);
    assert_eq!(reply["code"], "session-not-registered");
    assert!(!served.dir.join("argv").exists(), "the route did not run");
    assert_eq!(*took.lock().unwrap(), 0);
    let broken = Identity {
        registered: Err("machine-id-missing".into()),
        ..Identity::default()
    };
    let served = answered_server("answered-broken", DONE_LINE, broken);
    let reply = ask(&served.socket, ANSWERED);
    assert_eq!(reply["code"], "session-not-registered");
    assert_eq!(
        reply["detail"], "machine-id-missing",
        "only Identity's code reaches the client"
    );
}

#[test]
fn a_route_that_refuses_the_answer_moves_no_role_and_a_failed_move_is_named() {
    let identity = Identity::default();
    let took = identity.took.clone();
    let served = answered_server(
        "answered-refused",
        r#"cat > /dev/null; echo '{"v":1,"protocol":1,"result":"error","code":"answer-mismatch","message":"x"}'; exit 70"#,
        identity,
    );
    let reply = ask(&served.socket, ANSWERED);
    assert_eq!(reply["code"], "verb-failed");
    assert_eq!(reply["detail"], "answer-mismatch");
    assert_eq!(
        *took.lock().unwrap(),
        0,
        "no role moved on a refused answer"
    );

    let failing = Identity {
        take: Err("head-not-live".into()),
        ..Identity::default()
    };
    let served = answered_server("answered-take-fails", DONE_LINE, failing);
    let reply = ask(&served.socket, ANSWERED);
    assert_eq!(reply["code"], "role-take-failed");
    assert_eq!(reply["detail"], "head-not-live");
}

#[test]
fn identity_registers_a_successor_without_the_role_and_take_moves_it_from_the_predecessor() {
    let role = "head:planner-x";
    let root = state_root("take", true);
    register(&root, "att-old", &[role]);
    register(&root, "att-new", &[]);
    assert_eq!(identity_registered(&root, "att-new", None), Ok(true));
    assert_eq!(
        identity_registered(&root, "att-never-registered", None),
        Ok(false)
    );
    assert_eq!(identity_holds(&root, role, "att-new", None), Ok(false));

    let pid = std::process::id();
    let head = HeadRef {
        pid,
        start_time: facts::identity_of(ProcId(pid)).unwrap().start_time,
    };
    identity_take(&root, &root, role, "att-new", &head, true).expect("take");
    assert_eq!(identity_holds(&root, role, "att-new", None), Ok(true));
    assert_eq!(identity_holds(&root, role, "att-old", None), Ok(false));

    let broken = state_root("take-broken", false);
    assert!(identity_registered(&broken, "att-new", None)
        .unwrap_err()
        .code
        .starts_with("machine-id"));
}

#[test]
fn restore_gives_the_role_back_only_through_a_registration_without_take() {
    let role = "head:planner-x";
    let root = state_root("restore", true);
    register(&root, "att-old", &[]);
    let pid = std::process::id();
    let head = HeadRef {
        pid,
        start_time: facts::identity_of(ProcId(pid)).unwrap().start_time,
    };
    // Nobody holds the role (a late take landed on a dead successor): the old head registers it again.
    identity_take(&root, &root, role, "att-old", &head, false).expect("restore");
    assert_eq!(identity_holds(&root, role, "att-old", None), Ok(true));
    // A live holder is never displaced by a restore: Identity refuses `role-held`.
    register(&root, "att-new", &[]);
    let refusal = identity_take(&root, &root, role, "att-new", &head, false).unwrap_err();
    assert_eq!(refusal.code, "role-held");
    assert_eq!(identity_holds(&root, role, "att-old", None), Ok(true));
}

#[test]
fn the_restore_verb_needs_only_a_registered_session_and_registers_after_done() {
    let identity = Identity::default();
    let took = identity.took.clone();
    let served = serve_with(
        "restore-ok",
        DONE_LINE,
        Ok(false),
        identity,
        &["session restore role"],
        Duration::from_secs(20),
    );
    assert_eq!(
        ask(&served.socket, "session restore role")["result"],
        "done"
    );
    assert_eq!(*took.lock().unwrap(), 1);
}

// ---- binding the agent session: answered by the supervisor, against a real state root --------------

#[test]
fn the_bind_verb_moves_the_role_to_the_agent_session_of_the_connecting_process_records_its_cli_session_and_mailbox_and_later_checks_follow_it(
) {
    let role = "head:secretary-x";
    let root = state_root("bind", true);
    register(&root, "att-bind", &[role]);
    let pid = std::process::id();
    let gate = HeadRef {
        pid,
        start_time: facts::identity_of(ProcId(pid)).unwrap().start_time,
    };
    let dir = fgos_process::test_support::temp_dir().join(format!("fgos-head-req-bind-{pid}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let socket = dir.join("req.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let (r1, r2, r3, r4) = (root.clone(), root.clone(), root.clone(), root.clone());
    let (g1, g2, g3, g4) = (gate.clone(), gate.clone(), gate.clone(), gate.clone());
    let server = HeadRequests::new(Config {
        run_dir: dir.clone(),
        host_bin: "/bin/false".into(),
        request_host_bin: None,
        check_records: std::sync::Arc::new(fgos_run_supervisor::route::NoCheckRecords),
        cwd: dir.clone(),
        worktree: None,
        project_root: dir.clone(),
        env: BTreeMap::new(),
        lock_root: dir.join("locks"),
        persona: "planner".to_string(),
        role: role.to_string(),
        machine_name: "fg-server2".to_string(),
        writes: Vec::new(),
        verb_timeout: Duration::from_secs(5),
        busy_wait: BusyWait::real(),
        holds_role: Box::new(move || identity_holds(&r1, role, "att-bind", Some(&g1))),
        pending_rotation: Box::new(|| Ok(None)),
        registered: Box::new(move || identity_registered(&r2, "att-bind", Some(&g2))),
        take_role: Box::new(move |take| identity_take(&r3, &r3, role, "att-bind", &g3, take)),
        bind_session: Box::new(move |args, peer| {
            identity_bind(&r4, &r4, "att-bind", &g4, args, peer)
        }),
        caller_under_gate: Box::new(|_| unreachable!("no session write in this test")),
        catch_up: Box::new(|_| unreachable!("no session write in this test")),
        path_clean: Box::new(|_, _| unreachable!("no session write in this test")),
        path_oid: Box::new(|_, _| unreachable!("no session write in this test")),
        publish_write: Box::new(|_, _| unreachable!("no session write in this test")),
        save_commit: Box::new(|_, _, _| unreachable!("no session save in this test")),
        log: Box::new(|_| {}),
    });
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let pump = std::thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            server.poll(&listener);
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    let bind = |args: Value| {
        request(
            &socket,
            &json!({"type": "REQUEST", "id": "b1", "verb": BIND_VERB, "args": args}),
        )
    };
    let refused = bind(json!({"source": "FGOS_SESSION_ID", "value": "att-other"}));
    assert_eq!(refused["code"], "session-bind-failed");
    assert_eq!(refused["detail"], "invalid-writer-key");
    assert_eq!(
        bind(json!({"source": "CLAUDE_CODE_SESSION_ID"}))["detail"],
        "bad-args"
    );
    for bad in [
        json!({"source": "CLAUDE_CODE_SESSION_ID", "value": "uuid-bind", "pane": "w1:p1"}),
        json!({"source": "CLAUDE_CODE_SESSION_ID", "value": "uuid-bind", "mailbox": {"name": "x"}}),
    ] {
        assert_eq!(bind(bad.clone())["detail"], "bad-args", "{bad}");
    }
    let done = bind(json!({
        "source": "CLAUDE_CODE_SESSION_ID",
        "value": "uuid-bind",
        "mailbox": {"fgosDir": "/p/.fgos", "name": "p-claude-2b"},
    }));
    stop.store(true, Ordering::SeqCst);
    pump.join().unwrap();
    assert_eq!(done["result"], "done", "{done}");
    assert_eq!(done["data"]["id"], "fg-abc234/uuid-bind");
    let holder = fgos_identity::directory::resolve(
        &root,
        role,
        &facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .unwrap();
    assert_eq!(
        (holder.id.as_str(), holder.cli.as_str()),
        ("fg-abc234/uuid-bind", "claude")
    );
    // The bound entry records its CLI session and the mailbox name the hook sent, so either finds the head.
    let ids = holder
        .ids
        .clone()
        .expect("the bind records identifier groups");
    let cli = ids.cli_session.expect("cliSession");
    assert_eq!(
        (cli.source.as_str(), cli.id.as_str()),
        ("CLAUDE_CODE_SESSION_ID", "uuid-bind")
    );
    assert_eq!(
        ids.mailbox.map(|m| (m.fgos_dir, m.name)),
        Some(("/p/.fgos".to_string(), "p-claude-2b".to_string()))
    );
    let by_mailbox = fgos_identity::directory::resolve(
        &root,
        "p-claude-2b",
        &facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .unwrap();
    assert_eq!(by_mailbox.id, "fg-abc234/uuid-bind");
    // The socket's role check now asks for the bound session; without the gate it is the attempt alone.
    assert_eq!(
        identity_holds(&root, role, "att-bind", Some(&gate)),
        Ok(true)
    );
    assert_eq!(identity_holds(&root, role, "att-bind", None), Ok(false));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_bind_records_the_agent_process_for_a_codex_head_too_so_the_host_can_tell_it_is_still_the_bound_one(
) {
    let root = state_root("bind-codex", true);
    // This test process is the agent, a direct child of the gate (its parent), and the connecting peer.
    let pid = std::process::id();
    let gate_pid = std::os::unix::process::parent_id();
    let gate = HeadRef {
        pid: gate_pid,
        start_time: facts::identity_of(ProcId(gate_pid)).unwrap().start_time,
    };
    let key = WriterKey {
        source: ENV_ORDER[0],
        value: "att-codex",
    };
    fgos_identity::directory::register_writer(
        &root,
        None,
        &key,
        &gate,
        &["head:lead-codex".to_string()],
        false,
        None,
    )
    .unwrap_or_else(|r| panic!("register: {} {}", r.reason, r.detail));
    identity_bind(
        &root,
        &root,
        "att-codex",
        &gate,
        &json!({"source": "CODEX_THREAD_ID", "value": "codex-thread-1"}),
        Some(pid),
    )
    .expect("bind");
    let holder = fgos_identity::directory::resolve(
        &root,
        "head:lead-codex",
        &facts::judge_here,
        None,
        &fgos_identity::directory::NoTerminal,
    )
    .unwrap();
    assert_eq!(holder.cli.as_str(), "codex");
    let cli = holder.ids.unwrap().cli_session.unwrap();
    assert_eq!(cli.pid, Some(pid));
    assert_eq!(
        cli.start_time,
        Some(facts::identity_of(ProcId(pid)).unwrap().start_time)
    );
}

// ---- session write: the supervisor replaces a granted file itself ---------------------------------------

/// A project under the server's cwd: the granted backlog, a sibling, a granted directory, a directory reached through
/// a symlink and a symlink as a granted file.
fn write_project(dir: &Path) {
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::create_dir_all(dir.join("plans/backlog/nested")).unwrap();
    fs::write(dir.join("plans/target.md"), "keep\n").unwrap();
    std::os::unix::fs::symlink("../target.md", dir.join("plans/backlog/p-link.md")).unwrap();
    fs::write(dir.join("docs/backlog.md"), "old\n").unwrap();
    fs::set_permissions(
        dir.join("docs/backlog.md"),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    fs::write(dir.join("docs/other.md"), "keep\n").unwrap();
    std::os::unix::fs::symlink("docs", dir.join("link")).unwrap();
    std::os::unix::fs::symlink("other.md", dir.join("docs/leaf.md")).unwrap();
}

/// One request written by hand, so its frame may be larger than the GO channel's limit the reply keeps.
fn write_request(socket: &Path, args: Value) -> Value {
    let body = serde_json::to_vec(
        &json!({"type": "REQUEST", "id": "w1", "verb": WRITE_VERB, "args": args}),
    )
    .unwrap();
    let mut stream = UnixStream::connect(socket).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .unwrap();
    stream
        .write_all(&(body.len() as u32).to_be_bytes())
        .unwrap();
    stream.write_all(&body).unwrap();
    read_frame(&mut stream).expect("a REPLY frame")
}

#[test]
fn head_write_replaces_a_granted_file_atomically_with_its_mode_in_one_large_frame_and_runs_no_route(
) {
    use std::os::unix::fs::MetadataExt;
    let served = serve(
        "write",
        DONE_LINE,
        Ok(true),
        &[WRITE_VERB],
        Duration::from_secs(5),
    );
    write_project(&served.dir);
    let backlog = served.dir.join("docs/backlog.md");
    let before = fs::metadata(&backlog).unwrap().ino();
    // Larger than a GO frame: the request socket takes a whole file.
    let content = "row\n".repeat(MAX_FRAME_BYTES / 2);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": content}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(
        reply["data"],
        json!({"path": "docs/backlog.md", "bytes": content.len(), "commit": "c0ffee"})
    );
    assert_eq!(fs::read_to_string(&backlog).unwrap(), content);
    let after = fs::metadata(&backlog).unwrap();
    assert_ne!(
        after.ino(),
        before,
        "a new file renamed over the name, never written in place"
    );
    assert_eq!(after.mode() & 0o777, 0o644, "the old file's mode is kept");
    let mut names: Vec<String> = fs::read_dir(served.dir.join("docs"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["backlog.md", "leaf.md", "other.md"],
        "no temp file left"
    );
    assert!(!served.dir.join("argv").exists(), "no route child ran");
    assert_eq!(
        wait_for_log(&served, "done"),
        vec!["head-request w1 session write done -"]
    );
}

fn write_served(name: &str, publish: &Publish) -> Served {
    let served = serve_with(
        name,
        DONE_LINE,
        Ok(true),
        Identity {
            publish: publish.clone(),
            ..Identity::default()
        },
        &[WRITE_VERB],
        Duration::from_secs(5),
    );
    write_project(&served.dir);
    served
}

#[test]
fn head_write_catches_up_then_checks_the_path_is_clean_before_it_writes_and_publishes_the_new_content_after(
) {
    let publish = Publish::default();
    let served = write_served("write-order", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(reply["data"]["commit"], "c0ffee", "{reply}");
    assert_eq!(
        *publish.calls.lock().unwrap(),
        [
            "catch up",
            r#"clean docs/backlog.md "old\n""#,
            r#"publish docs/backlog.md "new\n""#
        ]
    );
}

#[test]
fn head_write_based_on_the_content_the_file_still_has_is_written() {
    let publish = Publish::default();
    let served = write_served("write-base-current", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n", "base": stub_oid("old\n")}),
    );
    assert_eq!(reply["data"]["commit"], "c0ffee", "{reply}");
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "new\n"
    );
}

#[test]
fn head_write_based_on_content_a_newer_commit_replaced_is_refused_and_leaves_the_file_unchanged() {
    let publish = Publish::default();
    let served = write_served("write-base-stale", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n", "base": stub_oid("older\n")}),
    );
    assert_eq!(reply["result"], "refused");
    assert_eq!(reply["code"], "write-base-stale", "{reply}");
    let detail = reply["detail"].as_str().unwrap();
    assert!(
        detail.contains(&stub_oid("old\n")) && detail.contains(&stub_oid("older\n")),
        "names the current and the given id: {detail}"
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
    assert!(!publish
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|call| call.starts_with("publish")));
}

#[test]
fn head_write_with_a_base_that_is_not_a_blob_id_is_refused_as_a_bad_argument_and_writes_nothing() {
    let publish = Publish::default();
    let served = write_served("write-base-malformed", &publish);
    for base in [
        "oid:old",
        "ABCDEF0123456789ABCDEF0123456789ABCDEF01",
        "abc123",
        "",
    ] {
        let reply = write_request(
            &served.socket,
            json!({"path": "docs/backlog.md", "content": "new\n", "base": base}),
        );
        assert_eq!(reply["code"], "bad-args", "{base}: {reply}");
    }
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
}

#[test]
fn head_write_without_a_base_is_refused_when_the_catch_up_changed_the_file_since_the_request_arrived(
) {
    let publish = Publish {
        landed_by_catch_up: Some("newer row\n".to_string()),
        ..Publish::default()
    };
    let served = write_served("write-base-absent-moved", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(reply["code"], "write-base-stale", "{reply}");
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "newer row\n"
    );
}

/// Existing write tests own synchronous refusals; this owns the detached lock wait and its
/// frozen base. A real registry lock gates catch-up; the real Node ticket reader reads the result.
#[test]
fn a_busy_write_answers_a_ticket_and_retries_after_release_without_overwriting_a_changed_base() {
    for stale in [false, true] {
        // The host's `ticket` route (`internal head-relay`), stubbed: it answers the ticket as it stands. How
        // a ticket is read is owned by head_ticket's own tests; this proof is about the write ticket's settling.
        let script = r#"printf '{"result":"done","data":%s}\n' "$(cat "$OUT/.fgos/runtime/head-tickets/secretary-miu/w1.json")""#.to_string();
        let served = serve_config(
            if stale {
                "busy-write-stale"
            } else {
                "busy-write-done"
            },
            &script,
            Ok(true),
            Identity::default(),
            &[],
            Duration::from_secs(30),
            |mut cfg| {
                cfg.env
                    .insert("PATH".into(), std::env::var("PATH").unwrap());
                cfg.catch_up = Box::new(|root| {
                    let mut scope = fgos_holder_lock::LockScope::seeded(vec![]).unwrap();
                    let params = BTreeMap::from([
                        (
                            "fgosDir".into(),
                            root.join(".fgos").to_string_lossy().into_owned(),
                        ),
                        ("ref".into(), "refs%2Fheads%2Fmain".into()),
                    ]);
                    scope
                        .acquire("merge-slot", &params, fgos_holder_lock::Wait::Ms(0))
                        .map(|_| ())
                        .map_err(|e| CatchUpRefusal::Busy {
                            code: "merge-slot-busy".into(),
                            detail: e.to_string(),
                        })
                });
                cfg
            },
        );
        fs::create_dir_all(served.dir.join("docs")).unwrap();
        fs::write(served.dir.join("docs/backlog.md"), "old\n").unwrap();
        let mut holder = fgos_holder_lock::LockScope::seeded(vec![]).unwrap();
        let params = BTreeMap::from([
            (
                "fgosDir".into(),
                served.dir.join(".fgos").to_string_lossy().into_owned(),
            ),
            ("ref".into(), "refs%2Fheads%2Fmain".into()),
        ]);
        holder
            .acquire("merge-slot", &params, fgos_holder_lock::Wait::Ms(0))
            .unwrap();
        let reply = request(
            &served.socket,
            &json!({"type":"REQUEST", "id":"w1", "verb":WRITE_VERB,
            "args":{"path":"docs/backlog.md", "content":"new\n"}}),
        );
        assert_eq!(
            reply["data"],
            json!({"ticket":"w1", "state":"running", "code":"lock-busy"}),
            "{reply}"
        );
        assert_eq!(
            fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
            "old\n"
        );
        let running: Value = serde_json::from_str(
            &fs::read_to_string(
                served
                    .dir
                    .join(".fgos/runtime/head-tickets/secretary-miu/w1.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(running["state"], "running");
        assert_eq!(running["code"], "lock-busy");
        assert!(running["message"].as_str().unwrap().contains("merge-slot"));
        let available = request(
            &served.socket,
            &json!({"type":"REQUEST", "id":"can1", "verb":"can-i", "args":{"argv":["questions"]}}),
        );
        assert_eq!(available["result"], "done", "{available}");
        if stale {
            fs::write(served.dir.join("docs/backlog.md"), "newer\n").unwrap();
        }
        drop(holder);
        let ticket = settled_ticket(
            &served
                .dir
                .join(".fgos/runtime/head-tickets/secretary-miu/w1.json"),
        );
        let read = request(
            &served.socket,
            &json!({"type":"REQUEST", "id":"read2", "verb":"ticket", "args":{"id":"w1"}}),
        );
        if stale {
            assert_eq!(ticket["code"], "write-base-stale", "{ticket}");
            assert_eq!(read["data"]["state"], "failed", "{read}");
            assert_eq!(
                fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
                "newer\n"
            );
        } else {
            assert_eq!(ticket["state"], "done", "{ticket}");
            assert_eq!(read["data"]["result"]["commit"], "c0ffee", "{read}");
            assert_eq!(
                fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
                "new\n"
            );
        }
    }
}

/// A holder that never goes away: with the clock and the ceiling passed in, the ticket settles `failed` with
/// `lock-busy` and the last holder, and the pauses between attempts follow the doubling schedule up to the cap
/// and are cut to what is left of the ceiling. Owns the backoff schedule and the expiry.
#[test]
fn a_busy_write_that_never_frees_settles_failed_with_the_last_holder_after_the_backed_off_schedule()
{
    let pauses = Arc::new(Mutex::new(Vec::<Duration>::new()));
    let attempts = Arc::new(Mutex::new(0u32));
    let served = serve_config(
        "busy-expiry",
        DONE_LINE,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(10),
        |mut cfg| {
            let base = Instant::now();
            let elapsed = Arc::new(Mutex::new(Duration::ZERO));
            let (now_elapsed, sleep_elapsed, sleep_pauses) =
                (elapsed.clone(), elapsed, pauses.clone());
            cfg.busy_wait = BusyWait {
                ceiling: Duration::from_secs(10),
                first_pause: Duration::from_millis(500),
                max_pause: Duration::from_secs(4),
                now: Box::new(move || base + *now_elapsed.lock().unwrap()),
                sleep: Box::new(move |pause| {
                    sleep_pauses.lock().unwrap().push(pause);
                    *sleep_elapsed.lock().unwrap() += pause;
                }),
            };
            let counted = attempts.clone();
            cfg.catch_up = Box::new(move |_| {
                let mut n = counted.lock().unwrap();
                *n += 1;
                Err(CatchUpRefusal::Busy {
                    code: "merge-slot-busy".into(),
                    detail: format!("held by attempt {n}"),
                })
            });
            cfg
        },
    );
    fs::create_dir_all(served.dir.join("docs")).unwrap();
    fs::write(served.dir.join("docs/backlog.md"), "old\n").unwrap();
    let reply = request(
        &served.socket,
        &json!({"type":"REQUEST", "id":"x1", "verb":WRITE_VERB,
        "args":{"path":"docs/backlog.md", "content":"new\n"}}),
    );
    assert_eq!(
        reply["data"],
        json!({"ticket":"x1", "state":"running", "code":"lock-busy"}),
        "{reply}"
    );
    let ticket = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/x1.json"),
    );
    assert_eq!(ticket["state"], "failed", "{ticket}");
    assert_eq!(ticket["code"], "lock-busy", "{ticket}");
    assert!(
        ticket["message"]
            .as_str()
            .unwrap()
            .contains("held by attempt 5"),
        "{ticket}"
    );
    assert_eq!(*attempts.lock().unwrap(), 5);
    let ms: Vec<u128> = pauses
        .lock()
        .unwrap()
        .iter()
        .map(Duration::as_millis)
        .collect();
    assert_eq!(ms, [500, 1000, 2000, 4000, 2500]);
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
}

/// The detached retry runs where nothing catches it: a panic inside it (a port, the loop) must still settle the
/// ticket, or the head reads `running` for good and waits on a wait that ended. `catch_up` is a `Config` port, so
/// the panic goes where a real port's own bug would: the first attempt refuses busy (which is what opens the
/// ticket), and every attempt the retry makes panics.
#[test]
fn a_retry_that_panics_settles_its_ticket_failed() {
    // An atomic, not a mutex: the panic inside the port must not poison the count the assertion reads.
    let attempts = Arc::new(AtomicU32::new(0));
    let seen = attempts.clone();
    let served = serve_config(
        "busy-panic",
        DONE_LINE,
        Ok(true),
        Identity::default(),
        &[],
        Duration::from_secs(10),
        move |mut cfg| {
            cfg.catch_up = Box::new(move |_| {
                if seen.fetch_add(1, Ordering::SeqCst) == 0 {
                    return Err(CatchUpRefusal::Busy {
                        code: "merge-slot-busy".into(),
                        detail: "held by another head".into(),
                    });
                }
                panic!("the catch-up port lost its state");
            });
            cfg
        },
    );
    fs::create_dir_all(served.dir.join("docs")).unwrap();
    fs::write(served.dir.join("docs/backlog.md"), "old\n").unwrap();
    let reply = request(
        &served.socket,
        &json!({"type":"REQUEST", "id":"p1", "verb":WRITE_VERB,
        "args":{"path":"docs/backlog.md", "content":"new\n"}}),
    );
    assert_eq!(
        reply["data"],
        json!({"ticket":"p1", "state":"running", "code":"lock-busy"}),
        "{reply}"
    );
    let ticket = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/secretary-miu/p1.json"),
    );
    assert_eq!(ticket["state"], "failed", "{ticket}");
    assert_eq!(ticket["code"], "verb-failed", "{ticket}");
    assert!(
        ticket["message"]
            .as_str()
            .unwrap()
            .contains("the catch-up port lost its state"),
        "{ticket}"
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n",
        "nothing was written"
    );
    assert!(
        attempts.load(Ordering::SeqCst) >= 2,
        "the panic happened inside the retry, not the first attempt"
    );
}

#[test]
fn head_write_of_a_path_with_an_uncommitted_change_is_refused_and_writes_and_publishes_nothing() {
    let publish = Publish {
        clean: Ok(false),
        ..Publish::default()
    };
    let served = write_served("write-dirty", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(reply["result"], "refused");
    assert_eq!(reply["code"], "write-path-dirty", "{reply}");
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
    assert_eq!(
        publish.calls.lock().unwrap().len(),
        2,
        "only the catch-up and the clean check ran"
    );
}

#[test]
fn head_write_whose_catch_up_is_refused_is_refused_by_name_before_the_clean_check_and_writes_nothing(
) {
    for (caught_up, code, detail) in [
        (
            CatchUpRefusal::BranchAhead(
                "local trunk at a has commits the remote tip b lacks".into(),
            ),
            "write-branch-ahead",
            "local trunk at a has commits the remote tip b lacks",
        ),
        (
            CatchUpRefusal::Refused(refusal("main-checkout-catch-up-refused", "dirty")),
            "write-catch-up-refused",
            "main-checkout-catch-up-refused: dirty",
        ),
    ] {
        let publish = Publish {
            caught_up: Err(caught_up),
            ..Publish::default()
        };
        let served = write_served(code, &publish);
        let reply = write_request(
            &served.socket,
            json!({"path": "docs/backlog.md", "content": "new\n"}),
        );
        assert_eq!(reply["result"], "refused", "{reply}");
        assert_eq!(reply["code"], code, "{reply}");
        assert_eq!(reply["detail"], detail, "{reply}");
        assert_eq!(
            fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
            "old\n"
        );
        assert_eq!(*publish.calls.lock().unwrap(), ["catch up"]);
    }
}

#[test]
fn head_write_whose_path_state_cannot_be_read_is_refused_by_name_and_writes_nothing() {
    let publish = Publish {
        clean: Err(refusal("write-status-unreadable", "git failed")),
        ..Publish::default()
    };
    let served = write_served("write-unreadable", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(reply["code"], "write-path-unreadable", "{reply}");
    assert_eq!(reply["detail"], "write-status-unreadable: git failed");
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
}

#[test]
fn head_write_whose_publish_is_refused_replies_with_the_refusal_by_name_and_puts_the_file_back() {
    let publish = Publish {
        commit: Err(refusal("land-remote-diverged", "remote moved")),
        ..Publish::default()
    };
    let served = write_served("write-unpublished", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(
        reply["data"],
        json!({"path": "docs/backlog.md", "bytes": 4,
               "publish": {"refusal": "land-remote-diverged", "detail": "remote moved"}})
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
}

#[test]
fn head_write_refuses_a_path_the_grant_does_not_name_exactly_a_climbing_path_and_any_symlink_on_the_way(
) {
    let served = serve(
        "write-refused",
        DONE_LINE,
        Ok(true),
        &[WRITE_VERB],
        Duration::from_secs(5),
    );
    write_project(&served.dir);
    let ask = |path: &str| {
        write_request(&served.socket, json!({"path": path, "content": "x"}))["code"]
            .as_str()
            .unwrap_or("done")
            .to_string()
    };
    for (path, code) in [
        ("docs/other.md", "path-not-granted"),
        ("docs/backlog.md/", "path-invalid"),
        ("docs/../docs/backlog.md", "path-invalid"),
        ("./docs/backlog.md", "path-invalid"),
        ("/etc/passwd", "path-invalid"),
        ("link/backlog.md", "path-symlink"),
        ("docs/leaf.md", "path-symlink"),
        ("plans", "not-a-file"),
        ("docs/missing.md", "not-a-file"),
    ] {
        assert_eq!(ask(path), code, "{path}");
    }
    assert_eq!(
        write_request(&served.socket, json!({"path": "docs/backlog.md"}))["code"],
        "bad-args"
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/other.md")).unwrap(),
        "keep\n"
    );
    assert!(!served.dir.join("docs/missing.md").exists());
}

#[test]
fn head_write_under_a_directory_grant_creates_a_new_plain_file_atomically_with_a_fresh_mode_and_publishes_it(
) {
    use std::os::unix::fs::MetadataExt;
    let publish = Publish::default();
    let served = write_served("write-create", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "plans/backlog/p-new-item.md", "content": "item\n"}),
    );
    assert_eq!(
        reply["data"],
        json!({"path": "plans/backlog/p-new-item.md", "bytes": 5, "commit": "c0ffee"}),
        "{reply}"
    );
    let created = served.dir.join("plans/backlog/p-new-item.md");
    assert_eq!(fs::read_to_string(&created).unwrap(), "item\n");
    assert_eq!(fs::metadata(&created).unwrap().mode() & 0o777, 0o644);
    let mut names: Vec<String> = fs::read_dir(served.dir.join("plans/backlog"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["nested", "p-link.md", "p-new-item.md"],
        "no temp file left"
    );
    assert_eq!(
        *publish.calls.lock().unwrap(),
        [
            "catch up",
            r#"clean plans/backlog/p-new-item.md """#,
            r#"publish plans/backlog/p-new-item.md "item\n""#
        ]
    );
    // The same name again replaces the file it created, keeping its mode.
    let again = write_request(
        &served.socket,
        json!({"path": "plans/backlog/p-new-item.md", "content": "item 2\n"}),
    );
    assert_eq!(again["result"], "done", "{again}");
    assert_eq!(fs::read_to_string(&created).unwrap(), "item 2\n");
}

#[test]
fn head_write_under_a_directory_grant_refuses_a_nested_path_a_climbing_path_and_a_symlink_and_writes_nothing(
) {
    let served = serve(
        "write-create-refused",
        DONE_LINE,
        Ok(true),
        &[WRITE_VERB],
        Duration::from_secs(5),
    );
    write_project(&served.dir);
    let ask = |path: &str| {
        write_request(&served.socket, json!({"path": path, "content": "x"}))["code"]
            .as_str()
            .unwrap_or("done")
            .to_string()
    };
    for (path, code) in [
        ("plans/backlog/nested/p-deep.md", "path-not-granted"),
        ("plans/backlog/nested/", "path-invalid"),
        ("plans/backlog/../p-up.md", "path-invalid"),
        ("plans/p-sibling.md", "path-not-granted"),
        ("plans/backlog", "path-not-granted"),
        ("plans/backlog/p-link.md", "path-symlink"),
        ("link/p-new.md", "path-symlink"),
    ] {
        assert_eq!(ask(path), code, "{path}");
    }
    assert_eq!(
        fs::read_to_string(served.dir.join("plans/target.md")).unwrap(),
        "keep\n"
    );
    assert!(!served.dir.join("plans/backlog/nested/p-deep.md").exists());
    assert!(!served.dir.join("plans/p-up.md").exists());
    assert!(!served.dir.join("docs/p-new.md").exists());
}

#[test]
fn head_write_refuses_a_base_for_a_file_that_does_not_exist_yet_and_takes_back_a_created_file_the_publisher_judged_invalid(
) {
    let publish = Publish::default();
    let served = write_served("write-create-base", &publish);
    let path = "plans/backlog/p-based.md";
    let reply = write_request(
        &served.socket,
        json!({"path": path, "content": "x\n", "base": stub_oid("old\n")}),
    );
    assert_eq!(reply["code"], "write-base-stale", "{reply}");
    assert!(!served.dir.join(path).exists());
    assert!(
        publish.calls.lock().unwrap().is_empty(),
        "nothing was asked of the publisher"
    );

    let invalid = Publish {
        commit: Err(PublishRefusal {
            code: "write-item-invalid".into(),
            detail: "no frontmatter".into(),
        }),
        ..Publish::default()
    };
    let served = write_served("write-create-invalid", &invalid);
    let reply = write_request(&served.socket, json!({"path": path, "content": "x\n"}));
    assert_eq!(
        reply["data"]["publish"]["refusal"], "write-item-invalid",
        "{reply}"
    );
    assert!(
        !served.dir.join(path).exists(),
        "a refused new file is not left behind"
    );
}

#[test]
fn head_write_whose_publish_is_refused_busy_puts_the_file_back_so_the_next_write_is_not_dirty() {
    let busy = Publish {
        commit: Err(PublishRefusal {
            code: "merge-slot-busy".into(),
            detail: "held".into(),
        }),
        ..Publish::default()
    };
    let served = write_served("write-publish-busy", &busy);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(
        reply["data"]["publish"]["refusal"], "merge-slot-busy",
        "{reply}"
    );
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n",
        "a publish refused before committing leaves the file as it was"
    );
}

#[test]
fn head_write_whose_publish_is_refused_for_a_recovery_code_puts_an_existing_file_back_byte_identical(
) {
    let refused = Publish {
        commit: Err(PublishRefusal {
            code: "resource-recovery-required".into(),
            detail: "run fgos recover".into(),
        }),
        ..Publish::default()
    };
    let served = write_served("write-publish-recovery", &refused);
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(
        reply["data"]["publish"]["refusal"], "resource-recovery-required",
        "{reply}"
    );
    assert_eq!(
        fs::read(served.dir.join("docs/backlog.md")).unwrap(),
        b"old\n",
        "the refusal leaves the file byte-identical"
    );
}

#[test]
fn head_write_whose_publish_is_refused_after_head_already_holds_the_written_bytes_leaves_the_file_as_written(
) {
    let refused = Publish {
        commit: Err(refusal(
            "land-remote-diverged",
            "push failed after the commit",
        )),
        ..Publish::default()
    };
    let served = write_served("write-publish-after-commit", &refused);
    // The checkout's HEAD holds "new\n" at the path, as it does once the write's commit sits on local main.
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .current_dir(&served.dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q"]);
    fs::write(served.dir.join("docs/backlog.md"), "new\n").unwrap();
    git(&["add", "docs/backlog.md"]);
    git(&["commit", "-q", "-m", "committed write"]);
    fs::write(served.dir.join("docs/backlog.md"), "old\n").unwrap();
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "new\n"}),
    );
    assert_eq!(
        reply["data"]["publish"]["refusal"], "land-remote-diverged",
        "{reply}"
    );
    assert_eq!(
        fs::read(served.dir.join("docs/backlog.md")).unwrap(),
        b"new\n",
        "a file HEAD already holds is not reverted"
    );
}

#[test]
fn a_window_question_ref_has_the_form_the_questions_door_accepts_without_a_run_directory() {
    // fgos-questions' refcheck accepts `case:head-window-<id>` with no run directory (its store_usecases test feeds
    // that exact form to the ref check); this pins the minted form to it.
    assert_eq!(
        fgos_run_supervisor::head_request::window_ref("c-12-34"),
        "case:head-window-c-12-34"
    );
}

#[test]
fn head_write_refused_busy_leaves_a_file_another_writer_changed_during_the_wait() {
    for (name, path, existing) in [
        ("write-busy-edit-existing", "docs/backlog.md", true),
        ("write-busy-edit-created", "plans/backlog/p-busy.md", false),
    ] {
        let busy = Publish {
            commit: Err(PublishRefusal {
                code: "merge-slot-busy".into(),
                detail: "held".into(),
            }),
            edited_during_publish: Some("concurrent\n".into()),
            ..Publish::default()
        };
        let served = write_served(name, &busy);
        let reply = write_request(&served.socket, json!({"path": path, "content": "new\n"}));
        assert_eq!(
            reply["data"]["publish"]["refusal"], "merge-slot-busy",
            "existing={existing}: {reply}"
        );
        assert_eq!(
            fs::read_to_string(served.dir.join(path)).unwrap(),
            "concurrent\n",
            "existing={existing}: the other writer's edit survives the busy refusal"
        );
    }
}

#[test]
fn head_write_refuses_a_file_that_appears_under_a_directory_grant_while_the_write_waited() {
    let publish = Publish {
        landed_by_catch_up_at: Some(("plans/backlog/p-race.md".into(), "theirs\n".into())),
        ..Publish::default()
    };
    let served = write_served("write-create-race", &publish);
    let reply = write_request(
        &served.socket,
        json!({"path": "plans/backlog/p-race.md", "content": "mine\n"}),
    );
    assert_eq!(reply["code"], "write-base-stale", "{reply}");
    assert_eq!(
        fs::read_to_string(served.dir.join("plans/backlog/p-race.md")).unwrap(),
        "theirs\n"
    );
}

#[test]
fn head_write_needs_the_role_and_the_verb_in_the_grant_before_any_file_is_touched() {
    // A secretary holds `session write`; a coach's rows do not name it.
    for (holds, persona, code) in [
        (Ok(false), "secretary", "role-not-held"),
        (Ok(true), "coach", "verb-not-granted"),
    ] {
        let served = serve_config(
            "write-gate",
            DONE_LINE,
            holds,
            Identity::default(),
            &[],
            Duration::from_secs(5),
            |mut cfg| {
                cfg.persona = persona.to_string();
                cfg
            },
        );
        write_project(&served.dir);
        let reply = write_request(
            &served.socket,
            json!({"path": "docs/backlog.md", "content": "x"}),
        );
        assert_eq!(reply["code"], code);
        assert_eq!(
            fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
            "old\n"
        );
    }
}

#[test]
fn head_write_from_a_process_outside_the_gate_tree_is_refused_and_writes_nothing() {
    let mut outside = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let identity = Identity {
        gate: head_of(outside.id()),
        ..Identity::default()
    };
    let served = serve_with(
        "write-outside",
        DONE_LINE,
        Ok(true),
        identity,
        &[WRITE_VERB],
        Duration::from_secs(5),
    );
    write_project(&served.dir);
    // The test process holds the role (stubbed) but is not the gate nor one of its descendants.
    let reply = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "content": "x"}),
    );
    let _ = outside.kill();
    let _ = outside.wait();
    assert_eq!(reply["code"], "caller-not-under-gate", "{reply}");
    assert_eq!(reply["detail"], "caller-not-under-head");
    assert_eq!(
        fs::read_to_string(served.dir.join("docs/backlog.md")).unwrap(),
        "old\n"
    );
}

// ---- session save: the supervisor commits named paths of the head's linked worktree ----------------------

const SAVE_VERB: &str = "session save";

/// A server for a shaper whose cwd is a linked worktree (its `.git` is a file) granted `docs/backlog.md` and the
/// directory `plans/discussions` (the shaper's real grant), at any depth.
fn save_served(name: &str, publish: &Publish, linked: bool) -> Served {
    let served = serve_config(
        name,
        DONE_LINE,
        Ok(true),
        Identity {
            publish: publish.clone(),
            ..Identity::default()
        },
        &[SAVE_VERB],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "shaper".into();
            cfg.role = "head:shaper-x".into();
            cfg.writes = vec!["docs/backlog.md".into(), "plans/discussions".into()];
            cfg
        },
    );
    if linked {
        fs::write(served.dir.join(".git"), "gitdir: /elsewhere/worktrees/w\n").unwrap();
    } else {
        fs::create_dir(served.dir.join(".git")).unwrap();
    }
    served
}

fn save_request(served: &Served, args: Value) -> Value {
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "s1", "verb": SAVE_VERB, "args": args}),
    )
}

#[test]
fn head_save_commits_exactly_the_named_granted_paths_through_the_port_and_replies_the_commit() {
    let publish = Publish::default();
    let served = save_served("save-ok", &publish, true);
    let reply = save_request(
        &served,
        json!({"paths": ["docs/backlog.md", "plans/discussions/topic/DISCUSSION.md"], "message": "docs: save"}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    assert_eq!(
        reply["data"],
        json!({"commit": "c0ffee", "paths": ["docs/backlog.md", "plans/discussions/topic/DISCUSSION.md"]})
    );
    assert_eq!(
        *publish.calls.lock().unwrap(),
        [r#"save ["docs/backlog.md", "plans/discussions/topic/DISCUSSION.md"] "docs: save""#],
        "no catch-up, clean check or publish: a save fetches and pushes nothing"
    );
    assert!(!served.dir.join("argv").exists(), "no route child ran");
}

#[test]
fn head_save_in_the_main_checkout_is_refused_before_the_grant_is_read_and_commits_nothing() {
    let publish = Publish::default();
    let served = save_served("save-main", &publish, false);
    // The path is also outside the grant: the checkout refusal comes first.
    let reply = save_request(&served, json!({"paths": ["docs/other.md"], "message": "m"}));
    assert_eq!(reply["code"], "save-needs-linked-worktree", "{reply}");
    assert!(publish.calls.lock().unwrap().is_empty());
}

#[test]
fn head_save_of_a_path_outside_the_grant_is_refused_and_commits_nothing() {
    let publish = Publish::default();
    let served = save_served("save-grant", &publish, true);
    for path in ["docs/other.md", "plans/discussions-x/a.md"] {
        let reply = save_request(
            &served,
            json!({"paths": ["docs/backlog.md", path], "message": "m"}),
        );
        assert_eq!(reply["code"], "path-outside-grant", "{path}: {reply}");
        assert_eq!(reply["detail"], path);
    }
    assert!(publish.calls.lock().unwrap().is_empty());
}

#[test]
fn head_save_of_a_granted_worktree_commits_there_anything_but_its_project_files() {
    let publish = Publish::default();
    let tree =
        fgos_process::test_support::temp_dir().join(format!("save-tree-{}", std::process::id()));
    fs::create_dir_all(&tree).unwrap();
    fs::write(tree.join(".git"), "gitdir: /elsewhere/worktrees/plan\n").unwrap();
    let granted = tree.clone();
    let served = serve_config(
        "save-worktree",
        DONE_LINE,
        Ok(true),
        Identity {
            publish: publish.clone(),
            ..Identity::default()
        },
        &[SAVE_VERB],
        Duration::from_secs(5),
        move |mut cfg| {
            cfg.persona = "lead".into();
            cfg.writes = vec!["plans/d".into()];
            cfg.worktree = Some(granted);
            cfg
        },
    );
    let reply = save_request(&served, json!({"paths": ["src/a.rs"], "message": "m"}));
    assert_eq!(reply["result"], "done", "{reply}");
    let reply = save_request(
        &served,
        json!({"paths": [".fgos/config.yaml"], "message": "m"}),
    );
    assert_eq!(reply["code"], "path-outside-grant", "{reply}");
    let _ = fs::remove_dir_all(&tree);
}

#[test]
fn a_save_refused_for_a_shapers_open_conflict_names_the_files_and_raises_no_help_event() {
    let served = serve_config(
        "save-conflict",
        RECORDING_HOST,
        Ok(true),
        Identity::default(),
        &[SAVE_VERB],
        Duration::from_secs(10),
        |mut cfg| {
            cfg.persona = "shaper".into();
            cfg.role = "head:shaper-x".into();
            cfg.writes = vec!["plans/discussions".into()];
            cfg.save_commit = Box::new(|_, _, _| {
                Err(refusal(
                    "save-conflict-open",
                    "plans/discussions/d/DISCUSSION.md",
                ))
            });
            cfg
        },
    );
    fs::write(served.dir.join(".git"), "gitdir: /elsewhere/worktrees/w\n").unwrap();
    let reply = save_request(
        &served,
        json!({"paths": ["plans/discussions/d/DISCUSSION.md"], "message": "m"}),
    );
    assert_eq!(reply["code"], "save-conflict-open", "{reply}");
    assert_eq!(reply["detail"], "plans/discussions/d/DISCUSSION.md");
    // A later refused door is raised: by then an earlier raise would be in the same record.
    let refused = request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "w1", "verb": "release run", "args": {}}),
    );
    assert_eq!(refused["code"], "verb-not-granted", "{refused}");
    let calls = calls_after(&served, "supervisor raise");
    assert_eq!(calls.matches("ARGV supervisor raise").count(), 1, "{calls}");
    assert!(!calls.contains("save-conflict-open"), "{calls}");
}

#[test]
fn head_save_that_changes_nothing_is_refused_save_nothing_to_commit() {
    let publish = Publish {
        commit: Err(refusal(
            "save-nothing-to-commit",
            "docs/backlog.md has no change",
        )),
        ..Publish::default()
    };
    let served = save_served("save-noop", &publish, true);
    let reply = save_request(
        &served,
        json!({"paths": ["docs/backlog.md"], "message": "m"}),
    );
    assert_eq!(reply["code"], "save-nothing-to-commit", "{reply}");
}

#[test]
fn a_save_that_committed_the_merge_and_not_the_paths_is_not_answered_save_failed() {
    let publish = Publish {
        commit: Err(refusal(
            "save-paths-not-committed",
            "the merge is committed as abc",
        )),
        ..Publish::default()
    };
    let served = save_served("save-partial", &publish, true);
    let reply = save_request(
        &served,
        json!({"paths": ["docs/backlog.md"], "message": "m"}),
    );
    assert_eq!(reply["code"], "save-paths-not-committed", "{reply}");
    assert_eq!(reply["detail"], "the merge is committed as abc");
}

#[test]
fn head_save_with_malformed_args_is_a_bad_argument_and_a_non_shaper_never_reaches_it() {
    let publish = Publish::default();
    let served = save_served("save-bad", &publish, true);
    for args in [
        json!({"paths": [], "message": "m"}),
        json!({"paths": ["docs/backlog.md"], "message": ""}),
        json!({"paths": ["docs/backlog.md"]}),
        json!({"paths": ["docs/backlog.md", 3], "message": "m"}),
        json!({"paths": ["docs/backlog.md"], "message": "m", "extra": 1}),
    ] {
        let reply = save_request(&served, args.clone());
        assert_eq!(reply["code"], "bad-args", "{args}: {reply}");
    }
    let reply = save_request(&served, json!({"paths": ["../x"], "message": "m"}));
    assert_eq!(reply["code"], "path-invalid", "{reply}");
    assert!(publish.calls.lock().unwrap().is_empty());

    let secretary = serve(
        "save-secretary",
        DONE_LINE,
        Ok(true),
        &[SAVE_VERB],
        Duration::from_secs(5),
    );
    let reply = save_request(
        &secretary,
        json!({"paths": ["docs/backlog.md"], "message": "m"}),
    );
    assert_eq!(reply["code"], "verb-not-granted", "{reply}");
}

#[test]
fn head_save_from_a_process_outside_the_gate_tree_is_refused_and_commits_nothing() {
    let mut outside = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let publish = Publish::default();
    let served = serve_config(
        "save-outside",
        DONE_LINE,
        Ok(true),
        Identity {
            gate: head_of(outside.id()),
            publish: publish.clone(),
            ..Identity::default()
        },
        &[SAVE_VERB],
        Duration::from_secs(5),
        |mut cfg| {
            cfg.persona = "shaper".into();
            cfg.writes = vec!["docs/backlog.md".into()];
            cfg
        },
    );
    fs::write(served.dir.join(".git"), "gitdir: /elsewhere\n").unwrap();
    let reply = save_request(
        &served,
        json!({"paths": ["docs/backlog.md"], "message": "m"}),
    );
    let _ = outside.kill();
    let _ = outside.wait();
    assert_eq!(reply["code"], "caller-not-under-gate", "{reply}");
    assert!(publish.calls.lock().unwrap().is_empty());
}

#[test]
fn a_frame_of_too_many_or_too_deep_values_or_a_large_frame_that_is_not_head_write_is_bad_frame() {
    let served = granted("bounded", DONE_LINE);
    let many = json!({"type": "REQUEST", "id": "r1", "verb": "session start",
        "args": {"persona": "planner", "name": "x", "pad": vec![0; MAX_REQUEST_VALUES]}});
    assert!(serde_json::to_vec(&many).unwrap().len() < MAX_FRAME_BYTES);
    assert_eq!(request(&served.socket, &many)["code"], "bad-frame");
    let mut deep = json!("leaf");
    for _ in 0..8 {
        deep = json!([deep]);
    }
    let deep =
        json!({"type": "REQUEST", "id": "r1", "verb": "session start", "args": {"persona": deep}});
    assert_eq!(request(&served.socket, &deep)["code"], "bad-frame");
    // Just under the limits is read.
    let fits = json!({"type": "REQUEST", "id": "r1", "verb": "session start",
        "args": {"persona": "planner", "name": "x", "pad": vec![0; MAX_REQUEST_VALUES - 10]}});
    assert_eq!(request(&served.socket, &fits)["result"], "done");
    // Numbers count as one value even when serde_json represents them as private maps.
    // These frames hold eight container/string values before the array's numeric elements.
    for number in [json!(0), json!(0.33)] {
        let mut frame = json!({"type": "REQUEST", "id": "r1", "verb": "session start",
            "args": {"persona": "planner", "name": "x", "pad": vec![number.clone(); MAX_REQUEST_VALUES - 8]}});
        assert_eq!(request(&served.socket, &frame)["result"], "done");
        frame["args"]["pad"]
            .as_array_mut()
            .unwrap()
            .push(number.clone());
        assert_eq!(request(&served.socket, &frame)["code"], "bad-frame");
        // A scalar at depth seven fits; at depth eight it is refused, regardless of its representation.
        let mut leaf = number;
        for _ in 0..5 {
            leaf = json!([leaf]);
        }
        frame["args"] = json!({"pad": leaf});
        assert_eq!(request(&served.socket, &frame)["result"], "done");
        frame["args"]["pad"] = json!([frame["args"]["pad"]]);
        assert_eq!(request(&served.socket, &frame)["code"], "bad-frame");
    }
    // Only a session write may be larger than a GO frame.
    let big = json!({"type": "REQUEST", "id": "r1", "verb": "session start",
        "args": {"persona": "p".repeat(MAX_FRAME_BYTES), "name": "x"}});
    let body = serde_json::to_vec(&big).unwrap();
    let mut stream = UnixStream::connect(&served.socket).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .unwrap();
    stream
        .write_all(&(body.len() as u32).to_be_bytes())
        .unwrap();
    stream.write_all(&body).unwrap();
    assert_eq!(read_frame(&mut stream).unwrap()["code"], "bad-frame");
}

#[test]
fn a_second_large_request_is_busy_before_its_body_is_read() {
    let served = granted("large-busy", DONE_LINE);
    // The first large request announces its length and stalls with its body unread.
    let mut first = UnixStream::connect(&served.socket).unwrap();
    first
        .write_all(&((MAX_FRAME_BYTES * 2) as u32).to_be_bytes())
        .unwrap();
    first.write_all(b"{").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let mut second = UnixStream::connect(&served.socket).unwrap();
    second
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    second
        .write_all(&((MAX_FRAME_BYTES * 2) as u32).to_be_bytes())
        .unwrap();
    let reply = read_frame(&mut second).expect("an answer before any body byte was sent");
    assert_eq!(
        (reply["result"].as_str(), reply["code"].as_str()),
        (Some("refused"), Some("busy"))
    );
    // A small request is not held by the large slot.
    assert_eq!(ask(&served.socket, "session start")["result"], "done");
    drop(first);
}

// ---- a rotation successor waits for its role --------------------------------------------------------------

/// Registers `writer_id` as generation `gen` of head `planner-x`, holding `roles`.
fn register_head(root: &Path, writer_id: &str, gen: u64, roles: &[&str]) {
    let pid = std::process::id();
    let head = HeadRef {
        pid,
        start_time: facts::identity_of(ProcId(pid)).unwrap().start_time,
    };
    let key = WriterKey {
        source: ENV_ORDER[0],
        value: writer_id,
    };
    let ids = fgos_identity::directory::Ids {
        head: Some(fgos_identity::directory::HeadIds {
            persona: "planner".into(),
            name: "x".into(),
            gen,
        }),
        ..Default::default()
    };
    let roles: Vec<String> = roles.iter().map(|r| r.to_string()).collect();
    fgos_identity::directory::register_writer(root, None, &key, &head, &roles, false, Some(&ids))
        .unwrap_or_else(|r| panic!("register {writer_id}: {} {}", r.reason, r.detail));
}

#[test]
fn a_successor_whose_role_is_still_held_by_its_live_predecessor_is_pending_rotation_until_the_role_moves(
) {
    let role = "head:planner-x";
    let root = state_root("pending-rotation", true);
    register_head(&root, "att-old", 1, &[role]);
    register_head(&root, "att-new", 2, &[]);
    let own = |gen| fgos_identity::directory::HeadIds {
        persona: "planner".into(),
        name: "x".into(),
        gen,
    };
    assert_eq!(identity_holds(&root, role, "att-new", None), Ok(false));
    let pending = identity_pending_rotation(&root, role, Some(&own(2))).unwrap();
    assert!(
        pending
            .as_deref()
            .is_some_and(|d| d.contains("planner-x generation 1")),
        "{pending:?}"
    );
    // The predecessor itself, another head's attempt and an attempt that names no head are never pending.
    assert_eq!(
        identity_pending_rotation(&root, role, Some(&own(1))),
        Ok(None)
    );
    assert_eq!(identity_pending_rotation(&root, role, None), Ok(None));
    let other = fgos_identity::directory::HeadIds {
        persona: "planner".into(),
        name: "y".into(),
        gen: 2,
    };
    assert_eq!(
        identity_pending_rotation(&root, role, Some(&other)),
        Ok(None)
    );
    // After the move the successor holds the role and nothing is pending.
    let pid = std::process::id();
    let gate = HeadRef {
        pid,
        start_time: facts::identity_of(ProcId(pid)).unwrap().start_time,
    };
    identity_take(&root, &root, role, "att-new", &gate, true).expect("take");
    assert_eq!(identity_holds(&root, role, "att-new", None), Ok(true));
    assert_eq!(
        identity_pending_rotation(&root, role, Some(&own(2))),
        Ok(None)
    );
}

#[test]
fn a_role_gated_verb_from_a_pending_successor_is_refused_role_pending_rotation_not_role_not_held() {
    let identity = Identity {
        pending: Some("planner-x generation 1 still holds the role".into()),
        ..Identity::default()
    };
    let served = serve_with(
        "pending-rotation-route",
        DONE_LINE,
        Ok(false),
        identity,
        &["session start"],
        Duration::from_secs(5),
    );
    let reply = ask(&served.socket, "session start");
    assert_eq!(reply["code"], "role-pending-rotation");
    assert_eq!(
        reply["detail"],
        "planner-x generation 1 still holds the role"
    );
    assert!(!served.dir.join("argv").exists(), "no route child ran");
}

fn serve_pending(name: &str, pending: Option<&str>, holds: bool) -> Served {
    serve_with(
        name,
        DONE_LINE,
        Ok(holds),
        Identity {
            pending: pending.map(str::to_string),
            ..Identity::default()
        },
        &["questions list", "session start"],
        Duration::from_secs(5),
    )
}

#[test]
fn a_pending_successor_reads_the_question_store_but_its_write_verbs_keep_waiting_for_the_role() {
    let served = serve_pending(
        "pending-successor-read",
        Some("planner-x generation 1 still holds the role"),
        false,
    );
    let read = ask_argv(&served.socket, &["questions"]);
    assert_eq!(
        read["code"],
        serde_json::Value::Null,
        "read answered: {read}"
    );
    assert!(
        served.dir.join("argv").exists(),
        "the read ran its route child"
    );
    let write = ask(&served.socket, "session start");
    assert_eq!(write["code"], "role-pending-rotation");
    assert_eq!(
        write["detail"],
        "planner-x generation 1 still holds the role"
    );
}

#[test]
fn a_caller_that_is_no_successor_of_the_role_gets_no_read_either() {
    let served = serve_pending("not-a-successor-read", None, false);
    let read = ask_argv(&served.socket, &["questions"]);
    assert_eq!(read["code"], "role-not-held");
    assert!(!served.dir.join("argv").exists(), "no route child ran");
}

#[test]
fn a_successor_that_holds_the_role_after_the_hand_over_gets_reads_and_writes_alike() {
    let served = serve_pending("handed-over-read", None, true);
    let read = ask_argv(&served.socket, &["questions"]);
    assert_eq!(read["code"], serde_json::Value::Null, "{read}");
    let write = ask(&served.socket, "session start");
    assert_eq!(write["code"], serde_json::Value::Null, "{write}");
}

#[test]
fn a_run_that_pins_an_executor_cannot_reach_the_host_as_a_raw_argv_and_writes_no_ticket() {
    // The frame's own keys are checked by the Node route (its test owns `override` as an unknown key) and the
    // client refuses the flag before the socket call; this proves the window offers no way around the frame.
    let served = granted("run-override", DONE_LINE);
    let window = ask_argv(
        &served.socket,
        &["run", "p", "--override", "claude", "--sync", "main"],
    );
    assert_eq!(window["result"], "refused", "{window}");
    assert_eq!(window["code"], "argv-not-allowed", "{window}");
    assert!(!served.dir.join("argv").exists(), "no route child ran");
    assert!(
        !served.dir.join(".fgos/runtime/head-tickets").exists(),
        "no ticket was written"
    );
}

fn ask_result(socket: &Path, id: Option<&str>) -> Value {
    let args = id.map_or(json!({}), |id| json!({"id": id}));
    request(
        socket,
        &json!({"type": "REQUEST", "id": "rd", "verb": "ticket", "args": args}),
    )
}

fn stored(file: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap()
}

/// A runner is gone when its ticket is read: the read stores `failed`/`runner-gone` for a `running` ticket of any
/// verb (by id, and by the list read), and a live runner's ticket stays `running` and untouched.
#[test]
fn request_result_stores_runner_gone_for_a_dead_runner_of_any_verb_and_leaves_a_live_one_running() {
    let served = granted("result-settles", DONE_LINE);
    let (mut live, live_record) = spawn_live_runner();
    let running = |id: &str, verb: &str, runner: Value| json!({"id": id, "verb": verb, "state": "running", "runner": runner, "startedAt": iso_hours_ago(1)});
    let dead = write_ticket_json(
        &served.dir,
        "secretary-miu",
        "dead1",
        &running("dead1", "land", dead_runner_record()),
    );
    let listed = write_ticket_json(
        &served.dir,
        "secretary-miu",
        "dead2",
        &running("dead2", "run", dead_runner_record()),
    );
    let alive = write_ticket_json(
        &served.dir,
        "secretary-miu",
        "live1",
        &running("live1", "land", live_record.clone()),
    );
    // A runner whose liveness cannot be judged (no start time, or recorded on another host) is never settled.
    let mut no_start = live_record.clone();
    no_start.as_object_mut().unwrap().remove("startTime");
    let mut other_host = live_record;
    other_host["host"] = json!("another-host.invalid");
    let unjudged: Vec<PathBuf> = [("unk1", no_start), ("unk2", other_host)]
        .into_iter()
        .map(|(id, runner)| {
            write_ticket_json(
                &served.dir,
                "secretary-miu",
                id,
                &running(id, "land", runner),
            )
        })
        .collect();

    assert_eq!(ask_result(&served.socket, Some("dead1"))["result"], "done");
    let settled = stored(&dead);
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "runner-gone", "{settled}");
    assert!(settled["endedAt"].is_string(), "{settled}");
    assert_eq!(
        stored(&listed)["state"],
        "running",
        "a read of one ticket settles no other"
    );

    assert_eq!(ask_result(&served.socket, Some("live1"))["result"], "done");
    assert_eq!(ask_result(&served.socket, None)["result"], "done");
    let by_list = stored(&listed);
    assert_eq!(
        [by_list["state"].as_str(), by_list["code"].as_str()],
        [Some("failed"), Some("runner-gone")],
        "{by_list}"
    );
    let untouched = stored(&alive);
    assert_eq!(untouched["state"], "running", "{untouched}");
    assert!(untouched.get("code").is_none(), "{untouched}");
    for file in &unjudged {
        let kept = stored(file);
        assert_eq!(
            kept["state"], "running",
            "unjudgeable runner settled: {kept}"
        );
        assert!(kept.get("code").is_none(), "{kept}");
    }
    let _ = live.kill();
    let _ = live.wait();
}

/// A live runner whose run ended but whose final write failed (a full disk) does not leave its ticket `running`:
/// the settled answer is kept by the supervisor and stored by the next `ticket` read, so the head gets the
/// run's own result, not a ticket that never settles.
#[test]
fn a_final_ticket_write_lost_to_a_full_disk_is_stored_by_the_next_result_read() {
    let served = granted("result-final-write", DONE_LINE);
    let (mut live, live_record) = spawn_live_runner();
    let running = json!({"id": "lost1", "verb": "release", "state": "running", "runner": live_record, "startedAt": iso_hours_ago(1)});
    let file = write_ticket_json(&served.dir, "secretary-miu", "lost1", &running);
    let dir = file.parent().unwrap().to_path_buf();

    // The directory refuses new files, as a full disk does: the final write fails on every try.
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
    let mut settled = running.clone();
    settled["state"] = json!("done");
    settled["result"] = json!({"outcome": "released"});
    let stored_now = store_final_ticket(&file, &settled, &|_| {});
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(!stored_now, "the write was refused");
    assert_eq!(
        stored(&file)["state"],
        "running",
        "nothing reached the store"
    );

    assert_eq!(ask_result(&served.socket, Some("lost1"))["result"], "done");
    let after = stored(&file);
    assert_eq!(after["state"], "done", "{after}");
    assert_eq!(after["result"]["outcome"], "released", "{after}");
    let _ = live.kill();
    let _ = live.wait();
}

/// The orphan the release gate left: the runner of a release ticket dies while its check suite (same session) holds
/// the machine's test queue. Reading the ticket settles it and leaves no process of that session, no queue hold and
/// no release-check checkout.
#[test]
fn request_result_on_a_dead_release_runner_stops_its_check_children_and_removes_its_checkout() {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    let (served, worktree) = serve_lead("result-release", &json!({"checks": [["true"]]}));
    let _ = fs::remove_dir_all(&worktree);
    let name = served
        .dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let checkout = fs::canonicalize(served.dir.parent().unwrap())
        .unwrap()
        .join(format!("{name}-worktrees"))
        .join("release-check-chk-orphan");
    add_detached_worktree(&served.dir, &checkout, "HEAD");

    // The runner leads its own session; its check child holds the queue lock and outlives it.
    let queue = served.dir.join("test-queue.lock");
    fs::write(&queue, "").unwrap();
    let mut runner = std::process::Command::new("sh");
    runner.arg("-c").arg(QUEUE_HOLDER_SCRIPT).arg(&queue);
    // SAFETY: setsid is async-signal-safe.
    unsafe {
        runner.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut runner = runner.spawn().unwrap();
    let record = facts::identity_of(ProcId(runner.id()))
        .expect("runner identity")
        .to_record()
        .to_json();
    let queue_file = fs::File::open(&queue).unwrap();
    let queue_free = || {
        let got = unsafe { libc::flock(queue_file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if got == 0 {
            unsafe { libc::flock(queue_file.as_raw_fd(), libc::LOCK_UN) };
        }
        got == 0
    };
    let until = Instant::now() + Duration::from_secs(5);
    while queue_free() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!queue_free(), "the check child never took the queue");
    let session = runner.id();
    let members = || {
        facts::relations()
            .unwrap()
            .into_iter()
            .filter(|r| r.session == session && r.pid.0 != session && !r.is_gone())
            .count()
    };
    assert!(members() >= 1, "a check child runs in the runner's session");
    runner.kill().unwrap();
    runner.wait().unwrap();
    assert!(members() >= 1, "the child outlived its runner");

    let ticket = write_ticket_json(
        &served.dir,
        "lead-x",
        "orphan",
        &json!({"id": "orphan", "verb": "release check", "state": "running",
                "runner": record, "startedAt": iso_hours_ago(1)}),
    );
    assert_eq!(ask_result(&served.socket, Some("orphan"))["result"], "done");

    let settled = stored(&ticket);
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "runner-gone", "{settled}");
    assert_eq!(
        members(),
        0,
        "a check process of the dead runner still runs"
    );
    assert!(queue_free(), "the test queue is still held");
    assert!(!checkout.exists(), "the release-check checkout stayed");
}

/// A runner that stores its own result between the reader's read and the settle is not overwritten: the settle reads
/// the ticket again after the dead verdict and writes only over a ticket still `running` with the judged runner.
#[test]
fn settling_a_dead_runner_leaves_a_ticket_that_turned_done_after_it_was_read() {
    use fgos_run_supervisor::head_request::{settle_dead_runner, Settled};
    let served = granted("settle-race", DONE_LINE);
    let runner = dead_runner_record();
    let seen = json!({"id": "t1", "verb": "land", "state": "running", "runner": runner,
                      "startedAt": iso_hours_ago(1)});
    let mut now_done = seen.clone();
    now_done["state"] = json!("done");
    now_done["result"] = json!({"ok": true});
    let file = write_ticket_json(&served.dir, "secretary-miu", "t1", &now_done);
    let before = fs::read_to_string(&file).unwrap();

    assert_eq!(settle_dead_runner(&file, &seen).unwrap(), Settled::Changed);
    assert_eq!(fs::read_to_string(&file).unwrap(), before);

    let mut other_runner = seen.clone();
    other_runner["runner"] = dead_runner_record();
    let replaced = write_ticket_json(&served.dir, "secretary-miu", "t2", &other_runner);
    assert_eq!(
        settle_dead_runner(&replaced, &seen).unwrap(),
        Settled::Changed,
        "a ticket now held by another runner is not the judged one"
    );
    assert_eq!(stored(&replaced)["state"], "running");

    let running = write_ticket_json(&served.dir, "secretary-miu", "t3", &seen);
    assert!(matches!(
        settle_dead_runner(&running, &seen).unwrap(),
        Settled::Stored(None)
    ));
    assert_eq!(stored(&running)["code"], "runner-gone");
}

/// A release runner recorded under another boot is judged dead and its ticket is settled, but its pid and session id
/// name nothing of the runner's now, so no process in a session of that id is signalled.
#[test]
fn a_dead_release_runner_of_another_boot_is_settled_without_signalling_its_session_id() {
    use std::os::unix::process::CommandExt;
    let (served, _worktree) = serve_lead("result-other-boot", &json!({"checks": [["true"]]}));
    let mut runner = std::process::Command::new("sh");
    runner.arg("-c").arg("sleep 300 & exec sleep 300");
    // SAFETY: setsid is async-signal-safe.
    unsafe {
        runner.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut runner = runner.spawn().unwrap();
    let mut record = facts::identity_of(ProcId(runner.id()))
        .expect("runner identity")
        .to_record()
        .to_json();
    assert!(record["bootId"].is_string(), "{record}");
    record["bootId"] = json!("00000000-0000-0000-0000-000000000000");
    let session = runner.id();
    let members = || -> Vec<u32> {
        facts::relations()
            .unwrap()
            .into_iter()
            .filter(|r| r.session == session && r.pid.0 != session && !r.is_gone())
            .map(|r| r.pid.0)
            .collect()
    };
    let until = Instant::now() + Duration::from_secs(5);
    while members().is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!members().is_empty(), "the runner's child never started");
    runner.kill().unwrap();
    runner.wait().unwrap();

    let ticket = write_ticket_json(
        &served.dir,
        "lead-x",
        "otherboot",
        &json!({"id": "otherboot", "verb": "release check", "state": "running",
                "runner": record, "startedAt": iso_hours_ago(1)}),
    );
    assert_eq!(
        ask_result(&served.socket, Some("otherboot"))["result"],
        "done"
    );
    let settled = stored(&ticket);
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "runner-gone", "{settled}");
    let left = members();
    for pid in &left {
        // SAFETY: the pids are this test's own leftover children; clean up before asserting.
        unsafe { libc::kill(*pid as libc::pid_t, libc::SIGKILL) };
    }
    assert!(
        !left.is_empty(),
        "a process of a session id from another boot was signalled"
    );
}

/// Write a waiting marker for a lead check into the served project's gate pool.
#[test]
fn the_gate_queue_names_the_seat_holder_before_the_waiting_and_skips_a_record_no_one_holds() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-gate-queue-{}", std::process::id()));
    let gate = root.join("locks/gate");
    write_waiting_marker(&root, "chk-late", &iso_at(-10));
    let holder = |k: u64, role: &str| {
        fs::write(
            gate.join(format!("{k}.holder.json")),
            json!({"role": role, "ticket": "run", "since": iso_at(-20)}).to_string(),
        )
        .unwrap();
    };
    holder(0, "head:lead-crashed");
    holder(1, "head:lead-inside");
    let _seat = fgos_holder_lock::acquire(
        &fgos_holder_lock::Resource::new("gate", gate.join("1.lock")),
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Try,
        0,
    );
    assert_eq!(
        fgos_run_supervisor::head_request::gate_queue(&root.join("locks")),
        ["head:lead-inside", "head:lead-x"]
    );
    let _ = fs::remove_dir_all(&root);
}

fn write_waiting_marker(root: &Path, ticket: &str, since: &str) -> PathBuf {
    let dir = root.join("locks/gate");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{ticket}.waiting.json"));
    fs::write(
        &file,
        json!({"role": "head:lead-x", "ticket": ticket, "since": since}).to_string(),
    )
    .unwrap();
    file
}

/// Keeps a waiting marker dated now (rewritten atomically) until the returned handle is stopped, so it stays
/// fresh for a whole gate wait whatever the scheduler does. The first marker is written before `start` returns, so
/// a request sent right after never races the refresher thread's first write.
struct MarkerRefresher {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl MarkerRefresher {
    fn write(root: &Path, ticket: &str) {
        let dir = root.join("locks/gate");
        let tmp = dir.join(format!("{ticket}.refresh.tmp"));
        let body = json!({"role": "head:lead-x", "ticket": ticket, "since": iso_at(0)});
        fs::create_dir_all(&dir).unwrap();
        fs::write(&tmp, body.to_string()).unwrap();
        fs::rename(&tmp, dir.join(format!("{ticket}.waiting.json"))).unwrap();
    }

    fn start(root: &Path, ticket: &str) -> Self {
        Self::write(root, ticket);
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = stop.clone();
        let (root, ticket) = (root.to_path_buf(), ticket.to_string());
        let handle = std::thread::spawn(move || {
            while !flag.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(50));
                Self::write(&root, &ticket);
            }
            let _ = fs::remove_file(
                root.join("locks/gate")
                    .join(format!("{ticket}.waiting.json")),
            );
        });
        MarkerRefresher {
            stop,
            handle: Some(handle),
        }
    }

    fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            handle.join().unwrap();
        }
    }
}

impl Drop for MarkerRefresher {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// An ISO instant `offset_secs` from now.
fn iso_at(offset_secs: i64) -> String {
    let now = std::time::SystemTime::now();
    let at = if offset_secs >= 0 {
        now + Duration::from_secs(offset_secs as u64)
    } else {
        now - Duration::from_secs(offset_secs.unsigned_abs())
    };
    fgos_host_runtime::civil_time::format_system_time_utc(at)
}

#[test]
fn a_release_run_waits_while_a_fresh_lead_check_waiting_marker_exists_takes_the_seat_once_it_is_gone_ignores_a_marker_older_than_the_gate_wait_and_a_check_or_rollback_ignores_the_rule(
) {
    // A free seat, a fresh marker: the run does not take the freed seat ahead of the waiting check, waits its
    // configured second and is refused gate-lane-busy naming that check; it makes no checkout and applies nothing.
    let mut recipe = gate_recipe(1, "ran");
    recipe["gate"]["waitSec"] = json!(3);
    let body = release_host(&recipe, "free");
    let served = serve("gate-yield", &body, Ok(true), &[], Duration::from_secs(5));
    commit_in(&served.dir);
    let root = served.dir.join("gate-state");
    let tickets = served.dir.join(".fgos/runtime/head-tickets/secretary-miu");
    let refresher = MarkerRefresher::start(&root, "chk-waiting");
    let started = Instant::now();
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "y1", "verb": "release run", "args": {}}),
    );
    let settled = settled_ticket(&tickets.join("y1.json"));
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "gate-lane-busy", "{settled}");
    let message = settled["message"].as_str().unwrap();
    assert!(
        message.contains("yielded to waiting check chk-waiting"),
        "the refusal says the run yielded to the waiting check: {settled}"
    );
    assert!(
        !message.contains("seats of this machine stayed busy"),
        "a free seat is not reported as busy: {settled}"
    );
    assert!(
        started.elapsed() >= Duration::from_millis(2900),
        "the run waited its configured seconds instead of taking the free seat"
    );
    assert!(
        !served.dir.join("ran").exists(),
        "a refused run ran no check"
    );
    refresher.stop();

    // The marker goes once the run's ticket shows it is waiting: it takes the seat and releases.
    write_waiting_marker(&root, "chk-waiting", &iso_at(0));
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "y2", "verb": "release run", "args": {}}),
    );
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        let t: Value = fs::read_to_string(tickets.join("y2.json"))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(Value::Null);
        if t["state"] == "running" && t["code"] == "gate-lane-busy" {
            assert!(
                t["message"]
                    .as_str()
                    .unwrap()
                    .contains("yielding to waiting check chk-waiting"),
                "{t}"
            );
            break;
        }
        // A ticket that already settled means the marker aged out before the run looked; the outcome below holds.
        if t["state"] == "done" {
            break;
        }
        assert!(t["state"] == "running" || t.is_null(), "{t}");
        assert!(
            Instant::now() < until,
            "the run never showed it was waiting"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = fs::remove_file(root.join("locks/gate/chk-waiting.waiting.json"));
    let settled = settled_ticket(&tickets.join("y2.json"));
    assert_eq!(settled["state"], "done", "{settled}");
    assert!(served.dir.join("ran").exists());

    // A marker older than the gate wait is a dead waiter's: ignored, the run takes the seat at once.
    let _ = fs::remove_file(served.dir.join("ran"));
    write_waiting_marker(&root, "chk-dead", &iso_at(-3600));
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "y3", "verb": "release run", "args": {}}),
    );
    let settled = settled_ticket(&tickets.join("y3.json"));
    assert_eq!(settled["state"], "done", "{settled}");
    assert!(served.dir.join("ran").exists());
    let _ = fs::remove_file(root.join("locks/gate/chk-dead.waiting.json"));

    // A rollback takes no seat and runs past a fresh marker.
    write_waiting_marker(&root, "chk-waiting", &iso_at(0));
    write_release_state(&served.dir, &json!({"step": "probing", "released": "abc"}));
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "y4", "verb": "release run", "args": {"rollback": true}}),
    );
    let settled = settled_ticket(&tickets.join("y4.json"));
    assert_ne!(settled["code"], "gate-lane-busy", "{settled}");
}

#[test]
fn a_check_that_gives_up_waiting_leaves_no_marker_behind() {
    let (served, worktree) = serve_lead("gate-check-marker", &gate_recipe(1, "ran"));
    let root = served.dir.join("gate-state");

    // A check that queues writes its own marker and removes it when it gives up.
    let mut holder = hold_gate_seat(&root, 0);
    check_request(
        &served.socket,
        "cy2",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    let marker = root.join("locks/gate/cy2.waiting.json");
    let until = Instant::now() + Duration::from_secs(20);
    let written = loop {
        if let Some(doc) = fs::read_to_string(&marker)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        {
            break doc;
        }
        assert!(Instant::now() < until, "the waiting check wrote no marker");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(written["role"], "head:lead-x", "{written}");
    assert_eq!(written["ticket"], "cy2", "{written}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/cy2.json"),
    );
    assert_eq!(settled["code"], "gate-lane-busy", "{settled}");
    assert!(
        !settled["message"].as_str().unwrap().contains("cy2"),
        "the refusal never names the check itself: {settled}"
    );
    assert!(
        !root.join("locks/gate/cy2.waiting.json").exists(),
        "a check that gave up removes its marker"
    );
    let _ = holder.kill();
    let _ = holder.wait();
    let _ = fs::remove_dir_all(&worktree);
}

/// The gate recipe with `release.gate.waitSec` unset (the standard's default), so the pool has no wait bound.
fn unbounded_gate_recipe(ceiling: u64, marker: &str) -> Value {
    json!({
        "reversible": false,
        "gate": {"ceiling": ceiling},
        "checks": [["sh", "-c", format!("touch \"$OUT/{marker}\"")]],
        "apply": ["touch", "applied"]
    })
}

#[test]
fn with_wait_sec_unset_a_waiting_check_takes_the_seat_when_the_holder_frees_it_however_long_it_waited(
) {
    // An unset `release.gate.waitSec` is a gate that waits in line: a seat held for 3 s is not a refusal, however
    // many fixed limits a bounded wait would have hit.
    let (served, worktree) = serve_lead("gate-unset-waits", &unbounded_gate_recipe(1, "ran"));
    let root = served.dir.join("gate-state");
    let mut holder = hold_gate_seat(&root, 0);
    let held_pid = holder.id();
    let freer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        // SAFETY: `held_pid` is this test's own holder child; killing it is how its seat is freed.
        unsafe { libc::kill(held_pid as libc::pid_t, libc::SIGKILL) };
    });
    let started = Instant::now();
    let reply = check_request(
        &served.socket,
        "uq1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );
    assert_eq!(reply["result"], "done", "{reply}");
    let settled = settled_ticket(
        &served
            .dir
            .join(".fgos/runtime/head-tickets/lead-x/uq1.json"),
    );
    freer.join().unwrap();
    let _ = holder.wait();
    assert_eq!(settled["state"], "done", "{settled}");
    assert_ne!(
        settled["code"], "gate-lane-busy",
        "an unset wait never refuses a busy pool: {settled}"
    );
    assert!(
        started.elapsed() >= Duration::from_secs(3),
        "the check waited for the holder instead of running before it"
    );
    assert!(
        served.dir.join("ran").exists(),
        "the check runs once the seat frees"
    );
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_waiting_marker_younger_than_60s_counts_however_short_the_configured_wait_and_an_older_one_is_a_crashed_waiters(
) {
    // `waitSec` 1 keeps the gate's own wait short: what is measured here is marker freshness, which never depends
    // on how long a gate waits for a seat or on how long the run is willing to wait.
    let body = release_host(&gate_recipe(1, "ran"), "free");
    let served = serve(
        "gate-marker-fresh",
        &body,
        Ok(true),
        &[],
        Duration::from_secs(5),
    );
    commit_in(&served.dir);
    let root = served.dir.join("gate-state");
    let tickets = served.dir.join(".fgos/runtime/head-tickets/secretary-miu");

    // A marker 30 s old is a live waiter's, so the run yields the free seat to it and is refused after its own
    // configured second, though that second is far shorter than the marker's age and nothing refreshes it.
    write_waiting_marker(&root, "chk-live", &iso_at(-30));
    let started = Instant::now();
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "mf1", "verb": "release run", "args": {}}),
    );
    let settled = settled_ticket(&tickets.join("mf1.json"));
    assert_eq!(settled["state"], "failed", "{settled}");
    assert_eq!(settled["code"], "gate-lane-busy", "{settled}");
    assert!(
        settled["message"]
            .as_str()
            .unwrap_or_default()
            .contains("yielded to waiting check chk-live"),
        "a marker fresher than 60 s counts however short the configured wait is: {settled}"
    );
    assert!(
        started.elapsed() >= Duration::from_millis(900),
        "the run waited its own configured second"
    );
    assert!(
        !served.dir.join("ran").exists(),
        "a yielded run runs no check"
    );
    let _ = fs::remove_file(root.join("locks/gate/chk-live.waiting.json"));

    // No waiter behind it: a marker 61 s old is a crashed waiter's, so the run takes the seat at once.
    write_waiting_marker(&root, "chk-crashed", &iso_at(-61));
    request(
        &served.socket,
        &json!({"type": "REQUEST", "id": "mf2", "verb": "release run", "args": {}}),
    );
    let settled = settled_ticket(&tickets.join("mf2.json"));
    assert_eq!(settled["state"], "done", "{settled}");
    assert!(
        served.dir.join("ran").exists(),
        "a marker 61 s old is a crashed waiter's and yields nothing"
    );
    let _ = fs::remove_file(root.join("locks/gate/chk-crashed.waiting.json"));
}

/// A gate sidecar record's `since`, when the file is readable and carries one.
fn gate_record_since(file: &Path) -> Option<String> {
    fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|doc| doc["since"].as_str().map(str::to_string))
}

#[test]
fn a_queued_check_names_the_seat_holder_on_its_ticket_and_keeps_its_waiting_marker_current() {
    // `release.gate.waitSec` unset: the check waits in line, so both the queue position on its ticket and the
    // marker refresh that holds that position stay observable while the seat is held.
    let (served, worktree) = serve_lead("gate-queued-live", &unbounded_gate_recipe(1, "ran"));
    let root = served.dir.join("gate-state");
    let mut holder = hold_gate_seat(&root, 0);
    // The sidecar `take_gate` writes once it holds a seat: the only record a waiter can name a holder from.
    fs::write(
        root.join("locks/gate/0.holder.json"),
        json!({"role": "head:other-x", "ticket": "hx1", "since": iso_at(0)}).to_string(),
    )
    .unwrap();
    let ticket = served.dir.join(".fgos/runtime/head-tickets/lead-x/q1.json");
    let marker = root.join("locks/gate/q1.waiting.json");
    check_request(
        &served.socket,
        "q1",
        &json!({"worktree": worktree.to_string_lossy()}),
    );

    // The running ticket names the holder of the seat the check is queued behind, so a lead reading
    // `fgos ticket list` sees who it waits for instead of a silent wait.
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        let running: Value = fs::read_to_string(&ticket)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(Value::Null);
        let named = running["message"]
            .as_str()
            .unwrap_or_default()
            .contains("seat 0: head:other-x, ticket hx1");
        if running["code"] == "gate-lane-busy" && named {
            assert_eq!(running["state"], "running", "{running}");
            break;
        }
        assert!(
            Instant::now() < until,
            "the queued check never named the seat holder on its ticket: {running}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }

    // The marker it queued with is rewritten while it waits, so it is never briefly missing from the queue and
    // never ages out of freshness: a release run keeps yielding to it however long the queue is.
    let until = Instant::now() + Duration::from_secs(30);
    let first = loop {
        if let Some(since) = gate_record_since(&marker) {
            break since;
        }
        assert!(
            Instant::now() < until,
            "the queued check wrote no waiting marker"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        if gate_record_since(&marker).is_some_and(|since| since != first) {
            break;
        }
        assert!(
            Instant::now() < until,
            "the waiting marker's since never moved past {first}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let queued: Value = serde_json::from_str(&fs::read_to_string(&marker).unwrap()).unwrap();
    assert_eq!(queued["role"], "head:lead-x", "{queued}");
    assert_eq!(queued["ticket"], "q1", "{queued}");

    // The seat frees: the check that waited in line takes it, runs, and removes its marker on the way.
    let _ = holder.kill();
    let _ = holder.wait();
    let settled = settled_ticket(&ticket);
    assert_eq!(settled["state"], "done", "{settled}");
    assert!(served.dir.join("ran").exists());
    assert!(
        !marker.exists(),
        "a check that takes the seat removes its waiting marker"
    );
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn the_retired_route_name_head_request_is_refused_head_restart_required_naming_both_releases() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-head-restart-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let run_dir = root.join("run");
    fs::create_dir_all(&run_dir).unwrap();
    fs::create_dir_all(root.join(".fgos/installation")).unwrap();
    let old = format!("sha256:{}", "a".repeat(64));
    let active = format!("sha256:{}", "b".repeat(64));
    fs::write(
        root.join(".fgos/installation/activation.json"),
        json!({"status": "ready", "artifactDigest": active}).to_string(),
    )
    .unwrap();
    let mut envelope = json!({
        "v": 3, "protocolId": 1, "cwd": root,
        "hostBin": format!("/state/releases/sha256-{}/bin/fgos", "a".repeat(64)),
    });
    let digest = fgos_run_supervisor::envelope::digest(&envelope).unwrap();
    envelope["digest"] = json!(digest);
    fs::write(run_dir.join("envelope.json"), envelope.to_string()).unwrap();
    let args: Vec<String> = ["--protocol", "1", "--run-dir", run_dir.to_str().unwrap()]
        .map(String::from)
        .to_vec();
    let (exit, answer) = fgos_run_supervisor::head_request::restart_required(&args);
    assert_eq!(exit, 3);
    assert_eq!(answer["code"], "head-restart-required", "{answer}");
    let message = answer["message"].as_str().unwrap();
    assert!(
        message.contains(&old) && message.contains(&active),
        "{message}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn head_write_line_adds_one_line_at_the_top_or_bottom_of_a_file_over_the_frame_cap_sent_as_the_line_only(
) {
    let served = serve(
        "write-line",
        DONE_LINE,
        Ok(true),
        &[WRITE_VERB],
        Duration::from_secs(5),
    );
    write_project(&served.dir);
    let backlog = served.dir.join("docs/backlog.md");
    // A file larger than a frame, whose last line has no newline: the request that edits it stays small.
    let big = format!("{}last", "row\n".repeat(MAX_FRAME_BYTES));
    fs::write(&backlog, &big).unwrap();
    let top = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "line": "first", "at": "top"}),
    );
    assert_eq!(top["result"], "done", "{top}");
    let bottom = write_request(
        &served.socket,
        json!({"path": "docs/backlog.md", "line": "final", "at": "bottom"}),
    );
    assert_eq!(bottom["result"], "done", "{bottom}");
    assert_eq!(
        fs::read_to_string(&backlog).unwrap(),
        format!("first\n{big}\nfinal\n"),
        "one line at each end, a missing last newline supplied"
    );
    assert_eq!(
        bottom["data"]["bytes"],
        big.len() + "first\n".len() + "\nfinal\n".len()
    );
    // The shapes the host refuses, each writing nothing.
    for (args, code) in [
        (json!({"path": "docs/backlog.md", "line": "x"}), "bad-args"),
        (
            json!({"path": "docs/backlog.md", "line": "x", "at": "middle"}),
            "bad-args",
        ),
        (
            json!({"path": "docs/backlog.md", "line": "a\nb", "at": "top"}),
            "bad-args",
        ),
        (
            json!({"path": "docs/backlog.md", "line": "", "at": "top"}),
            "bad-args",
        ),
        (
            json!({"path": "docs/backlog.md", "line": "x", "at": "top", "content": "y"}),
            "bad-args",
        ),
        (
            json!({"path": "docs/missing.md", "line": "x", "at": "top"}),
            "not-a-file",
        ),
    ] {
        let reply = write_request(&served.socket, args.clone());
        assert_eq!(reply["code"], code, "{args}: {reply}");
    }
    assert!(fs::read_to_string(&backlog)
        .unwrap()
        .starts_with("first\nrow\n"));
}

/// The release the keeper's job makes for an open request, over the fake host [`release_host`].
#[test]
fn a_requested_release_runs_with_no_head_stays_silent_and_a_failed_commit_is_not_run_again() {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-unattended-release-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let serve = |recipe: &Value| {
        let script = dir.join("host.sh");
        let _ = fs::remove_file(&script);
        fgos_process::test_support::install_script(
            &script,
            format!("#!/bin/sh\n{}\n", release_host(recipe, "free")).as_bytes(),
        );
        release_on_request(Unattended {
            root: dir.clone(),
            host_bin: script.to_string_lossy().into_owned(),
            environment: BTreeMap::from([("OUT".to_string(), dir.to_string_lossy().into_owned())]),
            lock_root: dir.join("gate-state/locks"),
            log: Box::new(|_| {}),
        })
        .unwrap()
    };
    let passing = json!({"reversible": true, "apply": ["sh", "-c", "echo x >> \"$OUT/applied\""], "rollback": ["true"]});
    let failing = json!({"reversible": true, "checks": [["sh", "-c", "echo x >> \"$OUT/checked\"; false"]], "apply": ["true"], "rollback": ["true"]});
    let lines = |name: &str| fs::read_to_string(dir.join(name)).map_or(0, |t| t.lines().count());

    let tip = commit_in(&dir);
    assert_eq!(
        serve(&passing),
        ReleaseServed::Done {
            outcome: "released"
        }
    );
    assert_eq!(read_release_state(&dir), json!({"released": tip}));
    assert_eq!(
        serve(&passing),
        ReleaseServed::Done {
            outcome: "nothing-new"
        }
    );
    assert_eq!(lines("applied"), 1);
    // Success says nothing to the owner.
    let asked = fs::read_to_string(dir.join("questions")).unwrap_or_default();
    assert!(!asked.contains("release applied"), "{asked}");

    let next = commit_in(&dir);
    let ReleaseServed::Failed { subject, reason } = serve(&failing) else {
        panic!("a red check fails the release");
    };
    assert!(
        reason.contains("checks-failed") && reason.contains(&next),
        "{reason}"
    );
    let ticket: Value = serde_json::from_str(
        &fs::read_to_string(dir.join(format!(".fgos/runtime/head-tickets/keeper/{subject}.json")))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(ticket["code"], "checks-failed", "{ticket}");
    assert_eq!(read_release_state(&dir)["failed"]["commit"], next);
    assert_eq!(
        serve(&failing),
        ReleaseServed::Later {
            why: "commit-failed"
        }
    );
    assert_eq!(lines("checked"), 1);

    // A run that died with the lock free counts as that commit's failure, reported once.
    let last = commit_in(&dir);
    write_release_state(
        &dir,
        &json!({"running": {"commit": last, "ticket": "dead-run"}}),
    );
    let ReleaseServed::Failed { subject, reason } = serve(&passing) else {
        panic!("a dead run is reported");
    };
    assert_eq!(subject, "dead-run");
    assert!(reason.contains("runner-gone"), "{reason}");
    assert_eq!(
        serve(&passing),
        ReleaseServed::Later {
            why: "commit-failed"
        }
    );

    let held = hold_release_flock(&dir);
    assert_eq!(
        serve(&passing),
        ReleaseServed::Later {
            why: "release-in-progress"
        }
    );
    drop(held);
    let _ = fs::remove_dir_all(&dir);
}

/// The record paths and the tracked files are read through the real config route and git: a failed release is left
/// alone while only records changed, and starts again with the code.
#[test]
fn a_failed_release_is_not_started_again_while_only_record_paths_changed() {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-release-records-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let recipe =
        json!({"reversible": true, "checks": [["false"]], "apply": ["true"], "rollback": ["true"]});
    let script = dir.join("host.sh");
    let records = envelope(&json!({"value": ["notes/"]}));
    fgos_process::test_support::install_script(
        &script,
        format!(
            "#!/bin/sh\nif [ \"$4\" = checks.recordPaths ]; then cat <<'EOF'\n{records}\nEOF\nexit 0; fi\n{}\n",
            release_host(&recipe, "free")
        )
        .as_bytes(),
    );
    let serve = || {
        release_on_request(Unattended {
            root: dir.clone(),
            host_bin: script.to_string_lossy().into_owned(),
            environment: BTreeMap::from([("OUT".to_string(), dir.to_string_lossy().into_owned())]),
            lock_root: dir.join("gate-state/locks"),
            log: Box::new(|_| {}),
        })
        .unwrap()
    };
    let commit_file = |path: &str| {
        let file = dir.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, path).unwrap();
        let added = std::process::Command::new("git")
            .args(["add", "--", path])
            .current_dir(&dir)
            .status()
            .unwrap();
        assert!(added.success());
        commit_in(&dir)
    };

    commit_in(&dir);
    commit_file("src/a");
    assert!(matches!(serve(), ReleaseServed::Failed { .. }));
    commit_file("notes/wake report.md");
    assert_eq!(
        serve(),
        ReleaseServed::Later {
            why: "inputs-unchanged"
        }
    );
    commit_file("src/b");
    assert!(matches!(serve(), ReleaseServed::Failed { .. }));
    let _ = fs::remove_dir_all(&dir);
}
