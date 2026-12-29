//! The previous release's real program against a converted clone, against one taken back, and against what a
//! window ledger would leave it: refs of a family it does not know and a ledger it does not declare. Needs an
//! installed release, so it is ignored by default:
//! `FGOS_PREVIOUS_RELEASE=<release dir> FGOS_PRE_DATABASE_RELEASE=<release dir> cargo test -p fgos-store-open
//! --test previous_release -- --ignored`. `FGOS_PREVIOUS_RELEASE` is the release a rollback returns to today, which
//! reads the database. `FGOS_PRE_DATABASE_RELEASE` is a release whose manifest does not declare `store-database`;
//! the two tests of what such a release does with a converted clone and with one taken back need it.
//! It copies nothing out of that directory and runs only in scratch repositories with their own home and state.
//!
//! What the previous release does with a window ledger's traces:
//! - Journal records of `refs/fgos/window/` writes, unfinished or finished, block and change nothing: it writes,
//!   syncs, lands, drains its own chains, takes its store back and leaves every record and window ref where it was.
//!   The next writes of the newer release finish them. Its status lists the window refs among all `refs/fgos/`.
//! - A ledger recorded `none, <days>` with a fold it has no rule for is pruned by its daily retention into a floor
//!   that holds no state: the rows folded before stay on that disk only, and no other clone can get them. Recorded
//!   `none, forever`, every event is kept.
//! - Over the link it takes and stores events of a ledger it does not declare; nothing of them reaches its shared
//!   event ref, and the ledgers it knows keep exchanging, also after a floor of the unknown one.
mod common;

use common::{host::*, *};
use fgos_git::{
    wal::{self, FileSystem},
    CommitInput, ExpectedTip, GitDriver, HolderAuthority, Identity, Publication, PublicationPort,
    RefFamily, RefMapping, RefName, RemoteGrant, RepoHandle, ResolveRepo,
};
use fgos_holder_lock::port::{acquire, Acquire, Mode, Resource, Wait};
use fgos_message_bus::outbox::Outbox;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    floor::MergeRule,
    ledger::LedgerId,
    ports::ledger::Ledger,
    state::{FoldRule, Row, Rows},
};
use fgos_store_open::{
    open_for_writing, publication_lock, Arrived, Layout, OpenStore, Record, SyncRequest,
    DATABASE_FORM,
};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn host_process() {
    serve();
}

/// The ledger a release writes its backlog rows to.
const ROWS: &str = "project:work-item";

struct Previous {
    bin: PathBuf,
    dir: PathBuf,
}

/// The directory of the release under test.
fn release() -> PathBuf {
    PathBuf::from(
        std::env::var_os("FGOS_PREVIOUS_RELEASE").expect("FGOS_PREVIOUS_RELEASE names the release"),
    )
}

/// The directory of a release that cannot read the database.
fn pre_database_release() -> PathBuf {
    let release = PathBuf::from(
        std::env::var_os("FGOS_PRE_DATABASE_RELEASE")
            .expect("FGOS_PRE_DATABASE_RELEASE names a release from before the database"),
    );
    let manifest = fs::read_to_string(release.join("manifest.json")).unwrap();
    assert!(
        !manifest.contains("store-database"),
        "FGOS_PRE_DATABASE_RELEASE reads the database: {}",
        release.display()
    );
    release
}

/// The home of the world of a clone: the account home its release finds, so the machine's bus, its lock and every
/// file a release keeps for the account are in the world.
fn home_of(dir: &Path) -> PathBuf {
    dir.parent().unwrap().join("home")
}

/// The previous release's program. On Linux it sees everything read-only but the world, and an account file that
/// names the world's home: `HOME` alone does not move what a release keeps under the account.
fn contained(bin: &Path, dir: &Path, binds: &[(&Path, &Path)]) -> Command {
    if !cfg!(target_os = "linux") {
        return Command::new(bin);
    }
    let world = dir.parent().unwrap();
    let accounts = world.join("passwd");
    #[cfg(unix)]
    let uid = std::os::unix::fs::MetadataExt::uid(&fs::metadata(world).unwrap());
    #[cfg(not(unix))]
    let uid = 0;
    let line = format!("t:x:{uid}:{uid}::{}:/bin/sh\n", home_of(dir).display());
    fs::write(&accounts, line).unwrap();
    let mut command = Command::new("bwrap");
    command
        .args(["--die-with-parent", "--ro-bind", "/", "/"])
        .args(["--dev-bind", "/dev", "/dev", "--bind"])
        .args([world, world])
        .arg("--ro-bind")
        .args([accounts.as_path(), Path::new("/etc/passwd")]);
    for (from, to) in binds {
        command.arg("--ro-bind").args([from, to]);
    }
    command.arg(bin);
    command
}

impl Previous {
    /// Runs the previous release in the clone; answers whether it succeeded and all it printed.
    fn run(&self, args: &[&str], stdin: &str) -> (bool, String) {
        self.spawn(contained(&self.bin, &self.dir, &[]), args, stdin)
    }

    /// The same release run as the one the clone activated, which only then takes the store back.
    fn run_activated(&self, args: &[&str]) -> (bool, String) {
        let release = self.bin.parent().unwrap().parent().unwrap();
        let name = release.file_name().unwrap().to_str().unwrap();
        let at = state_of(&self.dir).join("releases").join(name);
        fs::create_dir_all(&at).unwrap();
        let record = self.dir.join(".fgos/installation/activation.json");
        fs::create_dir_all(record.parent().unwrap()).unwrap();
        let digest = name.replace("sha256-", "sha256:");
        let text = serde_json::json!({ "status": "ready", "artifactDigest": digest });
        fs::write(&record, text.to_string()).unwrap();
        let command = contained(&at.join("bin/fgos"), &self.dir, &[(release, &at)]);
        let answered = self.spawn(command, args, "");
        deactivate(&self.dir);
        answered
    }

