//! The owner's holds on a real clone: a hold placed after an item was listed stops its start, only a person or the
//! secretary places one, a start by hand is refused to any other agent, a hold with no end is recalled to the owner,
//! and the write into another project is that project's own `fgos` given a hold or a release and nothing else. The
//! discovery worker is a script; no head session is started.
#![cfg(target_os = "linux")]

#[path = "support/account_home.rs"]
mod account_home;
#[allow(dead_code)]
#[path = "support/allocation_ledger.rs"]
mod allocation_ledger;
#[path = "../src/wiring/allocator/relay.rs"]
mod relay;
#[path = "support/two_machines.rs"]
mod two_machines;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Output;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fgos_store_core::ports::ledger::{Decision, EventInput, Ledger as _};
use serde_json::{json, Value};
use two_machines::{data, git, repo_root, said, Machine, World};

/// Makes the session named after `persona` on `machine` a live head of it.
fn head(machine: &Machine, persona: &str) {
    let pid = std::process::id();
    let start_time = fgos_process::facts::identity_of(fgos_process::ProcId(pid))
        .unwrap()
        .start_time;
    fgos_identity::directory::register_writer(
        &machine.state,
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
}

/// What makes a command of `machine` run as the head of `persona`.
fn session(persona: &str) -> [(&'static str, String); 2] {
    [
        ("FGOS_SESSION_ID", persona.to_owned()),
        ("FGOS_HEAD_PERSONA", persona.to_owned()),
    ]
}

/// Runs `args` on `machine` as the head of `persona`.
fn by(machine: &Machine, persona: &str, args: &[&str]) -> Output {
    head(machine, persona);
    machine
        .command(args)
        .envs(session(persona))
        .output()
        .unwrap()
}

/// Gives the clone the project id the board counts the person by.
fn init(machine: &Machine) {
    data(&machine.run(&["identity", "project", "--init", "--json"]));
}

/// Has the secretary place a hold, and answers its name.
fn hold(machine: &Machine, scope: &[&str]) -> String {
    let mut args = vec!["supervisor", "hold"];
    args.extend(scope);
    args.extend(["--reason", "quiet night", "--json"]);
    let answer = data(&by(machine, "secretary", &args));
    answer["hold"].as_str().unwrap().to_owned()
}

fn holds(machine: &Machine) -> Value {
    data(&machine.run(&["supervisor", "board", "--json"]))["holds"].clone()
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
fn a_hold_that_arrives_after_an_item_was_listed_stops_its_start_until_it_is_released() {
    let world = World::new("hold-listed");
    let (a, b) = (&world.a, &world.b);
    for machine in [a, b] {
        install_coding_routes(&machine.root);
        machine.watch();
        machine.map_events();
    }
    a.knows(b, &b.id);
    b.knows(a, &a.id);
    // A keeper run starts what it lists for its own machine, so the row is listed for the other one: `a` takes the
    // seat and lists it for `b`, which has run nothing yet.
    a.keep();
    data(&b.run(&["presence", "heartbeat", "--json"]));
    data(&a.run(&[
        "backlog",
        "set",
        &world.item,
        "--ceiling",
        "execute",
        "--host",
        &b.id,
        "--json",
    ]));
    a.keep();
    let exchange = || {
        for machine in [a, b, a, b] {
            data(&machine.run(&["store", "sync", "--json"]));
        }
    };
    exchange();
    let row = || data(&b.run(&["supervisor", "board", "--json"]))["rows"][0].clone();
    assert_eq!(row()["status"], "next", "{}", row());
    assert_eq!(row()["machine"], b.id.as_str(), "{}", row());

    let id = hold(b, &["--item", &world.item]);
    b.keep();
    // A discovery's claim is taken before its start is recorded, in the run itself.
    assert_eq!(world.claim_ref(&world.item), None, "{}", row());
    assert_eq!(b.started(), 0, "{}", row());
    // The seat's next run takes the listed entry back and says what keeps the row.
    exchange();
    a.keep();
    let decided = data(&a.run(&["supervisor", "board", "--json"]))["rows"][0].clone();
    assert_eq!(decided["heldBy"], id.as_str(), "{decided}");
    let placed = holds(b)[0].clone();
    assert_eq!(placed["reason"], "quiet night", "{placed}");
    let by_whom = placed["by"].as_str().unwrap();
    assert!(by_whom.starts_with("secretary "), "{placed}");
    assert!(placed["since"].is_string(), "{placed}");

    let release = ["supervisor", "release-hold", &id, "--json"];
    data(&by(b, "secretary", &release));
    exchange();
    a.keep();
    exchange();
    b.keep();
    let until = Instant::now() + Duration::from_secs(120);
    while b.started() == 0 {
        assert!(
            Instant::now() < until,
            "nothing started after the release: {}",
            row()
        );
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// A `git` that appends each call's arguments to the log it answers, then runs the real one. Its directory goes
/// first on the `PATH` of the command whose calls are counted.
fn logging_git(machine: &Machine) -> (std::ffi::OsString, std::path::PathBuf) {
    let path = std::env::var_os("PATH").unwrap();
    let real = std::env::split_paths(&path)
        .map(|dir| dir.join("git"))
        .find(|git| git.is_file())
        .unwrap();
    let dir = machine.home.join("logging-git");
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("calls");
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        real.display()
    );
    fgos_process::test_support::install_script(&dir.join("git"), script.as_bytes());
    let dirs = std::iter::once(dir).chain(std::env::split_paths(&path));
    (std::env::join_paths(dirs).unwrap(), log)
}

/// Adds a backlog row on `machine` and answers its id.
fn add_row(machine: &Machine, title: &str) -> String {
    let row = machine.home.join("row.json");
    let fields = json!({ "title": title, "why": "Nobody does it.", "doneWhen": "It is done.",
        "notes": "fixture", "area": "workflow" });
    fs::write(&row, fields.to_string()).unwrap();
    let path = row.to_str().unwrap();
    let added = data(&machine.run(&["backlog", "add", "--input", path, "--json"]));
    added["id"].as_str().unwrap().to_owned()
}

/// Lets the allocator list the row for its discovery.
fn list(machine: &Machine, item: &str) {
    let args = ["backlog", "set", item, "--ceiling", "execute", "--json"];
    data(&machine.run(&args));
}

#[test]
fn under_a_hold_a_keeper_run_reads_origin_no_more_often_for_more_listed_records() {
    let world = World::new("hold-reads");
    let a = &world.a;
    install_coding_routes(&a.root);
    a.watch();
    list(a, &world.item);
    hold(a, &["--all"]);
    let (path, log) = logging_git(a);
    let origin_reads = || {
        fs::write(&log, "").unwrap();
        let mut run = a.command(&["keeper", "run", "--json"]);
        data(&run.env("PATH", &path).output().unwrap());
        let calls = fs::read_to_string(&log).unwrap();
        calls.lines().filter(|l| l.contains("ls-remote")).count()
    };

    // The first run of a project also does its one-time work.
    origin_reads();
    let few = origin_reads();
    for title in ["Paint the wall", "Sweep the floor", "Fix the roof"] {
        list(a, &add_row(a, title));
    }
    let more = origin_reads();
    assert!(few > 0, "the logging git saw no origin read");
    assert_eq!(few, more, "origin is read per record");
    assert_eq!(a.started(), 0);
}

#[test]
fn under_a_hold_the_keeper_still_lets_a_claim_held_only_at_origin_go_on() {
    let world = World::new("hold-origin");
    let a = &world.a;
    install_coding_routes(&a.root);
    a.watch();
    // Origin holds another holder's claim of this row, and the record of this clone does not.
    let claimed = &world.item;
    list(a, claimed);
    let address = format!("discussion:{claimed}");
    let args = [
        "backlog",
        "claim",
        &address,
        "--holder",
        "head:shaper-door",
        "--why",
        "cut off before the record",
        "--json",
    ];
    data(&a.twin(&world.remote).run(&args));
    let unclaimed = add_row(a, "Open the window");
    list(a, &unclaimed);
    let id = hold(a, &["--all"]);

    data(&a.run(&["supervisor", "wake", "--json"]));
    let read = data(&a.run(&["supervisor", "records", "--json"]));
    let decided = |item: &str| {
        let records = read["records"].as_array().unwrap();
        let record = records.iter().find(|r| r.to_string().contains(item));
        let record = record.unwrap_or_else(|| panic!("{item}: {read}"));
        record["decision"]["reason"].clone()
    };
    let held = format!("held-by-hold:{id}");
    assert_eq!(decided(&unclaimed), held.as_str(), "{read}");
    // The claim at origin passed the hold: the item got to the gate after it, which says the item is not listed, as the
    // allocator has not run in this scene. An item the hold stops answers `held-by-hold`, as the other one does.
    assert_eq!(decided(claimed), "held-not-listed", "{read}");
}

#[test]
fn a_lead_places_no_hold_and_neither_does_a_scope_that_is_missing_or_unknown() {
    let world = World::new("hold-refused");
    let a = &world.a;
    init(a);
    let tried = |persona: &str, args: &[&str]| {
        let mut all = vec!["supervisor"];
        all.extend(args);
        let out = by(a, persona, &all);
        assert!(!out.status.success(), "{}", said(&out));
        said(&out)
    };
    let why = tried("lead", &["hold", "--all", "--reason", "x"]);
    assert!(why.contains("hold-not-allowed"), "{why}");
    let why = tried("secretary", &["hold", "--reason", "x"]);
    assert!(why.contains("exactly one scope"), "{why}");
    for scope in [["--item", "p-zzzzzzzzzz"], ["--workflow", "coding/none"]] {
        let why = tried("secretary", &["hold", scope[0], scope[1], "--reason", "x"]);
        assert!(why.contains("hold-name-unknown"), "{why}");
    }
    assert_eq!(holds(a), json!([]));

    hold(a, &["--all"]);
    let why = tried("lead", &["release-hold", "--all"]);
    assert!(why.contains("hold-not-allowed"), "{why}");
    assert_eq!(holds(a).as_array().unwrap().len(), 1);

    // The name of a released hold places nothing again, and the answer must not say it did.
    data(&by(
        a,
        "secretary",
        &["supervisor", "release-hold", "--all", "--json"],
    ));
    let name = hold(a, &["--all", "--id", "h-once"]);
    data(&by(
        a,
        "secretary",
        &["supervisor", "release-hold", &name, "--json"],
    ));
    let again = ["hold", "--all", "--id", "h-once", "--reason", "x"];
    let why = tried("secretary", &again);
    assert!(why.contains("hold-name-taken"), "{why}");
}

#[test]
fn under_a_hold_a_claimed_piece_goes_on_and_a_new_one_starts_only_on_the_owners_word() {
    let world = World::new("hold-hand");
    let a = &world.a;
    let claim = |dir: &str| {
        let holder = "head:shaper-door";
        let args = [
            "internal",
            "claim-head",
            "--discussion",
            dir,
            "--head",
            holder,
            "--json",
        ];
        let out = by(a, "shaper", &args);
        serde_json::from_slice::<Value>(&out.stdout).unwrap_or_else(|_| panic!("{}", said(&out)))
    };
    let (first, second) = ("ds-aaaaaaaaaa-door", "ds-bbbbbbbbbb-wall");
    assert_eq!(claim(first)["claim"], "claimed");
    let id = hold(a, &["--all"]);

    // A restart of the head that holds it.
    assert_eq!(claim(first)["claim"], "ours");
    let refused = claim(second);
    assert_eq!(refused["code"], format!("held-by-hold:{id}"), "{refused}");

    let address = format!("discussion:{second}");
    let args = [
        "backlog",
        "claim",
        &address,
        "--holder",
        "head:shaper-wall",
        "--json",
    ];
    let answer = data(&by(a, "secretary", &args));
    let told = answer["hold"].as_str().unwrap_or_default();
    assert!(told.contains(&format!("release-hold {id}")), "{answer}");
}

#[test]
fn a_hold_with_no_end_reaches_the_owner_as_a_notice_with_its_release_command() {
    let world = World::new("hold-recall");
    let a = &world.a;
    // A hold placed two days ago, as the ledger of this clone holds it.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let since = fgos_identity::text::iso_utc(now.as_secs() - 2 * 86_400 - 60, 0);
    let mut ledger = allocation_ledger::open(&a.root, &a.state);
    let covers = ledger.read(&Default::default()).unwrap().positions;
    ledger
        .append_after(&covers, &mut |_| {
            Ok(Decision::Write(vec![EventInput {
                event_type: "supervision.ledger-hold".into(),
                schema_version: 1,
                payload: allocation_ledger::named(json!({ "step": 1, "hold": "h-old",
                    "scope": { "kind": "all" }, "level": "no-new", "reason": "away", "by": "owner",
                    "since": since })),
                ts: since.clone(),
            }]))
        })
        .unwrap();
    drop(ledger);

    let notices = || -> Vec<Value> {
        let queue = data(&a.run(&["supervisor", "queue", "--json"]));
        queue["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["ref"] == "work:hold-h-old#allocator-hold")
            .cloned()
            .collect()
    };
    data(&a.run(&["scheduler", "pulse", "--json"]));
    a.keep();
    let told = notices();
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["kind"], "owner-notice", "{told:?}");
    let text = told[0]["reason"].as_str().unwrap();
    assert!(
        text.contains("fgos supervisor release-hold h-old"),
        "{text}"
    );
    // The same day again adds nothing.
    data(&a.run(&["scheduler", "pulse", "--json"]));
    a.keep();
    assert_eq!(notices().len(), 1);
}

#[test]
fn a_secretarys_relayed_call_writes_a_hold_or_its_release_in_another_project() {
    let world = World::new("hold-relay");
    let (a, b) = (&world.a, &world.b);
    init(a);
    init(b);
    let base = a.home.parent().unwrap();
    // Project B runs its own activated `fgos`, listed for `fgosd` under a scratch home.
    // Where A's own `fgos` looks too.
    let releases = a.state.join("releases");
    let digest = format!("sha256:{}", "b".repeat(64));
    let release = releases.join(&digest);
    fs::create_dir_all(release.join("bin")).unwrap();
    let script = format!("#!/bin/sh\nexec '{}' \"$@\"\n", env!("CARGO_BIN_EXE_fgos"));
    fgos_process::test_support::install_script(&release.join("bin/fgos"), script.as_bytes());
    fs::write(release.join("manifest.json"), "{}").unwrap();
    fs::create_dir_all(b.root.join(".fgos/installation")).unwrap();
    fs::write(
        b.root.join(".fgos/installation/activation.json"),
        json!({ "status": "ready", "artifactDigest": digest }).to_string(),
    )
    .unwrap();
    let listed = base.join("scratch-home");
    let projects = listed.join(".local/state/fgos/fgosd/projects");
    fs::create_dir_all(&projects).unwrap();
    // The relayed call carries the caller's session; here it is laid into the project's listed variables.
    let relayed = |persona: &str| {
        head(b, persona);
        let variables: BTreeMap<String, String> = b
            .command(&[])
            .get_envs()
            .filter_map(|(k, v)| Some((k.to_str()?.to_owned(), v?.to_str()?.to_owned())))
            .chain(session(persona).map(|(k, v)| (k.to_owned(), v)))
            .collect();
        fs::write(
            projects.join("b.json"),
            json!({ "v": 1, "directory": b.root, "env": variables }).to_string(),
        )
        .unwrap();
    };
    let send = |sent: relay::Sent, flags: &[&str]| {
        let flags: Vec<String> = flags.iter().map(|f| (*f).to_owned()).collect();
        let timeout = relay::WRITE_TIMEOUT;
        relay::write_elsewhere(&listed, &releases, &a.root, sent, &flags, timeout)
    };
    let placing = ["--all", "--reason", "everywhere", "--id", "h-both"];

    relayed("lead");
    let written = send(relay::Sent::Hold, &placing);
    let why = written[0].why.as_deref().unwrap_or_default();
    assert!(why.contains("hold-not-allowed"), "{written:?}");
    assert_eq!(holds(b), json!([]));

    relayed("secretary");
    let written = send(relay::Sent::Hold, &placing);
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(written[0].why, None, "{written:?}");
    assert_eq!(holds(b)[0]["hold"], "h-both");
    assert_eq!(holds(a), json!([]), "the sender's own is not this write");

    let written = send(relay::Sent::Release, &["h-both"]);
    assert_eq!(written[0].why, None, "{written:?}");
    assert_eq!(holds(b), json!([]));

    // The same through the CLI. It reads the account home to find the other projects, so its process is given the
    // scratch one, and proves that with a release of no hold before anything is written.
    let cli = |args: &[&str]| {
        head(a, "secretary");
        let mut command = a.command(args);
        command
            .envs(session("secretary"))
            .env("LD_PRELOAD", account_home::shim())
            .env(account_home::VARIABLE, &listed);
        data(&command.output().unwrap())
    };
    let reached = |answer: &Value| -> Vec<Value> {
        let projects = answer["projects"].as_array().unwrap();
        projects.iter().map(|p| p["directory"].clone()).collect()
    };
    let only_b = vec![json!(b.root.canonicalize().unwrap())];
    let probe = [
        "supervisor",
        "release-hold",
        "h-none",
        "--every-project",
        "--json",
    ];
    assert_eq!(reached(&cli(&probe)), only_b);

    let placed = cli(&[
        "supervisor",
        "hold",
        "--all",
        "--reason",
        "everywhere",
        "--id",
        "h-cli",
        "--every-project",
        "--json",
    ]);
    assert_eq!(reached(&placed), only_b, "{placed}");
    assert_eq!(placed["projects"][0]["written"], true, "{placed}");
    assert_eq!(holds(a)[0]["hold"], "h-cli");
    assert_eq!(holds(b)[0]["hold"], "h-cli");

    let released = cli(&[
        "supervisor",
        "release-hold",
        "h-cli",
        "--every-project",
        "--json",
    ]);
    assert_eq!(released["projects"][0]["written"], true, "{released}");
    assert_eq!(holds(a), json!([]));
    assert_eq!(holds(b), json!([]));
}
