// Linux only: its Git children run through a borrowed lock, which on Windows needs a helper executable that a library test harness is not; the Windows proof of this port runs from apps/fgos/tests/windows_git_custody.rs.
#![cfg(target_os = "linux")]
include!("support/child.rs");
#[path = "support/families.rs"]
mod families;
use fgos_git::{
    wal::{self, FileSystem, Phase},
    *,
};
use fgos_holder_lock::{acquire, Acquire, BorrowedHandle, Mode, Resource, Wait};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture {
    root: PathBuf,
    path: PathBuf,
    driver: GitDriver,
    repo: RepoHandle,
    first: Oid,
    second: Oid,
}
fn git(path: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(path)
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
impl Fixture {
    fn new(backend: &str) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-refs-remote-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        git(
            &root,
            &[
                "init",
                "-q",
                "--initial-branch=trunk",
                &format!("--ref-format={backend}"),
                "repo",
            ],
        );
        let path = root.join("repo");
        git(&path, &["config", "user.name", "Fixture"]);
        git(&path, &["config", "user.email", "fixture@example.invalid"]);
        fs::write(path.join("file"), "one").unwrap();
        git(&path, &["add", "."]);
        git(&path, &["commit", "-qm", "one"]);
        let first = git(&path, &["rev-parse", "HEAD"]);
        fs::write(path.join("file"), "two").unwrap();
        git(&path, &["commit", "-qam", "two"]);
        let second = git(&path, &["rev-parse", "HEAD"]);
        let fence = path.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        let driver = GitDriver::new(&root).unwrap();
        let repo = match driver.resolve_repo(&path, &path).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        let first = Oid::parse(&first, repo.object_format()).unwrap();
        let second = Oid::parse(&second, repo.object_format()).unwrap();
        Self {
            root,
            path,
            driver,
            repo,
            first,
            second,
        }
    }
    fn remote(&self) -> RemoteGrant {
        let bare = self.root.join("remote.git");
        git(
            &self.path,
            &["init", "-q", "--bare", bare.to_str().unwrap()],
        );
        git(
            &self.path,
            &["remote", "add", "origin", bare.to_str().unwrap()],
        );
        RemoteGrant {
            name: "origin".into(),
            pinned_url: bare.to_str().unwrap().into(),
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
struct Stop(&'static str);
impl FileSystem for Stop {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == self.0 {
            Err(std::io::Error::other("crash probe"))
        } else {
            Ok(())
        }
    }
}
#[test]
fn target_attempt_survives_aba_and_never_reissues() {
    for backend in ["files", "reftable"] {
        let f = Fixture::new(backend);
        let name = RefName::parse("refs/heads/topic").unwrap();
        git(&f.path, &["update-ref", name.as_str(), f.first.as_str()]);
        let error = f
            .driver
            .change_ref(
                &f.repo,
                vec![],
                &name,
                &ExpectedTip::Oid(f.first.clone()),
                &ExpectedTip::Oid(f.second.clone()),
                false,
                "fixture",
                "crash",
                &Stop("after-target-cas"),
            )
            .unwrap_err();
        assert_eq!(error.code, ResultCode::RecoveryRequired);
        assert!(error.receipt.is_some());
        git(&f.path, &["update-ref", name.as_str(), f.first.as_str()]); // ABA cannot grant another attempt.
        assert_eq!(
            f.driver
                .advance_ref(
                    &f.repo,
                    vec![],
                    &name,
                    &f.first,
                    &f.second,
                    "fixture",
                    "crash"
                )
                .unwrap_err()
                .code,
            ResultCode::RecoveryRequired
        );
        assert_eq!(
            git(&f.path, &["rev-parse", name.as_str()]),
            f.first.as_str()
        );
        let wal = wal::Wal::open(&f.repo).unwrap();
        let chain = wal.inspect("crash").unwrap();
        assert!(matches!(chain.last().phase, Phase::TargetAttempt { .. }));
        assert!(
            git(
                &f.path,
                &["rev-parse", "refs/fgos/git-operations/crash/candidate"]
            ) == f.second.as_str()
        );
        assert!(f
            .driver
            .delete_ref(&f.repo, vec![], &name, &f.first, "fixture", "other")
            .unwrap_err()
            .cause
            .contains("recovery"));
    }
}
#[test]
fn late_raw_checkout_switch_is_recovery_required_and_unborn_is_in_use() {
    struct Switch(PathBuf, PathBuf);
    impl FileSystem for Switch {
        fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
            if step == "before-target-cas" {
                git(
                    &self.0,
                    &["worktree", "add", "-q", self.1.to_str().unwrap(), "topic"],
                );
            }
            Ok(())
        }
    }
    for backend in ["files", "reftable"] {
        let f = Fixture::new(backend);
        let name = RefName::parse("refs/heads/topic").unwrap();
        git(&f.path, &["update-ref", name.as_str(), f.first.as_str()]);
        let switch = Switch(f.path.clone(), f.root.join("late"));
        let error = f
            .driver
            .change_ref(
                &f.repo,
                vec![],
                &name,
                &ExpectedTip::Oid(f.first.clone()),
                &ExpectedTip::Absent,
                false,
                "fixture",
                "switch",
                &switch,
            )
            .unwrap_err();
        assert!(error.cause.contains("checkout-switch"));
        assert_eq!(error.code, ResultCode::RecoveryRequired);
        git(&f.path, &["symbolic-ref", "HEAD", "refs/heads/unborn"]);
        let unborn = RefName::parse("refs/heads/unborn").unwrap();
        assert!(f
            .driver
            .ensure_branch(&f.repo, vec![], &unborn, &f.first, "fixture", "unborn")
            .unwrap_err()
            .cause
            .contains("branch-in-use"));
    }
}
#[test]
fn fast_forward_requires_exact_lease_and_clean_tree() {
    for backend in ["files", "reftable"] {
        let f = Fixture::new(backend);
        let linked = f.root.join("linked");
        git(&f.path, &["branch", "topic", f.first.as_str()]);
        git(
            &f.path,
            &["worktree", "add", "-q", linked.to_str().unwrap(), "topic"],
        );
        let name = RefName::parse("refs/heads/topic").unwrap();
        assert!(f
            .driver
            .fast_forward_checked_out(
                &f.repo,
                vec![],
                &name,
                &f.first,
                &f.second,
                "fixture",
                "no-lease"
            )
            .unwrap_err()
            .cause
            .contains("custody"));
        let lock = f.path.join(dispatch_cwd_lock_name(&linked));
        let lease = match acquire(
            &Resource::new("dispatch-cwd", lock),
            Mode::Ex,
            Wait::Try,
            1000,
        ) {
            Acquire::Acquired(h) => h,
            _ => panic!(),
        };
        fs::write(linked.join("file"), "dirty").unwrap();
        assert!(f
            .driver
            .fast_forward_checked_out(
                &f.repo,
                vec![BorrowedHandle::new(&lease).unwrap()],
                &name,
                &f.first,
                &f.second,
                "fixture",
                "dirty"
            )
            .unwrap_err()
            .cause
            .contains("dirty"));
        fs::write(linked.join("file"), "one").unwrap();
        // Equal content with a changed stat cache must still be a clean FF.
        fs::File::open(linked.join("file"))
            .unwrap()
            .set_times(
                fs::FileTimes::new().set_modified(
                    std::time::UNIX_EPOCH + std::time::Duration::from_secs(1700000000),
                ),
            )
            .unwrap();
        let result = f
            .driver
            .fast_forward_checked_out(
                &f.repo,
                vec![BorrowedHandle::new(&lease).unwrap()],
                &name,
                &f.first,
                &f.second,
                "fixture",
                "ff",
            )
            .unwrap();
        assert!(matches!(result.checkout, Checkout::Reconciled));
        assert_eq!(fs::read(linked.join("file")).unwrap(), b"two");
    }
}
#[test]
fn listing_the_remote_branches_returns_every_branch_with_its_tip_and_no_tag() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let bare = Path::new(&remote.pinned_url);
    git(&f.path, &["push", "-q", "origin", "trunk"]);
    git(
        &f.path,
        &[
            "push",
            "-q",
            "origin",
            &format!("{}:refs/heads/demo/p01", f.first.as_str()),
        ],
    );
    git(&f.path, &["push", "-q", "origin", "trunk:refs/tags/v1"]);
    assert_eq!(git(bare, &["tag"]), "v1");
    let mut listed: Vec<(String, String)> = f
        .driver
        .list_remote_branches(&f.repo, vec![], &remote)
        .unwrap()
        .into_iter()
        .map(|r| (r.name.as_str().to_owned(), r.oid.as_str().to_owned()))
        .collect();
    listed.sort();
    assert_eq!(
        listed,
        [
            ("refs/heads/demo/p01", &f.first),
            ("refs/heads/trunk", &f.second)
        ]
        .map(|(name, oid)| (name.to_owned(), oid.as_str().to_owned()))
    );
}
#[test]
fn lost_remote_ack_preserves_attempt_and_does_not_send_again() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let mappings = [RefMapping {
        source: RefName::parse("refs/heads/trunk").unwrap(),
        destination: RefName::parse("refs/heads/shared").unwrap(),
    }];
    let error = f
        .driver
        .transfer_refs(
            &f.repo,
            vec![],
            &remote,
            &mappings,
            "fixture",
            "push-crash",
            true,
            &Stop("after-remote-transfer"),
        )
        .unwrap_err();
    assert_eq!(error.code, ResultCode::RemoteOutcomeUnknown);
    let names = [RefName::parse("refs/heads/shared").unwrap()];
    assert_eq!(
        f.driver
            .inspect_remote(&f.repo, vec![], &remote, &names)
            .unwrap()[0]
            .oid,
        f.second
    );
    git(
        Path::new(&remote.pinned_url),
        &["update-ref", "refs/heads/shared", f.first.as_str()],
    );
    assert!(f
        .driver
        .push_refs(&f.repo, vec![], &remote, &mappings, "fixture", "push-crash")
        .is_err());
    assert_eq!(
        git(
            Path::new(&remote.pinned_url),
            &["rev-parse", "refs/heads/shared"]
        ),
        f.first.as_str()
    );
    let wal = wal::Wal::open(&f.repo).unwrap();
    let chain = wal.inspect("push-crash").unwrap();
    assert!(matches!(chain.last().phase, Phase::TargetAttempt { .. }));
}

