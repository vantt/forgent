//! The supervision verbs as processes: `watcher tick`, `supervisor wake|plans|queue|handled|done`, `land`, `slots`,
//! the confined call of a contract verb through a request socket, and the supervision doctor rows. Every
//! rule behind a verb (detection, the queue, the wake rule, the landing, the lane view) is owned by the
//! `fgos-supervision` and run-supervisor crates; this file proves the wiring of the binary over them, on a real
//! repository with a bare remote and a private state root.
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/identity_log.rs"]
mod identity_log;

#[path = "support/allocation_ledger.rs"]
mod allocation_ledger;

#[path = "support/store_fixture.rs"]
mod store_fixture;
use store_fixture::host as store_host;

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

fn fgos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fgos"))
}

const SESSION: &str = "00000000-0000-4000-8000-0000000000bb";
const PROJECT_ID: &str = "0123456789abcdef0123456789abcdef";
const PLAN: &str = "260101-0000-demo";
const DEFINITION: &str = "defs/discussion-settled.query.json";

fn git(dir: &Path, args: &[&str]) -> String {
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
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// A stub coding pack: writes each argument on a line of `argv` and its standard input to `stdin`, prints the test's
/// `answer` and exits with the test's `code`, both files beside the release.
const STUB_PACK: &str = r#"#!/bin/sh
out="$(dirname "$0")/.."
: > "$out/argv"
for a in "$@"; do printf '%s\n' "$a" >> "$out/argv"; done
cat > "$out/stdin"
if [ -f "$out/hook" ]; then . "$out/hook"; fi
cat "$out/answer"
exit "$(cat "$out/code")"
"#;

const PACK_YAML: &str = "contract: domain-pack.v1\nname: coding\nversion: 9.9.9\nbinary: fgos-coding\nverbs:\n- name: plan\n  invoke: fgos coding plan check\n  description: A fixture verb.\n  subcommands:\n    check:\n      description: Check.\nplanModel:\n  contract: plan-v1\n  files: plans/*/plan.md\n  check: plan check\n";

/// The repository's own coding pack manifest: the plan model the guard's wiring proofs run under.
const OWN_CODING_PACK: &str = include_str!("../../../domains/coding/pack.yaml");

/// The stub coding pack with `PACK_YAML` as its manifest.
const STUB_CODING: &[(&str, &str)] = &[("coding", PACK_YAML)];

/// A release with no Node: one content payload over the whole release tree, which declares no files (contract
/// release-manifest section 10), or only the packs `packs` names, each `(name, manifest)` with the stub as its binary.
fn release(root: &Path, packs: &[(&str, &str)]) {
    let dir = root.join("release");
    fs::create_dir_all(&dir).unwrap();
    let mut entries = serde_json::json!({ "fgos": "target/debug/fgos" });
    let mut files = Vec::new();
    let mut shipped = serde_json::Map::new();
    for (name, manifest) in packs {
        let (yaml, bin) = (
            format!("domains/{name}/pack.yaml"),
            format!("bin/fgos-{name}"),
        );
        fs::create_dir_all(dir.join(format!("domains/{name}"))).unwrap();
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join(&yaml), manifest).unwrap();
        fgos_process::test_support::install_script(&dir.join(&bin), STUB_PACK.as_bytes());
        for (path, bytes, mode, class) in [
            (&yaml, *manifest, "644", "immutable-doc"),
            (&bin, STUB_PACK, "755", "native-host"),
        ] {
            files.push(serde_json::json!({
                "path": path,
                "kind": "file",
                "digest": digest(bytes.as_bytes()),
                "mode": mode,
                "class": class,
            }));
        }
        shipped.insert((*name).to_owned(), serde_json::json!(bin));
    }
    if !shipped.is_empty() {
        entries["packs"] = Value::Object(shipped);
    }
    let mut manifest = serde_json::json!({
        "schemaVersion": 2,
        "artifactDigest": "sha256:pending",
        "entries": entries,
        "components": { "payload": { "root": ".", "digest": "sha256:pending" } },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": files,
    });
    let parsed = fgos_distribution::manifest::parse_manifest_str(&manifest.to_string()).unwrap();
    manifest["components"]["payload"]["digest"] =
        serde_json::json!(fgos_distribution::verify::content_payload_digest(&parsed, ".").unwrap());
    manifest.as_object_mut().unwrap().remove("artifactDigest");
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] = serde_json::json!(digest(canonical.as_bytes()));
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

/// A project clone of a bare remote, with a plan, a settled discussion and the project id on the trunk, a private
/// state root and the release above.
struct Scene {
    root: PathBuf,
    /// Variables every command of this scene runs with (the terminal host a test serves heads on).
    vars: std::cell::RefCell<Vec<(String, String)>>,
}

impl Scene {
    fn new(tag: &str, config: &str) -> Self {
        Self::build(tag, config, None)
    }

    /// A second machine's clone of the same bare remote: its own state root and machine id, no seed commit.
    fn clone_of(first: &Scene, tag: &str, config: &str) -> Self {
        Self::build(tag, config, Some(first.root.join("remote.git")))
    }

    fn build(tag: &str, config: &str, remote: Option<PathBuf>) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        // Short: unix sockets are bound under it. The pid stays: the scene's name also names its directory under
        // `CARGO_TARGET_TMPDIR`, which every process of this binary shares.
        let root = fgos_process::test_support::temp_dir().join(format!(
            "sv-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let seeded = remote.is_none();
        match &remote {
            None => {
                git(
                    &root,
                    &[
                        "init",
                        "-q",
                        "--bare",
                        "--initial-branch=main",
                        "remote.git",
                    ],
                );
                git(&root, &["clone", "-q", "remote.git", "project"]);
            }
            Some(url) => {
                git(&root, &["clone", "-q", url.to_str().unwrap(), "project"]);
            }
        }
        let project = root.join("project");
        if seeded {
            git(&project, &["checkout", "-q", "-b", "main"]);
        }
        git(&project, &["config", "fgos.machineid", &format!("m-{tag}")]);
        // The Land port merges in a candidate checkout, which needs an author.
        git(&project, &["config", "user.name", "t"]);
        git(&project, &["config", "user.email", "t@example.invalid"]);
        if seeded {
            Self::seed(&project);
        }
        Self::fixture(&root, &project, config);
        release(&root, &[]);
        Self {
            root,
            vars: Default::default(),
        }
    }

    /// The first commit of the shared remote: the plan, a settled discussion and the project id.
    fn seed(project: &Path) {
        fs::create_dir_all(project.join(format!("plans/{PLAN}"))).unwrap();
        fs::write(
            project.join(format!("plans/{PLAN}/plan.md")),
            "---\ncontract: plan-v1\ntitle: demo\nstatus: ready\npriority: P2\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Demo\n\n| id | title | dependson | footprint | wave | status |\n|---|---|---|---|---|---|\n| 1 | one | - | `src/**` | 1 | ready |\n",
        )
        .unwrap();
        fs::create_dir_all(project.join("plans/discussions/ds-aaaaaaaaaa-demo")).unwrap();
        fs::write(
            project.join("plans/discussions/ds-aaaaaaaaaa-demo/DISCUSSION.md"),
            "discussion: settled\n\n# Demo\n",
        )
        .unwrap();
        fs::create_dir_all(project.join(".fgos")).unwrap();
        fs::write(
            project.join(".fgos/project.json"),
            format!(
                "{{\"v\":1,\"projectId\":\"{PROJECT_ID}\",\"handle\":\"demo\",\"createdAt\":\"2026-01-01T00:00:00Z\"}}\n"
            ),
        )
        .unwrap();
        fs::write(project.join("src.txt"), "base\n").unwrap();
        git(project, &["add", "-f", "."]);
        git(project, &["commit", "-q", "-m", "init"]);
        git(project, &["push", "-q", "-u", "origin", "main"]);
        git(project, &["remote", "set-head", "origin", "main"]);
    }

    /// What every clone holds beside the tracked files: fence, state root, machine id, definitions, config.
    fn fixture(root: &Path, project: &Path, config: &str) {
        // What an initialised project holds before its first append.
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
        // A claim ref is signed with the machine key.
        fgos_identity::signing::mint_key(&root.join("state")).unwrap();
        // The detection definition and the pace file, untracked beside the project.
        fs::create_dir_all(project.join("defs")).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        fs::copy(
            repo.join("core/watcher/definitions/discussion-settled.query.json"),
            project.join(DEFINITION),
        )
        .unwrap();
        fs::create_dir_all(project.join("core/watcher/pace")).unwrap();
        fs::copy(
            repo.join("core/watcher/pace/watcher-active.query.json"),
            project.join("core/watcher/pace/watcher-active.query.json"),
        )
        .unwrap();
        fs::write(project.join(".fgos/config.yaml"), config).unwrap();
        // The fixture files the verbs read are not changes a landing should find in the main checkout.
        fs::write(
            project.join(".git/info/exclude"),
            "defs/\ncore/\nfgos/\n.fgos/config.yaml\n.fgos/locks/\n.fgos/runtime/\n.fgos/observe/\n.fgos/cache/\n.fgos/instructions/\n.fgos/assignments/\n",
        )
        .unwrap();
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    /// The entries of this clone's allocation ledger.
    fn entries(&self) -> Vec<fgos_supervision::ledger::Entry> {
        allocation_ledger::entries(&self.project(), &self.root.join("state"))
    }

    /// Switches the watcher on in the machine config, beside whatever it holds already: the executor a test's heads
    /// run on stays the stub.
    fn watch(&self) {
        let path = self.root.join("home/.fgos/config.yaml");
        match fs::read_to_string(&path) {
            Ok(config) if config.contains("\nwatcher:") => {}
            Ok(config) => self.set_global(&format!("{config}watcher:\n  enabled: true\n")),
            Err(_) => self.set_global(WATCHER_ON),
        }
    }

    /// The machine-level config (`watcher.enabled` belongs to the machine, never to a project).
    fn set_global(&self, config: &str) {
        let dir = self.root.join("home/.fgos");
        fs::create_dir_all(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(dir.join("config.yaml"), config).unwrap();
        fs::set_permissions(dir.join("config.yaml"), fs::Permissions::from_mode(0o600)).unwrap();
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(fgos_bin());
        cmd.current_dir(self.project())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("FGOS_STATE_ROOT", self.root.join("state"))
            .env("FGOS_SESSION_ID", SESSION)
            .env("FGOS_ACTIVE_RELEASE_PATH", self.root.join("release"))
            .envs(self.vars.borrow().iter().map(|(k, v)| (k, v)))
            .args(args)
            .stdin(Stdio::null());
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// The `data` of a verb that answered, as `--json` prints it.
    fn data(&self, args: &[&str]) -> Value {
        let out = self.run(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        let parsed: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", text(&out)));
        parsed["data"].clone()
    }

    /// What a native `session start` needs to place a head for real, as on an initialised machine: the core personas
    /// in the project's agent tier, the compiled rule set, a stub `claude` as the one executor (bwrap-confined) and a
    /// fake terminal host whose panes run it. Every command of the scene runs with that terminal host; the returned
    /// guard stops what the heads ran when the test ends.
    fn serve_heads(&self) -> IdleHerdr {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let project = self.project();
        let agents = project.join("fgos/agents");
        fs::create_dir_all(&agents).unwrap();
        for persona in ["lead", "planner", "shaper", "supervisor"] {
            let file = format!("{persona}.yaml");
            fs::copy(repo.join("core/agents").join(&file), agents.join(&file)).unwrap();
        }
        let rules = project.join(".fgos/instructions/effective");
        fs::create_dir_all(&rules).unwrap();
        fs::copy(
            repo.join("packages/agent-context-engine/contracts/vectors/effective-set.json"),
            rules.join("rules.json"),
        )
        .unwrap();
        // The agent a head runs: named `claude` for its terminal adapter, it only waits. It lives under the cargo
        // target, not the scene's temp dir: a confined launch's /tmp is private to it.
        let bin = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(self.root.file_name().expect("scene root has a name"))
            .join("bin");
        fs::create_dir_all(&bin).unwrap();
        fgos_process::test_support::install_script(
            &bin.join("claude"),
            b"#!/bin/sh\nexec sleep 300\n",
        );
        let tiers = ["nano", "mini", "standard", "advanced", "frontier"];
        let policies: String = tiers
            .iter()
            .map(|t| format!("      {t}: stub-model\n"))
            .collect();
        let fallback: String = tiers.iter().map(|t| format!("    {t}: [stub]\n")).collect();
        self.set_global(&format!(
            "# @fgos:v1\nrunner:\n  executors:\n    stub:\n      kind: agent\n      providerModel: stub\n      allowCrossProvider: true\n      invocations:\n        - id: stub-cli\n          via: cli\n          adapter: cli-spawn\n          command: {}\n          args: [\"{{prompt}}\"]\n          confinement:\n            backend: bwrap\n  capabilities:\n    execute:\n      prefer: stub\n  modelPolicies:\n    stub:\n{policies}  tierFallback:\n{fallback}",
            bin.join("claude").display()
        ));
        let homes = self.root.join("homes");
        fs::write(
            self.root.join("home/.fgos/confinement-backends.json"),
            serde_json::json!({
                "contract": "confinement-backend-registry.v1",
                "confinementBackends": { "bwrap": { "type": "bwrap", "enabled": true, "executable": "/usr/bin/bwrap",
                    "tempRoot": homes, "privateHomeRoot": homes } },
            })
            .to_string(),
        )
        .unwrap();
        let herdr = idle_herdr_slots(self, &[], false);
        self.vars.borrow_mut().extend(herdr.env.iter().cloned());
        herdr
    }

    /// The heads a native `session start` placed in this clone, in key order: `head-<persona>-<name>-<gen>` for
    /// every attempt whose run supervisor bound it.
    fn head_starts(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.project().join(".fgos/assignments")) else {
            return Vec::new();
        };
        let mut started: Vec<String> = entries
            .flatten()
            .filter(|e| e.path().join("runs/01/supervisor-binding.json").exists())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("head-"))
            .collect();
        started.sort();
        started
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn text(out: &Output) -> String {
    format!(
        "stdout: {} stderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The config of a project whose watcher runs the one local definition, takes no action on a raised row, and ticks
/// in full on every call (the idle interval is the shortest the schema allows).
// The scenes keep no goal list, so the goal-list reminder is off (`goalListMinActive: 0`): its event would wake the
// supervisor in every scene. The reminder's owning proof is the wake tests of the supervision crate.
const WATCHER_CONFIG: &str = "# @fgos:v1\nwatcher:\n  idleIntervalSec: 1\n  definitions:\n    - defs/discussion-settled.query.json\n  defaultAction: none\nsupervisor:\n  goalListMinActive: 0\nland:\n  gates:\n    - run: \"true\"\n";

/// The machine config that switches the watcher on.
const WATCHER_ON: &str = "# @fgos:v1\nwatcher:\n  enabled: true\n";

/// The one tick that raises the settled discussion; returns its report.
fn first_tick(scene: &Scene) -> Value {
    scene.data(&["watcher", "tick", "--json"])
}

/// One `keeper run`: the tending steps and the rules over the events the ticks raised.
fn keep(scene: &Scene) -> Value {
    scene.data(&["keeper", "run", "--json"])
}

#[test]
fn the_presence_heartbeat_verb_is_served_and_a_machine_that_cannot_publish_is_refused_by_name() {
    let scene = Scene::new("presence", WATCHER_CONFIG);
    let out = scene.run(&["presence", "heartbeat", "--json"]);
    let said = text(&out);
    assert!(
        !said.contains("unknown verb"),
        "the scheduler's presence job needs the verb: {said}"
    );
    let bad = scene.run(&["presence", "nonsense"]);
    assert!(
        text(&bad).contains("unknown presence subcommand"),
        "{}",
        text(&bad)
    );
}

/// Publishes a heartbeat that is due again and reads `freeLeads` of the record on origin.
fn published_free_leads(scene: &Scene) -> Value {
    let _ = fs::remove_dir_all(scene.root.join("state/identity/presence-published.d"));
    let beat = scene.data(&["presence", "heartbeat", "--json"]);
    assert_eq!(beat["published"], true, "{beat}");
    let machine = fs::read_to_string(scene.root.join("state/machine-id")).unwrap();
    let record = git(
        &scene.root.join("remote.git"),
        &[
            "log",
            "-1",
            "--format=%B",
            &format!("refs/fgos/presence/{}", machine.trim()),
        ],
    );
    serde_json::from_str::<Value>(&record).unwrap()["freeLeads"].clone()
}

// No other test joins the heartbeat verb to admission's facts: the record and its signature are owned by
// `packages/identity/rust/tests/presence.rs`, the arithmetic by the host's `free_leads_tests`.
#[test]
fn the_presence_heartbeat_publishes_how_many_more_leads_this_machine_would_take() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the_presence_heartbeat_publishes_how_many_more_leads_this_machine_would_take: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("presence-count", WATCHER_CONFIG);
    let _heads = scene.serve_heads();
    assert_eq!(published_free_leads(&scene), 0, "the watcher is off");

    scene.set_global(WATCHER_ON);
    // Level 4 leaves two head seats.
    write_level(&scene, 4);
    assert_eq!(published_free_leads(&scene), 2);

    // A running plan whose lead is not live is due: it takes one of those seats.
    let base = git(&scene.project(), &["rev-parse", "main"]);
    let plan = format!("plan:{PLAN}");
    scene.data(&["backlog", "set", &plan, "--status", "running"]);
    scene.data(&[
        "backlog",
        "claim",
        &plan,
        "--holder",
        "head:lead-demo-due",
        "--claim-base",
        &base,
        "--json",
    ]);
    assert_eq!(published_free_leads(&scene), 1);

    fs::write(
        scene.project().join(".fgos/config.yaml"),
        WATCHER_CONFIG.replace("supervisor:\n", "supervisor:\n  maxLeads: 1\n"),
    )
    .unwrap();
    assert_eq!(published_free_leads(&scene), 0, "at maxLeads");
}

/// One finished test run in a project's inbox, waiting to be collected.
fn drop_in_inbox(scene: &Scene) -> PathBuf {
    let inbox = scene.project().join(".fgos/runtime/capacity/inbox");
    fs::create_dir_all(&inbox).unwrap();
    let file = inbox.join("run-1.json");
    fs::write(&file, "{\"seconds\":10.0,\"standard\":true}").unwrap();
    file
}

fn measure(scene: &Scene) -> Value {
    scene.data(&["presence", "measure", "--json"])
}

/// The lines of one file of the machine's capacity directory.
fn capacity_lines(scene: &Scene, name: &str) -> usize {
    fs::read_to_string(scene.root.join("state/capacity").join(name))
        .map_or(0, |text| text.lines().count())
}

fn level_file(scene: &Scene) -> Option<Value> {
    let bytes = fs::read(scene.root.join("state/capacity/level.json")).ok()?;
    Some(serde_json::from_slice(&bytes).unwrap())
}

// No other test runs the measure verb: the level rules, the capacity files and the seat count are owned by their
// crates, and this proves the binary joins them.
#[test]
fn presence_measure_writes_one_sample_and_a_level_and_a_readable_pressure_clears_unreadable_since()
{
    let scene = Scene::new("measure", WATCHER_CONFIG);
    let readable = fgos_process::facts::machine_pressure().disk.is_some();

    let first = measure(&scene);

    assert_eq!(first["outcome"], "measured", "{first}");
    assert_eq!(capacity_lines(&scene, "samples.jsonl"), 1);
    assert_eq!(first["sample"]["disk"].is_null(), !readable, "{first}");
    assert_eq!(first["sample"]["seats"]["lane"], 0, "{first}");
    assert_eq!(first["sample"]["seats"]["headSeat"], 0, "{first}");
    assert_eq!(first["thresholds"]["low"], 30.0, "{first}");
    assert_eq!(first["thresholds"]["high"], 45.0, "{first}");
    assert!(first["levelBefore"].is_null(), "{first}");
    if !readable {
        assert!(level_file(&scene).is_none(), "no pressure, no level");
        return;
    }
    assert_eq!(first["levelAfter"], 4, "{first}");
    let mut level = level_file(&scene).expect("a level");
    level["unreadableSince"] = serde_json::json!(1);
    fs::write(
        scene.root.join("state/capacity/level.json"),
        level.to_string(),
    )
    .unwrap();
    let second = measure(&scene);
    assert_eq!(second["levelBefore"], 4, "{second}");
    assert!(
        level_file(&scene).unwrap()["unreadableSince"].is_null(),
        "{second}"
    );
}

// No other test proves two projects share one sample a minute while each still empties its own inbox.
#[test]
fn presence_measure_of_a_second_project_within_fifty_seconds_writes_no_sample_but_collects_its_inbox(
) {
    let first = Scene::new("measure-first", WATCHER_CONFIG);
    let second = Scene::new("measure-second", WATCHER_CONFIG);
    fs::write(
        second.project().join(".fgos/project.json"),
        "{\"v\":1,\"projectId\":\"fedcba9876543210fedcba9876543210\",\"handle\":\"other\",\"createdAt\":\"2026-01-01T00:00:00Z\"}\n",
    )
    .unwrap();
    // One machine: the second project uses the first one's state root.
    second.vars.borrow_mut().push((
        "FGOS_STATE_ROOT".to_owned(),
        first.root.join("state").display().to_string(),
    ));
    measure(&first);
    let waiting = drop_in_inbox(&second);

    let answer = measure(&second);

    assert_eq!(answer["outcome"], "sampled-by-other", "{answer}");
    assert_eq!(answer["inbox"]["collected"], 1, "{answer}");
    assert!(!waiting.exists(), "{answer}");
    assert_eq!(capacity_lines(&first, "samples.jsonl"), 1);
    assert_eq!(capacity_lines(&first, "runs.jsonl"), 1);
}

// No other test proves the thresholds the job reads come from the machine's recorded runs.
#[test]
fn presence_measure_learns_its_thresholds_from_thirty_recorded_runs() {
    let scene = Scene::new("measure-learn", WATCHER_CONFIG);
    let run = |disk: u32, seconds: u32| {
        format!(
            "{{\"seconds\":{seconds},\"cpuSeconds\":50,\"pressure\":{{\"disk\":{disk}}},\"standard\":true}}\n"
        )
    };
    let runs: String = std::iter::repeat_n(run(5, 100), 25)
        .chain(std::iter::repeat_n(run(50, 300), 5))
        .collect();
    fs::create_dir_all(scene.root.join("state/capacity")).unwrap();
    fs::write(scene.root.join("state/capacity/runs.jsonl"), runs).unwrap();

    let answer = measure(&scene);

    assert_eq!(answer["thresholds"]["low"], 5.0, "{answer}");
    assert_eq!(answer["thresholds"]["high"], 20.0, "{answer}");
}

// No other test proves the job gives up on a busy seat door without losing what is in the inbox.
#[test]
fn presence_measure_leaves_the_inbox_and_writes_nothing_while_another_process_holds_the_door() {
    let scene = Scene::new("measure-door", WATCHER_CONFIG);
    let waiting = drop_in_inbox(&scene);
    let _door = fgos_run_supervisor::lanes::door(&scene.root.join("state/locks"), 0)
        .unwrap()
        .expect("the test takes the door");

    let answer = measure(&scene);

    assert_eq!(answer["outcome"], "door-busy", "{answer}");
    assert!(waiting.exists(), "{answer}");
    assert_eq!(capacity_lines(&scene, "samples.jsonl"), 0);
    assert!(level_file(&scene).is_none());
}

#[test]
fn a_tick_raises_a_detected_row_once_and_a_second_full_tick_finds_it_a_duplicate() {
    let scene = Scene::new("tick", WATCHER_CONFIG);
    let first = first_tick(&scene);
    assert_eq!(first["raised"], 1, "{first}");
    assert_eq!(first["mode"], "active", "{first}");
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let second = scene.data(&["watcher", "tick", "--json"]);
    assert_eq!(second["raised"], 0, "{second}");
    assert_eq!(second["duplicate"], 1, "{second}");

    // Each tick wrote its span through the Observe door: the declared kind answers a query with both.
    let spans = scene.data(&["metrics", "query", "--kind", "fgos.watcher.tick", "--json"]);
    assert_eq!(spans["rows"][0]["count"], 2, "{spans}");
}

/// What the message-bus process runs for one delivered notice: the answer words, in order.
fn deliver_notice(scene: &Scene) -> Vec<String> {
    let project = scene.project();
    let mut child = scene
        .command(&[
            "internal",
            "message-bus",
            "deliver",
            "--channel",
            "broadcast",
        ])
        .args(["--dir", project.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let item =
        r#"{"v":1,"id":"n1","channel":"broadcast","createdAtMs":1,"deadlineMs":2,"body":{}}"#;
    writeln!(child.stdin.take().unwrap(), "{item}").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|line| line["answer"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_delivered_notice_runs_the_watcher_tick_only_where_the_watcher_is_on_and_sends_nothing() {
    let scene = Scene::new("notice", WATCHER_CONFIG);
    assert_eq!(deliver_notice(&scene), ["done"]);
    scene.set_global(WATCHER_ON);
    assert_eq!(deliver_notice(&scene), ["began", "done"]);
    // The tick the notice ran already raised the settled discussion.
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let next = scene.data(&["watcher", "tick", "--json"]);
    assert_eq!(next["duplicate"], 1, "{next}");
    // Only the store's own writes may be on their way, where this host has a bus that accepts them.
    let outbox = scene.project().join(".fgos/runtime/message-bus/outbox");
    for entry in std::fs::read_dir(outbox).into_iter().flatten() {
        let item = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let item: Value = serde_json::from_str(&item).unwrap();
        assert_eq!(item["channel"], "store-sync", "{item}");
    }
}

/// Asks one decision question in `scene` with its own `deadline`; returns its id.
fn ask_with_deadline(scene: &Scene, deadline: &str) -> String {
    let question = serde_json::json!({
        "stage": "planning",
        "headline": "Which store do we use?",
        "blocks": "plan demo phase 1",
        "deadline": deadline,
        "parts": {
            "what": "choose a store", "cause": "two stores exist",
            "options": [
                {"label": "keep both", "does": "d", "gain": "g", "harm": "h", "cost": "c"},
                {"label": "fold into one", "does": "d", "gain": "g", "harm": "h", "cost": "c", "recommended": true}
            ],
            "recommendation": "fold into one", "default": "fold into one",
            "scope": {"allows": "one store", "forbids": "other plans"}
        }
    });
    let mut child = scene
        .command(&[
            "questions",
            "ask",
            "--ref",
            &format!("plan:{PLAN}"),
            "--input",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(question.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "ask: {}", text(&out));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn question_state(scene: &Scene, id: &str) -> Value {
    scene.data(&["questions", "show", id, "--json"])["question"]["state"].clone()
}

/// How many `event_type` events the project's store files hold, read as bytes under `.git/fgos/events`.
fn git_events(scene: &Scene, event_type: &str) -> usize {
    ["project", "project:questions"]
        .iter()
        .flat_map(|ledger| {
            store_fixture::events(&scene.root.join("state"), &scene.project(), ledger)
        })
        .filter(|event| event.event_type == event_type)
        .count()
}

// No other test proves the tick applies due defaults: the step is new (plan 261213-0816-fast-lane-and-unblocking,
// criterion 8). Which questions default (boundary, answered, cancelled, discovery) is owned by the questions crate's
// `apply_due_defaults` tests; this proves a keeper run (never a supervisor wake) acts on the scheduler's `due` event for the
// deadline (a passed deadline with no event defaults nothing: the keeper reads no clock), applies it once, closes the
// event, and that a key of 0 turns it off.
#[test]
fn a_keeper_run_defaults_a_due_question_once() {
    let started = std::time::Instant::now();
    let on = Scene::new("defaults-on", WATCHER_CONFIG);
    let due = ask_and_wait_until_due(&on, started);

    // The deadline has passed but the scheduler has not said so: the keeper waits on the event, not on time.
    keep(&on);
    assert_eq!(question_state(&on, &due), "open");
    let pulse = on.data(&["scheduler", "pulse", "--json"]);
    assert_eq!(
        pulse["raised"].as_array().unwrap().len(),
        1,
        "one due event for the one deadline: {pulse}"
    );
    let again = on.data(&["scheduler", "pulse", "--json"]);
    assert!(again["raised"].as_array().unwrap().is_empty(), "{again}");
    assert_eq!(again["duplicates"].as_array().unwrap().len(), 1, "{again}");
    // The supervisor wake tends nothing: only a keeper run applies the default.
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_keeper_run_defaults_a_due_question_once, its wake step only: running under the fgOS gate");
    } else {
        on.data(&["supervisor", "wake", "--json"]);
        assert_eq!(question_state(&on, &due), "open");
    }
    keep(&on);
    assert_eq!(question_state(&on, &due), "defaulted");
    keep(&on);
    assert_eq!(question_state(&on, &due), "defaulted");
    let defaulted = git_events(&on, "questions.defaulted");
    assert_eq!(defaulted, 1, "one defaulted record across two runs");
}

#[test]
fn a_keeper_run_with_a_key_of_zero_defaults_none() {
    let started = std::time::Instant::now();
    let off = Scene::new(
        "defaults-off",
        &WATCHER_CONFIG.replace(
            "  defaultAction: none\nsupervisor:",
            "  defaultAction: none\n  questionDefaultAfterMinutes: 0\nsupervisor:",
        ),
    );
    let quiet = ask_and_wait_until_due(&off, started);
    off.data(&["scheduler", "pulse", "--json"]);
    keep(&off);
    assert_eq!(question_state(&off, &quiet), "open");
}

/// Asks one question with a deadline a few seconds ahead and waits until it has passed. The ask refuses a deadline
/// that has passed by the time it reads it, and how long an ask takes to get there follows the machine's load.
/// Building a scene runs many more processes than one ask, so the time since `started`, when the scene's build
/// began, bounds that; on an idle machine the deadline stays a few seconds ahead.
fn ask_and_wait_until_due(scene: &Scene, started: std::time::Instant) -> String {
    let ahead = started.elapsed().as_secs().max(5);
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    };
    let at = now() + ahead;
    let id = ask_with_deadline(scene, &fgos_identity::text::iso_utc(at, 0));
    while now() <= at {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    id
}

#[test]
fn an_active_project_runs_a_full_tick_inside_the_idle_interval() {
    // Long idle interval: only the pace definition's answer can make the second tick a full one. The pace
    // definition here counts the first tick's own span, so it answers one group without a `row` template.
    let config = WATCHER_CONFIG.replace("idleIntervalSec: 1", "idleIntervalSec: 3600");
    let scene = Scene::new("active", &config);
    fs::write(
        scene
            .project()
            .join("core/watcher/pace/watcher-active.query.json"),
        r#"{"name":"watcher-active","requires":["fgos.watcher.tick"],"query":{"kind":["fgos.watcher.tick"],"agg":["count"]}}"#,
    )
    .unwrap();
    first_tick(&scene);
    let second = scene.data(&["watcher", "tick", "--json"]);
    assert_eq!(second["mode"], "active", "{second}");
    assert_eq!(second["duplicate"], 1, "{second}");
}

#[test]
fn a_plan_status_commit_makes_the_next_idle_tick_full_in_the_real_host() {
    // The idle interval is long and no plan runs, so only a status record after the last tick can end the idle.
    let config = WATCHER_CONFIG.replace("idleIntervalSec: 1", "idleIntervalSec: 3600");
    let scene = Scene::new("status-idle", &config);
    let project = scene.project();
    // The seed commit's status record must sit before the first tick, whose seconds-wide instant it is read from.
    std::thread::sleep(std::time::Duration::from_millis(1200));
    first_tick(&scene);
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let quiet = scene.data(&["watcher", "tick", "--json"]);
    assert_eq!(quiet["mode"], "idle", "nothing changed: {quiet}");

    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let edited = fs::read_to_string(&plan)
        .unwrap()
        .replace("status: ready", "status: draft");
    fs::write(&plan, edited).unwrap();
    git(&project, &["commit", "-qam", "plan: back to draft"]);
    let changed = scene.data(&["watcher", "tick", "--json"]);
    assert_ne!(
        changed["mode"], "idle",
        "a status commit since the last tick makes it a full tick: {changed}"
    );
}

#[test]
fn a_row_routed_to_notify_runs_the_mailbox_verb_and_is_counted_as_a_notify_or_an_error() {
    let config = WATCHER_CONFIG.replace(
        "  defaultAction: none\n",
        "  defaultAction: none\n  actions:\n    discussion-settled: notify\n  notifyTo: someone\n",
    );
    let scene = Scene::new("notify", &config);
    let tick = first_tick(&scene);
    assert_eq!(tick["raised"], 1, "{tick}");
    // The row's own action is a notify, answered sent or refused by the real mailbox verb; a notify kind never
    // falls back to a supervisor wake.
    let report = keep(&scene);
    let notified = report["notified"].as_u64().unwrap();
    assert!(notified <= 1, "{report}");
    assert_eq!(report["woke"], 0, "{report}");
    if notified == 0 {
        assert!(report["errors"].as_u64().unwrap() >= 1, "{report}");
    }
}

#[test]
fn the_queue_lists_the_raised_event_and_done_refuses_until_it_is_handled() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: the_queue_lists_the_raised_event_and_done_refuses_until_it_is_handled: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("queue", WATCHER_CONFIG);
    first_tick(&scene);
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    let events = queue["events"].as_array().unwrap();
    assert_eq!(events.len(), 1, "{queue}");
    assert_eq!(events[0]["kind"], "discussion-settled");
    let id = events[0]["id"].as_str().unwrap().to_owned();

    let refused = scene.run(&["supervisor", "done", "--json"]);
    assert!(!refused.status.success(), "{}", text(&refused));
    assert!(
        text(&refused).contains("events-unhandled"),
        "{}",
        text(&refused)
    );

    let handled = scene.data(&["supervisor", "handled", &id, "--json"]);
    assert_eq!(handled["handled"], 1, "{handled}");
    let done = scene.data(&["supervisor", "done", "--json"]);
    assert_eq!(done["done"], true, "{done}");
}

/// The wiring of release on request: the event a caller raises is served by `keeper release` alone.
#[test]
fn a_release_request_is_served_by_the_release_job_and_never_shown_to_the_supervisor() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!(
            "skip: a_release_request_is_served_by_the_release_job: running under the fgOS gate"
        );
        return;
    }
    let scene = Scene::new("release-request", WATCHER_CONFIG);
    let idle = scene.data(&["keeper", "release", "--json"]);
    assert_eq!(idle["outcome"], "not-requested", "{idle}");
    scene.data(&[
        "supervisor",
        "raise",
        "--kind",
        "release-requested",
        "--ref",
        "release",
        "--reason",
        "why",
        "--json",
    ]);
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    assert!(queue["events"].as_array().unwrap().is_empty(), "{queue}");
    // The scene declares no release recipe, so there is nothing new to release.
    let served = scene.data(&["keeper", "release", "--json"]);
    assert_eq!(served["outcome"], "nothing-new", "{served}");
    assert_eq!(served["served"], 1, "{served}");
    let after = scene.data(&["keeper", "release", "--json"]);
    assert_eq!(after["outcome"], "not-requested", "{after}");
}

/// Sets the modification time of `path` (a directory or a file) `days` days back; a missing path is skipped.
fn make_old(path: &Path, days: u64) {
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(days * 86_400);
    if let Ok(file) = fs::File::open(path) {
        file.set_modified(old).unwrap();
    }
}

/// Makes a linked worktree look untouched for eight days, past the default `cleanup.ttlDays`.
fn age_worktree(project: &Path, path: &Path, name: &str) {
    age_worktree_by(project, path, name, 8);
}

/// Makes a linked worktree look untouched for `days` days: its directory, link file and registration files.
fn age_worktree_by(project: &Path, path: &Path, name: &str, days: u64) {
    let admin = project.join(".git/worktrees").join(name);
    for p in [
        path.to_path_buf(),
        path.join(".git"),
        admin.clone(),
        admin.join("HEAD"),
        admin.join("index"),
    ] {
        make_old(&p, days);
    }
}

#[test]
fn a_tick_and_a_keeper_run_free_a_delivered_worktree_and_a_merged_branch_with_the_disk_far_above_the_floor_and_only_report_the_rest(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_tick_and_a_keeper_run_free_a_delivered_worktree_and_a_merged_branch_with_the_disk_far_above_the_floor_and_only_report_the_rest: running under the fgOS gate");
        return;
    }
    // Delivered worktrees go after three idle days; no disk floor is set, so no sweep gate is open.
    let config = format!("{WATCHER_CONFIG}cleanup:\n  ttlDays: 3\n");
    let scene = Scene::new("disk-sweep", &config);
    let project = scene.project();
    let worktrees = scene.root.join("project-worktrees");
    fs::create_dir_all(&worktrees).unwrap();
    // `running` is a phase worktree of the seed plan, which is not done.
    let running = format!("{PLAN}-p01");
    for name in [
        "idle",
        "fresh",
        "young",
        "used",
        "undelivered",
        "dirty",
        running.as_str(),
    ] {
        let path = worktrees.join(name);
        git(
            &project,
            &["worktree", "add", "-q", "-b", name, path.to_str().unwrap()],
        );
    }
    fs::write(worktrees.join("dirty/scratch.txt"), "not committed\n").unwrap();
    // The seed plan's merged phase branch carries the plan's slug and no date.
    git(&project, &["branch", "demo/p02"]);
    let undelivered = worktrees.join("undelivered");
    fs::write(undelivered.join("work.txt"), "unmerged\n").unwrap();
    git(&undelivered, &["add", "work.txt"]);
    git(&undelivered, &["commit", "-q", "-m", "unmerged work"]);
    // All but the fresh and the young one have been untouched past the three days; a process keeps its directory.
    age_worktree_by(&project, &worktrees.join("young"), "young", 2);
    for name in ["idle", "used", "undelivered", "dirty", running.as_str()] {
        age_worktree(&project, &worktrees.join(name), name);
    }
    let mut user = Command::new("sleep")
        .arg("120")
        .current_dir(worktrees.join("used"))
        .spawn()
        .unwrap();

    // A merged branch with no checkout, and a never-merged branch whose only commit is years old.
    git(&project, &["branch", "merged-b"]);
    git(&project, &["checkout", "-q", "-b", "old-idea"]);
    fs::write(project.join("idea.txt"), "idea\n").unwrap();
    git(&project, &["add", "idea.txt"]);
    let old = Command::new("git")
        .arg("-C")
        .arg(&project)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["commit", "-q", "-m", "old idea"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_COMMITTER_DATE", "2020-01-01T00:00:00Z")
        .status()
        .unwrap();
    assert!(old.success());
    git(&project, &["checkout", "-q", "-"]);
    git(
        &project,
        &["commit", "-q", "--allow-empty", "-m", "trunk moves"],
    );
    // The trunk is the remote's main, so it moves only once pushed.
    git(&project, &["push", "-q", "origin", "main"]);

    first_tick(&scene);
    let report = keep(&scene);
    assert_eq!(report["cleaned"], 2, "{report}");
    let alive = |name: &str| worktrees.join(name).is_dir();
    let branches = git(&project, &["branch", "--format=%(refname:short)"]);
    assert_eq!(
        (
            alive("idle"),
            alive("fresh") && alive("young"),
            alive("used"),
            alive("undelivered")
        ),
        (false, true, true, true),
        "removes only the idle delivered worktree: {branches}"
    );
    assert!(
        !branches.lines().any(|b| b == "merged-b") && branches.lines().any(|b| b == "old-idea"),
        "deletes the merged branch and keeps the unmerged one: {branches}"
    );
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    let kinds: BTreeSet<String> = queue["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        kinds.contains("worktree-abandoned") && kinds.contains("branch-unmerged"),
        "the undelivered worktree and the old branch are reported, not removed: {queue}"
    );
    // The acted findings are closed; the delivered worktrees the door keeps (one a process uses, one dirty) stay
    // open for the next run.
    let text = queue.to_string();
    assert!(
        !kinds.contains("branch-merged")
            && text.matches("worktree-delivered").count() == 2
            && text.contains("project-worktrees/used")
            && text.contains("project-worktrees/dirty")
            && !text.contains(&running),
        "the running plan's worktree is not offered: {queue}"
    );
    assert!(
        !kinds.contains("needs-judgement"),
        "no step failed: {queue}"
    );
    // With a digest recipient the findings are the digest's, not the supervisor's.
    let config_file = project.join(".fgos/config.yaml");
    let config = fs::read_to_string(&config_file).unwrap();
    let digested = config.replace("watcher:\n", "watcher:\n  notifyTo: someone\n");
    fs::write(&config_file, digested).unwrap();
    let hidden = queue_text(&scene);
    assert!(
        !hidden.contains("worktree-") && !hidden.contains("branch-"),
        "{hidden}"
    );
    fs::write(&config_file, config).unwrap();
    let branch_there = |name: &str| {
        git(&project, &["branch", "--format=%(refname:short)"])
            .lines()
            .any(|b| b == name)
    };
    assert!(
        alive("dirty") && alive(&running) && branch_there("demo/p02"),
        "{report}"
    );
    let kept = kept_of(&report);
    let named = |name: &str, code: &str| {
        kept.iter()
            .any(|(subject, c)| subject.ends_with(name) && c == code)
    };
    assert!(
        named("/dirty", "worktree-dirty-preserved")
            && named("/undelivered", "worktree-delivery-unreachable")
            && !kept.iter().any(|(subject, _)| subject.ends_with(&running)),
        "{report}"
    );

    // The refused event stays open. The worktree is used again and its work lands: the old idle verdict is not it.
    let dirty = worktrees.join("dirty");
    git(&dirty, &["add", "scratch.txt"]);
    git(&dirty, &["commit", "-q", "-m", "used again"]);
    git(&project, &["merge", "-q", "--no-edit", "dirty"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let report = keep(&scene);
    assert!(
        alive("dirty")
            && kept_of(&report).iter().any(|(subject, code)| {
                subject.ends_with("/dirty") && code == "worktree-not-idle"
            }),
        "{report}"
    );

    // Once the plan is done the next scan offers its worktree and branch again.
    add_plans(&scene, &[(PLAN, "done")]);
    fs::remove_file(project.join(".fgos/runtime/watcher/cleanup-scan.json")).unwrap();
    first_tick(&scene);
    let report = keep(&scene);
    assert!(!alive(&running) && !branch_there("demo/p02"), "{report}");
    user.kill().unwrap();
    user.wait().unwrap();
}

#[test]
fn a_keeper_run_below_the_disk_floor_trims_an_idle_head_target_over_its_budget() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_keeper_run_below_the_disk_floor_trims_an_idle_head_target_over_its_budget: running under the fgOS gate");
        return;
    }
    let config = format!("{WATCHER_CONFIG}cleanup:\n  diskFreeFloorGb: 100000000\n");
    let scene = Scene::new("disk-trim", &config);
    let head_target = scene.root.join("project-worktrees/targets/head-lead-x");
    fs::create_dir_all(head_target.join("debug/deps")).unwrap();
    fs::write(
        head_target.join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n",
    )
    .unwrap();
    fs::write(head_target.join("debug/deps/big.bin"), vec![0u8; 1 << 20]).unwrap();
    keep(&scene);
    assert!(!head_target.join("debug/deps/big.bin").exists());
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    assert!(
        !queue.to_string().contains("disk-sweep"),
        "no step failed: {queue}"
    );
}

#[test]
fn a_keeper_run_below_the_disk_floor_names_a_release_cache_kept_over_budget_once() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_keeper_run_below_the_disk_floor_names_a_release_cache_kept_over_budget_once: running under the fgOS gate");
        return;
    }
    let config = format!(
        "{WATCHER_CONFIG}cleanup:\n  diskFreeFloorGb: 100000000\n  releaseTargetBudgetGb: 1\n"
    );
    let scene = Scene::new("disk-kept", &config);
    let cache = scene.project().join(".fgos/runtime/release/cargo-target");
    fs::create_dir_all(cache.join("debug/deps")).unwrap();
    let big = cache.join("debug/deps/big.bin");
    // Sparse: over the budget by length, without filling the disk.
    fs::File::create(&big).unwrap().set_len(2 << 30).unwrap();
    let _lock = fs::File::create(cache.join("debug/.cargo-lock")).unwrap();
    let utc_day = || fgos_identity::text::iso_utc_now()[..10].to_owned();
    let day_before = utc_day();
    keep(&scene);
    keep(&scene);
    // The event is named once per UTC day, so runs that straddle midnight may rightly raise a second one.
    let most = if utc_day() == day_before { 1 } else { 2 };
    assert!(big.exists(), "a cache in use is kept whole");
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    let named: Vec<&Value> = queue["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e.to_string().contains("over-budget-kept"))
        .collect();
    assert!((1..=most).contains(&named.len()), "{queue}");
    assert!(
        named
            .iter()
            .all(|e| e.to_string().contains("over-budget-kept-release-")),
        "{queue}"
    );
}

// The wiring of the per-worktree rules to the verb: the cap of those directories stays outside the other budgets, and a
// project with no Cargo manifest, where cargo cannot clean, still gets a gone worktree's directory back.
#[test]
fn worktree_directories_never_shrink_the_other_budgets_and_a_gone_one_goes_without_a_cargo_project()
{
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: worktree_directories_never_shrink_the_other_budgets: running under the fgOS gate");
        return;
    }
    // A budget no disk holds: counted with the others, it would shrink them.
    let config = format!("{WATCHER_CONFIG}cleanup:\n  seatTargetBudgetGb: 1000000000\n");
    let scene = Scene::new("lane-budget", &config);
    let project = scene.project();
    git(
        &project,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            "../project-worktrees/open",
        ],
    );
    let targets = scene.root.join("project-worktrees/targets");
    let mark = "Signature: 8a477f597d28d172789f06886806bc55\n";
    for name in (0..30)
        .map(|i| format!("open-{i}"))
        .chain(["gone".to_owned()])
    {
        fs::create_dir_all(targets.join(&name).join("debug")).unwrap();
        fs::write(targets.join(&name).join("CACHEDIR.TAG"), mark).unwrap();
    }
    let answer = scene.data(&["worktree", "targets", "--reap", "--json"]);
    assert!(!targets.join("gone").exists(), "{answer}");
    assert!(targets.join("open-0").exists(), "{answer}");
    let trimmed = &answer["landTarget"];
    assert_eq!(trimmed["clamped"], false, "{answer}");
    assert_eq!(
        trimmed["laneTargets"].as_array().map(Vec::len),
        Some(30),
        "{answer}"
    );
}

// The wiring of the repoint verb: which worktrees it changes, which a running build keeps, and that a rerun is empty.
// The line replacement itself is owned by the checkout door's tests.
#[cfg(target_os = "linux")]
#[test]
fn repoint_moves_idle_worktrees_off_the_shared_build_directory_and_leaves_a_building_one() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: repoint_moves_idle_worktrees: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("repoint", WATCHER_CONFIG);
    let project = fs::canonicalize(scene.project()).unwrap();
    let shared = project.join(".fgos/runtime/seat/cargo-target");
    let line = format!("[build]\ntarget-dir = \"{}\"\n", shared.display());
    let trees = scene.root.join("project-worktrees");
    for name in ["idle", "building"] {
        let at = format!("../project-worktrees/{name}");
        git(&project, &["worktree", "add", "-q", "--detach", &at]);
        fs::create_dir_all(trees.join(name).join(".cargo")).unwrap();
        fs::write(trees.join(name).join(".cargo/config.toml"), &line).unwrap();
    }
    // A shell under the name `cargo`, waiting on its input inside the worktree.
    let cargo = scene.root.join("cargo");
    fs::copy("/bin/sh", &cargo).unwrap();
    let mut build = std::process::Command::new(&cargo)
        .args(["-c", "read _"])
        .current_dir(trees.join("building"))
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let answer = scene.data(&["worktree", "targets", "--repoint", "--json"]);
    let again = scene.data(&["worktree", "targets", "--repoint", "--json"]);
    build.kill().unwrap();
    build.wait().unwrap();

    let text =
        |name: &str| fs::read_to_string(trees.join(name).join(".cargo/config.toml")).unwrap();
    assert!(text("idle").contains("targets/idle"), "{answer}");
    assert_eq!(text("building"), line, "{answer}");
    assert_eq!(
        answer["repointed"].as_array().map(Vec::len),
        Some(1),
        "{answer}"
    );
    assert_eq!(answer["busy"].as_array().map(Vec::len), Some(1), "{answer}");
    assert_eq!(
        again["repointed"].as_array().map(Vec::len),
        Some(0),
        "{again}"
    );
}

/// A release-check checkout of `id` next to the project, detached at the trunk tip, and the settled `failed`
/// ticket that names it (no `result.tip`, as a check that never ran leaves it).
fn settled_check_checkout(scene: &Scene, id: &str) -> PathBuf {
    let project = scene.project();
    let tip = git(&project, &["rev-parse", "HEAD"]);
    let checkout = scene
        .root
        .join("project-worktrees")
        .join(format!("release-check-{id}"));
    fs::create_dir_all(checkout.parent().unwrap()).unwrap();
    git(
        &project,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            checkout.to_str().unwrap(),
            &tip,
        ],
    );
    write_release_ticket(
        &project,
        id,
        &serde_json::json!({
            "id": id, "verb": "release run", "state": "failed",
            "result": {"verdict": "check-not-run"},
        }),
    );
    checkout
}

fn write_release_ticket(project: &Path, id: &str, ticket: &Value) {
    let dir = project.join(".fgos/runtime/head-tickets/lead-x");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{id}.json")), ticket.to_string()).unwrap();
}

#[test]
fn a_clean_release_check_checkout_of_a_settled_ticket_is_removed_by_one_sweep_while_another_release_runs(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_clean_release_check_checkout_of_a_settled_ticket_is_removed_by_one_sweep_while_another_release_runs: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("check-sweep", WATCHER_CONFIG);
    let checkout = settled_check_checkout(&scene, "c-settled-1");
    // A second release is running: its runner is a live process.
    let mut runner = Command::new("sleep").arg("120").spawn().unwrap();
    let record = fgos_process::facts::identity_of(fgos_process::ProcId(runner.id()))
        .unwrap()
        .to_record()
        .to_json();
    write_release_ticket(
        &scene.project(),
        "c-running-1",
        &serde_json::json!({
            "id": "c-running-1", "verb": "release run", "state": "running",
            "runner": record, "startedAt": "2026-12-09T14:50:00.000Z",
        }),
    );

    keep(&scene);
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    runner.kill().unwrap();
    runner.wait().unwrap();
    assert!(
        !checkout.exists(),
        "the settled checkout is removed: {queue}"
    );
    assert!(
        !queue.to_string().contains("disk-sweep"),
        "no step failed: {queue}"
    );
}

#[test]
fn a_disk_sweep_reap_failure_names_the_checkout_and_the_refusal_in_its_reason() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_disk_sweep_reap_failure_names_the_checkout_and_the_refusal_in_its_reason: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("check-sweep-refused", WATCHER_CONFIG);
    let checkout = settled_check_checkout(&scene, "c-refused");
    // A tracked file with uncommitted edits makes the removal door refuse.
    let tracked = fs::read_dir(&checkout)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.is_file() && p.file_name().is_some_and(|n| n != ".git"))
        .expect("the checkout has a tracked file");
    fs::write(&tracked, "uncommitted edit\n").unwrap();

    keep(&scene);
    let queue = scene.data(&["supervisor", "queue", "--json"]).to_string();
    assert!(checkout.exists(), "the dirty checkout is kept");
    assert!(
        queue.contains("check-checkouts-reap-failed: "),
        "the step stays named: {queue}"
    );
    assert!(
        queue.contains("release-check-c-refused"),
        "the reason names the checkout: {queue}"
    );
    assert!(
        queue.contains("fgos worktree remove"),
        "the reason carries the refusal: {queue}"
    );
}

#[test]
fn wake_with_no_live_supervisor_and_an_unhandled_event_starts_one_through_session_start() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: wake_with_no_live_supervisor_and_an_unhandled_event_starts_one_through_session_start: running under the fgOS gate");
        return;
    }
    // The settled kind is routed to wake-supervisor so the tick has a reason to start the supervisor.
    let config = WATCHER_CONFIG.replace(
        "  defaultAction: none\n",
        "  defaultAction: none\n  actions:\n    discussion-settled: wake-supervisor\n",
    );
    let scene = Scene::new("wake", &config);
    let _heads = scene.serve_heads();
    seed_ready_plan(&scene);
    let origin_tip = git(&scene.root.join("remote.git"), &["rev-parse", "main"]);
    // Admission runs even without an event; only the supervisor has nothing to wake for. Admission starts no lead: the
    // keeper's pass of the same wake starts the admitted plan's lead.
    let idle = scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(idle["outcome"], "nothing-unhandled", "{idle}");
    let lead = "head-lead-demo-260101-0000-demo-1".to_owned();
    assert_eq!(scene.head_starts(), vec![lead.clone()]);
    // Admission records `running` and the claim on the record; it writes no `plan.md` and makes no commit.
    let admitted = scene.data(&["backlog", "show", &format!("plan:{PLAN}"), "--json"]);
    assert_eq!(admitted["status"], "running", "{admitted}");
    assert_eq!(
        admitted["claim"]["holder"], "head:lead-demo-260101-0000-demo",
        "{admitted}"
    );
    let on_ledger: Vec<_> = scene
        .entries()
        .into_iter()
        .map(|e| (e.phase.artifact, e.status))
        .collect();
    assert_eq!(
        on_ledger,
        [(
            format!("plan:{PLAN}"),
            fgos_supervision::ledger::Status::Running
        )]
    );
    assert_eq!(
        git(&scene.root.join("remote.git"), &["rev-parse", "main"]),
        origin_tip,
        "admission publishes nothing to origin"
    );

