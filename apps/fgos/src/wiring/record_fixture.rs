//! Test fixture for the readers that decide from the work-item record: a project, and a second machine's clone of its
//! origin, each with its own record. A test runs in a child process, whose state root and home are its own.

use crate::wiring::backlog_door::SystemClock;
use crate::wiring::backlog_host::{self, StoreItemLog};
use crate::wiring::identity_log;
use crate::wiring::portfolio::{AddCaller, NewBacklogRow};
use fgos_work_item::model::event::{ArtifactStatusSet, Envelope, Widen, WidenOp, Writer};
use fgos_work_item::{Clock, Event, ItemLog};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const MARKER: &str = "FGOS_TEST_RECORD_ROOT";

// `mod.rs` compiles this module for tests only; the gate is repeated here, on its one program spawn that is not the
// test binary itself.
#[cfg(test)]
pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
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
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// The two machines' clones of one origin. `project` holds one pushed commit on `main`.
pub(crate) struct Machines {
    root: PathBuf,
    pub(crate) project: PathBuf,
    pub(crate) other: PathBuf,
}

/// Re-runs test `name` of `module` (`module_path!()`) in a child process. `Some` in the child, which runs the test
/// body; `None` in the parent, once the child passed.
pub(crate) fn machines(module: &str, name: &str) -> Option<Machines> {
    if let Some(root) = std::env::var_os(MARKER) {
        return Some(Machines::build(PathBuf::from(root)));
    }
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-record-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in ["home", "state"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::set_permissions(root.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let test = format!("{module}::{name}");
    let test = test
        .split_once("::")
        .map_or(test.as_str(), |(_, rest)| rest);
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", test, "--nocapture"])
        .env(MARKER, &root)
        .env("FGOS_STATE_ROOT", root.join("state"))
        .env("HOME", root.join("home"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    // The child is an agent of its own: it gets this writer id and none of the caller's.
    let identity = fgos_identity::launcher_env(&std::process::id().to_string(), None).unwrap();
    for key in identity
        .unset
        .into_iter()
        .chain(["FGOS_HEAD_PERSONA", "FGOS_STATE_HOME"])
    {
        child.env_remove(key);
    }
    child.envs(identity.set);
    let out = child.output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && said.contains("1 passed"),
        "{said}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = fs::remove_dir_all(&root);
    None
}

/// What an initialised clone holds before its first append.
fn admit(clone: &Path) {
    git(clone, &["config", "user.name", "t"]);
    git(clone, &["config", "user.email", "t@example.invalid"]);
    fs::write(clone.join(".git/info/exclude"), ".fgos/\n").unwrap();
    let fence = clone.join(".fgos/locks/activation.lock");
    fs::create_dir_all(&fence).unwrap();
    fs::write(
        fence.join("TOMBSTONE"),
        r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
    )
    .unwrap();
    fs::create_dir_all(clone.join(".git/fgos/events/locks")).unwrap();
    for dir in [
        ".git",
        ".git/fgos",
        ".git/fgos/events",
        ".git/fgos/events/locks",
    ] {
        fs::set_permissions(clone.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
    }
}

/// The payload the door reads its domain registry from: this repository.
fn payload() -> Result<PathBuf, String> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn caller() -> AddCaller {
    AddCaller {
        persona: "lead".into(),
        handle: "sam".into(),
        writer: "att-own".into(),
        machine: "m-test".into(),
        is_agent: true,
    }
}

impl Machines {
    fn build(root: PathBuf) -> Self {
        let state = root.join("state");
        fgos_identity::machine::mint_here(&state).unwrap();
        fgos_identity::signing::mint_key(&state).unwrap();
        let (project, other) = (root.join("project"), root.join("other"));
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
        git(&project, &["checkout", "-q", "-b", "main"]);
        admit(&project);
        git(&project, &["commit", "-q", "--allow-empty", "-m", "init"]);
        git(&project, &["push", "-q", "-u", "origin", "main"]);
        git(&project, &["remote", "set-head", "origin", "main"]);
        git(&root, &["clone", "-q", "remote.git", "other"]);
        admit(&other);
        let machines = Self {
            root,
            project,
            other,
        };
        machines.map_store_refs(&machines.project);
        machines.map_store_refs(&machines.other);
        machines
    }

    /// The fetch mappings a store sync asks of a clone's origin, as `fgos doctor --fix` records them.
    fn map_store_refs(&self, clone: &Path) {
        use fgos_git::RepositoryConfig;
        let driver = fgos_git::GitDriver::new(&self.root.join("state")).unwrap();
        let fgos_git::ResolveRepo::Repository(repo) = driver.resolve_repo(clone, clone).unwrap()
        else {
            panic!("a repository")
        };
        let mappings = fgos_git::publication_fetch_mappings("origin").unwrap();
        driver
            .ensure_fetch_mapping(&repo, "origin", &mappings, "test-mapping")
            .unwrap();
    }

    /// Carries the record of `from` to `to` over origin.
    pub(crate) fn sync(&self, from: &Path, to: &Path) {
        identity_log::sync_events(from, "origin", false, false).unwrap();
        identity_log::sync_events(to, "origin", false, false).unwrap();
    }

    /// Writes `status` of `address` into the record of `clone`, past the door's transition rules.
    pub(crate) fn record_status(&self, clone: &Path, address: &str, status: &str) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let view = backlog_host::view(clone, "fixture").unwrap();
        let envelope = Envelope {
            writer: Writer {
                kind: Some("agent".into()),
                session_id: None,
                handle: "sam".into(),
                roles: vec!["lead".into()],
                persona: None,
                pane: None,
                machine: "m-test".into(),
                author: None,
                commit: None,
            },
            base_version: view.version(address).to_owned(),
            idempotency_key: format!("status-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
            at: SystemClock.now(),
            claim_epoch: None,
        };
        StoreItemLog::open(clone, "m-test/sam")
            .unwrap()
            .append(&Event::ArtifactStatusSet(ArtifactStatusSet {
                artifact: address.to_owned(),
                status: status.to_owned(),
                reason: None,
                lifts: None,
                envelope,
            }))
            .unwrap();
    }

    /// Widens phase 1 of `address` by `path` through the widen door.
    pub(crate) fn record_widen(&self, clone: &Path, address: &str, path: &str) {
        let widen = Widen {
            op: WidenOp::Add,
            phase: "1".into(),
            paths: vec![path.to_owned()],
            reason: "criterion 1".into(),
        };
        backlog_host::record_widen(clone, payload, &caller(), address, widen, None).unwrap();
    }

    /// Adds row `id` to the record of `project`, leaving no file of it.
    pub(crate) fn add_row(&self, id: &str, title: &str) {
        let path = format!("plans/backlog/{id}-row.md");
        let row = NewBacklogRow {
            id: id.into(),
            title: title.into(),
            priority: "P2".into(),
            area: "supervision".into(),
            path: path.clone(),
            prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
            discovered_from: None,
            value: None,
            work_type: None,
        };
        fs::create_dir_all(self.project.join("plans/backlog")).unwrap();
        fs::write(self.project.join("plans/backlog.md"), "# Product Backlog\n").unwrap();
        backlog_host::record_row(&self.project, payload, &row, &caller()).unwrap();
        let _ = fs::remove_file(self.project.join(path));
    }
}