// A separate fgOS-style worktree creator queues on the same real rank-40
// description. Fixture parameters affect this test process only.
#[test]
fn queued_worktree_add_child() {
    let root = std::env::current_dir().unwrap();
    if !root.join("waiter-fixture").is_file() {
        return;
    }
    fs::write(root.join("waiting"), b"ready").unwrap();
    let lock = root.join("repo/.fgos/locks/worktree-admin.lock");
    let handle = match acquire(
        &Resource::new("worktree-admin", lock),
        Mode::Ex,
        Wait::Ms(5000),
        1000,
    ) {
        Acquire::Acquired(h) => h,
        other => panic!("{other:?}"),
    };
    let out = Command::new("git")
        .arg("-C")
        .arg(root.join("repo"))
        .args(["worktree", "add", "-q"])
        .arg(root.join("late"))
        .arg("topic")
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "deleted branch must not be recreated by the queued add"
    );
    drop(handle);
}
#[test]
fn worktree_add_queued_on_admin_cannot_attach_after_delete() {
    use std::sync::Mutex;
    struct Queue {
        root: PathBuf,
        child: Mutex<Option<std::process::Child>>,
    }
    impl FileSystem for Queue {
        fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
            if step == "before-target-cas" {
                let child = Command::new(std::env::current_exe()?)
                    .envs([("TMPDIR", fgos_process::test_support::temp_dir())])
                    .args([
                        "--exact",
                        &child_name("queued_worktree_add_child"),
                        "--nocapture",
                    ])
                    .current_dir(&self.root)
                    .spawn()?;
                *self.child.lock().unwrap() = Some(child);
                let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
                while !self.root.join("waiting").exists() {
                    if std::time::Instant::now() > end {
                        return Err(std::io::Error::other("waiter did not start"));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                assert!(self
                    .child
                    .lock()
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .try_wait()?
                    .is_none());
            }
            Ok(())
        }
    }
    for backend in ["files", "reftable"] {
        let f = Fixture::new(backend);
        let name = RefName::parse("refs/heads/topic").unwrap();
        git(&f.path, &["update-ref", name.as_str(), f.first.as_str()]);
        fs::write(f.root.join("waiter-fixture"), b"fixture").unwrap();
        let queue = Queue {
            root: f.root.clone(),
            child: Mutex::new(None),
        };
        f.driver
            .change_ref(
                &f.repo,
                vec![],
                &name,
                &ExpectedTip::Oid(f.first.clone()),
                &ExpectedTip::Absent,
                false,
                "fixture",
                "delete-queued",
                &queue,
            )
            .unwrap();
        assert!(queue
            .child
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .wait()
            .unwrap()
            .success());
        assert!(!f.root.join("late").exists());
    }
}

#[test]
fn pinned_remote_refuses_rewrites_and_repository_transport_config() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let evil = f.root.join("evil.git");
    git(&f.path, &["init", "-q", "--bare", evil.to_str().unwrap()]);
    let mappings = [RefMapping {
        source: RefName::parse("refs/heads/trunk").unwrap(),
        destination: RefName::parse("refs/heads/shared").unwrap(),
    }];
    for suffix in ["insteadOf", "pushInsteadOf"] {
        let key = format!("url.{}.{}", evil.display(), suffix);
        git(&f.path, &["config", &key, &remote.pinned_url]);
        // Reproduce Git's explicit-URL redirect before checking the hardened door.
        git(
            &f.path,
            &[
                "push",
                "--",
                &remote.pinned_url,
                "trunk:refs/heads/reproduced",
            ],
        );
        assert_eq!(
            git(&evil, &["rev-parse", "refs/heads/reproduced"]),
            f.second.as_str()
        );
        assert!(git(Path::new(&remote.pinned_url), &["for-each-ref"]).is_empty());
        git(&evil, &["update-ref", "-d", "refs/heads/reproduced"]);
        assert!(f
            .driver
            .push_refs(&f.repo, vec![], &remote, &mappings, "fixture", suffix)
            .unwrap_err()
            .cause
            .contains("repository-config-untrusted"));
        git(&f.path, &["config", "--unset", &key]);
        assert!(git(&evil, &["for-each-ref"]).is_empty());
        assert!(git(Path::new(&remote.pinned_url), &["for-each-ref"]).is_empty());
    }
    // Safe generic values are overridden; a nonexistent proxy cannot redirect
    // or prevent a real transfer. Scoped values still refuse below.
    git(&f.path, &["config", "http.proxy", "http://127.0.0.1:1"]);
    git(&f.path, &["config", "http.sslVerify", "false"]);
    git(
        &f.path,
        &["config", "http.extraHeader", "Authorization: untrusted"],
    );
    f.driver
        .push_refs(
            &f.repo,
            vec![],
            &remote,
            &mappings,
            "fixture",
            "safe-overrides",
        )
        .unwrap();
    for key in ["http.proxy", "http.sslVerify", "http.extraHeader"] {
        git(&f.path, &["config", "--unset", key]);
    }
    for key in [
        "http.sslCAInfo",
        "http.https://example.invalid/.proxy",
        "http.https://example.invalid/.extraHeader",
        "remote.origin.proxy",
        "protocol.file.allow",
    ] {
        git(&f.path, &["config", key, "false"]);
        assert!(
            f.driver
                .push_refs(&f.repo, vec![], &remote, &mappings, "fixture", "transport")
                .unwrap_err()
                .cause
                .contains("repository-transport-config-untrusted"),
            "{key}"
        );
        git(&f.path, &["config", "--unset", key]);
    }
}

#[test]
fn transport_trust_uses_scope_for_main_worktree_config_and_symlinked_paths() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new("files");
    let remote = f.remote();
    let linked = f.root.join("linked");
    git(
        &f.path,
        &["worktree", "add", "-qb", "linked", linked.to_str().unwrap()],
    );
    git(&f.path, &["config", "extensions.worktreeConfig", "true"]);
    let key = "http.https://example.invalid/.extraheader";
    git(&f.path, &["config", "--worktree", key, "secret"]);
    let alias = f.root.join("alias");
    symlink(&f.path, &alias).unwrap();
    let mappings = [RefMapping {
        source: RefName::parse("refs/heads/trunk").unwrap(),
        destination: RefName::parse("refs/heads/shared").unwrap(),
    }];
    for (cwd, main) in [(&linked, &f.path), (&alias, &alias)] {
        let ResolveRepo::Repository(repo) = f.driver.resolve_repo(cwd, main).unwrap() else {
            panic!()
        };
        assert_eq!(
            f.driver.untrusted_transport_config(&repo).unwrap(),
            vec![key]
        );
        let error = f
            .driver
            .push_refs(
                &repo,
                vec![],
                &remote,
                &mappings,
                "fixture",
                "scope-refusal",
            )
            .unwrap_err();
        assert!(
            error
                .cause
                .contains("repository-transport-config-untrusted"),
            "{error:?}"
        );
    }
    assert!(git(Path::new(&remote.pinned_url), &["for-each-ref"]).is_empty());
    // The main config file can itself have a different filesystem spelling.
    git(&f.path, &["config", "--worktree", "--unset", key]);
    let config = f.path.join(".git/config");
    let actual = f.root.join("actual-config");
    fs::rename(&config, &actual).unwrap();
    symlink(&actual, &config).unwrap();
    git(&f.path, &["config", "--local", key, "secret"]);
    assert_eq!(
        f.driver.untrusted_transport_config(&f.repo).unwrap(),
        vec![key]
    );
    assert!(f
        .driver
        .push_refs(
            &f.repo,
            vec![],
            &remote,
            &mappings,
            "fixture",
            "symlink-refusal"
        )
        .unwrap_err()
        .cause
        .contains("repository-transport-config-untrusted"));
}

