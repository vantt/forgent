//! Two machines and one origin: two clones, each with its own HOME, state root and machine id, over one bare remote.
#![allow(dead_code)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", said(&out));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

pub fn data(out: &Output) -> Value {
    assert!(out.status.success(), "{}", said(out));
    let value: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", said(out)));
    value.get("data").cloned().unwrap_or(value)
}

pub fn yaml(value: &Value) -> String {
    format!(
        "# @fgos:v1\n\n{}\n",
        serde_json::to_string_pretty(value).unwrap()
    )
}

/// What an initialised repository holds before its first append: the store's lock directory, 0700, and the
/// activation fence.
pub fn hold_repository(root: &Path) {
    let store = root.join(".git/fgos");
    let locks = store.join("events/locks");
    fs::create_dir_all(&locks).unwrap();
    for private in [store.clone(), store.join("events"), locks] {
        fs::set_permissions(private, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let fence = root.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
    )
    .unwrap();
}

pub struct Machine {
    pub root: PathBuf,
    pub home: PathBuf,
    pub state: PathBuf,
    pub id: String,
    pub registry: PathBuf,
    pub manifest: PathBuf,
    pub worker: PathBuf,
}

/// The bare origin and the two machines, with one backlog row both know and machine `a` added.
pub struct World {
    pub remote: PathBuf,
    pub a: Machine,
    pub b: Machine,
    pub item: String,
}

impl Machine {
    pub fn prepare(dir: &Path, remote: &Path, tag: &str) -> Self {
        let root = dir.join(tag);
        git(
            dir,
            &[
                "clone",
                "-q",
                remote.to_str().unwrap(),
                root.to_str().unwrap(),
            ],
        );
        git(&root, &["config", "user.email", "two@test.local"]);
        git(&root, &["config", "user.name", "Two Machines"]);
        let home = dir.join(format!("{tag}-home"));
        let state = dir.join(format!("{tag}-state"));
        for private in [&home.join(".fgos"), &state] {
            fs::create_dir_all(private).unwrap();
            fs::set_permissions(private, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let id = fgos_identity::machine::mint_here(&state).unwrap().1;
        // A claim ref is signed with the machine key.
        fgos_identity::signing::mint_key(&state).unwrap();
        hold_repository(&root);
        // A confined launch's /tmp is private to it, so the worker lives where the sandbox sees the host's file.
        let worker_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "{}-{tag}",
            dir.file_name().unwrap().to_string_lossy()
        ));
        fs::create_dir_all(&worker_dir).unwrap();
        let registry = dir.join(format!("{tag}-confinement.json"));
        fs::write(
            &registry,
            r#"{"contract":"confinement-backend-registry.v1","confinementBackends":{"bwrap":{"type":"bwrap","enabled":true,"executable":"/usr/bin/bwrap"}}}"#,
        )
        .unwrap();
        let mut manifest = json!({
            "schemaVersion": 2,
            "entries": { "fgos": "target/debug/fgos" },
            "components": { "payload": { "root": ".", "digest": format!("sha256:{:x}", Sha256::digest(b"[]")) } },
            "target": { "os": "linux", "arch": "x64" },
            "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
            "files": [],
        });
        let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
        manifest["artifactDigest"] =
            json!(format!("sha256:{:x}", Sha256::digest(canonical.as_bytes())));
        let manifest_path = dir.join(format!("{tag}-manifest.json"));
        fs::write(&manifest_path, manifest.to_string()).unwrap();
        let machine = Self {
            root,
            home,
            state,
            id,
            registry,
            manifest: manifest_path,
            worker: worker_dir.join("worker.sh"),
        };
        let config = machine.home.join(".fgos/config.yaml");
        fs::write(
            &config,
            yaml(&json!({ "runner": { "executors": { "test-sh": {
                "kind": "agent", "providerModel": "node", "allowCrossProvider": true,
                "invocations": [{ "id": "cli-default", "via": "cli", "adapter": "cli-spawn",
                    "confinement": { "backend": "bwrap" },
                    "command": machine.worker.to_string_lossy(), "args": ["{prompt}"] }],
            } } } })),
        )
        .unwrap();
        fs::set_permissions(&config, fs::Permissions::from_mode(0o600)).unwrap();
        let capability = json!({ "prefer": [{ "executor": "test-sh" }], "rigor": "standard", "tier": "standard" });
        fs::write(
            machine.root.join(".fgos/config.yaml"),
            yaml(&json!({ "runner": {
                "defaultExecutor": "test-sh",
                "defaults": { "tier": "standard" },
                "modelPolicies": { "node": { "standard": "node-std", "advanced": "node-adv" } },
                "capabilities": { "coding:discover": capability, "coding:investigate": capability },
                "patterns": { "seatBinding": { "schema": 1 } },
                "loops": { "reviewed": { "maxRounds": 1, "checkersByRigor": { "standard": ["reviewer"] } } },
            } })),
        )
        .unwrap();
        machine.judge("");
        machine
    }

    /// A second clone on the same machine: the same HOME, state root and machine id, its own record. What it claims
    /// is on origin and unknown to the first clone, as a start cut off before its record leaves it.
    pub fn twin(&self, remote: &Path) -> Self {
        let dir = self.home.parent().unwrap();
        let root = dir.join("twin");
        git(
            dir,
            &[
                "clone",
                "-q",
                remote.to_str().unwrap(),
                root.to_str().unwrap(),
            ],
        );
        hold_repository(&root);
        fs::copy(
            self.root.join(".fgos/config.yaml"),
            root.join(".fgos/config.yaml"),
        )
        .unwrap();
        Self {
            root,
            home: self.home.clone(),
            state: self.state.clone(),
            id: self.id.clone(),
            registry: self.registry.clone(),
            manifest: self.manifest.clone(),
            worker: self.worker.clone(),
        }
    }

    /// Pins `other`'s key under `id`, as this machine does the first time it verifies something a machine signed.
    pub fn knows(&self, other: &Machine, id: &str) {
        let key = fgos_identity::signing::own_public_key(&other.state).unwrap();
        let print = fgos_identity::signing::fingerprint(&key).unwrap();
        let pin = fgos_identity::pins::Pin::new(id, &key, &print, "2026-01-01T00:00:00Z");
        fgos_identity::pins::record(&self.state, &pin).unwrap();
    }

    /// The discovery worker: runs `before`, then reports a clear verdict.
    pub fn judge(&self, before: &str) {
        let claim = json!({ "status": "done", "summary": "Clear", "discovery": {
            "verdict": "clear", "summary": "The door exists", "decisions": ["Extend the door"],
            "verify": "cargo test -p door", "evidence": ["src/door.rs:1 - the door"],
            "size": "light", "rigor": "low", "footprint": ["src/door.rs"],
            "valueFacts": "value-facts: effort=S risk=low level=researched evidence=one file, no contract changes" } });
        let script = format!(
            r#"#!/bin/sh
prompt="$*"
target=$(printf '%s\n' "$prompt" | grep -o 'Write structured JSON to [^ ]*result-1\.json' | head -n 1 | sed 's/^Write structured JSON to //')
[ -n "$target" ] || exit 0
{before}
dir=$(dirname "$target")
[ -d "$dir/worker-output/outbox" ] && dir="$dir/worker-output/outbox"
mkdir -p "$dir"
printf '# Report\nThe request was checked against the repository in full detail here.\n' > "$dir/report-1.md"
cat > "$dir/result-1.json" <<'CLAIM'
{claim}
CLAIM
"#
        );
        fgos_process::test_support::install_script(&self.worker, script.as_bytes());
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fgos"));
        command
            .args(args)
            .current_dir(&self.root)
            .env("HOME", &self.home)
            .env("FGOS_STATE_ROOT", &self.state)
            .env("XDG_STATE_HOME", &self.state)
            .env("FGOS_ACTIVE_RELEASE_PATH", repo_root())
            .env("FGOS_ACTIVE_MANIFEST_PATH", &self.manifest)
            .env("FGOS_CONFINEMENT_BACKEND_REGISTRY_PATH", &self.registry)
            .env("FGOS_SESSION_ID", "two-machines-test")
            .stdin(Stdio::null());
        for key in [
            "FGOS_CASE_ID",
            "FGOS_CASE_RESERVATION",
            "FGOS_HEAD_ROLE",
            "FGOS_CONFINED",
            "FGOS_DISPATCH_DEPTH",
            "FGOS_HEAD_REQUEST_SOCKET",
            "FGOS_PARENT_WRITER_ID",
            "FGOS_STATE_HOME",
            "CLAUDE_CONFIG_DIR",
            "CLAUDE_PROJECT_DIR",
            "HERDR_ENV",
            "HERDR_SOCKET_PATH",
            "HERDR_SESSION",
            "HERDR_PANE_ID",
            "HERDR_TAB_ID",
            "HERDR_WORKSPACE_ID",
        ] {
            command.env_remove(key);
        }
        command
    }

    /// Turns this machine's watcher on: a machine whose watcher is off gives the seat up.
    pub fn watch(&self) {
        // The run counts the person over projects, each by its committed id.
        data(&self.run(&["identity", "project", "--init", "--json"]));
        self.enable_watcher();
    }

    pub fn enable_watcher(&self) {
        let path = self.home.join(".fgos/config.yaml");
        let text = fs::read_to_string(&path).unwrap();
        let mut config: Value = serde_json::from_str(&text[text.find('{').unwrap()..]).unwrap();
        config["watcher"] = json!({ "enabled": true });
        fs::write(&path, yaml(&config)).unwrap();
    }

    /// Records the mappings a store sync fetches by, as setup does.
    pub fn map_events(&self) {
        use fgos_git::{RepositoryConfig, ResolveRepo};
        let driver = fgos_git::GitDriver::new(&self.state).unwrap();
        let ResolveRepo::Repository(repo) = driver.resolve_repo(&self.root, &self.root).unwrap()
        else {
            panic!("a clone is a repository")
        };
        driver
            .ensure_fetch_mapping(
                &repo,
                "origin",
                &fgos_git::publication_fetch_mappings("origin").unwrap(),
                &format!("setup-{}", self.id),
            )
            .unwrap();
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().expect("fgos runs")
    }

    pub fn discover(&self, item: &str) -> Output {
        self.run(&[
            "workflow",
            "start",
            "coding/discover",
            "--item",
            item,
            "--json",
        ])
    }

    /// Starts a discovery whose worker sleeps `seconds`, and returns once that worker was started.
    pub fn discover_slowly(&self, item: &str, seconds: u32) -> Child {
        self.judge(&format!("sleep {seconds}"));
        let start = self
            .command(&[
                "workflow",
                "start",
                "coding/discover",
                "--item",
                item,
                "--json",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(60);
        while fs::read_dir(self.root.join(".fgos/assignments")).map_or(0, |d| d.count()) == 0 {
            assert!(Instant::now() < until, "no worker was started");
            std::thread::sleep(Duration::from_millis(100));
        }
        start
    }

    /// `fgos store sync`, after the fetch mappings `fgos doctor --fix` records on a real clone.
    pub fn sync_record(&self) {
        use fgos_git::RepositoryConfig;
        let driver = fgos_git::GitDriver::new(&self.state).unwrap();
        let fgos_git::ResolveRepo::Repository(repo) =
            driver.resolve_repo(&self.root, &self.root).unwrap()
        else {
            panic!("a repository")
        };
        let mappings = fgos_git::publication_fetch_mappings("origin").unwrap();
        driver
            .ensure_fetch_mapping(&repo, "origin", &mappings, "test-mapping")
            .unwrap();
        data(&self.run(&["store", "sync", "--json"]));
    }

    pub fn keep(&self) -> Value {
        data(&self.run(&["keeper", "run", "--json"]))
    }

    /// `internal claim-head` of a discussion: the one JSON line.
    pub fn claim_head(&self, dir: &str, head: &str) -> Value {
        let out = self.run(&[
            "internal",
            "claim-head",
            "--discussion",
            dir,
            "--head",
            head,
            "--json",
        ]);
        serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", said(&out)))
    }

    /// The case runs and unit runs this machine ever recorded: each worker start leaves both.
    pub fn started(&self) -> usize {
        ["workflow-runs", "assignments"]
            .iter()
            .map(|dir| {
                fs::read_dir(self.root.join(".fgos").join(dir))
                    .map(|entries| entries.count())
                    .unwrap_or(0)
            })
            .sum()
    }
}

impl World {
    pub fn new(tag: &str) -> Self {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("two-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let remote = dir.join("origin.git");
        git(
            &dir,
            &[
                "init",
                "-q",
                "--bare",
                "-b",
                "main",
                remote.to_str().unwrap(),
            ],
        );
        let seed = dir.join("seed");
        git(&dir, &["clone", "-q", remote.to_str().unwrap(), "seed"]);
        git(&seed, &["config", "user.email", "two@test.local"]);
        git(&seed, &["config", "user.name", "Two Machines"]);
        fs::write(seed.join(".gitignore"), ".fgos/\n").unwrap();
        git(&seed, &["add", ".gitignore"]);
        git(&seed, &["commit", "-q", "-m", "initial"]);
        git(&seed, &["push", "-q", "origin", "HEAD:main"]);

        let a = Machine::prepare(&dir, &remote, "a");
        let row = dir.join("row.json");
        fs::write(
            &row,
            json!({ "title": "Open the door", "why": "Nobody opens it.", "doneWhen": "The door opens alone.",
                "notes": "fixture", "area": "workflow" })
            .to_string(),
        )
        .unwrap();
        let added = data(&a.run(&["backlog", "add", "--input", row.to_str().unwrap(), "--json"]));
        let item = added["id"].as_str().expect("a row id").to_string();

        // The second machine learns the row the way any machine does: from the record, synced over origin.
        a.sync_record();
        let b = Machine::prepare(&dir, &remote, "b");
        b.sync_record();
        Self { remote, a, b, item }
    }

    pub fn claim_ref(&self, id: &str) -> Option<String> {
        let out = git(
            &self.remote,
            &[
                "for-each-ref",
                "--format=%(refname)",
                &format!("refs/fgos/claims/discussion/{id}"),
            ],
        );
        (!out.is_empty()).then_some(out)
    }

    /// Puts on origin the claim a start of machine `a` took and never recorded.
    pub fn claim_unrecorded(&self) {
        let twin = self.a.twin(&self.remote);
        data(&twin.run(&[
            "backlog",
            "claim",
            &format!("discussion:{}", self.item),
            "--holder",
            &format!("discover:{}", self.item),
            "--why",
            "cut off before the record",
            "--json",
        ]));
        assert!(self.claim_ref(&self.item).is_some(), "origin holds it");
    }

    /// A start on machine `b` that must be refused for the claim machine `a` holds, with nothing started.
    pub fn b_is_refused(&self) {
        let out = self.b.discover(&self.item);
        assert!(!out.status.success(), "{}", said(&out));
        assert!(
            said(&out).contains(&format!("held-other-machine:{}", self.a.id)),
            "{}",
            said(&out)
        );
        assert_eq!(self.b.started(), 0);
    }

    /// A start on machine `b` once the claim is free: origin's trunk already answers the row, so nothing starts,
    /// although `b`'s own trunk has not seen it, and the claim is given back.
    pub fn b_finds_it_done(&self) {
        let answer = data(&self.b.discover(&self.item));
        assert_eq!(answer["written"], false, "{answer}");
        assert!(
            answer["discussion"]
                .as_str()
                .is_some_and(|path| path.ends_with("DISCUSSION.md")),
            "{answer}"
        );
        assert!(!self.b.root.join("plans/discussions").exists());
        assert_eq!(
            fs::read_dir(self.b.root.join(".fgos/assignments")).map_or(0, |d| d.count()),
            0,
            "no worker on the second machine"
        );
        assert_eq!(self.claim_ref(&self.item), None);
    }
}
