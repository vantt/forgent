//! `fgos choose` as a process: the model answers through the bound adapter (a local fake server), the verb records
//! one answered event per call and a settle event on request, and with no model it records `no-decision (off)`.
//! The rules behind the answer (validation, threshold, keys, clipping) are owned by `packages/choice/rust/tests`, the
//! wire by `packages/choice/clef/tests`, the record by `packages/choice/event-log/tests`; this file proves the
//! wiring of the binary over them.
#![cfg(target_os = "linux")]

use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000bb";
const ACCOUNT: &str = "0123456789abcdef0123456789abcdef";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

/// A server that answers one request with the model's answer to `question`: of its `options`, `k2` at 0.9. It
/// returns what it was sent.
fn fake_model(question: &'static str, options: usize) -> (u16, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut data = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            data.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&data).into_owned();
            let complete = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                head.to_ascii_lowercase()
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>())
                    })
                    .and_then(Result::ok)
                    .is_some_and(|len| body.len() >= len)
            });
            if n == 0 || complete {
                break;
            }
        }
        let probabilities: serde_json::Map<String, serde_json::Value> = (1..=options)
            .map(|i| {
                let p = if i == 2 {
                    0.9
                } else {
                    0.1 / (options - 1) as f64
                };
                (format!("k{i}"), p.into())
            })
            .collect();
        let body = serde_json::json!({"success": true, "result": {"answers": {question: {
            "type": "choice", "choice": "k2", "probabilities": probabilities
        }}}})
        .to_string();
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        String::from_utf8_lossy(&data).into_owned()
    });
    (port, handle)
}

struct Scene {
    root: PathBuf,
}

impl Scene {
    fn new(tag: &str, base_url: Option<String>) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-choose-verb-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home/.fgos")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let project = root.join("project");
        fs::create_dir_all(&project).unwrap();
        git(&root, &["init", "-q", "-b", "work", "project"]);
        git(&project, &["config", "fgos.machineid", "m-test"]);
        fs::write(project.join("README.md"), "x\n").unwrap();
        git(&project, &["add", "."]);
        git(&project, &["commit", "-q", "-m", "init"]);
        let fence = project.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let locks = project.join(".git/fgos/events/locks");
        fs::create_dir_all(&locks).unwrap();
        for dir in [root.join("state"), project.join(".git/fgos"), locks] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_identity::machine::mint_here(&root.join("state")).unwrap();
        release(&root);
        if let Some(url) = base_url {
            let global = root.join("home/.fgos");
            fs::set_permissions(&global, fs::Permissions::from_mode(0o700)).unwrap();
            fs::write(
                global.join("config.yaml"),
                format!("choice:\n  clef:\n    baseUrl: \"{url}\"\n"),
            )
            .unwrap();
        }
        Self { root }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn run(&self, args: &[&str], secrets: bool) -> Output {
        let mut cmd = Command::new(fgos_bin());
        cmd.current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            .env("FGOS_ACTIVE_RELEASE_PATH", self.root.join("release"))
            .args(args);
        if secrets {
            cmd.env("FGOS_CLEF_ACCOUNT_ID", ACCOUNT)
                .env("FGOS_CLEF_TOKEN", "fake-token-for-the-verb-test");
        }
        cmd.output().unwrap()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A release whose payload holds the shared kinds and three domains.
fn release(root: &Path) {
    use sha2::{Digest, Sha256};
    let digest = |b: &[u8]| format!("sha256:{:x}", Sha256::digest(b));
    let release = root.join("release");
    fs::create_dir_all(release.join("core/choice")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../core/choice/kinds.yaml"),
        release.join("core/choice/kinds.yaml"),
    )
    .unwrap();
    for (name, heading) in [
        ("alpha", "Alpha work"),
        ("beta", "Beta work"),
        ("gamma", "Gamma work"),
    ] {
        let dir = release.join("domains").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("AGENTS.md"), format!("# {heading}\n")).unwrap();
        fs::write(dir.join("registry.yaml"), "{}\n").unwrap();
    }
    let mut manifest = serde_json::json!({
        "schemaVersion": 2,
        "entries": { "fgos": "target/debug/fgos" },
        "components": { "payload": { "root": ".", "digest": digest(b"[]") } },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": [],
    });
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] = serde_json::json!(digest(canonical.as_bytes()));
    fs::write(
        release.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

fn json_of(out: &Output) -> serde_json::Value {
    let envelope: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    envelope["data"].clone()
}

#[test]
fn a_choose_call_records_the_models_answer_and_a_settle_records_the_final_pick() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let (port, server) = fake_model("domain", 3);
    let scene = Scene::new("answer", Some(format!("http://127.0.0.1:{port}")));
    let asked = scene.run(
        &[
            "choose",
            "--job",
            "verb-test",
            "--text",
            "plan the launch",
            "--kind",
            "domain",
            "--json",
        ],
        true,
    );
    assert!(asked.status.success(), "choose: {asked:?}");
    let answered = json_of(&asked);
    let domain = &answered["answers"]["domain"];
    assert_eq!(domain["outcome"], "chose", "{answered}");
    assert_eq!(domain["choice"], "beta", "the second option, sorted by id");
    let request = server.join().unwrap();
    assert!(request.contains("plan the launch"), "{request}");
    let body = request.split_once("\r\n\r\n").map_or("", |(_, b)| b);
    assert!(!body.contains("fake-token"), "no secret in the body");

    let id = answered["decisionId"].as_str().unwrap().to_owned();
    let settled = scene.run(
        &[
            "choose",
            "settle",
            &id,
            "--question",
            "domain",
            "--pick",
            "gamma",
            "--by",
            "secretary",
        ],
        false,
    );
    assert!(settled.status.success(), "settle: {settled:?}");

    let clone = fgos_event_store::clone::open(&scene.project())
        .unwrap()
        .unwrap();
    let read = clone
        .read_stream(&fgos_event_store::layout::StreamId::parse("project").unwrap())
        .unwrap();
    let types: Vec<&str> = read
        .sequence
        .iter()
        .filter_map(|e| e.event_type.strip_prefix("choice."))
        .collect();
    assert_eq!(types, ["answered", "settled"], "one record per call");
}

#[test]
fn a_row_kind_is_asked_with_its_own_options_and_no_others_passed() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let (port, server) = fake_model("row-tier", 4);
    let scene = Scene::new("row-tier", Some(format!("http://127.0.0.1:{port}")));
    let asked = scene.run(
        &[
            "choose",
            "--job",
            "verb-test",
            "--text",
            "cut the wait at land",
            "--kind",
            "row-tier",
            "--json",
        ],
        true,
    );
    assert!(asked.status.success(), "choose: {asked:?}");
    let answered = json_of(&asked);
    let tier = &answered["answers"]["row-tier"];
    assert_eq!(tier["outcome"], "chose", "{answered}");
    assert_eq!(
        tier["choice"], "polish",
        "the second option of the built-in set, sorted by id"
    );
    server.join().unwrap();
}

