// Linux only: its Git children run through a borrowed lock, which on Windows needs a helper executable that a library test harness is not; the Windows proof of this port runs from apps/fgos/tests/windows_git_custody.rs, and its fixture reads Unix device and inode numbers.
#![cfg(target_os = "linux")]
use fgos_git::*;
use fgos_holder_lock::{acquire, Acquire, BorrowedHandle, Handle, Mode, Resource, Wait};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
include!("support/signing.rs");
include!("support/ignored_tree.rs");
static SERIAL: AtomicU64 = AtomicU64::new(0);
fn git(root: &Path, args: &[&str]) -> String {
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
struct Fixture {
    temp: PathBuf,
    main: PathBuf,
    tree: PathBuf,
    driver: GitDriver,
    repo: RepoHandle,
    lease: Option<Handle>,
}
impl Fixture {
    fn new() -> Self {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let temp = fgos_process::test_support::temp_dir().join(format!(
            "fgos-p05-{}-{}",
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
        git(&main, &["add", "."]);
        git(&main, &["commit", "-qm", "base"]);
        let tree = temp.join("producer");
        git(
            &main,
            &["worktree", "add", "-qb", "producer", tree.to_str().unwrap()],
        );
        let fence = main.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        let m = fs::metadata(&tree).unwrap();
        let birth = m
            .created()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let key = format!("dispatch-cwd--{}-{}-{}.lock", m.dev(), m.ino(), birth);
        let lease = match acquire(
            &Resource::new("dispatch-cwd", main.join(".fgos/locks").join(key)),
            Mode::Ex,
            Wait::Ms(100),
            5000,
        ) {
            Acquire::Acquired(h) => h,
            other => panic!("{other:?}"),
        };
        let driver = GitDriver::new(&temp).unwrap();
        let repo = match driver.resolve_repo(&tree, &main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        Self {
            temp,
            main,
            tree,
            driver,
            repo,
            lease: Some(lease),
        }
    }
    fn held(&self) -> Vec<BorrowedHandle<'_>> {
        vec![BorrowedHandle::new(self.lease.as_ref().unwrap()).unwrap()]
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        drop(self.lease.take());
        fs::remove_dir_all(&self.temp).unwrap();
    }
}
#[test]
fn literal_scoped_commit_real_hook_and_replay() {
    let f = Fixture::new();
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::write(f.tree.join("[literal]"), "selected").unwrap();
    fs::write(f.tree.join("outside"), "outside").unwrap();
    let request = CommitRequest {
        writes: vec!["[literal]".into()],
        message: "consumer message\n\nbody\n".into(),
    };
    let result = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request,
            "fixture",
            "exact",
            &wal::OsFileSystem,
        )
        .unwrap();
    assert_eq!(result.status, ResultCode::Committed);
    assert_eq!(result.files, vec!["[literal]"]);
    assert_eq!(
        f.driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &request,
                "fixture",
                "exact",
                &wal::OsFileSystem
            )
            .unwrap()
            .oid,
        result.oid
    );
    assert_eq!(
        git(&f.tree, &["show", "-s", "--format=%B"]),
        "consumer message\n\nbody"
    );
    assert!(f.tree.join("outside").exists());
}
#[test]
fn hook_tree_tampering_reports_real_effect() {
    let f = Fixture::new();
    let hooks = f.main.join("hooks");
    fs::create_dir(&hooks).unwrap();
    let hook = hooks.join("pre-commit");
    fgos_process::test_support::install_script(&hook, b"#!/bin/sh\nprintf hook > a\ngit add a\n");
    git(&f.main, &["config", "core.hooksPath", "hooks"]);
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::write(f.tree.join("a"), "producer").unwrap();
    let request = CommitRequest {
        writes: vec!["a".into()],
        message: "commit".into(),
    };
    let result = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request,
            "fixture",
            "hook",
            &wal::OsFileSystem,
        )
        .unwrap();
    assert_eq!(result.status, ResultCode::CommittedButContractViolation);
    assert!(result.oid.is_some());
    assert_eq!(git(&f.tree, &["show", "HEAD:a"]), "hook");
}
#[test]
fn a_hook_refusal_closes_the_operation_with_the_same_cause_on_a_merge_head_as_on_a_plain_head() {
    let mut causes = Vec::new();
    for merge in [false, true] {
        let f = Fixture::new();
        if merge {
            fs::write(f.main.join("incoming"), "target\n").unwrap();
            git(&f.main, &["add", "."]);
            git(&f.main, &["commit", "-qm", "target"]);
            fs::write(f.tree.join("own"), "producer\n").unwrap();
            git(&f.tree, &["add", "own"]);
            git(&f.tree, &["commit", "-qm", "producer"]);
            git(
                &f.tree,
                &["merge", "-q", "--no-ff", "-m", "merge target", "trunk"],
            );
            let parents = git(&f.tree, &["rev-list", "--parents", "-n1", "HEAD"]);
            assert_eq!(parents.split_whitespace().count(), 3);
        }
        let hooks = f.main.join("hooks");
        fs::create_dir(&hooks).unwrap();
        let hook = hooks.join("pre-commit");
        fgos_process::test_support::install_script(&hook, b"#!/bin/sh\necho refused >&2\nexit 1\n");
        git(&f.main, &["config", "core.hooksPath", "hooks"]);
        let baseline = f
            .driver
            .preflight_commit(&f.repo, f.held(), None, None)
            .unwrap();
        fs::write(f.tree.join("a"), "producer").unwrap();
        let request = CommitRequest {
            writes: vec!["a".into()],
            message: "commit".into(),
        };
        let error = f
            .driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &request,
                "fixture",
                "refused",
                &wal::OsFileSystem,
            )
            .unwrap_err();
        let outcome = f
            .driver
            .recover_scoped_commit(&f.repo, f.held(), "fixture", "refused", &wal::OsFileSystem)
            .unwrap();
        assert!(
            matches!(&outcome, wal::Outcome::CommitRejected { cause } if *cause == error.cause),
            "{outcome:?} vs {error:?}"
        );
        assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), baseline.head);
        causes.push(error.cause);
    }
    assert_eq!(causes[0], causes[1]);
}
#[test]
fn sync_clean_and_conflict_resolution_have_exact_parents() {
    for conflict in [false, true] {
        let f = Fixture::new();
        if conflict {
            fs::write(f.tree.join("a"), "producer\n").unwrap();
            git(&f.tree, &["commit", "-qam", "producer"]);
        }
        fs::write(
            f.main.join(if conflict { "a" } else { "incoming" }),
            "target\n",
        )
        .unwrap();
        git(&f.main, &["add", "."]);
        git(&f.main, &["commit", "-qm", "target"]);
        let head = git(&f.tree, &["rev-parse", "HEAD"]);
        let target = git(&f.main, &["rev-parse", "HEAD"]);
        let oid = Oid::parse(&target, ObjectFormat::Sha1).unwrap();
        let first = f
            .driver
            .start_sync(&f.repo, f.held(), &oid, "consumer sync", "fixture", "sync")
            .unwrap();
        if conflict {
            assert_eq!(first.state, "conflicted-open");
            assert_eq!(first.resolver_grant, vec!["a"]);
            assert!(f
                .driver
                .continue_sync(&f.repo, f.held(), "fixture", "sync")
                .unwrap_err()
                .cause
                .contains("conflict-markers"));
            fs::write(f.tree.join("a"), "resolved\n").unwrap();
            let result = f
                .driver
                .continue_sync(&f.repo, f.held(), "fixture", "sync")
                .unwrap();
            assert_eq!(result.state, "done");
        } else {
            assert_eq!(first.state, "done");
        }
        assert_eq!(
            git(&f.tree, &["show", "-s", "--format=%P"]),
            format!("{head} {target}")
        );
    }
}
// Git refuses to merge over a skip-worktree file rewritten with the same bytes, because it never compared them.
#[test]
fn a_sync_merges_over_a_hidden_file_rewritten_with_the_same_bytes() {
    let f = Fixture::new();
    git(&f.tree, &["update-index", "--skip-worktree", "a"]);
    fs::write(f.main.join("a"), "incoming\n").unwrap();
    git(&f.main, &["commit", "-qam", "incoming"]);
    let bytes = fs::read(f.tree.join("a")).unwrap();
    fs::remove_file(f.tree.join("a")).unwrap();
    fs::write(f.tree.join("a"), bytes).unwrap();
    let oid = Oid::parse(&git(&f.main, &["rev-parse", "HEAD"]), ObjectFormat::Sha1).unwrap();
    let synced = f
        .driver
        .start_sync(&f.repo, f.held(), &oid, "consumer sync", "fixture", "sync")
        .unwrap();
    assert_eq!(synced.state, "done");
    assert_eq!(fs::read_to_string(f.tree.join("a")).unwrap(), "incoming\n");
}

/// Rewrites the journal of the open sync `id` so its intent carries `declared`, the shape an earlier
/// release recorded; every later record is written again on top of it.
fn record_declared_files(f: &Fixture, id: &str, declared: wal::IntentFile) {
    struct Seed;
    impl wal::PublicationAuthority for Seed {
        fn validate_publication_borrow(&self, _: &wal::Intent) -> wal::WalResult<()> {
            Ok(())
        }
    }
    let journal = wal::Wal::open(&f.repo).unwrap();
    let written = journal.inspect(id).unwrap();
    let mut intent = written.intent().clone();
    let wal::OperationKind::Sync(ref mut payload) = intent.kind else {
        panic!("not a sync intent")
    };
    payload.files = vec![declared];
    fs::remove_dir_all(f.main.join(".git/fgos/git/operations").join(id)).unwrap();
    let wal::Begin::Created(mut chain) = journal.begin(id, intent, &Seed).unwrap() else {
        panic!()
    };
    for record in &written.records()[1..] {
        chain = journal.append(&chain, record.phase.clone()).unwrap();
    }
}
#[test]
fn recovery_of_a_sync_record_with_declared_files_continues_and_aborts_but_cannot_be_asked_again() {
    let content = wal::IntentFile::Bytes(wal::DeclaredBytes {
        path: "a".into(),
        bytes: Some(b"declared\n".to_vec()),
    });
    let blob = wal::IntentFile::Blob(wal::DeclaredBlob {
        path: "a".into(),
        blob: Some("e".repeat(40)),
    });
    for (declared, finish) in [
        (content.clone(), true),
        (content, false),
        (blob.clone(), true),
        (blob, false),
    ] {
        let f = Fixture::new();
        fs::write(f.tree.join("own"), "producer\n").unwrap();
        git(&f.tree, &["add", "own"]);
        git(&f.tree, &["commit", "-qm", "producer"]);
        let head = git(&f.tree, &["rev-parse", "HEAD"]);
        fs::write(f.main.join("a"), "target\n").unwrap();
        git(&f.main, &["commit", "-qam", "target moves on"]);
        let oid = Oid::parse(&git(&f.main, &["rev-parse", "HEAD"]), ObjectFormat::Sha1).unwrap();
        let prepare = |message: &str| {
            f.driver
                .prepare_sync(&f.repo, f.held(), &oid, message, "fixture", "old")
        };
        assert_eq!(prepare("catch-up").unwrap().state, "prepared");
        assert_eq!(prepare("catch-up").unwrap().state, "in-progress");
        assert_eq!(prepare("changed").unwrap_err().cause, "operation-id-reused");
        record_declared_files(&f, "old", declared);
        assert_eq!(
            prepare("catch-up").unwrap_err().cause,
            "operation-id-reused"
        );
        if finish {
            let done = f
                .driver
                .continue_sync(&f.repo, f.held(), "fixture", "old")
                .unwrap();
            assert_eq!(done.state, "done");
            assert_eq!(
                git(&f.tree, &["show", "-s", "--format=%P"]),
                format!("{head} {}", oid.as_str())
            );
            // The recorded content is never applied: the merge result is what gets committed.
            assert_eq!(git(&f.tree, &["show", "HEAD:a"]), "target");
        } else {
            let aborted = f
                .driver
                .abort_sync(&f.repo, f.held(), "fixture", "old")
                .unwrap();
            assert_eq!(aborted.state, "conflict-aborted");
            assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), head);
        }
        assert_eq!(git(&f.tree, &["status", "--porcelain"]), "");
    }
}

