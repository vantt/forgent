//! The previous release's real program against a converted clone and against one taken back. Needs an installed
//! release, so it is ignored by default:
//! `FGOS_PREVIOUS_RELEASE=<release dir> cargo test -p fgos-store-open --test previous_release -- --ignored`.
//! It copies nothing out of that directory and runs only in scratch repositories with their own home and state.
mod common;

use common::{host::*, *};
use fgos_store_core::ports::ledger::Ledger;
use fgos_store_open::{Arrived, Layout, OpenStore, Record, SyncRequest, DATABASE_FORM};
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

struct Previous {
    bin: PathBuf,
    dir: PathBuf,
}

impl Previous {
    /// Runs the previous release in the clone; answers whether it succeeded and all it printed.
    fn run(&self, args: &[&str], stdin: &str) -> (bool, String) {
        let home = self.dir.parent().unwrap().join("home");
        fs::create_dir_all(&home).unwrap();
        let mut child = Command::new(&self.bin)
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

    /// Every event it reads, as the lines of its export.
    fn export(&self, name: &str) -> Vec<String> {
        let out = self.dir.parent().unwrap().join(name);
        self.ok(&["events", "export", "--out", out.to_str().unwrap()], "");
        let mut lines: Vec<String> = fs::read_to_string(out.join("events.jsonl"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        lines.sort();
        lines
    }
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
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn the_previous_release_is_refused_after_conversion_and_works_again_after_the_way_back() {
    let release = PathBuf::from(
        std::env::var_os("FGOS_PREVIOUS_RELEASE").expect("FGOS_PREVIOUS_RELEASE names the release"),
    );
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
#[ignore = "needs FGOS_PREVIOUS_RELEASE, the directory of the previous release"]
fn the_previous_release_reads_a_rewritten_event_once_while_it_is_active_and_twice_if_published() {
    use std::os::unix::fs::PermissionsExt;
    let release = PathBuf::from(
        std::env::var_os("FGOS_PREVIOUS_RELEASE").expect("FGOS_PREVIOUS_RELEASE names the release"),
    );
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