    // A tick that leaves a judgement event unhandled has the keeper start the supervisor, not another lead.
    first_tick(&scene);
    let report = keep(&scene);
    assert_eq!(report["woke"], 1, "{report}");
    let supervisor = |gen: u32| format!("head-supervisor-demo-{gen}");
    // The lead's fake head may not be live yet when this tick runs, and the keeper then starts that lead again in the
    // same tick; the proof here is that the supervisor is started exactly once and the first lead is not lost.
    let starts = scene.head_starts();
    assert!(starts.contains(&lead), "{starts:?}");
    assert_eq!(
        starts
            .iter()
            .filter(|h| h.starts_with("head-supervisor-"))
            .cloned()
            .collect::<Vec<_>>(),
        vec![supervisor(1)],
        "{starts:?}"
    );
    // From here only the supervisor's starts are this test's: a lead this scene's heads leave not live is the keeper's
    // to restart (the plans source's proof in packages/supervision/rust/tests/sources.rs).
    let supervisor_starts = || {
        scene
            .head_starts()
            .into_iter()
            .filter(|h| h.starts_with("head-supervisor-"))
            .collect::<Vec<_>>()
    };
    // A wake inside the start window leaves that start alone, though the supervisor it started is not live (yet, or
    // any more: here it is stopped).
    let stopped = scene.data(&["session", "stop", "supervisor", "--name", "demo", "--json"]);
    assert_eq!(stopped["stopped"], true, "{stopped}");
    let again = scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(again["outcome"], "starting", "{again}");
    assert_eq!(supervisor_starts(), vec![supervisor(1)]);

    // With the last start long past and no live supervisor, the wake door starts one.
    fs::remove_file(scene.project().join(".fgos/runtime/supervision/wake.json")).unwrap();
    let woke = scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(woke["outcome"], "started", "{woke}");
    assert_eq!(supervisor_starts(), vec![supervisor(1), supervisor(2)]);
}

/// Puts `PLAN` in this clone's record as `ready`. A plan's status is a fact of the record: whatever its `plan.md` says,
/// admission reads the record, so a fixture that wants an admissible plan writes it there.
/// The coding route table and the Workflows it routes into: the seam reads them.
fn seed_ready_plan(scene: &Scene) {
    // The owner's commitment (D14, D17): a row whose ceiling reaches `execute` names the plan.
    let item = add_backlog_row(scene, "Committed work");
    // The domain the allocator routes by rides the seed's commit, so the checkout stays clean.
    give_coding_routes(scene);
    git(&scene.project(), &["add", "-f", "domains/coding"]);
    git(&scene.project(), &["commit", "-q", "-m", "coding domain"]);
    // Only a machine whose watcher starts things lists, and admission starts from the list.
    scene.watch();
    scene.data(&["backlog", "set", &item, "--ceiling", "execute"]);
    scene.data(&[
        "backlog",
        "link",
        &item,
        "--source",
        &format!("plans/{PLAN}/plan.md"),
    ]);
    scene.data(&[
        "backlog",
        "set",
        &format!("plan:{PLAN}"),
        "--status",
        "ready",
    ]);
}

/// The `fgos.supervisor.error` values this clone's wake spans recorded (an admission refusal is one of them).
fn wake_errors(scene: &Scene) -> Vec<String> {
    let spans = scene.data(&[
        "metrics",
        "query",
        "--kind",
        "fgos.supervisor.wake",
        "--by",
        "fgos.supervisor.error",
        "--json",
    ]);
    spans["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|row| row["group"]["fgos.supervisor.error"].as_str())
        .map(str::to_owned)
        .collect()
}

// The admission tests that asserted a `plan.md` commit on origin are retired with that commit: admission claims
// and sets `running` through the record, and writes no file. Their behaviours are owned as follows. The
// stale-trunk and lost-push races ended with the push; the one claim winner is owned by phase 8's
// `two_machine_claims_end_with_one_holder` (door side) and a stale `ready` by
// `admission_reads_ready_from_the_record` (crates/supervision wake tests). A parked phase can no longer make a
// plan look changed, because admission no longer compares the plan file; that behaviour was removed.
#[test]
fn a_missing_or_invalid_machine_id_refuses_admission_without_a_lead_or_a_commit() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_missing_or_invalid_machine_id_refuses_admission_without_a_lead_or_a_commit: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("no-machine-id", WATCHER_CONFIG);
    let _heads = scene.serve_heads();
    seed_ready_plan(&scene);
    let remote = scene.root.join("remote.git");
    let tip = git(&remote, &["rev-parse", "main"]);
    let local = git(&scene.project(), &["rev-parse", "main"]);
    let id_file = scene.root.join("state/machine-id");
    for (content, code) in [
        (None, "machine-id-missing"),
        (Some("Not A Machine\n"), "machine-id-invalid"),
    ] {
        match content {
            None => fs::remove_file(&id_file).unwrap(),
            Some(text) => fs::write(&id_file, text).unwrap(),
        }
        scene.data(&["supervisor", "wake", "--json"]);
        let errors = wake_errors(&scene);
        assert!(errors.iter().any(|e| e == code), "{code}: {errors:?}");
        assert!(
            !scene
                .head_starts()
                .iter()
                .any(|head| head.starts_with("head-lead-")),
            "no lead starts"
        );
        assert_eq!(
            git(&remote, &["rev-parse", "main"]),
            tip,
            "nothing reaches origin"
        );
        assert_eq!(
            git(&scene.project(), &["rev-parse", "main"]),
            local,
            "no local commit"
        );
        assert!(git(&scene.project(), &["status", "--porcelain"]).is_empty());
    }
}

// The planner-claim CLI tests that asserted a claim commit on origin, the merge-slot wait budgets and the loser
// restoring its bytes are retired with the frontmatter write: the claim is a fact of the record plus a claim ref.
// Owners: `planner_claim_goes_through_the_door` and `a_claim_held_in_the_record_is_ours_for_the_same_planner_and_refused_for_any_other`
// (portfolio tests) for claimed / ours / held-claimed / held-other-machine, the row's status refusal
// (`row-not-ready`) by `a_proposed_row_is_claimed_through_the_record_and_any_other_row_status_is_refused_row_not_ready`,
// and the one winner across two machines by phase 8's `two_machine_claims_end_with_one_holder`. The slot-wait
// budgets of a claim were removed with the merge-slot wait the claim no longer takes; `--wait-ms` is still parsed
// and bounds the catch-up read of origin's backlog rows.

/// Opens a backlog row through the door (`backlog add`) in `scene` and returns the row's id. The claim reads the row's
/// `Done when` from the record, so the row needs no file.
fn add_backlog_row(scene: &Scene, title: &str) -> String {
    add_backlog_row_text(
        scene,
        title,
        "A planner needs a proposed row to claim.",
        "The planner claim is taken through the record.",
    )
}

/// Gives the scene's project the coding route table and the Workflows it routes into, as an installed release does:
/// the seam, the fast lane and the standing order ask them which head runs a thing.
fn give_coding_routes(scene: &Scene) {
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding");
    let domain = scene.project().join("domains/coding");
    fs::create_dir_all(domain.join("workflows")).unwrap();
    for file in ["registry.yaml", "compiled.json"] {
        fs::copy(shipped.join(file), domain.join(file)).unwrap();
    }
    for file in fs::read_dir(shipped.join("workflows")).unwrap().flatten() {
        fs::copy(file.path(), domain.join("workflows").join(file.file_name())).unwrap();
    }
}

/// [`give_coding_routes`] as a commit of the scene's trunk, so the main checkout stays clean.
fn commit_coding_routes(scene: &Scene) {
    give_coding_routes(scene);
    git(&scene.project(), &["add", "-f", "domains/coding"]);
    git(
        &scene.project(),
        &["commit", "-q", "-m", "the coding route table"],
    );
}

fn add_backlog_row_text(scene: &Scene, title: &str, why: &str, done_when: &str) -> String {
    let domain = scene.project().join("domains/coding");
    fs::create_dir_all(&domain).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains/coding/compiled.json"),
        domain.join("compiled.json"),
    )
    .unwrap();
    let row = serde_json::json!({
        "title": title,
        "why": why,
        "doneWhen": done_when,
        "notes": "none",
        "area": "supervision",
    });
    let mut child = scene
        .command(&["backlog", "add", "--input", "-", "--json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(row.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "backlog add: {}", text(&out));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    let data = if answer["data"].is_object() {
        &answer["data"]
    } else {
        &answer
    };
    data["id"].as_str().unwrap().to_owned()
}

// No other test proves the fast-lane verb's wiring: it is new (plan 261213-0816-fast-lane-and-unblocking,
// criterion 2). The renderer, the refusals and the slot rule are owned by the supervision crate's tests.
#[test]
fn fast_lane_lands_one_plan_commit_and_starts_one_lead_and_at_the_cap_writes_the_plan_ready() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: fast_lane_lands_one_plan_commit_and_starts_one_lead_and_at_the_cap_writes_the_plan_ready: running under the fgOS gate");
        return;
    }
    let config = WATCHER_CONFIG.replace(
        "supervisor:\n",
        "supervisor:\n  maxLeads: 1\n  fastLaneLeads: 1\n",
    );
    let scene = Scene::new("fast-lane", &config);
    let heads = scene.serve_heads();
    // A repeated call resumes a running plan whose lead is gone, so the lead must stay.
    heads.keep_briefed_heads_running();
    // A normal plan holds the one maxLeads slot: only the fast-lane reserve is free.
    scene.data(&[
        "backlog",
        "set",
        &format!("plan:{PLAN}"),
        "--status",
        "running",
    ]);
    commit_coding_routes(&scene);
    let first = add_backlog_row(&scene, "Fix one hunk");
    let second = add_backlog_row(&scene, "Fix another hunk");
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    let remote = scene.root.join("remote.git");
    let before = git(&remote, &["rev-parse", "main"]);

    let admitted = scene.data(&["supervisor", "fast-lane", &first, "--json"]);
    assert_eq!(admitted["admitted"], true, "{admitted}");
    let dir = admitted["plan"].as_str().unwrap().to_owned();
    assert!(dir.ends_with(&format!("-fast-{first}")), "{dir}");
    let tip = git(&remote, &["rev-parse", "main"]);
    assert_eq!(git(&remote, &["rev-parse", "main~1"]), before, "one commit");
    // One paths land carries the rendered plan record; land itself renders nothing.
    let files = git(&remote, &["show", "--name-only", "--format=", &tip]);
    for file in [
        format!("plans/{dir}/phase-01-fast-lane.md"),
        format!("plans/{dir}/plan.md"),
    ] {
        assert!(files.lines().any(|l| l == file), "{file}: {files}");
    }
    let plan = git(&remote, &["show", &format!("{tip}:plans/{dir}/plan.md")]);
    // The landed file is always `ready` and names no lead: `running` and the lead come from the claim.
    assert!(plan.contains("lane: fast\nstatus: ready\n"), "{plan}");
    assert!(!plan.contains("lead:"), "{plan}");
    assert!(plan.contains(&format!("source:\n  - {first}\n")), "{plan}");
    let lead = admitted["lead"].as_str().unwrap();
    let name = lead.strip_prefix("head:lead-").unwrap();
    assert_eq!(scene.head_starts(), vec![format!("head-lead-{name}-1")]);
    let record = scene.data(&["backlog", "show", &format!("plan:{dir}"), "--json"]);
    assert_eq!(record["status"], "running", "{record}");

    // Both the maxLeads slot and the reserve are taken: the next row is written ready and nothing starts.
    let held = scene.data(&["supervisor", "fast-lane", &second, "--json"]);
    assert_eq!(held["admitted"], false, "{held}");
    assert_eq!(held["hold"], "held-max-leads", "{held}");
    let dir = held["plan"].as_str().unwrap();
    let plan = git(&remote, &["show", &format!("main:plans/{dir}/plan.md")]);
    assert!(plan.contains("lane: fast\nstatus: ready\n"), "{plan}");
    assert_eq!(scene.head_starts().len(), 1, "no second lead");
    let record = scene.data(&["backlog", "show", &format!("plan:{dir}"), "--json"]);
    assert_eq!(record["status"], "ready", "{record}");
    // The admitted plan's claim has its entry; the held one took no claim and has none.
    use fgos_supervision::ledger::Status;
    let on_ledger: Vec<_> = scene
        .entries()
        .into_iter()
        .map(|e| (e.phase.artifact, e.status))
        .collect();
    let admitted_plan = format!("plan:{}", admitted["plan"].as_str().unwrap());
    assert_eq!(on_ledger, [(admitted_plan, Status::Running)]);

    // A row already in a live plan's source is refused by name.
    let again = scene.run(&["supervisor", "fast-lane", &first, "--json"]);
    assert!(!again.status.success());
    assert!(
        text(&again).contains("row-already-planned"),
        "{}",
        text(&again)
    );
}