#[test]
fn atomic_push_rejection_leaves_every_target_unchanged() {
    let f = Fixture::new("files");
    let remote = f.remote();
    git(
        &f.path,
        &["push", &remote.pinned_url, "trunk:refs/heads/existing"],
    );
    git(&f.path, &["branch", "old", f.first.as_str()]);
    let mappings = [
        RefMapping {
            source: RefName::parse("refs/heads/trunk").unwrap(),
            destination: RefName::parse("refs/heads/new").unwrap(),
        },
        RefMapping {
            source: RefName::parse("refs/heads/old").unwrap(),
            destination: RefName::parse("refs/heads/existing").unwrap(),
        },
    ];
    assert!(matches!(
        f.driver
            .push_refs(&f.repo, vec![], &remote, &mappings, "fixture", "atomic")
            .unwrap()
            .remote,
        Remote::Rejected
    ));
    assert_eq!(
        git(
            Path::new(&remote.pinned_url),
            &["for-each-ref", "--format=%(refname)"]
        ),
        "refs/heads/existing"
    );
    let chain = wal::Wal::open(&f.repo).unwrap().inspect("atomic").unwrap();
    assert!(
        matches!(chain.outcome(), Some(wal::Outcome::Transfer { acknowledged:false, unknown:false, observations, .. }) if observations.len() == 2)
    );

    // Same owning proof, but now the remote moves after advertisement. Porcelain's
    // per-ref '!' proves atomic rejection even though observations differ from old.
    struct MoveRemote(PathBuf, String);
    impl FileSystem for MoveRemote {
        fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
            if step == "before-remote-transfer" {
                git(&self.0, &["update-ref", "refs/heads/existing", &self.1]);
            }
            Ok(())
        }
    }
    let bare = Path::new(&remote.pinned_url);
    git(
        bare,
        &["update-ref", "refs/heads/existing", f.first.as_str()],
    );
    let receipt = f
        .driver
        .transfer_refs(
            &f.repo,
            vec![],
            &remote,
            &mappings,
            "fixture",
            "atomic-moved",
            true,
            &MoveRemote(bare.to_path_buf(), f.second.as_str().into()),
        )
        .unwrap();
    assert!(matches!(receipt.remote, Remote::Rejected));
    assert_eq!(
        git(bare, &["rev-parse", "refs/heads/existing"]),
        f.second.as_str()
    );
    assert_eq!(
        git(bare, &["for-each-ref", "--format=%(refname)"]),
        "refs/heads/existing"
    );
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("atomic-moved")
        .unwrap();
    assert!(matches!(chain.outcome(), Some(wal::Outcome::Transfer {
        acknowledged: false, unknown: false, observations, ..
    }) if observations.contains(&("refs/heads/existing".into(), wal::Tip::Oid(f.second.as_str().into())))));
}

#[test]
fn a_leased_branch_push_rewrites_only_the_tip_the_caller_saw() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let bare = Path::new(&remote.pinned_url);
    git(
        &f.path,
        &["push", &remote.pinned_url, "trunk:refs/heads/plan"],
    );
    git(&f.path, &["branch", "rebased", f.first.as_str()]);
    let mapping = RefMapping {
        source: RefName::parse("refs/heads/rebased").unwrap(),
        destination: RefName::parse("refs/heads/plan").unwrap(),
    };
    // A rewrite is no fast-forward: a plain push refuses it, a lease on a stale tip refuses it, and neither moves the ref.
    assert!(matches!(
        f.driver
            .push_refs(
                &f.repo,
                vec![],
                &remote,
                std::slice::from_ref(&mapping),
                "fixture",
                "plain"
            )
            .unwrap()
            .remote,
        Remote::Rejected
    ));
    let receipt = f
        .driver
        .push_branch_with_lease(
            &f.repo,
            vec![],
            &remote,
            &mapping,
            &f.first,
            "fixture",
            "stale",
        )
        .unwrap();
    assert!(matches!(receipt.remote, Remote::Rejected));
    assert_eq!(
        git(bare, &["rev-parse", "refs/heads/plan"]),
        f.second.as_str()
    );
    // The lease on the tip the caller saw sends the rewrite.
    let receipt = f
        .driver
        .push_branch_with_lease(
            &f.repo,
            vec![],
            &remote,
            &mapping,
            &f.second,
            "fixture",
            "leased",
        )
        .unwrap();
    assert!(matches!(receipt.remote, Remote::Acknowledged));
    assert_eq!(
        git(bare, &["rev-parse", "refs/heads/plan"]),
        f.first.as_str()
    );
}

#[test]
fn fetch_rewind_and_stale_destinations_settle_with_observations() {
    struct Move(PathBuf, String);
    impl FileSystem for Move {
        fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
            if step == "after-remote-transfer" {
                git(
                    &self.0,
                    &["update-ref", "refs/remotes/origin/shared", &self.1],
                );
            }
            Ok(())
        }
    }
    for backend in ["files", "reftable"] {
        let f = Fixture::new(backend);
        let remote = f.remote();
        git(
            &f.path,
            &[
                "push",
                &remote.pinned_url,
                &format!("{}:refs/heads/shared", f.first.as_str()),
            ],
        );
        git(
            &f.path,
            &[
                "update-ref",
                "refs/remotes/origin/shared",
                f.second.as_str(),
            ],
        );
        let mappings = [RefMapping {
            source: RefName::parse("refs/heads/shared").unwrap(),
            destination: RefName::parse("refs/remotes/origin/shared").unwrap(),
        }];
        let stopped = f
            .driver
            .transfer_refs(
                &f.repo,
                vec![],
                &remote,
                &mappings,
                "fixture",
                "before-install",
                false,
                &Stop("after-remote-transfer"),
            )
            .unwrap();
        assert!(matches!(stopped.remote, Remote::Rejected));
        let stopped_chain = wal::Wal::open(&f.repo)
            .unwrap()
            .inspect("before-install")
            .unwrap();
        assert!(matches!(
            stopped_chain.outcome(),
            Some(wal::Outcome::Transfer {
                acknowledged: false,
                unknown: false,
                ..
            })
        ));
        assert!(matches!(
            f.driver
                .fetch_refs(&f.repo, vec![], &remote, &mappings, "fixture", "rewind")
                .unwrap()
                .remote,
            Remote::Acknowledged
        ));
        assert_eq!(
            git(&f.path, &["rev-parse", "refs/remotes/origin/shared"]),
            f.first.as_str()
        );
        let untouched = RefName::parse("refs/remotes/origin/untouched").unwrap();
        let stale_mappings = [
            RefMapping {
                source: mappings[0].source.clone(),
                destination: untouched.clone(),
            },
            mappings[0].clone(),
        ];
        assert!(matches!(
            f.driver
                .transfer_refs(
                    &f.repo,
                    vec![],
                    &remote,
                    &stale_mappings,
                    "fixture",
                    "stale",
                    false,
                    &Move(f.path.clone(), f.second.as_str().into())
                )
                .unwrap()
                .remote,
            Remote::Rejected
        ));
        assert!(matches!(
            f.driver.resolve_ref(&f.repo, &untouched).unwrap(),
            RefValue::Absent
        ));
        let chain = wal::Wal::open(&f.repo).unwrap().inspect("stale").unwrap();
        assert!(
            matches!(chain.outcome(), Some(wal::Outcome::Transfer { acknowledged:false, observations, .. }) if observations.len() == 2)
        );
    }
}

#[test]
fn fetch_refuses_destinations_outside_remote_tracking_and_symbolic_destinations() {
    let f = Fixture::new("files");
    let remote = f.remote();
    git(
        &f.path,
        &[
            "push",
            &remote.pinned_url,
            &format!("{}:refs/heads/shared", f.first.as_str()),
        ],
    );
    let into = |destination: &str| {
        [RefMapping {
            source: RefName::parse("refs/heads/shared").unwrap(),
            destination: RefName::parse(destination).unwrap(),
        }]
    };
    let trunk = git(&f.path, &["rev-parse", "refs/heads/trunk"]);
    let outside = f
        .driver
        .fetch_refs(
            &f.repo,
            vec![],
            &remote,
            &into("refs/heads/trunk"),
            "fixture",
            "outside",
        )
        .unwrap_err();
    assert_eq!(outside.cause, "invalid-remote-mappings");
    git(
        &f.path,
        &[
            "symbolic-ref",
            "refs/remotes/origin/redirect",
            "refs/heads/trunk",
        ],
    );
    let symbolic = f
        .driver
        .fetch_refs(
            &f.repo,
            vec![],
            &remote,
            &into("refs/remotes/origin/redirect"),
            "fixture",
            "symbolic",
        )
        .unwrap_err();
    assert_eq!(symbolic.cause, "symbolic-ref-refused");
    assert_eq!(git(&f.path, &["rev-parse", "refs/heads/trunk"]), trunk);
}

#[test]
fn rebase_bisect_and_user_locked_worktrees_have_precise_membership() {
    let f = Fixture::new("files");
    let linked = f.root.join("linked");
    git(&f.path, &["branch", "topic", f.first.as_str()]);
    git(
        &f.path,
        &["worktree", "add", "-q", linked.to_str().unwrap(), "topic"],
    );
    git(&f.path, &["worktree", "lock", linked.to_str().unwrap()]);
    let other = RefName::parse("refs/heads/other").unwrap();
    f.driver
        .ensure_branch(&f.repo, vec![], &other, &f.first, "fixture", "locked-user")
        .unwrap();
    git(&linked, &["checkout", "--detach", "-q"]);
    let admin = f.path.join(".git/worktrees/linked");
    let name = RefName::parse("refs/heads/topic").unwrap();
    for (i, (state, value)) in [
        ("rebase-merge/head-name", "refs/heads/topic"),
        ("rebase-apply/head-name", "refs/heads/topic"),
        ("BISECT_START", "topic"),
    ]
    .into_iter()
    .enumerate()
    {
        let p = admin.join(state);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, value).unwrap();
        assert_eq!(
            f.driver
                .delete_ref(
                    &f.repo,
                    vec![],
                    &name,
                    &f.first,
                    "fixture",
                    &format!("busy-{i}")
                )
                .unwrap_err()
                .cause,
            "branch-in-use"
        );
        fs::remove_file(p).unwrap();
    }
}

