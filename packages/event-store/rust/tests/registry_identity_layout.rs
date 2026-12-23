use fgos_event_store::{
    envelope::Scope,
    identity::{machine_id, StoreIdentity},
    layout::{Layout, StreamId},
    registry::{ConsumerContract, Registry},
};
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
fn git() -> Command {
    let mut cmd = Command::new("git");
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(key);
        }
    }
    cmd
}
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Repo(PathBuf);
impl Repo {
    fn new() -> Self {
        let base = fs::canonicalize(std::env::temp_dir()).unwrap();
        let root = base.join(format!(
            "es-registry-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        assert!(git()
            .args(["init", "-q"])
            .arg(&root)
            .status()
            .unwrap()
            .success());
        Self(root)
    }
    fn layout(&self) -> Layout {
        Layout::from_common_dir(Some(&self.0.join(".git"))).unwrap()
    }
}
impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn contract(t: &str, domain: &str, scope: &str) -> ConsumerContract {
    serde_json::from_value(json!({"v":1,"types":[{"type":t,"domain":domain,"schemaVersion":1,"scope":scope,"sealOnWrite":false}]})).unwrap()
}
#[test]
fn consumer_registration_rules_and_metadata() {
    let mut registry = Registry::default();
    assert!(registry.get("store.promote").unwrap().seal_on_write);
    assert_eq!(
        registry.get("missing").unwrap_err().code.as_str(),
        "event-store-unregistered-type"
    );
    for (name, domain, scope) in [
        ("work.add", "work", "project"),
        ("decision", "decisions", "project"),
        ("observe.trace", "observe", "local"),
        ("draft.edit", "draft", "branch"),
    ] {
        registry.register(contract(name, domain, scope)).unwrap();
    }
    assert!(
        !registry
            .validate("observe.trace", Scope::Local, 1)
            .unwrap()
            .seal_on_write
    );
    assert!(registry
        .validate("observe.trace", Scope::Project, 1)
        .is_err());
    assert!(registry.validate("observe.trace", Scope::Local, 2).is_err());
    assert!(registry
        .register(contract("work.add", "work", "branch"))
        .is_err());
    assert!(registry
        .register(contract("work.other", "work", "local"))
        .is_err());
    assert!(registry
        .register(contract("decision", "decisions", "branch"))
        .is_err());
    assert!(registry
        .register(contract("observe.trace", "observe", "local"))
        .is_err());
    assert!(registry
        .register(contract("wrong.name", "other", "project"))
        .is_err());
    assert!(registry
        .register(contract("store.promote", "store", "project"))
        .is_err());
    let mut bad = contract("test.foo", "test", "project");
    bad.types[0].schema_version = 0;
    assert!(registry.register(bad).is_err());
}
#[test]
fn files_are_versioned_strict_and_loaded_atomically() {
    let repo = Repo::new();
    let a = repo.0.join("a.json");
    let b = repo.0.join("b.json");
    fs::write(&a, r#"{"v":1,"types":[{"type":"test.a","domain":"test","schemaVersion":2,"scope":"project","sealOnWrite":true}]}"#).unwrap();
    fs::write(&b, r#"{"v":2,"types":[]}"#).unwrap();
    let mut registry = Registry::default();
    assert!(registry.load_files(&[&a, &b]).is_err());
    assert!(registry.get("test.a").is_err());
    registry.load_files(&[&a]).unwrap();
    assert!(
        registry
            .validate("test.a", Scope::Project, 2)
            .unwrap()
            .seal_on_write
    );
    for text in [
        r#"{"v":1,"types":[{"type":"test.b","domain":"test","schemaVersion":1,"scope":"project"}]}"#,
        r#"{"v":1,"types":[],"extra":true}"#,
        r#"{"v":1,"types":[{"type":"test.b","domain":"test","schemaVersion":1,"scope":"bad","sealOnWrite":true}]}"#,
    ] {
        fs::write(&b, text).unwrap();
        assert!(registry.load_files(&[&b]).is_err());
    }
}
/// The registry native callers take holds every type of every contract the consumer manifest
/// lists, exactly as loading those files by path does for the payload; no test covered it, since
/// before it only the payload read the manifest.
#[test]
fn shipped_registry_registers_every_manifest_consumer_as_loading_its_files() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let manifest: serde_json::Value = serde_json::from_slice(
        &fs::read(repo.join("packages/event-store/contracts/consumers.v1.json")).unwrap(),
    )
    .unwrap();
    let files: Vec<PathBuf> = manifest["consumers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| repo.join(entry["contractFile"].as_str().unwrap()))
        .collect();
    let mut loaded = Registry::default();
    loaded.load_files(&files).unwrap();
    let shipped = Registry::shipped().unwrap();
    let mut checked = 0;
    for file in &files {
        let contract: serde_json::Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        for item in contract["types"].as_array().unwrap() {
            let t = item["type"].as_str().unwrap();
            assert_eq!(shipped.get(t).unwrap(), loaded.get(t).unwrap(), "{t}");
            checked += 1;
        }
    }
    assert!(shipped.get("identity.session-published").is_ok());
    assert!(checked > 0);
}
#[test]
fn machine_identity_precedence_and_validation() {
    let repo = Repo::new();
    assert!(machine_id(None, &repo.0).is_err());
    fs::write(repo.0.join("machine-id"), "home-abc123\n").unwrap();
    assert_eq!(machine_id(None, &repo.0).unwrap(), "home-abc123");
    assert_eq!(machine_id(Some("clone-123"), &repo.0).unwrap(), "clone-123");
    assert!(machine_id(Some("INVALID"), &repo.0).is_err());
}
#[test]
fn identity_is_stable_and_copies_moves_and_machine_changes_refuse() {
    let repo = Repo::new();
    let layout = repo.layout();
    let id = StoreIdentity::initialize_under_append_lock(
        &layout,
        "machine-1",
        "2026-10-18T00:00:00.000Z",
    )
    .unwrap();
    assert_eq!(id.store_id.len(), 32);
    let bytes = fs::read(layout.store()).unwrap();
    assert_eq!(
        StoreIdentity::initialize_under_append_lock(
            &layout,
            "machine-1",
            "2026-10-19T00:00:00.000Z"
        )
        .unwrap(),
        id
    );
    assert_eq!(fs::read(layout.store()).unwrap(), bytes);
    assert_eq!(
        StoreIdentity::open(&layout, "machine-2")
            .unwrap_err()
            .code
            .as_str(),
        "event-store-store-moved"
    );
    let copy = Repo::new();
    fs::create_dir_all(&copy.layout().root).unwrap();
    fs::write(copy.layout().store(), &bytes).unwrap();
    assert_eq!(
        StoreIdentity::open(&copy.layout(), "machine-1")
            .unwrap_err()
            .code
            .as_str(),
        "event-store-store-moved"
    );
    let mut altered = id.clone();
    altered.common_dir_dev_ino = "0:0".into();
    fs::write(layout.store(), serde_json::to_vec(&altered).unwrap()).unwrap();
    assert_eq!(
        StoreIdentity::open(&layout, "machine-1")
            .unwrap_err()
            .code
            .as_str(),
        "event-store-store-moved"
    );
    fs::write(layout.store(), b"broken").unwrap();
    assert!(StoreIdentity::initialize_under_append_lock(
        &layout,
        "machine-1",
        "2026-10-18T00:00:00.000Z"
    )
    .is_err());
    assert_eq!(fs::read(layout.store()).unwrap(), b"broken");
}
/// Moving the clone moves `store.json` with it, so the store keeps its id (the
/// copy case above is the one that must refuse: a copy has a new inode). The
/// refusal test above never renames a clone, so nothing else proves a moved
/// path opens.
#[test]
fn a_clone_moved_to_another_path_keeps_its_store_id() {
    let repo = Repo::new();
    let id = StoreIdentity::initialize_under_append_lock(
        &repo.layout(),
        "machine-1",
        "2026-10-18T00:00:00.000Z",
    )
    .unwrap();
    let moved = Repo(repo.0.with_file_name(format!(
        "{}-moved",
        repo.0.file_name().unwrap().to_str().unwrap()
    )));
    fs::rename(&repo.0, &moved.0).unwrap();
    let opened = StoreIdentity::open(&moved.layout(), "machine-1").unwrap_or_else(|error| {
        panic!("a moved clone (same directory, new path) must keep its store: {error}")
    });
    assert_eq!(opened.store_id, id.store_id);
}
#[cfg(target_os = "linux")]
fn append_one(layout: &Layout) -> Result<(), fgos_event_store::errors::Error> {
    use fgos_event_store::append::{append, AppendRequest, EventInput, Positions};

    let mut registry = Registry::default();
    registry
        .register(contract("work.add", "work", "project"))
        .unwrap();
    let stream = StreamId::parse("project").unwrap();
    // What setup does: private directories, which also keeps `<common dir>/fgos` private for the record.
    fgos_event_store::locks::prepare_directories(&layout.root).unwrap();
    append(
        layout,
        &registry,
        AppendRequest {
            stream: &stream,
            events: &[EventInput {
                event_type: "work.add".into(),
                schema_version: 1,
                payload: json!({"id": 1}),
                ts: "2026-10-18T05:00:00.000Z".into(),
            }],
            cursor: &Positions::new(),
            writer: "writer-one",
            machine: "machine-1",
            held_ranks: &[],
        },
    )
    .map(drop)
}

/// The same store as after a renumbering: `store.json` holds `<device>:<inode>` with a device that is not the
/// present one. Only a counting record that lists that name makes it the same directory.
#[cfg(target_os = "linux")]
#[test]
fn a_renumbered_device_is_accepted_only_through_the_record_of_this_directory() {
    use fgos_git::common_dir_identity as common;
    use std::os::unix::fs::MetadataExt;

    let repo = Repo::new();
    let layout = repo.layout();
    append_one(&layout).unwrap();
    let record = layout.common_dir.join("fgos/identity.json");
    let mut stored = StoreIdentity::recorded(&layout).unwrap().unwrap();
    assert_eq!(
        stored.common_dir_dev_ino,
        common::of_path(&layout.common_dir).unwrap()
    );
    let inode = fs::metadata(&layout.common_dir).unwrap().ino();
    stored.common_dir_dev_ino = format!("999999999:{inode}");
    let bytes = serde_json::to_vec(&stored).unwrap();
    fs::write(layout.store(), &bytes).unwrap();
    fs::remove_file(&record).unwrap();

    let refused = StoreIdentity::open(&layout, "machine-1").unwrap_err();
    assert_eq!(refused.code.as_str(), "event-store-store-moved");
    assert!(
        refused.detail.contains("disk was renumbered")
            && refused
                .detail
                .contains("fgos doctor --fix --only git-common-dir-identity"),
        "{}",
        refused.detail
    );
    assert_eq!(
        append_one(&layout).unwrap_err().code.as_str(),
        "event-store-store-moved"
    );
    assert!(!record.exists(), "a refused store records nothing");
    // The doctor reads both values of a store that is refused.
    assert_eq!(StoreIdentity::recorded(&layout).unwrap().unwrap(), stored);

    common::repair(
        &layout.common_dir,
        &repo.0.join(".fgos"),
        std::slice::from_ref(&stored.common_dir_dev_ino),
    )
    .unwrap();
    assert_eq!(StoreIdentity::open(&layout, "machine-1").unwrap(), stored);
    append_one(&layout).unwrap();
    assert_eq!(fs::read(layout.store()).unwrap(), bytes);

    let copy = Repo::new();
    let target = copy.layout();
    append_one(&target).unwrap();
    fs::write(target.store(), &bytes).unwrap();
    fs::copy(&record, target.common_dir.join("fgos/identity.json")).unwrap();
    let refused = StoreIdentity::open(&target, "machine-1").unwrap_err();
    assert_eq!(refused.code.as_str(), "event-store-store-moved");
    assert!(refused.detail.contains("is a copy"), "{}", refused.detail);

    // A record that cannot be read refuses; nothing replaces it and nothing is accepted on the side.
    fs::write(&record, b"broken").unwrap();
    assert_eq!(
        StoreIdentity::open(&layout, "machine-1")
            .unwrap_err()
            .code
            .as_str(),
        "event-store-integrity"
    );
    assert_eq!(
        append_one(&layout).unwrap_err().code.as_str(),
        "event-store-integrity"
    );
    assert_eq!(fs::read(&record).unwrap(), b"broken");
}

/// A store written before the record existed: the read path leaves it so, the next append records the identity.
#[cfg(target_os = "linux")]
#[test]
fn an_old_store_gains_the_record_at_its_next_append_and_not_on_a_read() {
    use fgos_git::common_dir_identity as common;
    use std::os::unix::fs::MetadataExt;

    let repo = Repo::new();
    let layout = repo.layout();
    append_one(&layout).unwrap();
    let record = layout.common_dir.join("fgos/identity.json");
    let meta = fs::metadata(&layout.common_dir).unwrap();
    let mut stored = StoreIdentity::recorded(&layout).unwrap().unwrap();
    stored.common_dir_dev_ino = format!("{}:{}", meta.dev(), meta.ino());
    let bytes = serde_json::to_vec(&stored).unwrap();
    fs::write(layout.store(), &bytes).unwrap();
    fs::remove_file(&record).unwrap();

    StoreIdentity::open(&layout, "machine-1").unwrap();
    assert!(!record.exists(), "a read writes nothing");

    StoreIdentity::initialize_under_append_lock(&layout, "machine-1", "2026-10-19T00:00:00.000Z")
        .unwrap();
    let written = common::load(&layout.common_dir).unwrap().unwrap();
    assert!(written.aliases.contains(&stored.common_dir_dev_ino));
    assert_eq!(fs::read(layout.store()).unwrap(), bytes);
}

#[test]
fn layouts_and_linked_worktrees_share_common_root() {
    let repo = Repo::new();
    assert_eq!(
        Layout::from_common_dir(None).unwrap_err().code.as_str(),
        "event-store-no-repository"
    );
    assert!(Layout::from_common_dir(Some(std::path::Path::new("relative"))).is_err());
    let layout = repo.layout();
    for value in ["project", "project:porting", "local", "branch:feature-one"] {
        let stream = layout.stream(&StreamId::parse(value).unwrap());
        // The scope separator is written `+` where a file name cannot hold a colon.
        let dir = if cfg!(windows) {
            value.replace(':', "+")
        } else {
            value.to_owned()
        };
        assert_eq!(stream.active(), layout.root.join(dir).join("active.jsonl"));
        assert!(stream.segment(1, 2).unwrap().ends_with("closed/1-2.jsonl"));
        assert!(stream.segment(2, 1).is_err());
        assert!(stream.hwm().ends_with("hwm.json"));
        assert!(stream.sealed().ends_with("sealed.json"));
    }
    for bad in [
        "branch:../x",
        "project:a/b",
        "branch:",
        "branch:A",
        "branch:-a",
        "project:foo:bar",
    ] {
        assert!(StreamId::parse(bad).is_err());
    }
    assert!(layout.append_lock().ends_with("locks/event-append.lock"));
    assert!(layout.seal_lock().ends_with("locks/event-seal.lock"));
    assert!(git()
        .current_dir(&repo.0)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "--allow-empty",
            "-qm",
            "seed"
        ])
        .status()
        .unwrap()
        .success());
    let linked = repo.0.join("linked");
    assert!(git()
        .current_dir(&repo.0)
        .args(["worktree", "add", "-q", "-b", "linked"])
        // Git does not take the verbatim `\\?\` spelling a canonical Windows path has.
        .arg(fgos_process::path::plain_path(&linked))
        .status()
        .unwrap()
        .success());
    let output = git()
        .current_dir(linked)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .unwrap();
    let common = PathBuf::from(String::from_utf8(output.stdout).unwrap().trim());
    assert_eq!(
        Layout::from_common_dir(Some(&common)).unwrap().root,
        layout.root
    );
}

#[test]
fn envelope_and_seen_keys_use_the_same_safe_stream_grammar() {
    let vector: serde_json::Value = serde_json::from_str(include_str!(
        "../../contracts/vectors/canonical-hash.v1.json"
    ))
    .unwrap();
    // Use a real shared envelope vector; hashing is recomputed by the existing API.
    let mut event: fgos_event_store::envelope::Envelope =
        serde_json::from_str(vector[0]["canonical"].as_str().unwrap()).unwrap();
    event.stream = "project:../escape".into();
    event.h = event.compute_hash().unwrap();
    assert!(event.validate().is_err());
    event.stream = "project".into();
    event.seen.insert("other:branch:../escape".into(), 1);
    event.h = event.compute_hash().unwrap();
    assert!(event.validate().is_err());
}

#[test]
fn concurrent_initializers_return_one_durable_identity() {
    let repo = Repo::new();
    let layout = repo.layout();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(16));
    let threads: Vec<_> = (0..16)
        .map(|_| {
            let layout = layout.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                StoreIdentity::initialize_under_append_lock(
                    &layout,
                    "machine-1",
                    "2026-10-18T00:00:00.000Z",
                )
                .unwrap()
            })
        })
        .collect();
    let ids: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    let stored = StoreIdentity::open(&layout, "machine-1").unwrap();
    assert!(ids.iter().all(|id| id == &stored));
    assert_eq!(fs::read_dir(&layout.root).unwrap().count(), 1);
}