    fn spawn(&self, mut command: Command, args: &[&str], stdin: &str) -> (bool, String) {
        let home = home_of(&self.dir);
        fs::create_dir_all(&home).unwrap();
        let mut child = command
            .args(args)
            .current_dir(&self.dir)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", &home)
            .env("FGOS_STATE_HOME", state_of(&self.dir))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        (
            out.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    }

    fn ok(&self, args: &[&str], stdin: &str) -> String {
        let (ok, text) = self.run(args, stdin);
        assert!(ok, "{args:?}: {text}");
        text
    }

    fn add_row(&self, title: &str) -> (bool, String) {
        let row = serde_json::json!({
            "title": title, "why": "w", "doneWhen": "d", "notes": "n", "area": "a",
        });
        self.run(&["backlog", "add", "--input", "-"], &row.to_string())
    }

    fn claim(&self, id: &str) -> String {
        let at = self.dir.join("plans/discussions").join(id);
        fs::create_dir_all(&at).unwrap();
        fs::write(at.join("DISCUSSION.md"), "x\n").unwrap();
        let target = format!("discussion:{id}");
        self.ok(&["backlog", "claim", &target, "--holder", "shaper"], "")
    }

    /// Every event it reads, as the lines of its export: all at once where the release allows that, else the
    /// ledgers both releases write.
    fn export(&self, name: &str) -> Vec<String> {
        let out = self.dir.parent().unwrap().join(name);
        let (all, _) = self.run(&["events", "export", "--out", out.to_str().unwrap()], "");
        if all {
            return exported(&out);
        }
        let mut lines = self.export_of("project", name);
        lines.extend(self.export_of(ROWS, &format!("{name}-rows")));
        lines.sort();
        lines
    }

    fn export_of(&self, ledger: &str, name: &str) -> Vec<String> {
        let out = self.dir.parent().unwrap().join(name);
        let out_at = out.to_str().unwrap();
        self.ok(
            &["events", "export", "--out", out_at, "--stream", ledger],
            "",
        );
        exported(&out)
    }
}

fn exported(out: &Path) -> Vec<String> {
    let text = fs::read_to_string(out.join("events.jsonl")).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    lines.sort();
    lines
}

/// The store's files and their bytes: the locks, the database's shared-memory index and the previous release's own
/// note of how its last sync went apart, which it writes when the sync fails and which holds no event.
fn store_files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(at: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(at).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "locks") {
                    walk(&path, found);
                }
            } else if path.extension().is_none_or(|e| e != "db-shm")
                && path.file_name().is_none_or(|n| n != "sync.json")
            {
                found.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(&Layout::new(&dir.join(".git")).unwrap().root, &mut found);
    found
}

fn record(dir: &Path) -> Record {
    Record::read(&Layout::new(&dir.join(".git")).unwrap())
        .unwrap()
        .unwrap()
}