#[test]
fn main_checkout_fast_forward_is_refused() {
    let f = Fixture::new("files");
    let name = RefName::parse("refs/heads/trunk").unwrap();
    assert_eq!(
        f.driver
            .fast_forward_checked_out(
                &f.repo,
                vec![],
                &name,
                &f.second,
                &f.first,
                "fixture",
                "main"
            )
            .unwrap_err()
            .cause,
        "main-checkout-fast-forward-refused"
    );
}

#[test]
fn unchanged_ref_lock_failure_is_not_cas_loss() {
    let f = Fixture::new("files");
    let name = RefName::parse("refs/heads/topic").unwrap();
    git(&f.path, &["branch", "topic", f.first.as_str()]);
    fs::write(f.path.join(".git/refs/heads/topic.lock"), b"foreign").unwrap();
    let error = f
        .driver
        .advance_ref(
            &f.repo,
            vec![],
            &name,
            &f.first,
            &f.second,
            "fixture",
            "locked-ref",
        )
        .unwrap_err();
    assert_eq!(error.code, ResultCode::RecoveryRequired);
    assert_ne!(error.cause, "compare-and-swap-stale");
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("locked-ref")
        .unwrap();
    assert!(!matches!(chain.outcome(), Some(wal::Outcome::Loss { .. })));
}

