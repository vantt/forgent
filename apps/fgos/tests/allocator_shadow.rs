//! Trying a policy on a real clone: the deciding machine keeps each snapshot with its answer, `supervisor replay`
//! decides it again and writes nothing, a shadow pair is recorded apart, and a policy that does not decide is said on
//! the board and by doctor. A second item policy exists only here, registered by this file.
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "support/allocation_ledger.rs"]
mod allocation_ledger;
#[allow(dead_code)]
#[path = "../src/wiring/allocator/record.rs"]
mod record;
#[path = "support/two_machines.rs"]
mod two_machines;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fgos_supervision::allocator::policy::{Candidate, ItemPolicy, Policies, Registry, VALUE_ORDER};
use fgos_supervision::allocator::snapshot::Snapshot;
use fgos_supervision::allocator::trial::Answer;
use fgos_supervision::allocator::{decide, digest};
use fgos_supervision::ledger::PhaseKey;
use serde_json::{json, Value};
use two_machines::{data, git, repo_root, said, yaml, Machine, World};

const KEPT: &str = ".fgos/runtime/allocator/snapshots";

/// The coding route table and its Workflows, committed where the seam reads them.
fn install_coding_routes(root: &Path) {
    let shipped = repo_root().join("domains/coding");
    let domain = root.join("domains/coding");
    fs::create_dir_all(domain.join("workflows")).unwrap();
    for file in ["registry.yaml", "compiled.json"] {
        fs::copy(shipped.join(file), domain.join(file)).unwrap();
    }
    for file in fs::read_dir(shipped.join("workflows")).unwrap().flatten() {
        fs::copy(file.path(), domain.join("workflows").join(file.file_name())).unwrap();
    }
    git(root, &["add", "-f", "domains"]);
    git(root, &["commit", "-q", "-m", "coding domain"]);
}

/// Machine `a`, holding the seat, with one decision made.
fn decided(tag: &str) -> World {
    let world = World::new(tag);
    let a = &world.a;
    install_coding_routes(&a.root);
    a.watch();
    data(&a.run(&[
        "backlog",
        "set",
        &world.item,
        "--ceiling",
        "execute",
        "--json",
    ]));
    a.keep();
    world
}

fn configure(machine: &Machine, key: &str, value: &str) {
    let path = machine.root.join(".fgos/config.yaml");
    let text = fs::read_to_string(&path).unwrap();
    let mut config: Value = serde_json::from_str(&text[text.find('{').unwrap()..]).unwrap();
    config["supervisor"]["allocator"][key] = json!(value);
    fs::write(&path, yaml(&config)).unwrap();
}

fn replay(machine: &Machine, flags: &[&str]) -> Value {
    let mut args = vec!["supervisor", "replay", "--json"];
    args.extend(flags);
    data(&machine.run(&args))["snapshots"].clone()
}

/// Every file under `dir` with its bytes.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry.path().is_dir() {
            all.extend(files(&entry.path()));
        } else {
            all.insert(entry.path(), fs::read(entry.path()).unwrap());
        }
    }
    all
}

fn ledger_of(machine: &Machine) -> Vec<u8> {
    serde_json::to_vec(&allocation_ledger::entries(&machine.root, &machine.state)).unwrap()
}

#[test]
fn a_kept_decision_is_replayed_to_the_same_bytes_and_replay_writes_nothing() {
    let world = decided("shadow-replay");
    let a = &world.a;
    let before = (files(&a.root.join(KEPT)), ledger_of(a));
    let answers = replay(a, &[]);
    assert_eq!(answers.as_array().unwrap().len(), 1, "{answers}");
    assert_eq!(answers[0]["same"], true, "{answers}");
    assert_eq!(answers[0]["differences"], json!([]), "{answers}");
    assert_eq!(answers[0]["recorded"]["item"]["name"], VALUE_ORDER);
    let of = answers[0]["snapshot"].as_str().unwrap().to_owned();
    assert_eq!(replay(a, &["--snapshot", &of])[0]["same"], true);
    assert_eq!(replay(a, &["--last", "5"]).as_array().unwrap().len(), 1);
    assert_eq!(before, (files(&a.root.join(KEPT)), ledger_of(a)));

    let refused = |flags: &[&str]| {
        let mut args = vec!["supervisor", "replay"];
        args.extend(flags);
        let out = a.run(&args);
        assert!(!out.status.success(), "{}", said(&out));
        said(&out)
    };
    let gone = "0".repeat(64);
    assert!(refused(&["--snapshot", &gone]).contains("no longer kept"));
    let unknown = refused(&["--item-policy", "fastest"]);
    assert!(unknown.contains("known: value-order"), "{unknown}");
}

