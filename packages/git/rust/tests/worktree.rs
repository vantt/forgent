//! Linked-worktree trust and the worktree port. `topology` runs wherever the driver runs a child git. The
//! `wal_backed` module stays Linux only: its cases run the worktree port through a library test harness, whose
//! borrowed children need a helper executable it is not on Windows. Windows proofs live in
//! apps/fgos/tests/windows_git_custody.rs: worktree create and remove with discarded ignored bytes, the three
//! `discarding_*` refusals (main and unregistered paths, tracked or untracked changes, a nested repository), and
//! the missing-checkout prune cases (`missing_checkout_prune_*`, `missing_owned_detached_history_*`).
//! Per remaining case: the three `killed_*` cases stop git at an exact syscall with ptrace; the two `lock_naming_*`
//! cases date a lock against the process start time read from `/proc`; `discarding_removes_an_ignored_symlink_*`
//! needs symlink creation, which Windows allows only with a privilege; `clean_git_refusals_*` and
//! `successful_registered_create_rollback_*` begin a write-ahead-log attempt by hand and settle it through
//! `repair_worktree_registration`, which runs borrowed git children, and they name the registration by the `dev:ino`
//! of its admin directory; they are not yet ported.

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod wal_backed {
    use fgos_git::{
        wal::{self, Begin, Intent, OperationKind, Phase, Tip, Wal},
        *,
    };
    use fgos_holder_lock::{LockScope, Wait};
    use std::{
        collections::BTreeMap,
        fs,
        os::unix::{
            fs::{symlink, MetadataExt, PermissionsExt},
            process::CommandExt,
        },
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
        tip: Oid,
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
        fn new() -> Self {
            let root = fgos_process::test_support::temp_dir().join(format!(
                "fgos-worktree-crash-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
            git(&root, &["init", "-q", "--initial-branch=trunk", "repo"]);
            let path = root.join("repo");
            git(&path, &["config", "user.name", "Fixture"]);
            git(&path, &["config", "user.email", "fixture@example.invalid"]);
            fs::write(path.join("binary"), [0, 255, 12, 1]).unwrap();
            fs::write(path.join("executable"), "script").unwrap();
            fs::set_permissions(path.join("executable"), fs::Permissions::from_mode(0o755))
                .unwrap();
            symlink("binary", path.join("link")).unwrap();
            git(&path, &["add", "."]);
            git(&path, &["commit", "-qm", "fixture"]);
            let driver = GitDriver::new(&root).unwrap();
            let repo = match driver.resolve_repo(&path, &path).unwrap() {
                ResolveRepo::Repository(r) => r,
                _ => panic!(),
            };
            let tip =
                Oid::parse(&git(&path, &["rev-parse", "HEAD"]), repo.object_format()).unwrap();
            fs::create_dir_all(path.join(".fgos/locks/activation.lock")).unwrap();
            fs::write(
                path.join(".fgos/locks/activation.lock/TOMBSTONE"),
                r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
            )
            .unwrap();
            Self {
                root,
                path,
                driver,
                repo,
                tip,
            }
        }
        fn scope(&self) -> LockScope<'static> {
            let mut scope = LockScope::seeded(vec![]).unwrap();
            scope
                .acquire(
                    "worktree-admin",
                    &BTreeMap::from([(
                        "fgosDir".into(),
                        self.path.join(".fgos").to_str().unwrap().into(),
                    )]),
                    Wait::Ms(1000),
                )
                .unwrap();
            scope
        }
        fn create(&self, path: &Path) {
            self.driver
                .create_worktree(
                    &self.repo,
                    vec![],
                    &WorktreeCreate {
                        path: path.into(),
                        branch: None,
                        base: self.tip.clone(),
                        session_id: None,
                    },
                    "fixture",
                    "create",
                )
                .unwrap();
        }
        fn attempt(&self, scope: &LockScope<'_>, id: &str, kind: OperationKind) {
            struct Authority<'a>(&'a LockScope<'a>);
            impl wal::PublicationAuthority for Authority<'_> {
                fn validate_publication_borrow(&self, _: &Intent) -> wal::WalResult<()> {
                    self.0
                        .validate()
                        .map_err(|_| wal::WalError::PublicationBorrowUnavailable)
                }
            }
            let mut resources = match &kind {
                OperationKind::WorktreeCreate { path, .. }
                | OperationKind::WorktreeRemove { path, .. } => vec![format!("worktree:{path}")],
                OperationKind::WorktreeMove {
                    source,
                    destination,
                    ..
                } => vec![
                    format!("worktree:{source}"),
                    format!("worktree:{destination}"),
                ],
                _ => panic!(),
            };
            resources.sort();
            let old = if matches!(kind, OperationKind::WorktreeCreate { .. }) {
                Tip::Absent
            } else {
                Tip::Oid(self.tip.as_str().into())
            };
            let next = if matches!(kind, OperationKind::WorktreeRemove { .. }) {
                Tip::Absent
            } else {
                Tip::Oid(self.tip.as_str().into())
            };
            let wal = Wal::open(&self.repo).unwrap();
            let intent = Intent {
                request_digest: wal::canonical_digest(&kind).unwrap(),
                kind,
                repo_identity: wal.repository_identity().into(),
                resource_set: resources,
                authority_binding: "fixture".into(),
                writer_identity: "fixture".into(),
                object_format: self.repo.object_format(),
                expected: old.clone(),
                next: next.clone(),
            };
            let chain = match wal.begin(id, intent, &Authority(scope)).unwrap() {
                Begin::Created(c) => c,
                _ => panic!(),
            };
            let chain = wal.append(&chain, Phase::Prepared).unwrap();
            wal.append(
                &chain,
                Phase::TargetAttempt {
                    prior_target_attempt: None,
                    expected: old,
                    next,
                },
            )
            .unwrap();
            // Reachability-only pin, as the production prepare installs it.
            git(
                &self.path,
                &[
                    "update-ref",
                    &format!("refs/fgos/git-operations/{id}/candidate"),
                    self.tip.as_str(),
                ],
            );
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    fn identity(path: &Path) -> String {
        let m = fs::metadata(path).unwrap();
        format!("{}:{}", m.dev(), m.ino())
    }
    fn cstring(pid: libc::pid_t, address: u64) -> String {
        let mut bytes = vec![];
        for offset in (0..8192).step_by(8) {
            let word = unsafe {
                libc::ptrace(
                    libc::PTRACE_PEEKDATA,
                    pid,
                    (address + offset) as *mut libc::c_void,
                    std::ptr::null_mut::<libc::c_void>(),
                )
            };
            for byte in word.to_ne_bytes() {
                if byte == 0 {
                    return String::from_utf8_lossy(&bytes).into_owned();
                }
                bytes.push(byte);
            }
        }
        panic!("unbounded syscall path")
    }
    /// Stop actual Git at a syscall entry/exit. No production fault flag, wrapper,
    /// environment switch or synthesized residue; SIGKILL leaves its real bytes.
    fn kill_git(
        path: &Path,
        args: &[&str],
        mut barrier: impl FnMut(i64, &str, &str, bool, i64) -> bool,
    ) {
        let mut command = Command::new("git");
        command.arg("-C").arg(path).args(args);
        unsafe {
            command.pre_exec(|| {
                if libc::ptrace(libc::PTRACE_TRACEME, 0, 0, 0) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut child = command.spawn().unwrap();
        let pid = child.id() as libc::pid_t;
        let mut status = 0;
        assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
        assert!(libc::WIFSTOPPED(status));
        assert_ne!(
            unsafe { libc::ptrace(libc::PTRACE_SETOPTIONS, pid, 0, libc::PTRACE_O_TRACESYSGOOD) },
            -1
        );
        let mut exiting = false;
        let mut paths = (String::new(), String::new());
        loop {
            assert_ne!(unsafe { libc::ptrace(libc::PTRACE_SYSCALL, pid, 0, 0) }, -1);
            assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
            assert!(
                !libc::WIFEXITED(status),
                "Git completed without reaching barrier: {args:?}"
            );
            assert!(!libc::WIFSIGNALED(status));
            if libc::WSTOPSIG(status) != (libc::SIGTRAP | 0x80) {
                continue;
            }
            let mut regs = unsafe { std::mem::zeroed::<libc::user_regs_struct>() };
            assert_ne!(
                unsafe { libc::ptrace(libc::PTRACE_GETREGS, pid, 0, &mut regs as *mut _) },
                -1
            );
            let syscall = regs.orig_rax as i64;
            if !exiting {
                paths = match syscall {
                    libc::SYS_rename => (cstring(pid, regs.rdi), cstring(pid, regs.rsi)),
                    libc::SYS_unlink | libc::SYS_rmdir => (cstring(pid, regs.rdi), String::new()),
                    libc::SYS_unlinkat => (cstring(pid, regs.rsi), String::new()),
                    _ => (String::new(), String::new()),
                };
            }
            let absolute = |value: &str| {
                if value.is_empty() || Path::new(value).is_absolute() {
                    value.to_owned()
                } else {
                    path.join(value).to_string_lossy().into_owned()
                }
            };
            if barrier(
                syscall,
                &absolute(&paths.0),
                &absolute(&paths.1),
                exiting,
                regs.rax as i64,
            ) {
                unsafe {
                    libc::kill(pid, libc::SIGKILL);
                    libc::waitpid(pid, &mut status, 0);
                }
                break;
            }
            exiting = !exiting;
        }
        let _ = child.wait();
    }

    fn assert_payload(path: &Path) {
        assert_eq!(fs::read(path.join("binary")).unwrap(), [0, 255, 12, 1]);
        assert_eq!(
            fs::read_link(path.join("link")).unwrap(),
            Path::new("binary")
        );
        assert_eq!(
            fs::metadata(path.join("executable")).unwrap().mode() & 0o111,
            0o111
        );
    }
    #[test]
    fn killed_move_repairs_only_the_recorded_destination_and_preserves_bytes() {
        let f = Fixture::new();
        let source = f.root.join("worker");
        let destination = f.root.join("moved");
        f.create(&source);
        fs::write(source.join("untracked"), [0, 255, 16]).unwrap();
        let admin = f.path.join(".git/worktrees/worker");
        let scope = f.scope();
        f.attempt(
            &scope,
            "move",
            OperationKind::WorktreeMove {
                source: source.to_str().unwrap().into(),
                destination: destination.to_str().unwrap().into(),
                registration: "worker".into(),
                registration_identity: identity(&admin).into(),
            },
        );
        kill_git(
            &f.path,
            &[
                "worktree",
                "move",
                source.to_str().unwrap(),
                destination.to_str().unwrap(),
            ],
            |n, a, b, exit, ret| {
                n == libc::SYS_rename
                    && a == source.to_str().unwrap()
                    && b == destination.to_str().unwrap()
                    && exit
                    && ret == 0
            },
        );
        drop(scope);
        assert!(!source.exists());
        assert_payload(&destination);
        fs::write(f.path.join("unrelated"), "main edits").unwrap();
        f.driver
            .repair_worktree_registration(&f.repo, vec![], "move")
            .unwrap();
        assert_payload(&destination);
        assert_eq!(
            fs::read(destination.join("untracked")).unwrap(),
            [0, 255, 16]
        );
        assert_eq!(
            fs::read_to_string(f.path.join("unrelated")).unwrap(),
            "main edits"
        );
        f.driver
            .repair_worktree_registration(&f.repo, vec![], "move")
            .unwrap();
    }
    #[test]
    fn killed_create_retains_initializing_lock_until_owned_repair() {
        let f = Fixture::new();
        let worker = f.root.join("worker");
        let scope = f.scope();
        f.attempt(
            &scope,
            "interrupted-create",
            OperationKind::WorktreeCreate {
                path: worker.to_str().unwrap().into(),
                registration: "worker".into(),
                branch: None,
                session_id: None,
            },
        );
        let lock = f.path.join(".git/worktrees/worker/locked");
        kill_git(
            &f.path,
            &[
                "worktree",
                "add",
                "--detach",
                worker.to_str().unwrap(),
                f.tip.as_str(),
            ],
            |n, a, _, exit, _| n == libc::SYS_unlink && !exit && a == lock.to_str().unwrap(),
        );
        drop(scope);
        assert_eq!(fs::read_to_string(&lock).unwrap().trim(), "initializing");
        assert_payload(&worker);
        f.driver
            .repair_worktree_registration(&f.repo, vec![], "interrupted-create")
            .unwrap();
        assert!(!lock.exists());
        assert_payload(&worker);
    }
    /// What `git worktree add` leaves when it is killed: the registration locked with `reason`, with `head` in its
    /// HEAD (`None`: not written yet, and no `.git` file either) and part of the checkout in place.
    fn half_add(f: &Fixture, head: Option<&str>, reason: &str) -> (PathBuf, PathBuf) {
        let worker = f.root.join("worker");
        let admin = f.path.join(".git/worktrees/worker");
        fs::create_dir_all(&admin).unwrap();
        fs::create_dir(&worker).unwrap();
        fs::write(admin.join("locked"), reason).unwrap();
        let backlink = format!("{}\n", worker.join(".git").display());
        fs::write(admin.join("gitdir"), backlink).unwrap();
        if let Some(head) = head {
            fs::write(admin.join("commondir"), "../..\n").unwrap();
            let gitfile = format!("gitdir: {}\n", admin.display());
            fs::write(worker.join(".git"), gitfile).unwrap();
            fs::write(admin.join("HEAD"), format!("{head}\n")).unwrap();
            fs::write(admin.join("index.lock"), "").unwrap();
            fs::write(worker.join("binary"), [0]).unwrap();
        }
        (worker, admin)
    }
    /// Journals the creation `id` of `worker`, whose registration has the directory's name.
    fn journal_creation(f: &Fixture, id: &str, worker: &Path, writer_is_dead: bool) {
        f.attempt(
            &f.scope(),
            id,
            OperationKind::WorktreeCreate {
                path: worker.to_str().unwrap().into(),
                registration: worker.file_name().unwrap().to_str().unwrap().into(),
                branch: None,
                session_id: None,
            },
        );
        if writer_is_dead {
            let record = wal::writer_process_path(f.repo.common_dir(), id).unwrap();
            let mut value: serde_json::Value =
                serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
            // Past the largest pid Linux gives out.
            value["pid"] = serde_json::json!(4_200_000_u32);
            fs::write(&record, serde_json::to_vec(&value).unwrap()).unwrap();
        }
    }
    const SET_ASIDE: &str = ".git/fgos/git/set-aside-registrations";

    fn closed_as_not_completed(f: &Fixture, id: &str, label: &str) {
        let chain = Wal::open(&f.repo).unwrap().inspect(id).unwrap();
        let Some(wal::Outcome::Worktree {
            completed: false,
            details,
        }) = chain.outcome()
        else {
            panic!("{label}: {:?}", chain.outcome())
        };
        assert!(
            details[0].ends_with(&format!("set-aside-registrations/{id}")),
            "{label}: {details:?}"
        );
    }
    #[test]
    fn a_half_made_registration_of_a_dead_writer_is_set_aside_and_its_checkout_is_untouched() {
        let zero = "0".repeat(40);
        for head in [None, Some(zero.as_str()), Some("ref: refs/heads/half")] {
            let f = Fixture::new();
            git(&f.path, &["branch", "half"]);
            let (worker, admin) = half_add(&f, head, "initializing");
            journal_creation(&f, "half", &worker, true);
            fs::write(worker.join("mine"), "somebody put this here").unwrap();
            f.driver
                .set_aside_half_made_registrations(&f.repo, vec![])
                .unwrap();
            assert!(!admin.exists(), "{head:?}");
            let aside = f.path.join(SET_ASIDE).join("half");
            assert_eq!(
                fs::read_to_string(aside.join("locked")).unwrap(),
                "initializing",
                "{head:?}"
            );
            assert_eq!(
                fs::read_to_string(worker.join("mine")).unwrap(),
                "somebody put this here",
                "{head:?}"
            );
            if head.is_some() {
                assert!(worker.join(".git").exists() && worker.join("binary").exists());
            }
            closed_as_not_completed(&f, "half", &format!("{head:?}"));
            git(&f.path, &["worktree", "prune", "--expire", "now"]);
            git(&f.path, &["gc", "--quiet", "--prune=now"]);
            assert!(aside.join("gitdir").exists(), "{head:?}");
            assert!(f
                .driver
                .inspect_worktree_orphans(&f.repo)
                .unwrap()
                .is_empty());
        }
    }
    #[test]
    fn one_half_made_registration_that_cannot_be_handled_does_not_hold_up_another() {
        // Both ways round, so the refused one is read first in one of them.
        for (refused, handled) in [("first", "second"), ("second", "first")] {
            let f = Fixture::new();
            for id in [refused, handled] {
                let admin = f.path.join(".git/worktrees").join(id);
                fs::create_dir_all(&admin).unwrap();
                fs::write(admin.join("locked"), "initializing").unwrap();
                journal_creation(&f, id, &f.root.join(id), true);
            }
            // A registration that is a link is refused.
            let admin = f.path.join(".git/worktrees").join(refused);
            let elsewhere = f.root.join("elsewhere");
            fs::rename(&admin, &elsewhere).unwrap();
            symlink(&elsewhere, &admin).unwrap();
            f.driver
                .set_aside_half_made_registrations(&f.repo, vec![])
                .unwrap();
            assert!(elsewhere.join("locked").exists() && admin.join("locked").exists());
            assert!(!f.path.join(".git/worktrees").join(handled).exists());
            closed_as_not_completed(&f, handled, handled);
            let chain = Wal::open(&f.repo).unwrap().inspect(refused).unwrap();
            assert!(chain.outcome().is_none());
        }
    }
    #[test]
    fn a_stop_between_setting_aside_and_closing_is_closed_by_the_next_call() {
        let f = Fixture::new();
        let (worker, admin) = half_add(&f, Some(f.tip.as_str()), "initializing");
        journal_creation(&f, "half", &worker, true);
        fs::create_dir_all(f.path.join(SET_ASIDE)).unwrap();
        fs::rename(&admin, f.path.join(SET_ASIDE).join("half")).unwrap();
        f.driver
            .set_aside_half_made_registrations(&f.repo, vec![])
            .unwrap();
        closed_as_not_completed(&f, "half", "stopped");
        assert!(worker.join("binary").exists());
    }
    #[test]
    fn a_half_made_checkout_that_is_not_proven_dead_and_initializing_is_left_alone() {
        for (label, reason, journalled, writer_is_dead) in [
            ("the writer lives", "initializing", true, false),
            ("no chain names it", "initializing", false, false),
            ("the lock has another reason", "kept by hand", true, true),
        ] {
            let f = Fixture::new();
            let (worker, admin) = half_add(&f, Some(f.tip.as_str()), reason);
            if journalled {
                journal_creation(&f, "half", &worker, writer_is_dead);
            }
            f.driver
                .set_aside_half_made_registrations(&f.repo, vec![])
                .unwrap();
            assert!(worker.join("binary").exists(), "{label}");
            assert!(admin.join("locked").exists(), "{label}");
            if journalled {
                let chain = Wal::open(&f.repo).unwrap().inspect("half").unwrap();
                assert!(chain.outcome().is_none(), "{label}");
            }
        }
    }

    #[test]
    fn killed_remove_and_partial_prune_are_owned_and_never_repeat_destroy() {
        for partial in [false, true] {
            let f = Fixture::new();
            let worker = f.root.join("worker");
            f.create(&worker);
            let admin = f.path.join(".git/worktrees/worker");
            let scope = f.scope();
            f.attempt(
                &scope,
                "remove",
                OperationKind::WorktreeRemove {
                    path: worker.to_str().unwrap().into(),
                    registration: "worker".into(),
                    registration_identity: identity(&admin).into(),
                    delivery: Box::new(wal::WorktreeDeliveryBinding {
                        delivered_to: f.tip.as_str().into(),
                        evidence_digest: "a".repeat(64),
                    }),
                },
            );
            kill_git(
                &f.path,
                &["worktree", "remove", worker.to_str().unwrap()],
                |n, a, _, exit, _| {
                    n == libc::SYS_unlink
                        && !exit
                        && a.starts_with(admin.to_str().unwrap())
                        && !worker.exists()
                },
            );
            assert!(!worker.exists());
            assert!(admin.exists());
            if partial {
                kill_git(
                    &f.path,
                    &["worktree", "prune", "--expire", "now"],
                    |n, a, _, exit, ret| {
                        n == libc::SYS_unlink
                            && a.starts_with(admin.to_str().unwrap())
                            && exit
                            && ret == 0
                    },
                );
            }
            drop(scope);
            fs::write(f.path.join("unrelated"), "keep").unwrap();
            f.driver.prune_worktree(&f.repo, vec![], "remove").unwrap();
            assert!(!admin.exists());
            assert_eq!(
                fs::read_to_string(f.path.join("unrelated")).unwrap(),
                "keep"
            );
            f.driver.prune_worktree(&f.repo, vec![], "remove").unwrap();
        }
    }

    #[test]
    fn a_removal_records_the_identity_of_the_admin_directory() {
        let f = Fixture::new();
        let worker = f.root.join("worker");
        f.create(&worker);
        let expected =
            fgos_git::common_dir_identity::of_path(&f.path.join(".git/worktrees/worker")).unwrap();
        f.remove(&worker, "remove", IgnoredBytes::Preserve).unwrap();
        let chain = Wal::open(&f.repo).unwrap().inspect("remove").unwrap();
        let OperationKind::WorktreeRemove {
            registration_identity,
            ..
        } = &chain.intent().kind
        else {
            panic!("remove did not record a removal")
        };
        assert_eq!(&**registration_identity, expected);
    }

    /// A removal recorded before the disk was renumbered: the record of the common directory names the old
    /// device, and the chain names the admin directory under it.
    #[test]
    fn a_removal_recorded_under_an_alias_device_finishes_and_another_inode_is_refused() {
        for same_inode in [true, false] {
            let f = Fixture::new();
            let worker = f.root.join("worker");
            f.create(&worker);
            let common = f.path.join(".git");
            let admin = common.join("worktrees/worker");
            let record_path = common.join("fgos/identity.json");
            let mut record: serde_json::Value =
                serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
            record["aliases"]
                .as_array_mut()
                .unwrap()
                .push(format!("999999:{}", fs::metadata(&common).unwrap().ino()).into());
            fs::write(&record_path, serde_json::to_vec(&record).unwrap()).unwrap();
            let inode = fs::metadata(&admin).unwrap().ino() + u64::from(!same_inode);
            let scope = f.scope();
            f.attempt(
                &scope,
                "remove",
                OperationKind::WorktreeRemove {
                    path: worker.to_str().unwrap().into(),
                    registration: "worker".into(),
                    registration_identity: format!("999999:{inode}").into(),
                    delivery: Box::new(wal::WorktreeDeliveryBinding {
                        delivered_to: f.tip.as_str().into(),
                        evidence_digest: "a".repeat(64),
                    }),
                },
            );
            drop(scope);
            fs::remove_dir_all(&worker).unwrap();
            let finished = f.driver.prune_worktree(&f.repo, vec![], "remove");
            if same_inode {
                finished.unwrap();
                assert!(!admin.exists());
            } else {
                assert_eq!(
                    finished.unwrap_err().cause,
                    "worktree-admin-identity-changed"
                );
                assert!(admin.exists());
            }
        }
    }

    #[test]
    fn clean_git_refusals_settle_attempts_without_replaying_effects() {
        for action in ["create", "remove", "move"] {
            let f = Fixture::new();
            let path = f.root.join("worker");
            let destination = f.root.join("moved");
            if action != "create" {
                f.create(&path);
            }
            let admin = f.path.join(".git/worktrees/worker");
            let scope = f.scope();
            let kind = match action {
                "create" => OperationKind::WorktreeCreate {
                    path: path.to_str().unwrap().into(),
                    registration: "worker".into(),
                    branch: None,
                    session_id: None,
                },
                "remove" => OperationKind::WorktreeRemove {
                    path: path.to_str().unwrap().into(),
                    registration: "worker".into(),
                    registration_identity: identity(&admin).into(),
                    delivery: Box::new(wal::WorktreeDeliveryBinding {
                        delivered_to: f.tip.as_str().into(),
                        evidence_digest: "a".repeat(64),
                    }),
                },
                _ => OperationKind::WorktreeMove {
                    source: path.to_str().unwrap().into(),
                    destination: destination.to_str().unwrap().into(),
                    registration: "worker".into(),
                    registration_identity: identity(&admin).into(),
                },
            };
            f.attempt(&scope, action, kind);
            let mut command = Command::new("git");
            command.arg("-C").arg(&f.path).arg("worktree");
            match action {
                "create" => {
                    // Git validates the base before any destination effect.
                    command
                        .args(["add", "--detach"])
                        .arg(&path)
                        .arg("missing-base");
                }
                "remove" => {
                    git(&f.path, &["worktree", "lock", path.to_str().unwrap()]);
                    command.arg("remove").arg(&path);
                }
                _ => {
                    git(&f.path, &["worktree", "lock", path.to_str().unwrap()]);
                    command.arg("move").arg(&path).arg(&destination);
                }
            }
            assert!(!command.output().unwrap().status.success());
            drop(scope);
            f.driver
                .repair_worktree_registration(&f.repo, vec![], action)
                .unwrap();
            let wal = Wal::open(&f.repo).unwrap();
            assert!(matches!(
                wal.inspect(action).unwrap().outcome(),
                Some(wal::Outcome::Worktree {
                    completed: false,
                    ..
                })
            ));
            assert_eq!(
                git(
                    &f.path,
                    &[
                        "for-each-ref",
                        "--format=%(refname)",
                        &format!("refs/fgos/git-operations/{action}")
                    ]
                ),
                ""
            );
            f.driver
                .repair_worktree_registration(&f.repo, vec![], action)
                .unwrap();
            if action != "create" {
                assert_payload(&path);
            }
            assert!(!destination.exists());
        }
    }

    #[test]
    fn successful_registered_create_rollback_settles_as_not_completed() {
        let f = Fixture::new();
        let path = f.root.join("rolled-back");
        let scope = f.scope();
        f.attempt(
            &scope,
            "rollback",
            OperationKind::WorktreeCreate {
                path: path.to_str().unwrap().into(),
                registration: "rolled-back".into(),
                branch: None,
                session_id: None,
            },
        );
        git(
            &f.path,
            &[
                "worktree",
                "add",
                "--detach",
                path.to_str().unwrap(),
                f.tip.as_str(),
            ],
        );
        git(&f.path, &["worktree", "remove", path.to_str().unwrap()]);
        drop(scope);
        f.driver
            .repair_worktree_registration(&f.repo, vec![], "rollback")
            .unwrap();
        assert!(matches!(
            Wal::open(&f.repo)
                .unwrap()
                .inspect("rollback")
                .unwrap()
                .outcome(),
            Some(wal::Outcome::Worktree {
                completed: false,
                ..
            })
        ));
        assert!(!path.exists());
        assert_eq!(
            git(
                &f.path,
                &[
                    "for-each-ref",
                    "--format=%(refname)",
                    "refs/fgos/git-operations/rollback"
                ]
            ),
            ""
        );
    }

    fn lock_issue(f: &Fixture, reason: &str, age: Option<std::time::Duration>) -> String {
        let worker = f.root.join("worker");
        git(
            &f.path,
            &["worktree", "add", "--detach", worker.to_str().unwrap()],
        );
        git(
            &f.path,
            &[
                "worktree",
                "lock",
                "--reason",
                reason,
                worker.to_str().unwrap(),
            ],
        );
        if let Some(age) = age {
            let lock = f.path.join(".git/worktrees/worker/locked");
            fs::File::options()
                .write(true)
                .open(lock)
                .unwrap()
                .set_modified(std::time::SystemTime::now() - age)
                .unwrap();
        }
        let issues = f.driver.inspect_worktree_orphans(&f.repo).unwrap();
        assert_eq!(issues.len(), 1, "{issues:?}");
        issues[0].reason.clone()
    }
    #[test]
    fn lock_naming_a_live_process_is_not_a_recovery_finding() {
        let f = Fixture::new();
        let mut holder = Command::new("sleep").arg("60").spawn().unwrap();
        let reason = format!("locked claude agent x (pid {})", holder.id());
        let got = lock_issue(&f, &reason, None);
        holder.kill().unwrap();
        holder.wait().unwrap();
        assert_eq!(got, "locked-by-live-process");
    }
    #[test]
    fn lock_naming_a_dead_or_unparseable_or_reused_owner_stays_a_finding() {
        let mut gone = Command::new("true").spawn().unwrap();
        gone.wait().unwrap();
        let dead = format!("locked agent (pid {})", gone.id());
        assert_eq!(
            lock_issue(&Fixture::new(), &dead, None),
            "locked-registration"
        );
        assert_eq!(
            lock_issue(&Fixture::new(), "held by the user", None),
            "locked-registration"
        );
        // Lock written long before this process existed: the live pid is a reuse.
        let mut late = Command::new("sleep").arg("60").spawn().unwrap();
        let reused = format!("locked agent (pid {})", late.id());
        let got = lock_issue(
            &Fixture::new(),
            &reused,
            Some(std::time::Duration::from_secs(3600)),
        );
        late.kill().unwrap();
        late.wait().unwrap();
        assert_eq!(got, "locked-registration");
    }

    #[test]
    fn missing_checkout_prune_requires_owned_create_and_preserves_unknown_residue() {
        let f = Fixture::new();
        let owned = f.root.join("owned");
        f.create(&owned);
        let admin = f.repo.common_dir().join("worktrees/owned");
        fs::remove_dir_all(&owned).unwrap();
        fs::write(admin.join("unknown"), "keep").unwrap();
        assert!(f
            .driver
            .prune_missing_worktree(&f.repo, vec![], &owned, "fixture", "prune")
            .unwrap_err()
            .cause
            .contains("residue-uncertain"));
        assert!(admin.join("HEAD").exists());
        fs::remove_file(admin.join("unknown")).unwrap();
        f.driver
            .prune_missing_worktree(&f.repo, vec![], &owned, "fixture", "prune")
            .unwrap();
        assert!(!admin.exists());
        let unowned = f.root.join("unowned");
        git(
            &f.path,
            &["worktree", "add", "--detach", unowned.to_str().unwrap()],
        );
        fs::remove_dir_all(&unowned).unwrap();
        assert!(f
            .driver
            .prune_missing_worktree(&f.repo, vec![], &unowned, "fixture", "unowned-prune")
            .unwrap_err()
            .cause
            .contains("ownership-unproven"));
        assert!(f.repo.common_dir().join("worktrees/unowned/HEAD").exists());
    }

    #[test]
    fn missing_owned_detached_history_keeps_its_registration_when_no_delivery_ref_exists() {
        let f = Fixture::new();
        let owned = f.root.join("owned");
        f.create(&owned);
        fs::write(owned.join("valuable"), "keep unique history").unwrap();
        git(&owned, &["add", "valuable"]);
        git(&owned, &["commit", "-qm", "unique detached history"]);
        let tip = git(&owned, &["rev-parse", "HEAD"]);
        fs::remove_dir_all(&owned).unwrap();
        let error = f
            .driver
            .prune_missing_worktree(&f.repo, vec![], &owned, "fixture", "unreachable-prune")
            .unwrap_err();
        assert!(error.cause.contains("tip-unreachable"));
        assert_eq!(
            fs::read_to_string(f.repo.common_dir().join("worktrees/owned/HEAD"))
                .unwrap()
                .trim(),
            tip
        );
        assert_eq!(
            git(&f.path, &["show", &format!("{tip}:valuable")]),
            "keep unique history"
        );
    }

    impl Fixture {
        /// Ignore `ignored-dir/` and `*.log` in every checkout of the fixture repo.
        fn ignore_fixture_patterns(&self) {
            fs::write(
                self.repo.common_dir().join("info/exclude"),
                "ignored-dir/\n*.log\n",
            )
            .unwrap();
        }
        fn remove(&self, path: &Path, id: &str, ignored: IgnoredBytes) -> Result<DiscardedIgnored> {
            self.driver.remove_worktree(
                &self.repo,
                vec![],
                path,
                &WorktreeDelivery {
                    expected_tip: self.tip.clone(),
                    delivered_to: self.tip.clone(),
                    evidence_digest: "a".repeat(64),
                },
                "fixture",
                id,
                ignored,
            )
        }
    }

    #[test]
    fn delivery_is_proven_by_tree_content_under_another_hash_and_the_refusal_names_what_it_compared(
    ) {
        let f = Fixture::new();
        let oid = |text: &str| Oid::parse(text, f.repo.object_format()).unwrap();
        let worker = |name: &str| {
            let path = f.root.join(name);
            f.driver
                .create_worktree(
                    &f.repo,
                    vec![],
                    &WorktreeCreate {
                        path: path.clone(),
                        branch: None,
                        base: f.tip.clone(),
                        session_id: None,
                    },
                    "fixture",
                    &format!("create-{name}"),
                )
                .unwrap();
            fs::write(path.join(name), name).unwrap();
            git(&path, &["add", name]);
            git(&path, &["commit", "-qm", name]);
            let tip = git(&path, &["rev-parse", "HEAD"]);
            (path, tip)
        };
        let remove = |path: &Path, tip: &str, delivered: &str, id: &str| {
            f.driver.remove_worktree(
                &f.repo,
                vec![],
                path,
                &WorktreeDelivery {
                    expected_tip: oid(tip),
                    delivered_to: oid(delivered),
                    evidence_digest: "a".repeat(64),
                },
                "fixture",
                id,
                IgnoredBytes::Preserve,
            )
        };
        // A land under another hash: same tree, a different commit that does not descend from the tip.
        let (landed_path, landed_tip) = worker("landed");
        let rewritten = git(
            &f.path,
            &[
                "commit-tree",
                &format!("{landed_tip}^{{tree}}"),
                "-p",
                f.tip.as_str(),
                "-m",
                "landed elsewhere",
            ],
        );
        git(&f.path, &["branch", "delivered", &rewritten]);
        remove(&landed_path, &landed_tip, &rewritten, "by-content").unwrap();
        assert!(!landed_path.exists());
        // Content on no commit reachable from the target stays refused, naming what was compared.
        let (kept_path, kept_tip) = worker("kept");
        let error = remove(&kept_path, &kept_tip, &rewritten, "unproven").unwrap_err();
        let tree = git(&f.path, &["rev-parse", &format!("{kept_tip}^{{tree}}")]);
        assert!(error.cause.starts_with("worktree-delivery-unproven"));
        for named in [kept_tip.as_str(), tree.as_str(), rewritten.as_str()] {
            assert!(error.cause.contains(named), "{named} in {}", error.cause);
        }
        assert!(kept_path.exists());
        // A tip that reverts its own change back to a pre-fork tree matches a commit the tip already
        // contains; that is not delivery.
        let (reverted_path, _) = worker("reverted");
        git(
            &reverted_path,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "revert",
                "--no-edit",
                "HEAD",
            ],
        );
        let reverted_tip = git(&reverted_path, &["rev-parse", "HEAD"]);
        let error = remove(&reverted_path, &reverted_tip, f.tip.as_str(), "reverted").unwrap_err();
        assert!(
            error.cause.starts_with("worktree-delivery-unproven"),
            "{}",
            error.cause
        );
        assert!(reverted_path.exists());
    }

    #[test]
    fn discarding_ignored_bytes_removes_only_them_then_the_worktree_and_reports_count_and_bytes() {
        let f = Fixture::new();
        f.ignore_fixture_patterns();
        let path = f.root.join("worker");
        f.create(&path);
        fs::create_dir_all(path.join("ignored-dir/sub")).unwrap();
        fs::write(path.join("ignored-dir/a"), "12345").unwrap();
        fs::write(path.join("ignored-dir/sub/b"), "123").unwrap();
        fs::write(path.join("x.log"), "1234").unwrap();
        // An untracked directory holding only ignored bytes is listed with them.
        fs::create_dir(path.join("nested")).unwrap();
        fs::write(path.join("nested/deep.log"), "1234").unwrap();
        // Without the opt-in the port still preserves ignored bytes.
        assert_eq!(
            f.remove(&path, "keep", IgnoredBytes::Preserve)
                .unwrap_err()
                .cause,
            "worktree-ignored-bytes-preserved"
        );
        assert_eq!(fs::read(path.join("x.log")).unwrap(), b"1234");
        let discarded = f.remove(&path, "discard", IgnoredBytes::Discard).unwrap();
        assert_eq!(
            discarded,
            DiscardedIgnored {
                files: 4,
                bytes: 16
            }
        );
        assert!(!path.exists());
        assert!(!f.repo.common_dir().join("worktrees/worker").exists());
    }

    #[test]
    fn discarding_refuses_the_main_checkout_and_any_unregistered_path_and_keeps_their_bytes() {
        let f = Fixture::new();
        f.ignore_fixture_patterns();
        fs::write(f.path.join("x.log"), "main").unwrap();
        assert_eq!(
            f.remove(&f.path, "main", IgnoredBytes::Discard)
                .unwrap_err()
                .cause,
            "worktree-identity-refused"
        );
        assert_eq!(fs::read(f.path.join("x.log")).unwrap(), b"main");
        // A directory inside the main checkout, a plain directory outside any
        // repository and a separate repository are not registered linked worktrees.
        let inside = f.path.join("ignored-dir");
        let plain = f.root.join("plain");
        let foreign = f.root.join("foreign");
        git(&f.root, &["init", "-q", "foreign"]);
        for (dir, cause) in [
            (&inside, "worktree-identity-refused"),
            (&plain, "untrusted-worktree"),
            (&foreign, "untrusted-worktree"),
        ] {
            fs::create_dir_all(dir).unwrap();
            fs::write(dir.join("x.log"), "keep").unwrap();
            assert_eq!(
                f.remove(dir, "unregistered", IgnoredBytes::Discard)
                    .unwrap_err()
                    .cause,
                cause,
                "{}",
                dir.display()
            );
            assert_eq!(fs::read(dir.join("x.log")).unwrap(), b"keep");
        }
    }

    /// The discard of a generated branch's checkout: whatever its state, and no other checkout.
    #[test]
    fn discarding_a_generated_worktree_takes_only_a_linked_checkout_under_the_prefix() {
        let f = Fixture::new();
        let add = |name: &str, branch: &str| {
            let path = f.root.join(name);
            git(
                &f.path,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "-b",
                    branch,
                    path.to_str().unwrap(),
                ],
            );
            path
        };
        let generated = add("generated", "gen/one");
        let other = add("other", "work/one");
        let detached = f.root.join("detached");
        f.create(&detached);
        // Dirty, holding a commit nobody has, and locked.
        fs::write(generated.join("made"), "made").unwrap();
        git(&generated, &["add", "made"]);
        git(&generated, &["commit", "-qm", "made"]);
        fs::write(generated.join("binary"), "dirty").unwrap();
        git(&f.path, &["worktree", "lock", generated.to_str().unwrap()]);

        let discard = |path: &Path, prefix: &str| {
            f.driver
                .discard_generated_worktree(&f.repo, vec![], path, prefix)
        };
        for (path, prefix) in [
            (&f.path, "refs/heads/gen/"),
            (&other, "refs/heads/gen/"),
            (&detached, "refs/heads/gen/"),
            (&f.root.join("absent"), "refs/heads/gen/"),
            (&generated, "refs/heads/"),
            (&generated, "refs/heads/gen"),
        ] {
            let cause = discard(path, prefix).unwrap_err().cause;
            assert!(
                cause.starts_with("worktree-discard-refused"),
                "{} {prefix}: {cause}",
                path.display()
            );
        }
        assert!(other.exists() && detached.exists() && generated.exists());
        discard(&generated, "refs/heads/gen/").unwrap();
        assert!(!generated.exists());
        assert!(!f.repo.common_dir().join("worktrees/generated").exists());
    }

    #[test]
    fn committed_state_refuses_main_checkout_and_untouched_checkout_removes_cleanly() {
        let f = Fixture::new();
        let err = f
            .driver
            .materialize_committed_state(&f.repo, vec![], f.tip.as_str())
            .unwrap_err();
        assert_eq!(err.cause, "worktree-identity-refused");

        fs::write(f.path.join(".fgos/rules.json"), "{\"rule\":\"active\"}\n").unwrap();
        git(&f.path, &["add", ".fgos/rules.json"]);
        git(&f.path, &["commit", "-qm", "tracked fgos rules"]);
        let tip = git(&f.path, &["rev-parse", "HEAD"]);
        let tip_oid = Oid::parse(&tip, f.repo.object_format()).unwrap();

        let path = f.root.join("worker");
        f.driver
            .create_worktree(
                &f.repo,
                vec![],
                &WorktreeCreate {
                    path: path.clone(),
                    branch: None,
                    base: tip_oid.clone(),
                    session_id: None,
                },
                "fixture",
                "create-worker",
            )
            .unwrap();

        assert!(!path.join(".fgos/rules.json").exists());
        let worker_repo = match f.driver.resolve_repo(&path, &f.path).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!("worker repo missing"),
        };
        f.driver
            .materialize_committed_state(&worker_repo, vec![], &tip)
            .unwrap();
        assert!(path.join(".fgos/rules.json").exists());

        let discarded = f
            .driver
            .remove_worktree(
                &f.repo,
                vec![],
                &path,
                &WorktreeDelivery {
                    expected_tip: tip_oid.clone(),
                    delivered_to: tip_oid,
                    evidence_digest: "a".repeat(64),
                },
                "fixture",
                "remove-untouched",
                IgnoredBytes::Discard,
            )
            .unwrap();
        assert_eq!(discarded, DiscardedIgnored::default());
        assert!(!path.exists());
    }

    #[test]
    fn marking_a_tracked_path_skip_worktree_hides_its_local_edit_and_refuses_an_untracked_one() {
        let f = Fixture::new();
        fs::create_dir(f.path.join("conf")).unwrap();
        fs::write(f.path.join("conf/a.toml"), "one\n").unwrap();
        git(&f.path, &["add", "conf/a.toml"]);
        git(&f.path, &["commit", "-qm", "tracked conf"]);
        let tip = Oid::parse(
            &git(&f.path, &["rev-parse", "HEAD"]),
            f.repo.object_format(),
        )
        .unwrap();
        let path = f.root.join("marked");
        f.driver
            .create_worktree(
                &f.repo,
                vec![],
                &WorktreeCreate {
                    path: path.clone(),
                    branch: None,
                    base: tip,
                    session_id: None,
                },
                "fixture",
                "create-marked",
            )
            .unwrap();
        let worker = match f.driver.resolve_repo(&path, &f.path).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!("worker repo missing"),
        };
        f.driver
            .mark_skip_worktree(&worker, vec![], &["conf/a.toml"])
            .unwrap();
        fs::write(path.join("conf/a.toml"), "edited\n").unwrap();
        assert_eq!(git(&path, &["status", "--porcelain"]), "");
        assert!(f
            .driver
            .mark_skip_worktree(&worker, vec![], &["missing.toml"])
            .is_err());
    }

    #[test]
    fn discarding_refuses_a_worktree_with_tracked_or_untracked_changes_and_keeps_its_ignored_bytes()
    {
        for change in ["tracked", "untracked"] {
            let f = Fixture::new();
            f.ignore_fixture_patterns();
            let path = f.root.join("worker");
            f.create(&path);
            fs::write(path.join("x.log"), "keep").unwrap();
            match change {
                "tracked" => fs::write(path.join("binary"), "edited").unwrap(),
                _ => fs::write(path.join("notes"), "user bytes").unwrap(),
            }
            assert_eq!(
                f.remove(&path, "dirty", IgnoredBytes::Discard)
                    .unwrap_err()
                    .cause,
                "worktree-dirty-preserved",
                "{change}"
            );
            assert_eq!(fs::read(path.join("x.log")).unwrap(), b"keep");
        }
    }

    #[test]
    fn a_link_to_the_main_checkouts_installation_is_not_dirt_and_removal_keeps_its_target() {
        let mut f = Fixture::new();
        let main = f.repo.trusted_main_root().to_path_buf();
        fs::create_dir_all(main.join(".fgos")).unwrap();
        fs::write(main.join(".fgos/tracked"), "state").unwrap();
        git(&main, &["add", ".fgos/tracked"]);
        git(&main, &["commit", "-qm", "state"]);
        f.tip = Oid::parse(&git(&main, &["rev-parse", "HEAD"]), f.repo.object_format()).unwrap();
        fs::create_dir_all(main.join(".fgos/installation")).unwrap();
        fs::write(main.join(".fgos/installation/keep"), "release").unwrap();
        let path = f.root.join("worker");
        f.create(&path);
        let link = path.join(".fgos/installation");
        fs::create_dir_all(path.join(".fgos")).unwrap();

        symlink(f.root.join("elsewhere"), &link).unwrap();
        assert_eq!(
            f.remove(&path, "foreign", IgnoredBytes::Discard)
                .unwrap_err()
                .cause,
            "worktree-dirty-preserved"
        );
        fs::remove_file(&link).unwrap();

        symlink(main.join(".fgos/installation"), &link).unwrap();
        f.remove(&path, "linked", IgnoredBytes::Discard).unwrap();
        assert!(!path.exists());
        assert_eq!(
            fs::read(main.join(".fgos/installation/keep")).unwrap(),
            b"release"
        );
    }

    #[test]
    fn discarding_removes_an_ignored_symlink_itself_and_never_what_it_points_at() {
        let f = Fixture::new();
        f.ignore_fixture_patterns();
        let outside = f.root.join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("keep"), "outside bytes").unwrap();
        let path = f.root.join("worker");
        f.create(&path);
        fs::create_dir(path.join("ignored-dir")).unwrap();
        symlink(&outside, path.join("ignored-dir/escape")).unwrap();
        symlink(outside.join("keep"), path.join("escape.log")).unwrap();
        let discarded = f.remove(&path, "symlinks", IgnoredBytes::Discard).unwrap();
        let link_bytes =
            (outside.as_os_str().len() + outside.join("keep").as_os_str().len()) as u64;
        assert_eq!(
            discarded,
            DiscardedIgnored {
                files: 2,
                bytes: link_bytes
            }
        );
        assert!(!path.exists());
        assert_eq!(fs::read(outside.join("keep")).unwrap(), b"outside bytes");
    }

    #[test]
    fn discarding_refuses_an_ignored_directory_that_holds_a_nested_repository_and_deletes_nothing()
    {
        let f = Fixture::new();
        f.ignore_fixture_patterns();
        let path = f.root.join("worker");
        f.create(&path);
        fs::write(path.join("x.log"), "keep").unwrap();
        fs::create_dir(path.join("ignored-dir")).unwrap();
        git(&path.join("ignored-dir"), &["init", "-q", "nested"]);
        fs::write(path.join("ignored-dir/nested/work"), "own history").unwrap();
        assert_eq!(
            f.remove(&path, "nested", IgnoredBytes::Discard)
                .unwrap_err()
                .cause,
            "worktree-ignored-repository-preserved"
        );
        assert_eq!(fs::read(path.join("x.log")).unwrap(), b"keep");
        assert_eq!(
            fs::read(path.join("ignored-dir/nested/work")).unwrap(),
            b"own history"
        );
        assert_eq!(
            git(
                &path.join("ignored-dir/nested"),
                &["rev-parse", "--is-inside-work-tree"]
            ),
            "true"
        );
    }
    fn add_worktree(f: &Fixture, name: &str) -> std::time::Duration {
        let started = std::time::Instant::now();
        f.driver
            .create_worktree(
                &f.repo,
                vec![],
                &WorktreeCreate {
                    path: f.root.join(name),
                    branch: None,
                    base: f.tip.clone(),
                    session_id: None,
                },
                "fixture",
                name,
            )
            .unwrap();
        started.elapsed()
    }
    #[test]
    fn a_thousand_finished_refs_chains_drain_through_compact_and_worktree_add_is_no_slower() {
        const FINISHED: usize = 1_000;
        const ADDS: usize = 5;
        struct Open;
        impl wal::PublicationAuthority for Open {
            fn validate_publication_borrow(&self, _: &Intent) -> wal::WalResult<()> {
                Ok(())
            }
        }
        let f = Fixture::new();
        // A worktree that existed and was removed: its create chain no longer proves anything.
        let gone = f.root.join("gone");
        add_worktree(&f, "gone");
        f.remove(&gone, "gone-remove", IgnoredBytes::Preserve)
            .unwrap();
        let live = f.root.join("live");
        add_worktree(&f, "live");
        let wal = Wal::open(&f.repo).unwrap();
        // The finished backlog, written through the journal as `ensure_branch` leaves each chain.
        // Each chain has its own id, so they are written side by side: the records are fsynced, and concurrent
        // syncs share a journal commit, which one chain after another cannot.
        const SEEDERS: usize = 32;
        let (tip, object_format) = (f.tip.as_str(), f.repo.object_format());
        let seed = |n: usize| {
            let next = Tip::Oid(tip.into());
            let intent = Intent {
                kind: OperationKind::RefUpdate { worktree: None },
                request_digest: wal::canonical_digest(&n).unwrap(),
                repo_identity: wal.repository_identity().into(),
                resource_set: vec![format!("refs/heads/seed-{n}")],
                authority_binding: "fixture".into(),
                writer_identity: "fixture".into(),
                object_format,
                expected: Tip::Absent,
                next: next.clone(),
            };
            let id = format!("seed-{n}");
            let Begin::Created(chain) = wal.begin(&id, intent, &Open).unwrap() else {
                panic!()
            };
            let chain = wal.append(&chain, Phase::Prepared).unwrap();
            let chain = wal
                .append(
                    &chain,
                    Phase::TargetAttempt {
                        prior_target_attempt: None,
                        expected: Tip::Absent,
                        next: next.clone(),
                    },
                )
                .unwrap();
            let chain = wal
                .append(
                    &chain,
                    Phase::Outcome(wal::Outcome::Success {
                        observed: next.clone(),
                        attribution: wal::Attribution::ThisInvocationWonCas,
                    }),
                )
                .unwrap();
            let chain = wal
                .append(
                    &chain,
                    Phase::PinReleaseAttempt {
                        prior_target_attempt: None,
                        expected: next,
                        next: Tip::Absent,
                    },
                )
                .unwrap();
            wal.append(&chain, Phase::PinReleased).unwrap();
        };
        std::thread::scope(|threads| {
            for first in 0..SEEDERS {
                let seed = &seed;
                threads.spawn(move || (first..FINISHED).step_by(SEEDERS).for_each(seed));
            }
        });
        let real = RefName::parse("refs/heads/real").unwrap();
        let first = f
            .driver
            .ensure_branch(&f.repo, vec![], &real, &f.tip, "fixture", "real-ref")
            .unwrap();
        // gone create, gone remove, real-ref and the live create, besides the seeded backlog.
        let scan = wal.scan(wal::WAL_SCAN_BOUND).unwrap();
        assert_eq!(scan.retained_terminal, FINISHED + 4);
        let median = |mut samples: Vec<std::time::Duration>| {
            samples.sort();
            samples[samples.len() / 2]
        };
        let with_backlog = median(
            (0..ADDS)
                .map(|n| add_worktree(&f, &format!("with-backlog-{n}")))
                .collect(),
        );
        let started = std::time::Instant::now();
        let drained = fgos_git::incidents::compact_git_journal(
            &f.root,
            &f.path,
            std::time::SystemTime::now(),
            false,
            &wal::PassBound::UNBOUNDED,
        )
        .unwrap();
        let drain = started.elapsed();
        let after_drain = median(
            (0..ADDS)
                .map(|n| add_worktree(&f, &format!("after-drain-{n}")))
                .collect(),
        );
        eprintln!(
            "drain of {FINISHED} finished chains: {drain:?}; worktree add with the backlog {with_backlog:?}, after the drain {after_drain:?}"
        );
        assert!(drained.drained.skipped.is_empty(), "{:?}", drained.drained);
        assert_eq!(drained.drained.compacted.len(), FINISHED + 3);
        // A create stays while its checkout exists: prune proves ownership from it.
        let mut kept = drained.drained.kept.clone();
        kept.sort();
        let mut expected_kept: Vec<String> =
            (0..ADDS).map(|n| format!("with-backlog-{n}")).collect();
        expected_kept.push("live".into());
        expected_kept.sort();
        assert_eq!(kept, expected_kept);
        assert!(live.exists());
        let after = wal.scan(wal::WAL_SCAN_BOUND).unwrap();
        assert_eq!(after.ledger_entries, FINISHED + 3);
        // Only the create chains added after the drain and the kept creates remain on disk.
        assert_eq!(after.retained_terminal, 1 + 2 * ADDS);
        // Draining does not slow the hot path: with fewer retained chains the add costs no more than with the
        // backlog (the slack absorbs scheduler noise on a loaded machine).
        assert!(
            after_drain <= with_backlog + std::time::Duration::from_millis(250),
            "add after the drain {after_drain:?} vs with the backlog {with_backlog:?}"
        );
        // A same-id replay of a drained Refs chain answers from its receipt, never as a new operation.
        f.driver
            .ensure_branch(&f.repo, vec![], &real, &f.tip, "fixture", "real-ref")
            .unwrap();
        let replayed = wal.scan(wal::WAL_SCAN_BOUND).unwrap();
        assert_eq!(replayed.retained_terminal, after.retained_terminal);
        assert_eq!(replayed.ledger_entries, after.ledger_entries);
        assert_eq!(first.operation_id, "real-ref");
        // A drained Worktree id replays as recovery-required, never as a second create.
        let again = f.driver.create_worktree(
            &f.repo,
            vec![],
            &WorktreeCreate {
                path: gone,
                branch: None,
                base: f.tip.clone(),
                session_id: None,
            },
            "fixture",
            "gone",
        );
        let again = again.unwrap_err();
        assert!(
            again.code == ResultCode::RecoveryRequired,
            "{:?} {}",
            again.code,
            again.cause
        );
    }
}