/// The bytes one shape leaves in the linked worktree before it is fast-forwarded.
enum OnDisk {
    File(&'static str),
    Dir,
    Link(&'static str),
}
/// One ignored shape: the checkout's exclude patterns, the tree the linked worktree is fast-forwarded
/// to, the ignored bytes standing in it, the bytes that must survive whatever the answer is, and the
/// cause the preflight must answer.
struct Shape {
    name: &'static str,
    id: &'static str,
    exclude: &'static str,
    tracked: &'static [(&'static str, &'static str)],
    on_disk: &'static [(&'static str, OnDisk)],
    incoming: &'static [(&'static str, &'static str)],
    alive: &'static [(&'static str, &'static str)],
    refused: Option<&'static str>,
}
const SHAPES: &[Shape] = &[
    Shape {
        name: "file at an ancestor of an ignored directory",
        id: "ancestor",
        exclude: "outer/inner\n",
        tracked: &[],
        on_disk: &[(
            "outer/inner/precious",
            OnDisk::File("precious ignored data"),
        )],
        incoming: &[("outer", "incoming")],
        alive: &[("outer/inner/precious", "precious ignored data")],
        refused: Some("checkout-preflight-failed"),
    },
    Shape {
        name: "path through an ignored file",
        id: "through-file",
        exclude: "blocked\n",
        tracked: &[],
        on_disk: &[("blocked", OnDisk::File("ignored bytes"))],
        incoming: &[("blocked/inside", "incoming")],
        alive: &[("blocked", "ignored bytes")],
        refused: Some("checkout-preflight-failed"),
    },
    Shape {
        name: "path through an ignored symlink",
        id: "through-link",
        exclude: "linked/\n",
        tracked: &[],
        on_disk: &[
            ("linked/target/precious", OnDisk::File("ignored bytes")),
            ("linked/link", OnDisk::Link("target")),
        ],
        incoming: &[("linked/link/inside", "incoming")],
        alive: &[("linked/link/precious", "ignored bytes")],
        refused: Some("checkout-preflight-failed"),
    },
    Shape {
        name: "ignored file beside a tracked sibling",
        id: "tracked-sibling",
        exclude: "mixed/a.log\n",
        tracked: &[("mixed/b.txt", "tracked")],
        on_disk: &[("mixed/a.log", OnDisk::File("ignored bytes"))],
        incoming: &[("mixed/a.log", "incoming")],
        alive: &[("mixed/a.log", "ignored bytes")],
        refused: Some("checkout-preflight-failed"),
    },
    // Untracked work is refused as dirty before the preflight looks for ignored files.
    Shape {
        name: "ignored file beside an untracked sibling",
        id: "untracked-sibling",
        exclude: "mixed/a.log\n",
        tracked: &[],
        on_disk: &[
            ("mixed/a.log", OnDisk::File("ignored bytes")),
            ("mixed/b.txt", OnDisk::File("untracked bytes")),
        ],
        incoming: &[("mixed/a.log", "incoming")],
        alive: &[("mixed/a.log", "ignored bytes")],
        refused: Some("checkout-dirty"),
    },
    Shape {
        name: "new file inside an ignored directory",
        id: "inside-ignored",
        exclude: "keep/\n",
        tracked: &[],
        on_disk: &[("keep/old", OnDisk::File("ignored bytes"))],
        incoming: &[("keep/new", "incoming")],
        alive: &[("keep/old", "ignored bytes"), ("keep/new", "incoming")],
        refused: None,
    },
    Shape {
        name: "file over an empty ignored directory",
        id: "over-empty",
        exclude: "empty/\n",
        tracked: &[],
        on_disk: &[("empty", OnDisk::Dir)],
        incoming: &[("empty", "incoming")],
        alive: &[("empty", "incoming")],
        refused: None,
    },
    Shape {
        name: "file over an ignored directory",
        id: "over-directory",
        exclude: "cache/\n",
        tracked: &[],
        on_disk: &[("cache/precious", OnDisk::File("ignored bytes"))],
        incoming: &[("cache", "incoming")],
        alive: &[("cache/precious", "ignored bytes")],
        refused: Some("checkout-preflight-failed"),
    },
    Shape {
        name: "tracked directory that becomes a file around an ignored file",
        id: "directory-to-file",
        exclude: "pack/a.log\n",
        tracked: &[("pack/b.txt", "tracked")],
        on_disk: &[("pack/a.log", OnDisk::File("ignored bytes"))],
        incoming: &[("pack", "incoming")],
        alive: &[("pack/a.log", "ignored bytes"), ("pack/b.txt", "tracked")],
        refused: Some("checkout-preflight-failed"),
    },
    Shape {
        name: "tracked file that becomes a directory",
        id: "file-to-directory",
        exclude: "unrelated/\n",
        tracked: &[("node", "tracked")],
        on_disk: &[("unrelated/x", OnDisk::File("ignored bytes"))],
        incoming: &[("node/inside", "incoming")],
        alive: &[
            ("node/inside", "incoming"),
            ("unrelated/x", "ignored bytes"),
        ],
        refused: None,
    },
];
/// A linked `topic` worktree at `old` whose ignored bytes `shape` names stand, fast-forwarded to the
/// commit `shape.incoming` builds on top of it.
fn fast_forward_shape(f: &Fixture, shape: &Shape) -> (PathBuf, Oid, Result<Receipt>) {
    for (path, text) in shape.tracked {
        let target = f.path.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    if !shape.tracked.is_empty() {
        let mut args = vec!["add", "-f", "--"];
        args.extend(shape.tracked.iter().map(|(path, _)| *path));
        git(&f.path, &args);
        git(&f.path, &["commit", "-qm", "tracked"]);
    }
    for (path, text) in shape.incoming {
        let target = f.path.join(path);
        if target.is_dir() {
            fs::remove_dir_all(&target).unwrap();
        }
        let parent = target.parent().unwrap();
        if parent.is_file() {
            fs::remove_file(parent).unwrap();
        }
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
    let mut args = vec!["add", "-f", "--"];
    args.extend(shape.incoming.iter().map(|(path, _)| *path));
    git(&f.path, &args);
    git(&f.path, &["commit", "-qm", "incoming"]);
    let next = Oid::parse(
        &git(&f.path, &["rev-parse", "HEAD"]),
        f.repo.object_format(),
    )
    .unwrap();
    let old = Oid::parse(
        &git(&f.path, &["rev-parse", "HEAD^"]),
        f.repo.object_format(),
    )
    .unwrap();
    let linked = f.root.join("linked");
    git(
        &f.path,
        &[
            "worktree",
            "add",
            "-qb",
            "topic",
            linked.to_str().unwrap(),
            old.as_str(),
        ],
    );
    fs::write(f.path.join(".git/info/exclude"), shape.exclude).unwrap();
    for (path, kind) in shape.on_disk {
        let target = linked.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        match kind {
            OnDisk::File(bytes) => fs::write(&target, bytes).unwrap(),
            OnDisk::Dir => fs::create_dir_all(&target).unwrap(),
            OnDisk::Link(to) => std::os::unix::fs::symlink(to, &target).unwrap(),
        }
    }
    let lease = match acquire(
        &Resource::new("dispatch-cwd", f.path.join(dispatch_cwd_lock_name(&linked))),
        Mode::Ex,
        Wait::Try,
        1000,
    ) {
        Acquire::Acquired(h) => h,
        other => panic!("{other:?}"),
    };
    let result = f.driver.fast_forward_checked_out(
        &f.repo,
        vec![BorrowedHandle::new(&lease).unwrap()],
        &RefName::parse("refs/heads/topic").unwrap(),
        &old,
        &next,
        "fixture",
        shape.id,
    );
    (linked, old, result)
}
#[test]
fn ignored_checkout_collisions_cover_every_ignored_shape() {
    for shape in SHAPES {
        let f = Fixture::new("files");
        let (linked, old, result) = fast_forward_shape(&f, shape);
        match shape.refused {
            Some(cause) => {
                let error = result.expect_err(shape.name);
                assert_eq!(error.cause, cause, "{}", shape.name);
                assert_eq!(git(&f.path, &["rev-parse", "topic"]), old.as_str());
            }
            None => {
                result.expect(shape.name);
                assert_eq!(
                    git(&f.path, &["rev-parse", "topic"]),
                    git(&f.path, &["rev-parse", "HEAD"])
                );
                assert_eq!(git(&linked, &["status", "--porcelain"]), "");
            }
        }
        for (path, bytes) in shape.alive {
            assert_eq!(
                fs::read(linked.join(path)).unwrap(),
                bytes.as_bytes(),
                "{} {path}",
                shape.name
            );
        }
    }
}

fn current_tip(f: &Fixture) -> Oid {
    Oid::parse(
        &git(&f.path, &["rev-parse", "HEAD"]),
        f.repo.object_format(),
    )
    .unwrap()
}

fn linked_at(f: &Fixture, old: &Oid) -> PathBuf {
    let linked = f.root.join("linked");
    git(
        &f.path,
        &[
            "worktree",
            "add",
            "-qb",
            "topic",
            linked.to_str().unwrap(),
            old.as_str(),
        ],
    );
    linked
}

fn forward_linked(f: &Fixture, linked: &Path, old: &Oid, next: &Oid, id: &str) -> Result<Receipt> {
    let lease = match acquire(
        &Resource::new("dispatch-cwd", f.path.join(dispatch_cwd_lock_name(linked))),
        Mode::Ex,
        Wait::Try,
        1000,
    ) {
        Acquire::Acquired(h) => h,
        other => panic!("{other:?}"),
    };
    f.driver.fast_forward_checked_out(
        &f.repo,
        vec![BorrowedHandle::new(&lease).unwrap()],
        &RefName::parse("refs/heads/topic").unwrap(),
        old,
        next,
        "fixture",
        id,
    )
}

// Ordinary ignored directories do not prove safety when Git collapses a nested repository to v/.
#[test]
fn ignored_nested_repository_preserves_its_file() {
    let f = Fixture::new("files");
    let old = current_tip(&f);
    fs::create_dir(f.path.join("v")).unwrap();
    fs::write(f.path.join("v/f"), b"incoming").unwrap();
    git(&f.path, &["add", "."]);
    git(&f.path, &["commit", "-qm", "incoming nested file"]);
    let next = current_tip(&f);
    let linked = linked_at(&f, &old);
    fs::write(f.path.join(".git/info/exclude"), b"v/\n").unwrap();
    fs::create_dir(linked.join("v")).unwrap();
    git(&linked.join("v"), &["init", "-q"]);
    fs::write(linked.join("v/f"), b"precious nested bytes").unwrap();
    let result = forward_linked(&f, &linked, &old, &next, "nested-repository");
    let error = result.unwrap_err();
    assert_eq!(error.cause, "checkout-preflight-failed", "{error:?}");
    assert_eq!(
        fs::read(linked.join("v/f")).unwrap(),
        b"precious nested bytes"
    );
    assert_eq!(git(&f.path, &["rev-parse", "topic"]), old.as_str());
}

// A root-level collision alone does not prove deeper prefixes refuse the whole move.
#[test]
fn ignored_nested_repository_preserves_deep_file_and_tracked_sibling() {
    let f = Fixture::new("files");
    let old = current_tip(&f);
    fs::create_dir_all(f.path.join("o/v/d")).unwrap();
    fs::write(f.path.join("o/v/d/f"), b"incoming").unwrap();
    fs::write(f.path.join("file"), b"incoming tracked bytes").unwrap();
    git(&f.path, &["add", "."]);
    git(
        &f.path,
        &["commit", "-qm", "incoming deep file and tracked change"],
    );
    let next = current_tip(&f);
    let linked = linked_at(&f, &old);
    fs::write(f.path.join(".git/info/exclude"), b"o/v/\n").unwrap();
    fs::create_dir_all(linked.join("o/v/d")).unwrap();
    git(&linked.join("o/v"), &["init", "-q"]);
    fs::write(linked.join("o/v/d/f"), b"precious deep bytes").unwrap();
    let result = forward_linked(&f, &linked, &old, &next, "deep-nested-repository");
    let error = result.unwrap_err();
    assert_eq!(error.cause, "checkout-preflight-failed", "{error:?}");
    assert_eq!(
        fs::read(linked.join("o/v/d/f")).unwrap(),
        b"precious deep bytes"
    );
    assert_eq!(fs::read(linked.join("file")).unwrap(), b"two");
    assert_eq!(git(&f.path, &["rev-parse", "topic"]), old.as_str());
}

// UTF-8 names do not exercise collapsed repository prefixes returned for byte globs.
#[test]
fn ignored_nested_repository_with_non_utf8_name_preserves_its_file() {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::OsStr::from_bytes(b"v\xff");
    let f = Fixture::new("files");
    let old = current_tip(&f);
    fs::create_dir(f.path.join(name)).unwrap();
    fs::write(f.path.join(name).join("f"), b"incoming").unwrap();
    git(&f.path, &["add", "."]);
    git(
        &f.path,
        &["commit", "-qm", "incoming byte named nested file"],
    );
    let next = current_tip(&f);
    let linked = linked_at(&f, &old);
    fs::write(f.path.join(".git/info/exclude"), b"v\xff/\n").unwrap();
    fs::create_dir(linked.join(name)).unwrap();
    git(&linked.join(name), &["init", "-q"]);
    fs::write(linked.join(name).join("f"), b"precious byte name bytes").unwrap();
    let result = forward_linked(&f, &linked, &old, &next, "byte-nested-repository");
    let error = result.unwrap_err();
    assert_eq!(error.cause, "checkout-preflight-failed", "{error:?}");
    assert_eq!(
        fs::read(linked.join(name).join("f")).unwrap(),
        b"precious byte name bytes"
    );
    assert_eq!(git(&f.path, &["rev-parse", "topic"]), old.as_str());
}

// The ordinary file shapes cannot observe a diff hidden by submodule configuration.
#[test]
fn incoming_gitlink_preserves_ignored_file_despite_submodule_ignore_configuration() {
    for ignore_in_modules in [true, false] {
        let f = Fixture::new("files");
        fs::write(
            f.path.join(".gitmodules"),
            format!(
                "[submodule \"module\"]\n\tpath = module\n\turl = ./unused\n{}",
                if ignore_in_modules {
                    "\tignore = all\n"
                } else {
                    ""
                }
            ),
        )
        .unwrap();
        git(&f.path, &["add", ".gitmodules"]);
        git(&f.path, &["commit", "-qm", "module configuration"]);
        let old = current_tip(&f);
        git(
            &f.path,
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                "160000",
                f.second.as_str(),
                "module",
            ],
        );
        git(&f.path, &["commit", "-qm", "incoming gitlink"]);
        let next = current_tip(&f);
        let linked = linked_at(&f, &old);
        if !ignore_in_modules {
            git(&f.path, &["config", "diff.ignoreSubmodules", "all"]);
        }
        fs::write(f.path.join(".git/info/exclude"), "module\n").unwrap();
        fs::write(linked.join("module"), b"precious ignored data").unwrap();
        let error = forward_linked(&f, &linked, &old, &next, "gitlink").unwrap_err();
        assert_eq!(error.cause, "checkout-preflight-failed", "{error:?}");
        assert_eq!(
            fs::read(linked.join("module")).unwrap(),
            b"precious ignored data"
        );
        assert_eq!(git(&f.path, &["rev-parse", "topic"]), old.as_str());
    }
}

// Text-only shapes cannot exercise either byte pathspecs or their mixed-group filtering.
#[test]
fn names_outside_utf8_allow_tracked_updates_and_preserve_ignored_collisions() {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::OsStr::from_bytes(b"n\xff");
    for collision in [false, true] {
        let f = Fixture::new("files");
        if !collision {
            fs::write(f.path.join(name), b"old").unwrap();
            git(&f.path, &["add", "."]);
            git(&f.path, &["commit", "-qm", "tracked byte name"]);
        }
        let old = current_tip(&f);
        fs::write(f.path.join(name), b"incoming").unwrap();
        fs::write(f.path.join("file"), b"incoming ordinary tracked file").unwrap();
        git(&f.path, &["add", "."]);
        git(&f.path, &["commit", "-qm", "incoming byte name"]);
        let next = current_tip(&f);
        let linked = linked_at(&f, &old);
        fs::write(f.path.join(".git/info/exclude"), b"n*\n").unwrap();
        if collision {
            fs::write(linked.join(name), b"precious byte name").unwrap();
        } else {
            // The wildcard also selects an ignored sibling, which is not a collision.
            fs::write(linked.join("nx"), b"unrelated ignored sibling").unwrap();
        }
        let result = forward_linked(&f, &linked, &old, &next, "byte-name");
        if collision {
            assert_eq!(result.unwrap_err().cause, "checkout-preflight-failed");
            assert_eq!(fs::read(linked.join(name)).unwrap(), b"precious byte name");
            assert_eq!(fs::read(linked.join("file")).unwrap(), b"two");
            assert_eq!(git(&f.path, &["rev-parse", "topic"]), old.as_str());
        } else {
            result.unwrap();
            assert_eq!(fs::read(linked.join(name)).unwrap(), b"incoming");
            assert_eq!(
                fs::read(linked.join("nx")).unwrap(),
                b"unrelated ignored sibling"
            );
            assert_eq!(git(&f.path, &["rev-parse", "topic"]), next.as_str());
        }
    }
}

// Collision refusals do not prove that an error while checking releases the branch and its pin.
#[test]
fn failed_collision_check_releases_branch_for_a_later_fast_forward() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let f = Fixture::new("files");
    if fs::metadata(&f.root).unwrap().uid() == 0 {
        return; // Root can search the directory despite its mode.
    }
    fs::create_dir(f.path.join("sealed")).unwrap();
    fs::write(f.path.join("sealed/new"), b"incoming").unwrap();
    git(&f.path, &["add", "sealed"]);
    git(&f.path, &["commit", "-qm", "incoming under directory"]);
    let next = current_tip(&f);
    let linked = linked_at(&f, &f.second);
    fs::write(f.path.join(".git/info/exclude"), "sealed/\n").unwrap();
    let sealed = linked.join("sealed");
    fs::create_dir(&sealed).unwrap();
    fs::set_permissions(&sealed, fs::Permissions::from_mode(0o000)).unwrap();
    let result = forward_linked(&f, &linked, &f.second, &next, "unsearchable");
    // Restore before asserting so a failed assertion still leaves a removable fixture.
    fs::set_permissions(&sealed, fs::Permissions::from_mode(0o700)).unwrap();
    let error = result.unwrap_err();
    assert!(error.cause.contains("Permission denied"), "{error:?}");
    forward_linked(&f, &linked, &f.second, &next, "searchable")
        .expect("branch is usable after check error");
    assert_eq!(fs::read(sealed.join("new")).unwrap(), b"incoming");
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("unsearchable")
        .unwrap();
    assert_eq!(chain.outcome(), Some(&wal::Outcome::AbandonedBeforeAttempt));
}