#[test]
fn sync_prepare_keeps_a_trunk_only_store_change_and_restores_a_branch_store_change() {
    let f = Fixture::new();
    let (trunk, own) = (".fgos/events/trunk.jsonl", ".fgos/events/own.jsonl");
    fs::create_dir_all(f.main.join(".fgos/events")).unwrap();
    fs::write(f.main.join(trunk), "1\n").unwrap();
    fs::write(f.main.join(own), "1\n").unwrap();
    git(&f.main, &["add", trunk, own]);
    git(&f.main, &["commit", "-qm", "store"]);
    git(&f.tree, &["merge", "-q", "--ff-only", "trunk"]);
    git(&f.tree, &["update-index", "--skip-worktree", trunk, own]);
    fs::remove_dir_all(f.tree.join(".fgos")).unwrap();
    // The branch changes one store path in a commit; the trunk changes the other.
    git(&f.tree, &["update-index", "--no-skip-worktree", own]);
    fs::create_dir_all(f.tree.join(".fgos/events")).unwrap();
    fs::write(f.tree.join(own), "1\nbranch\n").unwrap();
    git(&f.tree, &["add", own]);
    git(&f.tree, &["commit", "-qm", "producer store"]);
    git(&f.tree, &["update-index", "--skip-worktree", own]);
    fs::remove_dir_all(f.tree.join(".fgos")).unwrap();
    fs::write(f.main.join(trunk), "1\n2\n").unwrap();
    fs::write(f.main.join(own), "1\ntrunk\n").unwrap();
    git(&f.main, &["commit", "-qam", "trunk store moves on"]);
    let oid = Oid::parse(&git(&f.main, &["rev-parse", "HEAD"]), ObjectFormat::Sha1).unwrap();
    f.driver
        .prepare_sync(&f.repo, f.held(), &oid, "catch-up", "fixture", "trunk-only")
        .unwrap();
    let done = f
        .driver
        .continue_sync(&f.repo, f.held(), "fixture", "trunk-only")
        .unwrap();
    assert_eq!(done.state, "done");
    assert_eq!(git(&f.tree, &["show", &format!("HEAD:{trunk}")]), "1\n2");
    assert_eq!(git(&f.tree, &["show", &format!("HEAD:{own}")]), "1\nbranch");
    assert!(git(&f.tree, &["ls-files", "-v", "--", trunk]).starts_with("S "));
}

#[test]
fn noop_commit_is_durable_and_a_retry_stays_unchanged() {
    let f = Fixture::new();
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    let request = CommitRequest {
        writes: vec!["a".into()],
        message: "noop".into(),
    };
    assert_eq!(
        f.driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &request,
                "fixture",
                "noop",
                &wal::OsFileSystem
            )
            .unwrap()
            .status,
        ResultCode::Unchanged
    );
    fs::write(f.tree.join("a"), "later bytes").unwrap();
    assert_eq!(
        f.driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &request,
                "fixture",
                "noop",
                &wal::OsFileSystem
            )
            .unwrap()
            .status,
        ResultCode::Unchanged
    );
    assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), baseline.head);
}
#[test]
fn commit_of_a_thousand_paths_in_a_dirty_worktree_stays_within_the_record_bound() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("scratch")).unwrap();
    for n in 0..600 {
        fs::write(
            f.main.join(format!(
                "scratch/untracked-entry-{n:04}-with-a-realistic-name.md"
            )),
            "dirt",
        )
        .unwrap();
    }
    let main = match f.driver.resolve_repo(&f.main, &f.main).unwrap() {
        ResolveRepo::Repository(r) => r,
        _ => panic!(),
    };
    let baseline = f
        .driver
        .preflight_commit(&main, vec![], None, None)
        .unwrap();
    assert!(baseline.dirty.len() >= 600);
    fs::create_dir_all(f.main.join("data")).unwrap();
    for n in 0..1000 {
        fs::write(
            f.main.join(format!(
                "data/01ee0bbf-a05d-4a38-8851-72998ac7{n:04}-20260824T111356014Z.jsonl"
            )),
            "payload\n",
        )
        .unwrap();
    }
    let request = CommitRequest {
        writes: vec!["data/**".into()],
        message: "many paths".into(),
    };
    let result = f
        .driver
        .scoped_commit(
            &main,
            vec![],
            &baseline,
            &request,
            "fixture",
            "many-paths",
            &wal::OsFileSystem,
        )
        .unwrap();
    assert_eq!(result.status, ResultCode::Committed);
    assert_eq!(result.files.len(), 1000);
}

/// Construct real durable interruption states under the fixture's held custody.
fn interrupted(f: &Fixture, id: &str, phase: u8, sync: bool) -> wal::Chain {
    interrupted_resources(f, id, phase, sync, false, None)
}
/// The same interruption, recorded in the bounded form new intents use: the
/// selected paths as a digest and a baseline without its dirty list.
fn interrupted_digest(f: &Fixture, id: &str, phase: u8) -> wal::Chain {
    interrupted_as(f, id, phase, false, false, None, Some(&["a"]))
}
/// `stored_request` replaces the serialized request the intent persists, to
/// reproduce what an earlier release wrote.
fn interrupted_resources(
    f: &Fixture,
    id: &str,
    phase: u8,
    sync: bool,
    legacy: bool,
    stored_request: Option<String>,
) -> wal::Chain {
    interrupted_as(f, id, phase, sync, legacy, stored_request, None)
}
fn interrupted_as(
    f: &Fixture,
    id: &str,
    phase: u8,
    sync: bool,
    legacy: bool,
    stored_request: Option<String>,
    // The path set a bounded record carries as its digest; None writes the listed form.
    bounded: Option<&[&str]>,
) -> wal::Chain {
    use wal::*;
    struct Held<'a>(&'a Handle);
    impl PublicationAuthority for Held<'_> {
        fn validate_publication_borrow(&self, i: &Intent) -> WalResult<()> {
            fgos_holder_lock::validate(self.0)
                .map_err(|_| WalError::PublicationBorrowUnavailable)?;
            use std::os::unix::fs::MetadataExt;
            let m = fs::metadata(self.0.path())?;
            if i.authority_binding != format!("{}:{}", m.dev(), m.ino()) {
                return Err(WalError::PublicationBorrowUnavailable);
            }
            Ok(())
        }
    }
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    let request = CommitRequest {
        writes: vec!["a".into()],
        message: "interrupted".into(),
    };
    fs::write(f.tree.join("a"), "interrupted producer").unwrap();
    git(&f.tree, &["add", "a"]);
    let tree = git(&f.tree, &["write-tree"]);
    let wal = Wal::open(&f.repo).unwrap();
    let kind = if sync {
        OperationKind::Sync(Box::new(SyncIntent {
            reference: Some(baseline.reference.clone()),
            worktree: baseline.worktree.clone(),
            head: baseline.head.clone(),
            target: baseline.head.clone(),
            message: "interrupted".into(),
            files: vec![],
        }))
    } else {
        OperationKind::ScopedCommit(Box::new(ScopedCommitIntent {
            worktree: baseline.worktree.clone(),
            baseline: if bounded.is_some() {
                serde_json::json!({"head": baseline.head, "reference": baseline.reference, "worktree": baseline.worktree, "authority": baseline.authority, "dirtyDigest": "0".repeat(64)}).to_string()
            } else {
                serde_json::to_string(&baseline).unwrap()
            },
            // An earlier release also wrote the retired `"cutoverGrant": null` key.
            retired_cutover_grant: stored_request.as_ref().map(|_| ()),
            request: stored_request.unwrap_or_else(|| serde_json::to_string(&request).unwrap()),
            paths: match bounded {
                Some(recorded) => {
                    PathSet::of(&recorded.iter().map(|p| p.to_string()).collect::<Vec<_>>())
                        .unwrap()
                }
                None => vec!["a".into()].into(),
            },
            tree,
        }))
    };
    let intent = Intent {
        request_digest: if sync {
            canonical_digest(&(&kind, "fixture")).unwrap()
        } else {
            canonical_digest(&(&baseline, &request, "fixture")).unwrap()
        },
        kind,
        repo_identity: wal.repository_identity().into(),
        resource_set: vec![if legacy {
            format!("worktree:{}", baseline.worktree)
        } else {
            format!(
                "worktree:{}:custody:{}",
                baseline.worktree,
                f.lease.as_ref().unwrap().path().display()
            )
        }],
        authority_binding: baseline.authority,
        writer_identity: "fixture".into(),
        object_format: f.repo.object_format(),
        expected: Tip::Oid(baseline.head.clone()),
        next: Tip::Oid(baseline.head),
    };
    let Begin::Created(mut chain) = wal
        .begin(id, intent, &Held(f.lease.as_ref().unwrap()))
        .unwrap()
    else {
        panic!()
    };
    if phase >= 1 {
        chain = wal.append(&chain, Phase::Prepared).unwrap();
    }
    if phase >= 2 {
        chain = wal
            .append(
                &chain,
                Phase::TargetAttempt {
                    prior_target_attempt: None,
                    expected: chain.intent().expected.clone(),
                    next: chain.intent().next.clone(),
                },
            )
            .unwrap();
    }
    if sync {
        git(&f.tree, &["reset", "-q", "HEAD"]);
    }
    chain
}
#[test]
fn commit_whose_intent_exceeds_the_record_bound_is_refused_before_any_record_and_retries_cleanly() {
    let f = Fixture::new();
    let head = git(&f.tree, &["rev-parse", "HEAD"]);
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::write(f.tree.join("fresh"), "producer bytes").unwrap();
    let request = |message: String| CommitRequest {
        writes: vec!["fresh".into()],
        message,
    };
    let error = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request("m".repeat(200 * 1024)),
            "fixture",
            "too-large",
            &wal::OsFileSystem,
        )
        .unwrap_err();
    assert_eq!(error.cause, "wal-record-too-large");
    assert_eq!(error.code, ResultCode::Refused);
    assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(
        fs::read_to_string(f.tree.join("fresh")).unwrap(),
        "producer bytes"
    );
    assert!(!wal::Wal::open(&f.repo)
        .unwrap()
        .known_id("too-large")
        .unwrap());
    let result = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request("small".into()),
            "fixture",
            "too-large",
            &wal::OsFileSystem,
        )
        .unwrap();
    assert_eq!(result.status, ResultCode::Committed);
}
fn fresh_commit(f: &Fixture, id: &str) {
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::write(f.tree.join("fresh"), id).unwrap();
    let request = CommitRequest {
        writes: vec!["fresh".into()],
        message: "fresh".into(),
    };
    assert_eq!(
        f.driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &request,
                "fixture",
                id,
                &wal::OsFileSystem
            )
            .unwrap()
            .status,
        ResultCode::Committed
    );
}
#[test]
fn admission_abandons_pre_attempt_commit_and_sync_without_blocking_fresh_ids() {
    for sync in [false, true] {
        for phase in [0, 1] {
            let f = Fixture::new();
            interrupted(&f, "interrupted", phase, sync);
            // Admission runs before the foreign-index check and unstages only the
            // exact paths of a pre-attempt scoped commit, preserving producer bytes.
            let baseline = CommitBaseline {
                head: git(&f.tree, &["rev-parse", "HEAD"]),
                reference: "refs/heads/producer".into(),
                worktree: f.tree.to_string_lossy().into(),
                authority: {
                    use std::os::unix::fs::MetadataExt;
                    let m = fs::metadata(f.lease.as_ref().unwrap().path()).unwrap();
                    format!("{}:{}", m.dev(), m.ino())
                },
                dirty: vec![],
            };
            fs::write(f.tree.join("fresh"), "fresh").unwrap();
            let request = CommitRequest {
                writes: vec!["fresh".into()],
                message: "fresh".into(),
            };
            assert_eq!(
                f.driver
                    .scoped_commit(
                        &f.repo,
                        f.held(),
                        &baseline,
                        &request,
                        "fixture",
                        "fresh",
                        &wal::OsFileSystem
                    )
                    .unwrap()
                    .status,
                ResultCode::Committed
            );
            assert_eq!(
                wal::Wal::open(&f.repo)
                    .unwrap()
                    .compacted("interrupted")
                    .unwrap()
                    .unwrap()
                    .outcome()
                    .unwrap(),
                wal::Outcome::AbandonedBeforeAttempt
            );
            assert_eq!(
                fs::read_to_string(f.tree.join("a")).unwrap(),
                "interrupted producer"
            );
        }
    }
}
#[test]
fn explicit_recovery_observes_signed_commit_or_closes_unknown_without_replaying() {
    for committed in [false, true] {
        let f = Fixture::new();
        enable_signing(&f.tree, &f.temp);
        interrupted(&f, "interrupted", 2, false);
        if committed {
            git(&f.tree, &["commit", "-qm", "interrupted"]);
        }
        let head = git(&f.tree, &["rev-parse", "HEAD"]);
        let outcome = f
            .driver
            .recover_scoped_commit(
                &f.repo,
                f.held(),
                "fixture",
                "interrupted",
                &wal::OsFileSystem,
            )
            .unwrap();
        assert!(if committed {
            matches!(outcome, wal::Outcome::Commit { .. })
        } else {
            matches!(outcome, wal::Outcome::CommitRejected { .. })
        });
        assert_eq!(head, git(&f.tree, &["rev-parse", "HEAD"]));
        fresh_commit(&f, "fresh");
    }
}
#[test]
fn recovery_reconciles_an_attempt_stored_with_the_retired_legacy_events_field() {
    for committed in [false, true] {
        let f = Fixture::new();
        // Exactly what the previous release persisted for an event-file commit.
        let stored = serde_json::json!({
            "writes": ["a"],
            "message": "interrupted",
            "cutoverGrant": null,
            "legacyEvents": { "exactPaths": [".fgos/events/shard.jsonl"] },
        })
        .to_string();
        assert!(serde_json::from_str::<CommitRequest>(&stored).is_err());
        interrupted_resources(&f, "interrupted", 2, false, false, Some(stored));
        if committed {
            git(&f.tree, &["commit", "-qm", "interrupted"]);
        }
        let outcome = f
            .driver
            .recover_scoped_commit(
                &f.repo,
                f.held(),
                "fixture",
                "interrupted",
                &wal::OsFileSystem,
            )
            .unwrap();
        assert!(if committed {
            matches!(outcome, wal::Outcome::Commit { .. })
        } else {
            matches!(outcome, wal::Outcome::CommitRejected { .. })
        });
        fresh_commit(&f, "fresh");
    }
}
#[test]
fn recovery_preserves_attempt_while_native_index_lock_exists() {
    let f = Fixture::new();
    interrupted(&f, "interrupted", 2, false);
    let gitdir = git(&f.tree, &["rev-parse", "--absolute-git-dir"]);
    fs::write(Path::new(&gitdir).join("index.lock"), "native residue").unwrap();
    let error = f
        .driver
        .recover_scoped_commit(
            &f.repo,
            f.held(),
            "fixture",
            "interrupted",
            &wal::OsFileSystem,
        )
        .unwrap_err();
    assert!(error.cause.starts_with("native-index-lock-unowned:"));
    assert!(error.cause.contains("retained index.lock runbook"));
    assert!(error.cause.contains("§11"));
    assert!(wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("interrupted")
        .unwrap()
        .outcome()
        .is_none());
    fs::remove_file(Path::new(&gitdir).join("index.lock")).unwrap();
    git(&f.tree, &["reset", "-q", "HEAD"]);
    f.driver
        .recover_scoped_commit(
            &f.repo,
            f.held(),
            "fixture",
            "interrupted",
            &wal::OsFileSystem,
        )
        .unwrap();
    fresh_commit(&f, "fresh");
}
#[test]
fn terminal_commit_history_is_bounded_and_compacted_receipts_replay() {
    let f = Fixture::new();
    let mut first = None;
    for n in 0..9 {
        let baseline = f
            .driver
            .preflight_commit(&f.repo, f.held(), None, None)
            .unwrap();
        fs::write(f.tree.join("a"), format!("version {n}")).unwrap();
        let request = CommitRequest {
            writes: vec!["a".into()],
            message: "bounded".into(),
        };
        let id = format!("bounded-{n}");
        let result = f
            .driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &request,
                "fixture",
                &id,
                &wal::OsFileSystem,
            )
            .unwrap();
        if n == 0 {
            first = Some((baseline, request, result.oid));
        }
    }
    let wal = wal::Wal::open(&f.repo).unwrap();
    assert!(wal.retained(100).unwrap().is_empty());
    assert!(wal.compacted("bounded-0").unwrap().is_some());
    let (baseline, request, oid) = first.unwrap();
    assert_eq!(
        f.driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &request,
                "fixture",
                "bounded-0",
                &wal::OsFileSystem
            )
            .unwrap()
            .oid,
        oid
    );
}

