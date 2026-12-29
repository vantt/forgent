//! What the allocator reads outside its own project's record, on scratch directories only: another project answers
//! through its own activated `fgos` and nothing of it is written; a wait is met by what is done and what the running
//! release holds; the merge slot's holder is read as the land queue.
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/allocator/conditions.rs"]
mod conditions;
#[allow(dead_code)]
#[path = "../src/wiring/allocator/person.rs"]
mod person;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fgos_supervision::allocator::ports::{Conditions, Person};
use fgos_supervision::allocator::snapshot::{PersonLoad, Project};
use fgos_supervision::ledger::{Condition, Wait};
use serde_json::{json, Value};

fn scratch(tag: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("allocator-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn repository(root: &Path) {
    fs::create_dir_all(root).unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.email", "a@test.local"]);
    git(root, &["config", "user.name", "Allocator"]);
    commit(root, "initial");
    // What an initialised repository holds before its first append: the store's lock directory, 0700.
    let store = root.join(".git/fgos");
    let locks = store.join("events/locks");
    fs::create_dir_all(&locks).unwrap();
    for private in [store.clone(), store.join("events"), locks] {
        fs::set_permissions(private, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

fn commit(root: &Path, subject: &str) -> String {
    git(root, &["commit", "-q", "--allow-empty", "-m", subject]);
    git(root, &["rev-parse", "HEAD"])
}

/// Activates, for the project at `root`, a release of `releases` whose `fgos` is `script`.
fn activate(root: &Path, releases: &Path, digit: char, script: &str, manifest: &Value) {
    let digest = format!("sha256:{}", digit.to_string().repeat(64));
    let release = releases.join(&digest);
    fs::create_dir_all(release.join("bin")).unwrap();
    fgos_process::test_support::install_script(&release.join("bin/fgos"), script.as_bytes());
    fs::write(release.join("manifest.json"), manifest.to_string()).unwrap();
    let installation = root.join(".fgos/installation");
    fs::create_dir_all(&installation).unwrap();
    fs::write(
        installation.join("activation.json"),
        json!({ "status": "ready", "artifactDigest": digest }).to_string(),
    )
    .unwrap();
}

/// Every file under `dir` with its bytes, but what any run of a project's own `fgos` keeps for itself: the store's
/// lock files and the status its background sync writes.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(dir) = open.pop() {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            if entry.file_type().unwrap().is_dir() {
                open.push(entry.path());
            } else if entry.path().extension().is_none_or(|e| e != "lock")
                && entry.file_name() != "sync.json"
            {
                files.insert(entry.path(), fs::read(entry.path()).unwrap_or_default());
            }
        }
    }
    files
}

/// Lists a project for `fgosd` under `home`, with its committed id, and answers the id.
fn list(home: &Path, state: &Path, stem: &str, root: &Path, variables: &Value) -> String {
    let projects = home.join(".local/state/fgos/fgosd/projects");
    fs::create_dir_all(&projects).unwrap();
    fs::write(
        projects.join(format!("{stem}.json")),
        json!({ "v": 1, "directory": root, "env": variables }).to_string(),
    )
    .unwrap();
    fgos_identity::project_info(state, root).unwrap().id
}