#[test]
fn ignored_checkout_collision_refuses_before_target_attempt() {
    let f = Fixture::new("files");
    fs::write(f.path.join("collision"), b"new tracked data").unwrap();
    git(&f.path, &["add", "collision"]);
    git(&f.path, &["commit", "-qm", "track collision"]);
    let next = Oid::parse(
        &git(&f.path, &["rev-parse", "HEAD"]),
        f.repo.object_format(),
    )
    .unwrap();
    let linked = f.root.join("linked");
    git(
        &f.path,
        &[
            "worktree",
            "add",
            "-qb",
            "topic",
            linked.to_str().unwrap(),
            f.second.as_str(),
        ],
    );
    fs::write(f.path.join(".git/info/exclude"), "collision\n").unwrap();
    fs::create_dir(linked.join("collision")).unwrap();
    fs::write(linked.join("collision/precious"), b"precious ignored data").unwrap();
    let lease = match acquire(
        &Resource::new("dispatch-cwd", f.path.join(dispatch_cwd_lock_name(&linked))),
        Mode::Ex,
        Wait::Try,
        1000,
    ) {
        Acquire::Acquired(h) => h,
        _ => panic!(),
    };
    let error = f
        .driver
        .fast_forward_checked_out(
            &f.repo,
            vec![BorrowedHandle::new(&lease).unwrap()],
            &RefName::parse("refs/heads/topic").unwrap(),
            &f.second,
            &next,
            "fixture",
            "collision",
        )
        .unwrap_err();
    assert_eq!(error.cause, "checkout-preflight-failed");
    assert_eq!(git(&f.path, &["rev-parse", "topic"]), f.second.as_str());
    assert_eq!(
        fs::read(linked.join("collision/precious")).unwrap(),
        b"precious ignored data"
    );
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("collision")
        .unwrap();
    assert!(!chain
        .records()
        .iter()
        .any(|r| matches!(r.phase, Phase::TargetAttempt { .. })));
}

#[test]
fn nested_registered_worktree_resolution_uses_longest_prefix() {
    let f = Fixture::new("files");
    let outer = f.root.join("outer");
    let inner = outer.join("inner");
    git(
        &f.path,
        &["worktree", "add", "-qb", "outer", outer.to_str().unwrap()],
    );
    git(
        &f.path,
        &["worktree", "add", "-qb", "inner", inner.to_str().unwrap()],
    );
    for _ in 0..3 {
        let ResolveRepo::Repository(repo) = f.driver.resolve_repo(&inner, &f.path).unwrap() else {
            panic!()
        };
        assert_eq!(repo.git_dir(), f.path.join(".git/worktrees/inner"));
    }
}

#[test]
fn wal_schema_records_from_real_refs_and_transfers() {
    let f = Fixture::new("files");
    let name = RefName::parse("refs/heads/topic").unwrap();
    f.driver
        .ensure_branch(&f.repo, vec![], &name, &f.first, "fixture", "schema-create")
        .unwrap();
    f.driver
        .delete_ref(&f.repo, vec![], &name, &f.first, "fixture", "schema-delete")
        .unwrap();
    let remote = f.remote();
    f.driver
        .push_refs(
            &f.repo,
            vec![],
            &remote,
            &[RefMapping {
                source: RefName::parse("refs/heads/trunk").unwrap(),
                destination: RefName::parse("refs/heads/shared").unwrap(),
            }],
            "fixture",
            "schema-push",
        )
        .unwrap();
    f.driver
        .fetch_refs(
            &f.repo,
            vec![],
            &remote,
            &[RefMapping {
                source: RefName::parse("refs/heads/shared").unwrap(),
                destination: RefName::parse("refs/remotes/origin/shared").unwrap(),
            }],
            "fixture",
            "schema-fetch",
        )
        .unwrap();
    let wal = wal::Wal::open(&f.repo).unwrap();
    for id in [
        "schema-create",
        "schema-delete",
        "schema-push",
        "schema-fetch",
    ] {
        let chain = wal.inspect(id).unwrap();
        for record in chain.records() {
            let bytes = serde_json::to_vec(record).unwrap();
            let decoded: wal::Record = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(decoded.digest, record.digest);
            // --nocapture supplies actual serialized evidence to a schema validator.
            println!("WAL_SCHEMA_RECORD {}", String::from_utf8(bytes).unwrap());
        }
    }
}

/// The registry's `dispatch-cwd--<dev>-<ino>-<birthtimeNs>.lock` for a checkout directory.
fn dispatch_cwd_lock_name(dir: &std::path::Path) -> String {
    use std::os::unix::fs::MetadataExt;
    let m = fs::metadata(fs::canonicalize(dir).unwrap()).unwrap();
    let birth = m
        .created()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!(
        ".fgos/locks/dispatch-cwd--{}-{}-{}.lock",
        m.dev(),
        m.ino(),
        birth
    )
}

#[test]
fn non_event_transfer_accepts_main_checkout_loan_without_worktree_admin() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let main = match acquire(
        &Resource::new(
            "main-checkout",
            f.path.join(".fgos/locks/main-checkout.lock"),
        ),
        Mode::Ex,
        Wait::Try,
        2000,
    ) {
        Acquire::Acquired(h) => h,
        e => panic!("{e:?}"),
    };
    let mappings = [RefMapping {
        source: RefName::parse("refs/heads/trunk").unwrap(),
        destination: RefName::parse("refs/heads/shared").unwrap(),
    }];
    f.driver
        .push_refs(
            &f.repo,
            vec![BorrowedHandle::new(&main).unwrap()],
            &remote,
            &mappings,
            "fixture",
            "main-loan-push",
        )
        .unwrap();
    assert_eq!(
        git(
            Path::new(&remote.pinned_url),
            &["rev-parse", "refs/heads/shared"]
        ),
        f.second.as_str()
    );
    assert!(!f.path.join(".fgos/locks/worktree-admin.lock").exists());
}

/// Rewrites the recorded writer process of chain `id`: this process's own facts, with `pid` replaced when given.
fn record_writer_process(f: &Fixture, id: &str, pid: Option<u64>) {
    let mut facts = fgos_process::facts::self_identity()
        .unwrap()
        .to_record()
        .to_json();
    if let Some(pid) = pid {
        facts["pid"] = serde_json::json!(pid);
    }
    fs::write(
        wal::writer_process_path(f.repo.common_dir(), id).unwrap(),
        serde_json::to_vec(&facts).unwrap(),
    )
    .unwrap();
}