#[test]
fn a_sync_chain_settled_for_a_dead_writer_records_the_settling_writer() {
    let f = Fixture::new();
    interrupted(&f, "interrupted", 1, true);
    let result = f
        .driver
        .inspect_sync(&f.repo, f.held(), ("fixture", "other"), "interrupted")
        .unwrap();
    assert!(
        result.warnings.iter().any(|w| w == "recovered by other"),
        "{:?}",
        result.warnings
    );
}

#[test]
fn sync_inspection_closes_interruption_before_merge_and_allows_fresh_commit() {
    for phase in [0, 1, 2] {
        let f = Fixture::new();
        interrupted(&f, "interrupted", phase, true);
        assert_eq!(
            f.driver
                .inspect_sync(&f.repo, f.held(), "fixture", "interrupted")
                .unwrap()
                .state,
            if phase == 2 {
                "merge-effect-unknown"
            } else {
                "not-started"
            }
        );
        fresh_commit(&f, "fresh");
        assert!(wal::Wal::open(&f.repo)
            .unwrap()
            .active(100)
            .unwrap()
            .is_empty());
    }
}

#[test]
fn recovery_observes_hook_modified_overtaken_and_aba_commits() {
    for (modified, moved) in [(true, 0), (true, 1), (false, 1), (false, 2)] {
        let f = Fixture::new();
        let chain = interrupted(&f, "observe", 2, false);
        let wal::OperationKind::ScopedCommit(payload) = &chain.intent().kind else {
            panic!()
        };
        let baseline: CommitBaseline = serde_json::from_str(&payload.baseline).unwrap();
        if modified {
            fs::write(f.tree.join("a"), "hook formatter bytes").unwrap();
            git(&f.tree, &["add", "a"]);
        }
        git(&f.tree, &["commit", "-qm", "interrupted"]);
        let landed = git(&f.tree, &["rev-parse", "HEAD"]);
        if moved == 1 {
            fs::write(f.tree.join("later"), "later").unwrap();
            git(&f.tree, &["add", "later"]);
            git(&f.tree, &["commit", "-qm", "later"]);
        } else if moved == 2 {
            git(&f.tree, &["reset", "--hard", &baseline.head]);
        }
        let result = f.driver.recover_scoped_commit(
            &f.repo,
            f.held(),
            "fixture",
            "observe",
            &wal::OsFileSystem,
        );
        if moved == 2 {
            let err = result.unwrap_err();
            assert_eq!(err.code, ResultCode::RecoveryRequired);
            assert!(format!("{err:?}").contains(&landed));
            assert!(wal::Wal::open(&f.repo)
                .unwrap()
                .inspect("observe")
                .unwrap()
                .outcome()
                .is_none());
            continue;
        }
        let result = result.unwrap();
        assert!(
            matches!(result, wal::Outcome::Commit { observed, contract_violation } if observed == landed && contract_violation == modified)
        );
    }
}

#[test]
fn recovery_of_a_bounded_record_unstages_only_its_own_paths() {
    let f = Fixture::new();
    interrupted_digest(&f, "unknown-digest", 2);
    fs::write(f.tree.join("human"), "keep staged").unwrap();
    git(&f.tree, &["add", "human"]);
    let outcome = f
        .driver
        .recover_scoped_commit(
            &f.repo,
            f.held(),
            "fixture",
            "unknown-digest",
            &wal::OsFileSystem,
        )
        .unwrap();
    assert!(
        matches!(outcome, wal::Outcome::CommitRejected { cause } if cause == "commit-effect-unknown")
    );
    assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "human");
    // When the tree no longer shows exactly the recorded set, nothing is unstaged.
    let f = Fixture::new();
    interrupted_as(
        &f,
        "unknown-digest",
        2,
        false,
        false,
        None,
        Some(&["a", "b"]),
    );
    let outcome = f
        .driver
        .recover_scoped_commit(
            &f.repo,
            f.held(),
            "fixture",
            "unknown-digest",
            &wal::OsFileSystem,
        )
        .unwrap();
    assert!(
        matches!(outcome, wal::Outcome::CommitRejected { cause } if cause == "commit-effect-unknown")
    );
    assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "a");
}
#[test]
fn unknown_replay_keeps_cause_and_recovery_preserves_foreign_staging() {
    let f = Fixture::new();
    let chain = interrupted(&f, "unknown", 2, false);
    let wal::OperationKind::ScopedCommit(payload) = &chain.intent().kind else {
        panic!()
    };
    let baseline: CommitBaseline = serde_json::from_str(&payload.baseline).unwrap();
    let request: CommitRequest = serde_json::from_str(&payload.request).unwrap();
    fs::write(f.tree.join("human"), "keep staged").unwrap();
    git(&f.tree, &["add", "human"]);
    let outcome = f
        .driver
        .recover_scoped_commit(&f.repo, f.held(), "fixture", "unknown", &wal::OsFileSystem)
        .unwrap();
    assert!(
        matches!(outcome, wal::Outcome::CommitRejected { cause } if cause == "commit-effect-unknown")
    );
    assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "human");
    let error = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request,
            "fixture",
            "unknown",
            &wal::OsFileSystem,
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("commit-effect-unknown"));
    assert_eq!(error.code, ResultCode::RecoveryRequired);
}

#[test]
fn pre_attempt_recovery_does_not_unstage_a_changed_index() {
    let f = Fixture::new();
    interrupted(&f, "prepared", 1, false);
    fs::write(f.tree.join("human"), "keep staged").unwrap();
    git(&f.tree, &["add", "human"]);
    f.driver
        .recover_scoped_commit(&f.repo, f.held(), "fixture", "prepared", &wal::OsFileSystem)
        .unwrap();
    assert_eq!(
        git(&f.tree, &["diff", "--cached", "--name-only"]),
        "a\nhuman"
    );
}

#[test]
fn legacy_chains_from_a_dead_checkout_are_abandoned_without_replay() {
    use std::os::unix::fs::MetadataExt;
    for (phase, residue) in [(0, false), (2, false), (0, true), (2, true)] {
        let mut f = Fixture::new();
        interrupted_resources(&f, "dead", phase, false, true, None);
        drop(f.lease.take());
        git(
            &f.main,
            &["worktree", "remove", "--force", f.tree.to_str().unwrap()],
        );
        git(
            &f.main,
            &["worktree", "add", f.tree.to_str().unwrap(), "producer"],
        );
        let m = fs::metadata(&f.tree).unwrap();
        let birth = m
            .created()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = f.main.join(format!(
            ".fgos/locks/dispatch-cwd--{}-{}-{birth}.lock",
            m.dev(),
            m.ino()
        ));
        f.lease = Some(
            match acquire(
                &Resource::new("dispatch-cwd", path),
                Mode::Ex,
                Wait::Ms(100),
                5000,
            ) {
                Acquire::Acquired(h) => h,
                other => panic!("{other:?}"),
            },
        );
        let residue_path = f
            .repo
            .common_dir()
            .join("fgos/git/operations/dead/.durable-file-4242-7.tmp");
        if residue {
            fs::write(&residue_path, "interrupted append").unwrap();
        }
        let baseline = f
            .driver
            .preflight_commit(&f.repo, f.held(), None, None)
            .unwrap();
        fs::write(f.tree.join("fresh"), "new checkout").unwrap();
        let receipt = f
            .driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &CommitRequest {
                    writes: vec!["fresh".into()],
                    message: "fresh".into(),
                },
                "fixture",
                "new-checkout",
                &wal::OsFileSystem,
            )
            .unwrap();
        assert_eq!(receipt.status, ResultCode::Committed);
        assert_eq!(
            receipt
                .warnings
                .iter()
                .any(|w| w.starts_with("checkout-compaction-deferred:")),
            residue
        );
        if residue {
            assert!(residue_path.exists());
            fs::remove_file(&residue_path).unwrap();
            fresh_commit(&f, "retry-cleanup");
        }
        let old = wal::Wal::open(&f.repo)
            .unwrap()
            .compacted("dead")
            .unwrap()
            .unwrap();
        assert!(
            matches!(old.outcome().unwrap(), wal::Outcome::CommitRejected { cause } if cause == if phase == 0 { "foreign-checkout-abandoned" } else { "foreign-checkout-effect-unknown" })
        );
        assert!(f
            .driver
            .recover_scoped_commit(&f.repo, f.held(), "fixture", "dead", &wal::OsFileSystem)
            .is_err());
    }
}

