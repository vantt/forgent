//! Owning proof of the `store` section reader: defaults from the standard, the minimums of every numeric key,
//! and what a refused config file means for the Store's triggers.
use std::path::PathBuf;
use std::time::SystemTime;

use crate::common;
use fgos_config::detect::NoDetectors;
use fgos_config::doctor::check;
use fgos_config::machine;
use fgos_config::provider::effective_value;
use fgos_config::repair::{fix_with_roots, FixReport};
use fgos_config::scope::SourceKind;
use fgos_config::snapshot::{snapshot, SessionClass, SnapshotError, SnapshotRequest};
use fgos_config::store::{Invalid, StoreConfig};
use fgos_config::write::{commit, target_revision, Edit, WriteRequest};
use fgos_config::ConfigRefusal;
use serde_json::{json, Value};

fn read(section: Option<Value>) -> Result<StoreConfig, Invalid> {
    let ctx = machine::context(&NoDetectors).unwrap();
    StoreConfig::from_section(section.as_ref(), &ctx)
}
fn refused(path: Option<&str>) -> SnapshotError {
    let mut refusal = ConfigRefusal::new("config-parse");
    refusal.path = path.map(str::to_owned);
    SnapshotError::Refused(vec![refusal])
}
fn when_refused(error: &SnapshotError, strict: bool) -> Option<StoreConfig> {
    let ctx = machine::context(&NoDetectors).unwrap();
    StoreConfig::when_refused(error, strict, &ctx)
}

#[test]
fn an_unset_section_takes_every_value_of_the_standard() {
    let config = read(None).unwrap();
    assert_eq!(
        config,
        StoreConfig {
            remote: "origin".into(),
            seal_interval_sec: 300,
            seal_coalesce_sec: 30,
            sync_interval_sec: 300,
            compare_interval_sec: 60,
            pace_by_copies: false,
            alone_interval_sec: 120,
            link_down_interval_sec: 300,
            link_down_after_sec: 120,
            retention_days: 30,
            ledgers: Default::default(),
        }
    );
    assert_eq!(read(Some(json!({}))).unwrap(), config);
}

#[test]
fn a_key_that_is_set_wins_and_the_others_keep_the_standard() {
    let config = read(Some(
        json!({"seal": {"intervalSec": 7}, "sync": {"intervalSec": 0}, "remote": "backup"}),
    ))
    .unwrap();
    assert_eq!(
        (
            config.seal_interval_sec,
            config.seal_coalesce_sec,
            config.sync_interval_sec
        ),
        (7, 30, 0)
    );
    assert_eq!(config.remote, "backup");
}

#[test]
fn every_numeric_key_refuses_a_value_under_its_minimum_or_that_is_no_integer() {
    for (section, bad) in [
        (json!({"seal": {"intervalSec": 0}}), "seal.intervalSec"),
        (json!({"seal": {"coalesceSec": 0}}), "seal.coalesceSec"),
        (json!({"sync": {"intervalSec": -1}}), "sync.intervalSec"),
        (json!({"sync": {"intervalSec": 1.5}}), "sync.intervalSec"),
        (json!({"sync": {"intervalSec": "300"}}), "sync.intervalSec"),
        (
            json!({"compare": {"intervalSec": 0}}),
            "compare.intervalSec",
        ),
        (
            json!({"sync": {"aloneIntervalSec": 0}}),
            "sync.aloneIntervalSec",
        ),
        (
            json!({"sync": {"linkDownIntervalSec": 0}}),
            "sync.linkDownIntervalSec",
        ),
        (
            json!({"sync": {"linkDownAfterSec": 0}}),
            "sync.linkDownAfterSec",
        ),
        (json!({"sync": {"paceByCopies": "on"}}), "sync.paceByCopies"),
        (json!({"retention": {"days": 0}}), "retention.days"),
        (
            json!({"seal": {"intervalSec": 9_007_199_254_740_992_u64}}),
            "seal.intervalSec",
        ),
    ] {
        assert_eq!(
            read(Some(section.clone())),
            Err(Invalid(bad.into())),
            "{section}"
        );
    }
    assert!(
        read(Some(json!({"sync": {"intervalSec": 0}}))).is_ok(),
        "0 is the minimum of the sync timer"
    );
    assert!(
        read(Some(json!({"seal": {"intervalSec": 300.0}}))).is_ok(),
        "a whole number written as a float is an integer"
    );
}