#[test]
fn another_project_answers_through_its_own_fgos_and_nothing_of_it_is_written() {
    let dir = scratch("projects");
    let (home, state, releases) = (dir.join("home"), dir.join("state"), dir.join("releases"));
    for private in [&home, &state] {
        fs::create_dir_all(private).unwrap();
        fs::set_permissions(private, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fgos_identity::machine::mint_here(&state).unwrap();
    let real = env!("CARGO_BIN_EXE_fgos");
    let manifest = json!({});
    let project = |name: &str| {
        let root = dir.join(name);
        repository(&root);
        let made = Command::new(real)
            .args(["identity", "project", "--init", "--json"])
            .current_dir(&root)
            .env("HOME", &home)
            .env("FGOS_STATE_ROOT", &state)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        root
    };
    let own = project("own");
    let variables =
        json!({ "HOME": home, "FGOS_STATE_ROOT": state, "XDG_STATE_HOME": state, "REAL": real });
    let board = |root: &Path, working: u32| {
        let id = fgos_identity::project_info(&state, root).unwrap().id;
        json!({ "data": { "projects": [{ "id": id, "readable": true, "working": working }] } })
    };

    // Its questions are read by a real `fgos`; its board is the answer a release that has one gives.
    let real_reader = project("real-reader");
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = questions ] && exec \"$REAL\" questions --json\nprintf '%s' '{}'\n",
        board(&real_reader, 2)
    );
    activate(&real_reader, &releases, 'a', &script, &manifest);
    // Its open questions are counted, the others not.
    let asking = project("asking");
    let questions = json!({ "data": { "questions": [
        { "state": "open" }, { "state": "answered" }, { "state": "open" }, { "state": "defaulted" },
    ] } });
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = questions ]; then printf '%s' '{questions}'; else printf '%s' '{}'; fi\n",
        board(&asking, 0)
    );
    activate(&asking, &releases, 'b', &script, &manifest);
    // A release with no board cannot say who is with the person: the project is named, never half-guessed.
    let older = project("older");
    let script = "#!/bin/sh\n[ \"$1\" = questions ] && printf '%s' '{\"data\":{\"questions\":[]}}' && exit 0\nexit 1\n";
    activate(&older, &releases, 'c', script, &manifest);
    // A project that hangs is named within the time bound.
    let hanging = project("hanging");
    activate(
        &hanging,
        &releases,
        'd',
        "#!/bin/sh\nexec sleep 60\n",
        &manifest,
    );
    let inactive = project("inactive");

    let roots = [
        ("own", &own),
        ("real-reader", &real_reader),
        ("asking", &asking),
        ("older", &older),
        ("hanging", &hanging),
        ("inactive", &inactive),
    ];
    let ids: BTreeMap<&str, String> = roots
        .iter()
        .map(|(stem, root)| (*stem, list(&home, &state, stem, root, &variables)))
        .collect();
    let before = tree(&real_reader);

    let own_project = Project {
        id: ids["own"].clone(),
        load: Some(PersonLoad {
            working: 0,
            waiting: 4,
        }),
        place_request: None,
    };
    let started = Instant::now();
    let projects = person::Neighbours {
        own: own_project.clone(),
        main: own.clone(),
        home: Some(home.clone()),
        releases,
        state: state.clone(),
        timeout: Duration::from_secs(10),
    }
    .projects()
    .unwrap();

    assert!(started.elapsed() < Duration::from_secs(45));
    assert_eq!(projects.len(), roots.len(), "{projects:?}");
    assert_eq!(projects[0], own_project, "its own entry is not asked again");
    let load = |stem: &str| projects.iter().find(|p| p.id == ids[stem]).unwrap().load;
    let answer = |working, waiting| Some(PersonLoad { working, waiting });
    assert_eq!(load("real-reader"), answer(2, 0));
    assert_eq!(load("asking"), answer(0, 2));
    assert_eq!(load("older"), None);
    assert_eq!(load("hanging"), None);
    assert_eq!(load("inactive"), None);
    assert_eq!(tree(&real_reader), before, "the read wrote nothing");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_wait_is_met_once_the_item_is_done_and_released_only_when_the_running_release_holds_its_land() {
    let dir = scratch("waits");
    let main = dir.join("main");
    repository(&main);
    let releases = dir.join("releases");
    let before = git(&main, &["rev-parse", "HEAD"]);
    commit(&main, "land lead/plan\n\nnote");
    let after = commit(&main, "later work");

    let wait = |id: &str, item: &str, on: &str, condition| Wait {
        wait: id.into(),
        item: item.into(),
        on: on.into(),
        condition,
    };
    let waits = [
        wait("merged", "i-1", "done", Condition::OnMain),
        wait("open", "i-1", "open", Condition::OnMain),
        wait("released", "i-1", "done", Condition::Released),
        wait("elsewhere", "away", "done", Condition::OnMain),
    ];
    let judged = |release: Option<conditions::Release>| {
        conditions::Trunk {
            done: &|item| item == "done",
            held_elsewhere: &|item| item == "away",
            lands: &|item, branch| item == "done" && branch == "lead/plan",
            release,
            heavy_queues: Vec::new(),
        }
        .judge(&waits)
        .unwrap()
        .met_waits
        .into_iter()
        .collect::<Vec<_>>()
    };
    let release_of = |digit, revision: &str| {
        let manifest = json!({ "sourceRevision": revision });
        activate(&main, &releases, digit, "#!/bin/sh\n", &manifest);
        conditions::Release::of(&main, &releases)
    };

    assert_eq!(judged(release_of('a', &before)), ["merged"]);
    assert_eq!(judged(release_of('b', &after)), ["merged", "released"]);
    // A release built from another repository cannot be measured here.
    assert!(release_of('c', &"0".repeat(40)).is_none());
    assert_eq!(judged(None), ["merged"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_heavy_queues_list_the_gate_in_its_order_and_the_land_holding_the_merge_slot() {
    let dir = scratch("heavy");
    let locks = dir.join(".fgos/locks");
    fs::create_dir_all(&locks).unwrap();
    let slot = locks.join("merge-slot--refs%2Fheads%2Fmain.lock");
    // `flock` holds the slot and waits for its child; its command line names a land.
    let mut land = Command::new("flock")
        .arg("--no-fork")
        .arg(&slot)
        .args([
            "sh",
            "-c",
            "echo held; read line",
            "fgos",
            "land",
            "lead/plan",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut held = [0u8; 4];
    std::io::Read::read_exact(land.stdout.as_mut().unwrap(), &mut held).unwrap();

    let gate = ["head:lead-b".to_owned(), "head:lead-a".to_owned()];
    let queues = conditions::heavy_queues(
        "m1",
        &dir,
        &dir.join("state"),
        &gate,
        &|role| match role {
            "head:lead-a" => vec!["i-a".into()],
            _ => vec!["i-b".into(), "i-b2".into()],
        },
        &|branch| vec![format!("item-of-{branch}")],
    );
    drop(land.stdin.take());
    let _ = land.wait();
    let listed: Vec<(&str, Vec<&str>)> = queues
        .iter()
        .map(|q| {
            (
                q.step.as_str(),
                q.items.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            (conditions::RELEASE_GATE, vec!["i-b", "i-a"]),
            (conditions::LAND, vec!["item-of-lead/plan"]),
        ]
    );
    let _ = fs::remove_dir_all(&dir);
}