#[test]
fn sync_recovery_observes_modified_overtaken_and_reset_merge_commits() {
    for moved in [0, 1, 2, 3] {
        let f = Fixture::new();
        let baseline = git(&f.tree, &["rev-parse", "HEAD"]);
        fs::write(f.main.join("incoming"), "target").unwrap();
        git(&f.main, &["add", "incoming"]);
        git(&f.main, &["commit", "-qm", "target"]);
        fs::write(f.tree.join("a"), "producer").unwrap();
        git(&f.tree, &["commit", "-qam", "producer"]);
        // Force a resolver barrier, then perform the already-recorded commit
        // manually as a crashed process would, without installing its outcome.
        fs::write(f.main.join("a"), "target a").unwrap();
        git(&f.main, &["commit", "-qam", "conflict target"]);
        let target = Oid::parse(
            &git(&f.main, &["rev-parse", "HEAD"]),
            f.repo.object_format(),
        )
        .unwrap();
        assert_ne!(target.as_str(), baseline);
        assert_ne!(target.as_str(), git(&f.tree, &["rev-parse", "HEAD"]));
        let result = f
            .driver
            .start_sync(
                &f.repo,
                f.held(),
                &target,
                "recover merge",
                "fixture",
                "merge-observe",
            )
            .unwrap();
        assert_eq!(result.state, "conflicted-open");
        fs::write(f.tree.join("a"), "resolved").unwrap();
        git(&f.tree, &["add", "a"]);
        let wal = wal::Wal::open(&f.repo).unwrap();
        let chain = wal.inspect("merge-observe").unwrap();
        let chain = wal
            .append(
                &chain,
                wal::Phase::SyncCommitAttempt {
                    tree: git(&f.tree, &["write-tree"]),
                },
            )
            .unwrap();
        let wal::OperationKind::Sync(payload) = &chain.intent().kind else {
            panic!()
        };
        fs::write(f.tree.join("a"), "formatter changed resolution").unwrap();
        git(&f.tree, &["add", "a"]);
        git(&f.tree, &["commit", "-qm", "recover merge"]);
        let observed = git(&f.tree, &["rev-parse", "HEAD"]);
        if moved == 1 {
            fs::write(f.tree.join("later"), "later").unwrap();
            git(&f.tree, &["add", "later"]);
            git(&f.tree, &["commit", "-qm", "later"]);
        }
        if moved == 2 {
            git(&f.tree, &["reset", "--hard", &payload.head]);
        }
        if moved == 3 {
            git(&f.tree, &["checkout", "-qb", "switched"]);
        }
        let receipt = f
            .driver
            .inspect_sync(&f.repo, f.held(), "fixture", "merge-observe");
        if moved == 3 {
            let err = receipt.unwrap_err();
            assert_eq!(err.code, ResultCode::RecoveryRequired);
            assert!(format!("{err:?}").contains("checkout-reference-changed"));
            assert!(wal.inspect("merge-observe").unwrap().outcome().is_none());
            continue;
        }
        if moved == 2 {
            let err = receipt.unwrap_err();
            assert_eq!(err.code, ResultCode::RecoveryRequired);
            assert!(format!("{err:?}").contains(&observed));
            assert!(wal.inspect("merge-observe").unwrap().outcome().is_none());
            continue;
        }
        let receipt = receipt.unwrap();
        assert_eq!(receipt.state, "done");
        let commit = receipt.commit.unwrap();
        assert_eq!(commit.status, ResultCode::CommittedButContractViolation);
        assert_eq!(commit.oid.unwrap().as_str(), observed);
    }
}

#[test]
fn checkout_attempts_exclude_remove_and_move() {
    for sync in [false, true] {
        for remove in [false, true] {
            let mut f = Fixture::new();
            interrupted(&f, "pending", 2, sync);
            // The effect landed but its outcome did not. The checkout is clean.
            git(&f.tree, &["add", "a"]);
            git(&f.tree, &["commit", "-qm", "interrupted"]);
            let tip = Oid::parse(
                &git(&f.tree, &["rev-parse", "HEAD"]),
                f.repo.object_format(),
            )
            .unwrap();
            drop(f.lease.take());
            let result = if remove {
                f.driver
                    .remove_worktree(
                        &f.repo,
                        vec![],
                        &f.tree,
                        &WorktreeDelivery {
                            expected_tip: tip.clone(),
                            delivered_to: tip.clone(),
                            evidence_digest: "a".repeat(64),
                        },
                        "fixture",
                        "lifecycle",
                        IgnoredBytes::Preserve,
                    )
                    .map(|_| ())
            } else {
                f.driver
                    .relocate_worktree(
                        &f.repo,
                        vec![],
                        &f.tree,
                        &f.temp.join("moved"),
                        &tip,
                        "fixture",
                        "lifecycle",
                    )
                    .map(|_| ())
            };
            let err = result.unwrap_err();
            assert_eq!(err.code, ResultCode::RecoveryRequired, "{err:?}");
            assert!(format!("{err:?}").contains("resource-recovery-required"));
            assert!(f.tree.exists());
            assert!(wal::Wal::open(&f.repo)
                .unwrap()
                .inspect("lifecycle")
                .is_err());
        }
    }
}

#[test]
fn lifecycle_attempts_exclude_commit_and_sync() {
    struct Held;
    impl wal::PublicationAuthority for Held {
        fn validate_publication_borrow(&self, _: &wal::Intent) -> wal::WalResult<()> {
            Ok(())
        }
    }
    for action in ["create", "remove", "move"] {
        let f = Fixture::new();
        let baseline = f
            .driver
            .preflight_commit(&f.repo, f.held(), None, None)
            .unwrap();
        let path = f.tree.to_str().unwrap();
        let kind = match action {
            "create" => wal::OperationKind::WorktreeCreate {
                path: path.into(),
                registration: "producer".into(),
                branch: None,
                session_id: None,
            },
            "remove" => wal::OperationKind::WorktreeRemove {
                path: path.into(),
                registration: "producer".into(),
                registration_identity: "original".into(),
                delivery: Box::new(wal::WorktreeDeliveryBinding {
                    delivered_to: baseline.head.clone(),
                    evidence_digest: "a".repeat(64),
                }),
            },
            _ => wal::OperationKind::WorktreeMove {
                source: path.into(),
                destination: f.temp.join("moved").to_str().unwrap().into(),
                registration: "producer".into(),
                registration_identity: "original".into(),
            },
        };
        let mut resources = vec![format!("worktree:{path}")];
        if action == "move" {
            resources.push(format!("worktree:{}", f.temp.join("moved").display()));
        }
        resources.sort();
        // The writer died mid-operation: its Wal (and the per-operation
        // liveness lock it holds) is gone before anyone else is admitted.
        {
            let wal = wal::Wal::open(&f.repo).unwrap();
            let wal::Begin::Created(chain) = wal
                .begin(
                    "lifecycle",
                    wal::Intent {
                        kind,
                        request_digest: "a".repeat(64),
                        repo_identity: wal.repository_identity().into(),
                        resource_set: resources,
                        authority_binding: "admin".into(),
                        writer_identity: "fixture".into(),
                        object_format: f.repo.object_format(),
                        expected: if action == "create" {
                            wal::Tip::Absent
                        } else {
                            wal::Tip::Oid(baseline.head.clone())
                        },
                        next: if action == "remove" {
                            wal::Tip::Absent
                        } else {
                            wal::Tip::Oid(baseline.head.clone())
                        },
                    },
                    &Held,
                )
                .unwrap()
            else {
                panic!()
            };
            let chain = wal.append(&chain, wal::Phase::Prepared).unwrap();
            wal.append(
                &chain,
                wal::Phase::TargetAttempt {
                    prior_target_attempt: None,
                    expected: chain.intent().expected.clone(),
                    next: chain.intent().next.clone(),
                },
            )
            .unwrap();
        }
        fs::write(f.tree.join("a"), "producer edit").unwrap();
        let err = f
            .driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &CommitRequest {
                    writes: vec!["a".into()],
                    message: "new".into(),
                },
                "fixture",
                "new",
                &wal::OsFileSystem,
            )
            .unwrap_err();
        assert_eq!(err.code, ResultCode::RecoveryRequired, "{err:?}");
        fs::write(f.main.join("incoming"), "target").unwrap();
        git(&f.main, &["add", "incoming"]);
        git(&f.main, &["commit", "-qm", "target"]);
        let target = Oid::parse(
            &git(&f.main, &["rev-parse", "HEAD"]),
            f.repo.object_format(),
        )
        .unwrap();
        let err = f
            .driver
            .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "new-sync")
            .unwrap_err();
        assert_eq!(err.code, ResultCode::RecoveryRequired, "{err:?}");
        assert!(wal::Wal::open(&f.repo)
            .unwrap()
            .inspect("lifecycle")
            .unwrap()
            .outcome()
            .is_none());
    }
}

#[test]
fn preexisting_reset_away_commit_is_evidence_not_a_receipt() {
    let f = Fixture::new();
    let baseline = git(&f.tree, &["rev-parse", "HEAD"]);
    fs::write(f.tree.join("a"), "interrupted producer").unwrap();
    git(&f.tree, &["add", "a"]);
    git(&f.tree, &["commit", "-qm", "interrupted"]);
    let old = git(&f.tree, &["rev-parse", "HEAD"]);
    git(&f.tree, &["reset", "--hard", &baseline]);
    interrupted(&f, "never-ran", 2, false);
    let err = f
        .driver
        .recover_scoped_commit(
            &f.repo,
            f.held(),
            "fixture",
            "never-ran",
            &wal::OsFileSystem,
        )
        .unwrap_err();
    assert_eq!(err.code, ResultCode::RecoveryRequired);
    assert!(format!("{err:?}").contains(&old));
    assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), baseline);
    assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "a");
    assert!(wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("never-ran")
        .unwrap()
        .outcome()
        .is_none());
}

#[test]
fn sync_terminal_replay_ignores_live_branch_and_detached_head() {
    for retained in [false, true] {
        let f = Fixture::new();
        fs::write(f.main.join("a"), "incoming").unwrap();
        git(&f.main, &["add", "a"]);
        git(&f.main, &["commit", "-qm", "target"]);
        fs::write(f.tree.join("a"), "producer").unwrap();
        git(&f.tree, &["add", "a"]);
        git(&f.tree, &["commit", "-qm", "producer"]);
        let target = Oid::parse(&git(&f.main, &["rev-parse", "HEAD"]), ObjectFormat::Sha1).unwrap();
        assert_eq!(
            f.driver
                .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "replay")
                .unwrap()
                .state,
            "conflicted-open"
        );
        if retained {
            fs::write(
                f.repo
                    .common_dir()
                    .join("fgos/git/operations/replay/.durable-file-4242-7.tmp"),
                "evidence",
            )
            .unwrap();
        }
        assert_eq!(
            f.driver
                .abort_sync(&f.repo, f.held(), "fixture", "replay")
                .unwrap()
                .state,
            "conflict-aborted"
        );
        git(&f.tree, &["switch", "-c", "other"]);
        for detached in [false, true] {
            if detached {
                git(&f.tree, &["checkout", "--detach"]);
            }
            assert_eq!(
                f.driver
                    .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "replay")
                    .unwrap()
                    .state,
                "conflict-aborted"
            );
            if detached {
                assert_eq!(
                    f.driver
                        .start_sync(
                            &f.repo,
                            f.held(),
                            &target,
                            "sync",
                            "fixture",
                            "new-detached"
                        )
                        .unwrap_err()
                        .cause,
                    "sync-detached-head-refused"
                );
            }
        }
        if !retained {
            // A receipt written before Sync recorded references hashes None.
            let wal = wal::Wal::open(&f.repo).unwrap();
            let mut old = wal.compacted("replay").unwrap().unwrap();
            assert_eq!(old.reference.as_deref(), Some("refs/heads/producer"));
            let kind = wal::OperationKind::Sync(Box::new(wal::SyncIntent {
                reference: None,
                worktree: f.tree.to_string_lossy().into_owned(),
                head: old.expected.clone(),
                target: target.as_str().into(),
                message: "sync".into(),
                files: vec![],
            }));
            old.v = 2;
            old.reference = None;
            old.request = wal::canonical_digest(&(&kind, "fixture")).unwrap();
            old.digest = wal::canonical_digest(&(
                old.v,
                &old.id,
                &old.request,
                &old.binding,
                &old.receipt,
                &old.expected,
                &old.next,
            ))
            .unwrap();
            fs::write(
                f.repo.common_dir().join("fgos/git/compacted/replay"),
                serde_json::to_vec(&old).unwrap(),
            )
            .unwrap();
            assert_eq!(
                f.driver
                    .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "replay")
                    .unwrap()
                    .state,
                "conflict-aborted"
            );
            assert_eq!(
                f.driver
                    .start_sync(&f.repo, f.held(), &target, "different", "fixture", "replay")
                    .unwrap_err()
                    .cause,
                "operation-id-reused"
            );
        }
    }
}

#[test]
fn sync_native_index_lock_refusal_names_inspection_and_preserves_bytes() {
    let f = Fixture::new();
    interrupted(&f, "interrupted", 2, true);
    let gitdir = git(&f.tree, &["rev-parse", "--absolute-git-dir"]);
    let path = Path::new(&gitdir).join("index.lock");
    fs::write(&path, b"external sync lock").unwrap();
    let error = f
        .driver
        .inspect_sync(&f.repo, f.held(), "fixture", "interrupted")
        .unwrap_err();
    assert!(error.cause.starts_with("native-index-lock-unowned:"));
    assert!(error.cause.contains("retained index.lock runbook"));
    assert!(error.cause.contains("§11"));
    assert_eq!(fs::read(&path).unwrap(), b"external sync lock");
    assert!(wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("interrupted")
        .unwrap()
        .outcome()
        .is_none());
}

