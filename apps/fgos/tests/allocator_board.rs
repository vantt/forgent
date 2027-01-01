//! `fgos supervisor board`: the built binary over a real repository and origin, and the contract its document and a
//! large board follow.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::Path;

use fgos_supervision::allocator::board::{board, Facts, Page};
use fgos_supervision::allocator::snapshot::{Item, Limits, SeatState, Snapshot, VERSION};
use fgos_supervision::allocator::Decisions;
use serde_json::{json, Value};

#[path = "support/two_machines.rs"]
mod two_machines;

use two_machines::{data, git, repo_root, World};

fn assert_follows_the_contract(document: &Value) {
    let text = fs::read_to_string(repo_root().join("packages/supervision/contracts/board.v1.json"))
        .unwrap();
    let schema = jsonschema::validator_for(&serde_json::from_str(&text).unwrap()).unwrap();
    let errors: Vec<String> = schema
        .iter_errors(document)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{errors:?}\n{document}");
}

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

#[test]
fn an_item_added_by_any_caller_is_on_the_board_and_gets_a_machine_with_no_caller_step() {
    let world = World::new("board");
    let a = &world.a;
    install_coding_routes(&a.root);
    a.watch();

    let row = a.root.join("added.json");
    fs::write(
        &row,
        json!({ "title": "Paint the door", "why": "It peels.", "doneWhen": "It is painted.",
            "notes": "fixture", "area": "workflow" })
        .to_string(),
    )
    .unwrap();
    let added = data(&a.run(&["backlog", "add", "--input", row.to_str().unwrap(), "--json"]));
    let item = added["id"].as_str().unwrap().to_owned();
    let board = || data(&a.run(&["supervisor", "board", "--json"]));
    let row_of = |board: &Value| {
        board["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["item"] == item.as_str())
            .cloned()
            .unwrap_or_else(|| panic!("{board}"))
    };
    let before = board();
    assert_follows_the_contract(&before);
    let first = row_of(&before);
    assert_eq!(first["status"], "open", "{first}");
    assert_eq!(first["title"], "Paint the door");

    // The owner's word that it may run; no step asks for a machine.
    data(&a.run(&["backlog", "set", &item, "--ceiling", "execute", "--json"]));
    a.keep();
    let after = board();
    assert_follows_the_contract(&after);
    let placed = row_of(&after);
    assert_eq!(placed["machine"], a.id.as_str(), "{after}");
    assert!(placed["rule"].is_string(), "{placed}");
    assert_eq!(after["seat"]["holder"], a.id.as_str(), "{after}");
    let here = &after["projects"][0];
    assert_eq!(
        (&here["readable"], &here["working"]),
        (&json!(true), &json!(0))
    );

    let printed = a.run(&["supervisor", "board"]);
    let printed = String::from_utf8_lossy(&printed.stdout).into_owned();
    for part in [item.as_str(), &format!("on {}", a.id), "machine ", "room "] {
        assert!(printed.contains(part), "{part}: {printed}");
    }

    // What a run has to tell the owner is raised once: here, a pin on a machine nothing hears from.
    // Pinned to this machine, the answer says the next phase and the room there, listed or not. The first row's
    // start is under way by now, so a row no run has listed yet is asked.
    let next = a.root.join("next.json");
    fs::write(
        &next,
        json!({ "title": "Oil the hinge", "why": "It squeaks.", "doneWhen": "It does not.",
            "notes": "fixture", "area": "workflow" })
        .to_string(),
    )
    .unwrap();
    let added = data(&a.run(&[
        "backlog",
        "add",
        "--input",
        next.to_str().unwrap(),
        "--json",
    ]));
    let item = added["id"].as_str().unwrap().to_owned();
    data(&a.run(&["backlog", "set", &item, "--ceiling", "execute", "--json"]));
    let here = data(&a.run(&["backlog", "set", &item, "--host", &a.id, "--json"]));
    let words = here["placement"].as_str().unwrap();
    for part in ["Its next phase is coding/", "has room: ", "--no-host"] {
        assert!(words.contains(part), "{part}: {words}");
    }
    a.knows(&world.b, "fg-other-abc123");
    let away = data(&a.run(&[
        "backlog",
        "set",
        &item,
        "--host",
        "fg-other-abc123",
        "--json",
    ]));
    let words = away["placement"].as_str().unwrap();
    assert!(words.contains("has not been heard from."), "{words}");
    let shown = data(&a.run(&["backlog", "show", &item, "--json"]));
    assert_eq!(shown["placement"].as_str(), Some(words));
    a.keep();
    a.keep();
    let queue = data(&a.run(&["supervisor", "queue", "--json"]));
    let told: Vec<&Value> = queue["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["ref"] == format!("work:{item}#allocator"))
        .collect();
    assert_eq!(told.len(), 1, "{queue}");
    assert!(
        told[0]["reason"].as_str().unwrap().contains("--no-host"),
        "{queue}"
    );

    let paged = data(&a.run(&["supervisor", "board", "--limit", "1", "--json"]));
    assert_follows_the_contract(&paged);
    assert!(paged["leftOut"].as_u64().unwrap() >= 1, "{paged}");
    let last = paged["rows"][0]["item"].as_str().unwrap();
    assert_eq!(
        paged["more"],
        format!("fgos supervisor board --after {last} --json")
    );
}

#[test]
fn with_700_items_one_answer_stays_small_and_its_pages_reach_every_item() {
    let items: Vec<Item> = (0..700)
        .map(|n| Item {
            id: format!("p-{n:010}"),
            domain: "coding".into(),
            goal: None,
            value_class: n,
            triaged: true,
            approved: true,
            blocked_by: Vec::new(),
            pin: None,
            pin_on: None,
            hint: None,
            claims: Vec::new(),
        })
        .collect();
    let facts = Facts {
        titles: items
            .iter()
            .map(|i| {
                (
                    i.id.clone(),
                    "A title of ordinary length for one row".into(),
                )
            })
            .collect(),
        ..Facts::default()
    };
    let snapshot = Snapshot {
        v: VERSION,
        taken_at: 1_798_279_200,
        machine: "m-a".into(),
        seat: SeatState {
            holder: Some("m-a".into()),
            epoch: 1,
            succeeded_at: None,
        },
        limits: Limits {
            person_running: 1,
            person_waiting: 1,
            machine_waiting: 1,
            fast_lane_leads: 1,
        },
        items,
        phases: Vec::new(),
        machines: Vec::new(),
        projects: Vec::new(),
        conditions: Default::default(),
        ledger: Default::default(),
        next_step: 1,
    };
    let decisions = Decisions::default();
    let mut page = Page::default();
    let mut seen = 0;
    loop {
        let answer = board(&snapshot, &decisions, &facts, "here", &page);
        let document = serde_json::to_value(&answer).unwrap();
        // The verb prints the document pretty, inside an envelope.
        let envelope = json!({ "ok": true, "data": document });
        let bytes = serde_json::to_string_pretty(&envelope).unwrap().len();
        assert!(bytes < 60_000, "{bytes} bytes");
        assert_follows_the_contract(&document);
        seen += answer.rows.len();
        assert_eq!(answer.left_out, 700 - seen);
        if answer.left_out == 0 {
            break;
        }
        page.after = answer.rows.last().map(|r| r.item.clone());
    }
    assert_eq!(seen, 700);
}

// The other board tests read a seat origin answers for: none tells an unread seat from one nobody holds.
#[test]
fn a_board_whose_origin_is_away_says_the_seat_was_not_read() {
    let world = World::new("away");
    let a = &world.a;
    a.watch();
    let read = || data(&a.run(&["supervisor", "board", "--json"]));
    let unheld = read();
    assert_follows_the_contract(&unheld);
    assert_eq!(unheld["seat"].get("unread"), None, "{unheld}");
    a.keep();
    let held = read();
    assert_eq!(held["seat"]["holder"], a.id.as_str(), "{held}");

    let away = world.remote.with_extension("away");
    fs::rename(&world.remote, &away).unwrap();
    let board = read();
    assert_follows_the_contract(&board);
    assert_eq!(
        board["seat"]["unread"], "held-origin-unreachable",
        "{board}"
    );
    assert_eq!(board["seat"].get("holder"), None, "{board}");
    assert!(
        board["rows"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty()),
        "{board}"
    );
    let text = a.run(&["supervisor", "board"]);
    assert!(
        String::from_utf8_lossy(&text.stdout)
            .contains("not read from origin: held-origin-unreachable"),
        "{}",
        two_machines::said(&text)
    );

    fs::rename(&away, &world.remote).unwrap();
    assert_eq!(read()["seat"], held["seat"]);
}