/// Everything backwards: after the item that always goes first, it takes the last one.
struct Backwards;

impl ItemPolicy for Backwards {
    fn name(&self) -> &str {
        "backwards"
    }
    fn version(&self) -> u32 {
        1
    }
    fn order(&self, candidates: &[Candidate<'_>]) -> Result<Vec<PhaseKey>, String> {
        Ok(candidates
            .iter()
            .rev()
            .map(|c| c.phase.key.clone())
            .collect())
    }
}

struct Slow;

impl ItemPolicy for Slow {
    fn name(&self) -> &str {
        "slow"
    }
    fn version(&self) -> u32 {
        1
    }
    fn order(&self, _: &[Candidate<'_>]) -> Result<Vec<PhaseKey>, String> {
        std::thread::sleep(Duration::from_secs(60));
        Err("woke".into())
    }
}

struct Panics;

impl ItemPolicy for Panics {
    fn name(&self) -> &str {
        "panics"
    }
    fn version(&self) -> u32 {
        1
    }
    fn order(&self, _: &[Candidate<'_>]) -> Result<Vec<PhaseKey>, String> {
        panic!("a policy under test panics")
    }
}

#[test]
fn a_shadow_that_disagrees_fails_or_is_slow_changes_nothing_that_is_real() {
    let world = decided("shadow-apart");
    let a = &world.a;
    let of = replay(a, &[])[0]["snapshot"].as_str().unwrap().to_owned();
    let dir = a.root.join(KEPT);
    let mut snapshot: Snapshot =
        serde_json::from_slice(&fs::read(dir.join(format!("{of}.json"))).unwrap()).unwrap();
    // Two more items behind the one that was decided, and one room: its list holds the first item and one more.
    for id in ["p-second", "p-third"] {
        let mut item = snapshot.items[0].clone();
        item.id = id.into();
        let mut phase = snapshot.phases[0].clone();
        phase.key.item = id.into();
        phase.key.artifact = format!("discussion:{id}");
        snapshot.items.push(item);
        snapshot.phases.push(phase);
    }
    snapshot.ledger.entries.clear();
    for room in snapshot.machines[0]
        .rooms
        .iter_mut()
        .flat_map(|r| r.values_mut())
    {
        *room = 1;
    }
    let project = snapshot.projects[0].id.clone();
    let policies = Policies::default();
    let real = Answer::new(&project, &policies, &decide(&snapshot, &project, &policies));
    record::keep(&a.root, &snapshot, &real, 1 << 30).unwrap();
    let name = digest(&snapshot);

    let mut registry = Registry::default();
    registry.add_item("backwards", || Box::new(Backwards));
    registry.add_item("slow", || Box::new(Slow));
    registry.add_item("panics", || Box::new(Panics));
    let real_files = || {
        let mut all = files(&dir);
        all.retain(|path, _| !path.to_string_lossy().ends_with(".shadow.json"));
        all
    };
    let before = (real_files(), ledger_of(a));
    let shadow = |item: &str, wait| {
        record::Shadow {
            registry: registry.clone(),
            item: item.into(),
            machine: String::new(),
            wait,
        }
        .run(&a.root, &snapshot, &real, 1 << 30)
        .unwrap();
        record::replay(
            &a.root,
            &record::Replay {
                which: record::Which::Digest(name.clone()),
                item: None,
                machine: None,
            },
            &registry,
        )
        .unwrap()["snapshots"][0]
            .clone()
    };

    let said = shadow("backwards", Duration::from_secs(30));
    assert_eq!(said["same"], true, "{said}");
    assert_eq!(said["shadow"]["item"], "backwards", "{said}");
    assert!(
        !said["shadow"]["differences"].as_array().unwrap().is_empty(),
        "{said}"
    );
    let said = shadow("panics", Duration::from_secs(30));
    let error = said["shadow"]["error"].as_str().unwrap_or_default();
    assert!(error.contains("panicked"), "{said}");
    let said = shadow("slow", Duration::from_millis(200));
    assert_eq!(said["shadow"]["error"], "no answer within 200ms", "{said}");
    assert_eq!(before, (real_files(), ledger_of(a)));
}

#[test]
fn a_configured_shadow_is_recorded_beside_the_decision_and_adds_nothing_to_the_ledger() {
    let world = World::new("shadow-configured");
    let a = &world.a;
    install_coding_routes(&a.root);
    a.watch();
    configure(a, "shadowItemPolicy", VALUE_ORDER);
    data(&a.run(&[
        "backlog",
        "set",
        &world.item,
        "--ceiling",
        "execute",
        "--json",
    ]));
    a.keep();
    let answer = replay(a, &[])[0].clone();
    assert_eq!(answer["shadow"]["item"], VALUE_ORDER, "{answer}");
    assert_eq!(answer["shadow"]["differences"], json!([]), "{answer}");
    // Besides the one assignment the run's own start reports on it; the shadow adds none.
    let events = allocation_ledger::events(&a.root, &a.state);
    let assigned = events
        .iter()
        .filter(|e| matches!(e.body, fgos_supervision::ledger::Body::Assigned(_)))
        .count();
    assert_eq!(assigned, 1, "{events:?}");
    assert_eq!(
        allocation_ledger::entries(&a.root, &a.state).len(),
        1,
        "{events:?}"
    );
}

#[test]
fn an_unknown_policy_name_leaves_the_default_in_charge_and_is_said_until_it_is_fixed() {
    let world = World::new("shadow-unknown");
    let a = &world.a;
    install_coding_routes(&a.root);
    a.watch();
    configure(a, "itemPolicy", "fastest");
    data(&a.run(&[
        "backlog",
        "set",
        &world.item,
        "--ceiling",
        "execute",
        "--json",
    ]));
    a.keep();
    let board = || data(&a.run(&["supervisor", "board", "--json"]));
    let row = || {
        let rows = data(&a.run(&["doctor", "--json"]))["checks"].clone();
        rows.as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == "allocator-policy")
            .cloned()
            .unwrap_or_else(|| panic!("{rows}"))
    };
    let said = board();
    // The default placed it, and admission started it.
    assert_eq!(said["rows"][0]["machine"], a.id.as_str(), "{said}");
    let line = said["fellBack"][0].as_str().unwrap_or_default();
    assert!(line.contains("known: value-order"), "{said}");
    let warned = row();
    assert!(
        warned["message"]
            .as_str()
            .unwrap()
            .contains("fgos supervisor board"),
        "{warned}"
    );
    assert_eq!(warned["passed"], true, "{warned}");

    configure(a, "itemPolicy", VALUE_ORDER);
    a.keep();
    assert_eq!(board()["fellBack"], Value::Null);
    assert!(row()["message"].as_str().unwrap().starts_with("no "));
}

#[test]
fn a_clone_without_the_seat_shows_where_the_board_would_send_an_item() {
    // `a` holds the seat and has no start under way: its claim would keep the row off every other machine's board.
    let world = World::new("shadow-would");
    world.a.watch();
    world.a.keep();
    let b = &world.b;
    install_coding_routes(&b.root);
    b.watch();
    data(&b.run(&[
        "backlog",
        "set",
        &world.item,
        "--ceiling",
        "execute",
        "--json",
    ]));
    let board = data(&b.run(&["supervisor", "board", "--json"]));
    let row = &board["rows"][0];
    assert_eq!(row["status"], "open", "{board}");
    assert_eq!(row["would"]["machine"], b.id.as_str(), "{board}");
    assert!(ledger_of(b) == b"[]", "{board}");
}
