// Linux only: its Git children run through a borrowed lock, which on Windows needs a helper executable that a library test harness is not; the Windows proof of this port runs from apps/fgos/tests/windows_git_custody.rs, and its fixture sets Unix permissions.
#![cfg(target_os = "linux")]
include!("support/land.rs");
include!("support/signing.rs");
#[test]
fn real_merge_evidence_and_same_id_replay() {
    let f = Fixture::new();
    fs::write(f.main.join(".fgos/project.json"), "{\"tracked\":true}\n").unwrap();
    git(&f.main, &["add", ".fgos/project.json"]);
    git(&f.main, &["commit", "-qm", "target tracked fgos"]);
    let mut request = f.request.clone();
    request.target = git(&f.main, &["rev-parse", "HEAD"]);
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "merge",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    let c = s.candidate().unwrap();
    assert_eq!(
        git(&c.worktree, &["show", "-s", "--format=%P"]),
        format!("{} {}", request.target, request.source)
    );
    let r = f
        .driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .unwrap();
    assert_eq!(r.operation_id, "merge");
    for record in wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("merge")
        .unwrap()
        .records()
    {
        println!(
            "WAL_SCHEMA_RECORD {}",
            serde_json::to_string(record).unwrap()
        );
    }
    assert!(matches!(r.checkout, Checkout::Reconciled));
    let encoded = serde_json::to_value(&r).unwrap();
    drop(s);
    // A raw external ABA does not authorize a second CAS for this identity.
    git(
        &f.main,
        &["update-ref", "refs/heads/trunk", &request.target],
    );
    let replay = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "merge",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    assert_eq!(
        serde_json::to_value(replay.receipt().unwrap()).unwrap(),
        encoded
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), request.target);
}
#[test]
fn mismatch_and_candidate_edits_never_publish() {
    let f = Fixture::new();
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "verify",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let mut e = evidence(&s);
    e.tree_digest = "wrong".into();
    assert_eq!(
        f.driver
            .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
            .unwrap_err()
            .cause,
        "land-verification-mismatch"
    );
    e = evidence(&s);
    fs::write(s.candidate().unwrap().worktree.join("a"), "tampered").unwrap();
    assert_eq!(
        f.driver
            .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
            .unwrap_err()
            .cause,
        "land-candidate-dirty"
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
}
#[test]
fn dirty_nonoverlap_is_preserved_and_reported_lagging() {
    // Two unrelated dirty tracked files (the live shape), with an empty and an absent footprint:
    // both mean the commit diff alone, so neither file blocks and both keep their edits.
    for footprint in [Some(vec![]), None] {
        let f = Fixture::new();
        let mut request = f.request.clone();
        request.footprint = footprint.clone();
        fs::write(f.main.join("b"), "keep local\n").unwrap();
        fs::write(f.main.join("c"), "keep local too\n").unwrap();
        let mut s = f
            .driver
            .prepare_land(
                &f.repo,
                vec![],
                &request,
                "fixture",
                "dirty",
                &wal::OsFileSystem,
                0,
            )
            .unwrap();
        let e = evidence(&s);
        let candidate = s.candidate().unwrap().candidate.clone();
        let r = f
            .driver
            .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
            .unwrap();
        assert!(matches!(r.checkout, Checkout::Pending), "{footprint:?}");
        assert_eq!(
            git(&f.main, &["rev-parse", "HEAD"]),
            candidate,
            "the ref moves; only the checkout lags"
        );
        assert_eq!(
            fs::read_to_string(f.main.join("b")).unwrap(),
            "keep local\n"
        );
        assert_eq!(
            fs::read_to_string(f.main.join("c")).unwrap(),
            "keep local too\n"
        );
        assert_eq!(
            fs::read_to_string(f.main.join("a")).unwrap(),
            "incoming\n",
            "the path the land writes is checked out"
        );
    }
}
#[test]
fn dirty_own_paths_block_before_cas() {
    // An own path edited, the same edit staged (the index alone differs), and a declared footprint
    // path renamed away (the rename source counts).
    for case in ["edited", "staged", "renamed", "edited-absent-footprint"] {
        let f = Fixture::new();
        let mut request = f.request.clone();
        if case == "renamed" {
            request.footprint = Some(vec!["b".into()]);
        }
        if case == "edited-absent-footprint" {
            request.footprint = None;
        }
        let mut s = f
            .driver
            .prepare_land(
                &f.repo,
                vec![],
                &request,
                "fixture",
                "own",
                &wal::OsFileSystem,
                0,
            )
            .unwrap();
        match case {
            "renamed" => {
                git(&f.main, &["mv", "b", "renamed"]);
            }
            _ => fs::write(f.main.join("a"), "keep local\n").unwrap(),
        }
        if case == "staged" {
            git(&f.main, &["add", "a"]);
        }
        let e = evidence(&s);
        let refusal = f
            .driver
            .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
            .unwrap_err();
        assert_eq!(refusal.cause, "main-checkout-dirty-overlap", "{case}");
        let named = if case == "renamed" { "b" } else { "a" };
        assert!(
            serde_json::to_string(&refusal.detail)
                .unwrap()
                .contains(&format!("dirty path {named} ")),
            "{case}: the detail names the intersecting path"
        );
        assert_eq!(
            git(&f.main, &["rev-parse", "HEAD"]),
            request.target,
            "{case}"
        );
        if case == "staged" {
            assert_eq!(
                git(&f.main, &["show", ":a"]),
                "keep local",
                "the staged bytes stay in the index"
            );
        }
    }
}
#[test]
fn prepare_judges_only_the_paths_the_candidate_writes() {
    let f = Fixture::new();
    // The target alone changes `b` after the source forked; the checkout holds an edit of it.
    fs::write(f.main.join("b"), "target only\n").unwrap();
    git(&f.main, &["commit", "-qam", "target only"]);
    let mut request = f.request.clone();
    request.target = git(&f.main, &["rev-parse", "HEAD"]);
    fs::write(f.main.join("b"), "keep local\n").unwrap();
    let s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "moved",
            &wal::OsFileSystem,
            0,
        )
        .expect("a path only the target changed is not written by the land");
    drop(s);
    // A path the source changed still refuses.
    fs::write(f.main.join("a"), "keep local\n").unwrap();
    let refusal = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "own",
            &wal::OsFileSystem,
            0,
        )
        .err()
        .expect("a dirty path the source changed refuses the prepare");
    assert_eq!(refusal.cause, "main-checkout-dirty-overlap");
    assert!(serde_json::to_string(&refusal.detail)
        .unwrap()
        .contains("dirty path a "));
    assert_eq!(
        fs::read_to_string(f.main.join("b")).unwrap(),
        "keep local\n"
    );
}
#[test]
fn prepare_refuses_a_dirty_path_only_the_candidate_writes_and_leaves_nothing_behind() {
    let f = Fixture::new();
    let mut request = f.request.clone();
    // Neither tip changes `b`: only the declared file puts it in the candidate.
    request.files = vec![LandFile {
        path: "b".into(),
        bytes: Some(b"declared\n".to_vec()),
    }];
    fs::write(f.main.join("b"), "keep local\n").unwrap();
    let refusal = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "declared",
            &wal::OsFileSystem,
            0,
        )
        .err()
        .expect("a dirty path the candidate writes refuses the prepare");
    assert_eq!(refusal.cause, "main-checkout-dirty-overlap");
    assert!(serde_json::to_string(&refusal.detail)
        .unwrap()
        .contains("dirty path b "));
    let left = fs::read_dir(f.main.join(".fgos/runtime/git-candidates"))
        .unwrap()
        .collect::<std::io::Result<Vec<_>>>()
        .unwrap()
        .len();
    assert_eq!(left, 0, "no candidate directory is left");
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
    assert_eq!(
        git(&f.main, &["for-each-ref", "refs/fgos/git-operations/"]),
        "",
        "no pin is left"
    );
    assert!(
        wal::Wal::open(&f.repo)
            .unwrap()
            .active(wal::WAL_SCAN_BOUND)
            .unwrap()
            .is_empty(),
        "no chain stays open"
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), request.target);
    assert_eq!(
        fs::read_to_string(f.main.join("b")).unwrap(),
        "keep local\n"
    );
    // Once the file is clean the same request prepares.
    git(&f.main, &["checkout", "-q", "--", "b"]);
    f.driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "declared-again",
            &wal::OsFileSystem,
            0,
        )
        .expect("a clean file lets the second prepare through");
}
#[test]
fn slot_excludes_same_destination_through_verification() {
    let f = Fixture::new();
    let s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "first",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    assert!(f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "second",
            &wal::OsFileSystem,
            0
        )
        .err()
        .map(|e| (e.cause, e.retryable))
        .eq(&Some(("merge-slot-busy".to_string(), true))));
    drop(s);
}
#[test]
fn a_held_merge_slot_excludes_a_land_of_its_target_and_a_live_land_excludes_the_slot() {
    let f = Fixture::new();
    let dest = fgos_git::RefName::parse(&f.request.destination).unwrap();
    let slot = f.driver.acquire_merge_slot(&f.repo, &dest, 0).unwrap();
    assert!(!slot.lend().unwrap().is_empty());
    assert!(f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "behind-slot",
            &wal::OsFileSystem,
            0
        )
        .err()
        .map(|e| (e.cause, e.retryable))
        .eq(&Some(("merge-slot-busy".to_string(), true))));
    drop(slot);
    let s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "after-slot",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let busy = f
        .driver
        .acquire_merge_slot(&f.repo, &dest, 0)
        .err()
        .unwrap();
    assert_eq!(busy.cause, "merge-slot-busy");
    assert_eq!(busy.code, fgos_git::ResultCode::Busy);
    assert!(
        busy.retryable,
        "a busy merge slot is retryable like worktree-admin-held"
    );
    drop(s);
}
#[test]
fn a_held_main_checkout_answers_busy_at_publication() {
    use fgos_holder_lock::Wait;
    let f = Fixture::new();
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "behind-main-checkout",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    let mut holder = fgos_holder_lock::LockScope::seeded(vec![]).unwrap();
    let params = std::collections::BTreeMap::from([(
        "fgosDir".to_string(),
        f.main.join(".fgos").to_string_lossy().into_owned(),
    )]);
    holder
        .acquire("main-checkout", &params, Wait::Ms(0))
        .unwrap();
    let busy = f
        .driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .err()
        .unwrap();
    assert_eq!(busy.cause, "main-checkout-busy");
    assert!(busy.retryable, "a busy main checkout is retryable");
    drop(holder);
    f.driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .unwrap();
}
#[test]
fn held_custody_refuses_before_effect() {
    use fgos_holder_lock::{acquire, Acquire, BorrowedHandle, Mode, Resource, Wait};
    let f = Fixture::new();
    let h = match acquire(
        &Resource::new("dispatch-cwd", f.main.join(".fgos/locks/test-cwd.lock")),
        Mode::Ex,
        Wait::Ms(0),
        5000,
    ) {
        Acquire::Acquired(h) => h,
        _ => panic!(),
    };
    let e = f
        .driver
        .prepare_land(
            &f.repo,
            vec![BorrowedHandle::new(&h).unwrap()],
            &f.request,
            "fixture",
            "order",
            &wal::OsFileSystem,
            0,
        )
        .err()
        .unwrap();
    assert_eq!(e.cause, "lock-order-violation");
    assert!(!f.main.join(".fgos/runtime/git-candidates").exists());
    assert!(!f.main.join(".git/fgos/git/operations/order").exists());
}
#[test]
fn squash_has_one_parent() {
    let mut f = Fixture::new();
    f.request.squash = true;
    let s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "squash",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    assert_eq!(
        git(
            &s.candidate().unwrap().worktree,
            &["show", "-s", "--format=%P"]
        ),
        f.request.target
    );
}
#[test]
fn land_candidate_excludes_worktree_lifecycle_changes() {
    let f = Fixture::new();
    let session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "lifecycle",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let candidate = session.candidate().unwrap();
    let oid = Oid::parse(&candidate.candidate, f.repo.object_format()).unwrap();
    // Satisfy delivery proof independently, so this checks WAL exclusion itself.
    git(
        &f.main,
        &[
            "update-ref",
            "refs/heads/delivery-proof",
            &candidate.candidate,
        ],
    );
    let error = f
        .driver
        .remove_worktree(
            &f.repo,
            vec![],
            &candidate.worktree,
            &WorktreeDelivery {
                expected_tip: oid.clone(),
                delivered_to: oid,
                evidence_digest: "a".repeat(64),
            },
            "fixture",
            "remove-candidate",
            IgnoredBytes::Preserve,
        )
        .unwrap_err();
    assert_eq!(error.cause, "resource-recovery-required");
    assert!(candidate.worktree.exists());
}
#[test]
fn staged_dirt_survives_publish_and_exact_old_recovery() {
    for stop_at in [
        None,
        Some("land-before-read-tree"),
        Some("land-after-read-tree"),
    ] {
        let f = Fixture::new();
        fs::write(f.main.join("b"), "staged b\n").unwrap();
        fs::write(f.main.join("newstaged"), "staged addition\n").unwrap();
        git(&f.main, &["add", "b", "newstaged"]);
        let staged = git(&f.main, &["diff", "--cached", "--", "b", "newstaged"]);
        struct Stop(Option<&'static str>);
        impl wal::FileSystem for Stop {
            fn checkpoint(&self, name: &'static str) -> std::io::Result<()> {
                if self.0 == Some(name) {
                    Err(std::io::Error::other("interrupted"))
                } else {
                    Ok(())
                }
            }
        }
        let mut s = f
            .driver
            .prepare_land(
                &f.repo,
                vec![],
                &f.request,
                "fixture",
                "staged",
                &wal::OsFileSystem,
                0,
            )
            .unwrap();
        let e = evidence(&s);
        let result = f
            .driver
            .publish_land(&f.repo, &mut s, &e, &Stop(stop_at), 0);
        let r = if stop_at.is_some() {
            assert!(result.is_err());
            let retry = f
                .driver
                .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
                .unwrap_err();
            assert_eq!(retry.code, ResultCode::RecoveryRequired);
            assert_eq!(retry.cause, "land-recovery-required");
            drop(s);
            f.driver
                .recover_land(&f.repo, vec![], "fixture", "staged")
                .unwrap()
        } else {
            result.unwrap()
        };
        assert!(matches!(r.checkout, Checkout::Pending));
        assert_eq!(
            git(&f.main, &["diff", "--cached", "--", "b", "newstaged"]),
            staged
        );
        assert_eq!(fs::read_to_string(f.main.join("b")).unwrap(), "staged b\n");
        assert_eq!(
            fs::read_to_string(f.main.join("newstaged")).unwrap(),
            "staged addition\n"
        );
        assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    }
}
#[test]
fn cas_failure_uses_shared_refs_classification_and_loss_replays_as_error() {
    for lose in [false, true] {
        let f = Fixture::new();
        struct Race<'a>(&'a Fixture, bool);
        impl wal::FileSystem for Race<'_> {
            fn checkpoint(&self, name: &'static str) -> std::io::Result<()> {
                if name == "land-before-cas" {
                    if self.1 {
                        git(
                            &self.0.main,
                            &["update-ref", "refs/heads/trunk", &self.0.request.source],
                        );
                    } else {
                        fs::write(self.0.main.join(".git/refs/heads/trunk.lock"), "external")
                            .unwrap();
                    }
                }
                Ok(())
            }
        }
        let mut s = f
            .driver
            .prepare_land(
                &f.repo,
                vec![],
                &f.request,
                "fixture",
                "cas",
                &wal::OsFileSystem,
                0,
            )
            .unwrap();
        let e = evidence(&s);
        let error = f
            .driver
            .publish_land(&f.repo, &mut s, &e, &Race(&f, lose), 0)
            .unwrap_err();
        let chain = wal::Wal::open(&f.repo).unwrap().inspect("cas").unwrap();
        if lose {
            assert_eq!(error.cause, "land-cas-lost");
            let receipt = serde_json::to_value(error.receipt.unwrap()).unwrap();
            assert_eq!(
                serde_json::to_value(
                    f.driver
                        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
                        .unwrap_err()
                        .receipt
                        .unwrap()
                )
                .unwrap(),
                receipt
            );
            drop(s);
            let replay = f
                .driver
                .prepare_land(
                    &f.repo,
                    vec![],
                    &f.request,
                    "fixture",
                    "cas",
                    &wal::OsFileSystem,
                    0,
                )
                .err()
                .unwrap();
            assert_eq!(replay.cause, "land-cas-lost");
            assert_eq!(
                serde_json::to_value(replay.receipt.unwrap()).unwrap(),
                receipt
            );
            let candidate = match &chain.intent().kind {
                wal::OperationKind::Land(p) => p.candidate.worktree.clone(),
                _ => panic!(),
            };
            assert!(f
                .driver
                .acknowledge_land(
                    &f.repo,
                    "fixture",
                    "cas",
                    "durable-loss",
                    &wal::OsFileSystem
                )
                .unwrap()
                .is_empty());
            assert!(!candidate.exists());
        } else {
            assert_eq!(error.cause, "ref-write-failed-recovery-required");
            assert!(chain.outcome().is_none());
            assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
            assert_eq!(
                f.driver
                    .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
                    .unwrap_err()
                    .code,
                ResultCode::RecoveryRequired
            );
        }
    }
}
#[test]
fn invalid_file_is_rejected_before_candidate_allocation() {
    let f = Fixture::new();
    let mut req = f.request.clone();
    req.files.push(LandFile {
        path: "../escape".into(),
        bytes: Some(vec![1]),
    });
    assert_eq!(
        f.driver
            .prepare_land(
                &f.repo,
                vec![],
                &req,
                "fixture",
                "invalid",
                &wal::OsFileSystem,
                0
            )
            .err()
            .unwrap()
            .cause,
        "invalid-land-file"
    );
    assert!(!f.main.join(".fgos/runtime/git-candidates").exists());
}
#[test]
fn failed_cas_at_candidate_and_checkout_switch_require_recovery() {
    for switch in [false, true] {
        let f = Fixture::new();
        let mut s = f
            .driver
            .prepare_land(
                &f.repo,
                vec![],
                &f.request,
                "fixture",
                "observed",
                &wal::OsFileSystem,
                0,
            )
            .unwrap();
        let e = evidence(&s);
        struct Race<'a> {
            f: &'a Fixture,
            next: String,
            switch: bool,
        }
        impl wal::FileSystem for Race<'_> {
            fn checkpoint(&self, name: &'static str) -> std::io::Result<()> {
                if name == "land-before-cas" {
                    if self.switch {
                        git(&self.f.main, &["checkout", "-q", "source"]);
                    } else {
                        git(
                            &self.f.main,
                            &["update-ref", "refs/heads/trunk", &self.next],
                        );
                        fs::write(self.f.main.join(".git/refs/heads/trunk.lock"), "external")
                            .unwrap();
                    }
                }
                Ok(())
            }
        }
        let error = f
            .driver
            .publish_land(
                &f.repo,
                &mut s,
                &e,
                &Race {
                    f: &f,
                    next: e.candidate.clone(),
                    switch,
                },
                0,
            )
            .unwrap_err();
        assert_eq!(
            error.cause,
            if switch {
                "checkout-switch-recovery-required"
            } else {
                "ref-write-failed-recovery-required"
            }
        );
        assert!(wal::Wal::open(&f.repo)
            .unwrap()
            .inspect("observed")
            .unwrap()
            .outcome()
            .is_none());
        assert_eq!(
            f.driver
                .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
                .unwrap_err()
                .cause,
            "land-recovery-required"
        );
    }
}
#[test]
fn fresh_id_refuses_an_already_landed_source() {
    let f = Fixture::new();
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "original",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    f.driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .unwrap();
    drop(s);
    let mut req = f.request.clone();
    req.target = e.candidate;
    let error = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &req,
            "fixture",
            "duplicate",
            &wal::OsFileSystem,
            0,
        )
        .err()
        .unwrap();
    assert_eq!(error.cause, "land-already-merged");
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), req.target);
}

