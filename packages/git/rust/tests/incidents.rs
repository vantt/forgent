#![cfg(all(target_os = "linux", target_arch = "x86_64"))]
// The open-incident model of one repository, over real repositories and a real interrupted Land: what `status` says
// of each part, that reading changes nothing, that `recover` settles an operation once, and that a part which cannot
// be read answers in place without hiding the others. The wiring over this model (the host verb, the addon, the
// init adapter) proves only that it carries these answers.
#![allow(dead_code)] // the shared fixture serves other test files too
include!("support/land.rs");
use fgos_git::incidents::{read_git_status, recover_git_operations};
use serde_json::{json, Value};

const WRITER: &str = "fixture";

fn writer(_fgos_dir: &Path) -> String {
    WRITER.to_owned()
}

fn status(f: &Fixture) -> Value {
    serde_json::to_value(read_git_status(&f.temp.join("state"), &f.main)).unwrap()
}

fn recover(f: &Fixture) -> Value {
    recover_proving(f, &|_| false)
}

/// Recovery where `dead` is the proof that a writer session is gone.
fn recover_proving(f: &Fixture, dead: &dyn Fn(&str) -> bool) -> Value {
    serde_json::to_value(
        recover_git_operations(&f.temp.join("state"), &f.main, &writer, dead).unwrap(),
    )
    .unwrap()
}

fn interrupt_land(f: &Fixture, id: &str) {
    let session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            WRITER,
            id,
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    drop(session);
}

#[test]
fn a_clean_repository_reads_empty_in_every_part() {
    let f = Fixture::new();
    let status = status(&f);
    assert_eq!(status["repository"]["notARepository"], json!(false));
    assert_eq!(status["journal"]["initialized"], json!(false));
    assert_eq!(status["journal"]["pendingCount"], json!(0));
    assert_eq!(status["pendingOperations"], json!([]));
    assert_eq!(
        status["retainedLand"],
        json!({"candidates": [], "complete": true})
    );
    assert_eq!(status["worktrees"]["issues"], json!([]));
    assert_eq!(status["worktrees"]["pendingOperations"], json!([]));
    assert_eq!(status["nativeLocks"], json!([]));
    assert_eq!(status["mergeInProgress"], Value::Null);
}

#[test]
fn a_status_keeps_the_order_of_its_parts() {
    let f = Fixture::new();
    let text = serde_json::to_string(&read_git_status(&f.temp.join("state"), &f.main)).unwrap();
    let positions: Vec<usize> = [
        "\"repository\"",
        "\"journal\"",
        "\"pendingOperations\"",
        "\"retainedLand\"",
        "\"worktrees\"",
        "\"nativeLocks\"",
        "\"mergeInProgress\"",
    ]
    .iter()
    .map(|key| text.find(key).unwrap())
    .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
}

#[test]
fn a_native_lock_and_a_merge_in_progress_are_read_from_the_repository() {
    let f = Fixture::new();
    fs::write(f.main.join(".git/index.lock"), "").unwrap();
    fs::write(
        f.main.join(".git/MERGE_HEAD"),
        format!("{}\n", f.request.target),
    )
    .unwrap();
    let status = status(&f);
    assert_eq!(status["nativeLocks"], json!(["index.lock"]));
    assert_eq!(status["mergeInProgress"], json!(f.request.target));
    // Recovery names the command that ends the merge and never runs it.
    let recovered = recover(&f);
    assert_eq!(recovered["mergeInProgress"], json!(f.request.target));
    assert_eq!(
        recovered["next"],
        json!(format!(
            "fgos main-checkout-reset --sha {} --confirm",
            f.request.target
        ))
    );
}

