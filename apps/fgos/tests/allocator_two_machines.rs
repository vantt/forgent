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

#[path = "support/allocation_ledger.rs"]
mod allocation_ledger;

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

    /// Turns this machine's watcher on: a machine whose watcher is off gives the seat up.
    fn watch(&self) {
        // The run counts the person over projects, each by its committed id.
        data(&self.run(&["identity", "project", "--init", "--json"]));
        self.enable_watcher();
    }

    fn enable_watcher(&self) {
        let path = self.home.join(".fgos/config.yaml");
        let text = fs::read_to_string(&path).unwrap();
        let mut config: Value = serde_json::from_str(&text[text.find('{').unwrap()..]).unwrap();
        config["watcher"] = json!({ "enabled": true });
        fs::write(&path, yaml(&config)).unwrap();
    }

    /// Records the mappings an events sync fetches by, as setup does.
    fn map_events(&self) {
        use fgos_git::{Inspect, RepositoryConfig, ResolveRepo};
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

        // The second machine learns the row the way any machine does: from the files a checkpoint landed.
        data(&a.run(&["backlog", "checkpoint", "--json"]));
        let b = Machine::prepare(&dir, &remote, "b");
        let rows = fs::read_dir(b.root.join("plans/backlog")).unwrap();
        let row = rows.flatten().next().expect("the row file").file_name();
        data(&b.run(&[
            "backlog",
            "import",
            &format!("plans/backlog/{}", row.to_string_lossy()),
            "--json",
        ]));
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

fn ledger(machine: &Machine) -> Vec<fgos_supervision::ledger::Event> {
    allocation_ledger::events(&machine.root, &machine.state)
}

fn entries(machine: &Machine) -> Vec<fgos_supervision::ledger::Entry> {
    allocation_ledger::entries(&machine.root, &machine.state)
}

impl World {
    /// The machine the seat on origin names.
    fn seat_holder(&self) -> Option<String> {
        let reference = "refs/fgos/allocator/seat";
        if git(&self.remote, &["for-each-ref", reference]).is_empty() {
            return None;
        }
        let commit = git(&self.remote, &["cat-file", "commit", reference]);
        let doc: Value = serde_json::from_str(commit.split_once("\n\n")?.1).unwrap();
        doc["host"].as_str().map(str::to_owned)
    }
}

#[test]
fn one_machine_holds_the_seat_and_a_claim_has_one_entry_until_it_ends() {
    use fgos_supervision::ledger::Status;
    let world = World::new("entries");
    world.a.watch();
    world.b.watch();
    let dir = "ds-aaaaaaaaaa-door";
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    let open = entries(&world.a);
    assert_eq!(open.len(), 1, "the claim door wrote it: {open:?}");
    assert_eq!(
        (open[0].status, open[0].machine.as_str(), open[0].adopted),
        (Status::Running, world.a.id.as_str(), false)
    );
    assert_eq!(open[0].phase.artifact, format!("discussion:{dir}"));
    // A rotation or a wake of the same head takes its claim again through the same door: no second entry.
    assert_eq!(world.a.claim_head(dir, "head:shaper-door")["claim"], "ours");
    assert_eq!(entries(&world.a), open);

    let report = world.a.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()), "{report}");
    let written = ledger(&world.a).len();
    let report = world.a.keep();
    assert_eq!(
        ledger(&world.a).len(),
        written,
        "an unchanged decision appends nothing: {report}"
    );

    // The other machine writes no assignment while the first holds the seat.
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()), "{report}");
    assert!(ledger(&world.b)
        .iter()
        .all(|e| !matches!(e.body, fgos_supervision::ledger::Body::Assigned(_))));

    data(&world.a.run(&[
        "backlog",
        "set",
        &format!("discussion:{dir}"),
        "--status",
        "paused",
        "--json",
    ]));
    let ended = entries(&world.a);
    assert_eq!(ended.len(), 1, "{ended:?}");
    assert_eq!(ended[0].status, Status::Done);
}