/// The choice crate keeps the row kinds' option ids itself; they are the values the backlog door accepts.
#[test]
fn the_row_kinds_offer_exactly_the_value_sets_of_the_work_item_model() {
    use fgos_work_item::model::value::{EFFORTS, MISSIONS, RISKS, TIERS};
    let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let kinds = fgos_choice::kinds::Kinds::load(&payload).unwrap();
    for (name, values) in [
        ("row-mission", &MISSIONS[..]),
        ("row-tier", &TIERS[..]),
        ("row-effort", &EFFORTS[..]),
        ("row-risk", &RISKS[..]),
    ] {
        let options = kinds
            .options_for(kinds.get(name).unwrap())
            .unwrap()
            .unwrap();
        let ids: BTreeSet<&str> = options.keys().map(String::as_str).collect();
        assert_eq!(ids, values.iter().copied().collect(), "{name}");
    }
}

#[test]
fn with_no_model_configured_a_call_still_records_one_no_decision_off() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("off", None);
    let asked = scene.run(
        &[
            "choose",
            "--job",
            "verb-test",
            "--text",
            "anything",
            "--kind",
            "intent",
            "--json",
        ],
        false,
    );
    assert!(asked.status.success(), "choose: {asked:?}");
    let outcome = &json_of(&asked)["answers"]["intent"];
    assert_eq!(outcome["outcome"], "no-decision");
    assert_eq!(outcome["reason"], "off");
}

/// No other test passes two `--kind` flags in one call, so none sees the parser keeping only the last.
#[test]
fn every_requested_kind_of_one_call_has_an_entry_in_answers() {
    let scene = Scene::new("two-kinds", None);
    for kinds in [["row-mission", "row-tier"], ["row-tier", "row-mission"]] {
        let mut args = vec!["choose", "--job", "j", "--text", "t", "--json"];
        for kind in kinds {
            args.extend(["--kind", kind]);
        }
        let asked = scene.run(&args, false);
        assert!(asked.status.success(), "choose: {asked:?}");
        let answered = json_of(&asked);
        let got: BTreeSet<&str> = answered["answers"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(got, BTreeSet::from(kinds), "{answered}");
    }
}

#[test]
fn a_call_with_no_kind_is_a_validation_refusal() {
    let scene = Scene::new("nokind", None);
    let out = scene.run(&["choose", "--job", "j", "--text", "t"], false);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
}

#[test]
fn the_retired_backlog_classify_verb_is_refused_as_an_unknown_subcommand() {
    let scene = Scene::new("retired", None);
    let out = scene.run(&["backlog", "classify"], false);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("unknown backlog subcommand"), "{text}");
}