#[test]
fn ref_admission_settles_a_dead_writers_chain_and_keeps_refusing_a_live_one() {
    let f = Fixture::new("files");
    let name = RefName::parse("refs/heads/topic").unwrap();
    git(&f.path, &["update-ref", name.as_str(), f.first.as_str()]);
    f.driver
        .change_ref(
            &f.repo,
            vec![],
            &name,
            &ExpectedTip::Oid(f.first.clone()),
            &ExpectedTip::Oid(f.second.clone()),
            false,
            "killed-writer",
            "crash",
            &Stop("after-target-cas"),
        )
        .unwrap_err();
    let advance = |writer: &str, id: &str| {
        f.driver.change_ref(
            &f.repo,
            vec![],
            &name,
            &ExpectedTip::Oid(f.second.clone()),
            &ExpectedTip::Oid(f.first.clone()),
            false,
            writer,
            id,
            &wal::OsFileSystem,
        )
    };
    // The recorded process is this live one, so the chain is not settled and admission refuses it as before.
    record_writer_process(&f, "crash", None);
    let live = advance("other", "retry-live").unwrap_err();
    assert_eq!(live.code, ResultCode::RecoveryRequired, "{live:?}");
    assert_eq!(live.cause, "resource-recovery-required");
    assert!(wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("crash")
        .unwrap()
        .outcome()
        .is_none());
    // The caller's own writer is never judged dead, whatever process the record names.
    record_writer_process(&f, "crash", Some(4_194_305));
    let own = advance("killed-writer", "retry-own").unwrap_err();
    assert_eq!(own.cause, "resource-recovery-required", "{own:?}");
    // Another writer meeting a chain whose recorded process is gone settles it and goes on.
    advance("other", "retry-dead").unwrap();
    assert!(wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("crash")
        .unwrap()
        .outcome()
        .is_some());
    assert_eq!(
        git(&f.path, &["rev-parse", name.as_str()]),
        f.first.as_str()
    );
}

#[test]
fn a_ref_chain_settled_for_a_dead_writer_records_the_settling_writer_on_the_receipt() {
    let f = Fixture::new("files");
    let name = RefName::parse("refs/heads/topic").unwrap();
    git(&f.path, &["update-ref", name.as_str(), f.first.as_str()]);
    f.driver
        .change_ref(
            &f.repo,
            vec![],
            &name,
            &ExpectedTip::Oid(f.first.clone()),
            &ExpectedTip::Oid(f.second.clone()),
            false,
            "killed-writer",
            "crash",
            &Stop("after-target-cas"),
        )
        .unwrap_err();
    let receipt = f
        .driver
        .reconcile_operation(&f.repo, vec![], ("killed-writer", "other"), "crash", None)
        .unwrap();
    assert_eq!(receipt["recoveredBy"], "other", "{receipt}");
}

#[test]
fn ref_admission_refuses_busy_and_does_not_settle_while_a_dead_writers_operation_lock_is_held() {
    let f = Fixture::new("files");
    let name = RefName::parse("refs/heads/topic").unwrap();
    git(&f.path, &["update-ref", name.as_str(), f.first.as_str()]);
    f.driver
        .change_ref(
            &f.repo,
            vec![],
            &name,
            &ExpectedTip::Oid(f.first.clone()),
            &ExpectedTip::Oid(f.second.clone()),
            false,
            "killed-writer",
            "crash",
            &Stop("after-target-cas"),
        )
        .unwrap_err();
    record_writer_process(&f, "crash", Some(4_194_305));
    let params = std::collections::BTreeMap::from([
        (
            "common".to_owned(),
            f.repo.common_dir().to_str().unwrap().to_owned(),
        ),
        ("operationId".to_owned(), "crash".to_owned()),
    ]);
    let path = fgos_holder_lock::lock_path("git-operation", &params).unwrap();
    let Acquire::Acquired(held) = acquire(
        &Resource::new("git-operation", path),
        Mode::Ex,
        Wait::Ms(0),
        0,
    ) else {
        panic!("the operation lock is free once the crashed writer's handle is gone");
    };
    let advance = |id: &str| {
        f.driver.change_ref(
            &f.repo,
            vec![],
            &name,
            &ExpectedTip::Oid(f.second.clone()),
            &ExpectedTip::Oid(f.first.clone()),
            false,
            "other",
            id,
            &wal::OsFileSystem,
        )
    };
    let busy = advance("retry-held").unwrap_err();
    assert_eq!(busy.cause, "resource-busy", "{busy:?}");
    assert!(wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("crash")
        .unwrap()
        .outcome()
        .is_none());
    drop(held);
    advance("retry-free").unwrap();
}

#[test]
fn a_transfer_settles_a_dead_writers_transfer_chain_on_its_destination_before_admission() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let mappings = [RefMapping {
        source: RefName::parse("refs/heads/trunk").unwrap(),
        destination: RefName::parse("refs/heads/shared").unwrap(),
    }];
    f.driver
        .transfer_refs(
            &f.repo,
            vec![],
            &remote,
            &mappings,
            "killed-writer",
            "push-crash",
            true,
            &Stop("after-remote-transfer"),
        )
        .unwrap_err();
    record_writer_process(&f, "push-crash", Some(4_194_305));
    let result = f
        .driver
        .push_refs(&f.repo, vec![], &remote, &mappings, "other", "push-next");
    if let Err(error) = &result {
        assert_ne!(error.cause, "resource-recovery-required", "{error:?}");
    }
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("push-crash")
        .unwrap();
    match chain.outcome() {
        Some(wal::Outcome::Transfer { details, .. }) => assert!(
            details.iter().any(|d| d == "recovered by other"),
            "the settling writer reaches the transfer outcome: {details:?}"
        ),
        other => panic!("the dead writer's transfer chain is settled: {other:?}"),
    }
}

struct NoCandidate;
impl wal::RecoveryReader for NoCandidate {
    fn read_ref(&self, _: &str) -> wal::WalResult<wal::ObservedRef> {
        Ok(wal::ObservedRef::Direct(wal::Tip::Absent))
    }
    fn candidate_intact(&self, _: &wal::Intent) -> wal::WalResult<bool> {
        Ok(false)
    }
}
impl wal::PublicationAuthority for NoCandidate {
    fn validate_publication_borrow(&self, _: &wal::Intent) -> wal::WalResult<()> {
        Ok(())
    }
}

#[test]
fn replaying_a_compacted_acknowledged_transfer_answers_from_the_ledger_without_a_network_call() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let mappings = [RefMapping {
        source: RefName::parse("refs/heads/trunk").unwrap(),
        destination: RefName::parse("refs/heads/shared").unwrap(),
    }];
    let first = f
        .driver
        .push_refs(
            &f.repo,
            vec![],
            &remote,
            &mappings,
            "fixture",
            "compacted-push",
        )
        .unwrap();
    assert!(matches!(first.remote, Remote::Acknowledged));
    let wal = wal::Wal::open(&f.repo).unwrap();
    wal.compact(
        &wal.inspect("compacted-push").unwrap(),
        &NoCandidate,
        &NoCandidate,
    )
    .unwrap();
    assert!(wal.inspect("compacted-push").is_err(), "the chain is gone");
    // An unreachable remote proves no advertisement call is issued first.
    fs::remove_dir_all(&remote.pinned_url).unwrap();
    let replay = f
        .driver
        .push_refs(
            &f.repo,
            vec![],
            &remote,
            &mappings,
            "fixture",
            "compacted-push",
        )
        .unwrap();
    assert!(matches!(replay.remote, Remote::Acknowledged));
    assert_eq!(replay.request_digest, first.request_digest);
    // The same id with a different request still conflicts.
    let other = [RefMapping {
        source: RefName::parse("refs/heads/trunk").unwrap(),
        destination: RefName::parse("refs/heads/other").unwrap(),
    }];
    assert!(f
        .driver
        .push_refs(
            &f.repo,
            vec![],
            &remote,
            &other,
            "fixture",
            "compacted-push"
        )
        .is_err());
}

/// Records a submodule entry in the fixture's index at `path`; no repository is needed for that.
fn index_submodule(f: &Fixture, path: &str, commit: &Oid) {
    git(
        &f.path,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            "160000",
            commit.as_str(),
            path,
        ],
    );
}
fn commit_index(f: &Fixture, message: &str) -> Oid {
    git(&f.path, &["commit", "-qm", message, "--allow-empty"]);
    current_tip(f)
}
fn stage_file(f: &Fixture, path: &str, bytes: &str) {
    let target = f.path.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, bytes).unwrap();
    git(&f.path, &["add", "-f", "--", path]);
}
/// Drops `path` and everything below it from the fixture's index and disk.
fn drop_path(f: &Fixture, path: &str) {
    git(&f.path, &["rm", "-rfq", "--cached", "--", path]);
    let target = f.path.join(path);
    if target.is_dir() {
        fs::remove_dir_all(target).unwrap();
    } else if target.exists() {
        fs::remove_file(target).unwrap();
    }
}
/// A clone of the fixture at `commit`, clean, with one file its own rules ignore.
fn populate_submodule(f: &Fixture, at: &Path, commit: &Oid) {
    fs::create_dir_all(at).unwrap();
    git(
        &f.path,
        &[
            "clone",
            "-q",
            f.path.to_str().unwrap(),
            at.to_str().unwrap(),
        ],
    );
    git(at, &["checkout", "-q", commit.as_str()]);
    fs::write(at.join(".git/info/exclude"), "keep\n").unwrap();
    fs::write(at.join("keep"), b"precious submodule bytes").unwrap();
}
/// Every path under `root` with what it holds. Git's own index caches are left out: a status may rewrite them.
fn snapshot(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let kind = entry.file_type().unwrap();
            let bytes = if kind.is_dir() {
                pending.push(path.clone());
                b"directory".to_vec()
            } else if kind.is_symlink() {
                fs::read_link(&path)
                    .unwrap()
                    .into_os_string()
                    .into_encoded_bytes()
            } else if entry.file_name() == "index" {
                continue;
            } else {
                fs::read(&path).unwrap()
            };
            found.insert(path.strip_prefix(root).unwrap().to_path_buf(), bytes);
        }
    }
    found
}
/// Asserts the fast-forward is refused before anything moves, naming `named`.
fn assert_move_refused(f: &Fixture, linked: &Path, old: &Oid, next: &Oid, named: &str, case: &str) {
    let files = snapshot(linked);
    let index = git(linked, &["ls-files", "--stage"]);
    let error = match forward_linked(f, linked, old, next, "refused") {
        Ok(_) => panic!(
            "{case}: the move went through; {} of {} paths are left",
            files.keys().filter(|p| linked.join(p).exists()).count(),
            files.len()
        ),
        Err(error) => error,
    };
    assert_eq!(
        error.cause, "checkout-preflight-failed",
        "{case}: {error:?}"
    );
    let detail = serde_json::to_string(&error.detail).unwrap();
    assert!(detail.contains(named), "{case}: {detail}");
    assert_eq!(
        git(&f.path, &["rev-parse", "topic"]),
        old.as_str(),
        "{case}"
    );
    assert_eq!(git(linked, &["ls-files", "--stage"]), index, "{case}");
    assert_eq!(snapshot(linked), files, "{case}");
}
/// Runs one case of a table and keeps what it failed with, so one red case does not hide the others.
fn collect_failure(lost: &mut Vec<String>, case: &str, body: impl FnOnce()) {
    if let Err(panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        let text = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("?");
        let short: String = text.chars().take(300).collect();
        lost.push(format!("{case}: {short}"));
    }
}