#[test]
fn a_discovery_leaves_one_entry_that_ends_as_its_work_did() {
    use fgos_supervision::ledger::{FailReason, Status};
    let world = World::new("discovery-entry");
    // Its start and its worker are cut off: the keeper gives the claim back as failed work.
    let mut start = world.a.discover_slowly(&world.item, 3);
    start.kill().unwrap();
    start.wait().unwrap();
    let open = entries(&world.a);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0].phase.item, world.item);
    assert_eq!(open[0].status, Status::Running);
    let until = Instant::now() + Duration::from_secs(120);
    loop {
        let report = world.a.keep();
        if world.claim_ref(&world.item).is_none() {
            break;
        }
        assert!(Instant::now() < until, "never given back: {report}");
        std::thread::sleep(Duration::from_secs(2));
    }
    let ended = entries(&world.a);
    assert_eq!(ended.len(), 1, "{ended:?}");
    assert_eq!(ended[0].status, Status::Failed);
    assert_eq!(ended[0].reason, Some(FailReason::Error));

    world.a.judge("");
    let answer = data(&world.a.discover(&world.item));
    assert_eq!(answer["verdict"], "clear", "{answer}");
    // The case and its activities ran, and none of them has an entry of its own: one for each claim of the phase.
    assert!(world.a.started() > 1, "the case and its activity runs");
    let after = entries(&world.a);
    assert_eq!(after.len(), 2, "{after:?}");
    assert!(
        after.iter().all(|e| e.phase.item == world.item),
        "{after:?}"
    );
    assert_eq!(
        after.iter().filter(|e| e.status == Status::Done).count(),
        1,
        "{after:?}"
    );
}

#[test]
fn the_seat_holder_records_what_it_decides_and_the_start_runs_under_that_entry() {
    let world = World::new("decides");
    world.a.watch();
    data(
        &world
            .a
            .run(&["backlog", "set", &world.item, "--ceiling", "plan", "--json"]),
    );
    let report = world.a.keep();
    let events = ledger(&world.a);
    let listed: Vec<_> = events
        .iter()
        .filter_map(|e| match &e.body {
            fgos_supervision::ledger::Body::Assigned(a) => Some(a),
            _ => None,
        })
        .collect();
    assert_eq!(listed.len(), 1, "{report} {events:?}");
    assert_eq!(listed[0].machine, world.a.id);
    let digest = listed[0].decision.snapshot.clone().unwrap();
    let kept = world
        .a
        .root
        .join(format!(".fgos/runtime/allocator/snapshots/{digest}.json"));
    assert!(kept.is_file(), "the snapshot it was decided on is kept");
}

// A holder that is alive but cannot decide does not renew its seat, and another machine takes it.
#[test]
fn a_holder_whose_run_fails_loses_the_seat() {
    let world = World::new("fails");
    // Without the project's committed id the person cannot be counted: every run of `a` fails after the seat.
    world.a.enable_watcher();
    world.b.watch();
    world.a.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()));
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.a.id.clone()), "{report}");

    // The takeover limit passes on `b`'s own clock: its first sight of the value is dated back past it.
    let seen = world.b.state.join("supervision/seat-seen.d");
    let mark = fs::read_dir(seen).unwrap().flatten().next().unwrap().path();
    let text = fs::read_to_string(&mark).unwrap();
    let (tip, at) = text.trim().split_once(' ').unwrap();
    fs::write(
        &mark,
        format!("{tip} {}\n", at.parse::<u64>().unwrap() - 7200),
    )
    .unwrap();
    world.a.keep();
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.b.id.clone()), "{report}");

    // A machine that knows it runs none gives the seat up at once.
    let path = world.b.home.join(".fgos/config.yaml");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.replace("\"enabled\": true", "\"enabled\": false"),
    )
    .unwrap();
    world.b.keep();
    assert_eq!(world.seat_holder(), Some(String::new()));
}