#[test]
fn scoped_commit_ignores_signature_and_display_config() {
    let f = Fixture::new();
    enable_signing(&f.tree, &f.temp);
    fresh_commit(&f, "signed");
    assert!(
        git(&f.tree, &["cat-file", "-p", "HEAD"]).contains("gpgsig -----BEGIN SSH SIGNATURE-----")
    );
    assert!(git(&f.tree, &["show", "-s", "--format=%H"]).contains("Good "));
}

#[test]
fn sync_observed_rejection_retry_recovers_each_pre_commit_interruption() {
    use wal::*;
    struct Held<'a>(&'a Handle);
    impl PublicationAuthority for Held<'_> {
        fn validate_publication_borrow(&self, _: &Intent) -> WalResult<()> {
            fgos_holder_lock::validate(self.0).map_err(|_| WalError::PublicationBorrowUnavailable)
        }
    }
    for phase in 0..4 {
        let f = Fixture::new();
        fs::write(f.main.join("a"), "target\n").unwrap();
        git(&f.main, &["commit", "-qam", "target"]);
        let target = Oid::parse(
            &git(&f.main, &["rev-parse", "HEAD"]),
            f.repo.object_format(),
        )
        .unwrap();
        fs::write(f.tree.join("a"), "source\n").unwrap();
        git(&f.tree, &["commit", "-qam", "source"]);
        f.driver
            .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "prior")
            .unwrap();
        fs::write(f.tree.join("a"), "resolved\n").unwrap();
        let hooks = f.main.join("hooks");
        fs::create_dir(&hooks).unwrap();
        let hook = hooks.join("pre-commit");
        fgos_process::test_support::install_script(
            &hook,
            b"#!/bin/sh\necho original >&2\nexit 1\n",
        );
        git(
            &f.main,
            &["config", "core.hooksPath", hooks.to_str().unwrap()],
        );
        let refusal = f
            .driver
            .continue_sync(&f.repo, f.held(), "fixture", "prior")
            .unwrap_err();
        assert_eq!(refusal.cause, "commit-rejected");
        assert_eq!(refusal.stderr, b"original\n");
        let wal = Wal::open(&f.repo).unwrap();
        let prior = wal.inspect("prior").unwrap();
        let mut next = match wal
            .begin(
                "next",
                prior.intent().clone(),
                &Held(f.lease.as_ref().unwrap()),
            )
            .unwrap()
        {
            Begin::Created(c) => c,
            _ => panic!(),
        };
        if phase >= 1 {
            git(
                &f.main,
                &[
                    "update-ref",
                    "refs/fgos/git-operations/next/candidate",
                    target.as_str(),
                ],
            );
        }
        if phase >= 2 {
            next = wal.append(&next, Phase::Prepared).unwrap();
        }
        if phase >= 3 {
            wal.append(
                &next,
                Phase::TargetAttempt {
                    prior_target_attempt: None,
                    expected: next.intent().expected.clone(),
                    next: next.intent().next.clone(),
                },
            )
            .unwrap();
        }
        fs::write(&hook, "#!/bin/sh\nexit 0\n").unwrap();
        let result = f
            .driver
            .retry_sync_commit(&f.repo, f.held(), "fixture", "prior", "next")
            .unwrap();
        assert_eq!(result.state, "done");
        assert_eq!(git(&f.tree, &["show", "HEAD:a"]), "resolved");
        let again = f
            .driver
            .retry_sync_commit(&f.repo, f.held(), "fixture", "prior", "next")
            .unwrap();
        assert_eq!(again.commit.unwrap().oid, result.commit.unwrap().oid);
        assert!(
            matches!(wal.inspect("prior").unwrap().outcome(),Some(Outcome::CommitRejected {cause}) if cause == "commit-rejected")
        );
    }
}

#[test]
fn unknown_commit_recovery_is_an_error_but_pending_intent_can_be_abandoned() {
    let f = Fixture::new();
    let head = git(&f.tree, &["rev-parse", "HEAD"]);
    let error = f
        .driver
        .recover_scoped_commit(&f.repo, f.held(), "fixture", "missing", &wal::OsFileSystem)
        .unwrap_err();
    assert_eq!(error.cause, "unknown-scoped-commit-operation");
    interrupted(&f, "pending", 0, false);
    let outcome = f
        .driver
        .recover_scoped_commit(&f.repo, f.held(), "fixture", "pending", &wal::OsFileSystem)
        .unwrap();
    assert_eq!(outcome, wal::Outcome::AbandonedBeforeAttempt);
    assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        wal::Wal::open(&f.repo)
            .unwrap()
            .compacted("pending")
            .unwrap()
            .unwrap()
            .outcome()
            .unwrap(),
        wal::Outcome::AbandonedBeforeAttempt
    );
    assert!(wal::Wal::open(&f.repo).unwrap().inspect("missing").is_err());
}

/// Counts the durability steps of a scoped commit and checks, at each one, the
/// order it must hold: `staged-object-durable` runs while the branch still names
/// the baseline, `object-durable` after the branch moved and before any receipt.
/// Optionally refuses the n-th (1-based) step of either kind.
struct ObjectSteps {
    common: PathBuf,
    tree: PathBuf,
    base: String,
    id: &'static str,
    staged: AtomicU64,
    seen: AtomicU64,
    refuse_staged_at: Option<u64>,
    refuse_at: Option<u64>,
}
impl ObjectSteps {
    fn new(f: &Fixture, id: &'static str, refuse_at: Option<u64>) -> Self {
        Self {
            common: f.repo.common_dir().to_path_buf(),
            tree: f.tree.clone(),
            base: git(&f.tree, &["rev-parse", "HEAD"]),
            id,
            staged: AtomicU64::new(0),
            seen: AtomicU64::new(0),
            refuse_staged_at: None,
            refuse_at,
        }
    }
    /// The branch tip the operation started from, when it is not the current one.
    fn based_on(mut self, base: &str) -> Self {
        self.base = base.to_owned();
        self
    }
    fn refusing_staged_at(mut self, n: u64) -> Self {
        self.refuse_staged_at = Some(n);
        self
    }
    fn seen(&self) -> u64 {
        self.seen.load(Ordering::SeqCst)
    }
    fn staged(&self) -> u64 {
        self.staged.load(Ordering::SeqCst)
    }
}
impl wal::FileSystem for ObjectSteps {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        let head = git(&self.tree, &["rev-parse", "HEAD"]);
        let (counter, refuse) = match step {
            "staged-object-durable" => {
                assert_eq!(
                    head, self.base,
                    "branch moved before the staged objects were durable"
                );
                (&self.staged, self.refuse_staged_at)
            }
            "object-durable" => {
                assert_ne!(
                    head, self.base,
                    "commit objects synced before the branch moved"
                );
                let wal = wal::Wal::open_existing(&self.common, wal::OsFileSystem).unwrap();
                assert!(
                    wal.inspect(self.id).unwrap().outcome().is_none(),
                    "receipt installed before the objects were durable"
                );
                (&self.seen, self.refuse_at)
            }
            _ => return Ok(()),
        };
        let n = counter.fetch_add(1, Ordering::SeqCst) + 1;
        if refuse == Some(n) {
            return Err(std::io::Error::other(format!("injected {step} fault")));
        }
        Ok(())
    }
}
fn nested_request() -> CommitRequest {
    CommitRequest {
        writes: vec!["deep/er/file".into()],
        message: "nested\n".into(),
    }
}
fn objects_of_commit(f: &Fixture, base: &str) -> u64 {
    git(
        &f.tree,
        &["rev-list", "--objects", "HEAD", &format!("^{base}")],
    )
    .lines()
    .count() as u64
}
/// A nested file is written and committed with the commit's receipt refused at
/// its first object: the commit is on the branch, the chain has no outcome.
fn unacknowledged_nested_commit(f: &Fixture, id: &'static str) -> String {
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::create_dir_all(f.tree.join("deep/er")).unwrap();
    fs::write(f.tree.join("deep/er/file"), "new blob").unwrap();
    let refusing = ObjectSteps::new(f, id, Some(1));
    assert!(f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &nested_request(),
            "fixture",
            id,
            &refusing
        )
        .is_err());
    assert_eq!(objects_of_commit(f, &baseline.head), 5);
    baseline.head
}
fn loose_object(f: &Fixture, oid: &str) -> PathBuf {
    f.repo
        .common_dir()
        .join("objects")
        .join(&oid[..2])
        .join(&oid[2..])
}

#[test]
fn scoped_commit_makes_staged_objects_durable_before_the_branch_moves_and_the_commit_before_the_receipt(
) {
    let f = Fixture::new();
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::create_dir_all(f.tree.join("deep/er")).unwrap();
    fs::write(f.tree.join("deep/er/file"), "new blob").unwrap();
    let steps = ObjectSteps::new(&f, "durable", None);
    let result = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &nested_request(),
            "fixture",
            "durable",
            &steps,
        )
        .unwrap();
    assert_eq!(result.status, ResultCode::Committed);
    // Commit, root tree, two subtrees and the blob; the commit alone is new after the branch moved.
    assert_eq!(objects_of_commit(&f, &baseline.head), 5);
    assert_eq!(steps.staged(), 4);
    assert_eq!(steps.seen(), 5);
}

#[test]
fn a_refused_staged_object_sync_never_reaches_git_commit() {
    let f = Fixture::new();
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::create_dir_all(f.tree.join("deep/er")).unwrap();
    fs::write(f.tree.join("deep/er/file"), "new blob").unwrap();
    let steps = ObjectSteps::new(&f, "refused", None).refusing_staged_at(2);
    let refused = f.driver.scoped_commit(
        &f.repo,
        f.held(),
        &baseline,
        &nested_request(),
        "fixture",
        "refused",
        &steps,
    );
    assert!(refused.is_err());
    assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), baseline.head);
    assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(
        fs::read_to_string(f.tree.join("deep/er/file")).unwrap(),
        "new blob"
    );
    assert_eq!(steps.seen(), 0);
}

#[test]
fn recovery_makes_the_new_objects_durable_before_it_reports_the_commit() {
    let f = Fixture::new();
    let base = unacknowledged_nested_commit(&f, "interrupted");
    let recovering = ObjectSteps::new(&f, "interrupted", None).based_on(&base);
    let outcome = f
        .driver
        .recover_scoped_commit(&f.repo, f.held(), "fixture", "interrupted", &recovering)
        .unwrap();
    assert!(
        matches!(
            outcome,
            wal::Outcome::Commit {
                contract_violation: false,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert_eq!(recovering.seen(), objects_of_commit(&f, &base));
}

#[test]
fn recovery_of_a_tip_with_an_unreadable_object_names_the_cause_and_keeps_the_evidence() {
    for (id, lost) in [("lost-blob", "HEAD:deep/er/file"), ("lost-commit", "HEAD")] {
        let f = Fixture::new();
        unacknowledged_nested_commit(&f, id);
        let tip = git(&f.tree, &["rev-parse", "HEAD"]);
        let object = git(&f.tree, &["rev-parse", lost]);
        let file = loose_object(&f, &object);
        fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o644)).unwrap();
        fs::remove_file(&file).unwrap();
        let error = f
            .driver
            .recover_scoped_commit(&f.repo, f.held(), "fixture", id, &wal::OsFileSystem)
            .unwrap_err();
        assert_eq!(error.code, ResultCode::RecoveryRequired, "{lost}");
        assert_eq!(error.cause, "commit-objects-unreadable", "{lost}");
        // The branch is not reset and the chain stays open for the owner.
        assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), tip);
        assert!(wal::Wal::open(&f.repo)
            .unwrap()
            .inspect(id)
            .unwrap()
            .outcome()
            .is_none());
    }
}

/// Leaves the objects of a staged `deep/er/file` on disk as a power cut in the
/// old window did: every blob and tree present under its name, but empty, and
/// the index back at HEAD. With `blob_only`, only the blob is emptied. Returns
/// the emptied oids, the blob last.
fn leave_staged_objects_empty(f: &Fixture, blob_only: bool) -> Vec<String> {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(f.tree.join("deep/er")).unwrap();
    fs::write(f.tree.join("deep/er/file"), "new blob").unwrap();
    git(&f.tree, &["add", "-A", "deep"]);
    let root = git(&f.tree, &["write-tree"]);
    let mut oids = vec![root.clone()];
    oids.extend(
        git(&f.tree, &["ls-tree", "-r", "-t", &root, "deep"])
            .lines()
            .map(|l| l.split_whitespace().nth(2).unwrap().to_owned()),
    );
    git(&f.tree, &["reset", "-q"]);
    if blob_only {
        oids = oids.split_off(oids.len() - 1);
    }
    for oid in &oids {
        let file = loose_object(f, oid);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        fs::write(&file, b"").unwrap();
    }
    oids
}