// No shape above starts from a submodule or from a directory holding its own repository.
#[test]
fn replaced_submodule_and_nested_repository_content_is_preserved() {
    let mut lost = Vec::new();
    for (kind, inside) in [
        ("file", false),
        ("symlink", false),
        ("colliding-file", false),
        ("colliding-directory", false),
        ("file", true),
        ("symlink", true),
    ] {
        for own_repository in [true, false] {
            let case = format!("submodule to {kind}, inside={inside}, repository={own_repository}");
            collect_failure(&mut lost, &case, || {
                let f = Fixture::new("files");
                let module = if inside { "d/sub" } else { "sub" };
                let replaced = if inside { "d" } else { "sub" };
                index_submodule(&f, module, &f.second);
                let old = commit_index(&f, "submodule");
                drop_path(&f, module);
                match kind {
                    "file" => stage_file(&f, replaced, "incoming"),
                    "symlink" => {
                        let link = f.path.join(replaced);
                        if link.is_dir() {
                            fs::remove_dir(&link).unwrap();
                        }
                        std::os::unix::fs::symlink("elsewhere", link).unwrap();
                        git(&f.path, &["add", "-f", "--", replaced]);
                    }
                    _ => stage_file(&f, "sub/keep", "incoming"),
                }
                let next = commit_index(&f, "replace");
                let linked = linked_at(&f, &old);
                fs::write(f.path.join(".git/info/exclude"), "keep\n").unwrap();
                let content = linked.join(module);
                if own_repository {
                    populate_submodule(&f, &content, &f.second);
                } else {
                    fs::create_dir_all(&content).unwrap();
                    fs::write(content.join("keep"), b"precious submodule bytes").unwrap();
                }
                if kind == "colliding-directory" {
                    fs::remove_file(content.join("keep")).unwrap();
                    fs::create_dir(content.join("keep")).unwrap();
                    fs::write(content.join("keep/deep"), b"precious deep bytes").unwrap();
                }
                assert_move_refused(&f, &linked, &old, &next, &format!("{module}/"), &case);
                // The way out: the content leaves, the empty directory stays.
                let out = f.root.join("moved-out");
                fs::create_dir(&out).unwrap();
                for entry in fs::read_dir(&content).unwrap() {
                    let entry = entry.unwrap();
                    fs::rename(entry.path(), out.join(entry.file_name())).unwrap();
                }
                forward_linked(&f, &linked, &old, &next, "emptied").expect(&case);
                assert_eq!(git(&f.path, &["rev-parse", "topic"]), next.as_str());
            });
        }
    }
    for (tracked, repository, separate) in [
        ("n/f", "n", false),
        ("n/a/f", "n/a", false),
        ("n/f", "n", true),
    ] {
        let case = format!("repository at {repository} to file, separate git dir={separate}");
        collect_failure(&mut lost, &case, || {
            let f = Fixture::new("files");
            stage_file(&f, tracked, "tracked");
            let old = commit_index(&f, "tracked directory");
            drop_path(&f, "n");
            stage_file(&f, "n", "incoming");
            let next = commit_index(&f, "replace");
            let linked = linked_at(&f, &old);
            let at = linked.join(repository);
            if separate {
                let elsewhere = f.root.join("separate");
                git(
                    &at,
                    &[
                        "init",
                        "-q",
                        &format!("--separate-git-dir={}", elsewhere.display()),
                    ],
                );
            } else {
                git(&at, &["init", "-q"]);
            }
            let named = format!("{repository}/.git");
            assert_move_refused(&f, &linked, &old, &next, &named, &case);
        });
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

// The refusal proof above cannot show that ordinary submodule moves are still allowed.
#[test]
fn moves_that_keep_submodule_and_nested_repository_content_are_not_collisions() {
    for case in [
        "empty-to-file",
        "only-empty-directories-to-file",
        "changed-commit",
        "removed",
        "directory-to-submodule",
        "directory-of-submodule-to-submodule",
        "submodule-to-directory",
        "submodule-to-submodule-in-standing-directory",
    ] {
        let f = Fixture::new("files");
        match case {
            "directory-to-submodule" => stage_file(&f, "sub/f", "tracked"),
            "directory-of-submodule-to-submodule" => index_submodule(&f, "sub/m", &f.second),
            _ => index_submodule(&f, "sub", &f.second),
        }
        let old = commit_index(&f, "old");
        match case {
            "empty-to-file" | "only-empty-directories-to-file" => {
                drop_path(&f, "sub");
                stage_file(&f, "sub", "incoming");
            }
            "changed-commit" => index_submodule(&f, "sub", &f.first),
            "removed" => drop_path(&f, "sub"),
            "directory-to-submodule" | "directory-of-submodule-to-submodule" => {
                drop_path(&f, "sub");
                index_submodule(&f, "sub", &f.second);
            }
            "submodule-to-directory" => {
                drop_path(&f, "sub");
                stage_file(&f, "sub/other", "incoming");
            }
            _ => {
                drop_path(&f, "sub");
                index_submodule(&f, "sub/inner", &f.second);
            }
        }
        let next = commit_index(&f, "next");
        let linked = linked_at(&f, &old);
        fs::write(f.path.join(".git/info/exclude"), "keep\n").unwrap();
        let sub = linked.join("sub");
        fs::create_dir_all(&sub).unwrap();
        let kept = match case {
            "empty-to-file" => None,
            "only-empty-directories-to-file" => {
                fs::create_dir_all(sub.join("a/b")).unwrap();
                None
            }
            "changed-commit" | "removed" => {
                populate_submodule(&f, &sub, &f.second);
                Some("sub/keep")
            }
            "directory-to-submodule" => {
                git(&sub, &["init", "-q"]);
                Some("sub/.git/HEAD")
            }
            "directory-of-submodule-to-submodule" => {
                populate_submodule(&f, &sub.join("m"), &f.second);
                Some("sub/m/keep")
            }
            "submodule-to-directory" => {
                fs::write(sub.join("keep"), b"precious").unwrap();
                Some("sub/keep")
            }
            _ => {
                fs::create_dir(sub.join("inner")).unwrap();
                fs::write(sub.join("inner/keep"), b"precious").unwrap();
                Some("sub/inner/keep")
            }
        };
        let before = kept.map(|path| fs::read(linked.join(path)).unwrap());
        if let Err(error) = forward_linked(&f, &linked, &old, &next, "allowed") {
            assert_ne!(
                error.cause, "checkout-preflight-failed",
                "{case}: {error:?}"
            );
        }
        if let Some(path) = kept {
            assert_eq!(
                fs::read(linked.join(path)).ok(),
                before,
                "{case}: content is alive"
            );
        }
    }
}

#[test]
fn only_a_deletable_family_is_released_on_the_remote() {
    let f = Fixture::new("files");
    let remote = f.remote();
    let driver = GitDriver::new(&f.root)
        .unwrap()
        .with_ref_families(families::FAMILIES);
    for (n, name) in [
        "refs/fgos/claims/plan/example",
        "refs/fgos/events/machine",
        "refs/fgos/presence/machine",
    ]
    .into_iter()
    .enumerate()
    {
        git(
            &f.path,
            &[
                "push",
                "-q",
                &remote.pinned_url,
                &format!("{}:{name}", f.first.as_str()),
            ],
        );
        let release = |driver: &GitDriver, id: &str| {
            driver.delete_claim_ref(
                &f.repo,
                vec![],
                &remote,
                &RefName::parse(name).unwrap(),
                &f.first,
                "fixture",
                id,
            )
        };
        // A driver that was handed no table carries none of our refs.
        assert!(release(&f.driver, &format!("bare-{n}")).is_err());
        let released = release(&driver, &format!("release-{n}"));
        assert_eq!(released.is_ok(), n == 0, "{name}: {released:?}");
        let held = !git(
            Path::new(&remote.pinned_url),
            &["for-each-ref", "--format=%(refname)", name],
        )
        .is_empty();
        assert_eq!(held, n != 0, "{name}");
    }
}