#[test]
fn locked_recovery_sweeps_only_identity_temps() {
    let repo = Repo::new();
    let layout = repo.layout();
    fs::create_dir_all(&layout.root).unwrap();
    let stale = layout.root.join(format!("store.{}.tmp", "a".repeat(32)));
    fs::write(&stale, "interrupted").unwrap();
    fs::write(layout.root.join("store.other.tmp"), "keep").unwrap();
    let id = StoreIdentity::initialize_under_append_lock(
        &layout,
        "machine-1",
        "2026-10-18T00:00:00.000Z",
    )
    .unwrap();
    StoreIdentity::sweep_temps_under_append_lock(&layout).unwrap();
    assert!(!stale.exists());
    assert!(layout.root.join("store.other.tmp").exists());
    assert_eq!(StoreIdentity::open(&layout, "machine-1").unwrap(), id);
}

#[cfg(target_os = "macos")]
#[test]
fn a_store_opens_after_its_volume_comes_back_under_another_device_number() {
    use std::os::unix::fs::MetadataExt;

    fn hdiutil(args: &[&str]) -> std::process::Output {
        let out = Command::new("hdiutil").args(args).output().unwrap();
        assert!(
            out.status.success(),
            "hdiutil {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }

    fn try_detach(mount: &std::path::Path) -> bool {
        if !mount.exists() {
            return true;
        }
        for _ in 0..5 {
            if Command::new("hdiutil")
                .args(["detach", "-quiet"])
                .arg(mount)
                .status()
                .is_ok_and(|s| s.success())
            {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        Command::new("hdiutil")
            .args(["detach", "-quiet", "-force"])
            .arg(mount)
            .status()
            .is_ok_and(|s| s.success())
    }

    struct VolumeGuard {
        root: PathBuf,
        mnt_a: PathBuf,
        mnt_b: PathBuf,
    }
    impl Drop for VolumeGuard {
        fn drop(&mut self) {
            let _ = try_detach(&self.mnt_a);
            let _ = try_detach(&self.mnt_b);
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    let base = fs::canonicalize(std::env::temp_dir()).unwrap();
    let root = base.join(format!(
        "es-macos-vol-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mnt_a = root.join("mnt-a");
    let mnt_b = root.join("mnt-b");
    fs::create_dir_all(&mnt_a).unwrap();
    fs::create_dir_all(&mnt_b).unwrap();
    let guard = VolumeGuard {
        root: root.clone(),
        mnt_a: mnt_a.clone(),
        mnt_b: mnt_b.clone(),
    };

    let img_a = guard.root.join("a.dmg");
    let img_b = guard.root.join("b.dmg");
    hdiutil(&[
        "create",
        "-quiet",
        "-size",
        "16m",
        "-fs",
        "APFS",
        "-volname",
        "es-test-a",
        img_a.to_str().unwrap(),
    ]);
    hdiutil(&[
        "create",
        "-quiet",
        "-size",
        "16m",
        "-fs",
        "APFS",
        "-volname",
        "es-test-b",
        img_b.to_str().unwrap(),
    ]);

    hdiutil(&[
        "attach",
        "-quiet",
        "-nobrowse",
        "-mountpoint",
        guard.mnt_a.to_str().unwrap(),
        img_a.to_str().unwrap(),
    ]);
    let repo_dir = guard.mnt_a.join("repo");
    assert!(git()
        .args(["init", "-q"])
        .arg(&repo_dir)
        .status()
        .unwrap()
        .success());
    let layout = Layout::from_common_dir(Some(&repo_dir.join(".git"))).unwrap();
    let dev_before = fs::metadata(&layout.common_dir).unwrap().dev();
    let created = StoreIdentity::initialize_under_append_lock(
        &layout,
        "machine-1",
        "2026-10-18T00:00:00.000Z",
    )
    .unwrap();

    assert!(
        try_detach(&guard.mnt_a),
        "failed to detach volume A before reattaching"
    );
    hdiutil(&[
        "attach",
        "-quiet",
        "-nobrowse",
        "-mountpoint",
        guard.mnt_b.to_str().unwrap(),
        img_b.to_str().unwrap(),
    ]);
    fs::create_dir_all(&guard.mnt_a).unwrap();
    hdiutil(&[
        "attach",
        "-quiet",
        "-nobrowse",
        "-mountpoint",
        guard.mnt_a.to_str().unwrap(),
        img_a.to_str().unwrap(),
    ]);

    let dev_after = fs::metadata(&layout.common_dir).unwrap().dev();
    assert_ne!(
        dev_before, dev_after,
        "common_dir st_dev must change when reattached after another volume"
    );
    let reopened = StoreIdentity::open(&layout, "machine-1").unwrap();
    assert_eq!(reopened.store_id, created.store_id);
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
#[test]
fn a_production_append_is_refused_where_the_store_does_not_run() {
    use fgos_event_store::append::{append, AppendRequest, EventInput, Positions};

    let repo = Repo::new();
    let layout = repo.layout();
    let mut registry = Registry::default();
    registry
        .register(contract("work.add", "work", "project"))
        .unwrap();
    let stream = StreamId::parse("project").unwrap();
    let err = append(
        &layout,
        &registry,
        AppendRequest {
            stream: &stream,
            events: &[EventInput {
                event_type: "work.add".into(),
                schema_version: 1,
                payload: json!({"id": 1}),
                ts: "2026-10-18T05:00:00.000Z".into(),
            }],
            cursor: &Positions::new(),
            writer: "writer-one",
            machine: "machine-1",
            held_ranks: &[],
        },
    )
    .unwrap_err();
    assert_eq!(err.code.as_str(), "event-store-unsupported-platform");
    assert!(!layout.store().exists());
}