// The one wiring proof of what a lead's cage opens: the confined head really started, its stand-in agent trying each
// write from inside the sandbox.
#[test]
fn a_started_lead_writes_and_saves_its_plan_worktree_and_nothing_else() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_started_lead_writes_and_saves_its_plan_worktree_and_nothing_else: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("lead-cage", WATCHER_CONFIG);
    let _heads = scene.serve_heads();
    let project = scene.project();
    git(&project, &["add", "-f", "fgos"]);
    git(&project, &["commit", "-q", "-m", "agents"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let probe = r#"#!/bin/sh
tree=$(echo "$PWD"-worktrees/*-plan)
log="$tree/probe.log"
say() { if ( echo x > "$2" ) 2>/dev/null; then echo "$1=written"; else echo "$1=refused"; fi >> "$log"; }
say tree "$tree/probe.txt"
say main "$PWD/probe.txt"
say gitfile "$tree/.git"
say fgos "$tree/.fgos/probe.txt"
echo "target=$CARGO_TARGET_DIR" >> "$log"
cd "$tree" && "$FGOS_HOST_BIN" session save probe.txt --message "probe: save" >> "$log" 2>&1
echo "save=$?" >> "$log"
exec sleep 300
"#;
    let bin = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(scene.root.file_name().expect("scene root has a name"))
        .join("bin/claude");
    fgos_process::test_support::install_script(&bin, probe.as_bytes());
    let name = format!("demo-{PLAN}");
    let started = scene.data(&["session", "start", "lead", "--name", &name, "--json"]);
    let tree = scene.root.join(format!("project-worktrees/{PLAN}-plan"));
    let log = tree.join("probe.log");
    for _ in 0..600 {
        if fs::read_to_string(&log).is_ok_and(|text| text.contains("save=")) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let seen = fs::read_to_string(&log).unwrap_or_else(|e| panic!("{e}: {started}"));
    // The scene lies under /tmp, which the cage replaces with its own: a write to the main checkout can land in that
    // private copy, so the host's file is what is judged.
    assert!(
        !project.join("probe.txt").exists(),
        "the main checkout was written: {seen}"
    );
    // The lead builds in its own worktree's directory.
    let built_in = format!("project-worktrees/targets/{PLAN}-plan");
    for line in [
        "tree=written",
        "gitfile=refused",
        "fgos=refused",
        built_in.as_str(),
        "save=0",
    ] {
        assert!(seen.contains(line), "{line}: {seen}");
    }
    assert_eq!(
        git(&tree, &["log", "-1", "--format=%s"]).trim(),
        "probe: save",
        "{seen}"
    );
}

// The rules are the supervision crate's and the coding pack's; this proves the wiring: intake refuses a row that
// needs a live head, or whose named files the pack's smallness rule refuses, by name before any plan is written or
// any lead is started (rows p-eo4ez32zuz, p-k3mcmjeobn).
#[test]
fn fast_lane_refuses_a_live_proof_row_and_a_too_big_or_guarded_row_before_any_plan_or_lead() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: fast_lane_refuses_a_live_proof_row_and_a_too_big_or_guarded_row_before_any_plan_or_lead: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("fast-lane-intake", WATCHER_CONFIG);
    release(&scene.root, STUB_CODING);
    let _heads = scene.serve_heads();
    commit_coding_routes(&scene);
    let live = add_backlog_row_text(
        &scene,
        "Prove it live",
        "Why.",
        "It passes on the activated release.",
    );
    let big = add_backlog_row_text(
        &scene,
        "Edit a contract",
        "Change src/g.rs.",
        "src/g.rs holds.",
    );
    fs::create_dir_all(scene.project().join("src")).unwrap();
    fs::write(scene.project().join("src/g.rs"), "fn g() {}\n").unwrap();
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    let plans_before = git(
        &scene.project(),
        &["ls-tree", "-r", "--name-only", "main", "plans"],
    );

    let refused_live = scene.run(&["supervisor", "fast-lane", &live, "--json"]);
    assert!(!refused_live.status.success());
    assert!(
        text(&refused_live).contains("row-needs-live-proof"),
        "{}",
        text(&refused_live)
    );

    let release_dir = scene.root.join("release");
    let errors = serde_json::json!([{ "code": "fast-lane-not-small", "message": "src/g.rs matches a guarded path" }]);
    let data = serde_json::json!({ "ok": false, "plans": [{ "dir": "x", "errors": errors }] });
    fs::write(
        release_dir.join("answer"),
        serde_json::json!({ "data": data }).to_string(),
    )
    .unwrap();
    fs::write(release_dir.join("code"), "1").unwrap();
    let refused_big = scene.run(&["supervisor", "fast-lane", &big, "--json"]);
    assert!(!refused_big.status.success());
    let shown = text(&refused_big);
    assert!(
        shown.contains("fast-lane-not-small") && shown.contains("src/g.rs"),
        "{shown}"
    );

    assert_eq!(
        git(
            &scene.project(),
            &["ls-tree", "-r", "--name-only", "main", "plans"]
        ),
        plans_before
    );
    assert!(scene.head_starts().is_empty(), "no lead started");
}

// No other test proves the door's lock: two calls for one row must leave one plan (plan 261219-2354-fast-lane-hardening,
// criterion 1).
#[test]
fn two_concurrent_fast_lane_calls_for_one_row_leave_one_plan_and_refuse_the_second_by_name() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: two_concurrent_fast_lane_calls_for_one_row_leave_one_plan_and_refuse_the_second_by_name: running under the fgOS gate");
        return;
    }
    let config = WATCHER_CONFIG.replace(
        "supervisor:\n",
        "supervisor:\n  maxLeads: 1\n  fastLaneLeads: 1\n",
    );
    let scene = Scene::new("fast-lane-twice", &config);
    let heads = scene.serve_heads();
    // A repeated call resumes a running plan whose lead is gone, so the lead must stay.
    heads.keep_briefed_heads_running();
    commit_coding_routes(&scene);
    let row = add_backlog_row(&scene, "Fix one hunk");
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    let args = ["supervisor", "fast-lane", row.as_str(), "--json"];
    let spawn = || {
        let mut command = scene.command(&args);
        command.stdout(std::process::Stdio::piped());
        command.stderr(std::process::Stdio::piped());
        command.spawn().unwrap()
    };
    let (first, second) = (spawn(), spawn());
    let (a, b) = (
        first.wait_with_output().unwrap(),
        second.wait_with_output().unwrap(),
    );
    let wins = [&a, &b].iter().filter(|o| o.status.success()).count();
    assert_eq!(wins, 1, "one call wins: {} / {}", text(&a), text(&b));
    let loser = if a.status.success() { &b } else { &a };
    assert!(
        text(loser).contains("row-already-planned"),
        "{}",
        text(loser)
    );
    let remote = scene.root.join("remote.git");
    let plans = git(&remote, &["ls-tree", "--name-only", "main:plans/"]);
    let planned = plans
        .lines()
        .filter(|l| l.ends_with(&format!("-fast-{row}")))
        .count();
    assert_eq!(planned, 1, "{plans}");
    assert_eq!(scene.head_starts().len(), 1, "one lead");
}

/// What `fgos internal claim-head --row <id>` answered: its exit success and its one JSON line.
fn claim_row(scene: &Scene, id: &str) -> (bool, Value) {
    let out = scene.run(&[
        "internal",
        "claim-head",
        "--row",
        id,
        "--head",
        "head:planner-demo",
        "--json",
    ]);
    let line: Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("claim-head {id}: {e}: {}", text(&out)));
    (out.status.success(), line)
}

#[test]
fn claim_planner_takes_a_proposed_row_through_the_record_and_refuses_every_other_input_by_its_code()
{
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: claim_planner_takes_a_proposed_row_through_the_record_and_refuses_every_other_input_by_its_code: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("claim-row", WATCHER_CONFIG);
    let refused = |id: &str, code: &str| {
        let (ok, line) = claim_row(&scene, id);
        assert!(!ok, "{id}: {line}");
        assert_eq!(line["code"], code, "{id}: {line}");
    };
    refused("p-aaaaaaaaaa", "row-not-found");
    refused("not-a-row-id", "claim-usage");

    // A row without its `Done when` heading is not ready, whatever its status. The door only adds a row with that
    // heading, so this is a row not copied into the record: its text is its file.
    let headless = "p-bbbbbbbbbb";
    let file = scene
        .project()
        .join(format!("plans/backlog/{headless}-headless-row.md"));
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        format!(
            "---\nid: {headless}\ntitle: Headless row\nstatus: proposed\n---\n\n\
             # Why\n\nbecause\n\n# Finished when\n\ndone\n"
        ),
    )
    .unwrap();
    refused(headless, "row-not-ready");
    // The rows below are added through the door, which must meet a checkout with no stray file.
    fs::remove_file(&file).unwrap();

    // A proposed row with the heading is claimed, and a second claim by the same planner is ours.
    let proposed = add_backlog_row(&scene, "Proposed row");
    let (ok, line) = claim_row(&scene, &proposed);
    assert!(ok, "{line}");
    assert_eq!(line["claim"], "claimed", "{line}");
    let (ok, line) = claim_row(&scene, &proposed);
    assert!(ok, "{line}");
    assert_eq!(line["claim"], "ours", "{line}");

    // A row that is no longer proposed is refused. `in-flight` is the row status next to `proposed`; `ready` is a
    // plan's status and the door refuses it on a row.
    let moved = add_backlog_row(&scene, "Moved row");
    scene.data(&["backlog", "set", &moved, "--status", "in-flight", "--json"]);
    refused(&moved, "row-not-ready");
}

/// A fake herdr (the run-supervisor crate's stand-in CLI, answering from files) whose one allocated slot `key` reads as
/// an idle agent; the returned listener is the fake server's socket and stays open while the test runs.
struct IdleHerdr {
    env: Vec<(String, String)>,
    dir: PathBuf,
    _server: UnixListener,
}

impl IdleHerdr {
    /// Shows a working agent once a brief was typed, so the delivery is confirmed. A head whose brief stays
    /// unconfirmed is cancelled a few seconds later, and its role goes free.
    fn keep_briefed_heads_running(&self) {
        fs::write(
            self.dir.join("screen.after-brief.txt"),
            "Working... (esc to interrupt)\n",
        )
        .unwrap();
    }
}

impl Drop for IdleHerdr {
    /// Stops every agent process a test launched in a fake pane.
    fn drop(&mut self) {
        for entry in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("script") && name.ends_with(".pid") {
                if let Ok(pid) = fs::read_to_string(entry.path()) {
                    let _ = Command::new("kill").arg(pid.trim()).status();
                }
            }
        }
    }
}

fn idle_herdr(scene: &Scene, key: &str) -> IdleHerdr {
    idle_herdr_with(scene, key, false)
}

/// [`idle_herdr`]; with `agent_running` the slot also runs a long-lived process in its foreground, and the screen
/// shows an idle Claude Code composer under an earlier exchange that already holds the line `continue`.
fn idle_herdr_with(scene: &Scene, key: &str, agent_running: bool) -> IdleHerdr {
    idle_herdr_slots(scene, &[key], agent_running)
}

/// [`idle_herdr_with`] over several slots, one pane each in the order of `keys` (fk:p1, fk:p2, ...).
fn idle_herdr_slots(scene: &Scene, keys: &[&str], agent_running: bool) -> IdleHerdr {
    use fgos_terminal_control::{
        core::{Core, CoreConfig},
        driver::herdr::{HerdrConfig, HerdrDriver},
        policy::{policy_by_name, Limits},
        port::{AllocateRequest, Display},
    };
    let bin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/run-supervisor/rust/tests/fixtures/fake-herdr-pane.py");
    let dir = scene.root.join("herdr");
    fs::create_dir_all(&dir).unwrap();
    let socket = dir.join("herdr.sock");
    let server = UnixListener::bind(&socket).unwrap();
    fs::write(
        dir.join("explain.json"),
        r#"{"agent":"claude","state":"idle","visible_idle":true,"visible_working":false,"visible_blocker":false}"#,
    )
    .unwrap();

    let wrapper = scene.root.join("herdr-bin");
    fgos_process::test_support::install_script(
        &wrapper,
        format!(
            "#!/bin/sh\nFAKE_HERDR_DIR='{}' exec python3 '{}' \"$@\"\n",
            dir.display(),
            bin.display()
        )
        .as_bytes(),
    );
    let mut herdr = HerdrConfig::new(bin.to_string_lossy().into_owned());
    herdr.socket_path = Some(socket.to_string_lossy().into_owned());
    herdr
        .env
        .push(("FAKE_HERDR_DIR".into(), dir.to_string_lossy().into_owned()));
    let driver = HerdrDriver::new(herdr);
    let policy = policy_by_name(None).unwrap();
    let core = Core::new(
        &driver,
        policy.as_ref(),
        CoreConfig {
            state_root: scene.root.join("state"),
            limits: Limits {
                min_cols: 1,
                min_rows: 1,
                max_panes_per_tab: 8,
            },
            allocation_grace_ms: 60_000,
            launch_identify_timeout_ms: 5_000,
            shell_ready_timeout_ms: 10_000,
        },
    );
    for key in keys {
        core.allocate(&AllocateRequest {
            key: (*key).into(),
            group_key: (*key).into(),
            display: Display {
                title: Some((*key).into()),
                ..Default::default()
            },
            group_size: None,
            cwd: None,
            env: Default::default(),
        })
        .expect("allocate the slot");
    }
    if agent_running {
        let earlier: String = (1..=8).map(|n| format!("tool output line {n}\n")).collect();
        let screen = format!("> continue\n{earlier}❯\n──────\n");
        fs::write(dir.join("screen.txt"), screen).unwrap();
        for key in keys {
            core.launch(
                key,
                &fgos_terminal_control::port::LaunchSpec {
                    command: "sh".into(),
                    args: vec!["-c".into(), "sleep 300; true".into()],
                    cwd: "/".into(),
                    env: Default::default(),
                    expect: None,
                },
            )
            .expect("launch the stand-in agent");
        }
    }
    IdleHerdr {
        dir: dir.clone(),
        env: vec![
            (
                "FGOS_HERDR_BIN".into(),
                wrapper.to_string_lossy().into_owned(),
            ),
            ("FAKE_HERDR_DIR".into(), dir.to_string_lossy().into_owned()),
            (
                "HERDR_SOCKET_PATH".into(),
                socket.to_string_lossy().into_owned(),
            ),
        ],
        _server: server,
    }
}

#[test]
fn a_wake_stops_an_idle_finished_lead_through_the_real_adapter_and_session_stop_names_its_role() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_wake_stops_an_idle_finished_lead_through_the_real_adapter_and_session_stop_names_its_role: running under the fgOS gate");
        return;
    }
    // A lead whose role names a head lineage is ended through its run supervisor; one started by hand has no lineage,
    // and the host declines its stop with exit 0 and `stopped: false`: the span records the refusal, not a stop.
    for (placed, outcome, error) in [
        (true, "stopped-finished", ""),
        (false, "stop-failed", "no-supervisor"),
    ] {
        a_finished_lead_is_woken_over(placed, outcome, error);
    }
}

/// A plan done under `lead:S1`, whose holder sits idle; with `placed` the role is held over a head the host really
/// started (lineage `lead-<name>`), else over a bare terminal slot.
fn a_finished_lead_is_woken_over(placed: bool, outcome: &str, error: &str) {
    let scene = Scene::new("idle-lead", WATCHER_CONFIG);
    let project = scene.project();
    let name = "demo-260101-0000-demo";
    let (_herdr, key) = if placed {
        let heads = scene.serve_heads();
        let started = scene.data(&["session", "start", "lead", "--name", name, "--json"]);
        (heads, started["key"].as_str().unwrap().to_owned())
    } else {
        let herdr = idle_herdr(&scene, "slot-s1");
        scene.vars.borrow_mut().extend(herdr.env.iter().cloned());
        (herdr, "slot-s1".to_owned())
    };
    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let body = fs::read_to_string(&plan).unwrap();
    fs::write(
        &plan,
        body.replace("status: ready\n", "status: done\nlead: lead:S1\n"),
    )
    .unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "finish plan"]);
    git(&project, &["push", "-q", "origin", "main"]);
    register_session_at(
        &scene,
        "lead:S1",
        "idle-lead-session",
        Some(&key),
        false,
        None,
        placed.then_some(("lead", name)),
    );

    let out = scene.run(&["supervisor", "wake", "--json"]);
    assert!(out.status.success(), "{}", text(&out));
    // The stop reached the head the role names: its attempt is closed and its lineage record stamped retired.
    let lineage = project.join(format!(
        ".fgos/runtime/session-rotation/lead-{name}/placement.json"
    ));
    if placed {
        let record: Value = serde_json::from_slice(&fs::read(&lineage).unwrap()).unwrap();
        assert!(record["retiredAt"].is_string(), "{record}: {}", text(&out));
        let run = record["runDir"].as_str().unwrap();
        assert!(Path::new(run).join("closed.json").exists(), "{record}");
    } else {
        assert!(!lineage.exists(), "no head was placed");
    }
    // The span of the stop names the lead and carries the host's reason when the stop was declined.
    let records = observe_records(&project.join(".fgos/observe"));
    let span = records
        .iter()
        .find(|r| r.contains("\"lead:S1\""))
        .unwrap_or_else(|| panic!("no span names the lead: {records:?}"));
    assert!(span.contains(&format!("\"{outcome}\"")), "{span}");
    assert!(span.contains(&format!("\"{error}\"")), "{span}");
}

/// The text of every record file under the observe directory.
fn observe_records(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        let Ok(entries) = fs::read_dir(&next) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if let Ok(body) = fs::read_to_string(&path) {
                found.extend(body.lines().map(str::to_owned));
            }
        }
    }
    found
}

#[test]
fn plans_lists_the_trunk_portfolio_with_what_the_supervisor_may_start() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: plans_lists_the_trunk_portfolio_with_what_the_supervisor_may_start: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("plans", WATCHER_CONFIG);
    seed_ready_plan(&scene);
    let view = scene.data(&["supervisor", "plans", "--json"]);
    let plans = view["plans"].as_array().unwrap();
    assert_eq!(plans.len(), 1, "{view}");
    assert_eq!(plans[0]["dir"], PLAN);
    assert_eq!(plans[0]["status"], "ready");
    // Admissible is judged from this machine's list, and no run has listed anything yet.
    assert_eq!(plans[0]["admissible"], false);
    assert_eq!(view["maxLeads"], 4);
}

#[test]
fn plans_hold_a_ready_plan_of_another_machine_and_show_its_running_one_as_elsewhere() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: plans_hold_a_ready_plan_of_another_machine_and_show_its_running_one_as_elsewhere: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("plans-other-machine", WATCHER_CONFIG);
    seed_ready_plan(&scene);
    // The other machine's claim is a fact of this record: the door resolves the writer's identity once, so the one
    // `claim` runs under that machine's id and the record keeps `host: <that machine>` from then on.
    let other = "fg-other-abc123";
    let id_file = scene.root.join("state/machine-id");
    let mine = fs::read_to_string(&id_file).unwrap();
    fs::write(&id_file, format!("{other}\n")).unwrap();
    let base = git(&scene.root.join("remote.git"), &["rev-parse", "main"]);
    scene.data(&[
        "backlog",
        "claim",
        &format!("plan:{PLAN}"),
        "--holder",
        "lead:S6A",
        "--claim-base",
        &base,
        "--json",
    ]);
    fs::write(&id_file, &mine).unwrap();
    let view = scene.data(&["supervisor", "plans", "--json"]);
    assert_eq!(view["plans"][0]["admissible"], false, "{view}");
    scene.data(&["supervisor", "wake", "--json"]);
    assert!(wake_errors(&scene).iter().any(|e| e == "held-not-listed"));

    // This machine writes the status: the id file is back to its own id by now, so the `set` runs as this machine,
    // while the plan's `lead` and `host` stay the other machine's.
    scene.data(&[
        "backlog",
        "set",
        &format!("plan:{PLAN}"),
        "--status",
        "running",
    ]);
    let view = scene.data(&["supervisor", "plans", "--json"]);
    assert_eq!(view["plans"][0]["runningElsewhere"], true, "{view}");
    assert_eq!(view["plans"][0]["host"], other, "{view}");
    assert!(view["plans"][0].get("leadLive").is_none(), "{view}");
    assert_eq!(view["leadsLive"], 0, "{view}");
}

/// Takes the demo plan (`running`, lead `lead:S6A`) and registers a live session holding that role.
fn take_plan_with_live_lead(scene: &Scene) {
    let project = scene.project();
    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let text = fs::read_to_string(&plan).unwrap();
    fs::write(
        &plan,
        text.replace("status: ready\n", "status: running\nlead: lead:S6A\n"),
    )
    .unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "take plan"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let state = scene.root.join("state");
    let info = fgos_identity::session_for(
        &state,
        &fgos_identity::resolve::WriterKey {
            source: "CLAUDE_CODE_SESSION_ID",
            value: "lead-session",
        },
        None,
    )
    .unwrap()
    .info;
    let entry = fgos_identity::directory::Entry::new(
        info.id,
        info.handle,
        "claude".to_string(),
        Some(PROJECT_ID.to_string()),
        None,
        vec!["lead:S6A".to_string()],
        fgos_identity::current::os_record(std::process::id()),
    );
    fgos_identity::directory::register(&state, entry, false, &fgos_process::facts::judge_here)
        .unwrap();
}

#[test]
fn a_running_plan_whose_named_lead_role_is_held_by_a_live_non_head_session_reports_lead_live() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_running_plan_whose_named_lead_role_is_held_by_a_live_non_head_session_reports_lead_live: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("plans-lead", WATCHER_CONFIG);
    take_plan_with_live_lead(&scene);
    let view = scene.data(&["supervisor", "plans", "--json"]);
    assert_eq!(view["plans"][0]["leadLive"], true, "{view}");
    assert_eq!(view["leadsLive"], 1, "{view}");
}

const PHASE_QUESTION: &str = r#"{"stage":"planning","headline":"Which store do we use?","blocks":"phase 1","parts":{"what":"choose a store","cause":"two stores exist","options":[{"label":"A","does":"d","gain":"g","harm":"h","cost":"c","recommended":true},{"label":"B","does":"d","gain":"g","harm":"h","cost":"c"}],"recommendation":"A","default":"Without an answer the asker keeps store A for this plan","scope":{"allows":"A for this plan","forbids":"changing other plans"}}}"#;

#[test]
fn a_running_plan_with_an_open_question_in_the_store_counts_once_like_any_running_plan() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_running_plan_with_an_open_question_in_the_store_counts_once_like_any_running_plan: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("plans-question", WATCHER_CONFIG);
    take_plan_with_live_lead(&scene);
    fs::write(
        scene
            .project()
            .join(format!("plans/{PLAN}/phase-01-one.md")),
        "# one\n",
    )
    .unwrap();
    let mut ask = scene.command(&[
        "questions",
        "ask",
        "--ref",
        &format!("plan:{PLAN}#phase-01"),
        "--input",
        "-",
    ]);
    let mut child = ask
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(PHASE_QUESTION.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "ask: {}", text(&out));
    let view = scene.data(&["supervisor", "plans", "--json"]);
    assert_eq!(view["leadsLive"], 1, "{view}");
    assert!(view["leadsWaiting"].is_null(), "{view}");
}

#[test]
fn one_malformed_plan_is_named_and_does_not_hide_the_other_plans() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: one_malformed_plan_is_named_and_does_not_hide_the_other_plans: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("plans-malformed", WATCHER_CONFIG);
    seed_ready_plan(&scene);
    let project = scene.project();
    fs::create_dir_all(project.join("plans/broken")).unwrap();
    fs::write(
        project.join("plans/broken/plan.md"),
        "---\ncontract: plan-v1\ntitle: broken\nstatus: sideways\npriority: P2\nfootprint:\n  - src/**\ncreated: 2026-01-01\n---\n\n# Broken\n",
    )
    .unwrap();
    git(&project, &["add", "-f", "plans/broken/plan.md"]);
    git(&project, &["commit", "-q", "-m", "broken plan"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let view = scene.data(&["supervisor", "plans", "--json"]);
    let plans = view["plans"].as_array().unwrap();
    assert_eq!(plans.len(), 1, "{view}");
    assert_eq!(plans[0]["dir"], PLAN);
    let unreadable = view["unreadable"].as_array().unwrap();
    assert_eq!(unreadable.len(), 1, "{view}");
    assert_eq!(view["unreadableCount"], 1, "{view}");
    assert_eq!(unreadable[0]["dir"], "broken");
    assert_eq!(unreadable[0]["code"], "plan-status-unknown");
}

// The wiring proof of the plan-file guard on `fgos land` (its rules are owned by tests/plan_guard.rs and the port by
// wiring/head_relay.rs): the claim lines left the land-time checkpoint, so a branch landed outside a head frame is
// judged here or nowhere. The plan model is the one the repository's own coding pack declares, read from a release
// that ships it; two shipped packs whose plan globs meet refuse the land with the pack's own code.
#[test]
fn a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("land-claim", WATCHER_CONFIG);
    release(&scene.root, &[("coding", OWN_CODING_PACK)]);
    let project = scene.project();
    let origin = || {
        git(
            &scene.root.join("remote.git"),
            &["rev-parse", "refs/heads/main"],
        )
    };
    let before = origin();
    let plan = project.join("plans/261216-0000-claimed/plan.md");
    fs::create_dir_all(plan.parent().unwrap()).unwrap();
    git(&project, &["checkout", "-q", "-b", "claims"]);
    fs::write(
        &plan,
        "---\ntitle: claimed\nstatus: ready\nlead: lead:S9\n---\n\n# Claimed\n",
    )
    .unwrap();
    git(
        &project,
        &["add", "-f", "plans/261216-0000-claimed/plan.md"],
    );
    git(
        &project,
        &["commit", "-qm", "claim a plan the record never claimed"],
    );
    git(&project, &["checkout", "-q", "main"]);
    let out = scene.run(&["land", "claims", "--json"]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("claim-not-held"), "{}", text(&out));
    assert_eq!(origin(), before, "the trunk did not move");

    // A second pack whose plan glob can name a coding plan file makes the guard depend on pack order: refused.
    let other = "contract: domain-pack.v1\nname: other\nversion: 0.0.1\nbinary: fgos-other\nverbs:\n- name: brief\n  invoke: fgos other brief\n  description: A fixture verb.\nplanModel:\n  contract: brief-v1\n  files: plans/**\n  check: brief\n";
    release(
        &scene.root,
        &[("coding", OWN_CODING_PACK), ("other", other)],
    );
    let out = scene.run(&["land", "claims", "--json"]);
    assert!(!out.status.success(), "{}", text(&out));
    let said = text(&out);
    assert!(said.contains("pack-manifest-invalid"), "{said}");
    assert!(
        said.contains("'coding'") && said.contains("'other'"),
        "{said}"
    );
    assert_eq!(origin(), before, "the trunk did not move");
}

#[test]
fn land_pushes_a_branch_and_fast_forwards_local_main_with_no_gate_or_config() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: land_pushes_a_branch_and_fast_forwards_local_main_with_no_gate_or_config: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("land", WATCHER_CONFIG);
    let project = scene.project();
    git(&project, &["checkout", "-q", "-b", "topic"]);
    fs::write(project.join("src.txt"), "topic\n").unwrap();
    git(&project, &["commit", "-qam", "topic"]);
    git(&project, &["checkout", "-q", "main"]);
    // The note is the landing commit's body, byte for byte: also for a branch the trunk could fast-forward to,
    // and nothing in it is read by a shell or dropped as a comment.
    let note = "- why: `$(x)`\n\n# doubt: none";
    let landed = scene.data(&["land", "topic", "--note", note, "--json"]);
    let remote_tip = git(
        &scene.root.join("remote.git"),
        &["rev-parse", "refs/heads/main"],
    );
    assert_eq!(
        git(
            &project,
            &["log", "-1", "--first-parent", "--format=%B", "main"]
        ),
        format!("land topic\n\n{note}")
    );
    assert_eq!(landed["mainSha"], remote_tip, "{landed}");
    assert_eq!(landed["landedPaths"], serde_json::json!(["src.txt"]));
    assert_eq!(git(&project, &["rev-parse", "refs/heads/main"]), remote_tip);
    // Land is a trunk transaction only: the answer names no gate, and its steps are transaction steps.
    for gone in [
        "gatesRun",
        "gatesReused",
        "gateMs",
        "gateReports",
        "widensSettled",
        "checkpointWarning",
    ] {
        assert!(landed.get(gone).is_none(), "{gone}: {landed}");
    }
    // The answer names the deleted branch with its tip, so a lead can recreate it; a kept branch would carry
    // `branchKept` with its reason instead.
    let topic_tip = landed["branchDeleted"].as_str().unwrap_or_else(|| {
        panic!(
            "a fully merged branch is deleted and named: {landed}; kept: {}",
            landed["branchKept"]
        )
    });
    assert!(topic_tip.starts_with("topic at "), "{landed}");
    assert!(landed.get("branchKept").is_none(), "{landed}");

    // A squash land leaves the branch's commits off the target, so the branch stays and the answer says why.
    let squashed = Scene::new("land-squash", WATCHER_CONFIG);
    let project = squashed.project();
    git(&project, &["checkout", "-q", "-b", "topic"]);
    fs::write(project.join("src.txt"), "topic\n").unwrap();
    git(&project, &["commit", "-qam", "topic"]);
    git(&project, &["checkout", "-q", "main"]);
    let kept = squashed.data(&["land", "topic", "--squash", "--note", note, "--json"]);
    assert_eq!(
        git(&project, &["log", "-1", "--format=%B", "main"]),
        format!("land topic\n\n{note}")
    );
    assert!(kept.get("branchDeleted").is_none(), "{kept}");
    assert!(
        kept["branchKept"]
            .as_str()
            .is_some_and(|why| why.starts_with("topic kept: ")),
        "{kept}"
    );

    // A project with no land setting at all lands the same way: land reads no gate list.
    let ungated = Scene::new("land-gateless", "# @fgos:v1\n");
    let project = ungated.project();
    git(&project, &["checkout", "-q", "-b", "topic"]);
    fs::write(project.join("src.txt"), "topic\n").unwrap();
    git(&project, &["commit", "-qam", "topic"]);
    git(&project, &["checkout", "-q", "main"]);
    let landed = ungated.data(&["land", "topic", "--json"]);
    assert_eq!(
        landed["mainSha"],
        git(
            &ungated.root.join("remote.git"),
            &["rev-parse", "refs/heads/main"]
        ),
        "{landed}"
    );
}

// The wiring proof of the no-op answer of a paths land (when it is given is owned by
// `packages/land/rust/tests/land.rs`): no other test reads what the host answers and records for it.
#[test]
fn a_paths_land_of_unchanged_files_exits_0_and_records_no_refusal() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_paths_land_of_unchanged_files_exits_0_and_records_no_refusal: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("land-noop", WATCHER_CONFIG);
    let project = scene.project();
    let tip = git(&project, &["rev-parse", "refs/heads/main"]);
    let argv = ["land", "--paths", "src.txt", "--message", "unchanged"];
    let answer = scene.data(&[argv.as_slice(), &["--json"]].concat());
    assert_eq!(answer["landed"], false, "{answer}");
    assert_eq!(answer["landedPaths"], serde_json::json!([]), "{answer}");
    assert_eq!(answer["mainSha"], tip, "{answer}");
    let rows = |kind: &str| {
        scene.data(&[
            "metrics",
            "query",
            "--kind",
            kind,
            "--by",
            "fgos.land.outcome",
            "--json",
        ])["rows"]
            .clone()
    };
    let attempts = rows("fgos.land.attempt");
    assert_eq!(attempts.as_array().unwrap().len(), 1, "{attempts}");
    assert_eq!(
        attempts[0]["group"]["fgos.land.outcome"], "nothing-to-land",
        "{attempts}"
    );
    assert_eq!(attempts[0]["count"], 1, "{attempts}");
    let refusals = scene.data(&["metrics", "query", "--kind", "fgos.land.refusal", "--json"]);
    assert_eq!(refusals["rows"], serde_json::json!([]), "{refusals}");
    let friction = scene.data(&["friction", "classes", "--json"]);
    assert!(!friction.to_string().contains("land-"), "{friction}");
    let said = scene.run(&argv);
    assert!(said.status.success(), "{}", text(&said));
    assert!(
        text(&said).contains(&format!(
            "nothing to land: main {tip} already holds the named paths"
        )),
        "{}",
        text(&said)
    );

    fs::write(project.join("src.txt"), "edited\n").unwrap();
    let landed = scene.data(&[argv.as_slice(), &["--json"]].concat());
    assert_eq!(landed["landed"], true, "{landed}");
    assert_eq!(landed["landedPaths"], serde_json::json!(["src.txt"]));
}

#[test]
fn a_land_onto_the_trunk_asks_the_human_gate_door_through_the_real_host_and_no_iron_law() {
    // Owns: the host wires the land's consent port to the human gate door (the Iron Law refusal is retired), and
    // hands the door the admitted footprint of the running plan a `<slug>/plan` branch serves. The rules are owned by
    // `packages/human-gate/rust/tests/` and the port by `packages/land/rust/tests/land.rs`; no other test
    // runs `fgos land` over a project with risk classes.
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_land_onto_the_trunk_asks_the_human_gate_door_through_the_real_host_and_no_iron_law: running under the fgOS gate");
        return;
    }
    let config = format!(
        "{WATCHER_CONFIG}riskPaths:\n  classes:\n    guarded:\n      risk: high\n      patterns: [\"guarded/**\"]\n    other:\n      risk: high\n      patterns: [\"other/**\"]\n"
    );
    let scene = Scene::new("land-consent", &config);
    // The caller is an agent channel whatever ran the tests, so running the land is never the owner's own consent.
    scene
        .vars
        .borrow_mut()
        .push(("FGOS_CALLER_CHANNEL".to_owned(), "mcp".to_owned()));
    let project = scene.project();
    for (branch, path) in [
        ("guarded-topic", "guarded/x.txt"),
        ("plain/topic", "src.txt"),
    ] {
        git(&project, &["checkout", "-q", "-b", branch, "main"]);
        fs::create_dir_all(project.join(path).parent().unwrap()).unwrap();
        fs::write(project.join(path), "topic\n").unwrap();
        git(&project, &["add", path]);
        git(&project, &["commit", "-qm", branch]);
    }
    git(&project, &["checkout", "-q", "main"]);
    let remote_tip = || {
        git(
            &scene.root.join("remote.git"),
            &["rev-parse", "refs/heads/main"],
        )
    };
    let before = remote_tip();

    // A change to a high class has no grant: no Iron Law stops it first, the door asks once and the land waits for
    // the owner.
    let refused = scene.run(&["land", "guarded-topic", "--json"]);
    let out = text(&refused);
    assert!(!refused.status.success(), "{out}");
    assert!(!out.contains("iron-law"), "{out}");
    assert!(out.contains("[merge-consent-missing]"), "{out}");
    assert!(out.contains("merge work:guarded-topic"), "{out}");
    let pending = scene.data(&["gate", "show", "--pending", "--json"]);
    let asks = pending["subjects"][0]["pending"].as_array().unwrap();
    assert_eq!(asks.len(), 1, "{pending}");
    assert!(
        out.contains(asks[0]["askId"].as_str().unwrap()),
        "the refusal names the ask: {out}"
    );
    assert_eq!(remote_tip(), before, "a refused land pushed");

    // A change the policy lets through lands, and its policy grant is on the door's record.
    let landed = scene.data(&["land", "plain/topic", "--json"]);
    assert_eq!(landed["mainSha"], remote_tip(), "{landed}");
    let shown = scene.data(&["gate", "show", "--json"]);
    let plain = shown["subjects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["ref"] == "work:plain-topic")
        .unwrap_or_else(|| panic!("no policy grant for the landed branch: {shown}"));
    assert_eq!(plain["kind"], "merge", "{shown}");
    assert_eq!(plain["grants"].as_array().unwrap().len(), 1, "{shown}");
    assert!(plain["grants"][0].get("reasons").is_none(), "{shown}");

    // A running plan admitted at `base` with the footprint `guarded/**`. A widen to `other/**` reaches the trunk after
    // admission: it was never shown, so it does not count.
    let admitted = two_phase_plan("running").replace("- src/**\n", "- guarded/**\n");
    assert!(admitted.contains("\n- guarded/**\n"), "{admitted}");
    commit_plan(&scene, &admitted);
    let base = git(&project, &["rev-parse", "main"]);
    scene.data(&[
        "backlog",
        "set",
        &format!("plan:{PLAN}"),
        "--status",
        "running",
    ]);
    scene.data(&[
        "backlog",
        "claim",
        &format!("plan:{PLAN}"),
        "--holder",
        "lead:S6A",
        "--claim-base",
        &base,
        "--json",
    ]);
    let widened = admitted.replace("- guarded/**\n", "- guarded/**\n- other/**\n");
    assert!(widened.contains("\n- other/**\n"), "{widened}");
    commit_plan(&scene, &widened);
    let plan_branch = |paths: &[&str]| {
        git(&project, &["checkout", "-q", "-B", "demo/plan", "main"]);
        for path in paths {
            fs::create_dir_all(project.join(path).parent().unwrap()).unwrap();
            fs::write(project.join(path), "plan\n").unwrap();
            git(&project, &["add", path]);
        }
        git(&project, &["commit", "-qm", "plan work"]);
        git(&project, &["checkout", "-q", "main"]);
    };
    // One high path outside the admitted footprint (inside the later widen): the door asks.
    plan_branch(&["guarded/p.txt", "other/q.txt"]);
    let before = remote_tip();
    let refused = scene.run(&["land", "demo/plan", "--json"]);
    let out = text(&refused);
    assert!(!refused.status.success(), "{out}");
    assert!(out.contains("[merge-consent-missing]"), "{out}");
    assert!(out.contains("merge work:demo-plan"), "{out}");
    assert!(out.contains(" q-"), "the refusal names the ask: {out}");
    assert_eq!(remote_tip(), before, "a refused land pushed");
    // Inside the admitted footprint: it lands with no ask, and the policy grant names the plan and base.
    plan_branch(&["guarded/p.txt"]);
    let landed = scene.data(&["land", "demo/plan", "--json"]);
    assert_eq!(landed["mainSha"], remote_tip(), "{landed}");
    let shown = scene.data(&["gate", "show", "--json"]);
    let served = shown["subjects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["ref"] == "work:demo-plan")
        .unwrap_or_else(|| panic!("no gate state for the plan branch: {shown}"));
    let grants = served["grants"].as_array().unwrap();
    assert_eq!(grants.len(), 1, "{shown}");
    assert_eq!(
        grants[0]["reasons"],
        serde_json::json!([format!("approved-scope:plan:{PLAN}@{base}")]),
        "{shown}"
    );
}

#[test]
fn a_plan_branch_land_names_the_other_origin_branch_of_its_plan() {
    // Owns: the host ties branch names to a plan with `land_plan` and hands that to the land's sibling port. What
    // counts as unlanded is owned by `packages/land/rust/tests/land.rs`; no other test lands beside a second branch.
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_plan_branch_land_names_the_other_origin_branch_of_its_plan: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("land-sibling", WATCHER_CONFIG);
    let project = scene.project();
    fs::create_dir_all(project.join(format!("plans/{PLAN}"))).unwrap();
    commit_plan(&scene, &two_phase_plan("running"));
    scene.data(&[
        "backlog",
        "set",
        &format!("plan:{PLAN}"),
        "--status",
        "running",
    ]);
    for branch in ["demo/plan", "demo/plan-2", "scratch/x"] {
        let path = format!("src/{}.txt", branch.replace('/', "-"));
        git(&project, &["checkout", "-q", "-b", branch, "main"]);
        fs::create_dir_all(project.join("src")).unwrap();
        fs::write(project.join(&path), "topic\n").unwrap();
        git(&project, &["add", "-f", &path]);
        git(&project, &["commit", "-qm", branch]);
        git(&project, &["checkout", "-q", "main"]);
    }
    git(
        &project,
        &["push", "-q", "origin", "demo/plan-2", "scratch/x"],
    );
    let remote_tip = || {
        git(
            &scene.root.join("remote.git"),
            &["rev-parse", "refs/heads/main"],
        )
    };
    let before = remote_tip();

    let refused = scene.run(&["land", "demo/plan", "--json"]);
    let out = text(&refused);
    assert!(!refused.status.success(), "{out}");
    assert!(out.contains("[land-sibling-unlanded]"), "{out}");
    assert!(out.contains("`demo/plan-2` at "), "{out}");
    assert!(!out.contains("scratch/x"), "{out}");
    assert_eq!(remote_tip(), before, "a refused land pushed");

    // The branch of other work alone does not hold the plan's land.
    git(&project, &["push", "-q", "origin", ":demo/plan-2"]);
    let landed = scene.data(&["land", "demo/plan", "--json"]);
    assert_eq!(landed["mainSha"], remote_tip(), "{landed}");
}

#[test]
fn a_land_below_the_disk_floor_is_refused_capacity_held_and_makes_no_candidate() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_land_below_the_disk_floor_is_refused_capacity_held_and_makes_no_candidate: running under the fgOS gate");
        return;
    }
    let config = WATCHER_CONFIG.replace(
        "supervisor:\n",
        "supervisor:\n  diskFreeFloorGb: 100000000\n",
    );
    let scene = Scene::new("land-floor", &config);
    let project = scene.project();
    git(&project, &["checkout", "-q", "-b", "topic"]);
    fs::write(project.join("src.txt"), "topic\n").unwrap();
    git(&project, &["commit", "-qam", "topic"]);
    git(&project, &["checkout", "-q", "main"]);
    let before = git(&project, &["worktree", "list", "--porcelain"]);
    let refused = scene.run(&["land", "topic", "--json"]);
    assert!(!refused.status.success(), "{}", text(&refused));
    let out = text(&refused);
    assert!(out.contains("capacity-held"), "{out}");
    assert!(
        out.contains("GiB free") && out.contains("floor 100000000 GiB"),
        "names the measured value and the floor: {out}"
    );
    assert_eq!(
        git(&project, &["worktree", "list", "--porcelain"]),
        before,
        "a held land makes no candidate checkout"
    );
    let remote_tip = git(
        &scene.root.join("remote.git"),
        &["rev-parse", "refs/heads/main"],
    );
    let local_tip = git(&project, &["rev-parse", "refs/heads/main"]);
    assert_eq!(remote_tip, local_tip, "nothing was landed");
}

#[test]
fn slots_answers_the_lane_view_of_the_standard_pool_of_four() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: slots_answers_the_lane_view_of_the_standard_pool_of_four: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("slots", WATCHER_CONFIG);
    let view = scene.data(&["slots", "--json"]);
    let lanes = &view["lanes"];
    assert_eq!(lanes["ceiling"], 4, "{view}");
    assert_eq!(lanes["free"], 4, "{view}");
    assert_eq!(lanes["live"], 0, "{view}");
    assert!(lanes["seats"].is_array(), "{view}");
    let pool = &view["pool"];
    assert_eq!(pool["mode"], "fixed", "{view}");
    assert!(pool["level"].is_null(), "{view}");
    assert_eq!(pool["thresholds"]["low"], 30.0, "{view}");
    assert_eq!(pool["held"]["heads"], 0, "{view}");
    assert!(pool["waiting"].as_array().unwrap().is_empty(), "{view}");

    write_level(&scene, 6);
    let pool = scene.data(&["slots", "--json"])["pool"].clone();
    assert_eq!(pool["mode"], "measured", "{pool}");
    assert_eq!(pool["level"], 6, "{pool}");
    assert!(pool["changedAt"].as_u64().is_some(), "{pool}");
    assert!(pool["measuredAt"].as_u64().is_some(), "{pool}");
}

fn epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

/// Puts the scene's machine in measured mode at `level`, measured now.
fn write_level(scene: &Scene, level: u64) {
    let now = epoch_ms() / 1000;
    fgos_run_supervisor::machine_capacity::write_level(
        &scene.root.join("state"),
        &fgos_run_supervisor::machine_capacity::LevelRecord {
            level,
            changed_at: now,
            measured_at: now,
            unreadable_since: None,
        },
    )
    .unwrap();
}

// No other test joins the wake door to the machine's seat pool: the order between projects is owned by
// `packages/run-supervisor/rust/tests/lanes.rs`, the marker rules by the host's `head_marker_tests`.
#[test]
fn seat_admission_holds_the_project_behind_in_the_order_and_its_marker_keeps_the_seat_for_it() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: seat_admission_holds_the_project_behind_in_the_order_and_its_marker_keeps_the_seat_for_it: running under the fgOS gate");
        return;
    }
    use fgos_run_supervisor::lanes;
    let scene = Scene::new("seat-order", WATCHER_CONFIG);
    let _heads = scene.serve_heads();
    seed_ready_plan(&scene);
    let state = scene.root.join("state");
    let locks = state.join("locks");
    write_level(&scene, 2);
    fn request(project: &'static str) -> lanes::SeatRequest<'static> {
        lanes::SeatRequest {
            project,
            kind: lanes::WORKER_KIND,
            role: None,
            attempt_id: project,
            ceiling: 4,
            replaces: false,
        }
    }
    // One seat is left. This project holds the other one; the other project holds none and waits for a lead.
    let ours = lanes::take_seat(&locks, &state, &request(PROJECT_ID), 0).unwrap();
    let their_lead = lanes::waiter_id("p-other", "head:lead-other");
    lanes::write_waiter(
        &locks,
        &their_lead,
        &lanes::Waiter {
            project: "p-other".into(),
            kind: "lead".into(),
            role: Some("head:lead-other".into()),
            attempt_id: "theirs".into(),
            since: 1,
            fresh_until: epoch_ms() + 600_000,
            refused_by: lanes::RefusedBy::Level,
        },
    )
    .unwrap();
    let marker = || {
        lanes::read_waiters(&locks)
            .into_iter()
            .map(|(_, w)| w)
            .find(|w| w.project == PROJECT_ID && w.kind == "lead")
    };

    let lead_starts = || {
        let mut starts = scene.head_starts();
        starts.retain(|head| head.starts_with("head-lead-"));
        starts
    };
    scene.data(&["supervisor", "wake", "--json"]);
    assert!(lead_starts().is_empty(), "no lead starts");
    let first = marker().expect("a marker on disk");
    assert_eq!(
        first.role.as_deref(),
        Some("head:lead-demo-260101-0000-demo")
    );
    assert_eq!(first.refused_by, lanes::RefusedBy::Order);
    scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(marker().expect("the marker survives").since, first.since);

    // The seats change hands: the other project now holds more, so its waiting worker is behind this lead.
    lanes::remove_waiter(&locks, &their_lead);
    drop(ours);
    let _theirs = lanes::take_seat(&locks, &state, &request("p-other"), 0).unwrap();
    let refused = lanes::ask_seat(&locks, &state, &request("p-other")).unwrap_err();
    assert!(
        matches!(
            refused,
            lanes::SeatError::Refused {
                by: Some(lanes::RefusedBy::Order),
                ..
            }
        ),
        "{refused:?}"
    );

    scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(
        lead_starts(),
        ["head-lead-demo-260101-0000-demo-1"],
        "the lead takes the seat kept for it"
    );
    assert!(marker().is_none(), "a seated lead has no marker");
}

#[test]
fn supervisor_widens_of_one_phase_wait_as_pending_footprint_without_a_main_commit() {
    let scene = Scene::new("widen-running", WATCHER_CONFIG);
    let project = scene.project();
    let plan_path = project.join(format!("plans/{PLAN}/plan.md"));
    let content = "---\n\
contract: plan-v1\n\
title: demo\n\
status: running\n\
priority: P2\n\
footprint:\n\
  - src/**\n\
created: 2026-01-01\n\
lead: lead:S6A\n\
---\n\
\n\
# Demo\n\
\n\
## Acceptance criteria\n\
\n\
1. First criterion.\n\
2. The supervisor runs fgos supervisor widen for any running plan: apps/fgos/tests/supervision_verbs.rs.\n\
\n\
## Phases\n\
\n\
| id | title | dependson | footprint | wave | status |\n\
|---|---|---|---|---|---|\n\
| 1 | one | - | `src/**` | 1 | running |\n";
    fs::write(&plan_path, content).unwrap();
    git(&project, &["add", "-f", "."]);
    git(
        &project,
        &["commit", "-q", "-m", "plan running with criteria"],
    );
    git(&project, &["push", "-q", "origin", "main"]);
    let commits_before = git(&project, &["rev-list", "--count", "main"]);

    let data = scene.data(&[
        "supervisor",
        "widen",
        PLAN,
        "--phase",
        "1",
        "--path",
        "tests/new_path.rs",
        "--path",
        "tests/other_path.rs",
        "--criterion",
        "2",
        "--json",
    ]);

    assert_eq!(data["plan"], PLAN, "{data}");
    assert_eq!(data["phase"], "1", "{data}");
    assert_eq!(data["criterion"], 2, "{data}");
    assert_eq!(
        data["added"],
        serde_json::json!(["tests/new_path.rs", "tests/other_path.rs"]),
        "{data}"
    );
    assert_eq!(data["unchanged"], serde_json::json!([]), "{data}");
    assert_eq!(data["overlaps"], serde_json::json!([]), "{data}");
    assert!(data["commit"].is_null(), "{data}");
    assert_eq!(data["pending"], true, "{data}");

    // A second widen of the same phase adds its own path and covers the first's as unchanged.
    let second = scene.data(&[
        "supervisor",
        "widen",
        PLAN,
        "--phase",
        "1",
        "--path",
        "tests/other_path.rs",
        "--path",
        "tests/third_path.rs",
        "--criterion",
        "1",
        "--json",
    ]);
    assert_eq!(
        second["added"],
        serde_json::json!(["tests/third_path.rs"]),
        "{second}"
    );
    assert_eq!(
        second["unchanged"],
        serde_json::json!(["tests/other_path.rs"]),
        "{second}"
    );

    // Neither widen made a main commit: the tip, the remote and plan.md are as they were.
    assert_eq!(
        git(&project, &["rev-list", "--count", "main"]),
        commits_before,
        "a widen makes no main commit"
    );
    assert_eq!(
        git(
            &scene.root.join("remote.git"),
            &["rev-parse", "refs/heads/main"]
        ),
        git(&project, &["rev-parse", "main"])
    );
    assert_eq!(
        git(&project, &["show", "main:plans/260101-0000-demo/plan.md"]),
        content.trim_end()
    );

    // Every footprint reader asks the host for the one effective footprint.
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert_eq!(
        footprint["footprint"],
        serde_json::json!([
            "src/**",
            "tests/new_path.rs",
            "tests/other_path.rs",
            "tests/third_path.rs"
        ]),
        "{footprint}"
    );
    assert_eq!(footprint["pending"].as_array().unwrap().len(), 2);

    // The closing land turns the plan `done`; the lead's request doors still read its footprint, widens included.
    fs::write(
        &plan_path,
        content.replace("status: running", "status: done"),
    )
    .unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "plan done"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let closed = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert_eq!(closed["footprint"], footprint["footprint"], "{closed}");

    // A normal plan answers the run frame the owner approved with it, a fast one the lane's, under the key the head
    // relay reads. With no approval on record there is none.
    assert!(footprint.get("frameCeiling").is_none(), "{footprint}");
    owner_approves_frame(&project, PLAN);
    let approved = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert_eq!(
        approved["frameCeiling"],
        serde_json::json!({
            "dispatches": 6, "mutatingDispatches": 2,
            "rigorFloors": ["high", "critical"], "question": "q-framed",
        }),
        "{approved}"
    );
    fs::write(
        &plan_path,
        content.replace("status: running", "status: running\nlane: fast"),
    )
    .unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "plan fast"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let fast = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert_eq!(
        fast["frameCeiling"],
        serde_json::json!({ "dispatches": 12, "mutatingDispatches": 3 }),
        "{fast}"
    );
}

/// Appends the owner's in-person `Approve` of `plan` with a run frame to the question stream, as the owner's own
/// terminal would (a test process under an agent CLI can only record an agent's answer).
fn owner_approves_frame(project: &Path, plan: &str) {
    use fgos_identity::shared::EntryLog;
    let log = identity_log::StoreLogDoor
        .open_stream(project, "m1/sam", fgos_questions::record::STREAM)
        .unwrap()
        .unwrap();
    let option =
        serde_json::json!({"label": "Approve", "does": "d", "gain": "g", "harm": "h", "cost": "c"});
    let at = "2100-01-01T00:00:00Z";
    EntryLog::append(
        log.as_ref(),
        fgos_questions::record::ASKED,
        serde_json::json!({
            "id": "q-framed", "askedAt": at, "stage": "approve-end-state",
            "asker": {"sessionId": "m1/sam", "handle": "sam", "roles": [], "machine": "m1"},
            "ref": {"value": format!("plan:{plan}"), "branch": "main", "commit": "0".repeat(40)},
            "headline": "h", "blocks": "b", "migrated": false,
            "parts": {
                "what": "w", "cause": "c", "options": [option], "recommendation": "Approve",
                "scope": {
                    "allows": "Run frame: dispatches=6, mutatingDispatches=2, rigorFloor=high",
                    "forbids": "f",
                },
            },
        }),
    )
    .unwrap();
    EntryLog::append(
        log.as_ref(),
        fgos_questions::record::ANSWERED,
        serde_json::json!({"id": "q-framed", "option": "Approve", "by": "owner", "answeredAt": at}),
    )
    .unwrap();
}

#[test]
fn supervisor_widen_into_another_active_plans_footprint_waits_pending_and_reports_overlaps() {
    let scene = Scene::new("widen-overlap", WATCHER_CONFIG);
    let project = scene.project();
    let plan_path = project.join(format!("plans/{PLAN}/plan.md"));
    let content = "---\n\
contract: plan-v1\n\
title: demo\n\
status: running\n\
priority: P2\n\
footprint:\n\
  - src/**\n\
created: 2026-01-01\n\
lead: lead:S6A\n\
---\n\
\n\
# Demo\n\
\n\
## Acceptance criteria\n\
\n\
1. First criterion.\n\
2. Criterion two.\n\
\n\
## Phases\n\
\n\
| id | title | dependson | footprint | wave | status |\n\
|---|---|---|---|---|---|\n\
| 1 | one | - | `src/**` | 1 | running |\n";
    fs::write(&plan_path, content).unwrap();

    let peer_dir = "260101-0001-peer";
    fs::create_dir_all(project.join(format!("plans/{peer_dir}"))).unwrap();
    let peer_content = "---\n\
contract: plan-v1\n\
title: peer\n\
status: running\n\
priority: P2\n\
footprint:\n\
  - shared/**\n\
created: 2026-01-01\n\
lead: lead:S6B\n\
---\n\
\n\
# Peer\n\
\n\
| id | title | dependson | footprint | wave | status |\n\
|---|---|---|---|---|---|\n\
| 1 | peer-one | - | `shared/**` | 1 | running |\n";
    fs::write(
        project.join(format!("plans/{peer_dir}/plan.md")),
        peer_content,
    )
    .unwrap();

    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "add peer running plan"]);
    git(&project, &["push", "-q", "origin", "main"]);

    let data = scene.data(&[
        "supervisor",
        "widen",
        PLAN,
        "--phase",
        "1",
        "--path",
        "shared/file.rs",
        "--criterion",
        "2",
        "--json",
    ]);

    assert!(data["commit"].is_null(), "{data}");
    assert_eq!(
        data["added"],
        serde_json::json!(["shared/file.rs"]),
        "{data}"
    );
    assert_eq!(
        data["overlaps"],
        serde_json::json!([
            {
                "plan": peer_dir,
                "paths": ["shared/file.rs"]
            }
        ]),
        "{data}"
    );

    // The widened path waits as pending; the peer's admission sees it through the effective footprint.
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert_eq!(
        footprint["footprint"],
        serde_json::json!(["src/**", "shared/file.rs"]),
        "{footprint}"
    );
}

#[test]
fn supervisor_widen_refuses_bad_args() {
    let scene = Scene::new("widen-bad-args", WATCHER_CONFIG);

    // Missing --criterion
    let out = scene
        .command(&[
            "supervisor",
            "widen",
            PLAN,
            "--phase",
            "1",
            "--path",
            "src/a.rs",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(text(&out).contains("bad-args"), "{}", text(&out));

    // plan-dir with '/'
    let out = scene
        .command(&[
            "supervisor",
            "widen",
            "nested/dir",
            "--phase",
            "1",
            "--path",
            "src/a.rs",
            "--criterion",
            "1",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(text(&out).contains("bad-args"), "{}", text(&out));
}

/// A two-phase plan whose phases share wave 1 and own `src/a/**` and `src/b/x.rs`.
fn two_phase_plan(status: &str) -> String {
    format!(
        "---\n\
contract: plan-v1\n\
title: demo\n\
status: {status}\n\
priority: P2\n\
footprint:\n\
  - src/**\n\
created: 2026-01-01\n\
lead: lead:S6A\n\
---\n\
\n\
# Demo\n\
\n\
## Acceptance criteria\n\
\n\
1. First criterion.\n\
\n\
## Phases\n\
\n\
| id | title | depends-on | footprint | wave | status |\n\
|---|---|---|---|---|---|\n\
| 1 | one | - | `src/a/**` | 1 | running |\n\
| 2 | two | - | `src/b/x.rs` | 1 | draft |\n"
    )
}

fn commit_plan(scene: &Scene, content: &str) {
    let project = scene.project();
    fs::write(project.join(format!("plans/{PLAN}/plan.md")), content).unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "plan"]);
    git(&project, &["push", "-q", "origin", "main"]);
}

fn widen_args<'a>(paths: &[&'a str], tail: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["supervisor", "widen", PLAN, "--phase", "1"];
    for path in paths {
        args.extend(["--path", path]);
    }
    args.extend_from_slice(tail);
    args.push("--json");
    args
}

#[test]
fn a_withdraw_takes_only_the_named_paths_out_of_the_pending_widens_and_makes_no_commit() {
    let scene = Scene::new("widen-withdraw", WATCHER_CONFIG);
    let project = scene.project();
    commit_plan(&scene, &two_phase_plan("running"));
    scene.data(&widen_args(
        &["lib/one.rs", "lib/two.rs"],
        &["--criterion", "1"],
    ));
    let commits_before = git(&project, &["rev-list", "--count", "main"]);

    let data = scene.data(&widen_args(&["lib/one.rs"], &["--withdraw"]));
    assert_eq!(
        data["withdrawn"],
        serde_json::json!(["lib/one.rs"]),
        "{data}"
    );
    assert_eq!(data["pending"], true, "{data}");
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    let listed = footprint["footprint"].to_string();
    assert!(listed.contains("lib/two.rs"), "{footprint}");
    assert!(!listed.contains("lib/one.rs"), "{footprint}");
    assert_eq!(
        git(&project, &["rev-list", "--count", "main"]),
        commits_before,
        "a withdraw makes no commit"
    );

    let last = scene.data(&widen_args(&["lib/two.rs"], &["--withdraw"]));
    assert_eq!(last["pending"], false, "{last}");
}

#[test]
fn a_withdraw_of_a_path_not_pending_in_the_phase_is_refused_and_changes_nothing() {
    let scene = Scene::new("widen-withdraw-missing", WATCHER_CONFIG);
    commit_plan(&scene, &two_phase_plan("running"));
    scene.data(&widen_args(&["lib/one.rs"], &["--criterion", "1"]));

    let out = scene
        .command(&widen_args(&["lib/one.rs", "lib/none.rs"], &["--withdraw"]))
        .output()
        .unwrap();
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("pending-widen-not-found"),
        "{}",
        text(&out)
    );
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert!(footprint["footprint"].to_string().contains("lib/one.rs"));

    let with_criterion = scene
        .command(&widen_args(
            &["lib/one.rs"],
            &["--withdraw", "--criterion", "1"],
        ))
        .output()
        .unwrap();
    assert!(
        text(&with_criterion).contains("bad-args"),
        "{}",
        text(&with_criterion)
    );
}

#[test]
fn a_withdraw_works_on_a_done_plan() {
    let scene = Scene::new("widen-withdraw-done", WATCHER_CONFIG);
    commit_plan(&scene, &two_phase_plan("running"));
    scene.data(&widen_args(&["lib/one.rs"], &["--criterion", "1"]));
    commit_plan(&scene, &two_phase_plan("done"));

    let data = scene.data(&widen_args(&["lib/one.rs"], &["--withdraw"]));
    assert_eq!(data["pending"], false, "{data}");
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert!(!footprint["footprint"].to_string().contains("lib/one.rs"));
}

#[test]
fn a_widen_that_puts_one_path_in_two_unfinished_phases_of_one_wave_is_refused_and_records_nothing()
{
    let scene = Scene::new("widen-same-wave", WATCHER_CONFIG);
    commit_plan(&scene, &two_phase_plan("running"));

    let out = scene
        .command(&widen_args(&["src/b/x.rs"], &["--criterion", "1"]))
        .output()
        .unwrap();
    assert!(!out.status.success(), "{}", text(&out));
    let shown = text(&out);
    assert!(shown.contains("widen-breaks-plan"), "{shown}");
    assert!(shown.contains("src/b/x.rs"), "{shown}");
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert_eq!(footprint["pending"], serde_json::json!([]), "{footprint}");
}

// The rule is the coding pack's (`domains/coding/rust/tests/plan_check.rs`); this proves the wiring: the widen door
// hands the pack the widened plan.md and refuses with its first message.
#[test]
fn supervisor_widen_on_a_fast_plan_refuses_with_the_coding_packs_first_message_without_pending_or_plan_edit_and_says_when_no_pack_checked_it(
) {
    let scene = Scene::new("widen-fast-not-small", WATCHER_CONFIG);
    release(&scene.root, STUB_CODING);
    let project = scene.project();
    let plan_path = project.join(format!("plans/{PLAN}/plan.md"));
    let content = format!(
        "---\n\
contract: plan-v1\n\
title: demo\n\
lane: fast\n\
status: running\n\
priority: P2\n\
footprint:\n\
  - plans/{PLAN}/**\n\
created: 2026-12-13\n\
lead: lead:S6A\n\
---\n\
\n\
# Demo\n\
\n\
## Acceptance criteria\n\
\n\
1. [core] First criterion.\n\
\n\
## Phases\n\
\n\
| id | title | depends-on | footprint | wave | status |\n\
|---|---|---|---|---|---|\n\
| 1 | one | - | `plans/{PLAN}/**` | 1 | ready |\n"
    );
    fs::write(&plan_path, &content).unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "fast plan running"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let commits_before = git(&project, &["rev-list", "--count", "main"]);
    let answer = |code: i32, errors: &[&str]| {
        let errors: Vec<Value> = errors
            .iter()
            .map(|m| serde_json::json!({ "code": "fast-lane-not-small", "message": m }))
            .collect();
        let data = serde_json::json!({ "ok": errors.is_empty(), "plans": [{ "dir": PLAN, "errors": errors }] });
        let release = scene.root.join("release");
        fs::write(
            release.join("answer"),
            serde_json::json!({ "data": data }).to_string(),
        )
        .unwrap();
        fs::write(release.join("code"), code.to_string()).unwrap();
    };
    let widen = |path: &str| {
        scene
            .command(&[
                "supervisor",
                "widen",
                PLAN,
                "--phase",
                "1",
                "--path",
                path,
                "--criterion",
                "1",
                "--json",
            ])
            .output()
            .unwrap()
    };

    answer(1, &["7 code paths (maxFiles is 6)", "second rule"]);
    let out = widen("src/g.rs");
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("fast-lane-not-small: 7 code paths (maxFiles is 6)"),
        "{}",
        text(&out)
    );
    let stub = |name: &str| fs::read_to_string(scene.root.join("release").join(name)).unwrap();
    let plan_dir = project.join(format!("plans/{PLAN}"));
    assert_eq!(
        stub("argv").lines().collect::<Vec<_>>(),
        [
            "plan",
            "check",
            plan_dir.to_str().unwrap(),
            "--only",
            "fast-lane",
            "--input",
            "-",
            "--dir",
            project.to_str().unwrap(),
            "--json",
        ]
    );
    assert!(
        stub("stdin").contains("src/g.rs"),
        "the pack judges the widened plan.md"
    );
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    assert_eq!(footprint["pending"], serde_json::json!([]), "{footprint}");
    assert_eq!(
        git(&project, &["rev-list", "--count", "main"]),
        commits_before
    );
    assert_eq!(
        fs::read_to_string(&plan_path).unwrap(),
        content,
        "plan.md must remain unchanged"
    );

    answer(0, &[]);
    let out = widen("Makefile");
    assert!(out.status.success(), "{}", text(&out));
    let ok: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(ok["data"]["added"], serde_json::json!(["Makefile"]), "{ok}");
    assert!(ok["data"].get("planCheck").is_none(), "{ok}");

    // A release that ships no coding pack checks nothing, and the answer says so.
    release(&scene.root, &[]);
    let out = widen("README.md");
    assert!(out.status.success(), "{}", text(&out));
    let unchecked: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(unchecked["data"]["planCheck"], "not-shipped", "{unchecked}");
}

// No other test makes two widens read the record before either writes.
#[test]
fn of_two_widens_at_once_the_later_writer_is_judged_again_over_the_earlier_one() {
    let scene = Scene::new("widen-race", WATCHER_CONFIG);
    release(&scene.root, STUB_CODING);
    let fast =
        two_phase_plan("running").replacen("status: running", "lane: fast\nstatus: running", 1);
    commit_plan(&scene, &fast);
    let release = scene.root.join("release");
    let passed = serde_json::json!({ "data": { "ok": true, "plans": [] } });
    fs::write(release.join("answer"), passed.to_string()).unwrap();
    fs::write(release.join("code"), "0").unwrap();
    let refused = serde_json::json!({ "data": { "ok": false, "plans": [{ "dir": PLAN, "errors":
        [{ "code": "fast-lane-not-small", "message": "both widens together" }] }] } });
    fs::write(release.join("refused"), refused.to_string()).unwrap();
    // The first check waits; a later one refuses a plan that holds both paths.
    fs::write(
        release.join("hook"),
        r#"if [ ! -f "$out/reached" ]; then
  : > "$out/reached"
  n=0
  while [ ! -f "$out/go" ] && [ "$n" -lt 600 ]; do sleep 0.1; n=$((n+1)); done
elif grep -q lib/one.rs "$out/stdin" && grep -q lib/two.rs "$out/stdin"; then
  cat "$out/refused"
  exit 1
fi
"#,
    )
    .unwrap();
    let first = scene
        .command(&widen_args(&["lib/one.rs"], &["--criterion", "1"]))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    for _ in 0..600 {
        if release.join("reached").exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(
        release.join("reached").exists(),
        "the first widen was never judged"
    );
    let second = scene.run(&widen_args(&["lib/two.rs"], &["--criterion", "1"]));
    fs::write(release.join("go"), "").unwrap();
    let first = first.wait_with_output().unwrap();

    assert!(second.status.success(), "{}", text(&second));
    assert!(!first.status.success(), "{}", text(&first));
    assert!(
        text(&first).contains("both widens together"),
        "{}",
        text(&first)
    );
    let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    let listed = footprint["footprint"].to_string();
    assert!(listed.contains("lib/two.rs"), "{footprint}");
    assert!(!listed.contains("lib/one.rs"), "{footprint}");
}

/// A fake request socket: answers the first request with `reply` and returns the request it read.
fn fake_socket(path: &Path, reply: Value) -> std::thread::JoinHandle<Value> {
    let listener = UnixListener::bind(path).unwrap();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut len = [0u8; 4];
        stream.read_exact(&mut len).unwrap();
        let mut body = vec![0u8; u32::from_be_bytes(len) as usize];
        stream.read_exact(&mut body).unwrap();
        let request: Value = serde_json::from_slice(&body).unwrap();
        let mut answer = reply;
        answer["id"] = request["id"].clone();
        let bytes = serde_json::to_vec(&answer).unwrap();
        stream
            .write_all(&(bytes.len() as u32).to_be_bytes())
            .unwrap();
        stream.write_all(&bytes).unwrap();
        request
    })
}

#[test]
fn a_confined_land_goes_through_the_request_socket_and_never_runs_the_native_verb() {
    let scene = Scene::new("confined-land", WATCHER_CONFIG);
    let socket = scene.root.join("head.sock");
    let server = fake_socket(
        &socket,
        serde_json::json!({"type": "REPLY", "result": "done", "data": {"ticket": "t1", "state": "running"}}),
    );
    let out = scene
        .command(&["land", "feature", "--json"])
        .env("FGOS_CONFINED", "1")
        .env("FGOS_HEAD_REQUEST_SOCKET", &socket)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let request = server.join().unwrap();
    assert_eq!(request["verb"], "land");
    assert_eq!(request["args"], serde_json::json!({"branch": "feature"}));
    let printed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(printed["ticket"], "t1");
}

#[test]
fn a_confined_queue_read_and_a_multi_id_handled_go_through_the_request_socket() {
    let scene = Scene::new("confined-queue", WATCHER_CONFIG);
    let socket = scene.root.join("head.sock");
    let server = fake_socket(
        &socket,
        serde_json::json!({"type": "REPLY", "result": "done", "data": {"events": [{"id": "e1"}]}}),
    );
    let out = scene
        .command(&["supervisor", "queue", "--json"])
        .env("FGOS_CONFINED", "1")
        .env("FGOS_HEAD_REQUEST_SOCKET", &socket)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let request = server.join().unwrap();
    assert_eq!(request["verb"], "fgos");
    assert_eq!(
        request["args"],
        serde_json::json!({"argv": ["supervisor", "queue"]})
    );
    let printed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(printed["events"][0]["id"], "e1");

    std::fs::remove_file(&socket).unwrap();
    let server = fake_socket(
        &socket,
        serde_json::json!({"type": "REPLY", "result": "done", "data": {"handled": 3}}),
    );
    let out = scene
        .command(&["supervisor", "handled", "a1", "b2", "c3", "--json"])
        .env("FGOS_CONFINED", "1")
        .env("FGOS_HEAD_REQUEST_SOCKET", &socket)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let request = server.join().unwrap();
    assert_eq!(request["verb"], "fgos");
    assert_eq!(
        request["args"],
        serde_json::json!({"argv": ["supervisor", "handled", "a1", "b2", "c3"]})
    );
}

#[test]
fn a_confined_worker_without_a_request_socket_reads_plans_and_queue_locally() {
    let scene = Scene::new("confined-reads", WATCHER_CONFIG);
    for verb in ["plans", "queue"] {
        let out = scene
            .command(&["supervisor", verb, "--json"])
            .env("FGOS_CONFINED", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{verb}: {}", text(&out));
        let printed: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert!(
            printed["data"]
                .get(if verb == "plans" { "plans" } else { "events" })
                .is_some(),
            "{verb}: {printed}"
        );
    }
    // A write verb still has no door without a socket.
    let out = scene
        .command(&["supervisor", "handled", "a1", "--json"])
        .env("FGOS_CONFINED", "1")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        text(&out).contains("request-socket-unavailable"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_confined_refusal_keeps_the_sockets_code_and_session_stop_is_asked_the_same_way() {
    let scene = Scene::new("confined-stop", WATCHER_CONFIG);
    let socket = scene.root.join("head.sock");
    let server = fake_socket(
        &socket,
        serde_json::json!({"type": "REPLY", "result": "refused", "code": "verb-failed", "detail": "role-mismatch"}),
    );
    let out = scene
        .command(&["session", "stop", "lead", "--name", "demo-x", "--json"])
        .env("FGOS_CONFINED", "1")
        .env("FGOS_HEAD_REQUEST_SOCKET", &socket)
        .output()
        .unwrap();
    assert!(!out.status.success());
    let printed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(printed["code"], "role-mismatch", "{}", text(&out));
    let request = server.join().unwrap();
    assert_eq!(request["verb"], "session stop");
    assert_eq!(
        request["args"],
        serde_json::json!({"persona": "lead", "name": "demo-x"})
    );
}

#[test]
fn a_confined_land_that_names_the_footprint_is_refused_before_the_socket() {
    let scene = Scene::new("confined-footprint", WATCHER_CONFIG);
    let out = scene
        .command(&["land", "feature", "--footprint", "src/**", "--json"])
        .env("FGOS_CONFINED", "1")
        .env("FGOS_HEAD_REQUEST_SOCKET", scene.root.join("missing.sock"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let printed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(printed["code"], "bad-args", "{}", text(&out));
}

/// A live session of this project holding `role`, with a terminal pane in Identity; returns its handle.
fn register_session(scene: &Scene, role: &str, value: &str) -> String {
    register_session_at(scene, role, value, None, false, None, None)
}

/// [`register_lead_session`] whose CLI session record carries no pid and no start time: the confined shape of a
/// head whose CLI version can only come from the process running in its pane.
fn register_claude_head(scene: &Scene, role: &str, value: &str, key: &str) -> String {
    register_session_at(scene, role, value, Some(key), true, None, None)
}

/// [`register_session`] whose terminal group names the slot `key`, as a lead's supervisor records it.
fn register_lead_session(scene: &Scene, role: &str, value: &str, key: &str) -> String {
    register_session_at(scene, role, value, Some(key), false, None, None)
}

/// Registers a live session holding `role` in this scene's Identity directory: its terminal slot `key`, its CLI
/// session when asked, and the head lineage (`persona`, `name`, generation 1) its record names when given.
fn register_session_at(
    scene: &Scene,
    role: &str,
    value: &str,
    key: Option<&str>,
    with_cli_session: bool,
    cli_pid: Option<u32>,
    head: Option<(&str, &str)>,
) -> String {
    let state = scene.root.join("state");
    let info = fgos_identity::session_for(
        &state,
        &fgos_identity::resolve::WriterKey {
            source: "CLAUDE_CODE_SESSION_ID",
            value,
        },
        None,
    )
    .unwrap()
    .info;
    let mut entry = fgos_identity::directory::Entry::new(
        info.id,
        info.handle.clone(),
        "claude".to_string(),
        Some(PROJECT_ID.to_string()),
        None,
        vec![role.to_string()],
        fgos_identity::current::os_record(std::process::id()),
    );
    entry.ids = Some(fgos_identity::directory::Ids {
        cli_session: with_cli_session.then(|| fgos_identity::directory::CliSessionIds {
            source: "CLAUDE_CODE_SESSION_ID".to_string(),
            id: value.to_string(),
            name: None,
            name_source: None,
            socket: None,
            pid: cli_pid,
            start_time: None,
        }),
        terminal: Some(fgos_identity::directory::TerminalIds {
            driver: "herdr".to_string(),
            key: key.map(str::to_owned),
            pane_id: "p-test".to_string(),
            tab_id: None,
            workspace_id: None,
        }),
        head: head.map(|(persona, name)| fgos_identity::directory::HeadIds {
            persona: persona.to_string(),
            name: name.to_string(),
            gen: 1,
        }),
        ..Default::default()
    });
    fgos_identity::directory::register(&state, entry, false, &fgos_process::facts::judge_here)
        .unwrap();
    info.handle
}

#[test]
fn a_queue_with_more_than_one_reply_of_events_answers_a_bounded_reply_and_counts_the_rest() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_queue_with_more_than_one_reply_of_events_answers_a_bounded_reply_and_counts_the_rest: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("queue-bounded", WATCHER_CONFIG);
    let reason = "x".repeat(4000);
    let raised_count = 20usize;
    for n in 0..raised_count {
        let reference = format!("plans/bounded-{n}");
        scene.data(&[
            "supervisor",
            "raise",
            "--kind",
            "coordination-handoff",
            "--ref",
            &reference,
            "--reason",
            &reason,
            "--next",
            "fgos supervisor plans",
            "--json",
        ]);
    }
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    let shown = queue["events"].as_array().unwrap().len();
    let more = queue["more"].as_u64().unwrap() as usize;
    assert!(
        shown >= 1 && more >= 1,
        "one reply is bounded: {shown} shown, {more} more"
    );
    assert_eq!(
        shown + more,
        raised_count,
        "every event is shown or counted"
    );
    assert!(
        serde_json::to_string(&queue["events"]).unwrap().len() <= 60_000,
        "the reply stays under what a head request answer may hold"
    );
}

#[test]
fn a_raised_coordination_event_reaches_the_queue_and_leaves_it_when_handled() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_raised_coordination_event_reaches_the_queue_and_leaves_it_when_handled: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("raise", WATCHER_CONFIG);
    let raised = scene.data(&[
        "supervisor",
        "raise",
        "--kind",
        "coordination-handoff",
        "--ref",
        "plans/x",
        "--reason",
        "ready for a lead",
        "--next",
        "fgos supervisor plans",
        "--json",
    ]);
    assert_eq!(raised["raised"], true, "{raised}");
    let id = raised["id"].as_str().unwrap().to_owned();
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    let event = &queue["events"][0];
    assert_eq!(event["id"], id.as_str(), "{queue}");
    assert_eq!(event["kind"], "coordination-handoff");
    scene.data(&["supervisor", "handled", &id, "--json"]);
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    assert_eq!(queue["events"].as_array().unwrap().len(), 0, "{queue}");

    let unknown = scene.run(&[
        "supervisor",
        "raise",
        "--kind",
        "discussion-settled",
        "--ref",
        "x",
        "--reason",
        "y",
        "--json",
    ]);
    assert_eq!(unknown.status.code(), Some(4), "{}", text(&unknown));
    assert!(text(&unknown).contains("bad-event"), "{}", text(&unknown));
}

#[test]
fn a_tuned_watcher_setting_lands_in_the_project_config_inside_the_schema_bounds() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_tuned_watcher_setting_lands_in_the_project_config_inside_the_schema_bounds: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("tune", WATCHER_CONFIG);
    let tuned = scene.data(&[
        "watcher",
        "tune",
        "session-idle",
        "--set",
        "sessionIdleLimit=3",
        "--arm",
        "--json",
    ]);
    assert_eq!(
        tuned["applied"],
        serde_json::json!(["actions.session-idle=wake-supervisor", "sessionIdleLimit=3"]),
        "{tuned}"
    );
    let config = fs::read_to_string(scene.project().join(".fgos/config.yaml")).unwrap();
    assert!(config.contains("session-idle: wake-supervisor"), "{config}");
    assert!(config.contains("sessionIdleLimit: 3"), "{config}");

    // From outside the project, `--dir` names the project the setting lands in.
    let project = scene.project();
    let mut outside = scene.command(&[
        "watcher",
        "tune",
        "--dir",
        project.to_str().unwrap(),
        "--set",
        "activeIntervalSec=45",
        "--json",
    ]);
    let outside = outside.current_dir(&scene.root).output().unwrap();
    assert!(outside.status.success(), "{}", text(&outside));
    let config = fs::read_to_string(project.join(".fgos/config.yaml")).unwrap();
    assert!(config.contains("activeIntervalSec: 45"), "{config}");

    let below_minimum = scene.run(&["watcher", "tune", "--set", "sessionIdleLimit=-1", "--json"]);
    assert_eq!(
        below_minimum.status.code(),
        Some(4),
        "{}",
        text(&below_minimum)
    );
    let above_maximum = scene.run(&[
        "watcher",
        "tune",
        "--set",
        "idleIntervalSec=99999999",
        "--json",
    ]);
    assert_eq!(
        above_maximum.status.code(),
        Some(4),
        "{}",
        text(&above_maximum)
    );
    let untunable = scene.run(&["watcher", "tune", "--set", "enabled=1", "--json"]);
    assert_eq!(untunable.status.code(), Some(4), "{}", text(&untunable));
    let config = fs::read_to_string(scene.project().join(".fgos/config.yaml")).unwrap();
    assert!(
        config.contains("sessionIdleLimit: 3"),
        "a refusal changes nothing: {config}"
    );
}

#[test]
fn session_read_resolves_its_target_through_identity_before_it_reaches_the_terminal() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: session_read_resolves_its_target_through_identity_before_it_reaches_the_terminal: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("read", WATCHER_CONFIG);
    let unknown = scene.run(&["session", "read", "lead:NOBODY", "--json"]);
    assert_eq!(unknown.status.code(), Some(4), "{}", text(&unknown));
    assert!(
        text(&unknown).contains("session-not-found"),
        "{}",
        text(&unknown)
    );
    // The session resolves; the scene has no terminal host, so the terminal port is what refuses.
    register_session(&scene, "lead:S6A", "read-target");
    let read = scene.run(&["session", "read", "lead:S6A", "--lines", "20", "--json"]);
    assert!(!read.status.success(), "{}", text(&read));
    assert!(text(&read).contains("terminal-refused"), "{}", text(&read));
}

#[test]
fn session_read_shows_the_screen_of_the_pane_its_role_resolves_to_and_not_another_seat_s() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: session_read_shows_the_screen_of_the_pane_its_role_resolves_to_and_not_another_seat_s: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("two-panes", WATCHER_CONFIG);
    // Two seats, two panes; each pane's own shell probe leaves distinct text on its screen only.
    let herdr = idle_herdr_slots(&scene, &["slot-lead", "slot-super"], true);
    register_lead_session(&scene, "lead:S1", "two-panes-lead", "slot-lead");
    register_lead_session(
        &scene,
        "head:supervisor-forgent-1692",
        "two-panes-super",
        "slot-super",
    );
    let probe =
        |pane: &str| fs::read_to_string(herdr.dir.join(format!("probe.{pane}.txt"))).unwrap();
    let (lead_text, super_text) = (probe("fk:p1"), probe("fk:p2"));
    assert!(
        !lead_text.trim().is_empty() && lead_text != super_text,
        "each pane carries its own text: {lead_text:?} / {super_text:?}"
    );

    let mut read = scene.command(&["session", "read", "lead:S1", "--lines", "50", "--json"]);
    for (k, v) in &herdr.env {
        read.env(k, v);
    }
    let out = read.output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let shown = text(&out);
    for line in lead_text.lines() {
        assert!(
            shown.contains(line),
            "the lead's own pane shows {line:?}: {shown}"
        );
    }
    for line in super_text.lines() {
        assert!(
            !shown.contains(line),
            "another seat's pane shows in the read: {shown}"
        );
    }
}

#[test]
fn session_type_takes_the_cli_version_from_the_process_in_the_pane_and_is_refused_until_an_open_event_names_the_session(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: session_type_takes_the_cli_version_from_the_process_in_the_pane_and_is_refused_until_an_open_event_names_the_session: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("type", WATCHER_CONFIG);
    let handle = register_session(&scene, "lead:S6A", "type-target");
    let args = [
        "session", "type", "lead:S6A", "--text", "continue", "--json",
    ];
    let refused = scene.run(&args);
    assert_eq!(refused.status.code(), Some(2), "{}", text(&refused));
    assert!(
        text(&refused).contains("target-not-stuck"),
        "{}",
        text(&refused)
    );

    let raised = scene.data(&[
        "supervisor",
        "raise",
        "--kind",
        "coordination-help",
        "--ref",
        &handle,
        "--reason",
        "stuck on a prompt",
        "--json",
    ]);
    // With an event naming the session the gate opens; the session has no CLI version to judge, so nothing is typed.
    let typed = scene.run(&args);
    assert!(!typed.status.success(), "{}", text(&typed));
    assert!(text(&typed).contains("[unknown-pane]"), "{}", text(&typed));
    assert!(
        !text(&typed).contains("target-not-stuck"),
        "{}",
        text(&typed)
    );
    scene.data(&[
        "supervisor",
        "handled",
        raised["id"].as_str().unwrap(),
        "--json",
    ]);
    let closed = scene.run(&args);
    assert!(
        text(&closed).contains("target-not-stuck"),
        "a handled event no longer opens it: {}",
        text(&closed)
    );
    // A watcher event names a session by the agent CLI's own id, without the machine part.
    scene.data(&[
        "supervisor",
        "raise",
        "--kind",
        "coordination-help",
        "--ref",
        "type-target",
        "--reason",
        "named by the CLI session id",
        "--json",
    ]);
    let by_cli_id = scene.run(&args);
    assert!(
        !text(&by_cli_id).contains("target-not-stuck"),
        "the CLI session id names the session: {}",
        text(&by_cli_id)
    );

    // A stuck head whose pane shows an idle, empty composer takes the line: the verb submits it and answers
    // `submitted`, never `typed`; `--no-enter` leaves it typed and answers `held`.
    let herdr = idle_herdr_with(&scene, "slot-s6b", true);
    let head = register_claude_head(&scene, "lead:S6B", "submit-target", "slot-s6b");
    scene.data(&[
        "supervisor",
        "raise",
        "--kind",
        "coordination-help",
        "--ref",
        &head,
        "--reason",
        "stuck with an unsent wake line",
        "--json",
    ]);
    // The pane's foreground process is a Claude whose executable sits in `versions/<pin>`; the verb takes
    // the version from that process, not from the head's identity record.
    let pin = "99.0.1".to_string();
    let folder = scene.root.join("claude-exe/versions");
    fs::create_dir_all(&folder).unwrap();
    let exe = folder.join(&pin);
    // `install` writes the executed copy in its own process, so no forked child holds it open (ETXTBSY).
    assert!(std::process::Command::new("install")
        .args(["-m", "700"])
        .arg(std::fs::canonicalize("/bin/sh").unwrap())
        .arg(&exe)
        .status()
        .unwrap()
        .success());
    // A shell copy, not `sleep`: a multicall `sleep` refuses to run under a version-number name.
    let mut foreground = std::process::Command::new(&exe)
        .args(["-c", "read line"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    fs::write(
        herdr.dir.join("foreground.pid"),
        foreground.id().to_string(),
    )
    .unwrap();
    let type_to_head = |extra: &[&str]| {
        let mut args = vec![
            "session", "type", "lead:S6B", "--text", "continue", "--json",
        ];
        args.extend_from_slice(extra);
        let mut command = scene.command(&args);
        for (k, v) in &herdr.env {
            command.env(k, v);
        }
        command.output().unwrap()
    };
    // The fake pane never draws the typed line, so a version this machine has no record of gets no Enter,
    // and the refusal names the version read from the process.
    let unread = type_to_head(&[]);
    assert!(!unread.status.success());
    let why = text(&unread);
    assert!(why.contains("composer-readback-mismatch"), "{why}");
    assert!(why.contains(&pin), "{why}");
    let sent = fs::read_to_string(scene.root.join("herdr/sent.jsonl")).unwrap();
    assert_eq!(sent.lines().count(), 1, "no Enter: {sent}");
    fs::remove_file(scene.root.join("herdr/sent.jsonl")).unwrap();
    // A version on record is submitted without the read-back.
    let state = scene.root.join("state");
    fs::create_dir_all(&state).unwrap();
    fs::write(
        state.join("typed-wake-versions.json"),
        format!(r#"{{"claude":["{pin}"]}}"#),
    )
    .unwrap();
    let submitted = type_to_head(&[]);
    assert!(submitted.status.success(), "{}", text(&submitted));
    let answer: Value = serde_json::from_slice(&submitted.stdout).unwrap();
    assert_eq!(answer["data"]["submitted"], true, "{answer}");
    assert!(answer["data"].get("typed").is_none(), "{answer}");
    let sent = fs::read_to_string(scene.root.join("herdr/sent.jsonl")).unwrap();
    let kinds: Vec<Value> = sent
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(kinds[0]["text"], "continue", "{sent}");
    assert_eq!(kinds[1]["keys"][0], "Enter", "{sent}");

    let held = type_to_head(&["--no-enter"]);
    assert!(held.status.success(), "{}", text(&held));
    let answer: Value = serde_json::from_slice(&held.stdout).unwrap();
    assert_eq!(answer["data"]["held"], true, "{answer}");
    assert!(answer["data"].get("typed").is_none(), "{answer}");
    let _ = foreground.kill();
    let _ = foreground.wait();
}

/// Registers the mailbox head of the CLI session `key`, so a mail to that session's role finds a recipient.
fn register_mail_head(
    scene: &Scene,
    key: &str,
    at: fgos_mailbox_core::Timestamp,
) -> (fgos_mailbox::record::Record, String) {
    use fgos_mailbox::record::{Reported, Wait};
    use fgos_mailbox_core::{Cli, RegisterRequest, WriterKey};
    let limits = fgos_mailbox::limits::load(None).unwrap().limits;
    let record = fgos_mailbox::record::Record::open(scene.project().join(".fgos")).unwrap();
    let registered = record
        .hold(Wait::Try, at, &limits, |state, ids| {
            Reported::changing(
                state
                    .register(
                        RegisterRequest {
                            key: WriterKey::new(key).unwrap(),
                            cli: Cli::new("claude").unwrap(),
                            project: "demo".into(),
                            own_suffix: None,
                            head: fgos_mailbox::head::head_text(
                                &fgos_identity::current::os_record(std::process::id()).unwrap(),
                            ),
                        },
                        None,
                        at,
                        &limits,
                        ids,
                    )
                    .unwrap(),
            )
        })
        .unwrap()
        .value
        .value;
    let name = match registered {
        fgos_mailbox_core::Registered::Created { name, .. }
        | fgos_mailbox_core::Registered::Refreshed { name, .. }
        | fgos_mailbox_core::Registered::Replaced { name, .. } => name,
    };
    (record, name.as_str().to_owned())
}

/// Old, unwoken mail for a live planner whose placed pane is idle. Identity deliberately has no
/// routable terminal key (only a stale pane id), so the typed wake refuses with `unknown`.
fn old_idle_mail(scene: &Scene) -> (IdleHerdr, fgos_mailbox::record::Record, i64) {
    use fgos_mailbox::record::Wait;
    use fgos_mailbox_core::{Recipient, SendRequest, Timestamp, WriterKey};
    let herdr = idle_herdr(scene, "idle-mail-slot");
    scene.vars.borrow_mut().extend(herdr.env.iter().cloned());
    register_session_at(
        scene,
        "head:planner-old-mail",
        "old-mail",
        None,
        true,
        None,
        Some(("planner", "old-mail")),
    );
    let placement = scene
        .project()
        .join(".fgos/runtime/session-rotation/planner-old-mail");
    fs::create_dir_all(&placement).unwrap();
    fs::write(
        placement.join("placement.json"),
        serde_json::json!({
            "placement": {"host": "terminal", "key": "idle-mail-slot"},
            "runDir": scene.project(),
        })
        .to_string(),
    )
    .unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let old = Timestamp::from_millis((now - 120) as u64 * 1000);
    let limits = fgos_mailbox::limits::load(None).unwrap().limits;
    let (record, name) = register_mail_head(scene, "old-mail", old);
    record
        .send(
            SendRequest {
                from: WriterKey::new("sender").unwrap(),
                to: Recipient::Name(name.as_str().into()),
                body: "old mail without a wake",
                wake: false,
                reply_to: None,
                need_ack: None,
                from_role: None,
                dead_keys: Default::default(),
                stop_drains: Default::default(),
                nudge_clis: Default::default(),
            },
            Wait::Try,
            old,
            &limits,
        )
        .unwrap();
    (herdr, record, now)
}

fn idle_nudge_history(scene: &Scene) -> PathBuf {
    scene
        .project()
        .join(".fgos/runtime/keeper/idle-nudges.json")
}

// The existing nudge event test starts after escalation and never runs the old-mail tending path.
#[test]
fn an_idle_nudge_logs_its_refusal_preserves_it_through_escalation_and_clears_history_after_mail_is_read(
) {
    let config = WATCHER_CONFIG.replace(
        "  idleIntervalSec: 1",
        "  sessionIdleLimit: 1\n  idleIntervalSec: 60",
    );
    let scene = Scene::new("idle-mail-result", &config);
    let (_herdr, record, now) = old_idle_mail(&scene);
    let first = scene.run(&["keeper", "run", "--json"]);
    assert!(first.status.success(), "{}", text(&first));
    let path = idle_nudge_history(&scene);
    let mut history: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let role = "head:planner-old-mail";
    assert_eq!(history[role]["tries"], 1, "{history}");
    assert_eq!(
        history[role]["result"],
        serde_json::json!({"status":"refused","reason":"unknown-pane"}),
        "{history}"
    );
    let log = String::from_utf8(first.stderr).unwrap();
    assert!(
        log.lines().any(|line| line.contains(role)
            && line.contains("unknown-pane")
            && line.contains("refused")
            && line.contains("at=")),
        "{log}"
    );
    // The old reader extracts only tries and last, ignoring the additive result field.
    let legacy = |entry: &Value| fgos_supervision::watcher::IdleNudge {
        tries: entry["tries"].as_u64().unwrap() as u32,
        last: entry["last"].as_i64().unwrap(),
    };
    assert_eq!(legacy(&history[role]).tries, 1);
    // A tick before the next attempt rewrites no result away.
    keep(&scene);
    let unchanged: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(unchanged[role], history[role]);
    history[role]["last"] = serde_json::json!(now - 61);
    fs::write(&path, history.to_string()).unwrap();
    keep(&scene);
    history = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(history[role]["tries"], 2, "{history}");
    assert_eq!(
        history[role]["result"]["reason"], "unknown-pane",
        "{history}"
    );
    history[role]["last"] = serde_json::json!(now - 61);
    fs::write(&path, history.to_string()).unwrap();
    keep(&scene);
    let raised: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(raised[role]["tries"], 3, "{raised}");
    assert_eq!(raised[role]["result"], history[role]["result"], "{raised}");
    let queue = scene.data(&["supervisor", "queue", "--json"]);
    assert!(
        queue["events"].as_array().unwrap().iter().any(|e| e["ref"]
            .as_str()
            .is_some_and(|s| s.contains(role))
            && e["reason"]
                .as_str()
                .is_some_and(|s| s.contains("unknown-pane"))),
        "{queue}"
    );
    let limits = fgos_mailbox::limits::load(None).unwrap().limits;
    let key = fgos_mailbox_core::WriterKey::new("old-mail").unwrap();
    let stamp = fgos_mailbox_core::Timestamp::from_millis(now as u64 * 1000);
    let mut mail = Vec::new();
    fgos_mailbox::verbs::inbox_claim(
        &record,
        &key,
        fgos_mailbox::record::Wait::Try,
        &|| stamp,
        &limits,
        &|_, _, _| None,
        &mut mail,
    )
    .unwrap();
    assert!(String::from_utf8(mail)
        .unwrap()
        .contains("old mail without a wake"));
    keep(&scene);
    let cleared: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(cleared.get(role).is_none(), "{cleared}");
}

/// Makes the kept history of `role` claim its last nudge was at `last`, so a later keeper run finds it due.
fn set_idle_nudge_last(path: &Path, role: &str, last: i64) -> Value {
    let mut history: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    history[role]["last"] = serde_json::json!(last);
    fs::write(path, history.to_string()).unwrap();
    history
}

/// Edits the one Identity record of the scene's head in place.
fn edit_head_identity(scene: &Scene, edit: impl Fn(&mut Value)) {
    let identity = fgos_identity::directory::directory(&scene.root.join("state"));
    let mut edited = 0;
    for entry in fs::read_dir(identity).unwrap().flatten() {
        if entry.path().extension().is_some_and(|e| e == "json") {
            let mut record: Value =
                serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
            edit(&mut record);
            fs::write(entry.path(), record.to_string()).unwrap();
            edited += 1;
        }
    }
    assert_eq!(edited, 1, "one registered holder");
}

// The test above stops at the raise; no other test runs the keeper after it while no wake ever arrived.
#[test]
fn a_head_whose_wakes_were_refused_is_nudged_again_once_per_limit_after_the_raise_until_one_arrives(
) {
    let config = WATCHER_CONFIG.replace(
        "  idleIntervalSec: 1",
        "  sessionIdleLimit: 1\n  idleIntervalSec: 60",
    );
    let scene = Scene::new("idle-mail-recovers", &config);
    let (herdr, _record, now) = old_idle_mail(&scene);
    let role = "head:planner-old-mail";
    let path = idle_nudge_history(&scene);
    let run = || {
        let out = scene.run(&["keeper", "run", "--json"]);
        assert!(out.status.success(), "{}", text(&out));
        String::from_utf8(out.stderr).unwrap()
    };
    let due = || set_idle_nudge_last(&path, role, now - 61);
    let nudged = |log: &str| log.contains("idle-nudge at=");
    let events = || {
        scene.data(&["supervisor", "queue", "--json"])["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["ref"].as_str().is_some_and(|s| s.contains(role)))
            .count()
    };
    run();
    for _ in 0..2 {
        due();
        run();
    }
    assert_eq!(events(), 1);

    assert!(!nudged(&run()), "not before a full limit has passed");
    due();
    assert!(nudged(&run()), "a refused wake is asked again");
    assert!(!nudged(&run()), "once per limit");
    for status in ["working", "unknown"] {
        fs::write(herdr.dir.join("agent-status"), status).unwrap();
        due();
        assert!(!nudged(&run()), "{status}: never typed into");
    }
    fs::write(herdr.dir.join("agent-status"), "idle").unwrap();

    // The cause of the refusal goes away: the pane becomes routable, shows an empty composer with an agent in
    // its foreground, and the head runs a CLI version on record.
    // The fake pane never redraws, so the submitted line is already in the transcript above the composer.
    let earlier: String = (1..=8).map(|n| format!("tool output line {n}\n")).collect();
    let line = fgos_mailbox::nudge::NUDGE_LINE;
    fs::write(
        herdr.dir.join("screen.txt"),
        format!("> {line}\n{earlier}❯\n──────\n"),
    )
    .unwrap();
    let exe = scene.root.join("claude-exe/versions/99.0.1");
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    // `install` writes the executed copy in its own process, so no forked child holds it open (ETXTBSY).
    assert!(std::process::Command::new("install")
        .args(["-m", "700"])
        .arg(std::fs::canonicalize("/bin/sh").unwrap())
        .arg(&exe)
        .status()
        .unwrap()
        .success());
    let mut foreground = std::process::Command::new(&exe)
        .args(["-c", "read line"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    fs::write(
        herdr.dir.join("foreground.pid"),
        foreground.id().to_string(),
    )
    .unwrap();
    edit_head_identity(&scene, |record| {
        record["ids"]["terminal"]["key"] = serde_json::json!("idle-mail-slot");
    });
    let claude = scene.root.join("claude-config");
    fs::create_dir_all(claude.join("sessions")).unwrap();
    let pid = std::process::id();
    fs::write(
        claude.join(format!("sessions/{pid}.json")),
        serde_json::json!({"pid": pid, "sessionId": "old-mail", "version": "99.0.1"}).to_string(),
    )
    .unwrap();
    scene.vars.borrow_mut().push((
        "CLAUDE_CONFIG_DIR".into(),
        claude.to_string_lossy().into_owned(),
    ));
    fs::write(
        scene.root.join("state/typed-wake-versions.json"),
        r#"{"claude":["99.0.1"]}"#,
    )
    .unwrap();
    due();
    let log = run();
    assert!(log.contains(r#"result={"status":"typed"}"#), "{log}");
    due();
    assert!(!nudged(&run()), "a delivered wake ends the retries");
    assert_eq!(events(), 1, "no second event");
    let _ = foreground.kill();
    let _ = foreground.wait();
}

// Every other typed wake reaches a slot fgOS allocated; none has a pane Identity names only by pane id.
#[test]
fn mail_wakes_and_session_type_reach_a_hand_opened_pane_only_while_the_cli_runs_in_it() {
    let config = WATCHER_CONFIG.replace(
        "  idleIntervalSec: 1",
        "  sessionIdleLimit: 1\n  idleIntervalSec: 60",
    );
    let scene = Scene::new("hand-opened-wake", &config);
    let (herdr, _record, now) = old_idle_mail(&scene);
    // This process is the head, its parent the shell of the pane a person opened.
    let me = fgos_process::facts::self_identity().unwrap();
    let pid = std::process::id();
    let line = fgos_mailbox::nudge::NUDGE_LINE;
    let earlier: String = (1..=8).map(|n| format!("tool output line {n}\n")).collect();
    fs::write(
        herdr.dir.join("screen.txt"),
        format!("> {line}\n{earlier}❯\n──────\n"),
    )
    .unwrap();
    let claude = scene.root.join("claude-config");
    fs::create_dir_all(claude.join("sessions")).unwrap();
    fs::write(
        claude.join(format!("sessions/{pid}.json")),
        serde_json::json!({"pid": pid, "sessionId": "old-mail", "version": "99.0.1"}).to_string(),
    )
    .unwrap();
    scene.vars.borrow_mut().push((
        "CLAUDE_CONFIG_DIR".into(),
        claude.to_string_lossy().into_owned(),
    ));
    fs::write(
        scene.root.join("state/typed-wake-versions.json"),
        r#"{"claude":["99.0.1"]}"#,
    )
    .unwrap();
    edit_head_identity(&scene, |record| {
        record["ids"]["cliSession"]["pid"] = serde_json::json!(pid);
        record["ids"]["cliSession"]["startTime"] = serde_json::json!(me.start_time);
    });
    let role = "head:planner-old-mail";
    let path = idle_nudge_history(&scene);
    let wake = |shell: u32| {
        fs::write(herdr.dir.join("shell.pid"), shell.to_string()).unwrap();
        fs::write(herdr.dir.join("foreground.pid"), pid.to_string()).unwrap();
        if path.exists() {
            set_idle_nudge_last(&path, role, now - 61);
        }
        let out = scene.run(&["keeper", "run", "--json"]);
        assert!(out.status.success(), "{}", text(&out));
        String::from_utf8(out.stderr).unwrap()
    };
    let type_held = || {
        scene.run(&[
            "session",
            "type",
            role,
            "--text",
            "continue",
            "--no-enter",
            "--json",
        ])
    };
    let sent = scene.root.join("herdr/sent.jsonl");

    // A pane whose shell is not an ancestor of the head takes nothing.
    let mut elsewhere = std::process::Command::new("sh")
        .args(["-c", "read line"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let log = wake(elsewhere.id());
    assert!(log.contains("unknown-pane"), "{log}");
    scene.data(&[
        "supervisor",
        "raise",
        "--kind",
        "coordination-help",
        "--ref",
        "old-mail",
        "--reason",
        "stuck",
        "--json",
    ]);
    let refused = type_held();
    assert!(!refused.status.success(), "{}", text(&refused));
    assert!(
        text(&refused).contains("pane-not-owned"),
        "{}",
        text(&refused)
    );
    assert!(!sent.exists(), "nothing typed into an unproven pane");

    let log = wake(std::os::unix::process::parent_id());
    assert!(log.contains(r#"result={"status":"typed"}"#), "{log}");
    assert!(fs::read_to_string(&sent).unwrap().contains(line));
    let held = type_held();
    assert!(held.status.success(), "{}", text(&held));
    let _ = elsewhere.kill();
    let _ = elsewhere.wait();
}

// Every other history test keeps the same mail pending; none has newer mail than the kept nudge.
#[test]
fn mail_that_arrived_after_the_last_nudge_does_not_inherit_the_spent_tries() {
    let config = WATCHER_CONFIG.replace(
        "  idleIntervalSec: 1",
        "  sessionIdleLimit: 1\n  idleIntervalSec: 60",
    );
    let scene = Scene::new("idle-mail-new", &config);
    let (_herdr, _record, now) = old_idle_mail(&scene);
    let role = "head:planner-old-mail";
    let path = idle_nudge_history(&scene);
    keep(&scene);
    // The history an earlier, since read, mail left: spent before the pending mail (120 s old) was recorded.
    let mut history = set_idle_nudge_last(&path, role, now - 300);
    history[role]["tries"] = serde_json::json!(3);
    history[role]["result"] = serde_json::json!({"status": "sent"});
    fs::write(&path, history.to_string()).unwrap();
    keep(&scene);
    let fresh: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(fresh[role]["tries"], 1, "{fresh}");
}

// No other test replays old unread mail through the keeper's identity, lock and activity skips.
// These are conservative skips, not evidence that one caused the historical planner's missed wake.
#[test]
fn old_mail_survives_a_missing_holder_and_is_retried_next_run() {
    old_mail_kept_then_retried("unlisted-head");
}

#[test]
fn old_mail_survives_a_holder_without_a_cli_session_and_is_retried_next_run() {
    old_mail_kept_then_retried("holder-without-cli-session");
}

#[test]
fn old_mail_survives_a_busy_record_and_is_retried_next_run() {
    old_mail_kept_then_retried("record-busy");
}

#[test]
fn old_mail_survives_unknown_activity_and_is_retried_next_run() {
    old_mail_kept_then_retried("activity-unknown");
}

fn old_mail_kept_then_retried(case: &str) {
    use fgos_mailbox::record::{Paths, Wait};
    let config = WATCHER_CONFIG.replace(
        "  idleIntervalSec: 1",
        "  sessionIdleLimit: 1\n  idleIntervalSec: 60",
    );
    let scene = Scene::new(case, &config);
    let (herdr, record, now) = old_idle_mail(&scene);
    let identity = fgos_identity::directory::directory(&scene.root.join("state"));
    let mut removed = Vec::new();
    if case == "unlisted-head" {
        for entry in fs::read_dir(&identity).unwrap().flatten() {
            if entry.path().extension().is_some_and(|e| e == "json") {
                removed.push((entry.path(), fs::read(entry.path()).unwrap()));
                fs::remove_file(entry.path()).unwrap();
            }
        }
        assert!(!removed.is_empty(), "the registered holder was removed");
    }
    // Identity still lists the head as running, so the keeper reaches its holder and finds no CLI session.
    if case == "holder-without-cli-session" {
        for entry in fs::read_dir(&identity).unwrap().flatten() {
            if entry.path().extension().is_some_and(|e| e == "json") {
                removed.push((entry.path(), fs::read(entry.path()).unwrap()));
            }
        }
        edit_head_identity(&scene, |record| {
            record["ids"].as_object_mut().unwrap().remove("cliSession");
        });
        let listed = scene.data(&["session", "list", "--json"]).to_string();
        assert!(listed.contains("head:planner-old-mail"), "{listed}");
    }
    if case == "activity-unknown" {
        fs::write(herdr.dir.join("agent-status"), "unknown").unwrap();
    }
    let mut lock = fgos_holder_lock::LockScope::seeded(vec![]).unwrap();
    if case == "record-busy" {
        lock.acquire(
            Paths::lock_name(),
            &record.paths().lock_params().unwrap(),
            Wait::Try,
        )
        .unwrap();
    }
    let out = scene.run(&["keeper", "run", "--json"]);
    assert!(out.status.success(), "{case}: {}", text(&out));
    assert!(
        !idle_nudge_history(&scene).exists(),
        "{case}: no try consumed"
    );
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("idle-nudge at="),
        "{case}: no wake attempted"
    );
    drop(lock);
    let limits = fgos_mailbox::limits::load(None).unwrap().limits;
    let key = fgos_mailbox_core::WriterKey::new("old-mail").unwrap();
    let stamp = fgos_mailbox_core::Timestamp::from_millis(now as u64 * 1000);
    assert_eq!(
        fgos_mailbox::verbs::pending_age_secs(&record, &key, Wait::Try, stamp, &limits).unwrap(),
        Some(120),
        "{case}: mail remains pending"
    );
    for (path, bytes) in removed {
        fs::write(path, bytes).unwrap();
    }
    fs::write(herdr.dir.join("agent-status"), "idle").unwrap();
    keep(&scene);
    let retried: Value =
        serde_json::from_slice(&fs::read(idle_nudge_history(&scene)).unwrap()).unwrap();
    assert_eq!(
        retried["head:planner-old-mail"]["tries"], 1,
        "{case}: {retried}"
    );
    assert_eq!(
        retried["head:planner-old-mail"]["result"]["status"], "refused",
        "{case}: {retried}"
    );
}

#[test]
fn an_open_idle_nudge_event_names_its_head_for_session_type_and_no_other_head() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: an_open_idle_nudge_event_names_its_head_for_session_type_and_no_other_head: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("nudge-type", WATCHER_CONFIG);
    register_session(&scene, "lead:S7A", "nudge-a");
    register_session(&scene, "lead:S7B", "nudge-b");
    // A tending event's subject is `<item>:<step>`: the head's role, then the rule that raised it.
    scene.data(&[
        "supervisor",
        "raise",
        "--kind",
        "coordination-help",
        "--ref",
        "lead:S7A:idle-nudge",
        "--reason",
        "idle with unread mail",
        "--json",
    ]);
    let type_to =
        |target: &str| scene.run(&["session", "type", target, "--text", "continue", "--json"]);
    let named = type_to("lead:S7A");
    assert!(
        !text(&named).contains("target-not-stuck"),
        "the idle-nudge event opens the head it names: {}",
        text(&named)
    );
    let other = type_to("lead:S7B");
    assert!(
        text(&other).contains("target-not-stuck"),
        "it opens no other head: {}",
        text(&other)
    );
}

#[test]
fn metrics_prune_reports_a_dry_run_unless_apply_is_given() {
    let scene = Scene::new("prune", WATCHER_CONFIG);
    let dry = scene.data(&["metrics", "prune", "--json"]);
    assert_eq!(dry["applied"], false, "{dry}");
    assert_eq!(dry["pruned"], 0, "{dry}");
    let applied = scene.data(&[
        "metrics",
        "prune",
        "--apply",
        "--settled",
        "session:none",
        "--json",
    ]);
    assert_eq!(applied["applied"], true, "{applied}");
    let bad = scene.run(&["metrics", "prune", "--settled", "nokind", "--json"]);
    assert!(!bad.status.success(), "{}", text(&bad));
}

#[test]
fn a_judged_wake_is_stored_with_a_closed_verdict_and_an_unknown_verdict_writes_nothing() {
    let scene = Scene::new("wake-judged", WATCHER_CONFIG);
    let record = |verdict: &str| {
        let line = format!(
            r#"{{"kind":"fgos.coordination.wake-judged","subject":{{"kind":"event","id":"head:lead-x"}},"attrs":{{"fgos.supervisor.trigger":"lead-turn-ended","fgos.coordination.wakeAt":"2026-12-20T03:10:00Z","fgos.coordination.verdict":"{verdict}","fgos.coordination.reason":"mid-work"}}}}"#
        );
        let mut child = scene
            .command(&["metrics", "record", "--json", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    let stored = record("false");
    assert!(stored.status.success(), "{}", text(&stored));
    let stored: Value = serde_json::from_slice(&stored.stdout).unwrap();
    assert_eq!(stored["data"]["written"], 1, "{stored}");
    let refused = record("maybe");
    let refused: Value = serde_json::from_slice(&refused.stdout).unwrap();
    assert_eq!(refused["data"]["written"], 0, "{refused}");
    assert_eq!(refused["data"]["rejected"], 1, "{refused}");
    let counted = scene.data(&[
        "metrics",
        "query",
        "--kind",
        "fgos.coordination.wake-judged",
        "--by",
        "fgos.coordination.verdict",
        "--agg",
        "count",
        "--json",
    ]);
    let rows = counted.to_string();
    assert!(rows.contains("false") && !rows.contains("maybe"), "{rows}");
}

#[test]
fn a_confined_head_sends_the_coordination_verbs_through_the_request_socket() {
    let scene = Scene::new("confined-coordination", WATCHER_CONFIG);
    let socket = scene.root.join("head.sock");
    let ask = |args: &[&str], stdin: Option<&str>| {
        let _ = std::fs::remove_file(&socket);
        let server = fake_socket(
            &socket,
            serde_json::json!({"type": "REPLY", "result": "done", "data": {"ok": true}}),
        );
        let mut command = scene.command(args);
        command
            .env("FGOS_CONFINED", "1")
            .env("FGOS_HEAD_REQUEST_SOCKET", &socket);
        let out = match stdin {
            None => command.output().unwrap(),
            Some(input) => {
                let mut child = command
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap();
                child
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(input.as_bytes())
                    .unwrap();
                child.wait_with_output().unwrap()
            }
        };
        assert!(out.status.success(), "{args:?}: {}", text(&out));
        server.join().unwrap()
    };
    let raise = ask(
        &[
            "supervisor",
            "raise",
            "--kind",
            "coordination-help",
            "--ref",
            "r",
            "--reason",
            "why",
            "--json",
        ],
        None,
    );
    assert_eq!(raise["verb"], "fgos");
    assert_eq!(
        raise["args"],
        serde_json::json!({"argv": ["supervisor", "raise", "--kind", "coordination-help", "--ref", "r", "--reason", "why"]})
    );
    let tune = ask(
        &[
            "watcher",
            "tune",
            "session-idle",
            "--set",
            "sessionIdleLimit=2",
            "--arm",
            "--json",
        ],
        None,
    );
    assert_eq!(tune["verb"], "fgos");
    assert_eq!(
        tune["args"],
        serde_json::json!({"argv": ["watcher", "tune", "session-idle", "--set", "sessionIdleLimit=2", "--arm"]})
    );
    let read = ask(
        &["session", "read", "head:lead-x", "--lines", "30", "--json"],
        None,
    );
    assert_eq!(read["verb"], "fgos");
    assert_eq!(
        read["args"],
        serde_json::json!({"argv": ["session", "read", "head:lead-x", "--lines", "30"]})
    );
    let typed = ask(
        &[
            "session",
            "type",
            "head:lead-x",
            "--text",
            "go on",
            "--json",
        ],
        None,
    );
    assert_eq!(typed["verb"], "fgos");
    assert_eq!(
        typed["args"],
        serde_json::json!({"argv": ["session", "type", "head:lead-x", "--text", "go on"]})
    );
    let prune = ask(
        &[
            "metrics",
            "prune",
            "--apply",
            "--settled",
            "session:a",
            "--json",
        ],
        None,
    );
    assert_eq!(prune["verb"], "fgos");
    assert_eq!(
        prune["args"],
        serde_json::json!({"argv": ["metrics", "prune", "--apply", "--settled", "session:a"]})
    );
    let record = ask(
        &["metrics", "record", "--json", "-"],
        Some(r#"{"kind":"fgos.coordination.act","subject":{"kind":"event","id":"e1"}}"#),
    );
    assert_eq!(record["verb"], "metrics record");
    assert_eq!(
        record["args"]["records"][0]["kind"],
        "fgos.coordination.act"
    );
    let judged = ask(
        &["metrics", "record", "--json", "-"],
        Some(r#"{"kind":"fgos.coordination.wake-judged","subject":{"kind":"event","id":"e1"}}"#),
    );
    assert_eq!(
        judged["args"]["records"][0]["kind"],
        "fgos.coordination.wake-judged"
    );
}

/// The doctor row `id` of a `doctor --json` run, with the engine's level and message.
fn doctor_row(scene: &Scene, id: &str) -> Value {
    let out = scene.run(&["doctor", "--json"]);
    let parsed: Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("doctor: {e}: {}", text(&out)));
    let rows = parsed["data"]["checks"]
        .as_array()
        .or_else(|| parsed["data"]["rows"].as_array())
        .unwrap_or_else(|| panic!("no rows in {parsed}"));
    rows.iter()
        .find(|r| r["id"] == id || r["name"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("no row {id} in {parsed}"))
}

/// The row's own words: its description names the codes it warns about, so only the message is read.
fn row_text(row: &Value) -> String {
    row["message"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn the_unhandled_events_row_warns_with_the_count_and_passes_when_the_queue_is_empty() {
    let scene = Scene::new("doctor-queue", WATCHER_CONFIG);
    assert!(row_text(&doctor_row(&scene, "supervisor-events-unhandled")).contains("no unhandled"));
    first_tick(&scene);
    let row = row_text(&doctor_row(&scene, "supervisor-events-unhandled"));
    assert!(
        row.contains("1 unhandled, run `fgos supervisor queue`"),
        "{row}"
    );
}

#[test]
fn the_pace_row_is_not_judged_while_the_watcher_is_off_and_names_a_failed_read_when_it_is_on() {
    let off = Scene::new("doctor-pace-off", WATCHER_CONFIG);
    assert!(row_text(&doctor_row(&off, "supervision-pace")).contains("not judged"));
    let on = Scene::new("doctor-pace-on", "# @fgos:v1\n");
    on.set_global(WATCHER_ON);
    // The pace definitions are not in this release, so the read is named, never read as "on time".
    let row = row_text(&doctor_row(&on, "supervision-pace"));
    assert!(row.contains("warning"), "{row}");
}

#[test]
fn land_catch_up_fast_forwards_the_main_checkout_to_origin_and_commits_nothing() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: land_catch_up_fast_forwards_the_main_checkout_to_origin_and_commits_nothing: running under the fgOS gate");
        return;
    }
    let first = Scene::new("catch-up-a", WATCHER_CONFIG);
    let second = Scene::clone_of(&first, "catch-up-b", WATCHER_CONFIG);
    let other = second.project();
    fs::write(other.join("ahead.txt"), "ahead\n").unwrap();
    git(&other, &["add", "ahead.txt"]);
    git(&other, &["commit", "-q", "-m", "ahead"]);
    git(&other, &["push", "-q", "origin", "main"]);
    let remote_tip = git(
        &first.root.join("remote.git"),
        &["rev-parse", "refs/heads/main"],
    );
    let project = first.project();
    let before = git(&project, &["rev-parse", "HEAD"]);
    assert_ne!(before, remote_tip);
    let answer = first.data(&["land", "--catch-up", "--json"]);
    assert_eq!(answer["caughtUp"], true, "{answer}");
    assert_eq!(git(&project, &["rev-parse", "HEAD"]), remote_tip);
    // A catch-up takes no other argument.
    let refused = first.run(&["land", "topic", "--catch-up", "--json"]);
    assert!(!refused.status.success(), "{}", text(&refused));
}

#[test]
fn a_land_catch_up_beside_a_paths_land_in_flight_waits_on_the_merge_slot_and_neither_fails_on_a_ref_write(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!(
            "skip: a_land_catch_up_beside_a_paths_land_in_flight: running under the fgOS gate"
        );
        return;
    }
    let scene = Scene::new("catch-up-race", WATCHER_CONFIG);
    let project = scene.project();
    let started = scene.root.join("commit-started");
    fs::write(project.join("note.txt"), "note\n").unwrap();
    // The paths land holds the merge slot through a slow commit: a pre-commit hook marks its start and sleeps.
    let hook = project.join(".git/hooks/pre-commit");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fgos_process::test_support::install_script(
        &hook,
        format!("#!/bin/sh\ntouch '{}'\nsleep 5\n", started.display()).as_bytes(),
    );
    let holder = scene
        .command(&[
            "land",
            "--paths",
            "note.txt",
            "--message",
            "docs: note",
            "--json",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The commit runs while the land holds the merge slot: wait for its marker instead of a fixed sleep.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !started.exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "the commit never started"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let catch_up_started = std::time::Instant::now();
    let catch_up = scene.run(&["land", "--catch-up", "--json"]);
    // A catch-up that succeeded did so only after the holder released the slot.
    let catch_up_took = catch_up_started.elapsed();
    let held = holder.wait_with_output().unwrap();
    for (name, out) in [("catch-up", &catch_up), ("paths land", &held)] {
        let all = text(out);
        assert!(
            !all.contains("cannot lock ref") && !all.contains("ref-write"),
            "{name} failed on a ref write: {all}"
        );
    }
    assert!(held.status.success(), "{}", text(&held));
    // The catch-up either waited for the slot and then caught up, or refused busy by code; a ref race is a failure.
    let all = text(&catch_up);
    assert!(
        !all.contains("land-ref-drift"),
        "the catch-up raced the paths land on a ref: {all}"
    );
    if catch_up.status.success() {
        assert!(
            catch_up_took >= std::time::Duration::from_secs(3),
            "the catch-up succeeded in {catch_up_took:?}, too soon for the paths land to have released the slot: {all}"
        );
    } else {
        assert!(
            all.contains("merge-slot-busy") || all.contains("lock-busy"),
            "{all}"
        );
    }
}

/// Runs `args` in `scene` as a live head of `persona`, registered here: an agent whoever runs the test.
fn as_head(scene: &Scene, persona: &str, args: &[&str]) -> Output {
    let pid = std::process::id();
    let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(pid))
        .unwrap()
        .start_time;
    fgos_identity::directory::register_writer(
        &scene.root.join("state"),
        None,
        &fgos_identity::WriterKey {
            source: "FGOS_SESSION_ID",
            value: persona,
        },
        &fgos_identity::HeadRef { pid, start_time },
        &[format!("head:{persona}-door")],
        false,
        None,
    )
    .unwrap();
    scene
        .command(args)
        .env("FGOS_SESSION_ID", persona)
        .env("FGOS_HEAD_PERSONA", persona)
        .output()
        .unwrap()
}

/// The `data` of a verb `persona` ran and that answered.
fn head_data(scene: &Scene, persona: &str, args: &[&str]) -> Value {
    let out = as_head(scene, persona, args);
    assert!(out.status.success(), "{args:?}: {}", text(&out));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    answer["data"].clone()
}

/// Has the secretary place a hold on everything, and answers its name.
fn hold_all(scene: &Scene, level: &str) -> String {
    let args = [
        "supervisor",
        "hold",
        "--all",
        "--level",
        level,
        "--reason",
        "quiet night",
        "--json",
    ];
    head_data(scene, "secretary", &args)["hold"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn release_hold(scene: &Scene, id: &str) {
    head_data(
        scene,
        "secretary",
        &["supervisor", "release-hold", id, "--json"],
    );
}

// No other test proves it end to end: an item recorded and triaged by any caller is started from this machine's list,
// with no step that names a machine. A hold placed first stops that start until it is released.
#[test]
fn a_settled_discussion_of_a_committed_item_starts_one_planner_from_the_list_and_a_second_wake_none(
) {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_settled_discussion_of_a_committed_item_starts_one_planner_from_the_list_and_a_second_wake_none: running under the fgOS gate");
        return;
    }
    a_held_discussion_starts_its_head_only_after_the_release("settled", "planner");
}

// The test above proves the planner half; the keeper reads a hold for a shaper it offers by the same door.
#[test]
fn an_open_discussion_under_a_hold_starts_its_shaper_only_after_the_release() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: an_open_discussion_under_a_hold_starts_its_shaper_only_after_the_release: running under the fgOS gate");
        return;
    }
    a_held_discussion_starts_its_head_only_after_the_release("open", "shaper");
}

fn a_held_discussion_starts_its_head_only_after_the_release(status: &str, persona: &str) {
    let config = WATCHER_CONFIG.replace(
        "  defaultAction: none\n",
        "  defaultAction: none\n  schedulingSources: [workflow-cases]\n",
    );
    let scene = Scene::new(&format!("listed-{persona}"), &config);
    let _heads = scene.serve_heads();
    // The machine has run a worker before: the lane pool holds its first seat, free.
    let pool = scene.root.join("state/locks/lane");
    fs::create_dir_all(&pool).unwrap();
    fs::write(pool.join("0.lock"), "").unwrap();
    let row = add_backlog_row(&scene, "Plan the demo");
    let project = scene.project();
    // The seed plan is done; the seed's settled discussion answers the row.
    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let body = fs::read_to_string(&plan).unwrap();
    fs::write(&plan, body.replace("status: ready\n", "status: done\n")).unwrap();
    fs::write(
        project.join("plans/discussions/ds-aaaaaaaaaa-demo/DISCUSSION.md"),
        format!("---\nid: ds-aaaaaaaaaa\nstatus: {status}\nsource: [{row}]\n---\n"),
    )
    .unwrap();
    give_coding_routes(&scene);
    git(&project, &["add", "-f", "plans", "domains/coding"]);
    git(&project, &["commit", "-q", "-m", "a discussion"]);
    git(&project, &["push", "-q", "origin", "main"]);
    scene.data(&["backlog", "set", &row, "--ceiling", "execute"]);
    scene.data(&[
        "backlog",
        "set",
        "discussion:ds-aaaaaaaaaa-demo",
        "--status",
        status,
    ]);
    scene.set_global(WATCHER_ON);

    let starts = |scene: &Scene| {
        scene
            .head_starts()
            .into_iter()
            .filter(|key| key.starts_with(&format!("head-{persona}-")))
            .collect::<Vec<_>>()
    };
    let hold = hold_all(&scene, "no-new");
    scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(starts(&scene), Vec::<String>::new());

    release_hold(&scene, &hold);
    scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(
        starts(&scene),
        vec![format!("head-{persona}-demo-ds-aaaaaaaaaa-demo-1")],
        "{}",
        scene.data(&["supervisor", "records", "--json"])
    );
    scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(starts(&scene).len(), 1);
}

// The relay and the core prove who a hold passes; no other test runs `supervisor fast-lane` under one.
#[test]
fn fast_lane_under_a_hold_refuses_another_head_and_passes_the_secretary_with_the_holds_words() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: fast_lane_under_a_hold_refuses_another_head_and_passes_the_secretary_with_the_holds_words: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("fast-lane-hold", WATCHER_CONFIG);
    let heads = scene.serve_heads();
    heads.keep_briefed_heads_running();
    let row = add_backlog_row(&scene, "Fix one hunk");
    commit_coding_routes(&scene);
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    let hold = hold_all(&scene, "no-new");
    let fast_lane = ["supervisor", "fast-lane", row.as_str(), "--json"];

    let refused = head_data(&scene, "supervisor", &fast_lane);
    assert_eq!(refused["admitted"], false, "{refused}");
    assert_eq!(
        refused["hold"],
        format!("admission-claim-refused:held-by-hold:{hold}"),
        "{refused}"
    );
    assert_eq!(scene.head_starts(), Vec::<String>::new());

    let passed = head_data(&scene, "secretary", &fast_lane);
    assert_eq!(passed["admitted"], true, "{passed}");
    let words = passed["hold"].as_str().unwrap_or_default();
    assert!(words.contains("quiet night"), "{passed}");
    assert!(words.contains(&format!("release-hold {hold}")), "{passed}");
    assert_eq!(scene.head_starts().len(), 1);
}

// The hold tests of `allocator_holds.rs` stop a discovery; no other test holds a ready plan from `supervisor wake`.
#[test]
fn a_hold_placed_before_a_ready_plan_is_admitted_keeps_the_wake_from_it_until_released() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_hold_placed_before_a_ready_plan_is_admitted_keeps_the_wake_from_it_until_released: running under the fgOS gate");
        return;
    }
    let scene = Scene::new("held-wake", WATCHER_CONFIG);
    let heads = scene.serve_heads();
    heads.keep_briefed_heads_running();
    seed_ready_plan(&scene);
    let hold = hold_all(&scene, "no-new");

    scene.data(&["supervisor", "wake", "--json"]);
    assert!(scene.entries().is_empty(), "{:?}", scene.entries());
    assert_eq!(scene.head_starts(), Vec::<String>::new());

    release_hold(&scene, &hold);
    scene.data(&["supervisor", "wake", "--json"]);
    assert_eq!(scene.entries().len(), 1, "{:?}", scene.entries());
    assert_eq!(scene.head_starts().len(), 1);
}

// The pause table and the hold's words are proven apart; no other test reads the mail a `pause` hold sends.
#[test]
fn a_pause_hold_mails_the_running_head_the_holds_words() {
    let scene = Scene::new("pause-hold-mail", WATCHER_CONFIG);
    // A committed row, its plan and the coding routes: a hold covers an entry whose phase row is known.
    seed_ready_plan(&scene);
    let herdr = idle_herdr(&scene, "slot-held");
    scene.vars.borrow_mut().extend(herdr.env.iter().cloned());
    let base = git(&scene.root.join("remote.git"), &["rev-parse", "main"]);
    let address = format!("plan:{PLAN}");
    scene.data(&[
        "backlog",
        "claim",
        &address,
        "--holder",
        "head:lead-held",
        "--claim-base",
        &base,
        "--json",
    ]);
    scene.data(&["backlog", "set", &address, "--status", "running"]);

    let hold = hold_all(&scene, "pause");
    // Registered after the hold: `hold_all` registers this same process as the secretary, and Identity takes a
    // second session of a process as the first one renamed, moving its roles.
    register_session_at(
        &scene,
        "head:lead-held",
        "held-lead",
        Some("slot-held"),
        true,
        None,
        None,
    );
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let at = fgos_mailbox_core::Timestamp::from_millis(now.as_millis() as u64);
    let (record, _) = register_mail_head(&scene, "held-lead", at);
    keep(&scene);
    keep(&scene);

    let limits = fgos_mailbox::limits::load(None).unwrap().limits;
    let mut mail = Vec::new();
    let read_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let read_at = fgos_mailbox_core::Timestamp::from_millis(read_at.as_millis() as u64);
    fgos_mailbox::verbs::inbox_claim(
        &record,
        &fgos_mailbox_core::WriterKey::new("held-lead").unwrap(),
        fgos_mailbox::record::Wait::Try,
        &|| read_at,
        &limits,
        &|_, _, _| None,
        &mut mail,
    )
    .unwrap();
    let mail = String::from_utf8(mail).unwrap();
    assert!(mail.contains("the owner's hold stops"), "{mail}");
    assert!(mail.contains(&format!("release-hold {hold}")), "{mail}");
    assert!(
        mail.contains("Waiting on other work, and being told to pause"),
        "{mail}"
    );
}

#[test]
fn an_idle_live_lead_with_a_ready_phase_and_no_ticket_raises_one_lead_turn_ended_event_across_two_keeper_runs(
) {
    let config = "# @fgos:v1\nwatcher:\n  idleIntervalSec: 1\n  definitions: []\n  defaultAction: none\nland:\n  gates:\n    - run: \"true\"\n";
    let scene = Scene::new("lead-turn-ended", config);
    let project = scene.project();
    let machine = fgos_identity::machine::read(&scene.root.join("state")).unwrap();
    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let body = fs::read_to_string(&plan).unwrap();
    fs::write(
        &plan,
        body.replace(
            "status: ready\n",
            &format!("status: running\nlead: lead:S1\nhost: {machine}\n"),
        ),
    )
    .unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "start plan"]);
    git(&project, &["push", "-q", "origin", "main"]);
    let herdr = idle_herdr(&scene, "slot-s1");
    register_session_at(
        &scene,
        "lead:S1",
        "turn-ended-lead",
        Some("slot-s1"),
        true,
        None,
        None,
    );
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    register_mail_head(
        &scene,
        "turn-ended-lead",
        fgos_mailbox_core::Timestamp::from_millis(now.as_millis() as u64),
    );

    let run_with_herdr = |args: &[&str]| {
        let mut cmd = scene.command(args);
        for (k, v) in &herdr.env {
            cmd.env(k, v);
        }
        let out = cmd.output().unwrap();
        assert!(out.status.success(), "{args:?}: {}", text(&out));
        let parsed: Value = serde_json::from_slice(&out.stdout).unwrap();
        parsed["data"].clone()
    };

    run_with_herdr(&["keeper", "run", "--json"]);
    let first_queue = scene.data(&["supervisor", "queue", "--json"]);
    let events: Vec<&Value> = first_queue["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "lead-turn-ended")
        .collect();
    assert_eq!(events.len(), 1, "{first_queue}");
    assert_eq!(events[0]["ref"], "lead:S1");
    assert_eq!(events[0]["nextCommand"], "fgos session read lead:S1");
    let first_id = events[0]["id"].as_str().unwrap().to_owned();

    run_with_herdr(&["keeper", "run", "--json"]);
    let second_queue = scene.data(&["supervisor", "queue", "--json"]);
    let second_events: Vec<&Value> = second_queue["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "lead-turn-ended")
        .collect();
    assert_eq!(second_events.len(), 1, "{second_queue}");
    assert_eq!(second_events[0]["id"], first_id);

    // Past `idleIntervalSec` the lead is mailed: one keeper run starts an idle period, a later one finds it old.
    let idle_past_the_interval = || {
        run_with_herdr(&["keeper", "run", "--json"]);
        std::thread::sleep(std::time::Duration::from_millis(2100));
        run_with_herdr(&["keeper", "run", "--json"]);
    };
    let mailed = || keeper_state(&scene, "lead-wakes.json")["lead:S1"].as_i64();
    let turns_ended = || {
        let queue = scene.data(&["supervisor", "queue", "--json"]);
        let events = queue["events"].as_array().unwrap();
        events
            .iter()
            .filter(|e| e["kind"] == "lead-turn-ended")
            .count()
    };
    idle_past_the_interval();
    let first_mail = mailed().expect("an idle lead is mailed");

    // A lead that opens a wait in one short turn stopped on purpose: no mail, no event, no idle clock.
    let base = git(&scene.root.join("remote.git"), &["rev-parse", "main"]);
    let address = format!("plan:{PLAN}");
    scene.data(&[
        "backlog",
        "claim",
        &address,
        "--holder",
        "lead:S1",
        "--claim-base",
        &base,
        "--json",
    ]);
    let entry = scene
        .entries()
        .into_iter()
        .find(|e| e.phase.artifact == address)
        .expect("the claim has an entry");
    let item = entry.phase.item.clone();
    let awaited = add_backlog_row(&scene, "Work the lead waits for");
    let wait = [
        "supervisor",
        "wait",
        &item,
        "--for",
        &awaited,
        "--until",
        "main",
        "--json",
    ];
    let end = ["supervisor", "wait", &item, "--end", "--json"];
    scene.data(&wait);
    idle_past_the_interval();
    assert_eq!(mailed(), Some(first_mail));
    assert_eq!(turns_ended(), 1);
    assert!(keeper_state(&scene, "idle-since.json")["lead:S1"].is_null());

    // The wait ends: a new idle period, and its mail.
    scene.data(&end);
    idle_past_the_interval();
    let after_wait = mailed().unwrap();
    assert!(after_wait > first_mail);
    assert_eq!(turns_ended(), 2);

    // Told to pause by the seat: as silent.
    ledger_write(
        &scene,
        fgos_supervision::ledger::DIRECTED,
        serde_json::json!({"step": 100, "entry": entry.entry, "seatEpoch": 0, "action": "pause",
            "rule": "given-room"}),
    );
    idle_past_the_interval();
    assert_eq!(mailed(), Some(after_wait));
    assert_eq!(turns_ended(), 2);
    ledger_write(
        &scene,
        fgos_supervision::ledger::DIRECTED,
        serde_json::json!({"step": 101, "entry": entry.entry, "seatEpoch": 0, "action": "resume",
            "rule": "wait-ended"}),
    );

    // The awaited item failed: that wait never ends by itself, so the lead is mailed.
    scene.data(&wait);
    ledger_write(
        &scene,
        fgos_supervision::ledger::ENTRY,
        serde_json::json!({"step": 102, "entry": "gone/awaited", "item": awaited, "workflow": "gone",
            "artifact": "plan:gone", "machine": entry.machine, "status": "failed", "reason": "error"}),
    );
    idle_past_the_interval();
    let after_failure = mailed().unwrap();
    assert!(after_failure > after_wait);

    // A wait opened again by a writer that had not seen its forgotten end stands open, and the machine that holds its
    // item ends it as any wait whose condition is met.
    scene.data(&end);
    let finished = seed_plan(&scene, "260102-0000-finished", "other/**");
    scene.data(&[
        "backlog",
        "set",
        "plan:260102-0000-finished",
        "--status",
        "done",
    ]);
    let file = scene.project().join("plans/260102-0000-finished/plan.md");
    let body = fs::read_to_string(&file).unwrap();
    let done = format!("status: done\nsource:\n  - {finished}");
    // Copied from the seed plan, which runs by now.
    fs::write(&file, body.replace("status: running", &done)).unwrap();
    git(&scene.project(), &["commit", "-qam", "finished plan done"]);
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    scene.data(&["backlog", "set", &finished, "--status", "done"]);
    let written = || allocation_ledger::events(&scene.project(), &scene.root.join("state"));
    let id = written()
        .into_iter()
        .find_map(|e| match e.body {
            fgos_supervision::ledger::Body::Wait(w) => Some(w.wait.wait),
            _ => None,
        })
        .expect("a wait was opened");
    let of_wait = |body: &fgos_supervision::ledger::Body| match body {
        fgos_supervision::ledger::Body::Wait(w) => w.wait.wait == id,
        fgos_supervision::ledger::Body::WaitEnded(w) => w.wait == id,
        _ => false,
    };
    let records: Vec<_> = written()
        .into_iter()
        .filter(|e| of_wait(&e.body))
        .map(|e| e.name)
        .collect();
    ledger_write(
        &scene,
        fgos_supervision::ledger::FORGOTTEN,
        serde_json::json!({"step": 103, "records": records}),
    );
    ledger_write(
        &scene,
        fgos_supervision::ledger::WAIT,
        serde_json::json!({"step": 104, "wait": id, "item": item, "on": finished,
            "condition": "on-main"}),
    );
    let ended_by_the_machine = || {
        written()
            .into_iter()
            .filter(|e| e.name.line != "by-hand" && of_wait(&e.body))
            .filter(|e| matches!(e.body, fgos_supervision::ledger::Body::WaitEnded(_)))
            .count()
    };
    let before = ended_by_the_machine();
    keep(&scene);
    assert_eq!(ended_by_the_machine(), before + 1);

    // A ledger nobody can read: a lead that would be mailed is not.
    fs::remove_file(scene.project().join(".fgos/runtime/keeper/lead-wakes.json")).unwrap();
    spoil_the_ledger(&scene);
    idle_past_the_interval();
    assert_eq!(mailed(), None);
    assert_eq!(turns_ended(), 3);
}

/// One of the keeper's state files; null when it was never written.
fn keeper_state(scene: &Scene, name: &str) -> Value {
    fs::read(scene.project().join(".fgos/runtime/keeper").join(name))
        .ok()
        .map(|bytes| serde_json::from_slice(&bytes).unwrap())
        .unwrap_or_default()
}

/// Appends one event to this clone's allocation ledger, as the seat or another run writes it.
fn ledger_write(scene: &Scene, event_type: &str, payload: Value) {
    use fgos_store_core::ports::ledger::{EventInput, Ledger as _};
    allocation_ledger::open(&scene.project(), &scene.root.join("state"))
        .append(&[EventInput {
            event_type: event_type.to_owned(),
            schema_version: 1,
            payload: allocation_ledger::named(payload),
            ts: fgos_identity::text::iso_utc_now(),
        }])
        .unwrap();
}

/// Stores an event the ledger's fold refuses, so the ledger cannot be read afterwards.
fn spoil_the_ledger(scene: &Scene) {
    use fgos_store_core::ports::ledger::{EventInput, Ledger as _};
    allocation_ledger::open_unfolded(&scene.project(), &scene.root.join("state"))
        .append(&[EventInput {
            event_type: fgos_supervision::ledger::ENTRY.to_owned(),
            schema_version: 1,
            payload: serde_json::json!({}),
            ts: fgos_identity::text::iso_utc_now(),
        }])
        .unwrap();
}

// The keeper's own gate is proven in the supervision crate; only a host run joins it to the pause step, which
// frees a slot before that gate, so no other test sees how often one run judges the list.
#[test]
fn a_keeper_run_that_completes_a_pause_judges_a_waiting_plan_once() {
    // A floor no machine meets: the second plan stays listed and unstarted.
    let config = WATCHER_CONFIG.replace(
        "supervisor:\n",
        "supervisor:\n  memoryFreeFloorMb: 999999999\n",
    );
    let scene = Scene::new("pause-one-pass", &config);
    seed_ready_plan(&scene);
    let base = git(&scene.root.join("remote.git"), &["rev-parse", "main"]);
    let address = format!("plan:{PLAN}");
    scene.data(&[
        "backlog",
        "claim",
        &address,
        "--holder",
        "head:lead-gone",
        "--claim-base",
        &base,
        "--json",
    ]);
    scene.data(&["backlog", "set", &address, "--status", "running"]);
    const NEXT: &str = "260102-0000-next";
    seed_plan(&scene, NEXT, "other/**");
    let judged = || -> u64 {
        let spans = scene.data(&[
            "metrics",
            "query",
            "--kind",
            "fgos.supervisor.wake",
            "--by",
            "subject.id",
            "--json",
        ]);
        spans["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["group"]["subject.id"] == format!("plan:{NEXT}"))
            .filter_map(|row| row["count"].as_u64())
            .sum()
    };
    // This run takes the seat and lists the second plan.
    keep(&scene);
    let item = scene
        .entries()
        .into_iter()
        .find(|e| e.phase.artifact == address)
        .expect("the claim has an entry")
        .phase
        .item;
    // The owner pauses the first plan's item only, so the second stays listed.
    let hold = [
        "supervisor",
        "hold",
        "--item",
        &item,
        "--level",
        "pause",
        "--reason",
        "quiet night",
        "--json",
    ];
    head_data(&scene, "secretary", &hold);
    let before = judged();

    // The held head is gone, so this one run says it paused.
    keep(&scene);
    use fgos_supervision::ledger::Status;
    let status = |artifact: &str| {
        scene
            .entries()
            .into_iter()
            .find(|e| e.phase.artifact == artifact)
            .map(|e| e.status)
    };
    assert_eq!(status(&address), Some(Status::Paused));
    assert_eq!(status(&format!("plan:{NEXT}")), Some(Status::Next));
    assert_eq!(judged() - before, 1);
}

// The rotation half of the rule above: the paused heads are `head:` roles, the only ones a release rotates.
#[test]
fn a_release_rotates_no_head_that_is_told_to_pause_and_none_when_the_ledger_cannot_be_read() {
    let config = "# @fgos:v1\nwatcher:\n  idleIntervalSec: 1\n  definitions: []\n  defaultAction: none\nland:\n  gates:\n    - run: \"true\"\n";
    let scene = Scene::new("pause-rotation", config);
    let project = scene.project();
    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let body = fs::read_to_string(&plan).unwrap();
    fs::write(&plan, body.replace("status: ready\n", "status: running\n")).unwrap();
    git(&project, &["commit", "-qam", "start plan"]);
    git(&project, &["push", "-q", "origin", "main"]);

    let heads = [
        ("head:lead-p", "slot-lead"),
        ("head:planner-p", "slot-planner"),
        ("head:lead-free", "slot-free"),
    ];
    let slots: Vec<&str> = heads.iter().map(|(_, slot)| *slot).collect();
    let herdr = idle_herdr_slots(&scene, &slots, false);
    scene.vars.borrow_mut().extend(herdr.env.iter().cloned());
    for (role, slot) in heads {
        register_lead_session(&scene, role, slot, slot);
        let lineage = role.strip_prefix("head:").unwrap();
        let dir = project.join(format!(".fgos/runtime/session-rotation/{lineage}"));
        fs::create_dir_all(&dir).unwrap();
        let placement = serde_json::json!({
            "placement": {"host": "terminal", "key": slot},
            "runDir": project,
        });
        fs::write(dir.join("placement.json"), placement.to_string()).unwrap();
    }
    let base = git(&scene.root.join("remote.git"), &["rev-parse", "main"]);
    for (address, holder) in [
        (format!("plan:{PLAN}"), "head:lead-p"),
        ("discussion:ds-aaaaaaaaaa-demo".to_owned(), "head:planner-p"),
    ] {
        scene.data(&[
            "backlog",
            "claim",
            &address,
            "--holder",
            holder,
            "--claim-base",
            &base,
            "--json",
        ]);
    }
    let entries = scene.entries();
    assert_eq!(entries.len(), 2, "{entries:?}");
    for (step, entry) in (100..).zip(&entries) {
        ledger_write(
            &scene,
            fgos_supervision::ledger::DIRECTED,
            serde_json::json!({"step": step, "entry": entry.entry, "seatEpoch": 0, "action": "pause",
                "rule": "given-room"}),
        );
    }

    // Activated only now: the claims above made the store, which no other program may do once a release is active.
    fs::create_dir_all(project.join(".fgos/installation")).unwrap();
    fs::write(
        project.join(".fgos/installation/activation.json"),
        r#"{"status":"ready","activationId":"act-new"}"#,
    )
    .unwrap();

    keep(&scene);
    let ordered = keeper_state(&scene, "release-orders.json");
    assert_eq!(ordered["head:lead-free"], "act-new", "{ordered}");
    assert!(ordered["head:lead-p"].is_null(), "{ordered}");
    assert!(ordered["head:planner-p"].is_null(), "{ordered}");
    std::thread::sleep(std::time::Duration::from_millis(2100));
    keep(&scene);
    assert!(keeper_state(&scene, "lead-wakes.json")["head:lead-p"].is_null());

    // With the ledger readable the free head is ordered again, so what silences the last run is the ledger.
    let orders = project.join(".fgos/runtime/keeper/release-orders.json");
    fs::remove_file(&orders).unwrap();
    keep(&scene);
    assert_eq!(
        keeper_state(&scene, "release-orders.json")["head:lead-free"],
        "act-new"
    );
    fs::remove_file(&orders).unwrap();
    spoil_the_ledger(&scene);
    keep(&scene);
    assert!(keeper_state(&scene, "release-orders.json").is_null());
}

// The records read port is new (plan 261125-1125-orchestration-skeleton-players, phase 8): no other test reads the
// keeper's records outside its own pass. Which records each source projects is owned by the supervision crate's source
// tests; this proves the verb shows them through the keeper's own read, with its latest decisions, and records nothing.
#[test]
fn records_lists_every_source_with_the_keepers_latest_decision_and_a_failed_source_as_unavailable()
{
    let config = WATCHER_CONFIG.replace(
        "  defaultAction: none\n",
        "  defaultAction: none\n  schedulingSources: [plans, standing-orders, absent]\n",
    ) + "  maxLeads: 3\n";
    let scene = Scene::new("records", &config);
    let project = scene.project();
    // Source `plans`: the seed plan runs here under its lead. Source `standing-orders`: the newest order's step names no
    // input. Source `absent` is no source, so it cannot be read.
    let machine = fgos_identity::machine::read(&scene.root.join("state")).unwrap();
    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let body = fs::read_to_string(&plan).unwrap();
    fs::write(
        &plan,
        body.replace(
            "status: ready\n",
            &format!("status: running\nlead: lead:S1\nhost: {machine}\n"),
        ),
    )
    .unwrap();
    fs::write(
        project.join("plans/standing-orders.md"),
        "# Standing owner orders\n\n## 2026-12-08 10:00: plan the demo\n\n1. Then one release, no row named.\n",
    )
    .unwrap();
    give_coding_routes(&scene);
    git(&project, &["add", "-f", "."]);
    git(
        &project,
        &["commit", "-q", "-m", "start plan and record the order"],
    );
    git(&project, &["push", "-q", "origin", "main"]);
    let keys = |data: &Value| -> Vec<(String, String)> {
        data["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["item"].as_str().unwrap().to_owned(),
                    r["step"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    let expected = vec![
        (PLAN.to_owned(), "lead".to_owned()),
        (
            "standing-order-2026-12-08-10-00-step-1".to_owned(),
            "plan".to_owned(),
        ),
    ];
    let sources = serde_json::json!([
        {"name": "plans", "state": "read"},
        {"name": "standing-orders", "state": "read"},
        {"name": "absent", "state": "source-unavailable"},
    ]);

    // Before the keeper decided anything: the records, no decision, and the read records no keeper event (the
    // keeper's own pass would record the unavailable source).
    let before = scene.data(&["supervisor", "records", "--json"]);
    assert_eq!(keys(&before), expected, "{before}");
    assert!(
        before["records"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r.get("decision").is_none()),
        "{before}"
    );
    assert_eq!(before["sources"], sources, "{before}");
    assert_eq!(git_events(&scene, "supervision.keeper-hold"), 0);

    // After one keeper pass each record carries the keeper's latest decision on it.
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: records_lists_every_source, its part after the wake: running under the fgOS gate");
        return;
    }
    scene.data(&["supervisor", "wake", "--json"]);
    let after = scene.data(&["supervisor", "records", "--json"]);
    assert_eq!(keys(&after), expected, "{after}");
    let decision = |i: usize| &after["records"][i]["decision"];
    assert_eq!(decision(0)["action"]["kind"], "hold", "{after}");
    assert_eq!(decision(0)["reason"], "identity-unknown", "{after}");
    assert!(decision(1)["action"]["kind"].is_string(), "{after}");
    assert!(
        decision(1)["at"].as_str().unwrap().ends_with('Z'),
        "{after}"
    );
    assert_eq!(after["sources"], sources, "{after}");
    // The keeper's pass recorded its holds where the read above found none.
    assert!(git_events(&scene, "supervision.keeper-hold") > 0);

    let one = scene.data(&["supervisor", "records", "--item", PLAN, "--json"]);
    assert_eq!(keys(&one), expected[..1], "{one}");
}

/// The approval question a planner asks about `reference`, asked by the session `session`; answers its id.
fn ask_approval(scene: &Scene, reference: &str, session: &str, deadline: Option<&str>) -> String {
    let mut question = serde_json::json!({
        "stage": "approve-end-state",
        "headline": "Move the plan to ready?",
        "blocks": "plan demo",
        "parts": {
            "what": "approve the plan", "cause": "the draft landed",
            "options": [
                {"label": "Approve", "does": "d", "gain": "g", "harm": "h", "cost": "c", "recommended": true},
                {"label": "Change it", "does": "d", "gain": "g", "harm": "h", "cost": "c"}
            ],
            "recommendation": "Approve", "default": "Change it",
            "scope": {"allows": "ready", "forbids": "other plans"}
        }
    });
    if let Some(deadline) = deadline {
        question["deadline"] = deadline.into();
    }
    let mut child = scene
        .command(&["questions", "ask", "--ref", reference, "--input", "-"])
        .env_remove("FGOS_SESSION_ID")
        .env("CLAUDE_CODE_SESSION_ID", session)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(question.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "ask: {}", text(&out));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

// No other test proves what the keeper's planner cap counts while a planner waits for the owner's approval.
#[test]
fn a_planner_waiting_for_the_owners_approval_does_not_hold_the_planner_cap() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_planner_waiting_for_the_owners_approval_does_not_hold_the_planner_cap: running under the fgOS gate");
        return;
    }
    let config = WATCHER_CONFIG.replace(
        "  defaultAction: none\n",
        "  defaultAction: none\n  schedulingSources: [workflow-cases]\n",
    ) + "  maxLeads: 2\n";
    let scene = Scene::new("waiting-planner", &config);
    let _heads = scene.serve_heads();
    let pool = scene.root.join("state/locks/lane");
    fs::create_dir_all(&pool).unwrap();
    fs::write(pool.join("0.lock"), "").unwrap();
    let row = add_backlog_row(&scene, "Plan the demo");
    let project = scene.project();
    // One lead and one planner fill the cap of two.
    let machine = fgos_identity::machine::read(&scene.root.join("state")).unwrap();
    let plan = project.join(format!("plans/{PLAN}/plan.md"));
    let body = fs::read_to_string(&plan).unwrap();
    fs::write(
        &plan,
        body.replace(
            "status: ready\n",
            &format!("status: running\nlead: lead:S1\nhost: {machine}\n"),
        ),
    )
    .unwrap();
    fs::write(
        project.join("plans/discussions/ds-aaaaaaaaaa-demo/DISCUSSION.md"),
        format!("---\nid: ds-aaaaaaaaaa\nstatus: settled\nsource: [{row}]\n---\n"),
    )
    .unwrap();
    give_coding_routes(&scene);
    git(&project, &["add", "-f", "plans", "domains/coding"]);
    git(
        &project,
        &[
            "commit",
            "-q",
            "-m",
            "a running plan and a settled discussion",
        ],
    );
    git(&project, &["push", "-q", "origin", "main"]);
    scene.data(&["backlog", "set", &row, "--ceiling", "execute"]);
    scene.data(&[
        "backlog",
        "set",
        "discussion:ds-aaaaaaaaaa-demo",
        "--status",
        "settled",
    ]);
    scene.set_global(WATCHER_ON);
    register_session(&scene, "head:planner-demo-other", "waiting-planner");
    let started = || {
        scene.data(&["supervisor", "wake", "--json"]);
        scene
            .head_starts()
            .iter()
            .any(|key| key.starts_with("head-planner-demo-ds-aaaaaaaaaa"))
    };
    assert!(!started(), "a working planner holds the cap");
    ask_approval(&scene, &format!("plan:{PLAN}"), "waiting-planner", None);
    assert!(
        started(),
        "a waiting planner leaves the cap: {}",
        scene.data(&["supervisor", "records", "--json"])
    );
}

// The real-door proof of the refused lead start (phase 1 reported it missing; the fake-port case in the supervision
// crate's fast_lane tests owns the sequence): with no head to start, the claim is given back and the plan stays `ready`.
#[test]
fn a_refused_fast_lane_lead_start_leaves_the_plan_ready_in_the_record_with_no_lead() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_refused_fast_lane_lead_start_leaves_the_plan_ready_in_the_record_with_no_lead: running under the fgOS gate");
        return;
    }
    let config = WATCHER_CONFIG.replace(
        "supervisor:\n",
        "supervisor:\n  maxLeads: 1\n  fastLaneLeads: 1\n",
    );
    let scene = Scene::new("fast-lane-refused", &config);
    // No `serve_heads`: the lead persona is not there, so the start is refused after the claim.
    commit_coding_routes(&scene);
    let row = add_backlog_row(&scene, "Fix one hunk");
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    let held = scene.data(&["supervisor", "fast-lane", &row, "--json"]);
    assert_eq!(held["admitted"], false, "{held}");
    assert!(
        held["hold"].as_str().unwrap().starts_with("start-failed:"),
        "{held}"
    );
    let dir = held["plan"].as_str().unwrap();
    let record = scene.data(&["backlog", "show", &format!("plan:{dir}"), "--json"]);
    assert_eq!(record["status"], "ready", "{record}");
    // The claim is a ref on origin: it was released, so none is left for this plan.
    let remote = scene.root.join("remote.git");
    let claims = git(&remote, &["for-each-ref", "refs/fgos/claims"]);
    assert!(!claims.contains(dir), "{claims}");
    assert!(scene.head_starts().is_empty());
    use fgos_supervision::ledger::{FailReason, Status};
    let on_ledger: Vec<_> = scene
        .entries()
        .into_iter()
        .map(|e| (e.phase.artifact, e.status, e.reason))
        .collect();
    assert_eq!(
        on_ledger,
        [(
            format!("plan:{dir}"),
            Status::Failed,
            Some(FailReason::Error)
        )]
    );
}

fn queue_text(scene: &Scene) -> String {
    scene.data(&["supervisor", "queue", "--json"]).to_string()
}

/// What a keeper run says it left alone, as `(subject, code)`.
fn kept_of(report: &Value) -> Vec<(String, String)> {
    report["kept"]
        .as_array()
        .unwrap_or_else(|| panic!("no kept list: {report}"))
        .iter()
        .map(|k| {
            (
                k["subject"].as_str().unwrap().to_owned(),
                k["code"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn trunk_code(report: &Value) -> Option<String> {
    kept_of(report)
        .into_iter()
        .find(|(subject, _)| subject == "main")
        .map(|(_, code)| code)
}

// Why no existing test proves it: `land --catch-up` is the verb a caller asks for; the keeper's own look at origin,
// its quiet states and that they raise nothing are new. The merge slot and the looks-first rule are the Land crate's.
#[test]
fn a_keeper_run_moves_main_to_origin_once_and_the_states_that_need_nobody_raise_no_event() {
    let first = Scene::new("keeper-pull-a", WATCHER_CONFIG);
    let second = Scene::clone_of(&first, "keeper-pull-b", WATCHER_CONFIG);
    let (project, other) = (first.project(), second.project());
    let push_from_other = |name: &str| {
        fs::write(other.join(name), "ahead\n").unwrap();
        git(&other, &["add", name]);
        git(&other, &["commit", "-q", "-m", name]);
        git(&other, &["push", "-q", "origin", "main"]);
        git(&other, &["rev-parse", "HEAD"])
    };
    let head = || git(&project, &["rev-parse", "HEAD"]);
    let quiet = |report: &Value| {
        assert_eq!(report["errors"], 0, "{report}");
        let queue = queue_text(&first);
        assert!(!queue.contains("catch-up"), "{queue}");
    };

    let tip = push_from_other("one.txt");
    let report = keep(&first);
    assert_eq!(head(), tip, "{report}");
    assert_eq!(trunk_code(&report), None, "{report}");
    let again = keep(&first);
    assert_eq!(head(), tip, "{again}");
    assert_eq!(trunk_code(&again), None, "{again}");

    // Local main holds a commit origin lacks.
    git(&project, &["commit", "-q", "--allow-empty", "-m", "local"]);
    let local = head();
    let report = keep(&first);
    assert_eq!(head(), local);
    assert_eq!(
        trunk_code(&report).as_deref(),
        Some("land-target-ahead"),
        "{report}"
    );
    quiet(&report);
    let saved = fs::read_to_string(project.join(".fgos/runtime/keeper/cleanup-kept.json")).unwrap();
    assert!(saved.contains("land-target-ahead"), "{saved}");

    // The main checkout is on another branch.
    git(&project, &["checkout", "-q", "-b", "side"]);
    let report = keep(&first);
    assert_eq!(
        trunk_code(&report).as_deref(),
        Some("land-target-not-checked-out"),
        "{report}"
    );
    quiet(&report);
    git(&project, &["checkout", "-q", "main"]);

    // Origin cannot be read now.
    let url = git(&project, &["remote", "get-url", "origin"]);
    git(
        &project,
        &["remote", "set-url", "origin", "/nonexistent/fgos.git"],
    );
    let report = keep(&first);
    assert_eq!(
        trunk_code(&report).as_deref(),
        Some("remote-advertisement-failed"),
        "{report}"
    );
    quiet(&report);
    git(&project, &["remote", "set-url", "origin", &url]);

    // A bad origin configuration is a failure, named in `kept` on every run.
    let bad = "http://example.invalid/fgos.git";
    git(&project, &["remote", "set-url", "origin", bad]);
    for _ in 0..2 {
        let report = keep(&first);
        assert_eq!(
            trunk_code(&report).as_deref(),
            Some("remote-protocol-not-supported"),
            "{report}"
        );
    }
    let queue = queue_text(&first);
    assert!(queue.contains("catch-up"), "{queue}");

    // No origin at all. The failure's event is still open, so the queue is not asserted again.
    git(&project, &["remote", "remove", "origin"]);
    let report = keep(&first);
    assert_eq!(
        trunk_code(&report).as_deref(),
        Some("write-remote-unreadable"),
        "{report}"
    );
    assert_eq!(report["errors"], 0, "{report}");
}

// Why no existing test proves it: a fetch that origin drops after answering the look reaches Land as a refused ref
// move; only the keeper must tell it from a real one.
#[test]
fn a_keeper_run_whose_fetch_origin_drops_raises_no_event() {
    let first = Scene::new("keeper-drop-a", WATCHER_CONFIG);
    let second = Scene::clone_of(&first, "keeper-drop-b", WATCHER_CONFIG);
    let (project, other) = (first.project(), second.project());
    fs::write(other.join("ahead.txt"), "ahead\n").unwrap();
    git(&other, &["add", "ahead.txt"]);
    git(&other, &["commit", "-q", "-m", "ahead"]);
    git(&other, &["push", "-q", "origin", "main"]);
    // Origin still lists its refs, but cannot send the new file.
    let blob = git(&other, &["rev-parse", "HEAD:ahead.txt"]);
    let (fan, rest) = blob.split_at(2);
    fs::remove_file(first.root.join("remote.git/objects").join(fan).join(rest)).unwrap();
    let before = git(&project, &["rev-parse", "HEAD"]);
    let report = keep(&first);
    assert_eq!(git(&project, &["rev-parse", "HEAD"]), before, "{report}");
    assert_eq!(
        trunk_code(&report).as_deref(),
        Some("land-remote-diverged"),
        "{report}"
    );
    assert_eq!(report["errors"], 0, "{report}");
    let queue = queue_text(&first);
    assert!(!queue.contains("catch-up"), "{queue}");
}

// Why no existing test proves it: the drop above has nothing to push; only a local commit makes the same refusal
// a real divergence, which the keeper must not quiet.
#[test]
fn a_keeper_run_whose_refused_ref_move_leaves_a_local_commit_unpushed_reports_the_failure() {
    let first = Scene::new("keeper-diverged-a", WATCHER_CONFIG);
    let second = Scene::clone_of(&first, "keeper-diverged-b", WATCHER_CONFIG);
    let (project, other) = (first.project(), second.project());
    fs::write(other.join("ahead.txt"), "ahead\n").unwrap();
    git(&other, &["add", "ahead.txt"]);
    git(&other, &["commit", "-q", "-m", "ahead"]);
    git(&other, &["push", "-q", "origin", "main"]);
    let blob = git(&other, &["rev-parse", "HEAD:ahead.txt"]);
    let (fan, rest) = blob.split_at(2);
    fs::remove_file(first.root.join("remote.git/objects").join(fan).join(rest)).unwrap();
    git(&project, &["commit", "-q", "--allow-empty", "-m", "local"]);
    let before = git(&project, &["rev-parse", "HEAD"]);
    let report = keep(&first);
    assert_eq!(git(&project, &["rev-parse", "HEAD"]), before, "{report}");
    assert_eq!(
        trunk_code(&report).as_deref(),
        Some("land-remote-diverged"),
        "{report}"
    );
    let queue = queue_text(&first);
    assert!(queue.contains("catch-up"), "{queue}");
}

// Why no existing test proves it: only the keeper takes no wait for the slot and treats a held one as nothing.
#[test]
fn a_keeper_run_beside_a_land_holding_the_merge_slot_leaves_main_and_raises_no_event() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: a_keeper_run_beside_a_land_holding_the_merge_slot_leaves_main_and_raises_no_event: running under the fgOS gate");
        return;
    }
    let first = Scene::new("keeper-busy-a", WATCHER_CONFIG);
    let second = Scene::clone_of(&first, "keeper-busy-b", WATCHER_CONFIG);
    let (project, other) = (first.project(), second.project());
    let (started, release_file) = (
        first.root.join("commit-started"),
        first.root.join("commit-release"),
    );
    fs::write(project.join("note.txt"), "note\n").unwrap();
    // The paths land holds the merge slot through its commit: a pre-commit hook waits for the test's word.
    let hook = project.join(".git/hooks/pre-commit");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fgos_process::test_support::install_script(
        &hook,
        format!(
            "#!/bin/sh\ntouch '{}'\nn=0\nwhile [ ! -e '{}' ] && [ $n -lt 600 ]; do sleep 0.1; n=$((n+1)); done\n",
            started.display(),
            release_file.display()
        )
        .as_bytes(),
    );
    let holder = first
        .command(&[
            "land",
            "--paths",
            "note.txt",
            "--message",
            "docs: note",
            "--json",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !started.exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "the commit never started"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    fs::write(other.join("ahead.txt"), "ahead\n").unwrap();
    git(&other, &["add", "ahead.txt"]);
    git(&other, &["commit", "-q", "-m", "ahead"]);
    git(&other, &["push", "-q", "origin", "main"]);
    let before = git(&project, &["rev-parse", "HEAD"]);
    let report = keep(&first);
    let after = git(&project, &["rev-parse", "HEAD"]);
    fs::write(&release_file, "").unwrap();
    holder.wait_with_output().unwrap();
    assert_eq!(after, before, "{report}");
    assert_eq!(trunk_code(&report), None, "{report}");
    let queue = queue_text(&first);
    assert!(!queue.contains("catch-up"), "{queue}");
}

/// Commits one plan per directory on the trunk and records its status.
fn add_plans(scene: &Scene, plans: &[(&str, &str)]) {
    let project = scene.project();
    for (dir, status) in plans {
        fs::create_dir_all(project.join(format!("plans/{dir}"))).unwrap();
        fs::write(
            project.join(format!("plans/{dir}/plan.md")),
            format!("---\ncontract: plan-v1\ntitle: {dir}\nstatus: {status}\npriority: P2\nfootprint:\n  - {dir}/**\ncreated: 2026-01-01\n---\n\n# {dir}\n"),
        )
        .unwrap();
    }
    git(&project, &["add", "-f", "plans"]);
    git(&project, &["commit", "-q", "-m", "plans"]);
    git(&project, &["push", "-q", "origin", "main"]);
    for (dir, status) in plans {
        scene.data(&["backlog", "set", &format!("plan:{dir}"), "--status", status]);
    }
}

// An earlier release's widen file is recorded once by the first footprint that finds it. No other test starts from one.
#[test]
fn a_widen_still_waiting_as_a_file_is_recorded_once_and_its_file_removed() {
    let scene = Scene::new("widen-file", WATCHER_CONFIG);
    seed_ready_plan(&scene);
    let waiting = scene
        .project()
        .join(format!(".fgos/runtime/pending-widens/{PLAN}"));
    fs::create_dir_all(&waiting).unwrap();
    fs::write(
        waiting.join("1.json"),
        r#"{"phase":"1","paths":["lib/old.rs"],"criterion":2}"#,
    )
    .unwrap();

    let first = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
    let second = scene.data(&["supervisor", "footprint", PLAN, "--json"]);

    assert!(!waiting.exists(), "{first}");
    assert_eq!(
        first["pending"],
        serde_json::json!([{ "phase": "1", "criterion": 2, "paths": ["lib/old.rs"] }]),
        "{first}"
    );
    assert_eq!(second["pending"], first["pending"], "{second}");
}

// The keeper's repeat of a close: no other test leaves a `done` plan with rows still open.
#[test]
fn a_keeper_run_closes_the_rows_a_done_plan_left_open_and_a_paused_one_holds_up_no_other() {
    let scene = Scene::new("keeper-rows", WATCHER_CONFIG);
    let paused = add_backlog_row(&scene, "Paused row");
    let open = add_backlog_row(&scene, "Open row");
    let project = scene.project();
    git(&project, &["add", "-f", "domains/coding/compiled.json"]);
    git(&project, &["commit", "-q", "-m", "coding domain"]);
    scene.data(&["backlog", "set", &paused, "--status", "todo"]);
    scene.data(&[
        "backlog", "set", &paused, "--status", "blocked", "--reason", "waits",
    ]);
    scene.data(&["backlog", "set", &open, "--status", "todo"]);
    // The plan is recorded `done` while it cites no row, then cites both: `done` with rows open, as a row's close
    // that lost to another machine's write leaves it.
    let address = format!("plan:{PLAN}");
    scene.data(&["backlog", "set", &address, "--status", "ready"]);
    scene.data(&["backlog", "set", &address, "--status", "done"]);
    let file = project.join(format!("plans/{PLAN}/plan.md"));
    let text = fs::read_to_string(&file).unwrap().replace(
        "created: 2026-01-01",
        &format!("created: 2026-12-31\nsource:\n  - {paused}\n  - {open}"),
    );
    fs::write(&file, text).unwrap();
    git(&project, &["add", "-f", "plans"]);
    git(&project, &["commit", "-q", "-m", "a plan citing two rows"]);
    git(&project, &["push", "-q", "origin", "main"]);
    // The main checkout is not origin's tip: what its file keeps open decides nothing.
    let stale = fs::read_to_string(&file).unwrap().replace(
        "created: 2026-12-31",
        &format!("created: 2026-12-31\nkeepOpen:\n  - {paused}\n  - {open}"),
    );
    fs::write(&file, stale).unwrap();

    let report = keep(&scene);

    let status = |id: &str| scene.data(&["backlog", "show", id, "--json"])["status"].clone();
    assert_eq!(status(&open), "done", "{report}");
    assert_eq!(status(&paused), "blocked", "{report}");
    let queue = queue_text(&scene);
    assert!(
        queue.contains(&paused) && queue.contains("blocked"),
        "{queue}"
    );
}

// Criterion 3. No other test reads one portfolio with every status in its files made wrong.
#[test]
fn wrong_statuses_in_files() {
    let scene = Scene::new("wrong-status", WATCHER_CONFIG);
    seed_ready_plan(&scene);
    let project = scene.project();
    let answers = || {
        let plans = scene.data(&["supervisor", "plans", "--json"]);
        let footprint = scene.data(&["supervisor", "footprint", PLAN, "--json"]);
        let verdict = scene.data(&["resource-check", "--portfolio", "--json"]);
        (plans, footprint["footprint"].clone(), verdict)
    };
    let right = answers();
    let file = project.join(format!("plans/{PLAN}/plan.md"));
    let text = fs::read_to_string(&file).unwrap();
    fs::write(
        &file,
        text.replace("status: ready", "status: done")
            .replace("| ready |", "| done |"),
    )
    .unwrap();
    git(&project, &["add", "-f", "plans"]);
    git(&project, &["commit", "-q", "-m", "every status wrong"]);
    git(&project, &["push", "-q", "origin", "main"]);

    let wrong = answers();

    assert_eq!(wrong.0, right.0, "the plans admission reads");
    assert_eq!(wrong.1, right.1, "the footprint");
    assert_eq!(wrong.2["verdict"], right.2["verdict"], "{}", wrong.2);
    assert_eq!(wrong.2["findings"], right.2["findings"], "{}", wrong.2);
    // A claim of a plan whose file says `done` is taken as one of the ready plan the record holds.
    claim_plan(&scene, PLAN);
}

fn claim_plan(scene: &Scene, dir: &str) {
    let base = git(&scene.project(), &["rev-parse", "main"]);
    scene.data(&[
        "backlog",
        "claim",
        &format!("plan:{dir}"),
        "--holder",
        "lead:S6A",
        "--claim-base",
        &base,
        "--json",
    ]);
}

/// Runs `act` under another machine's id. A claim of a `done` plan stands only as another machine's: a keeper run
/// gives its own back.
fn on_another_machine(scene: &Scene, act: impl FnOnce()) {
    let id_file = scene.root.join("state/machine-id");
    let mine = fs::read_to_string(&id_file).unwrap();
    fs::write(&id_file, "fg-other-abc123\n").unwrap();
    act();
    fs::write(&id_file, mine).unwrap();
}

/// A case ledger as `workflow` writes it, one `(type, payload)` per line.
fn write_case(scene: &Scene, id: &str, events: &[(&str, Value)]) {
    let dir = scene.project().join(".fgos/workflow-runs").join(id);
    fs::create_dir_all(&dir).unwrap();
    let lines: String = events
        .iter()
        .enumerate()
        .map(|(at, (kind, payload))| {
            let line = serde_json::json!({
                "seq": at + 1, "ts": "2026-01-01T00:00:00.000Z", "type": kind, "payload": payload,
            });
            format!("{line}\n")
        })
        .collect();
    fs::write(dir.join("events.jsonl"), lines).unwrap();
}

/// A binding of `case` to the worktree named `name`, or its release.
fn binding(scene: &Scene, case: &str, name: &str, state: &str) -> (&'static str, Value) {
    let root = scene.root.join("bound").join(name);
    (
        "binding",
        serde_json::json!({
            "caseId": case, "generation": 1, "key": name,
            "worktreeRoot": root.to_str().unwrap(), "state": state,
        }),
    )
}

fn closes(scene: &Scene, id: &str) -> Vec<Value> {
    let ledger = scene
        .project()
        .join(".fgos/workflow-runs")
        .join(id)
        .join("events.jsonl");
    fs::read_to_string(ledger)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|event| event["type"] == "case.closed")
        .collect()
}

// Why no existing test proves it: closing a case without being asked is new, and a closed case cannot be reopened.
#[test]
fn a_keeper_run_closes_the_case_of_a_done_unclaimed_plan_once_and_leaves_every_other_case_open() {
    let scene = Scene::new("keeper-cases", WATCHER_CONFIG);
    let (done, claimed, running) = (
        "260101-0001-done",
        "260101-0002-claimed",
        "260101-0003-running",
    );
    add_plans(
        &scene,
        &[(done, "done"), (claimed, "done"), (running, "running")],
    );
    on_another_machine(&scene, || claim_plan(&scene, claimed));
    let bound = |case: &str, name: String| vec![binding(&scene, case, &name, "bound")];
    // Its attempt has settled: the binding it held is released.
    write_case(
        &scene,
        "case-done",
        &[
            binding(&scene, "case-done", &format!("{done}-p01"), "bound"),
            binding(&scene, "case-done", &format!("{done}-p01"), "unbound"),
        ],
    );
    write_case(
        &scene,
        "case-running",
        &bound("case-running", format!("{running}-plan")),
    );
    write_case(
        &scene,
        "case-claimed",
        &bound("case-claimed", format!("{claimed}-p01")),
    );
    write_case(&scene, "case-unbound", &[("note", serde_json::json!({}))]);
    write_case(
        &scene,
        "case-unknown",
        &bound("case-unknown", "260101-0009-gone-plan".to_owned()),
    );
    write_case(
        &scene,
        "case-mixed",
        &[
            binding(&scene, "case-mixed", &format!("{done}-plan"), "bound"),
            binding(&scene, "case-mixed", "scratch", "bound"),
        ],
    );

    write_case(
        &scene,
        "case-suffixed",
        &bound("case-suffixed", format!("{done}-p01-close")),
    );
    write_case(
        &scene,
        "case-suffixed-running",
        &bound("case-suffixed-running", format!("{running}-p02b")),
    );
    write_case(&scene, "case-bare", &bound("case-bare", done.to_owned()));
    for broken in ["case-broken-a", "case-broken-b"] {
        let dir = scene.project().join(".fgos/workflow-runs").join(broken);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("events.jsonl"), "not json\nnot json\n").unwrap();
    }

    let report = keep(&scene);
    let named: Vec<String> = kept_of(&report)
        .into_iter()
        .map(|(subject, _)| subject)
        .filter(|subject| subject.starts_with("case-"))
        .collect();
    assert_eq!(
        named,
        [
            "case-bare",
            "case-broken-a",
            "case-broken-b",
            "case-suffixed"
        ],
        "{report}"
    );
    let closed = closes(&scene, "case-done");
    assert_eq!(closed.len(), 1, "{report} {}", queue_text(&scene));
    assert_eq!(closed[0]["payload"]["reason"], "plan done", "{closed:?}");
    keep(&scene);
    assert_eq!(closes(&scene, "case-done").len(), 1);
    for open in [
        "case-running",
        "case-claimed",
        "case-unbound",
        "case-unknown",
        "case-mixed",
    ] {
        assert!(
            closes(&scene, open).is_empty(),
            "{open} was closed: {report}"
        );
    }
}

// Why no existing test proves it: keeping a done plan's case for an unsettled attempt is new, and a closed case is
// never scanned again.
#[test]
fn a_keeper_run_keeps_the_case_of_a_done_plan_open_until_its_attempt_settles() {
    let scene = Scene::new("keeper-cases-live", WATCHER_CONFIG);
    let done = "260101-0001-done";
    add_plans(&scene, &[(done, "done")]);
    let name = format!("{done}-p01");
    let mut events = vec![
        binding(&scene, "case-live", &name, "bound"),
        ("reservation", serde_json::json!({ "reservationId": "r1" })),
    ];
    write_case(&scene, "case-live", &events);

    let entry = serde_json::json!({ "subject": "case-live", "code": "reservation-live" });
    for run in 1..=2 {
        let report = keep(&scene);
        assert!(closes(&scene, "case-live").is_empty(), "{run}: {report}");
        let path = scene
            .project()
            .join(".fgos/runtime/keeper/cleanup-kept.json");
        let saved: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert!(
            saved["kept"].as_array().unwrap().contains(&entry),
            "{run}: {saved}"
        );
    }

    events.push((
        "settle",
        serde_json::json!({ "reservationId": "r1", "outcome": "pass" }),
    ));
    write_case(&scene, "case-live", &events);
    let report = keep(&scene);
    assert_eq!(closes(&scene, "case-live").len(), 1, "{report}");
}

// Why no existing test proves it: the scan's proof covers what is offered; this owns the hold asked again at removal,
// and the record the run leaves of what it did not touch.
#[test]
fn a_keeper_run_removes_no_worktree_a_plan_claimed_since_covers_and_records_it() {
    let scene = Scene::new("keeper-holds", WATCHER_CONFIG);
    let project = scene.project();
    let done = "260101-0001-done";
    let (open, huge) = ("260101-0002-open", "260101-0003-huge");
    add_plans(&scene, &[(done, "done"), (open, "running")]);
    // A plan.md past the portfolio's read limit: a plan on trunk that cannot be read.
    fs::create_dir_all(project.join(format!("plans/{huge}"))).unwrap();
    fs::write(
        project.join(format!("plans/{huge}/plan.md")),
        "x".repeat(300 * 1024),
    )
    .unwrap();
    git(&project, &["add", "-f", "plans"]);
    git(&project, &["commit", "-q", "-m", "huge plan"]);
    let worktrees = scene.root.join("project-worktrees");
    fs::create_dir_all(&worktrees).unwrap();
    let (delivered, undelivered) = (format!("{done}-p01"), format!("{done}-p02"));
    for (name, branch) in [(&delivered, "done/p01"), (&undelivered, "done/p02")] {
        let path = worktrees.join(name);
        git(
            &project,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                branch,
                path.to_str().unwrap(),
            ],
        );
    }
    let work = worktrees.join(&undelivered);
    fs::write(work.join("work.txt"), "unmerged\n").unwrap();
    git(&work, &["add", "work.txt"]);
    git(&work, &["commit", "-q", "-m", "unmerged work"]);
    age_worktree(&project, &worktrees.join(&delivered), &delivered);
    // Held by the branch alone (the unfinished plan's slug), and by the unreadable plan's name.
    let by_branch = [("elsewhere", "open"), ("260101-0003-huge-p01", "huge/p01")];
    for (name, branch) in by_branch {
        let path = worktrees.join(name);
        git(
            &project,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                branch,
                path.to_str().unwrap(),
            ],
        );
        age_worktree(&project, &path, name);
    }
    // A merged phase branch with no worktree: the trunk moves past it.
    git(&project, &["branch", "done/p03"]);
    git(
        &project,
        &["commit", "-q", "--allow-empty", "-m", "past p03"],
    );
    git(&project, &["push", "-q", "origin", "main"]);
    let branch_there = || {
        git(&project, &["branch", "--format=%(refname:short)"])
            .lines()
            .any(|b| b == "done/p03")
    };
    // The findings are raised while nothing holds them.
    first_tick(&scene);
    let queue = queue_text(&scene);
    assert!(
        queue.contains("worktree-delivered") && queue.contains("branch-merged"),
        "{queue}"
    );

    let code_of = |report: &Value, name: &str| {
        kept_of(report)
            .into_iter()
            .find(|(subject, _)| subject.ends_with(name))
            .map(|(_, code)| code)
    };
    on_another_machine(&scene, || claim_plan(&scene, done));
    let report = keep(&scene);
    assert!(worktrees.join(&delivered).is_dir(), "{report}");
    assert_eq!(
        code_of(&report, &delivered).as_deref(),
        Some("worktree-held"),
        "{report}"
    );
    assert!(branch_there(), "{report}");
    assert_eq!(
        code_of(&report, "done/p03").as_deref(),
        Some("branch-held"),
        "{report}"
    );
    assert_eq!(
        code_of(&report, &undelivered).as_deref(),
        Some("worktree-delivery-unreachable"),
        "{report}"
    );
    let saved = fs::read_to_string(project.join(".fgos/runtime/keeper/cleanup-kept.json")).unwrap();
    assert!(saved.contains(&undelivered), "{saved}");

    on_another_machine(&scene, || {
        scene.data(&[
            "backlog",
            "claim",
            &format!("plan:{done}"),
            "--release",
            "--holder",
            "lead:S6A",
            "--reason",
            "closed",
        ]);
    });
    // A plan's blob on trunk corrupt in the object store: the portfolio, so the hold list, cannot be read.
    let blob = git(
        &project,
        &["rev-parse", &format!("main:plans/{done}/plan.md")],
    );
    let (fan, rest) = blob.trim().split_at(2);
    let object = project.join(".git/objects").join(fan).join(rest);
    let aside = scene.root.join("plan-blob");
    fs::rename(&object, &aside).unwrap();
    fs::write(&object, "not an object").unwrap();
    let report = keep(&scene);
    assert!(worktrees.join(&delivered).is_dir(), "{report}");
    assert_eq!(
        code_of(&report, &delivered).as_deref(),
        Some("holds-unreadable"),
        "{report}"
    );
    assert!(branch_there(), "{report}");

    fs::rename(&aside, &object).unwrap();
    let report = keep(&scene);
    assert!(!worktrees.join(&delivered).exists(), "{report}");
    for (name, _) in by_branch {
        assert!(worktrees.join(name).is_dir(), "{name}: {report}");
    }
}

/// A stand-in for `scripts/git-addon.mjs`, driven by files under `stub/`: every run appends a line to `calls`,
/// `--check` answers from `digest` and `stale`, and a build waits while `hold` exists, then ends as `outcome` says.
const STUB_ADDON: &str = r#"// fgos:git-addon-flags
import fs from 'node:fs';
const read = (name, or) => { try { return fs.readFileSync(`stub/${name}`, 'utf8').trim(); } catch { return or; } };
const flag = process.argv[2] || '';
const digest = read('digest', 'a'.repeat(64));
fs.appendFileSync('stub/calls', `${flag} ${digest}\n`);
if (flag === '--check') {
  console.log(`digest: ${digest}`);
  process.exitCode = fs.existsSync('stub/stale') ? 3 : 0;
} else {
  const wait = () => {
    if (fs.existsSync('stub/hold')) return setTimeout(wait, 50);
    const outcome = read('outcome', 'built');
    if (outcome === 'interrupted') return;
    if (outcome === 'built') fs.rmSync('stub/stale', { force: true });
    console.log(`git-addon: if-stale ended ${outcome} ${digest}`);
  };
  wait();
}
"#;

/// The default cleanup floor (20 GiB) would hold the build on a machine with little free disk.
fn no_disk_floor() -> String {
    format!("{WATCHER_CONFIG}cleanup:\n  diskFreeFloorGb: 0\n")
}

/// Gives the scene's main checkout a stale stub addon script; with `fgos_source` it also looks like the fgOS source.
fn stub_addon(scene: &Scene, script: &str, fgos_source: bool) {
    let project = scene.project();
    fs::create_dir_all(project.join("scripts")).unwrap();
    fs::create_dir_all(project.join("stub")).unwrap();
    fs::write(project.join("scripts/git-addon.mjs"), script).unwrap();
    if fgos_source {
        fs::write(project.join("scripts/fgos-shell-integration.sh"), "").unwrap();
    }
    fs::write(project.join("stub/stale"), "").unwrap();
}

fn addon_calls(scene: &Scene, flag: &str) -> usize {
    fs::read_to_string(scene.project().join("stub/calls"))
        .unwrap_or_default()
        .lines()
        .filter(|line| line.starts_with(flag))
        .count()
}

/// The process the keeper recorded for its build.
fn recorded_build(scene: &Scene) -> fgos_process::facts::Record {
    let path = scene
        .project()
        .join(".fgos/runtime/keeper/addon-build.json");
    let record: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    fgos_process::facts::Record::from_json(&record["process"])
}

/// Waits until the detached build the keeper recorded has ended.
fn wait_for_build(scene: &Scene) {
    let record = recorded_build(scene);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while fgos_process::facts::judge_here(&record) == fgos_process::facts::Verdict::Alive {
        assert!(
            std::time::Instant::now() < deadline,
            "the build never ended"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// How many events say the build of the digest made of `letter` failed.
fn build_failures(scene: &Scene, letter: &str) -> usize {
    let reason = format!(
        "disk-sweep failed: addon-build-failed-{}:",
        letter.repeat(12)
    );
    queue_text(scene).matches(&reason).count()
}

// Why no existing test proves it: the keeper starting a build and not waiting for it is new.
#[test]
fn a_keeper_run_starts_one_detached_addon_build_and_a_run_during_it_starts_none() {
    let scene = Scene::new("addon-one", &no_disk_floor());
    stub_addon(&scene, STUB_ADDON, true);
    let hold = scene.project().join("stub/hold");
    fs::write(&hold, "").unwrap();

    // Returning while the build is held: it runs neither in the foreground nor under the keeper's lock.
    let first = keep(&scene);
    assert_eq!(first["errors"], 0, "{first}");
    assert_eq!(
        fgos_process::facts::judge_here(&recorded_build(&scene)),
        fgos_process::facts::Verdict::Alive,
        "{first}"
    );
    let second = keep(&scene);
    assert_eq!(second["outcome"], first["outcome"], "{second}");
    assert_eq!(addon_calls(&scene, "--check"), 2);

    fs::remove_file(&hold).unwrap();
    wait_for_build(&scene);
    assert_eq!(addon_calls(&scene, "--if-stale"), 1);
    keep(&scene);
    assert_eq!(
        addon_calls(&scene, "--if-stale"),
        1,
        "a fresh stage is left alone"
    );
}

// Why no existing test proves it: which failed sources are built again is this step's own record.
#[test]
fn a_failed_addon_build_is_raised_once_and_only_other_sources_are_built_again() {
    let scene = Scene::new("addon-failed", &no_disk_floor());
    stub_addon(&scene, STUB_ADDON, true);
    let project = scene.project();
    fs::write(project.join("stub/outcome"), "failed").unwrap();
    keep(&scene);
    wait_for_build(&scene);
    keep(&scene);
    keep(&scene);
    git(
        &project,
        &["commit", "-q", "--allow-empty", "-m", "same sources"],
    );
    keep(&scene);
    assert_eq!(
        addon_calls(&scene, "--if-stale"),
        1,
        "{}",
        queue_text(&scene)
    );
    assert_eq!(build_failures(&scene, "a"), 1, "{}", queue_text(&scene));
    assert!(
        queue_text(&scene).contains("addon-build-aaaaaaaaaaaa.log"),
        "{}",
        queue_text(&scene)
    );

    fs::write(project.join("stub/digest"), "b".repeat(64)).unwrap();
    keep(&scene);
    wait_for_build(&scene);
    keep(&scene);
    assert_eq!(addon_calls(&scene, "--if-stale"), 2);
    assert_eq!(build_failures(&scene, "b"), 1, "{}", queue_text(&scene));
}

// Why no existing test proves it: a build that left no end line is told apart from a failed one only here.
#[test]
fn an_interrupted_addon_build_is_tried_once_more_and_then_is_a_failure() {
    let scene = Scene::new("addon-interrupted", &no_disk_floor());
    stub_addon(&scene, STUB_ADDON, true);
    fs::write(scene.project().join("stub/outcome"), "interrupted").unwrap();
    keep(&scene);
    wait_for_build(&scene);
    keep(&scene);
    wait_for_build(&scene);
    assert_eq!(addon_calls(&scene, "--if-stale"), 2);
    assert_eq!(build_failures(&scene, "a"), 0, "{}", queue_text(&scene));
    keep(&scene);
    keep(&scene);
    assert_eq!(addon_calls(&scene, "--if-stale"), 2);
    assert_eq!(build_failures(&scene, "a"), 1, "{}", queue_text(&scene));
}

// Why no existing test proves it: the addon build is the one cleanup that needs disk instead of freeing it.
#[test]
fn a_keeper_run_below_the_disk_floor_builds_no_addon_and_says_so() {
    let config = format!("{WATCHER_CONFIG}cleanup:\n  diskFreeFloorGb: 1000000000\n");
    let scene = Scene::new("addon-floor", &config);
    stub_addon(&scene, STUB_ADDON, true);
    let report = keep(&scene);
    assert!(
        kept_of(&report).contains(&("git-addon".to_owned(), "disk-floor".to_owned())),
        "{report}"
    );
    assert_eq!(addon_calls(&scene, "--if-stale"), 0);
}

// Why no existing test proves it: running a project's own script unasked is new; only the fgOS source's marked one may.
#[test]
fn a_keeper_run_never_runs_an_unmarked_addon_script_or_another_projects() {
    let unmarked = STUB_ADDON.replace("fgos:git-addon-flags", "no flags here");
    for (tag, script, fgos_source) in [
        ("addon-unmarked", unmarked.as_str(), true),
        ("addon-other", STUB_ADDON, false),
    ] {
        let scene = Scene::new(tag, WATCHER_CONFIG);
        stub_addon(&scene, script, fgos_source);
        let report = keep(&scene);
        assert_eq!(addon_calls(&scene, ""), 0, "{tag}: {report}");
    }
}

// The one keeper pass over bare committed items; what takes a place is proved beside `discovering` in
// apps/fgos/src/wiring/supervision.rs, and the start itself in apps/fgos/tests/workflow_verbs.rs.
#[test]
fn max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest() {
    discoveries_under(None, 2);
}

#[test]
fn max_discoveries_of_zero_starts_none() {
    discoveries_under(Some(0), 0);
}

fn discoveries_under(limit: Option<u32>, started: usize) {
    let mut config = WATCHER_CONFIG.replace(
        "  defaultAction: none\n",
        "  defaultAction: none\n  schedulingSources: [workflow-cases]\n",
    );
    if let Some(limit) = limit {
        config = config.replace(
            "supervisor:\n",
            &format!("supervisor:\n  maxDiscoveries: {limit}\n"),
        );
    }
    let scene = Scene::new(&format!("discoveries-{started}"), &config);
    // The first row in pull order has a discussion, and the scene's seed discussion and plan stand beside them:
    // none of those takes a place.
    let created: Vec<String> = [
        "Fable loom",
        "Alpha door",
        "Bravo lamp",
        "Cedar gate",
        "Delta well",
        "Ember kiln",
    ]
    .iter()
    .map(|title| add_backlog_row(&scene, title))
    .collect();
    git(
        &scene.project(),
        &["add", "-f", "domains/coding/compiled.json"],
    );
    git(&scene.project(), &["commit", "-q", "-m", "coding domain"]);
    for row in &created {
        scene.data(&["backlog", "set", row, "--ceiling", "plan"]);
    }
    // A pull order that is neither the order of creation nor of the ids: the smaller the effort and risk, the
    // earlier a row is pulled.
    let mut by_id = created[1..].to_vec();
    by_id.sort();
    let mut pulled: Vec<String> = created[1..].iter().rev().cloned().collect();
    if pulled == by_id {
        pulled.swap(0, 1);
    }
    let mut rows = vec![created[0].clone()];
    rows.extend(pulled);
    let sizes = [
        ("S", "low"),
        ("S", "medium"),
        ("S", "high"),
        ("M", "low"),
        ("M", "medium"),
        ("M", "high"),
    ];
    for (row, (effort, risk)) in rows.iter().zip(sizes) {
        scene.data(&[
            "backlog",
            "set",
            row,
            "--effort",
            effort,
            "--risk",
            risk,
            "--evidence",
            "from text only: fixture",
        ]);
    }
    let shaped = rows.remove(0);
    let discussion = scene.project().join("plans/discussions/ds-ffffffffff-loom");
    fs::create_dir_all(&discussion).unwrap();
    fs::write(
        discussion.join("DISCUSSION.md"),
        format!("---\nid: ds-ffffffffff\nstatus: open\nsource: [{shaped}]\n---\n"),
    )
    .unwrap();
    git(&scene.project(), &["add", "-f", "plans/discussions"]);
    git(&scene.project(), &["commit", "-q", "-m", "discussion"]);
    scene.data(&[
        "backlog",
        "set",
        "discussion:ds-ffffffffff",
        "--status",
        "open",
    ]);
    // Its shaper is already on the way, so the pass starts no head (this scene serves none).
    let placed = scene
        .project()
        .join(".fgos/runtime/session-rotation/shaper-demo-ds-ffffffffff-loom");
    fs::create_dir_all(&placed).unwrap();
    fs::write(placed.join("placement.json"), "{}").unwrap();
    give_coding_routes(&scene);
    scene.set_global(WATCHER_ON);
    // The second in pull order is a bug: its first hop is an investigation, which takes one of the same places.
    scene.data(&["backlog", "set", &rows[1], "--work-type", "bug"]);
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    let first_hop = |r: &&serde_json::Value| {
        r["step"] == "coding/discover" || r["step"] == "coding/investigate"
    };
    let wake = || {
        scene.data(&["supervisor", "wake", "--json"]);
        let records = scene.data(&["supervisor", "records", "--json"]);
        let found: Vec<(String, String, String)> = records["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter(first_hop)
            .map(|r| {
                (
                    r["item"].as_str().unwrap().to_owned(),
                    r["decision"]["action"]["kind"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                    r["decision"]["reason"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                )
            })
            .collect();
        (found, records)
    };
    // Another project holds the only worker seat: every discovery is held for room and claims no place
    // (a claim would name the cap on the rows behind), and a cap that refuses too is named first.
    let state = scene.root.join("state");
    write_level(&scene, 1);
    let seat = fgos_run_supervisor::lanes::take_seat(
        &state.join("locks"),
        &state,
        &fgos_run_supervisor::lanes::SeatRequest {
            project: "p-other",
            kind: fgos_run_supervisor::lanes::WORKER_KIND,
            role: None,
            attempt_id: "theirs",
            ceiling: 4,
            replaces: false,
        },
        0,
    )
    .unwrap();
    let (held, records) = wake();
    let refusal = if limit == Some(0) {
        "discover-cap"
    } else {
        "resource-held"
    };
    assert_eq!(held.len(), rows.len(), "{records}");
    // With no free place the list holds only the one ahead; the rest are not listed.
    for (item, action, reason) in &held {
        let expected = if *item == rows[0] {
            refusal
        } else {
            "held-not-listed"
        };
        assert_eq!(
            (action.as_str(), reason.as_str()),
            ("hold", expected),
            "{item}: {records}"
        );
    }
    drop(seat);
    write_level(&scene, 4);
    // Another machine discovers the first row in pull order: it takes no place, and the places go to those behind.
    let elsewhere = limit.is_none();
    if elsewhere {
        let tag = format!("discoveries-{started}-other");
        let other = Scene::clone_of(&scene, &tag, WATCHER_CONFIG);
        other.data(&[
            "backlog",
            "claim",
            &format!("discussion:{}", rows[0]),
            "--holder",
            &format!("discover:{}", rows[0]),
            "--why",
            "discovery on the other machine",
            "--json",
        ]);
    }
    let taken = usize::from(elsewhere);
    let (found, records) = wake();
    let bug = records["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["item"] == rows[1].as_str())
        .unwrap();
    assert_eq!(bug["step"], "coding/investigate", "{records}");
    assert_eq!(bug["needs"]["ref"], "coding:investigate", "{records}");
    // The list follows the pull order: the free places and the one ahead, less the row the other machine holds.
    for (i, row) in rows.iter().enumerate() {
        let (_, action, reason) = found.iter().find(|f| f.0 == *row).unwrap();
        let expected = match i {
            _ if elsewhere && i == 0 => ("hold", "held-not-listed"),
            _ if i < started + taken => ("start", "actionable"),
            _ if i == started + taken => ("hold", "discover-cap"),
            _ => ("hold", "held-not-listed"),
        };
        assert_eq!(
            (action.as_str(), reason.as_str()),
            expected,
            "{row}: {records}"
        );
    }
    assert_eq!(git_events(&scene, "supervision.keeper-raise"), 0);
    // A started discovery is the Workflow's own start on its item, not a case activity: it opens the item's case.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    for item in rows.iter().skip(taken).take(started) {
        let named = format!("\"work:{item}\"");
        loop {
            let cases: String = fs::read_dir(scene.project().join(".fgos/workflow-runs"))
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|case| fs::read_to_string(case.path().join("events.jsonl")).ok())
                .collect();
            if cases.contains(&named) {
                break;
            }
            let log = fs::read_to_string(scene.project().join(".fgos/runtime/keeper/runs.log"))
                .unwrap_or_default();
            assert!(
                std::time::Instant::now() < deadline,
                "{item} has no case: {cases}\n{log}"
            );
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }
}

// Why no existing test proves it: the park tests of the supervision crate are fed their facts; this is the host
// reading a row's status from the record for several waits at once.
#[test]
fn several_phases_parked_on_a_listed_row_are_each_raised_once_when_the_row_closes() {
    let scene = Scene::new("park-lifted", WATCHER_CONFIG);
    let awaited = seed_plan(&scene, "260102-0000-awaited", "other/**");
    let file = scene.project().join(format!("plans/{PLAN}/plan.md"));
    let body = fs::read_to_string(&file).unwrap();
    let one = "| 1 | one | - | `src/**` | 1 | ready |\n";
    let three = format!(
        "{one}| 2 | two | - | `src/**` | 1 | ready |\n| 3 | three | - | `src/**` | 1 | ready |\n"
    );
    assert!(body.contains(one), "{body}");
    fs::write(&file, body.replace(one, &three)).unwrap();
    git(&scene.project(), &["commit", "-qam", "three phases"]);
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    let plan = format!("plan:{PLAN}");
    scene.data(&["backlog", "set", &plan, "--status", "running"]);
    let phases: Vec<String> = (1..=3).map(|n| format!("{plan}#phase-{n}")).collect();
    for phase in &phases {
        scene.data(&[
            "backlog", "set", phase, "--status", "parked", "--reason", "waits", "--lifts", &awaited,
        ]);
    }
    let lifted = || -> Vec<String> {
        let queue = scene.data(&["supervisor", "queue", "--json"]);
        let mut of: Vec<String> = queue["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "park-lifted")
            .map(|e| e["ref"].as_str().unwrap().to_owned())
            .collect();
        of.sort();
        of
    };

    keep(&scene);
    assert_eq!(lifted(), Vec::<String>::new(), "the row is still open");

    // The row closes through its plan: the plan file of the main checkout says done and cites it.
    let address = "plan:260102-0000-awaited";
    scene.data(&["backlog", "set", address, "--status", "done"]);
    let file = scene.project().join("plans/260102-0000-awaited/plan.md");
    let body = fs::read_to_string(&file).unwrap();
    let done = format!("status: done\nsource:\n  - {awaited}");
    fs::write(&file, body.replace("status: ready", &done)).unwrap();
    git(&scene.project(), &["commit", "-qam", "awaited plan done"]);
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    scene.data(&["backlog", "set", &awaited, "--status", "done"]);

    // No lead is live, so each wait stays open for the supervisor, and a later run says nothing again.
    keep(&scene);
    assert_eq!(lifted(), phases);
    keep(&scene);
    assert_eq!(lifted(), phases);
}

/// A second ready plan on the trunk, committed to by its own row.
fn seed_plan(scene: &Scene, dir: &str, footprint: &str) -> String {
    let project = scene.project();
    let item = add_backlog_row(scene, "Work another waits for");
    fs::create_dir_all(project.join(format!("plans/{dir}"))).unwrap();
    let plan = fs::read_to_string(project.join(format!("plans/{PLAN}/plan.md")))
        .unwrap()
        .replace("src/**", footprint);
    fs::write(project.join(format!("plans/{dir}/plan.md")), plan).unwrap();
    git(&project, &["add", "-f", &format!("plans/{dir}")]);
    git(&project, &["commit", "-q", "-m", "second plan"]);
    git(&project, &["push", "-q", "origin", "main"]);
    scene.data(&["backlog", "set", &item, "--ceiling", "execute"]);
    let source = format!("plans/{dir}/plan.md");
    scene.data(&["backlog", "link", &item, "--source", &source]);
    let address = format!("plan:{dir}");
    scene.data(&["backlog", "set", &address, "--status", "ready"]);
    item
}

#[test]
fn with_one_slot_a_waiting_lead_sleeps_the_awaited_plan_runs_to_its_end_and_the_waiter_wakes() {
    if fgos_identity::confined_by_os() == Some(true) {
        eprintln!("skip: with_one_slot_a_waiting_lead_sleeps_the_awaited_plan_runs_to_its_end_and_the_waiter_wakes: running under the fgOS gate");
        return;
    }
    use fgos_supervision::ledger::Status;
    const OTHER: &str = "260102-0000-awaited";
    let config = WATCHER_CONFIG.replace("supervisor:\n", "supervisor:\n  maxLeads: 1\n");
    let scene = Scene::new("pause", &config);
    let heads = scene.serve_heads();
    heads.keep_briefed_heads_running();
    seed_ready_plan(&scene);
    let wake = || scene.data(&["supervisor", "wake", "--json"]);
    let held = |dir: &str| {
        scene
            .entries()
            .into_iter()
            .find(|e| e.phase.artifact == format!("plan:{dir}"))
    };
    let status = |dir: &str| held(dir).map(|e| e.status);
    wake();
    assert_eq!(status(PLAN), Some(Status::Running), "{:?}", scene.entries());
    let waiter = held(PLAN).unwrap().phase.item;
    let awaited = seed_plan(&scene, OTHER, "other/**");

    // A head writes a wait only for the item its own role is bound to.
    let wait = [
        "supervisor",
        "wait",
        &waiter,
        "--for",
        &awaited,
        "--until",
        "main",
        "--json",
    ];
    let as_lead = |dir: &str| {
        let role = format!("head:lead-demo-{dir}");
        scene.vars.borrow_mut().extend([
            ("FGOS_HEAD_ROLE".to_owned(), role),
            ("FGOS_HEAD_PERSONA".to_owned(), "lead".to_owned()),
        ]);
        let out = scene.run(&wait);
        let kept = scene.vars.borrow().len() - 2;
        scene.vars.borrow_mut().truncate(kept);
        out
    };
    let other = as_lead(OTHER);
    assert!(
        !other.status.success() && text(&other).contains("wait-item-not-own"),
        "{}",
        text(&other)
    );
    let own = as_lead(PLAN);
    assert!(own.status.success(), "{}", text(&own));

    // Out of room for the item it waits for: the waiter is asked to stop, then put to sleep, and holds no slot.
    for _ in 0..4 {
        keep(&scene);
    }
    assert_eq!(status(PLAN), Some(Status::Paused), "{:?}", scene.entries());
    assert_eq!(
        status(OTHER),
        Some(Status::Running),
        "{:?}",
        scene.entries()
    );
    let record = scene
        .project()
        .join(".fgos/runtime/session-rotation/lead-demo-260101-0000-demo/placement.json");
    let read = |file: &Path| -> Value { serde_json::from_slice(&fs::read(file).unwrap()).unwrap() };
    assert_eq!(
        read(&record)["retiredReason"],
        "sleep",
        "{} {:?} {} {:?}",
        read(&record),
        scene.head_starts(),
        scene.data(&["session", "list", "--json"]),
        fs::read_to_string(
            scene
                .project()
                .join(".fgos/runtime/keeper/pause-asked.json")
        )
    );
    let started = scene.head_starts();

    // The awaited plan ends: it and its row are done in the record and its lead leaves.
    let address = format!("plan:{OTHER}");
    scene.data(&["backlog", "set", &address, "--status", "done"]);
    // The row closes through its plan: the plan file of the main checkout says done and cites it.
    let file = scene.project().join(format!("plans/{OTHER}/plan.md"));
    let body = fs::read_to_string(&file).unwrap();
    let done = format!("status: done\nsource:\n  - {awaited}");
    fs::write(&file, body.replace("status: ready", &done)).unwrap();
    git(&scene.project(), &["add", "-f", "."]);
    git(
        &scene.project(),
        &["commit", "-q", "-m", "awaited plan done"],
    );
    git(&scene.project(), &["push", "-q", "origin", "main"]);
    scene.data(&["backlog", "set", &awaited, "--status", "done"]);
    scene.data(&[
        "session",
        "stop",
        "lead",
        "--name",
        "demo-260102-0000-awaited",
        "--json",
    ]);
    for _ in 0..3 {
        keep(&scene);
    }
    assert_eq!(status(PLAN), Some(Status::Running), "{:?}", scene.entries());
    let woken = read(&record);
    assert!(woken["wake"].is_object(), "{woken}");
    assert_eq!(scene.head_starts().len(), started.len() + 1);
}