#[test]
fn staged_objects_a_cut_left_empty_are_healed_so_the_commit_names_readable_objects() {
    // Every object of the change emptied (Git cannot even list the trees), then only the blob.
    for blob_only in [false, true] {
        let f = Fixture::new();
        let baseline = f
            .driver
            .preflight_commit(&f.repo, f.held(), None, None)
            .unwrap();
        let emptied = leave_staged_objects_empty(&f, blob_only);
        assert_eq!(emptied.len(), if blob_only { 1 } else { 4 });
        let result = f
            .driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &nested_request(),
                "fixture",
                "healed",
                &wal::OsFileSystem,
            )
            .unwrap();
        assert_eq!(result.status, ResultCode::Committed);
        assert_eq!(git(&f.tree, &["show", "HEAD:deep/er/file"]), "new blob");
        git(&f.tree, &["fsck", "--full", "--strict"]);
        for oid in &emptied {
            assert!(
                fs::metadata(loose_object(&f, oid)).unwrap().len() > 0,
                "{oid}"
            );
        }
    }
}

#[test]
fn a_corrupt_staged_object_that_cannot_be_healed_refuses_before_git_commit() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let f = Fixture::new();
    // Permission bits do not stop the superuser from removing the file.
    if fs::metadata("/proc/self").unwrap().uid() == 0 {
        return;
    }
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    let emptied = leave_staged_objects_empty(&f, false);
    let blob = git(&f.tree, &["hash-object", "deep/er/file"]);
    assert!(emptied.contains(&blob));
    let fanout = loose_object(&f, &blob).parent().unwrap().to_owned();
    fs::set_permissions(&fanout, fs::Permissions::from_mode(0o555)).unwrap();
    let refused = f.driver.scoped_commit(
        &f.repo,
        f.held(),
        &baseline,
        &nested_request(),
        "fixture",
        "unhealable",
        &wal::OsFileSystem,
    );
    fs::set_permissions(&fanout, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(refused.unwrap_err().cause, "object-file-corrupt");
    assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), baseline.head);
    assert_eq!(git(&f.tree, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(
        fs::read_to_string(f.tree.join("deep/er/file")).unwrap(),
        "new blob"
    );
}

#[test]
fn recovery_from_the_main_checkouts_port_takes_the_linked_checkouts_custody_and_names_a_busy_or_removed_one(
) {
    let main = |f: &Fixture| match f.driver.resolve_repo(&f.main, &f.main).unwrap() {
        ResolveRepo::Repository(r) => r,
        _ => panic!(),
    };
    let mut f = Fixture::new();
    interrupted(&f, "prepared", 1, false);
    let from_main = main(&f);
    let busy = f
        .driver
        .reconcile_operation(&from_main, vec![], "fixture", "prepared", None)
        .unwrap_err();
    assert!(
        format!("{busy:?}").contains("checkout-custody-busy"),
        "{busy:?}"
    );
    drop(f.lease.take());
    f.driver
        .reconcile_operation(&from_main, vec![], "fixture", "prepared", None)
        .unwrap();
    assert!(
        f.driver.inspect_operation(&from_main, "prepared").unwrap()["terminal"]
            .as_bool()
            .unwrap()
    );

    let mut gone = Fixture::new();
    interrupted(&gone, "gone", 1, false);
    drop(gone.lease.take());
    git(
        &gone.main,
        &["worktree", "remove", "--force", gone.tree.to_str().unwrap()],
    );
    let from_main = main(&gone);
    let error = gone
        .driver
        .reconcile_operation(&from_main, vec![], "fixture", "gone", None)
        .unwrap_err();
    assert!(
        format!("{error:?}").contains("scoped-commit-checkout-gone"),
        "{error:?}"
    );
}

#[test]
fn scoped_commit_drops_store_paths_and_ignores_absent_skip_worktree_paths() {
    let f = Fixture::new();
    let baseline_tree = git(&f.tree, &["rev-parse", "HEAD"]);

    fs::write(f.tree.join("sparse"), "clean\n").unwrap();
    git(&f.tree, &["add", "sparse"]);
    git(&f.tree, &["commit", "-qm", "add sparse path"]);
    git(&f.tree, &["update-index", "--skip-worktree", "sparse"]);
    fs::remove_file(f.tree.join("sparse")).unwrap();

    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::write(f.tree.join("product.txt"), "product code\n").unwrap();
    fs::create_dir_all(f.tree.join(".fgos")).unwrap();
    fs::write(f.tree.join(".fgos/config.yaml"), "fresh config\n").unwrap();

    let request = CommitRequest {
        writes: vec!["**".into()],
        message: "commit product work\n".into(),
    };
    let result = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request,
            "fixture",
            "store-and-skip-drop",
            &wal::OsFileSystem,
        )
        .unwrap();

    assert_eq!(result.status, ResultCode::Committed);
    assert_eq!(result.files, vec!["product.txt"]);
    let head = git(&f.tree, &["rev-parse", "HEAD"]);
    assert_ne!(head, baseline_tree);
    assert_eq!(
        git(&f.tree, &["ls-tree", "--name-only", "HEAD", ".fgos"]),
        ""
    );
    assert_eq!(git(&f.tree, &["show", "HEAD:product.txt"]), "product code");
    assert!(!f.tree.join("sparse").exists());
    assert_eq!(
        fs::read_to_string(f.tree.join(".fgos/config.yaml")).unwrap(),
        "fresh config\n"
    );
}
#[test]
fn scoped_commit_takes_a_literally_declared_store_file_but_not_other_store_paths() {
    let f = Fixture::new();
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::write(f.tree.join("product.txt"), "product code\n").unwrap();
    fs::create_dir_all(f.tree.join(".fgos")).unwrap();
    fs::write(f.tree.join(".fgos/config.yaml"), "declared config\n").unwrap();
    fs::write(f.tree.join(".fgos/other.yaml"), "undeclared\n").unwrap();

    let request = CommitRequest {
        writes: vec!["**".into(), ".fgos/config.yaml".into()],
        message: "commit declared store file\n".into(),
    };
    let result = f
        .driver
        .scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request,
            "fixture",
            "store-literal-declared",
            &wal::OsFileSystem,
        )
        .unwrap();

    assert_eq!(result.status, ResultCode::Committed);
    assert_eq!(result.files, vec![".fgos/config.yaml", "product.txt"]);
    assert_eq!(
        git(&f.tree, &["show", "HEAD:.fgos/config.yaml"]),
        "declared config"
    );
    assert_eq!(
        git(
            &f.tree,
            &["ls-tree", "--name-only", "HEAD", ".fgos/other.yaml"]
        ),
        ""
    );
}
/// Records which process began the chain: this live one, or a pid that is not running.
fn record_writer_process(f: &Fixture, id: &str, dead: bool) {
    let mut facts = fgos_process::facts::self_identity()
        .unwrap()
        .to_record()
        .to_json();
    if dead {
        facts["pid"] = serde_json::json!(4_194_305u64);
    }
    let path = wal::writer_process_path(f.repo.common_dir(), id).unwrap();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, serde_json::to_vec(&facts).unwrap()).unwrap();
}
fn is_settled(f: &Fixture, id: &str) -> bool {
    let wal = wal::Wal::open(&f.repo).unwrap();
    // A settled chain may already be compacted into its receipt.
    match wal.inspect(id) {
        Ok(chain) => chain.outcome().is_some(),
        Err(_) => wal.compacted(id).unwrap().is_some(),
    }
}
#[test]
fn a_scoped_commit_settles_a_dead_writers_pending_chain_on_meet_and_still_refuses_a_live_one() {
    let f = Fixture::new();
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    interrupted(&f, "interrupted", 2, false);
    fs::write(f.tree.join("fresh"), "fresh").unwrap();
    let request = CommitRequest {
        writes: vec!["fresh".into()],
        message: "fresh".into(),
    };
    let commit = |id: &str| {
        f.driver.scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request,
            "other",
            id,
            &wal::OsFileSystem,
        )
    };
    // The chain's recorded process is this live one: the door refuses and settles nothing.
    record_writer_process(&f, "interrupted", false);
    let live = commit("live").unwrap_err();
    assert_eq!(live.cause, "resource-recovery-required", "{live:?}");
    assert!(!is_settled(&f, "interrupted"));
    record_writer_process(&f, "interrupted", true);
    assert_eq!(commit("dead").unwrap().status, ResultCode::Committed);
    assert!(is_settled(&f, "interrupted"));
}
#[test]
fn a_sync_settles_a_dead_writers_pending_chain_on_meet_and_still_refuses_a_live_one() {
    let f = Fixture::new();
    interrupted(&f, "interrupted", 2, true);
    fs::write(f.main.join("incoming"), "target\n").unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "target"]);
    let oid = Oid::parse(&git(&f.main, &["rev-parse", "HEAD"]), ObjectFormat::Sha1).unwrap();
    let sync = |id: &str| {
        f.driver
            .start_sync(&f.repo, f.held(), &oid, "consumer sync", "other", id)
    };
    record_writer_process(&f, "interrupted", false);
    let live = sync("live").unwrap_err();
    assert_eq!(live.cause, "resource-recovery-required", "{live:?}");
    assert!(!is_settled(&f, "interrupted"));
    record_writer_process(&f, "interrupted", true);
    assert_eq!(sync("dead").unwrap().state, "done");
    assert!(is_settled(&f, "interrupted"));
}

// The large-tree proof only mutates tracked bytes; it cannot prove rollback of ignored hook writes.
#[test]
fn refused_hook_restores_existing_ignored_bytes_and_removes_new_ignored_files_in_scope() {
    let f = Fixture::new();
    fs::write(f.main.join(".git/info/exclude"), "scratch/\n").unwrap();
    fs::create_dir(f.tree.join("scratch")).unwrap();
    let original = b"\x00\xfforiginal\r\n";
    fs::write(f.tree.join("scratch/existing"), original).unwrap();
    let hooks = f.main.join("hooks");
    fs::create_dir(&hooks).unwrap();
    let hook = hooks.join("pre-commit");
    fgos_process::test_support::install_script(
        &hook,
        b"#!/bin/sh\nprintf changed > scratch/existing\nprintf created > scratch/new\nexit 1\n",
    );
    git(&f.main, &["config", "core.hooksPath", "hooks"]);
    let baseline = f
        .driver
        .preflight_commit(&f.repo, f.held(), None, None)
        .unwrap();
    fs::write(f.tree.join("a"), b"producer").unwrap();
    let result = f.driver.scoped_commit(
        &f.repo,
        f.held(),
        &baseline,
        &CommitRequest {
            writes: vec!["a".into(), "scratch/**".into()],
            message: "refused hook".into(),
        },
        "fixture",
        "ignored-hook-writes",
        &wal::OsFileSystem,
    );
    assert_eq!(result.unwrap_err().cause, "commit-rejected");
    assert_eq!(fs::read(f.tree.join("scratch/existing")).unwrap(), original);
    assert!(!f.tree.join("scratch/new").exists());
    assert_eq!(fs::read(f.tree.join("a")).unwrap(), b"producer");
    assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), baseline.head);
}