mod topology {
    use fgos_git::{GitDriver, ResolveRepo};
    use std::{
        fs,
        path::{Path, PathBuf},
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// A main checkout `<root>/repo` with one commit and a linked worktree `<root>/linked`.
    fn repo_with_linked_worktree() -> (PathBuf, PathBuf, PathBuf) {
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-worktree-topology-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let root = fgos_process::path::plain_path(&fs::canonicalize(root).unwrap());
        git(&root, &["init", "-q", "--initial-branch=trunk", "repo"]);
        let main = root.join("repo");
        fs::write(main.join("file"), "x").unwrap();
        git(&main, &["add", "."]);
        git(&main, &["commit", "-qm", "fixture"]);
        let linked = root.join("linked");
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "linked",
                linked.to_str().unwrap(),
            ],
        );
        (root, main, linked)
    }

    fn trusted_work_tree(root: &Path, main: &Path, linked: &Path) -> Option<PathBuf> {
        let driver = GitDriver::new(&root.join("state")).unwrap();
        match driver.resolve_repo(linked, main).unwrap() {
            ResolveRepo::Repository(repo) => repo.work_tree().map(Path::to_path_buf),
            other => panic!("expected a repository, got {other:?}"),
        }
    }

    #[test]
    fn a_linked_worktree_is_trusted_with_the_backlink_git_wrote() {
        let (root, main, linked) = repo_with_linked_worktree();
        assert_eq!(
            trusted_work_tree(&root, &main, &linked),
            Some(fs::canonicalize(&linked).unwrap())
        );
        // The same worktree reached through a subdirectory.
        fs::create_dir(linked.join("sub")).unwrap();
        assert_eq!(
            trusted_work_tree(&root, &main, &linked.join("sub")),
            Some(fs::canonicalize(&linked).unwrap())
        );
    }

    #[test]
    fn a_linked_worktree_is_trusted_when_the_backlink_is_relative_to_the_admin_directory() {
        let (root, main, linked) = repo_with_linked_worktree();
        let backlink = main.join(".git/worktrees/linked/gitdir");
        assert!(fs::read_to_string(&backlink)
            .unwrap()
            .trim_end()
            .ends_with(".git"));
        fs::write(&backlink, "../../../../linked/.git\n").unwrap();
        assert_eq!(
            trusted_work_tree(&root, &main, &linked),
            Some(fs::canonicalize(&linked).unwrap())
        );
    }

    #[test]
    fn a_directory_under_the_main_checkout_with_its_own_git_entry_is_still_untrusted() {
        let (root, main, _linked) = repo_with_linked_worktree();
        let nested = main.join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join(".git"), "gitdir: elsewhere\n").unwrap();
        let driver = GitDriver::new(&root.join("state")).unwrap();
        let error = driver.resolve_repo(&nested, &main).unwrap_err();
        assert_eq!(error.cause, "untrusted-worktree");
    }
}
