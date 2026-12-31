//! Two machines and one origin: two clones, each with its own HOME, state root and machine id, over one bare remote.
//! A start takes its claim on origin before anything of it exists, so the second machine starts nothing. The states a
//! killed start leaves behind are each recovered: a claim ref the record never got (claimed from a second clone of the
//! same machine, whose record is its own), a worker still running after its start was killed (a real kill), and a
//! landed discussion whose claim was not given back (origin refusing the delete). The git driver runs no hook of a
//! remote, so a push cannot be interrupted from one. No head session is started; the discovery worker is a script.
#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", said(&out));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn data(out: &Output) -> Value {
    assert!(out.status.success(), "{}", said(out));
    let value: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", said(out)));
    value.get("data").cloned().unwrap_or(value)
}

fn yaml(value: &Value) -> String {
    format!(
        "# @fgos:v1\n\n{}\n",
        serde_json::to_string_pretty(value).unwrap()
    )
}

/// What an initialised repository holds before its first append: the store's lock directory, 0700, and the
/// activation fence.
fn hold_repository(root: &Path) {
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

struct Machine {
    root: PathBuf,
    home: PathBuf,
    state: PathBuf,
    id: String,
    registry: PathBuf,
    manifest: PathBuf,
    worker: PathBuf,
}

/// The bare origin and the two machines, with one backlog row both know and machine `a` added.
struct World {
    remote: PathBuf,
    a: Machine,
    b: Machine,
    item: String,
}

impl Machine {
    fn prepare(dir: &Path, remote: &Path, tag: &str) -> Self {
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
    fn twin(&self, remote: &Path) -> Self {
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

    /// The discovery worker: runs `before`, then reports a clear verdict.
    fn judge(&self, before: &str) {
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

    fn command(&self, args: &[&str]) -> Command {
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

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().expect("fgos runs")
    }

    fn discover(&self, item: &str) -> Output {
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
    fn discover_slowly(&self, item: &str, seconds: u32) -> Child {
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
    fn sync_record(&self) {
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

    fn keep(&self) -> Value {
        data(&self.run(&["keeper", "run", "--json"]))
    }

    /// `internal claim-head` of a discussion: the one JSON line.
    fn claim_head(&self, dir: &str, head: &str) -> Value {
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
    fn started(&self) -> usize {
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
    fn new(tag: &str) -> Self {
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

    fn claim_ref(&self, id: &str) -> Option<String> {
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
    fn claim_unrecorded(&self) {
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
    fn b_is_refused(&self) {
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
    fn b_finds_it_done(&self) {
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

#[test]
fn a_claim_pushed_and_never_recorded_keeps_the_other_machine_out_and_is_adopted() {
    let world = World::new("adopt");
    world.claim_unrecorded();
    // The start that pushed it had moved its own ref first.
    let name = format!("refs/fgos/claims/discussion/{}", world.item);
    git(
        &world.a.root,
        &["fetch", "-q", "origin", &format!("{name}:{name}")],
    );
    world.b_is_refused();

    // The same machine's next start finds its own claim and carries on.
    let answer = data(&world.a.discover(&world.item));
    assert_eq!(answer["verdict"], "clear", "{answer}");
    assert_eq!(world.claim_ref(&world.item), None, "the end gives it back");
    world.b_finds_it_done();
}

#[test]
fn a_claim_pushed_and_never_recorded_is_given_back_by_its_machines_keeper() {
    let world = World::new("sweep");
    world.claim_unrecorded();
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");
    assert_eq!(world.a.started(), 0, "{report}");
}

#[test]
fn a_start_killed_while_its_worker_runs_keeps_its_claim_until_the_run_is_over() {
    let world = World::new("running");
    let mut start = world.a.discover_slowly(&world.item, 20);
    start.kill().unwrap();
    start.wait().unwrap();
    assert!(
        world.claim_ref(&world.item).is_some(),
        "the record holds it"
    );
    world.b_is_refused();
    let until = Instant::now() + Duration::from_secs(120);
    loop {
        let report = world.a.keep();
        if world.claim_ref(&world.item).is_none() {
            break;
        }
        assert!(Instant::now() < until, "never given back: {report}");
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[test]
fn a_landed_discovery_whose_claim_was_left_starts_nothing_on_the_machine_whose_trunk_is_behind() {
    let world = World::new("land");
    let start = world.a.discover_slowly(&world.item, 5);
    // Another writer's lock on the claim ref: origin refuses the delete the end of the start asks for.
    let lock = world
        .remote
        .join(format!("refs/fgos/claims/discussion/{}.lock", world.item));
    fs::write(&lock, "").unwrap();
    let answer = data(&start.wait_with_output().unwrap());
    assert_eq!(answer["verdict"], "clear", "{answer}");
    assert!(world.claim_ref(&world.item).is_some(), "not given back");
    world.b_is_refused();

    fs::remove_file(&lock).unwrap();
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");
    world.b_finds_it_done();
}

// A claim no write ended: the plan of its discussion already left the planner's hands when the claim was found.
#[test]
fn a_keeper_run_gives_back_a_gone_planners_claim_once_its_plan_left_its_hands() {
    let world = World::new("planner");
    let dir = "ds-aaaaaaaaaa-door";
    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "settled",
        "--json",
    ]));
    assert_eq!(
        world.a.claim_head(dir, "head:planner-door")["claim"],
        "claimed"
    );
    let report = world.a.keep();
    assert!(world.claim_ref(dir).is_some(), "no plan yet: {report}");

    let plan = world.a.root.join("plans/261226-0000-door");
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        format!(
            "---\ncontract: plan-v1\ntitle: door\nstatus: done\npriority: P2\nsource:\n  - plans/discussions/{dir}/DISCUSSION.md\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Door\n"
        ),
    )
    .unwrap();
    git(&world.a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    git(&world.a.root, &["add", "plans/261226-0000-door"]);
    git(&world.a.root, &["commit", "-q", "-m", "plan"]);
    git(&world.a.root, &["push", "-q", "origin", "HEAD:main"]);
    let report = world.a.keep();
    assert_eq!(world.claim_ref(dir), None, "{report}");
}

// A close appends the release before it deletes the claim ref: a delete origin refuses, or a process that dies
// between the two, leaves a ref no claim of the record names.
#[test]
fn close_plan_claim_ref_left_on_origin_is_given_back_by_the_keeper() {
    let world = World::new("close-left");
    let dir = "261226-0000-door";
    let address = format!("plan:{dir}");
    let plan = world.a.root.join("plans").join(dir);
    fs::create_dir_all(&plan).unwrap();
    fs::write(
        plan.join("plan.md"),
        "---\ncontract: plan-v1\nstatus: running\nsource: []\n---\n\n# Door\n",
    )
    .unwrap();
    git(&world.a.root, &["pull", "-q", "--rebase", "origin", "main"]);
    git(&world.a.root, &["add", "plans/261226-0000-door"]);
    git(&world.a.root, &["commit", "-q", "-m", "plan"]);
    git(&world.a.root, &["push", "-q", "origin", "HEAD:main"]);
    data(&world.a.run(&[
        "backlog", "claim", &address, "--holder", "lead:S1", "--json",
    ]));
    let reference = format!("refs/fgos/claims/plan/{dir}");
    let held = || git(&world.remote, &["for-each-ref", &reference]);
    let lock = world.remote.join(format!("{reference}.lock"));
    fs::write(&lock, "").unwrap();

    let answer = data(
        &world
            .a
            .run(&["backlog", "set", &address, "--status", "done", "--json"]),
    );
    assert!(answer["claimRefLeft"].is_string(), "{answer}");
    assert!(!held().is_empty(), "the ref is left");

    fs::remove_file(&lock).unwrap();
    let report = world.a.keep();
    assert_eq!(held(), "", "{report}");
}

// The pin sits on the row only: its discussion address carries none of its own.
#[test]
fn a_row_pinned_elsewhere_refuses_the_claim_of_its_discussion_address() {
    let world = World::new("pin");
    data(&world.a.run(&[
        "backlog",
        "set",
        &world.item,
        "--host",
        &world.b.id,
        "--json",
    ]));
    let pinned = format!("held-other-machine:{}", world.b.id);
    let out = world.a.discover(&world.item);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(said(&out).contains(&pinned), "{}", said(&out));
    let refused = world.a.claim_head(&world.item, "head:shaper-door");
    assert_eq!(refused["code"], pinned, "{refused}");
    assert_eq!(world.claim_ref(&world.item), None);
    assert_eq!(world.a.started(), 0);
}

#[test]
fn a_shaper_claim_excludes_the_other_machine_until_its_discussion_is_paused() {
    let world = World::new("shaper");
    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    assert_eq!(world.a.claim_head(dir, "head:shaper-door")["claim"], "ours");
    let refused = world.b.claim_head(dir, "head:shaper-other");
    assert_eq!(
        refused["code"],
        format!("held-other-machine:{}", world.a.id),
        "{refused}"
    );
    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "paused",
        "--json",
    ]));
    assert_eq!(world.claim_ref(dir), None);
    assert_eq!(
        world.b.claim_head(dir, "head:shaper-other")["claim"],
        "claimed"
    );
}

// Why no existing test proves it: a shaper's claim of a row is the reservation against discovery, and it ends on the
// discussions that shaper claimed, not on a status of its own.
#[test]
fn a_shapers_row_claim_keeps_discovery_off_it_until_the_discussion_that_shaper_claimed_is_paused() {
    let world = World::new("shaper-row");
    let claim_row = |machine: &Machine| {
        let out = machine.run(&[
            "internal",
            "claim-head",
            "--row",
            &world.item,
            "--head",
            "head:shaper-door",
            "--json",
        ]);
        serde_json::from_slice::<Value>(&out.stdout).unwrap_or_else(|_| panic!("{}", said(&out)))
    };
    assert_eq!(claim_row(&world.a)["claim"], "claimed");
    assert_eq!(claim_row(&world.a)["claim"], "ours");
    assert_eq!(
        claim_row(&world.b)["code"],
        format!("held-other-machine:{}", world.a.id)
    );
    let out = world.a.discover(&world.item);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(
        said(&out).contains("held-claimed:head:shaper-door"),
        "{}",
        said(&out)
    );
    world.b_is_refused();

    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    let report = world.a.keep();
    assert!(world.claim_ref(&world.item).is_some(), "open: {report}");
    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "paused",
        "--json",
    ]));
    assert_eq!(world.claim_ref(dir), None, "the write gives it back");
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");
    assert_eq!(world.a.started(), 0, "{report}");
}

/// `internal claim-head` with `args`, for `head`: the one JSON line.
fn claim_as(machine: &Machine, args: &[&str], head: &str) -> Value {
    let mut argv = vec!["internal", "claim-head"];
    argv.extend_from_slice(args);
    argv.extend(["--head", head, "--json"]);
    let out = machine.run(&argv);
    serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}", said(&out)))
}

/// Gives back the claim `head` holds on `discussion:<name>`.
fn release_as(machine: &Machine, name: &str, head: &str) {
    data(&machine.run(&[
        "backlog",
        "claim",
        &format!("discussion:{name}"),
        "--holder",
        head,
        "--release",
        "--reason",
        "test",
        "--json",
    ]));
}

fn set_discussion(machine: &Machine, dir: &str, status: &str) {
    data(&machine.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        status,
        "--json",
    ]));
}

// Why no existing test proves it: a head bound to a discussion of the row it opened on holds two claims, taken and
// given back together.
#[test]
fn a_head_bound_to_a_discussion_of_its_row_claims_both_or_neither_and_the_row_ends_with_the_discussion(
) {
    let world = World::new("row-both");
    let head = "head:shaper-door";
    let both = |dir: &str| claim_as(&world.a, &["--row", &world.item, "--discussion", dir], head);
    let taken = "ds-bbbbbbbbbb-taken";
    world.a.claim_head(taken, "head:shaper-other");

    let refused = both(taken);
    assert_eq!(
        refused["code"], "held-claimed:head:shaper-other",
        "{refused}"
    );
    assert_eq!(world.claim_ref(&world.item), None, "the row is given back");

    claim_as(&world.a, &["--row", &world.item], head);
    assert_eq!(both(taken)["code"], "held-claimed:head:shaper-other");
    assert!(
        world.claim_ref(&world.item).is_some(),
        "a row the head already held is kept"
    );
    release_as(&world.a, &world.item, head);

    // A head that already holds its discussion takes the row: the row still ends with that discussion.
    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(world.a.claim_head(dir, head)["claim"], "claimed");
    assert_eq!(both(dir)["claim"], "claimed");
    assert_eq!(both(dir)["claim"], "ours");
    assert_eq!(
        claim_as(&world.b, &["--row", &world.item], head)["code"],
        format!("held-other-machine:{}", world.a.id)
    );
    let recorded = git(
        &world.remote,
        &[
            "log",
            "-1",
            "--format=%B",
            &format!("refs/fgos/claims/discussion/{}", world.item),
        ],
    );
    assert!(
        recorded.contains(&format!("discussion:{dir}")),
        "{recorded}"
    );
    let report = world.a.keep();
    assert!(world.claim_ref(&world.item).is_some(), "open: {report}");
    set_discussion(&world.a, dir, "paused");
    let report = world.a.keep();
    assert_eq!(world.claim_ref(&world.item), None, "{report}");

    let settled = "ds-cccccccccc-settled";
    set_discussion(&world.a, settled, "settled");
    let refused = both(settled);
    assert_eq!(refused["code"], "discussion-not-open", "{refused}");
    assert_eq!(world.claim_ref(&world.item), None, "the row is given back");
}

// Why no existing test proves it: a release cut off after its ref delete leaves the record naming a holder origin
// does not, and a start must not take that record for a reservation.
#[test]
fn a_recorded_claim_origin_no_longer_holds_is_taken_again_or_refused() {
    let world = World::new("claim-lapsed");
    let dir = "ds-aaaaaaaaaa-door";
    let head = "head:shaper-door";
    for (flag, address) in [("--row", world.item.as_str()), ("--discussion", dir)] {
        let args = [flag, address];
        let reference = format!("refs/fgos/claims/discussion/{address}");
        let lose = || git(&world.remote, &["update-ref", "-d", &reference]);
        assert_eq!(claim_as(&world.a, &args, head)["claim"], "claimed");

        lose();
        assert_eq!(claim_as(&world.a, &args, head)["claim"], "claimed");
        assert!(world.claim_ref(address).is_some(), "the ref is back");

        lose();
        assert_eq!(claim_as(&world.b, &args, head)["claim"], "claimed");
        assert_eq!(
            claim_as(&world.a, &args, head)["code"],
            format!("held-other-machine:{}", world.b.id),
            "{address}"
        );
    }
}

// Why no existing test proves it: one row whose claim cannot be read must not keep every other ended claim held.
#[test]
fn a_row_claim_the_keeper_cannot_read_is_reported_and_the_other_ended_claims_are_still_given_back()
{
    let world = World::new("row-unreadable");
    claim_as(&world.a, &["--row", &world.item], "head:shaper-door");
    // Sorts after every row address, so the pass reaches it after the row that fails.
    data(&world.a.run(&[
        "backlog",
        "claim",
        "discussion:zz-later",
        "--holder",
        "discover:zz-later",
        "--why",
        "test",
        "--json",
    ]));
    let commit = git(&world.remote, &["rev-parse", "main"]);
    git(
        &world.remote,
        &[
            "update-ref",
            &format!("refs/fgos/claims/discussion/{}", world.item),
            &commit,
        ],
    );
    let report = world.a.keep();
    assert_eq!(world.claim_ref("zz-later"), None, "{report}");
    assert!(report.to_string().contains(&world.item), "{report}");
}

// Why no existing test proves it: which head opens on a row is read from the workflow and its route table, so the
// same binary answers differently for a project that declares otherwise.
#[test]
fn which_head_opens_on_a_row_follows_the_runner_and_route_the_project_declares() {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap().flatten() {
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let shipped = repo_root().join("domains/coding");
    let shape = fs::read_to_string(shipped.join("workflows/shape.yaml")).unwrap();
    let registry = fs::read_to_string(shipped.join("registry.yaml")).unwrap();
    let runner = "runner: { kind: role, ref: shaper,";
    let route = "discuss: coding/shape";
    assert!(shape.contains(runner) && registry.contains(route));
    for (tag, file, text, coach_opens) in [
        (
            "runner",
            "workflows/shape.yaml",
            shape.replace(runner, "runner: { kind: role, ref: coach,"),
            true,
        ),
        (
            "route",
            "registry.yaml",
            registry.replace(route, "discuss: coding/plan"),
            false,
        ),
    ] {
        let world = World::new(&format!("row-{tag}"));
        let row = ["--row", world.item.as_str()];
        let domain = world.a.root.join("domains/coding");
        copy(&shipped, &domain);
        fs::write(domain.join(file), text).unwrap();
        if coach_opens {
            // The shaper stays bound to the owner's approval through a workflow no word leads to; without it the
            // move would loosen a law and need the owner to compile.
            let kept = shape.replace("\nid: coding/shape\n", "\nid: coding/shape-kept\n");
            assert_ne!(kept, shape);
            fs::write(domain.join("workflows/shape-kept.yaml"), kept).unwrap();
        }
        // Compiled by the binary itself, against the same payload it reads.
        data(&world.a.run(&["workflow", "compile", "--json"]));

        let refused = claim_as(&world.a, &row, "head:shaper-door");
        assert_eq!(refused["code"], "claim-usage", "{tag}: {refused}");
        // Only a head that opens on rows may claim a row together with its discussion.
        let pair = [
            "--row",
            world.item.as_str(),
            "--discussion",
            "ds-aaaaaaaaaa-door",
        ];
        let coach = claim_as(&world.a, &pair, "head:coach-door");
        let expected = if coach_opens {
            json!({ "claim": "claimed" })
        } else {
            json!({ "code": "claim-usage" })
        };
        assert_eq!(coach, expected, "{tag}");
        if coach_opens {
            release_as(&world.a, &world.item, "head:coach-door");
        }
        // The same row, the same binary, the shipped declarations: the shaper's.
        fs::remove_dir_all(world.a.root.join("domains")).unwrap();
        assert_eq!(
            claim_as(&world.a, &row, "head:shaper-door")["claim"],
            "claimed",
            "{tag}"
        );
    }
}

#[test]
fn a_heartbeat_publishes_what_the_machine_can_take_for_the_other_to_read() {
    let world = World::new("rooms");
    data(&world.a.run(&["identity", "project", "--init", "--json"]));
    // The watcher is switched on for the machine, in its own config.
    let config = world.a.home.join(".fgos/config.yaml");
    let text = fs::read_to_string(&config).unwrap();
    let mut doc: Value = serde_json::from_str(text.split_once("\n\n").unwrap().1).unwrap();
    doc["watcher"] = json!({ "enabled": true });
    fs::write(&config, yaml(&doc)).unwrap();

    data(&world.a.run(&["presence", "heartbeat", "--json"]));

    let message = git(
        &world.remote,
        &[
            "log",
            "-1",
            "--format=%B",
            &format!("refs/fgos/presence/{}", world.a.id),
        ],
    );
    let record: Value = serde_json::from_str(&message).unwrap_or_else(|_| panic!("{message}"));
    for kind in ["lead", "fast-lead", "planner", "worker", "session"] {
        assert!(record["rooms"][kind].is_u64(), "{kind}: {record}");
    }
    assert!(record["plannersAndLeads"].is_u64(), "{record}");
    assert!(record["freeLeads"].is_u64(), "{record}");
    // The fast-lane reserve is apart from the lead places, and nothing runs.
    assert!(record["rooms"]["fast-lead"].as_u64() > Some(0), "{record}");
}