#[test]
fn a_scoped_commit_ignores_a_tree_past_the_listing_bound() {
    for refused in [false, true] {
        let f = Fixture::new();
        deep_ignored_tree(&f.tree, "deep");
        if refused {
            let hooks = f.main.join("hooks");
            fs::create_dir(&hooks).unwrap();
            let hook = hooks.join("pre-commit");
            fgos_process::test_support::install_script(
                &hook,
                b"#!/bin/sh\nprintf hook > a\nexit 1\n",
            );
            git(&f.main, &["config", "core.hooksPath", "hooks"]);
        }
        let baseline = f
            .driver
            .preflight_commit(&f.repo, f.held(), None, None)
            .unwrap();
        fs::write(f.tree.join("a"), "producer").unwrap();
        let request = CommitRequest {
            writes: vec!["a".into()],
            message: "commit".into(),
        };
        let result = f.driver.scoped_commit(
            &f.repo,
            f.held(),
            &baseline,
            &request,
            "fixture",
            "over-bound",
            &wal::OsFileSystem,
        );
        if refused {
            let error = result.unwrap_err();
            assert_ne!(error.cause, "git-output-limit", "{error:?}");
            assert_eq!(fs::read(f.tree.join("a")).unwrap(), b"producer");
            assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), baseline.head);
        } else {
            assert_eq!(result.unwrap().status, ResultCode::Committed);
            assert_eq!(git(&f.tree, &["show", "HEAD:a"]), "producer");
        }
    }
}
// No other test counts the directories Git walks: the listing-bound test bounds what is listed, not what is read.
#[test]
fn a_scoped_commit_reads_ignored_files_only_under_the_directories_it_writes_whatever_the_store_holds(
) {
    const STORE_DIRS: usize = 300;
    for refused in [false, true] {
        let f = Fixture::new();
        fs::write(f.main.join(".git/info/exclude"), ".fgos/\n").unwrap();
        for n in 0..STORE_DIRS {
            let dir = f.tree.join(format!(".fgos/runtime/{n}"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("record"), "stored").unwrap();
        }
        if refused {
            let hooks = f.main.join("hooks");
            fs::create_dir(&hooks).unwrap();
            fgos_process::test_support::install_script(
                &hooks.join("pre-commit"),
                b"#!/bin/sh\nexit 1\n",
            );
            git(&f.main, &["config", "core.hooksPath", "hooks"]);
        }
        let real = std::env::var("PATH")
            .unwrap_or_default()
            .split(':')
            .map(|d| Path::new(d).join("git"))
            .find(|c| c.is_file())
            .expect("git on PATH");
        let traces = f.temp.join("traces");
        fs::create_dir(&traces).unwrap();
        let wrapper = f.temp.join("tracing-git");
        fgos_process::test_support::install_script(
            &wrapper,
            format!(
                "#!/bin/sh\nGIT_TRACE2_PERF='{}'/$$ exec '{}' \"$@\"\n",
                traces.display(),
                real.display()
            )
            .as_bytes(),
        );
        let driver = GitDriver::new(&f.temp)
            .unwrap()
            .with_git_program(&wrapper)
            .unwrap();
        let ResolveRepo::Repository(repo) = driver.resolve_repo(&f.tree, &f.main).unwrap() else {
            panic!("not a repository")
        };
        let baseline = driver
            .preflight_commit(&repo, f.held(), None, None)
            .unwrap();
        for path in ["one/x", "two/y"] {
            fs::create_dir(f.tree.join(path).parent().unwrap()).unwrap();
            fs::write(f.tree.join(path), "producer").unwrap();
        }
        let result = driver.scoped_commit(
            &repo,
            f.held(),
            &baseline,
            &CommitRequest {
                writes: vec!["one/x".into(), "two/y".into()],
                message: "commit".into(),
            },
            "fixture",
            "walk",
            &wal::OsFileSystem,
        );
        if refused {
            assert_eq!(result.unwrap_err().cause, "commit-rejected");
        } else {
            assert_eq!(result.unwrap().files, vec!["one/x", "two/y"]);
        }
        let visited: Vec<usize> = fs::read_dir(&traces)
            .unwrap()
            .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
            .filter(|log| log.contains("ls-files") && log.contains("--ignored"))
            .map(|log| {
                log.split_once("directories-visited:")
                    .expect("Git traced its directory walk")
                    .1
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap()
            })
            .collect();
        // A refused commit reads the ignored files a second time, to restore them.
        assert_eq!(visited.len(), if refused { 2 } else { 1 }, "{visited:?}");
        assert!(
            visited.iter().all(|&count| count < STORE_DIRS / 10),
            "refused={refused}: {visited:?}"
        );
    }
}
/// The path of the `n`th file a large sync brings in: long enough that the lists of a thousand pass one record.
fn incoming_path(n: usize) -> String {
    format!("incoming/a-file-with-a-realistically-long-descriptive-name-{n:05}.txt")
}
/// Commits `count` incoming files on the main checkout and answers the new tip.
fn grow_target(f: &Fixture, count: usize) -> Oid {
    fs::create_dir_all(f.main.join("incoming")).unwrap();
    for n in 0..count {
        fs::write(f.main.join(incoming_path(n)), "target\n").unwrap();
    }
    git(&f.main, &["add", "incoming", "a"]);
    git(&f.main, &["commit", "-qm", "target"]);
    Oid::parse(
        &git(&f.main, &["rev-parse", "HEAD"]),
        f.repo.object_format(),
    )
    .unwrap()
}
#[test]
fn a_sync_of_a_thousand_paths_fits_the_record_bound() {
    let f = Fixture::new();
    let target = grow_target(&f, 1000);
    let prepared = f
        .driver
        .prepare_sync(&f.repo, f.held(), &target, "sync", "fixture", "large")
        .unwrap();
    assert_eq!(prepared.state, "prepared");
    assert_eq!(prepared.staged.len(), 1000);
    for record in wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("large")
        .unwrap()
        .records()
    {
        assert!(serde_json::to_vec(record).unwrap().len() <= 64 * 1024);
    }
    let done = f
        .driver
        .continue_sync(&f.repo, f.held(), "fixture", "large")
        .unwrap();
    assert_eq!(done.state, "done");
    assert!(done.warnings.is_empty(), "{:?}", done.warnings);
}
const STATE_PIN: &str = "refs/fgos/git-operations/large/state/candidate";
fn pin_exists(f: &Fixture, pin: &str) -> bool {
    !git(&f.main, &["for-each-ref", "--format=%(refname)", pin]).is_empty()
}
/// A producer whose `a` conflicts with a target that also brings in a thousand files.
fn large_conflict(f: &Fixture) {
    fs::write(f.tree.join("a"), "producer\n").unwrap();
    git(&f.tree, &["commit", "-qam", "producer"]);
    fs::write(f.main.join("a"), "target\n").unwrap();
    let target = grow_target(f, 1000);
    let started = f
        .driver
        .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "large")
        .unwrap();
    assert_eq!(started.state, "conflicted-open");
    assert_eq!(started.resolver_grant, vec!["a"]);
    assert!(pin_exists(f, STATE_PIN));
}
/// Aborts, then checks `git status`: `M a` when the conflict was recorded, so the
/// resolver's bytes stay, and nothing when no list was recorded.
fn abort_large(f: &Fixture, status: &str) {
    let aborted = f
        .driver
        .abort_sync(&f.repo, f.held(), "fixture", "large")
        .unwrap();
    assert_eq!(aborted.state, "conflict-aborted");
    assert!(aborted.warnings.is_empty(), "{:?}", aborted.warnings);
    assert_eq!(git(&f.tree, &["status", "--porcelain"]), status);
    assert!(!pin_exists(f, STATE_PIN));
}
#[test]
fn a_large_conflicted_sync_continues_aborts_and_retries() {
    use std::os::unix::fs::PermissionsExt;
    // Continue, after Git pruned everything unreachable.
    let f = Fixture::new();
    large_conflict(&f);
    git(&f.main, &["gc", "-q", "--prune=now"]);
    fs::write(f.tree.join("a"), "resolved\n").unwrap();
    let done = f
        .driver
        .continue_sync(&f.repo, f.held(), "fixture", "large")
        .unwrap();
    assert_eq!(done.state, "done");
    assert!(done.warnings.is_empty(), "{:?}", done.warnings);
    assert!(!pin_exists(&f, STATE_PIN));

    // Abort: a path that is not the sync's refuses, then files and modes come back.
    let f = Fixture::new();
    fs::write(f.main.join("kept"), "base\n").unwrap();
    git(&f.main, &["add", "kept"]);
    git(&f.main, &["commit", "-qm", "kept"]);
    git(&f.tree, &["merge", "-q", "--ff-only", "trunk"]);
    fs::set_permissions(f.tree.join("kept"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(f.main.join("kept"), "target\n").unwrap();
    git(&f.main, &["add", "kept"]);
    large_conflict(&f);
    let journal = wal::Wal::open(&f.repo).unwrap();
    let stored = journal.inspect("large").unwrap();
    let record = stored.records().last().unwrap();
    assert!(matches!(record.phase, wal::Phase::SyncStateStored { .. }));
    println!(
        "WAL_SCHEMA_RECORD {}",
        serde_json::to_string(record).unwrap()
    );
    fs::write(f.tree.join("foreign"), "not the sync's\n").unwrap();
    git(&f.tree, &["add", "foreign"]);
    assert_eq!(
        f.driver
            .abort_sync(&f.repo, f.held(), "fixture", "large")
            .unwrap_err()
            .cause,
        "foreign-staged-index"
    );
    git(&f.tree, &["rm", "-qf", "foreign"]);
    abort_large(&f, "M a");
    assert!(fs::read_to_string(f.tree.join("a"))
        .unwrap()
        .starts_with("<<<<<<<"));
    assert_eq!(fs::read_to_string(f.tree.join("kept")).unwrap(), "base\n");
    let mode = fs::metadata(f.tree.join("kept")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o7777, 0o600);

    // Retry after a hook refusal records the lists again under the new id.
    let f = Fixture::new();
    large_conflict(&f);
    fs::write(f.tree.join("a"), "resolved\n").unwrap();
    let hooks = f.main.join("hooks");
    fs::create_dir(&hooks).unwrap();
    let hook = hooks.join("pre-commit");
    fgos_process::test_support::install_script(&hook, b"#!/bin/sh\nexit 1\n");
    git(
        &f.main,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    assert_eq!(
        f.driver
            .continue_sync(&f.repo, f.held(), "fixture", "large")
            .unwrap_err()
            .cause,
        "commit-rejected"
    );
    fs::write(&hook, "#!/bin/sh\nexit 0\n").unwrap();
    let retried = f
        .driver
        .retry_sync_commit(&f.repo, f.held(), "fixture", "large", "large-again")
        .unwrap();
    assert_eq!(retried.state, "done");
    assert_eq!(git(&f.tree, &["show", "HEAD:a"]), "resolved");

    // Cut off between the pin and the record: abort needs no lists and leaves no pin.
    let f = Fixture::new();
    large_conflict(&f);
    let last = fs::read_dir(f.main.join(".git/fgos/git/operations/large"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .max()
        .unwrap();
    assert!(fs::read_to_string(&last)
        .unwrap()
        .contains("sync-state-stored"));
    fs::remove_file(last).unwrap();
    abort_large(&f, "");

    // A record written with its lists still continues.
    let f = Fixture::new();
    fs::write(f.tree.join("a"), "producer\n").unwrap();
    git(&f.tree, &["commit", "-qam", "producer"]);
    fs::write(f.main.join("a"), "target\n").unwrap();
    let target = grow_target(&f, 1);
    f.driver
        .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "listed")
        .unwrap();
    let journal = wal::Wal::open(&f.repo).unwrap();
    let chain = journal.inspect("listed").unwrap();
    let last = chain.records().last().unwrap();
    let wal::Phase::SyncState(lists) = last.phase.clone() else {
        panic!("an ordinary sync records its lists")
    };
    let record = format!(".git/fgos/git/operations/listed/{:08}.json", last.sequence);
    fs::remove_file(f.main.join(record)).unwrap();
    // Appended by hand, in the shape earlier releases wrote.
    let by_hand = serde_json::from_value(serde_json::json!({"phase": "sync-state", "data": {
        "conflicts": lists.conflicts, "staged": lists.staged, "index_digest": lists.index_digest}}))
    .unwrap();
    journal
        .append(&journal.inspect("listed").unwrap(), by_hand)
        .unwrap();
    fs::write(f.tree.join("a"), "resolved\n").unwrap();
    let done = f
        .driver
        .continue_sync(&f.repo, f.held(), "fixture", "listed")
        .unwrap();
    assert_eq!(done.state, "done");
}
/// A conflicted sync `large` whose lists are rewritten by hand into the stored form, pinned, after `edit`.
/// Answers the blob that holds them.
fn conflict_stored_by_hand(f: &Fixture, edit: impl FnOnce(&mut wal::SyncLists)) -> String {
    fs::write(f.tree.join("a"), "producer\n").unwrap();
    git(&f.tree, &["commit", "-qam", "producer"]);
    fs::write(f.main.join("a"), "target\n").unwrap();
    let target = grow_target(f, 1);
    let started = f
        .driver
        .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "large")
        .unwrap();
    assert_eq!(started.state, "conflicted-open");
    let journal = wal::Wal::open(&f.repo).unwrap();
    let chain = journal.inspect("large").unwrap();
    let last = chain.records().last().unwrap();
    let wal::Phase::SyncState(mut lists) = last.phase.clone() else {
        panic!("an ordinary sync records its lists")
    };
    let record = format!(".git/fgos/git/operations/large/{:08}.json", last.sequence);
    fs::remove_file(f.main.join(record)).unwrap();
    edit(&mut lists);
    let file = f.temp.join("lists");
    fs::write(
        &file,
        serde_json::to_vec(&serde_json::to_value(&lists).unwrap()).unwrap(),
    )
    .unwrap();
    let blob = git(&f.main, &["hash-object", "-w", file.to_str().unwrap()]);
    git(&f.main, &["update-ref", STATE_PIN, &blob]);
    journal
        .append(
            &journal.inspect("large").unwrap(),
            wal::Phase::SyncStateStored {
                blob: blob.clone(),
                index_digest: lists.index_digest,
            },
        )
        .unwrap();
    blob
}
/// What a refused operation must leave alone: the status, the index and the conflicted file.
fn checkout_state(f: &Fixture) -> (String, String, Vec<u8>) {
    (
        git(&f.tree, &["status", "--porcelain"]),
        git(&f.tree, &["ls-files", "--stage"]),
        fs::read(f.tree.join("a")).unwrap(),
    )
}
#[test]
fn a_stored_sync_state_past_the_listing_limit_is_read_back() {
    let f = Fixture::new();
    let blob = conflict_stored_by_hand(&f, |lists| {
        let long = "x".repeat(1 << 20);
        lists
            .staged
            .extend((0..65).map(|n| format!("padding/{n}/{long}")));
    });
    let size: usize = git(&f.main, &["cat-file", "-s", &blob]).parse().unwrap();
    assert!(size > 64 * 1024 * 1024);
    abort_large(&f, "M a");
}
#[test]
fn a_missing_or_damaged_stored_sync_state_refuses_and_changes_nothing() {
    use std::os::unix::fs::PermissionsExt;
    for missing in [true, false] {
        let f = Fixture::new();
        let blob = conflict_stored_by_hand(&f, |_| ());
        let object = f
            .main
            .join(".git/objects")
            .join(&blob[..2])
            .join(&blob[2..]);
        if missing {
            fs::remove_file(object).unwrap();
        } else {
            fs::set_permissions(&object, fs::Permissions::from_mode(0o600)).unwrap();
            fs::write(object, "not an object").unwrap();
        }
        let before = checkout_state(&f);
        for error in [
            f.driver
                .abort_sync(&f.repo, f.held(), "fixture", "large")
                .unwrap_err(),
            f.driver
                .continue_sync(&f.repo, f.held(), "fixture", "large")
                .unwrap_err(),
        ] {
            assert_eq!(error.cause, "sync-state-recovery-required", "{missing}");
            assert_eq!(error.code, ResultCode::RecoveryRequired);
        }
        assert_eq!(checkout_state(&f), before, "missing={missing}");
    }
}
#[test]
fn a_state_pin_at_another_object_is_kept_and_refuses_the_next_sync() {
    let f = Fixture::new();
    conflict_stored_by_hand(&f, |_| ());
    let other = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["update-ref", STATE_PIN, &other]);
    // The abort itself restores; releasing the pin is what refuses, and it is deferred.
    let aborted = f
        .driver
        .abort_sync(&f.repo, f.held(), "fixture", "large")
        .unwrap();
    assert!(
        aborted
            .warnings
            .iter()
            .any(|w| w.contains("pin-release-recovery-required")),
        "{:?}",
        aborted.warnings
    );
    let before = checkout_state(&f);
    let target = Oid::parse(&other, f.repo.object_format()).unwrap();
    let error = f
        .driver
        .start_sync(&f.repo, f.held(), &target, "sync", "fixture", "next")
        .unwrap_err();
    assert_eq!(error.cause, "pin-release-recovery-required");
    assert_eq!(error.code, ResultCode::RecoveryRequired);
    assert_eq!(checkout_state(&f), before);
    assert_eq!(git(&f.main, &["rev-parse", STATE_PIN]), other);
}

// The clean and conflicted Sync proofs above hold nothing Git does not track, so neither can show a loss.
#[test]
fn sync_refuses_a_merge_that_would_overwrite_ignored_content() {
    let mut lost = Vec::new();
    for shape in ["submodule", "nested repository", "ignored file"] {
        for conflict in [false, true] {
            let case = format!("{shape}, conflict={conflict}");
            let f = Fixture::new();
            let base = git(&f.main, &["rev-parse", "HEAD"]);
            match shape {
                "submodule" => {
                    let entry = format!("160000,{base},held");
                    git(&f.main, &["update-index", "--add", "--cacheinfo", &entry]);
                    git(&f.main, &["commit", "-qm", "submodule"]);
                }
                "nested repository" => {
                    fs::create_dir(f.main.join("held")).unwrap();
                    fs::write(f.main.join("held/tracked"), "tracked\n").unwrap();
                    git(&f.main, &["add", "held"]);
                    git(&f.main, &["commit", "-qm", "directory"]);
                }
                _ => (),
            }
            git(&f.tree, &["merge", "-q", "--ff-only", "trunk"]);
            // What the producer holds there, and Git does not track.
            let kept = f.tree.join(match shape {
                "submodule" => "held/keep",
                "nested repository" => "held/.git/keep",
                _ => "held",
            });
            if shape == "ignored file" {
                fs::write(f.main.join(".git/info/exclude"), "held\n").unwrap();
            } else {
                git(&f.tree.join("held"), &["init", "-q"]);
            }
            if shape == "submodule" {
                fs::write(f.tree.join("held/.git/info/exclude"), "keep\n").unwrap();
            }
            fs::write(&kept, b"precious bytes").unwrap();
            if conflict {
                fs::write(f.tree.join("a"), "producer\n").unwrap();
                git(&f.tree, &["commit", "-qm", "producer", "a"]);
                fs::write(f.main.join("a"), "target\n").unwrap();
                git(&f.main, &["add", "a"]);
            }
            if shape != "ignored file" {
                git(&f.main, &["rm", "-rfq", "--cached", "held"]);
                fs::remove_dir_all(f.main.join("held")).ok();
            }
            fs::write(f.main.join("held"), "incoming\n").unwrap();
            git(&f.main, &["add", "-f", "held"]);
            git(&f.main, &["commit", "-qm", "replace"]);
            let target = git(&f.main, &["rev-parse", "HEAD"]);
            let oid = Oid::parse(&target, ObjectFormat::Sha1).unwrap();
            let head = git(&f.tree, &["rev-parse", "HEAD"]);
            let index = git(&f.tree, &["ls-files", "--stage"]);
            let own = fs::read(f.tree.join("a")).unwrap();
            let sync = |id: &str| {
                f.driver
                    .start_sync(&f.repo, f.held(), &oid, "consumer sync", "fixture", id)
            };
            let error = match sync("refused") {
                Ok(done) => {
                    let intact = fs::read(&kept).is_ok_and(|bytes| bytes == b"precious bytes");
                    lost.push(format!(
                        "{case}: Sync answered {}, content kept={intact}",
                        done.state
                    ));
                    continue;
                }
                Err(error) => error,
            };
            let text = String::from_utf8_lossy(&error.stderr).into_owned();
            let named = match shape {
                "submodule" => "held/",
                "nested repository" => "held/.git",
                _ => "held",
            };
            assert_eq!(error.cause, "merge-refused", "{case}: {error:?}");
            assert!(text.contains(named), "{case}: {text}");
            assert_eq!(
                error.detail.as_ref().unwrap()["diagnostic"],
                text.as_str(),
                "{case}"
            );
            assert!(!text.contains("submodule deinit"), "{case}: {text}");
            assert_eq!(fs::read(&kept).unwrap(), b"precious bytes", "{case}");
            assert_eq!(git(&f.tree, &["rev-parse", "HEAD"]), head, "{case}");
            assert_eq!(git(&f.tree, &["ls-files", "--stage"]), index, "{case}");
            assert_eq!(fs::read(f.tree.join("a")).unwrap(), own, "{case}");
            let merge_head = git(
                &f.tree,
                &[
                    "rev-parse",
                    "--path-format=absolute",
                    "--git-path",
                    "MERGE_HEAD",
                ],
            );
            assert!(!Path::new(&merge_head).exists(), "{case}");
            assert!(
                !wal::Wal::open(&f.repo)
                    .unwrap()
                    .known_id("refused")
                    .unwrap(),
                "{case}"
            );
            // The way out: the content leaves, and a submodule's directory stays, empty.
            if shape == "ignored file" {
                fs::rename(&kept, f.temp.join("moved-out")).unwrap();
            } else {
                let out = f.temp.join("moved-out");
                fs::create_dir(&out).unwrap();
                for entry in fs::read_dir(f.tree.join("held")).unwrap() {
                    let entry = entry.unwrap();
                    // The nested repository's tracked file belongs to the outer checkout.
                    if entry.file_name() != "tracked" {
                        fs::rename(entry.path(), out.join(entry.file_name())).unwrap();
                    }
                }
            }
            let next = sync("after").expect(&case);
            let expected = if conflict { "conflicted-open" } else { "done" };
            assert_eq!(next.state, expected, "{case}");
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

// The ignored-bytes rollback proof above holds only files, never a repository a listing reports as a directory.
#[test]
fn refused_hook_keeps_an_existing_nested_repository_and_removes_a_new_one() {
    let mut lost = Vec::new();
    for ignored in [true, false] {
        let f = Fixture::new();
        if ignored {
            fs::write(f.main.join(".git/info/exclude"), "scratch/\n").unwrap();
        }
        let existing = f.tree.join("scratch/existing");
        fs::create_dir_all(&existing).unwrap();
        git(&existing, &["init", "-q"]);
        fs::write(existing.join("keep"), b"precious bytes").unwrap();
        let hooks = f.main.join("hooks");
        fs::create_dir(&hooks).unwrap();
        fgos_process::test_support::install_script(
            &hooks.join("pre-commit"),
            b"#!/bin/sh\nunset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE\ngit init -q scratch/new\nexit 1\n",
        );
        git(&f.main, &["config", "core.hooksPath", "hooks"]);
        let baseline = f
            .driver
            .preflight_commit(&f.repo, f.held(), None, None)
            .unwrap();
        fs::write(f.tree.join("a"), b"producer").unwrap();
        let error = f
            .driver
            .scoped_commit(
                &f.repo,
                f.held(),
                &baseline,
                &CommitRequest {
                    writes: vec!["a".into(), "scratch/**".into()],
                    message: "refused hook".into(),
                },
                "fixture",
                "nested-repository",
                &wal::OsFileSystem,
            )
            .unwrap_err();
        assert_eq!(error.cause, "commit-rejected", "ignored={ignored}");
        assert!(!f.tree.join("scratch/new").exists(), "ignored={ignored}");
        if !existing.join(".git/HEAD").exists() || !existing.join("keep").exists() {
            lost.push(format!("ignored={ignored}: the repository is gone"));
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

/// Why no existing test proves it: a commit hook cannot tell an agent's commit from a person's unless the driver
/// that commits says so, and a refused hook is run again for its diagnosis, which must see the same name.
#[test]
fn a_driver_that_commits_for_an_agent_names_it_to_the_hook_and_to_its_rerun_and_never_forwards_an_inherited_name(
) {
    let f = Fixture::new();
    let log = f.temp.join("hook-env.log");
    // The fgOS-owned hooks directory: a refused hook there is run again for its diagnosis.
    let hooks = f.main.join(".githooks");
    fs::create_dir(&hooks).unwrap();
    fgos_process::test_support::install_script(
        &hooks.join("pre-commit"),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"for=${{FGOS_COMMIT_FOR-unset}}\" >> '{}'\nexit 1\n",
            log.display()
        )
        .as_bytes(),
    );
    f.driver
        .ensure_hooks(&f.repo, &hooks, "owned-hooks")
        .unwrap();
    let commit = |driver: &GitDriver, id: &str| {
        let repo = match driver.resolve_repo(&f.tree, &f.main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        let baseline = driver
            .preflight_commit(&repo, f.held(), None, None)
            .unwrap();
        fs::write(f.tree.join(format!("{id}.txt")), format!("edit {id}")).unwrap();
        let refused = driver
            .scoped_commit(
                &repo,
                f.held(),
                &baseline,
                &CommitRequest {
                    writes: vec![format!("{id}.txt")],
                    message: "m".into(),
                },
                "fixture",
                id,
                &wal::OsFileSystem,
            )
            .unwrap_err();
        assert_eq!(
            refused.cause, "hook-refused",
            "the owned hook refused, and ran again"
        );
    };
    let agent = GitDriver::new(&f.temp).unwrap().with_commit_for("worker-7");
    commit(&agent, "agent");
    let logged = fs::read_to_string(&log).unwrap();
    assert!(
        logged.lines().count() == 2 && logged.lines().all(|line| line == "for=worker-7"),
        "the hook's own run and its rerun for the diagnosis both name the agent: {logged:?}"
    );
    fs::remove_file(&log).unwrap();
    std::env::set_var("FGOS_COMMIT_FOR", "inherited");
    let person = GitDriver::new(&f.temp).unwrap();
    commit(&person, "person");
    std::env::remove_var("FGOS_COMMIT_FOR");
    let logged = fs::read_to_string(&log).unwrap();
    assert!(
        logged.lines().all(|line| line == "for=unset"),
        "a driver that commits for no one forwards nothing, not even an inherited name: {logged:?}"
    );
}