#[test]
#[ignore = "needs FGOS_PRE_DATABASE_RELEASE, a release from before the database"]
fn the_previous_release_is_refused_after_conversion_and_works_again_after_the_way_back() {
    let release = pre_database_release();
    let world = World::new();
    let dir = world.clone("a", "machine-a");
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "base"]);
    let old = Previous {
        bin: release.join("bin/fgos"),
        dir: dir.clone(),
    };
    for private in ["state", "home"] {
        let path = world.root.join(private);
        fs::create_dir_all(&path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    old.ok(&["init"], "");
    old.ok(&["doctor", "--fix"], "");
    assert!(old.add_row("alpha apples ripen early").0);
    old.ok(&["events", "sync"], "");
    assert!(old.add_row("bravo bridges need paint").0);
    let before = old.export("export-before");
    assert!(!before.is_empty());

    convert_clone(&dir);
    // The activation names this test program; the previous release is run as itself.
    deactivate(&dir);
    assert_eq!(record(&dir).v, DATABASE_FORM);
    let converted = store_files(&dir);
    let refs = git(&world.remote, &["for-each-ref"]);
    let out = world.root.join("refused-export");
    for (what, (ok, text)) in [
        ("append", old.add_row("charlie chairs are stacked")),
        (
            "read",
            old.run(&["events", "export", "--out", out.to_str().unwrap()], ""),
        ),
        ("sync", old.run(&["events", "sync"], "")),
    ] {
        assert!(!ok, "{what} was not refused: {text}");
        println!("after conversion, {what}: {}", text.trim());
    }
    let (_, doctor) = old.run(&["doctor", "--fix"], "");
    println!(
        "after conversion, doctor --fix answered {} bytes",
        doctor.len()
    );
    let now = store_files(&dir);
    let changed: std::collections::BTreeSet<&PathBuf> = now
        .keys()
        .chain(converted.keys())
        .filter(|path| now.get(*path) != converted.get(*path))
        .collect();
    assert!(
        changed.is_empty(),
        "the store changed: {changed:?}\n{doctor}"
    );
    assert_eq!(git(&world.remote, &["for-each-ref"]), refs);

    append(&mut write_to(&dir), "written-to-the-database");
    // An event of a peer that came only over the link: its clone never syncs.
    let mut peer = write_to(&world.clone("p", "machine-p"));
    append(&mut peer, "came-only-over-the-link");
    let only = events(&mut peer).pop().unwrap();
    write_to(&dir).receive(&[only]).unwrap();
    // The converted clone syncs before it goes back, so the older release's sync record was written by both releases.
    write_to(&dir)
        .sync(SyncRequest {
            remote: "origin",
            no_push: false,
            opportunistic: false,
        })
        .unwrap();
    revert_clone(&dir);
    deactivate(&dir);
    assert_eq!(record(&dir).v, 1);

    let back = old.export("export-back");
    for line in &before {
        assert!(back.contains(line), "lost: {line}");
    }
    assert!(back.iter().any(|l| l.contains("written-to-the-database")));
    assert!(back.iter().any(|l| l.contains("came-only-over-the-link")));
    assert_eq!(back.len(), before.len() + 2);
    let (ok, text) = old.add_row("delta dykes hold water");
    assert!(ok, "{text}");
    fs::write(dir.join("carried"), "x\n").unwrap();
    git(&dir, &["add", "carried"]);
    git(&dir, &["commit", "-q", "-m", "carried"]);
    git(&dir, &["push", "-q", "origin", "HEAD"]);
    old.ok(&["events", "sync"], "");
    old.ok(&["doctor", "--fix"], "");
    old.claim("ds-after");
    assert!(old.add_row("echo engines start cold").0);
    old.ok(&["events", "sync"], "");
    let end = old.export("export-end");
    for line in &back {
        assert!(end.contains(line), "lost: {line}");
    }
    assert!(end.len() > back.len());
}

/// What the older release reads once a clone closed its id and wrote events again: one copy while it counts as an
/// active machine, and two once the line is published, which is why the line waits.
#[cfg(unix)]
#[test]
#[ignore = "needs FGOS_PRE_DATABASE_RELEASE, a release from before the database"]
fn the_previous_release_reads_a_rewritten_event_once_while_it_is_active_and_twice_if_published() {
    use std::os::unix::fs::PermissionsExt;
    let release = pre_database_release();
    let world = World::new();
    let older_dir = world.clone("b", "machine-b");
    git(&older_dir, &["commit", "-q", "--allow-empty", "-m", "base"]);
    for private in ["state", "home"] {
        let path = world.root.join(private);
        fs::create_dir_all(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let old = Previous {
        bin: release.join("bin/fgos"),
        dir: older_dir,
    };
    old.ok(&["init"], "");
    old.ok(&["doctor", "--fix"], "");
    assert!(old.add_row("alpha apples ripen early").0);
    old.ok(&["events", "sync"], "");

    let dir = world.clone("a", "machine-a");
    let kept = world.root.join("kept");
    let publish = |store: &mut OpenStore| {
        let request = SyncRequest {
            remote: "origin",
            no_push: false,
            opportunistic: false,
        };
        store.sync(request).unwrap();
    };
    let mut store = write_to(&dir);
    append(&mut store, "one");
    publish(&mut store);
    drop(store);
    let repository = dir.join(format!(".{}", "git"));
    copy_over(&repository, &kept);
    let mut store = write_to(&dir);
    append(&mut store, "original-only-on-the-link");
    let held_elsewhere = store
        .ledger(LEDGER)
        .unwrap()
        .read(&Default::default())
        .unwrap()
        .events;
    drop(store);
    copy_over(&kept, &repository);
    let mut store = write_to(&dir);
    append(&mut store, "written-after-the-restore");
    publish(&mut store);
    store.receive(&held_elsewhere).unwrap();
    publish(&mut store);

    let copies = |name: &str| {
        old.ok(&["events", "sync"], "");
        old.export(name)
            .iter()
            .filter(|line| line.contains("written-after-the-restore"))
            .count()
    };
    assert_eq!(copies("while-held-back"), 1);

    // Had the older release been taken for one that reads closings, the line would have left.
    let numbers = Arrived {
        from: "machine-b".to_owned(),
        clone: None,
        body: serde_json::json!({"kind": "numbers", "ledgers": {}}),
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    store.deliver(&[numbers], now).unwrap();
    publish(&mut store);
    assert_eq!(copies("published"), 2);
}

fn copy_over(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    let copied = Command::new("cp")
        .arg("-af")
        .args([&from.join("."), &to.to_path_buf()])
        .status()
        .unwrap();
    assert!(copied.success());
}

/// Refs of short-lived ledger periods, a family no release so far declares.
const WINDOW_REF: &str = "refs/fgos/window/sample.100.machine-a";
const WINDOW_MIRROR: &str = "refs/fgos/remotes/origin/window/sample.100.machine-a";
const WINDOW: &[RefFamily] = &[RefFamily {
    published: true,
    remote: true,
    local_delete: true,
    remote_delete: true,
    ..RefFamily::local("refs/fgos/window/", "event-seal")
}];

const WINDOW_ACTION: &str = "FGOS_TEST_WINDOW_ACTION";
const WINDOW_DIR: &str = "FGOS_TEST_WINDOW_DIR";
const WINDOW_STOP: &str = "FGOS_TEST_WINDOW_STOP";

/// Ends the process at the named step of the journal, as a kill there would.
struct DieAt(String);
impl FileSystem for DieAt {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == self.0 {
            std::process::abort();
        }
        Ok(())
    }
}

fn repository(dir: &Path) -> (GitDriver, RepoHandle) {
    let driver = GitDriver::new(&state_of(dir))
        .unwrap()
        .with_ref_families(WINDOW);
    let ResolveRepo::Repository(repo) = driver.resolve_repo(dir, dir).unwrap() else {
        panic!("a clone is a repository")
    };
    (driver, repo)
}

/// One write of the window ref, journalled as every ref write is.
fn window_write(dir: &Path, action: &str, stop: &str) {
    let (driver, repo) = repository(dir);
    let reference = RefName::parse(WINDOW_REF).unwrap();
    let grant = RemoteGrant {
        name: "origin".into(),
        pinned_url: git(dir, &["remote", "get-url", "origin"]),
    };
    let tip = || match driver.resolve_commit_ref(&repo, WINDOW_REF).unwrap() {
        Some(oid) => ExpectedTip::Oid(oid),
        None => ExpectedTip::Absent,
    };
    let id = format!("window-{action}-{}", std::process::id());
    if action == "sync" {
        publish(&mut recent(dir, None));
        return;
    }
    if action == "delete" {
        let ExpectedTip::Oid(expected) = tip() else {
            panic!("a ref to delete")
        };
        driver
            .delete_leased_ref(&repo, vec![], &grant, &reference, &expected, "window", &id)
            .unwrap();
        return;
    }
    if action == "fetch" {
        let mapping = RefMapping {
            source: reference,
            destination: RefName::parse(WINDOW_MIRROR).unwrap(),
        };
        let stop = DieAt(stop.to_owned());
        driver
            .transfer_refs(
                &repo,
                vec![],
                &grant,
                &[mapping],
                "window",
                &id,
                false,
                &stop,
            )
            .unwrap();
        return;
    }
    let lock = publication_lock(repo.common_dir());
    fs::create_dir_all(lock.path.parent().unwrap()).unwrap();
    let Acquire::Acquired(mut handle) = acquire(&lock, Mode::Ex, Wait::Ms(30_000), 2_000) else {
        panic!("the lock is free")
    };
    let authority = HolderAuthority::new(
        &repo,
        &mut handle,
        &lock.path,
        WINDOW,
        reference.clone(),
        "window",
    )
    .unwrap();
    let port = PublicationPort::with_filesystem(&driver, authority, DieAt(stop.to_owned()))
        .with_remote(grant);
    // As the event adapter does before it publishes: what an earlier writer left is closed first.
    port.recover_own_transfers(&repo).unwrap();
    port.recover_publications(&repo).unwrap();
    if action == "push" {
        port.push_refs(&repo, "origin", &[(reference.clone(), reference)])
            .unwrap();
        return;
    }
    let who = || Identity {
        name: "a".into(),
        email: "a@b".into(),
    };
    let next = port
        .write_commit(
            &repo,
            &CommitInput {
                tree: port.write_tree(&repo, &[]).unwrap(),
                parents: vec![],
                author: who(),
                committer: who(),
                author_date: "1 +0000".into(),
                committer_date: "1 +0000".into(),
                message: id.clone().into_bytes(),
            },
        )
        .unwrap();
    port.compare_and_swap(&repo, &reference, &tip(), &ExpectedTip::Oid(next), &id)
        .unwrap();
}

/// The process that writes a window ref, so that it can die in the middle of it.
#[test]
fn window_process() {
    let Ok(action) = std::env::var(WINDOW_ACTION) else {
        return;
    };
    let dir = PathBuf::from(std::env::var_os(WINDOW_DIR).unwrap());
    window_write(&dir, &action, &std::env::var(WINDOW_STOP).unwrap());
}

/// The process of one window write.
fn writer_of(dir: &Path, action: &str, stop: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "window_process",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(WINDOW_ACTION, action)
        .env(WINDOW_DIR, dir)
        .env(WINDOW_STOP, stop)
        .env("FGOS_STATE_HOME", state_of(dir))
        .env(BORROW_HELPER, borrow_helper());
    command
}

/// Runs one window write in its own process, which ends at `stop` when it names a step of the journal.
fn window(dir: &Path, action: &str, stop: &str) {
    let out = writer_of(dir, action, stop).output().unwrap();
    #[cfg(unix)]
    let killed = std::os::unix::process::ExitStatusExt::signal(&out.status).is_some();
    #[cfg(not(unix))]
    let killed = !out.status.success();
    assert!(
        if stop.is_empty() {
            out.status.success()
        } else {
            killed
        },
        "{action} at {stop:?}: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Every process below `pid`, from the process table.
#[cfg(target_os = "linux")]
fn below(pid: u32) -> Vec<u32> {
    let parents: Vec<(u32, u32)> = fs::read_dir("/proc")
        .unwrap()
        .filter_map(|entry| {
            let id: u32 = entry.ok()?.file_name().to_str()?.parse().ok()?;
            let stat = fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
            let parent = stat.rsplit_once(')')?.1.split_whitespace().nth(1)?;
            Some((id, parent.parse().ok()?))
        })
        .collect();
    let mut found = vec![pid];
    let mut at = 0;
    while at < found.len() {
        let of = found[at];
        found.extend(parents.iter().filter(|p| p.1 == of).map(|p| p.0));
        at += 1;
    }
    found.split_off(1)
}

/// Kills a window push while the origin has not taken it: the origin waits for a ref lock the test holds, and the
/// writer and its Git children are killed while they wait for the origin.
#[cfg(target_os = "linux")]
fn kill_during_push(world: &World, dir: &Path, action: &str, reference: &str) {
    git(&world.remote, &["config", "core.filesRefLockTimeout", "-1"]);
    let held = world.remote.join(format!("{reference}.lock"));
    fs::create_dir_all(held.parent().unwrap()).unwrap();
    fs::write(&held, "").unwrap();
    let mut child = writer_of(dir, action, "")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let started = SystemTime::now();
    let waiting = || {
        below(child.id()).into_iter().any(|id| {
            fs::read(format!("/proc/{id}/cmdline"))
                .is_ok_and(|c| String::from_utf8_lossy(&c).contains("receive-pack"))
        })
    };
    while !waiting() {
        assert!(started.elapsed().unwrap().as_secs() < 60, "no push began");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    let children = below(child.id());
    child.kill().unwrap();
    for id in children {
        // SAFETY: a signal to a process this test started.
        unsafe { libc::kill(id as libc::pid_t, libc::SIGKILL) };
    }
    child.wait().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(300));
    fs::remove_file(held).unwrap();
}

/// The journal chains of window refs: the operation and whether it has an outcome.
fn window_records(dir: &Path) -> Vec<(String, bool)> {
    let (_, repo) = repository(dir);
    let mut records: Vec<(String, bool)> = wal::Wal::open(&repo)
        .unwrap()
        .retained(1_000)
        .unwrap()
        .into_iter()
        .filter(|chain| chain.intent().resource_set[0].contains("/window/"))
        .map(|chain| (chain.last().operation_id.clone(), chain.outcome().is_some()))
        .collect();
    records.sort();
    records
}

/// A clone of the world with the private directories a release asks for.
#[cfg(unix)]
fn bare_clone(world: &World, name: &str, machine: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let dir = world.clone(name, machine);
    git(&dir, &["config", "user.name", "t"]);
    git(&dir, &["config", "user.email", "t@t"]);
    for private in ["state", "home"] {
        let path = world.root.join(private);
        fs::create_dir_all(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    dir
}

/// The previous release set up in `dir`, its first write published.
fn older_in(dir: PathBuf) -> Previous {
    let old = Previous {
        bin: release().join("bin/fgos"),
        dir,
    };
    old.ok(&["init"], "");
    old.ok(&["doctor", "--fix"], "");
    assert!(old.add_row("alpha apples ripen early").0);
    old.ok(&["events", "sync"], "");
    old
}

/// A clone the previous release set up and works in.
#[cfg(unix)]
fn older_clone(world: &World, name: &str, machine: &str) -> Previous {
    older_in(bare_clone(world, name, machine))
}

/// Gives the clone a trunk on the origin and a branch to land on it.
fn with_branch(dir: &Path) {
    git(dir, &["commit", "-q", "--allow-empty", "-m", "base"]);
    git(dir, &["branch", "-M", "main"]);
    git(dir, &["push", "-q", "origin", "main"]);
    git(dir, &["remote", "set-head", "origin", "main"]);
    git(dir, &["checkout", "-q", "-b", "feat"]);
    fs::write(dir.join("landed"), "x\n").unwrap();
    git(dir, &["add", "landed"]);
    git(dir, &["commit", "-q", "-m", "feat"]);
    git(dir, &["checkout", "-q", "main"]);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn the_previous_release_works_beside_every_unfinished_window_record() {
    // The write, and the step it dies at: a step of the journal, or the origin while it waits to take a push.
    for (case, action, stop) in [
        ("after the intent", "swap", "before-pin-cas"),
        ("after the local ref moved", "swap", "after-target-cas"),
        ("finished and not compacted", "swap", ""),
        ("during the push", "push", "origin"),
        ("pushed and not recorded", "push", "after-push"),
        ("during a leased delete", "delete", "origin"),
        ("during a mirror fetch", "fetch", "after-remote-transfer"),
    ] {
        let world = World::new();
        let old = older_clone(&world, "a", "machine-a");
        let dir = old.dir.clone();
        with_branch(&dir);
        if action != "swap" {
            window(&dir, "swap", "");
        }
        if action == "delete" || action == "fetch" {
            window(&dir, "push", "");
        }
        if stop == "origin" {
            kill_during_push(&world, &dir, action, WINDOW_REF);
        } else {
            window(&dir, action, stop);
        }
        let made = window_records(&dir);
        let unfinished = !matches!(case, "finished and not compacted");
        assert_eq!(made.iter().any(|(_, done)| !*done), unfinished, "{case}");
        assert!(!made.is_empty(), "{case}");

        let window_refs = || {
            let all = [
                "for-each-ref",
                "refs/fgos/window",
                "refs/fgos/remotes/origin/window",
            ];
            (git(&dir, &all), git(&world.remote, &all))
        };
        let refs = window_refs();

        old.ok(
            &["backlog", "add", "--input", "-"],
            r#"{"title":"bravo bridges","why":"w","doneWhen":"d","notes":"n","area":"a"}"#,
        );
        old.ok(&["events", "sync"], "");
        old.ok(&["events", "status"], "");
        old.ok(&["doctor"], "");
        let landed = old.ok(&["land", "feat"], "");
        assert!(landed.contains("landed "), "{landed}");
        let drained = old.ok(&["internal", "git", "drain-ref-chains"], "");
        assert!(drained.contains(r#""left":[]"#), "{drained}");
        let (went_back, text) = old.run_activated(&["events", "revert-conversion"]);
        assert!(went_back, "{text}");
        assert!(text.contains(r#""leftChains": []"#), "{text}");

        // None of it finished, dropped or moved anything of the window.
        assert_eq!(window_records(&dir), made, "{case}");
        assert_eq!(window_refs(), refs, "{case}");

        // The next writes of the ref, as the newer release makes them after the upgrade, finish every record.
        for action in ["swap", "push", "fetch", "delete"] {
            window(&dir, action, "");
        }
        assert!(window_records(&dir).iter().all(|(_, done)| *done), "{case}");
    }
}

/// A ledger the previous release does not declare, with a fold it has no rule for.
const WINDOWED: &str = "project:window";
const PRUNED: &str = "project:pruned";
const OLD_TS: &str = "2026-01-02T00:00:00.000Z";

struct Seen(LedgerId);
impl FoldRule for Seen {
    fn ledger(&self) -> &LedgerId {
        &self.0
    }
    fn name(&self) -> &str {
        "seen"
    }
    fn rule_version(&self) -> u32 {
        1
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        rows.put(Row {
            key: event.payload["key"].as_str().unwrap_or_default().to_owned(),
            value: true.into(),
            fields: BTreeMap::new(),
        });
        Ok(())
    }
    fn mergeable(&self) -> Option<&dyn MergeRule> {
        Some(self)
    }
}
impl MergeRule for Seen {
    fn merge(&self, _ours: &mut Row, _theirs: Row) {}
}

/// The newer release's declarations: each ledger of `ledgers` is mergeable, off git and kept as given.
fn windowed(dir: &Path, ledgers: &[(&str, serde_json::Value)], link: Option<PathBuf>) -> OpenStore {
    let mut given = setup(dir);
    given.link = link;
    for (ledger, keep) in ledgers {
        let declared = serde_json::json!({"v": 1, "types": [], "ledgers": [{
            "ledger": ledger, "durable": "none", "state": "mergeable", "keep": keep,
            "folds": [{"name": "seen", "ruleVersion": 1}],
        }]});
        given
            .declarations
            .add_document(&declared.to_string())
            .unwrap();
        let id = LedgerId::parse(ledger).unwrap();
        given.rules.push(Box::new(Seen(id)));
    }
    open_for_writing(dir, given, writer()).unwrap().unwrap()
}

fn note(store: &mut OpenStore, ledger: &str, key: &str) {
    let event = input_at(key, OLD_TS);
    store.ledger(ledger).unwrap().append(&[event]).unwrap();
}

/// The events of `ledger` still held, and the keys its kept state holds.
fn held_of(store: &mut OpenStore, ledger: &str) -> (usize, Vec<String>) {
    let mut opened = store.ledger(ledger).unwrap();
    let events = opened.read(&Default::default()).unwrap().events.len();
    let rows = opened.state("seen").unwrap().rows;
    let mut keys: Vec<String> = rows.into_iter().map(|row| row.key).collect();
    keys.sort();
    (events, keys)
}

#[cfg(unix)]
#[test]
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn the_previous_release_loses_a_ledger_recorded_for_days_and_keeps_one_recorded_for_ever() {
    for keep in [serde_json::json!(1), serde_json::json!("forever")] {
        let world = World::new();
        // The newer release writes first: the previous one runs retention once a day, and its first run here is the
        // one after the rollback.
        let dir = bare_clone(&world, "a", "machine-a");
        let declared = [(WINDOWED, keep.clone()), (PRUNED, serde_json::json!(1))];
        let declared = if keep == 1 {
            &declared[..1]
        } else {
            &declared[..]
        };
        let mut store = windowed(&dir, declared, None);
        for key in ["one", "three", "two"] {
            note(&mut store, WINDOWED, key);
        }
        if keep != 1 {
            note(&mut store, PRUNED, "control");
        }
        drop(store);
        let old = older_in(dir);

        // Retention runs at the end of an ordinary command of the release.
        for title in ["bravo bridges need paint", "charlie chairs are stacked"] {
            let (ok, text) = old.add_row(title);
            assert!(ok, "{text}");
        }
        old.ok(&["events", "sync"], "");

        // Back on the newer release, with the link up to a newer clone that holds nothing yet.
        let (bus, _accepting) = accepting_bus(&world);
        let mut store = windowed(&old.dir, declared, Some(bus.clone()));
        let keys = ["one", "three", "two"].map(String::from).to_vec();
        let held = held_of(&mut store, WINDOWED);
        let peer_dir = world.clone("n", "machine-n");
        let mut peer = windowed(&peer_dir, declared, Some(bus));
        between(&mut store, &old.dir, &mut peer, &peer_dir);
        let given = held_of(&mut peer, WINDOWED);
        if keep == 1 {
            // The events are gone. The rows folded before stay on this disk, but the floor that replaced the events
            // holds none of them, so no other clone can ever have them.
            assert_eq!(held, (0, keys));
            assert_eq!(given, (0, Vec::new()));
        } else {
            assert_eq!(held, (3, keys.clone()));
            assert_eq!(given, (3, keys));
            // Retention did run beside it: the ledger recorded for days lost its event.
            assert_eq!(held_of(&mut store, PRUNED).0, 0);
        }
        let refs = git(&world.remote, &["log", "--all", "-p", "--format=%B"]);
        assert!(!refs.contains(WINDOWED), "{refs}");
    }
}

/// Holds the lock a machine's bus holds while it takes items, where a release looks for it under the world's home.
#[cfg(unix)]
fn accepting_bus(world: &World) -> (PathBuf, Acquire) {
    use std::os::unix::fs::PermissionsExt;
    let locks = world.root.join("home/.local/state/fgos/locks");
    fs::create_dir_all(&locks).unwrap();
    for at in locks.ancestors().take_while(|at| *at != world.root) {
        fs::set_permissions(at, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let bus = locks.join("message-bus-open.lock");
    let resource = Resource::new("message-bus-open", &bus);
    let held = acquire(&resource, Mode::Ex, Wait::Try, 0);
    assert!(matches!(held, Acquire::Acquired(_)), "{held:?}");
    (bus, held)
}

/// What one clone of the newer release sent, as it arrives from `machine`.
fn sent_by(dir: &Path, machine: &str) -> Vec<Arrived> {
    let outbox = Outbox::of_checkout(dir);
    outbox
        .list()
        .iter()
        .filter_map(|entry| outbox.take(entry))
        .map(|item| Arrived {
            from: machine.into(),
            clone: item.clone,
            body: item.body,
        })
        .collect()
}

/// Carries what two clones of the newer release send each other until neither has more.
fn between(a: &mut OpenStore, a_dir: &Path, b: &mut OpenStore, b_dir: &Path) {
    let up = |from: &str| Arrived {
        from: from.into(),
        clone: None,
        body: serde_json::json!({"kind": "link", "up": true}),
    };
    b.deliver(&[up("machine-a")], now_ms()).unwrap();
    a.deliver(&[up("machine-n")], now_ms()).unwrap();
    for _ in 0..12 {
        let (to_b, to_a) = (sent_by(a_dir, "machine-a"), sent_by(b_dir, "machine-n"));
        if to_a.is_empty() && to_b.is_empty() {
            break;
        }
        b.deliver(&to_b, now_ms()).unwrap();
        a.deliver(&to_a, now_ms()).unwrap();
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

/// Carries what two clones send each other over the link, until neither has more: the newer side takes it in the
/// test process, the previous release through the command its machine's bus runs. Answers what the newer side
/// refused.
fn exchange(new: &mut OpenStore, new_dir: &Path, old: &Previous) -> Vec<String> {
    let mut refused = Vec::new();
    let mut up = serde_json::json!({
        "v": 1, "id": "up", "channel": "events", "from": "machine-b",
        "createdAtMs": now_ms(), "deadlineMs": now_ms() + 600_000,
        "body": {"kind": "link", "up": true},
    })
    .to_string();
    let hello = Arrived {
        from: "machine-a".into(),
        clone: None,
        body: serde_json::json!({"kind": "link", "up": true}),
    };
    refused.extend(new.deliver(&[hello], now_ms()).unwrap());
    for _ in 0..12 {
        let outbox = Outbox::of_checkout(new_dir);
        let mut lines = std::mem::take(&mut up);
        for entry in outbox.list() {
            if let Some(mut item) = outbox.take(&entry) {
                item.from = Some("machine-b".into());
                lines = format!("{lines}\n{}", serde_json::to_string(&item).unwrap());
            }
        }
        if !lines.trim().is_empty() {
            let dir = old.dir.to_str().unwrap();
            let args = [
                "internal",
                "message-bus",
                "deliver",
                "--channel",
                "events",
                "--dir",
                dir,
            ];
            let answered = old.ok(&args, &format!("{lines}\n"));
            assert!(!answered.contains("not-ready"), "{answered}");
        }
        let outbox = Outbox::of_checkout(&old.dir);
        let arrived: Vec<Arrived> = outbox
            .list()
            .iter()
            .filter_map(|entry| outbox.take(entry))
            .map(|item| Arrived {
                from: "machine-a".into(),
                clone: item.clone,
                body: item.body,
            })
            .collect();
        if arrived.is_empty() && lines.trim().is_empty() {
            break;
        }
        refused.extend(new.deliver(&arrived, now_ms()).unwrap());
    }
    refused
}

#[cfg(unix)]
#[test]
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn the_previous_release_still_exchanges_its_ledgers_over_the_link_with_a_clone_holding_an_unknown_one(
) {
    let world = World::new();
    let old = older_clone(&world, "a", "machine-a");
    let (bus, _accepting) = accepting_bus(&world);

    // The newer clone: rows of the ledger both releases know, written by the previous release without a sync, then
    // events of the ledger only the newer one declares.
    let newer = world.clone("b", "machine-b");
    let writes = Previous {
        bin: release().join("bin/fgos"),
        dir: newer.clone(),
    };
    writes.ok(&["init"], "");
    writes.ok(&["doctor", "--fix"], "");
    assert!(writes.add_row("delta dykes hold water").0);
    let declared = [(WINDOWED, serde_json::json!(1))];
    let mut store = windowed(&newer, &declared, Some(bus.clone()));
    note(&mut store, WINDOWED, "one");
    note(&mut store, WINDOWED, "two");
    let shared = |store: &mut OpenStore| {
        let ledger = store.ledger(ROWS).unwrap();
        let events = ledger.read(&Default::default()).unwrap().events;
        serde_json::to_string(&events).unwrap()
    };

    let taken = |refused: Vec<String>| {
        assert!(refused.is_empty(), "{refused:?}");
    };
    taken(exchange(&mut store, &newer, &old));
    // The release refuses nothing: it stores the events of the ledger it does not declare.
    assert_eq!(old.export_of(WINDOWED, "link-unknown").len(), 2);
    let exported = old.export("link-export").join("\n");
    assert!(exported.contains("delta dykes"), "{exported}");
    assert!(shared(&mut store).contains("alpha apples"));

    // A floor of the unknown ledger, and a peer of the previous release that has none of its events.
    // Two days on: the releases' own commands above ran today's retention.
    store.retain_at(now_ms() / 1000 + 2 * 24 * 60 * 60).unwrap();
    assert_eq!(held_of(&mut store, WINDOWED).0, 0);
    let late = older_clone(&world, "c", "machine-c");
    assert!(old.add_row("echo engines start cold").0);
    for peer in [&old, &late] {
        taken(exchange(&mut store, &newer, peer));
    }
    // A peer that joins after the floor takes it, and holds no event of that ledger.
    assert!(late.export_of(WINDOWED, "late-unknown").is_empty());
    assert!(shared(&mut store).contains("echo engines"));
    let exported = late.export("late-export").join("\n");
    assert!(exported.contains("delta dykes"), "{exported}");
    // What a release wrote after it took the newer clone's rows names them, so those are published first.
    let request = SyncRequest {
        remote: "origin",
        no_push: false,
        opportunistic: false,
    };
    store.sync(request).unwrap();
    for clone in [&old, &late] {
        clone.ok(&["events", "sync"], "");
    }
    let shared_refs = git(&world.remote, &["log", "--all", "-p", "--format=%B"]);
    assert!(!shared_refs.contains(WINDOWED), "{shared_refs}");
}

/// The newer release with [`WINDOWED`] as the window ledger it is, and [`PRUNED`], recorded for a day, which shows
/// that a release's retention ran.
fn recent(dir: &Path, link: Option<PathBuf>) -> OpenStore {
    let mut given = setup(dir);
    given.link = link;
    for ledger in [
        serde_json::json!({"ledger": WINDOWED, "durable": "git-window", "keep": 1}),
        serde_json::json!({"ledger": PRUNED, "durable": "none", "keep": 1}),
    ] {
        let mut ledger = ledger;
        ledger["state"] = "mergeable".into();
        ledger["folds"] = serde_json::json!([{"name": "seen", "ruleVersion": 1}]);
        let id = LedgerId::parse(ledger["ledger"].as_str().unwrap()).unwrap();
        let declared = serde_json::json!({"v": 1, "types": [], "ledgers": [ledger]});
        given
            .declarations
            .add_document(&declared.to_string())
            .unwrap();
        given.rules.push(Box::new(Seen(id)));
    }
    open_for_writing(dir, given, writer()).unwrap().unwrap()
}

fn publish(store: &mut OpenStore) {
    let request = SyncRequest {
        remote: "origin",
        no_push: false,
        opportunistic: false,
    };
    store.sync(request).unwrap();
}

/// All that was ever written to the event refs of the origin.
fn on_event_refs(world: &World) -> String {
    git(
        &world.remote,
        &["log", "--glob=refs/fgos/events/", "-p", "--format=%B"],
    )
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn a_window_ledger_loses_nothing_over_a_rollback_after_a_killed_push_and_stays_off_the_event_refs()
{
    let world = World::new();
    let dir = bare_clone(&world, "a", "machine-a");
    let mut store = recent(&dir, None);
    note(&mut store, WINDOWED, "one");
    note(&mut store, PRUNED, "control");
    publish(&mut store);
    let reference = git(
        &world.remote,
        &["for-each-ref", "--format=%(refname)", "refs/fgos/window/"],
    );
    note(&mut store, WINDOWED, "two");
    drop(store);
    let pushed = git(&world.remote, &["rev-parse", &reference]);
    kill_during_push(&world, &dir, "sync", &reference);
    assert_eq!(git(&world.remote, &["rev-parse", &reference]), pushed);

    // Rolled back: the previous release writes, syncs and runs its retention.
    let old = older_in(dir);
    for title in ["bravo bridges need paint", "charlie chairs are stacked"] {
        let (ok, text) = old.add_row(title);
        assert!(ok, "{text}");
    }
    old.ok(&["events", "sync"], "");

    // Upgraded again.
    let mut store = recent(&old.dir, None);
    let keys = ["one", "two"].map(String::from).to_vec();
    assert_eq!(held_of(&mut store, PRUNED).0, 0, "its retention ran");
    assert_eq!(held_of(&mut store, WINDOWED), (2, keys.clone()));
    publish(&mut store);
    let ledger = LedgerId::parse(WINDOWED).unwrap();
    assert!(store
        .store()
        .window_unpublished(&ledger)
        .unwrap()
        .is_empty());
    let new = world.clone("n", "machine-n");
    let mut new = recent(&new, None);
    publish(&mut new);
    assert_eq!(held_of(&mut new, WINDOWED).1, keys);
    let shared = on_event_refs(&world);
    assert!(shared.contains("alpha apples"));
    assert!(!shared.contains(WINDOWED), "{shared}");
}

#[cfg(unix)]
#[test]
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn what_the_previous_release_takes_of_a_window_ledger_over_the_link_stays_off_its_event_ref() {
    let world = World::new();
    let old = older_clone(&world, "a", "machine-a");
    let (bus, _accepting) = accepting_bus(&world);
    let newer = world.clone("b", "machine-b");
    let mut store = recent(&newer, Some(bus));
    note(&mut store, WINDOWED, "one");
    note(&mut store, WINDOWED, "two");
    let refused = exchange(&mut store, &newer, &old);
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(old.export_of(WINDOWED, "link-window").len(), 2);

    assert!(old.add_row("bravo bridges need paint").0);
    old.ok(&["events", "sync"], "");
    publish(&mut store);
    let shared = on_event_refs(&world);
    assert!(shared.contains("bravo bridges"));
    assert!(!shared.contains(WINDOWED), "{shared}");
}