#[test]
fn recovery_candidate_parent_check_ignores_signature_display() {
    let f = Fixture::new();
    enable_signing(&f.main, &f.temp);
    let session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "unsigned",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let candidate = session.candidate().unwrap();
    let signed = git(
        &f.main,
        &[
            "commit-tree",
            "-S",
            &candidate.tree,
            "-p",
            &candidate.target,
            "-p",
            &candidate.source,
            "-m",
            "signed candidate",
        ],
    );
    assert!(git(&f.main, &["show", "-s", "--format=%P", &signed]).contains("Good "));
    let wal = wal::Wal::open(&f.repo).unwrap();
    let mut intent = wal.inspect("unsigned").unwrap().intent().clone();
    let wal::OperationKind::Land(ref mut payload) = intent.kind else {
        panic!()
    };
    payload.candidate.candidate = signed.clone();
    intent.next = wal::Tip::Oid(signed.clone());
    // Seed a real signed candidate at the recovery boundary. A store collision
    // intentionally leaves checkout reconciliation pending after validation.
    struct Seed;
    impl wal::PublicationAuthority for Seed {
        fn validate_publication_borrow(&self, _: &wal::Intent) -> wal::WalResult<()> {
            Ok(())
        }
    }
    let wal::Begin::Created(chain) = wal.begin("signed", intent, &Seed).unwrap() else {
        panic!()
    };
    let chain = wal.append(&chain, wal::Phase::Prepared).unwrap();
    let mut e = evidence(&session);
    e.candidate = signed.clone();
    let chain = wal
        .append(
            &chain,
            wal::Phase::LandVerified {
                evidence: e,
                checkout: Some(r#"{"storeCollision":true}"#.into()),
            },
        )
        .unwrap();
    wal.append(
        &chain,
        wal::Phase::TargetAttempt {
            prior_target_attempt: None,
            expected: chain.intent().expected.clone(),
            next: chain.intent().next.clone(),
        },
    )
    .unwrap();
    for (suffix, oid) in [
        ("candidate", &signed),
        ("source/candidate", &f.request.source),
        ("target/candidate", &f.request.target),
    ] {
        git(
            &f.main,
            &[
                "update-ref",
                &format!("refs/fgos/git-operations/signed/{suffix}"),
                oid,
            ],
        );
    }
    git(&f.main, &["update-ref", "refs/heads/trunk", &signed]);
    drop(session);
    let receipt = f
        .driver
        .recover_land(&f.repo, vec![], "fixture", "signed")
        .unwrap();
    assert!(matches!(receipt.checkout, Checkout::Pending));
}

#[test]
fn current_target_is_pinned_after_destination_acquisition_and_replays_after_cleanup() {
    let f = Fixture::new();
    fs::write(f.main.join("b"), "sibling\n").unwrap();
    git(&f.main, &["commit", "-qam", "sibling"]);
    let target = git(&f.main, &["rev-parse", "HEAD"]);
    let mut request = f.request.clone();
    request.target.clear();
    let mut session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "current",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let candidate = session.candidate().unwrap().clone();
    assert_eq!(candidate.target, target);
    assert_eq!(
        git(&candidate.worktree, &["show", "-s", "--format=%P"]),
        format!("{} {}", target, request.source)
    );
    assert_eq!(
        fs::read_to_string(candidate.worktree.join("b")).unwrap(),
        "sibling\n"
    );
    assert_eq!(
        fs::read_to_string(candidate.worktree.join("a")).unwrap(),
        "incoming\n"
    );
    let verification = evidence(&session);
    let receipt = f
        .driver
        .publish_land(&f.repo, &mut session, &verification, &wal::OsFileSystem, 0)
        .unwrap();
    drop(session);
    let retained = f.driver.list_retained_land(&f.repo, 100).unwrap();
    assert_eq!(retained["complete"], true);
    assert_eq!(retained["candidates"].as_array().unwrap().len(), 1);
    let kept = &retained["candidates"][0];
    assert_eq!(kept["operationId"], "current");
    assert_eq!(
        kept["worktree"],
        candidate.worktree.to_string_lossy().as_ref()
    );
    assert_eq!(kept["worktreePresent"], true);
    assert_eq!(
        kept["pins"],
        serde_json::json!([
            "refs/fgos/git-operations/current/candidate",
            "refs/fgos/git-operations/current/source/candidate",
            "refs/fgos/git-operations/current/target/candidate"
        ])
    );
    assert!(kept["updatedAtMs"].as_u64().unwrap() > 0);
    assert!(f
        .driver
        .acknowledge_land(
            &f.repo,
            "fixture",
            "current",
            "durable-consumer-ack",
            &wal::OsFileSystem
        )
        .unwrap()
        .is_empty());
    assert!(
        f.driver.list_retained_land(&f.repo, 100).unwrap()["candidates"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(!candidate.worktree.exists());
    git(
        &f.main,
        &["update-ref", "refs/heads/trunk", &f.request.target],
    );
    let replay = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "current",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    assert_eq!(
        serde_json::to_value(replay.receipt().unwrap()).unwrap(),
        serde_json::to_value(receipt).unwrap()
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
    let mut changed = request.clone();
    changed.message = "different request".into();
    assert_eq!(
        f.driver
            .prepare_land(
                &f.repo,
                vec![],
                &changed,
                "fixture",
                "current",
                &wal::OsFileSystem,
                0
            )
            .err()
            .unwrap()
            .cause,
        "operation-id-reused"
    );
}

#[test]
fn a_retained_land_with_its_candidate_present_never_blocks_the_next_land() {
    let f = Fixture::new();
    let mut first = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "first",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let held = first.candidate().unwrap().worktree.clone();
    let verification = evidence(&first);
    f.driver
        .publish_land(&f.repo, &mut first, &verification, &wal::OsFileSystem, 0)
        .unwrap();
    drop(first);
    assert!(held.exists());
    git(&f.main, &["reset", "--hard", &f.request.target]);
    let mut second = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "second",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let verification = evidence(&second);
    f.driver
        .publish_land(&f.repo, &mut second, &verification, &wal::OsFileSystem, 0)
        .unwrap();
    assert!(held.exists(), "the first chain is still retained");
    assert_eq!(
        f.driver.list_retained_land(&f.repo, 100).unwrap()["candidates"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn retained_listing_skips_chains_that_hold_nothing() {
    let f = Fixture::new();
    let mut session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "gone",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let candidate = session.candidate().unwrap().clone();
    let verification = evidence(&session);
    f.driver
        .publish_land(&f.repo, &mut session, &verification, &wal::OsFileSystem, 0)
        .unwrap();
    drop(session);
    let listed = || f.driver.list_retained_land(&f.repo, 100).unwrap();
    assert_eq!(listed()["candidates"].as_array().unwrap().len(), 1);
    // The chain is terminal and uncompacted, but its worktree and every pin are gone.
    git(
        &f.main,
        &[
            "worktree",
            "remove",
            "--force",
            candidate.worktree.to_str().unwrap(),
        ],
    );
    for suffix in ["", "/source", "/target"] {
        git(
            &f.main,
            &[
                "update-ref",
                "-d",
                &format!("refs/fgos/git-operations/gone{suffix}/candidate"),
            ],
        );
    }
    assert!(listed()["candidates"].as_array().unwrap().is_empty());
    // An operation directory without an intent record never created a candidate.
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(f.main.join(".git/fgos/git/operations/no-intent"))
        .unwrap();
    let after = listed();
    assert!(after["candidates"].as_array().unwrap().is_empty());
    assert_eq!(after["complete"], true);
}

#[test]
fn a_prepare_that_fails_after_the_candidate_exists_removes_it_and_names_the_refusal() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "target disagrees\n").unwrap();
    git(&f.main, &["commit", "-qam", "target disagreement"]);
    let mut request = f.request.clone();
    request.target = git(&f.main, &["rev-parse", "HEAD"]);
    request.files = vec![];
    let error = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "undeclared",
            &wal::OsFileSystem,
            0,
        )
        .err()
        .unwrap();
    assert_eq!(error.cause, "land-conflict-aborted");
    let left = fs::read_dir(f.main.join(".fgos/runtime/git-candidates"))
        .map(|d| d.count())
        .unwrap_or(0);
    assert_eq!(left, 0, "the failed candidate is removed");
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

struct FailAt(&'static str);
impl wal::FileSystem for FailAt {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == self.0 {
            Err(std::io::Error::other("interrupted at production boundary"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn a_prepare_that_fails_between_the_candidate_commit_and_the_chain_leaves_no_candidate() {
    for step in ["land-before-candidate-ref", "land-candidate-committed"] {
        let f = Fixture::new();
        let error = f
            .driver
            .prepare_land(
                &f.repo,
                vec![],
                &f.request,
                "fixture",
                "window",
                &FailAt(step),
                0,
            )
            .err()
            .unwrap();
        let diagnostics = String::from_utf8_lossy(&error.stderr).into_owned();
        assert!(
            diagnostics.contains("Land candidate removed from"),
            "{step}: {diagnostics}"
        );
        let left = fs::read_dir(f.main.join(".fgos/runtime/git-candidates"))
            .map(|d| d.count())
            .unwrap_or(0);
        assert_eq!(left, 0, "{step}: no candidate directory is left");
        assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
    }
}

#[test]
fn a_land_clears_skip_worktree_on_tracked_state_files_and_restores_them_from_the_target() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join(".fgos")).unwrap();
    fs::write(f.main.join(".fgos/tracked-state"), "from target\n").unwrap();
    git(&f.main, &["add", "-f", ".fgos/tracked-state"]);
    git(&f.main, &["commit", "-qm", "track state"]);
    let mut request = f.request.clone();
    request.target = git(&f.main, &["rev-parse", "HEAD"]);
    let s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "skipwt",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let candidate = s.candidate().unwrap().worktree.clone();
    let flags = git(&candidate, &["ls-files", "-v", "--", ".fgos"]);
    assert!(
        flags.lines().all(|l| !l.starts_with('S')),
        "skip-worktree is cleared on the tracked state file: {flags}"
    );
    assert_eq!(
        fs::read_to_string(candidate.join(".fgos/tracked-state")).unwrap(),
        "from target\n"
    );
}

#[test]
fn a_candidate_a_land_chain_names_survives_a_failed_prepare_and_recovery_removes_it() {
    let f = Fixture::new();
    let error = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "named",
            &FailAt("land-pin-candidate"),
            0,
        )
        .err()
        .unwrap();
    let diagnostics = String::from_utf8_lossy(&error.stderr).into_owned();
    assert!(
        diagnostics.contains("Land candidate retained at"),
        "{diagnostics}"
    );
    let candidates = f.main.join(".fgos/runtime/git-candidates");
    let dirs: Vec<_> = fs::read_dir(&candidates)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(dirs.len(), 1, "the chained candidate is not removed");
    f.driver
        .recover_land(&f.repo, vec![], "fixture", "named")
        .unwrap();
    assert!(f
        .driver
        .acknowledge_land(&f.repo, "fixture", "named", "test", &wal::OsFileSystem)
        .unwrap()
        .is_empty());
    assert!(!dirs[0].exists());
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

/// Prepare a land, drop its session (publishing nothing) and return the chain's candidate.
fn abandoned_land(f: &Fixture, id: &str) -> PathBuf {
    let session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            id,
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    drop(session);
    let candidates = f.main.join(".fgos/runtime/git-candidates");
    let dirs: Vec<_> = fs::read_dir(&candidates)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(dirs.len(), 1, "the abandoned attempt keeps its candidate");
    dirs.into_iter().next().unwrap()
}

/// Hold the destination's merge slot on another thread for `hold_ms`, run `act` meanwhile and
/// return its result with the instants the slot was released and `act` returned. Every wait in
/// the helper is bounded, so a failure fails instead of hanging.
fn with_slot_held<T>(
    f: &Fixture,
    hold_ms: u64,
    act: impl FnOnce() -> T,
) -> (T, std::time::Instant, std::time::Instant) {
    use std::time::{Duration, Instant};
    let dest = fgos_git::RefName::parse(&f.request.destination).unwrap();
    let (held_tx, held_rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        let holder = scope.spawn(|| {
            let slot = f.driver.acquire_merge_slot(&f.repo, &dest, 5_000).unwrap();
            held_tx.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(hold_ms));
            let released = Instant::now();
            drop(slot);
            released
        });
        held_rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the helper took the merge slot");
        let result = act();
        let returned = Instant::now();
        (result, holder.join().unwrap(), returned)
    })
}

#[test]
fn recovering_a_land_past_its_wait_ceiling_refuses_merge_slot_busy_after_waiting_the_ceiling() {
    let f = Fixture::new();
    let candidate = abandoned_land(&f, "abandoned");
    // The holder keeps the slot well past the ceiling: recovery waits the ceiling, then refuses as with no wait.
    let (outcome, released, returned) = with_slot_held(&f, 2_500, || {
        let started = std::time::Instant::now();
        let r = f
            .driver
            .recover_land_within(&f.repo, vec![], "fixture", "abandoned", 600);
        (r.err().map(|e| (e.cause, e.retryable)), started.elapsed())
    });
    let (busy, waited) = outcome;
    assert_eq!(busy, Some(("merge-slot-busy".to_string(), true)));
    assert!(
        waited >= std::time::Duration::from_millis(600),
        "recovery gave up before its ceiling: {waited:?}"
    );
    assert!(returned < released, "recovery outlasted the holder");
    assert!(candidate.exists(), "the refused attempt stays pending");
    // Once the holder is gone the same attempt settles.
    f.driver
        .recover_land_within(&f.repo, vec![], "fixture", "abandoned", 0)
        .unwrap();
}

#[test]
fn settling_an_abandoned_land_waits_for_a_held_merge_slot_and_answers_busy_at_once_with_no_wait() {
    let f = Fixture::new();
    let candidate = abandoned_land(&f, "abandoned");
    let pins = || git(&f.main, &["for-each-ref", "refs/fgos/git-operations"]);
    assert!(!pins().is_empty());

    // Wait 0: a held slot answers busy at once and the attempt stays pending.
    let (busy, _, _) = with_slot_held(&f, 300, || {
        f.driver
            .recover_land_within(&f.repo, vec![], "fixture", "abandoned", 0)
            .err()
            .map(|e| (e.cause, e.retryable))
    });
    assert_eq!(busy, Some(("merge-slot-busy".to_string(), true)));
    assert!(candidate.exists() && !pins().is_empty());

    // A wait: recovery blocks while the slot is held and settles once it is released.
    let (recovered, released, returned) = with_slot_held(&f, 1_500, || {
        f.driver
            .recover_land_within(&f.repo, vec![], "fixture", "abandoned", 10_000)
    });
    recovered.unwrap();
    assert!(
        returned >= released,
        "recovery returned while the slot was held"
    );
    assert!(candidate.exists() && !pins().is_empty());

    // The settled chain's cleanup: wait 0 answers busy at once, a wait blocks until release.
    let (busy, _, _) = with_slot_held(&f, 300, || {
        f.driver
            .acknowledge_land_within(
                &f.repo,
                "fixture",
                "abandoned",
                "test",
                &wal::OsFileSystem,
                0,
            )
            .err()
            .map(|e| e.cause)
    });
    assert_eq!(busy.as_deref(), Some("merge-slot-busy"));
    assert!(candidate.exists() && !pins().is_empty());
    let (deferred, released, returned) = with_slot_held(&f, 1_500, || {
        f.driver.acknowledge_land_within(
            &f.repo,
            "fixture",
            "abandoned",
            "test",
            &wal::OsFileSystem,
            10_000,
        )
    });
    assert!(deferred.unwrap().is_empty());
    assert!(
        returned >= released,
        "acknowledge returned while the slot was held"
    );
    assert!(!candidate.exists());
    assert!(pins().is_empty());
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

#[test]
fn declared_resolution_bytes_are_frozen_before_consumer_verification() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "target disagrees\n").unwrap();
    git(&f.main, &["commit", "-qam", "target disagreement"]);
    let mut request = f.request.clone();
    request.target = git(&f.main, &["rev-parse", "HEAD"]);
    // A declared file far above the 64 KiB WAL record bound: the intent
    // records its blob OID, never its bytes.
    let large = "large resolution\n".repeat(80 * 1024);
    request.files = vec![
        LandFile {
            path: "a".into(),
            bytes: Some(b"consumer resolution\n".to_vec()),
        },
        LandFile {
            path: "large".into(),
            bytes: Some(large.clone().into_bytes()),
        },
    ];
    assert!(large.len() > 1024 * 1024);
    let mut session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "resolved",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("resolved")
        .unwrap();
    let wal::OperationKind::Land(payload) = &chain.intent().kind else {
        panic!("not a land intent")
    };
    assert!(serde_json::to_vec(&chain.records()[0]).unwrap().len() < 64 * 1024);
    let candidate = session.candidate().unwrap();
    let declared = |path: &str| {
        wal::IntentFile::Blob(wal::DeclaredBlob {
            path: path.into(),
            blob: Some(git(
                &candidate.worktree,
                &["hash-object", "--no-filters", "--", path],
            )),
        })
    };
    assert_eq!(
        payload.request.files,
        vec![declared("a"), declared("large")]
    );
    assert_eq!(
        fs::read_to_string(candidate.worktree.join("a")).unwrap(),
        "consumer resolution\n"
    );
    assert_eq!(
        git(
            &candidate.worktree,
            &["diff", "--name-only", "--diff-filter=U"]
        ),
        ""
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), request.target);
    assert!(
        !f.main.join(".git/MERGE_HEAD").exists(),
        "the conflict never reaches the main checkout"
    );
    assert_eq!(git(&f.main, &["rev-parse", "source"]), request.source);
    let published = candidate.candidate.clone();
    let verification = evidence(&session);
    let receipt = f
        .driver
        .publish_land(&f.repo, &mut session, &verification, &wal::OsFileSystem, 0)
        .unwrap();
    assert_eq!(
        git(&f.main, &["rev-parse", "HEAD"]),
        published,
        "{receipt:?}"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("a")).unwrap(),
        "consumer resolution\n"
    );
    assert_eq!(fs::read_to_string(f.main.join("large")).unwrap(), large);
}

#[test]
fn land_doors_refuse_an_unfenced_workspace_without_writing_records() {
    let f = Fixture::new();
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "fenced",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    let journal = || wal::Wal::with_filesystem(f.repo.common_dir(), wal::OsFileSystem).unwrap();
    let before = journal().inspect("fenced").unwrap().records().len();
    fs::remove_dir_all(
        f.repo
            .trusted_main_root()
            .join(".fgos/locks/activation.lock"),
    )
    .unwrap();
    fn refusal<T>(r: fgos_git::Result<T>) -> String {
        match r {
            Ok(_) => panic!("an unfenced workspace was admitted"),
            Err(e) => format!("{e:?}"),
        }
    }
    assert!(refusal(
        f.driver
            .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
    )
    .contains("git-fence-missing"));
    assert!(refusal(f.driver.acknowledge_land(
        &f.repo,
        "fixture",
        "fenced",
        "durable-consumer-ack",
        &wal::OsFileSystem
    ))
    .contains("git-fence-missing"));
    assert!(refusal(f.driver.prepare_land(
        &f.repo,
        vec![],
        &f.request,
        "fixture",
        "fresh",
        &wal::OsFileSystem,
        0
    ))
    .contains("git-fence-missing"));
    assert_eq!(journal().inspect("fenced").unwrap().records().len(), before);
    assert!(journal().inspect("fresh").is_err());
}

fn land_as(f: &Fixture, writer: &str, id: &str) -> fgos_git::Result<LandSession> {
    f.driver.prepare_land(
        &f.repo,
        vec![],
        &f.request,
        writer,
        id,
        &wal::OsFileSystem,
        0,
    )
}

#[test]
fn a_land_whose_prior_pre_attempt_chain_belongs_to_a_dead_writer_closes_it_and_goes_on() {
    let f = Fixture::new();
    drop(land_as(&f, "ghost", "dead-prior").unwrap());
    set_writer_process(&f, "dead-prior", |v| {
        v["pid"] = serde_json::Value::from(NEVER_A_PID)
    });

    let session = land_as(&f, "fixture", "next").expect("a dead writer's chain blocks no one");
    drop(session);
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("dead-prior")
        .unwrap();
    assert!(matches!(
        chain.outcome(),
        Some(wal::Outcome::AbandonedBeforeAttempt)
    ));
}

#[test]
fn a_land_whose_prior_pre_attempt_chain_belongs_to_an_unjudged_writer_still_refuses() {
    let f = Fixture::new();
    drop(land_as(&f, "ghost", "unjudged-prior").unwrap());
    // A record that names no pid proves nothing either way.
    set_writer_process(&f, "unjudged-prior", |v| {
        v.as_object_mut().unwrap().remove("pid");
    });
    let refused = land_as(&f, "fixture", "next").err().unwrap();
    assert_eq!(refused.cause, "land-abandoned-writer-mismatch");
    let chain = wal::Wal::open(&f.repo)
        .unwrap()
        .inspect("unjudged-prior")
        .unwrap();
    assert!(chain.outcome().is_none(), "the chain is left as it was");
}

#[test]
fn a_land_goes_on_past_the_open_chain_of_a_live_writer_that_released_the_slot_before_settling_it() {
    // The land door drops its session before it settles an abandoned attempt, so for a moment a live
    // writer's Prepared chain exists without the merge slot. Another land taking the slot then goes on
    // instead of refusing, and the first writer closes its own chain afterwards.
    let f = Fixture::new();
    git(&f.main, &["checkout", "-qb", "second", "trunk"]);
    fs::write(f.main.join("b"), "second\n").unwrap();
    git(&f.main, &["commit", "-qam", "second"]);
    let second = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    let mut waiting = f.request.clone();
    waiting.source = second;
    waiting.target = String::new();

    // Writer A prepared and then released the slot to settle its attempt: its chain is Prepared and its
    // process is alive.
    drop(land_as_request(&f, &waiting, "writer-a", "waiting").unwrap());
    let chain = wal::Wal::open(&f.repo).unwrap().inspect("waiting").unwrap();
    assert!(matches!(chain.last_state(), wal::Phase::Prepared));

    // Writer B takes the slot and lands without being refused for A's chain.
    let mut holder =
        land_as(&f, "fixture", "holder").expect("a live writer's open chain refuses no one");
    let held = evidence(&holder);
    f.driver
        .publish_land(&f.repo, &mut holder, &held, &wal::OsFileSystem, 0)
        .unwrap();
    drop(holder);
    let chain = wal::Wal::open(&f.repo).unwrap().inspect("waiting").unwrap();
    assert!(chain.outcome().is_none(), "writer A's chain is left open");

    // Writer A then settles its own chain; its target has moved, so it publishes nothing.
    f.driver
        .recover_land(&f.repo, vec![], "writer-a", "waiting")
        .unwrap();
    let chain = wal::Wal::open(&f.repo).unwrap().inspect("waiting").unwrap();
    assert!(chain.outcome().is_some(), "writer A closed its own chain");
    assert_eq!(git(&f.main, &["show", "HEAD:a"]), "incoming");
}

fn land_as_request(
    f: &Fixture,
    request: &LandRequest,
    writer: &str,
    id: &str,
) -> fgos_git::Result<LandSession> {
    f.driver
        .prepare_land(&f.repo, vec![], request, writer, id, &wal::OsFileSystem, 0)
}

#[test]
fn a_dead_writers_chain_past_its_attempt_step_is_never_closed_by_a_later_land() {
    let f = Fixture::new();
    let session = land_as(&f, "ghost", "attempted").unwrap();
    let wal = wal::Wal::open(&f.repo).unwrap();
    let chain = wal.inspect("attempted").unwrap();
    let chain = wal
        .append(
            &chain,
            wal::Phase::LandVerified {
                evidence: evidence(&session),
                checkout: None,
            },
        )
        .unwrap();
    drop(session);
    wal.append(
        &chain,
        wal::Phase::TargetAttempt {
            prior_target_attempt: None,
            expected: chain.intent().expected.clone(),
            next: chain.intent().next.clone(),
        },
    )
    .unwrap();
    set_writer_process(&f, "attempted", |v| {
        v["pid"] = serde_json::Value::from(NEVER_A_PID)
    });

    let _ = land_as(&f, "fixture", "next");
    let after = wal.inspect("attempted").unwrap();
    assert!(
        after.outcome().is_none(),
        "an attempted chain is recovery's"
    );
}

#[test]
fn a_land_over_stat_only_changes_on_its_paths_ends_with_index_and_files_equal_to_the_landed_commit()
{
    let f = Fixture::new();
    let original = fs::read(f.main.join("a")).unwrap();
    // Same bytes, new stat: the index entry no longer matches the file's mtime.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(f.main.join("a"), &original).unwrap();
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "stat-only",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    let candidate = s.candidate().unwrap().candidate.clone();
    let r = f
        .driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .unwrap();
    assert!(matches!(r.checkout, Checkout::Reconciled));
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), candidate);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    assert_eq!(
        git(&f.main, &["write-tree"]),
        git(&f.main, &["rev-parse", "HEAD^{tree}"]),
        "the index equals the landed tree"
    );
    assert_eq!(
        git(&f.main, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
}

#[test]
fn a_land_whose_read_tree_fails_is_reported_recovery_required_not_reconciled() {
    let f = Fixture::new();
    let git_dir = git(&f.main, &["rev-parse", "--absolute-git-dir"]);
    struct Lock(PathBuf);
    impl wal::FileSystem for Lock {
        fn checkpoint(&self, name: &'static str) -> std::io::Result<()> {
            if name == "land-before-read-tree" {
                fs::write(self.0.join("index.lock"), b"")?;
            }
            Ok(())
        }
    }
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "read-tree-fails",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    let candidate = s.candidate().unwrap().candidate.clone();
    let r = f
        .driver
        .publish_land(&f.repo, &mut s, &e, &Lock(PathBuf::from(git_dir.trim())), 0)
        .unwrap();
    assert!(matches!(r.checkout, Checkout::RecoveryRequired));
    assert_eq!(
        git(&f.main, &["rev-parse", "HEAD"]),
        candidate,
        "the ref moved"
    );
}

// Why no existing test proves it: `publish_land` drops the slot right before returning, so no test
// proved a settle hook runs while the merge slot is still held and releases it immediately after.
#[test]
fn publish_land_with_settle_runs_hook_while_merge_slot_is_still_held_and_releases_after() {
    let f = Fixture::new();
    let dest = fgos_git::RefName::parse(&f.request.destination).unwrap();
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "settle-bad",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let mut bad = evidence(&s);
    bad.tree_digest = "wrong".into();
    let mut ran = false;
    let err = f
        .driver
        .publish_land_with_settle(&f.repo, &mut s, &bad, &wal::OsFileSystem, 0, |_| {
            ran = true;
        })
        .unwrap_err();
    assert_eq!(err.cause, "land-verification-mismatch");
    assert!(!ran, "a refused publish never invokes settle");
    drop(s);

    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "settle-ok",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    let candidate = s.candidate().unwrap().candidate.clone();
    let mut hook_saw_busy_slot = false;
    let mut hook_saw_updated_head = false;
    let receipt = f
        .driver
        .publish_land_with_settle(&f.repo, &mut s, &e, &wal::OsFileSystem, 0, |_| {
            hook_saw_updated_head = git(&f.main, &["rev-parse", "HEAD"]) == candidate;
            hook_saw_busy_slot = f
                .driver
                .acquire_merge_slot(&f.repo, &dest, 0)
                .err()
                .is_some_and(|err| err.cause == "merge-slot-busy");
        })
        .unwrap();
    assert_eq!(receipt.operation_id, "settle-ok");
    assert!(hook_saw_updated_head, "settle runs after ref update");
    assert!(
        hook_saw_busy_slot,
        "merge slot must remain held while settle hook runs"
    );
    let slot_after = f
        .driver
        .acquire_merge_slot(&f.repo, &dest, 0)
        .expect("merge slot is released once publish_land_with_settle returns");
    drop(slot_after);
}

// Why no existing test proves it: the existing `dirty_own_paths_block_before_cas` test only checks
// the slotted `publish_land` refusal; nothing proved the read-only `main_checkout_overlap` door
// names a dirty overlapping path and ignores unrelated dirt while another writer holds the slot.
#[test]
fn main_checkout_overlap_names_the_dirty_path_without_the_slot() {
    let f = Fixture::new();
    let dest = fgos_git::RefName::parse(&f.request.destination).unwrap();
    let slot = f.driver.acquire_merge_slot(&f.repo, &dest, 0).unwrap();

    let overlap = |path: &str| {
        f.driver
            .main_checkout_overlap(&f.repo, &[path.into()], None, None, &f.request.source)
            .unwrap()
    };
    assert_eq!(overlap("a"), None, "clean checkout has no overlap");

    fs::create_dir_all(f.main.join(".fgos/runtime")).unwrap();
    fs::write(f.main.join(".fgos/runtime/tmp.txt"), "store\n").unwrap();
    assert_eq!(
        overlap(".fgos/runtime/tmp.txt"),
        None,
        "untracked .fgos/ store bytes are ignored"
    );

    fs::write(f.main.join("b"), "unrelated dirty\n").unwrap();
    assert_eq!(
        overlap("a"),
        None,
        "dirty path outside land paths does not overlap"
    );

    fs::write(f.main.join("a"), "overlapping dirty\n").unwrap();
    assert_eq!(
        overlap("a"),
        Some("a".into()),
        "dirty path inside land paths is named while slot is held"
    );

    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
    assert!(wal::Wal::open(&f.repo)
        .unwrap()
        .active(wal::WAL_SCAN_BOUND)
        .unwrap()
        .is_empty());
    assert_eq!(
        fs::read_to_string(f.main.join("a")).unwrap(),
        "overlapping dirty\n"
    );
    drop(slot);
}

// Proves that an incompletely written `CACHEDIR.TAG` is completed and every other occupant of the name is left
// alone. No earlier test in this crate calls the writer, and the distribution trim tests only mark an absent name.
#[test]
fn write_cachedir_tag_completes_a_partial_marker_and_leaves_anything_else_alone() {
    use std::os::unix::fs::symlink;
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-cachedir-tag-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir_named = |name: &str| {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        dir
    };
    let signature = CACHEDIR_TAG_SIGNATURE.as_bytes();

    for (name, held) in [("empty", &signature[..0]), ("partial", &signature[..20])] {
        let dir = dir_named(name);
        fs::write(dir.join("CACHEDIR.TAG"), held).unwrap();
        write_cachedir_tag(&dir).unwrap();
        assert_eq!(fs::read(dir.join("CACHEDIR.TAG")).unwrap(), signature);
    }

    let cargo = format!("{CACHEDIR_TAG_SIGNATURE}\n# Created by cargo.\n");
    for (name, held) in [("foreign", "not a marker"), ("complete", cargo.as_str())] {
        let dir = dir_named(name);
        fs::write(dir.join("CACHEDIR.TAG"), held).unwrap();
        write_cachedir_tag(&dir).unwrap();
        assert_eq!(fs::read_to_string(dir.join("CACHEDIR.TAG")).unwrap(), held);
    }

    let linked = dir_named("linked");
    let outside = root.join("outside");
    fs::write(&outside, "").unwrap();
    symlink(&outside, linked.join("CACHEDIR.TAG")).unwrap();
    write_cachedir_tag(&linked).unwrap();
    assert_eq!(fs::read(&outside).unwrap(), b"");
    assert_eq!(fs::read_link(linked.join("CACHEDIR.TAG")).unwrap(), outside);

    let dangling = dir_named("dangling");
    let absent = root.join("absent");
    symlink(&absent, dangling.join("CACHEDIR.TAG")).unwrap();
    write_cachedir_tag(&dangling).unwrap();
    assert!(!absent.exists());
    assert_eq!(
        fs::read_link(dangling.join("CACHEDIR.TAG")).unwrap(),
        absent
    );

    let nested = dir_named("directory");
    fs::create_dir_all(nested.join("CACHEDIR.TAG")).unwrap();
    write_cachedir_tag(&nested).unwrap();
    assert_eq!(
        fs::read_dir(nested.join("CACHEDIR.TAG")).unwrap().count(),
        0
    );

    fs::remove_dir_all(&root).unwrap();
}
/// Commits `files` on the source branch and makes that commit the request's source.
fn grow_source(f: &mut Fixture, files: impl Iterator<Item = (String, Vec<u8>)>) {
    git(&f.main, &["checkout", "-q", "source"]);
    fs::create_dir(f.main.join("many")).unwrap();
    for (name, bytes) in files {
        fs::write(f.main.join("many").join(name), bytes).unwrap();
    }
    git(&f.main, &["add", "many"]);
    git(&f.main, &["commit", "-qm", "many files"]);
    f.request.source = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
}
/// Lands the request and answers the size of its `land-verified` record.
fn land_and_measure_proof(f: &Fixture, id: &str) -> usize {
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            id,
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    let receipt = f
        .driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .unwrap();
    assert!(matches!(receipt.checkout, Checkout::Reconciled));
    let chain = wal::Wal::open(&f.repo).unwrap().inspect(id).unwrap();
    let record = chain
        .records()
        .iter()
        .find(|r| matches!(r.phase, wal::Phase::LandVerified { .. }))
        .unwrap();
    serde_json::to_vec(record).unwrap().len()
}
#[test]
fn a_land_of_1500_changed_paths_publishes_with_a_bounded_record() {
    let mut f = Fixture::new();
    grow_source(
        &mut f,
        (0..1499).map(|n| (format!("changed-file-{n:05}.txt"), b"x\n".to_vec())),
    );
    assert!(land_and_measure_proof(&f, "large") < 4096);
    assert_eq!(
        fs::read(f.main.join("many/changed-file-01498.txt")).unwrap(),
        b"x\n"
    );
}
#[test]
fn a_land_past_the_fingerprint_limits_publishes() {
    for (id, count, size) in [("many", 4200, 2), ("heavy", 1, 65 * 1024 * 1024)] {
        let mut f = Fixture::new();
        grow_source(
            &mut f,
            (0..count).map(|n| (format!("file-{n:05}"), vec![b'x'; size])),
        );
        assert!(land_and_measure_proof(&f, id) < 4096);
        assert_eq!(git(&f.main, &["rev-parse", "HEAD^2"]), f.request.source);
    }
}

/// Trunk holds a submodule at `sub` and a tracked `n/f`; the source commit turns `path` into a file.
/// Answers the trunk tip and the source.
fn replacing_source(f: &Fixture, path: &str) -> (String, String) {
    fs::create_dir(f.main.join("n")).unwrap();
    fs::write(f.main.join("n/f"), "tracked\n").unwrap();
    git(&f.main, &["add", "n/f"]);
    let module = f.request.target.clone();
    git(
        &f.main,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            "160000",
            &module,
            "sub",
        ],
    );
    fs::create_dir(f.main.join("sub")).unwrap();
    git(&f.main, &["commit", "-qm", "submodule and directory"]);
    let target = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-qb", "replacing"]);
    git(&f.main, &["rm", "-rfq", "--cached", "--", path]);
    fs::remove_dir_all(f.main.join(path)).unwrap();
    fs::write(f.main.join(path), "incoming\n").unwrap();
    git(&f.main, &["add", path]);
    git(&f.main, &["commit", "-qm", "replace"]);
    let source = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    fs::create_dir_all(f.main.join("sub")).unwrap();
    (target, source)
}

// The dirty-overlap proofs cover only paths Git status reports; these two hold content it does not.
#[test]
fn land_refuses_to_replace_submodule_or_nested_repository_content() {
    let mut lost = Vec::new();
    for (path, kept, after_prepare) in [
        ("sub", "sub/keep", false),
        ("sub", "sub/keep", true),
        ("n", "n/.git/HEAD", false),
        ("n", "n/.git/HEAD", true),
    ] {
        let f = Fixture::new();
        let mut request = f.request.clone();
        (request.target, request.source) = replacing_source(&f, path);
        let place = || {
            if path == "sub" {
                fs::write(f.main.join(kept), "precious\n").unwrap();
            } else {
                git(&f.main.join("n"), &["init", "-q"]);
            }
        };
        if !after_prepare {
            place();
        }
        let prepared = f.driver.prepare_land(
            &f.repo,
            vec![],
            &request,
            "fixture",
            "replace",
            &wal::OsFileSystem,
            0,
        );
        let result = prepared.and_then(|mut s| {
            if after_prepare {
                place();
            }
            let e = evidence(&s);
            f.driver
                .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        });
        let label = format!("{path}, after prepare={after_prepare}");
        let refusal = match result {
            Err(refusal) if refusal.cause == "main-checkout-dirty-overlap" => refusal,
            other => {
                lost.push(format!(
                    "{label}: answered {}; {kept} exists: {}",
                    other.map_or_else(|e| e.cause, |_| "success".into()),
                    f.main.join(kept).exists()
                ));
                continue;
            }
        };
        let detail = serde_json::to_string(&refusal.detail).unwrap();
        let named = if path == "sub" {
            "dirty path sub/keep "
        } else {
            "dirty path n/.git "
        };
        assert!(detail.contains(named), "{label}: {detail}");
        assert_eq!(
            git(&f.main, &["rev-parse", "HEAD"]),
            request.target,
            "{label}"
        );
        assert!(f.main.join(kept).exists(), "{label}");
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}