#[test]
fn outside_a_repository_status_says_so_and_recovery_finds_nothing_and_points_nowhere() {
    let outside =
        std::env::temp_dir().join(format!("fgos-incidents-outside-{}", std::process::id()));
    fs::create_dir_all(&outside).unwrap();
    let state = outside.join("state");
    let status = serde_json::to_value(read_git_status(&state, &outside)).unwrap();
    let recovered = serde_json::to_value(
        recover_git_operations(&state, &outside, &writer, &|_| false).unwrap(),
    )
    .unwrap();
    fs::remove_dir_all(&outside).unwrap();
    assert_eq!(status, json!({"repository": {"notARepository": true}}));
    assert_eq!(
        recovered,
        json!({
            "recovered": [],
            "freed": [],
            "kept": [],
            "message": "no interrupted Land, ScopedCommit, remote transfer or worktree operation"
        })
    );
}

#[test]
fn status_lists_an_interrupted_land_and_changes_nothing_and_recovery_settles_it_once() {
    let f = Fixture::new();
    interrupt_land(&f, "wired-land");
    let first = status(&f);
    assert_eq!(
        first["retainedLand"]["candidates"],
        json!([]),
        "a pending chain is not a retained one"
    );
    assert_eq!(
        first["pendingOperations"],
        json!([{"operationId": "wired-land", "kind": "Land", "writer": WRITER}])
    );
    assert_eq!(first["journal"]["pendingCount"], json!(1));
    assert_eq!(
        status(&f)["journal"]["pendingCount"],
        json!(1),
        "status changes nothing"
    );

    let recovered = recover(&f);
    assert_eq!(recovered["recovered"], json!(["wired-land"]), "{recovered}");
    assert_eq!(recovered["kept"], json!([]));
    assert_eq!(
        recovered["message"],
        json!(
            "recovered interrupted Git operations: wired-land; released retained Land candidates: wired-land"
        )
    );
    assert_eq!(
        recover(&f)["recovered"],
        json!([]),
        "a second recovery has nothing left"
    );

    let settled = status(&f);
    assert_eq!(settled["journal"]["pendingCount"], json!(0));
    // The finished Land's candidate was the caller's own, so the same pass released it.
    assert_eq!(recovered["freed"], json!(["wired-land"]), "{recovered}");
    assert_eq!(
        settled["retainedLand"]["candidates"],
        json!([]),
        "{settled}"
    );
}

/// A Land `writer` started under `id` and dropped before publishing: pending, candidate held.
fn interrupt_land_as(f: &Fixture, id: &str, writer: &str) -> PathBuf {
    let session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            writer,
            id,
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    session.candidate().unwrap().worktree.clone()
}

