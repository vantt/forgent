//! Scratch repositories: a bare origin and clones of it, never a real remote.
#![allow(dead_code)]
use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
use fgos_store_git::GitPlace;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}

pub fn private_dir(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

/// The date reader of the tests: they use these days only. Equal commit ids against the older release prove it.
pub fn seconds(ts: &str) -> Option<u64> {
    let day = match &ts[..10] {
        "2026-01-01" => 1_767_225_600,
        "2026-02-28" => 1_772_236_800,
        "2026-10-18" => 1_792_281_600,
        other => panic!("no day {other}"),
    };
    let part = |at: usize| ts[at..at + 2].parse::<u64>().ok();
    Some(day + part(11)? * 3600 + part(14)? * 60 + part(17)?)
}

pub struct World {
    pub root: PathBuf,
    pub remote: PathBuf,
}
impl World {
    pub fn new() -> Self {
        fgos_holder_lock::HelperExe::set_process_default(
            std::env::current_exe()
                .unwrap()
                .parent()
                .unwrap()
                .with_file_name("examples")
                .join(format!(
                    "store-git-borrow-helper{}",
                    std::env::consts::EXE_SUFFIX
                )),
        );
        let root = fgos_process::test_support::temp_dir().join(format!(
            "sg-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        private_dir(&root);
        let remote = root.join("remote.git");
        git(&root, &["init", "--bare", "-q", remote.to_str().unwrap()]);
        git(&remote, &["config", "core.logAllRefUpdates", "always"]);
        Self { root, remote }
    }

    pub fn clone(&self, name: &str, machine: &str, id: char) -> Clone {
        let root = self.root.join(name);
        git(
            &self.root,
            &[
                "clone",
                "-q",
                self.remote.to_str().unwrap(),
                root.to_str().unwrap(),
            ],
        );
        private_dir(&root);
        // Git WAL writers refuse a workspace without the controller's activation fence.
        let fence = root.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let clone = Clone {
            root,
            scratch: self.root.clone(),
            machine: machine.into(),
            id: id.to_string().repeat(32),
        };
        let (driver, repo) = clone.open_repo();
        fgos_git::RepositoryConfig::ensure_fetch_mapping(
            &driver,
            &repo,
            "origin",
            &fgos_git::publication_fetch_mappings("origin").unwrap(),
            &format!("setup-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
        )
        .unwrap();
        clone
    }

    /// Tips of the event refs the far side holds, by machine.
    pub fn far_refs(&self) -> Vec<String> {
        git(
            &self.remote,
            &["for-each-ref", "--format=%(refname)", "refs/fgos/events/"],
        )
        .lines()
        .map(str::to_owned)
        .collect()
    }

    /// How many updates the far side's `reference` has received: one per push that moved it.
    pub fn pushes(&self, reference: &str) -> usize {
        git(&self.remote, &["reflog", "show", "--format=%H", reference])
            .lines()
            .count()
    }

    /// While held, the far side refuses to move `reference`.
    pub fn refuse_updates(&self, reference: &str) -> impl FnOnce() {
        let lock = self.remote.join(format!("{reference}.lock"));
        fs::write(&lock, "").unwrap();
        move || fs::remove_file(lock).unwrap()
    }
}
impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Public fields, so a test can stand a second clone in for the same one.
pub struct Clone {
    pub root: PathBuf,
    scratch: PathBuf,
    pub machine: String,
    pub id: String,
}
impl Clone {
    pub fn open_repo(&self) -> (GitDriver, RepoHandle) {
        let driver = GitDriver::new(&self.scratch).unwrap();
        let repo = match driver.resolve_repo(&self.root, &self.root).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        (driver, repo)
    }
    pub fn place(&self) -> GitPlace {
        let (driver, repo) = self.open_repo();
        GitPlace::open(driver, repo, &self.machine, &self.id, "origin", seconds).unwrap()
    }
}