#[test]
fn a_section_or_sub_section_that_is_no_object_and_an_empty_remote_are_refused() {
    for (section, bad) in [
        (Value::Null, "store"),
        (json!([]), "store"),
        (json!({"seal": null}), "seal"),
        (json!({"sync": []}), "sync"),
        (json!({"remote": ""}), "remote"),
        (json!({"remote": 3}), "remote"),
    ] {
        assert_eq!(
            read(Some(section.clone())),
            Err(Invalid(bad.into())),
            "{section}"
        );
    }
}

#[test]
fn a_ledger_entry_gives_place_and_retention_together() {
    let config = read(Some(json!({"ledgers": {
        "project:mailbox": {"durable": "none", "keep": 30},
        "project": {"durable": "git", "keep": "forever"},
    }})))
    .unwrap();
    let entry = |name: &str| {
        let entry = config.ledgers[name];
        (entry.durable_git, entry.keep_days)
    };
    assert_eq!(entry("project:mailbox"), (false, Some(30)));
    assert_eq!(entry("project"), (true, None));
    for bad in [
        json!({"durable": "none"}),
        json!({"keep": "forever"}),
        json!({"durable": "git", "keep": 30}),
        json!({"durable": "none", "keep": 0}),
    ] {
        assert_eq!(
            read(Some(json!({"ledgers": {"project:m": bad.clone()}}))),
            Err(Invalid("ledgers.project:m".into())),
            "{bad}"
        );
    }
}

#[test]
fn a_refused_file_that_does_not_name_the_section_gives_a_config_that_never_publishes() {
    let unrelated = refused(Some("runner.executor"));
    let degraded = when_refused(&unrelated, false).unwrap();
    assert_eq!(
        (degraded.sync_interval_sec, degraded.seal_interval_sec),
        (0, 300)
    );
    assert_eq!(when_refused(&refused(None), false), Some(degraded));
}

#[test]
fn a_refusal_that_names_the_section_or_reaches_a_strict_caller_is_the_callers() {
    assert_eq!(when_refused(&refused(Some("store")), false), None);
    assert_eq!(
        when_refused(&refused(Some("store.sync.intervalSec")), false),
        None
    );
    assert_eq!(when_refused(&refused(Some("runner.executor")), true), None);
    let io = SnapshotError::Io(std::io::Error::other("disk"));
    assert_eq!(
        when_refused(&io, false),
        None,
        "an operating-system error is no refusal of a file"
    );
}