fn retained_ids(f: &Fixture) -> Vec<String> {
    status(f)["retainedLand"]["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["operationId"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn recovery_releases_the_callers_retained_land_and_only_names_another_writers() {
    let f = Fixture::new();
    let own = interrupt_land_as(&f, "own-retained", WRITER);
    f.driver
        .recover_land(&f.repo, vec![], WRITER, "own-retained")
        .unwrap();
    let other = interrupt_land_as(&f, "other-retained", "someone-else");
    f.driver
        .recover_land(&f.repo, vec![], "someone-else", "other-retained")
        .unwrap();
    assert_eq!(
        retained_ids(&f).len(),
        2,
        "two finished chains hold a candidate"
    );

    let recovered = recover(&f);
    assert_eq!(recovered["freed"], json!(["own-retained"]), "{recovered}");
    assert!(!own.exists(), "own candidate worktree is removed");
    assert!(other.exists(), "another writer's candidate is untouched");
    let kept: Vec<(&str, &str)> = recovered["kept"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| {
            (
                k["operationId"].as_str().unwrap(),
                k["writer"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(
        kept.contains(&("other-retained", "someone-else")),
        "{recovered}"
    );
    assert_eq!(retained_ids(&f), ["other-retained"]);
}

/// A finished Land of `writer` under `id`, its candidate worktree still held.
fn finished_land_as(f: &Fixture, id: &str, writer: &str) -> PathBuf {
    let worktree = interrupt_land_as(f, id, writer);
    f.driver.recover_land(&f.repo, vec![], writer, id).unwrap();
    worktree
}

fn pin_present(f: &Fixture, id: &str) -> bool {
    !git(
        &f.main,
        &["for-each-ref", &format!("refs/fgos/git-operations/{id}/")],
    )
    .is_empty()
}

#[test]
fn recovery_frees_only_the_worktree_of_a_finished_land_whose_writer_is_proven_dead() {
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "dead-writer", "gone-session");
    let recovered = recover_proving(&f, &|w| w == "gone-session");
    assert_eq!(recovered["freed"], json!(["dead-writer"]), "{recovered}");
    assert!(!worktree.exists(), "the dead writer's worktree is removed");
    assert!(pin_present(&f, "dead-writer"), "pins and journal stay");
    let again = recover_proving(&f, &|w| w == "gone-session");
    assert_eq!(again["freed"], json!([]), "{again}");
    assert_eq!(again["kept"], json!([]), "{again}");
}

#[test]
fn recovery_keeps_the_finished_land_of_a_writer_not_proven_dead() {
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "live-writer", "live-session");
    let recovered = recover_proving(&f, &|_| false);
    assert_eq!(recovered["freed"], json!([]), "{recovered}");
    assert_eq!(
        recovered["kept"],
        json!([{"operationId": "live-writer", "cause": "land-authority-mismatch", "writer": "live-session"}])
    );
    assert!(worktree.exists());
}

#[test]
fn recovery_never_touches_the_candidate_of_an_attempted_land_even_when_its_writer_is_dead() {
    let f = Fixture::new();
    let mut x = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "gone-session",
            "attempted",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let worktree = x.candidate().unwrap().worktree.clone();
    let e = evidence(&x);
    assert!(f
        .driver
        .publish_land(&f.repo, &mut x, &e, &StopAt("land-before-read-tree"), 0)
        .is_err());
    drop(x);

    // Not-dead control for Land: an attempted Land of a live writer stays kept with the alive notice.
    let kept = recover_proving(&f, &|_| false);
    assert_eq!(kept["freed"], json!([]), "{kept}");
    assert_eq!(kept["recovered"], json!([]), "{kept}");
    assert_eq!(kept["kept"][0]["operationId"], "attempted");
    assert_eq!(kept["kept"][0]["cause"], "land-authority-mismatch");
    let alive_msg = kept["message"].as_str().unwrap();
    assert!(
        alive_msg.contains("only its writer gone-session (alive or not provably dead) or, once it is gone, `fgos git recover` can recover it"),
        "expected alive notice, got: {alive_msg}"
    );

    // When the writer is provably dead, the attempted Land is still refused land-authority-mismatch,
    // but gets accurate, minimal text without the 'alive or not provably dead' notice (N2).
    let recovered = recover_proving(&f, &|_| true);
    assert_eq!(recovered["freed"], json!([]), "{recovered}");
    assert_eq!(recovered["recovered"], json!([]), "{recovered}");
    assert_eq!(recovered["kept"][0]["operationId"], "attempted");
    assert_eq!(recovered["kept"][0]["cause"], "land-authority-mismatch");
    let dead_msg = recovered["message"].as_str().unwrap();
    assert!(
        !dead_msg.contains("alive or not provably dead"),
        "dead writer attempted Land must not get alive notice: {dead_msg}"
    );
    assert!(
        dead_msg.contains("only its writer gone-session can recover an attempted Land"),
        "expected accurate minimal text, got: {dead_msg}"
    );
    assert!(worktree.exists());
    assert!(pin_present(&f, "attempted"));
}

struct StopAt(&'static str);
impl wal::FileSystem for StopAt {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == self.0 {
            Err(std::io::Error::other("interrupted at production boundary"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn a_finished_land_whose_checkout_still_reconciles_loses_its_worktree_and_keeps_its_pins() {
    let f = Fixture::new();
    let mut x = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            WRITER,
            "lagging",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let worktree = x.candidate().unwrap().worktree.clone();
    let e = evidence(&x);
    assert!(f
        .driver
        .publish_land(&f.repo, &mut x, &e, &StopAt("land-before-read-tree"), 0)
        .is_err());
    drop(x);
    git(&f.main, &["commit", "--allow-empty", "-qm", "user work"]);
    let receipt = f
        .driver
        .recover_land(&f.repo, vec![], WRITER, "lagging")
        .unwrap();
    assert!(matches!(receipt.checkout, Checkout::Pending));

    let recovered = recover(&f);
    assert!(!worktree.exists(), "{recovered}");
    assert!(pin_present(&f, "lagging"), "pins wait for the checkout");
    let cause = recovered["kept"][0]["cause"].as_str().unwrap();
    assert!(
        cause.contains("checkout reconciliation pending"),
        "{recovered}"
    );
    // A replay finds the worktree already gone and its removal chain complete.
    let again = recover(&f);
    assert!(
        again["kept"][0]["cause"]
            .as_str()
            .unwrap()
            .contains("checkout reconciliation pending"),
        "{again}"
    );
    assert!(f
        .driver
        .recover_land(&f.repo, vec![], WRITER, "lagging")
        .is_ok());
}

#[test]
fn a_part_that_cannot_be_read_answers_an_error_in_place_and_hides_no_other_part() {
    let f = Fixture::new();
    interrupt_land(&f, "damaged-land");
    // One record of the interrupted operation no longer parses: the journal still says so, the listings that
    // must read every record refuse, and the parts that read something else are unaffected.
    let operation = f.main.join(".git/fgos/git/operations/damaged-land");
    let record = fs::read_dir(&operation)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.is_file())
        .expect("the operation directory holds its records");
    fs::write(&record, b"{ torn").unwrap();
    let status = status(&f);
    assert_eq!(status["journal"]["initialized"], json!(true));
    assert!(
        status["journal"]["errors"]
            .as_array()
            .is_some_and(|errors| !errors.is_empty()),
        "{status}"
    );
    assert!(status["pendingOperations"]["error"].is_string(), "{status}");
    assert!(status["retainedLand"]["error"].is_string(), "{status}");
    assert_eq!(status["nativeLocks"], json!([]));
    assert_eq!(status["repository"]["notARepository"], json!(false));
}

#[test]
fn a_status_that_cannot_open_the_repository_answers_every_part_in_place_with_no_merge_pointer() {
    let f = Fixture::new();
    // A state root that is a file, not a directory: the driver cannot be built.
    let blocked = f.temp.join("blocked");
    fs::write(&blocked, b"x").unwrap();
    let status = serde_json::to_value(read_git_status(&blocked, &f.main)).unwrap();
    for part in [
        "repository",
        "journal",
        "pendingOperations",
        "retainedLand",
        "worktrees",
        "nativeLocks",
    ] {
        assert!(status[part]["error"].is_string(), "{part}: {status}");
    }
    assert_eq!(status["mergeInProgress"], Value::Null);
}

#[test]
fn recovery_settles_pending_pre_attempt_land_of_dead_writer_and_clears_mismatch() {
    let f = Fixture::new();
    let _worktree = interrupt_land_as(&f, "dead-land", "dead-session");

    // Note (N1): Pre-attempt Land is legitimately settleable by another writer without proof that
    // the writer is dead (it leaves no target ref changes and settles as AbandonedBeforeAttempt).
    // The not-dead control that proves the dead check matters is exercised on attempted Land in
    // `recovery_never_touches_the_candidate_of_an_attempted_land_even_when_its_writer_is_dead`.

    // Verify prepare_land by another writer fails with land-abandoned-writer-mismatch
    let err = match f.driver.prepare_land(
        &f.repo,
        vec![],
        &f.request,
        WRITER,
        "probe-prepare",
        &wal::OsFileSystem,
        0,
    ) {
        Err(e) => e,
        Ok(_) => panic!("expected prepare_land to fail"),
    };
    assert_eq!(err.cause, "land-abandoned-writer-mismatch");

    // Run recover_git_operations with writer_is_dead proving "dead-session" dead
    let recovered = recover_proving(&f, &|w| w == "dead-session");
    assert!(
        recovered["recovered"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id == "dead-land"),
        "{recovered}"
    );
    let msg = recovered["message"].as_str().unwrap();
    assert!(
        msg.contains("dead-land (recovered by fixture for dead writer dead-session)"),
        "expected recoverer attribution in message, got: {msg}"
    );

    // Verify prepare_land by the other writer now succeeds
    let session = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            WRITER,
            "probe-prepare",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    drop(session);
}

fn interrupt_scoped_commit_as(f: &Fixture, id: &str, writer: &str) {
    use fgos_git::wal::*;
    let baseline = f.driver.preflight_commit(&f.repo, vec![], None).unwrap();
    let request = CommitRequest {
        writes: vec!["a".into()],
        message: "interrupted commit".into(),
    };
    let wal = Wal::open(&f.repo).unwrap();
    let kind = OperationKind::ScopedCommit(Box::new(ScopedCommitIntent {
        worktree: baseline.worktree.clone(),
        baseline: serde_json::to_string(&baseline).unwrap(),
        request: serde_json::to_string(&request).unwrap(),
        paths: vec!["a".into()].into(),
        tree: baseline.head.clone(),
        retired_cutover_grant: None,
    }));
    let resources = vec![format!("worktree:{}", baseline.worktree)];
    let authority_binding = baseline.authority.clone();
    struct AnyAuthority;
    impl PublicationAuthority for AnyAuthority {
        fn validate_publication_borrow(&self, _i: &Intent) -> WalResult<()> {
            Ok(())
        }
    }
    let intent = Intent {
        request_digest: canonical_digest(&(&baseline, &request, writer)).unwrap(),
        kind,
        repo_identity: wal.repository_identity().into(),
        resource_set: resources,
        authority_binding,
        writer_identity: writer.into(),
        object_format: f.repo.object_format(),
        expected: Tip::Oid(baseline.head.clone()),
        next: Tip::Oid(baseline.head.clone()),
    };
    let Begin::Created(chain) = wal.begin(id, intent, &AnyAuthority).unwrap() else {
        panic!("wal begin failed");
    };
    let chain = wal.append(&chain, Phase::Prepared).unwrap();
    let _chain = wal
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

#[test]
fn recovery_settles_scoped_commit_of_dead_writer_and_records_recoverer() {
    let f = Fixture::new();
    interrupt_scoped_commit_as(&f, "dead-commit", "dead-session");

    // Not-dead control (N1): when the writer is not provably dead, the chain stays kept.
    let kept = recover_proving(&f, &|_| false);
    assert_eq!(kept["recovered"], json!([]));
    assert_eq!(kept["kept"][0]["operationId"], "dead-commit");
    assert_eq!(kept["kept"][0]["cause"], "commit-authority-mismatch");
    assert_eq!(kept["kept"][0]["writer"], "dead-session");

    let recovered = recover_proving(&f, &|w| w == "dead-session");
    assert!(
        recovered["recovered"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id == "dead-commit"),
        "{recovered}"
    );
    let msg = recovered["message"].as_str().unwrap();
    assert!(
        msg.contains("dead-commit (recovered by fixture for dead writer dead-session)"),
        "expected recoverer attribution in message, got: {msg}"
    );

    let wal = wal::Wal::open(&f.repo).unwrap();
    let outcome = if let Some(c) = wal.compacted("dead-commit").unwrap() {
        c.outcome().unwrap()
    } else {
        wal.inspect("dead-commit")
            .unwrap()
            .outcome()
            .expect("outcome recorded")
            .clone()
    };
    match outcome {
        wal::Outcome::CommitRejected { cause } => {
            assert!(
                cause.contains("recovered by fixture"),
                "expected cause to name recoverer, got {cause}"
            );
        }
        wal::Outcome::AbandonedBeforeAttempt => {}
        other => panic!("unexpected outcome: {other:?}"),
    }

    // B1: replay assertion proving a replay after a recorded recovery still answers recovery-required
    let baseline = f.driver.preflight_commit(&f.repo, vec![], None).unwrap();
    let request = CommitRequest {
        writes: vec!["a".into()],
        message: "interrupted commit".into(),
    };
    let error = f
        .driver
        .scoped_commit(
            &f.repo,
            vec![],
            &baseline,
            &request,
            "dead-session",
            "dead-commit",
            &fgos_git::wal::OsFileSystem,
        )
        .unwrap_err();
    assert_eq!(error.code, fgos_git::ResultCode::RecoveryRequired);
    assert!(
        error
            .cause
            .contains("recovered by fixture; commit-effect-unknown"),
        "expected cause to match recorded rejection, got: {}",
        error.cause
    );
}

#[test]
fn recovery_settles_main_checkout_catch_up_of_dead_writer() {
    let f = Fixture::new();
    git(&f.main, &["checkout", "-qb", "ahead"]);
    fs::write(f.main.join("remote-file"), "ahead\n").unwrap();
    git(&f.main, &["add", "remote-file"]);
    git(&f.main, &["commit", "-qm", "ahead"]);
    let next = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &next]);
    let dest = RefName::parse("refs/heads/trunk").unwrap();
    let origin = RefName::parse("refs/remotes/origin/trunk").unwrap();
    let old = Oid::parse(&f.request.target, f.repo.object_format()).unwrap();
    let _ = f.driver.catch_up_main_checkout(
        &f.repo,
        vec![],
        &dest,
        &old,
        &origin,
        "dead-session",
        "dead-catch-up",
        &StopAt("catch-up-before-cas"),
    );

    // Not-dead control (N1): when the writer is not provably dead, the catch-up stays kept.
    let kept = recover_proving(&f, &|_| false);
    assert_eq!(kept["recovered"], json!([]));
    assert_eq!(kept["kept"][0]["operationId"], "dead-catch-up");
    assert_eq!(kept["kept"][0]["cause"], "ref-authority-mismatch");
    assert_eq!(kept["kept"][0]["writer"], "dead-session");

    let recovered = recover_proving(&f, &|w| w == "dead-session");
    assert!(
        recovered["recovered"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id == "dead-catch-up"),
        "{recovered}"
    );
    let msg = recovered["message"].as_str().unwrap();
    assert!(
        msg.contains("dead-catch-up (recovered by fixture for dead writer dead-session)"),
        "expected recoverer attribution in message, got: {msg}"
    );
}

#[test]
fn recovery_keeps_live_writers_interrupted_chain_with_updated_notice() {
    let f = Fixture::new();
    interrupt_scoped_commit_as(&f, "live-commit", "live-session");

    let recovered = recover_proving(&f, &|_| false);
    assert_eq!(recovered["recovered"], json!([]));
    assert!(
        !recovered["kept"].as_array().unwrap().is_empty(),
        "expected at least one kept operation: {recovered}"
    );
    let kept = &recovered["kept"][0];
    assert_eq!(kept["operationId"], "live-commit");
    assert_eq!(kept["cause"], "commit-authority-mismatch");
    assert_eq!(kept["writer"], "live-session");
    let msg = recovered["message"].as_str().unwrap();
    assert!(
        msg.contains("only its writer live-session (alive or not provably dead) or, once it is gone, `fgos git recover` can recover it"),
        "expected updated kept text in message, got: {msg}"
    );
}

/// A worktree create whose writer died after it began its attempt and before git made anything: the checkout path
/// and the registration are both absent, the shape of a run supervisor killed mid-create.
fn interrupt_worktree_create_as(f: &Fixture, id: &str, writer: &str, name: &str) -> PathBuf {
    use fgos_git::wal::*;
    let path = f.temp.join(name);
    let wal = Wal::open(&f.repo).unwrap();
    struct AnyAuthority;
    impl PublicationAuthority for AnyAuthority {
        fn validate_publication_borrow(&self, _i: &Intent) -> WalResult<()> {
            Ok(())
        }
    }
    let kind = OperationKind::WorktreeCreate {
        path: path.to_str().unwrap().into(),
        registration: name.into(),
        branch: None,
        session_id: None,
    };
    let tip = git(&f.main, &["rev-parse", "HEAD"]);
    let intent = Intent {
        request_digest: canonical_digest(&(&kind, writer)).unwrap(),
        resource_set: vec![format!("worktree:{}", path.display())],
        kind,
        repo_identity: wal.repository_identity().into(),
        authority_binding: "fixture".into(),
        writer_identity: writer.into(),
        object_format: f.repo.object_format(),
        expected: Tip::Absent,
        next: Tip::Oid(tip.as_str().into()),
    };
    let Begin::Created(chain) = wal.begin(id, intent, &AnyAuthority).unwrap() else {
        panic!("wal begin failed");
    };
    let chain = wal.append(&chain, Phase::Prepared).unwrap();
    wal.append(
        &chain,
        Phase::TargetAttempt {
            prior_target_attempt: None,
            expected: chain.intent().expected.clone(),
            next: chain.intent().next.clone(),
        },
    )
    .unwrap();
    path
}

#[test]
fn a_worktree_create_of_a_dead_writer_is_settled_by_recover_and_stops_blocking_the_operation_scan()
{
    let f = Fixture::new();
    let path = interrupt_worktree_create_as(&f, "dead-create", "dead-session", "never-made");
    let blocked = |f: &Fixture| {
        let wal = wal::Wal::open_existing(f.repo.common_dir(), wal::OsFileSystem).unwrap();
        wal.scan(wal::WAL_SCAN_BOUND).unwrap().unresolved
    };
    assert_eq!(blocked(&f), 1);

    // A writer not proven dead may be between two steps: its chain is kept, with its writer named.
    let kept = recover_proving(&f, &|_| false);
    assert_eq!(kept["recovered"], json!([]));
    assert_eq!(kept["kept"][0]["operationId"], "dead-create");
    assert_eq!(kept["kept"][0]["cause"], "worktree-writer-not-proven-dead");
    assert_eq!(kept["kept"][0]["writer"], "dead-session");
    assert_eq!(blocked(&f), 1);

    let recovered = recover_proving(&f, &|w| w == "dead-session");
    assert_eq!(
        recovered["recovered"],
        json!(["dead-create"]),
        "{recovered}"
    );
    assert_eq!(recovered["kept"], json!([]));
    assert_eq!(blocked(&f), 0);
    assert!(
        !path.exists(),
        "recovery made no checkout the operation never made"
    );
    assert_eq!(status(&f)["journal"]["pendingCount"], 0, "{}", status(&f));
}

#[test]
fn a_dead_writers_registered_create_with_worker_state_is_settled_and_its_checkout_kept() {
    let f = Fixture::new();
    let path = interrupt_worktree_create_as(&f, "used-create", "dead-session", "used-checkout");
    // The create got as far as the checkout, was killed before it stripped `.fgos`,
    // and the checkout has been worked in since.
    let tip = git(&f.main, &["rev-parse", "HEAD"]);
    git(
        &f.main,
        &["worktree", "add", "--quiet", "--detach", path.to_str().unwrap(), &tip],
    );
    fs::create_dir_all(path.join(".fgos/runtime")).unwrap();
    fs::write(path.join(".fgos/runtime/work"), "worker bytes\n").unwrap();
    fs::write(path.join("a"), "edited by the worker\n").unwrap();

    let recovered = recover_proving(&f, &|w| w == "dead-session");
    assert_eq!(recovered["recovered"], json!(["used-create"]), "{recovered}");
    assert_eq!(status(&f)["journal"]["pendingCount"], 0);
    assert_eq!(
        fs::read_to_string(path.join(".fgos/runtime/work")).unwrap(),
        "worker bytes\n"
    );
    assert_eq!(
        fs::read_to_string(path.join("a")).unwrap(),
        "edited by the worker\n"
    );
    let wal = wal::Wal::open(&f.repo).unwrap();
    let outcome = wal.inspect("used-create").unwrap().outcome().cloned();
    assert!(
        matches!(outcome, Some(wal::Outcome::Worktree { completed: false, .. })),
        "{outcome:?}"
    );
}
