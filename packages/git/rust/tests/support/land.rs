use fgos_git::*;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
static SERIAL: AtomicU64 = AtomicU64::new(0);
/// The module this fixture was expanded into, for the directory name. `include!` expands these bytes in the
/// including module, so `module_path!()` names that module: the aggregate `all` binary loads several files into
/// one process, and each gets its own [`SERIAL`] — the module in the name is what keeps two files' first fixtures
/// from landing in the same directory.
fn module_tag() -> String {
    module_path!().replace("::", "-")
}
fn git(root: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap().trim().into()
}
struct Fixture {
    temp: PathBuf,
    main: PathBuf,
    driver: GitDriver,
    repo: RepoHandle,
    request: LandRequest,
}
impl Fixture {
    fn new() -> Self {
        Self::new_in(&fgos_process::test_support::temp_dir())
    }

    /// For a child process whose fixture its parent reads: the parent starts it with its own temp dir as
    /// `TMPDIR`, so the fixture stays when the child exits and leaves when the parent does.
    #[allow(dead_code)]
    fn new_in_parent_temp_dir() -> Self {
        Self::new_in(&std::env::temp_dir())
    }

    fn new_in(parent: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let temp = parent.join(format!(
            "fgos-land-{}-{}-{}",
            module_tag(),
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&temp).unwrap();
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o700)).unwrap();
        let main = temp.join("repo");
        fs::create_dir(&main).unwrap();
        git(&main, &["init", "-q", "--initial-branch=trunk"]);
        git(&main, &["config", "user.name", "Fixture"]);
        git(&main, &["config", "user.email", "fixture@example.invalid"]);
        fs::write(main.join("a"), "base\n").unwrap();
        fs::write(main.join("b"), "base\n").unwrap();
        fs::write(main.join("c"), "base\n").unwrap();
        fs::write(main.join("d"), "base\n").unwrap();
        git(&main, &["add", "."]);
        git(&main, &["commit", "-qm", "base"]);
        let target = git(&main, &["rev-parse", "HEAD"]);
        git(&main, &["checkout", "-qb", "source"]);
        fs::write(main.join("a"), "incoming\n").unwrap();
        git(&main, &["commit", "-qam", "source"]);
        let source = git(&main, &["rev-parse", "HEAD"]);
        git(&main, &["checkout", "-q", "trunk"]);
        let fence = main.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        let state = temp.join("state");
        fs::create_dir(&state).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
        let driver = GitDriver::new(&state).unwrap();
        let repo = match driver.resolve_repo(&main, &main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        let request = LandRequest {
            source,
            target,
            destination: "refs/heads/trunk".into(),
            message: "consumer land".into(),
            squash: false,
            footprint: Some(vec![]),
            subtree: None,
            files: vec![],
        };
        Self {
            temp,
            main,
            driver,
            repo,
            request,
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.temp).unwrap();
    }
}
fn evidence(s: &LandSession) -> LandEvidence {
    let c = s.candidate().unwrap();
    LandEvidence {
        source: c.source.clone(),
        target: c.target.clone(),
        candidate: c.candidate.clone(),
        tree_digest: c.tree_digest.clone(),
        evidence_digest: "consumer-test-run".into(),
    }
}
// The dead-writer helpers serve the files that settle a dead writer's chain (land, incidents, the catch-up); the other
// files that include this fixture do not use them.
/// A pid no kernel hands out (above Linux's largest `pid_max`), so a live process can never have reused it.
#[allow(dead_code)]
const NEVER_A_PID: u64 = 4_194_305;
/// Rewrites the recorded writer process of chain `id` to this process's own facts, changed by `edit`.
#[allow(dead_code)]
fn set_writer_process(f: &Fixture, id: &str, edit: impl FnOnce(&mut serde_json::Value)) {
    let mut facts = fgos_process::facts::self_identity()
        .unwrap()
        .to_record()
        .to_json();
    edit(&mut facts);
    let path = wal::writer_process_path(f.repo.common_dir(), id).unwrap();
    fs::write(path, serde_json::to_vec(&facts).unwrap()).unwrap();
}