#[test]
fn a_project_is_read_from_its_files_over_the_global_directory_and_a_missing_home_is_refused() {
    use fgos_config::store::ReadError;
    let base = fgos_process::test_support::temp_dir()
        .join(format!("fgos_store_project_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (home, project) = (base.join("home"), base.join("project"));
    std::fs::create_dir_all(home.join(".fgos")).unwrap();
    std::fs::create_dir_all(project.join(".fgos")).unwrap();
    let lookup =
        |key: &str| (key == machine::HOME_VAR).then(|| home.to_string_lossy().into_owned());

    let config = StoreConfig::read_project(&project, lookup, false).unwrap();
    assert_eq!(
        config,
        read(None).unwrap(),
        "no file sets a key: the standard"
    );

    match StoreConfig::read_project(&project, |_| None, false) {
        Err(ReadError::HomeUnset) => {}
        other => panic!("a missing home must be refused by name, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&base);
}

// The section was named `eventStore`. Releases that read only that key still run, and one global file is shared by
// projects on different releases.

struct World {
    base: PathBuf,
    roots: SnapshotRequest,
}

impl World {
    fn new(tag: &str, project: &str, global: &str) -> World {
        let base = common::temp("old-section", tag);
        let (home, root) = (base.join("home/.fgos"), base.join("project"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(root.join(".fgos")).unwrap();
        std::fs::write(home.join("config.yaml"), global).unwrap();
        std::fs::write(root.join(".fgos/config.yaml"), project).unwrap();
        let roots = SnapshotRequest {
            project_root: root.clone(),
            trusted_root: root,
            global_dir: home,
            class: SessionClass::Unconfined,
        };
        World { base, roots }
    }

    fn project(&self) -> String {
        std::fs::read_to_string(self.roots.project_root.join(".fgos/config.yaml")).unwrap()
    }

    /// The effective section as this release reads it.
    fn read(&self) -> StoreConfig {
        let ctx = machine::context(&NoDetectors).unwrap();
        let snap = snapshot(&ctx, &self.roots).unwrap();
        assert!(snap.value.get("eventStore").is_none(), "{}", snap.value);
        StoreConfig::from_config(&snap.value, &ctx).unwrap()
    }

    /// What a release that knows only the old key reads in the project file.
    fn old_release_reads(&self, path: &str) -> Value {
        let doc = fgos_yaml_doc::parse(
            self.project().as_bytes(),
            fgos_yaml_doc::Profile::StrictConfig,
            "project",
        )
        .unwrap();
        let at = format!("/eventStore/{}", path.replace('.', "/"));
        doc.to_json()
            .unwrap()
            .pointer(&at)
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn write(&self, edits: Vec<Edit>) {
        let ctx = machine::context(&NoDetectors).unwrap();
        let request = WriteRequest {
            roots: self.roots.clone(),
            lock_root: self.base.join("locks"),
            target: SourceKind::Project,
            expected: target_revision(&self.roots, SourceKind::Project).unwrap(),
            edits,
            reason: "[test] change".into(),
            acknowledge_comment_loss: true,
            lock_wait_ms: 1_000,
            project_file_tracked: false,
        };
        commit(&ctx, &request, &common::writer(&json!({"pid": 1}))).unwrap();
    }

    fn repair(&self, fix: &str) -> FixReport {
        let ctx = machine::context(&NoDetectors).unwrap();
        fix_with_roots(
            &ctx,
            &self.roots,
            &common::writer(&json!({"pid": 1})),
            &[fix],
            false,
        )
        .unwrap()
    }

    /// The details of the old section's row.
    fn findings(&self) -> Vec<String> {
        let ctx = machine::context(&NoDetectors).unwrap();
        let all = check(&ctx, &self.roots, SystemTime::now());
        assert!(
            !all.iter().any(|f| f.row == "config-unknown-key"),
            "the kept key is not unknown: {all:?}"
        );
        all.into_iter()
            .filter(|f| f.row == "config-old-store-section")
            .map(|f| f.detail)
            .collect()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn path(text: &str) -> Vec<fgos_config::Segment> {
    fgos_yaml_doc::path::parse_path(text).unwrap()
}

const OLD: &str = "eventStore:\n  remote: backup\n  sync:\n    intervalSec: 60\n";

#[test]
fn each_file_reads_its_old_key_where_it_does_not_set_the_new_one() {
    for (tag, project, global, wanted) in [
        ("project", OLD, "", ("backup", 300, 60)),
        ("global", "", OLD, ("backup", 300, 60)),
        ("neither", "", "", ("origin", 300, 300)),
        (
            "both-keys-of-one-file",
            "store:\n  seal:\n    intervalSec: 7\neventStore:\n  seal:\n    intervalSec: 9\n  sync:\n    intervalSec: 60\n",
            "",
            ("origin", 7, 60),
        ),
        (
            "a-project-zero-beats-a-global-new-key",
            "eventStore:\n  sync:\n    intervalSec: 0\n",
            "store:\n  sync:\n    intervalSec: 120\n",
            ("origin", 300, 0),
        ),
    ] {
        let config = World::new(tag, project, global).read();
        assert_eq!(
            (
                config.remote.as_str(),
                config.seal_interval_sec,
                config.sync_interval_sec
            ),
            wanted,
            "{tag}"
        );
    }
}

#[test]
fn a_dotted_old_key_still_answers_and_points_at_the_old_line() {
    let w = World::new("origin", OLD, "");
    let ctx = machine::context(&NoDetectors).unwrap();
    let snap = snapshot(&ctx, &w.roots).unwrap();
    let origin = snap
        .origins
        .iter()
        .find(|o| o.path == path("store.sync.intervalSec"))
        .unwrap();
    assert_eq!(origin.provenance.line, Some(4));
    for key in ["eventStore.sync.intervalSec", "store.sync.intervalSec"] {
        assert_eq!(
            effective_value(&w.roots.project_root, key).unwrap(),
            Some(json!(60)),
            "{key}"
        );
    }
}

#[test]
fn the_fix_copies_what_only_the_old_key_holds_and_keeps_it_for_older_releases() {
    let w = World::new("copy", OLD, "");
    assert_eq!(w.findings(), ["not-copied"]);
    // Only a part was copied, as after an interrupted move: the values are already right.
    w.write(vec![Edit::Set {
        path: path("store.remote"),
        value: json!("backup"),
    }]);
    assert_eq!(w.read().sync_interval_sec, 60);
    let before = w.read();
    let report = w.repair("copy-old-store-section");
    assert_eq!(report.backups.len(), 1, "{report:?}");
    assert_eq!(w.read(), before);
    assert_eq!(w.old_release_reads("sync.intervalSec"), json!(60));
    assert_eq!(w.old_release_reads("remote"), json!("backup"));
    assert!(w.project().contains("\nstore:\n"), "{}", w.project());
    assert_eq!(w.findings(), ["kept-older-releases-read-it"]);
    assert!(w.repair("copy-old-store-section").applied.is_empty());
}

#[test]
fn an_older_release_writing_only_the_old_key_is_reported_and_the_new_key_wins() {
    let w = World::new(
        "differs",
        "store:\n  sync:\n    intervalSec: 60\neventStore:\n  sync:\n    intervalSec: 30\n",
        "",
    );
    assert_eq!(w.read().sync_interval_sec, 60);
    let found = w.findings();
    assert_eq!(found.len(), 1, "{found:?}");
    for part in [
        "store.sync.intervalSec=60",
        "eventStore.sync.intervalSec=30",
        "fgos config set store.sync.intervalSec <value>",
    ] {
        assert!(found[0].contains(part), "{found:?}");
    }
}

#[test]
fn a_change_reaches_both_keys_while_the_file_holds_the_old_one() {
    // The standard value: left out, the old 60 would stay in force.
    let w = World::new("set-standard", OLD, "");
    w.write(vec![Edit::Set {
        path: path("store.sync.intervalSec"),
        value: json!(300),
    }]);
    assert_eq!(w.read().sync_interval_sec, 300);
    assert_eq!(w.old_release_reads("sync.intervalSec"), json!(300));
    assert_eq!(w.old_release_reads("remote"), json!("backup"));

    // Removing redundant values would take one key and leave the other.
    assert!(w.repair("remove-redundant").applied.is_empty());

    let w = World::new("unset", OLD, "");
    w.write(vec![Edit::Unset {
        path: path("store.sync.intervalSec"),
    }]);
    assert_eq!(w.read().sync_interval_sec, 300);
    assert_eq!(w.old_release_reads("sync.intervalSec"), Value::Null);
}