#[test]
fn two_projects_keep_their_own_seat_and_ledger() {
    let (one, two) = (World::new("project-one"), World::new("project-two"));
    one.a.watch();
    two.b.watch();
    let dir = "ds-aaaaaaaaaa-door";
    one.a.claim_head(dir, "head:shaper-door");
    one.a.keep();
    two.b.keep();
    assert_eq!(one.seat_holder(), Some(one.a.id.clone()));
    assert_eq!(two.seat_holder(), Some(two.b.id.clone()));
    assert_eq!(entries(&one.a).len(), 1);
    assert_eq!(entries(&two.b), []);
}

#[test]
fn a_takeover_ends_the_gone_machines_entry_as_machine_lost_and_opens_one() {
    use fgos_supervision::ledger::{FailReason, Status};
    let world = World::new("takeover");
    world.a.watch();
    world.b.watch();
    let dir = "ds-aaaaaaaaaa-door";
    let address = format!("discussion:{dir}");
    assert_eq!(
        world.a.claim_head(dir, "head:shaper-door")["claim"],
        "claimed"
    );
    data(&world.a.run(&["presence", "heartbeat", "--json"]));
    // The entry of `a` reaches `b` as any event does.
    world.a.map_events();
    world.b.map_events();
    data(&world.a.run(&["events", "sync", "--json"]));
    data(&world.b.run(&["events", "sync", "--json"]));
    let take = || {
        world.b.run(&[
            "backlog",
            "claim",
            &address,
            "--holder",
            "head:shaper-other",
            "--take-over",
            "--json",
        ])
    };
    // The first look is what the limit counts from, on `b`'s own clock; date it back past the limit.
    let out = take();
    assert!(said(&out).contains("holder-fresh"), "{}", said(&out));
    let mut dated = 0;
    for origin in fs::read_dir(world.b.state.join("identity/presence-seen")).unwrap() {
        let path = origin.unwrap().path().join(&world.a.id);
        let mut seen: fgos_identity::presence::Seen =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        seen.first_seen_secs -= 7200;
        fs::write(&path, serde_json::to_vec(&seen).unwrap()).unwrap();
        dated += 1;
    }
    assert!(dated > 0, "nothing to date back");
    data(&take());

    let after = entries(&world.b);
    let told: Vec<_> = after
        .iter()
        .map(|e| (e.machine.clone(), e.status, e.reason))
        .collect();
    assert_eq!(after.len(), 2, "{told:?}");
    assert!(
        told.contains(&(
            world.a.id.clone(),
            Status::Failed,
            Some(FailReason::MachineLost)
        )),
        "{told:?}"
    );
    assert!(
        told.contains(&(world.b.id.clone(), Status::Running, None)),
        "{told:?}"
    );
}

// An event this release cannot read makes the history unreadable as a whole.
#[test]
fn an_unreadable_history_gives_no_decision_and_leaves_the_seat_to_another_machine() {
    use fgos_store_core::ports::ledger::{EventInput, Ledger as _};
    let world = World::new("unreadable");
    world.a.watch();
    world.b.watch();
    data(
        &world
            .a
            .run(&["backlog", "set", &world.item, "--ceiling", "plan", "--json"]),
    );
    allocation_ledger::open_unfolded(&world.a.root, &world.a.state)
        .append(&[EventInput {
            event_type: fgos_supervision::ledger::ENTRY.to_owned(),
            schema_version: 1,
            payload: json!({}),
            ts: fgos_identity::text::iso_utc_now(),
        }])
        .unwrap();

    let report = world.a.keep();
    assert_eq!(world.seat_holder(), None, "{report}");
    let queue = data(&world.a.run(&["supervisor", "queue", "--json"])).to_string();
    assert!(
        queue.contains("allocator failed: store-integrity"),
        "{queue} {report}"
    );
    let report = world.b.keep();
    assert_eq!(world.seat_holder(), Some(world.b.id.clone()), "{report}");
}
