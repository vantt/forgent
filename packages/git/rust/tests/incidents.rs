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
        json!({"candidates": [], "candidatesTotal": 0, "candidatesOmitted": 0, "complete": true})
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
    let outside = fgos_process::test_support::temp_dir()
        .join(format!("fgos-incidents-outside-{}", std::process::id()));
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

#[test]
fn status_lists_each_retained_chain_with_its_journal_cause_and_the_ledger_days_left() {
    let f = Fixture::new();
    finished_land_as(&f, "kept-a", WRITER);
    finished_land_as(&f, "kept-b", "someone-else");
    let report = status(&f);
    let chains = report["journal"]["retention"]["chains"].as_array().unwrap();
    let ids: Vec<&str> = chains
        .iter()
        .map(|c| c["operationId"].as_str().unwrap())
        .collect();
    assert!(
        ids.contains(&"kept-a") && ids.contains(&"kept-b"),
        "{ids:?}"
    );
    assert_eq!(
        ids.len() as u64,
        report["journal"]["retention"]["retainedChains"]
            .as_u64()
            .unwrap(),
        "every retained chain is listed"
    );
    for chain in chains {
        let cause = chain["cause"].as_str().unwrap();
        assert!(cause.starts_with("finished "), "{cause}");
        assert!(!cause.contains("finished kind"), "{cause}");
        assert!(chain["lastWrittenAtMs"].as_u64().is_some());
    }
    let land = chains
        .iter()
        .find(|c| c["operationId"] == "kept-a")
        .unwrap();
    assert_eq!(land["kind"], "Land");
    assert!(
        land["cause"].as_str().unwrap().contains("pin not released"),
        "{land}"
    );
    assert_eq!(report["journal"]["retention"]["ledgerEntries"], 0);
    assert_eq!(
        report["journal"]["retention"]["ledgerDaysLeft"],
        Value::Null
    );
}

#[test]
fn the_ledger_days_left_follow_its_growth_rate_and_need_a_ledger_to_measure() {
    use fgos_git::incidents::ledger_days_left;
    let day = 86_400_000;
    assert_eq!(ledger_days_left(0, 0, None, 10 * day), None);
    // 2 800 entries over 10 days is 280 a day; 997 200 entries of room remain.
    let days = ledger_days_left(2_800, 0, Some(0), 10 * day).unwrap();
    assert_eq!(days, 3_561);
    // A ledger younger than a day is measured over a day, never over zero time.
    assert!(ledger_days_left(10, 0, Some(10 * day), 10 * day).is_some());
}

/// A finished Land of `writer` under `id`, its candidate worktree still held.
fn finished_land_as(f: &Fixture, id: &str, writer: &str) -> PathBuf {
    let worktree = interrupt_land_as(f, id, writer);
    f.driver.recover_land(&f.repo, vec![], writer, id).unwrap();
    worktree
}

#[test]
fn status_lists_only_the_newest_chains_and_candidates_with_exact_totals_inside_one_reply() {
    let f = Fixture::new();
    let total = incidents::STATUS_LIST_LIMIT + 5;
    for n in 0..total {
        finished_land_as(&f, &format!("chain-{n:03}"), WRITER);
    }
    let report = status(&f);
    let newest: Vec<String> = (total - incidents::STATUS_LIST_LIMIT..total)
        .rev()
        .map(|n| format!("chain-{n:03}"))
        .collect();
    let retention = &report["journal"]["retention"];
    let chain_ids: Vec<String> = retention["chains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["operationId"].as_str().unwrap().to_owned())
        .collect();
    // Each land also leaves a lock chain, so the journal holds more finished chains than lands.
    let retained = retention["retainedChains"].as_u64().unwrap() as usize;
    assert!(retained >= total, "{retention}");
    assert_eq!(chain_ids.len(), incidents::STATUS_LIST_LIMIT);
    let written: Vec<u64> = retention["chains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["lastWrittenAtMs"].as_u64().unwrap())
        .collect();
    assert!(written.windows(2).all(|w| w[0] >= w[1]), "{written:?}");
    assert_eq!(
        retention["chainsListed"],
        json!(incidents::STATUS_LIST_LIMIT)
    );
    assert_eq!(
        retention["chainsOmitted"],
        json!(retained - incidents::STATUS_LIST_LIMIT)
    );
    let land = &report["retainedLand"];
    let candidate_ids: Vec<String> = land["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["operationId"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(candidate_ids, newest, "newest candidates, newest first");
    assert_eq!(land["candidatesTotal"], json!(total));
    assert_eq!(land["candidatesOmitted"], json!(5));
    // Both lists are capped, so the document size no longer grows with the number of chains.
    assert!(report.to_string().len() < 60_000);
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
fn a_stray_symbolic_candidate_ref_of_a_chain_that_is_not_retained_does_not_stop_the_listing() {
    let f = Fixture::new();
    finished_land_as(&f, "kept-chain", "live-session");
    git(
        &f.main,
        &[
            "symbolic-ref",
            "refs/fgos/git-operations/stray-chain/candidate",
            "refs/heads/main",
        ],
    );
    let listed = f.driver.list_retained_land(&f.repo, 100).unwrap();
    let ids: Vec<&str> = listed["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["operationId"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["kept-chain"], "{listed}");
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
fn a_damaged_ledger_entry_fails_the_worktree_part_only_while_its_operation_directory_exists() {
    let f = Fixture::new();
    interrupt_land(&f, "kept-chain");
    let ledger = f.repo.common_dir().join("fgos/git/compacted");
    fs::create_dir_all(&ledger).unwrap();

    // Found only in the ledger: the listings that verify every entry refuse, the worktree part reads.
    fs::write(ledger.join("gone-chain"), b"not a receipt").unwrap();
    let ledger_only = status(&f);
    assert!(
        ledger_only["pendingOperations"]["error"].is_string(),
        "{ledger_only}"
    );
    assert!(
        ledger_only["retainedLand"]["error"].is_string(),
        "{ledger_only}"
    );
    assert!(
        ledger_only["worktrees"]["issues"].is_array(),
        "{ledger_only}"
    );
    assert_eq!(
        ledger_only["journal"]["errors"].as_array().unwrap().len(),
        1,
        "{ledger_only}"
    );

    // The same damage for an operation whose directory still exists reaches the worktree part too.
    fs::remove_file(ledger.join("gone-chain")).unwrap();
    fs::write(ledger.join("kept-chain"), b"not a receipt").unwrap();
    let with_directory = status(&f);
    for part in ["pendingOperations", "retainedLand", "worktrees"] {
        assert!(
            with_directory[part]["error"].is_string(),
            "{part}: {with_directory}"
        );
    }
    assert_eq!(with_directory["journal"]["initialized"], json!(true));
}

#[test]
fn a_status_lists_worktree_issues_in_registration_order_however_long_each_check_takes() {
    let f = Fixture::new();
    let names: Vec<String> = (0..12).map(|n| format!("issue-{n}")).collect();
    for (n, name) in names.iter().enumerate() {
        let path = f.temp.join(name);
        git(
            &f.main,
            &["worktree", "add", "-q", "--detach", path.to_str().unwrap()],
        );
        // A missing checkout is judged at once, a dirty one only after Git has read it.
        if n % 2 == 0 {
            fs::write(path.join("stray"), "x\n").unwrap();
        } else {
            fs::remove_dir_all(&path).unwrap();
        }
    }
    let registered: Vec<String> = fs::read_dir(f.repo.common_dir().join("worktrees"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| names.contains(name))
        .collect();

    let status = status(&f);
    let listed: Vec<&str> = status["worktrees"]["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|issue| issue["registration"].as_str())
        .filter(|name| name.starts_with("issue-"))
        .collect();
    assert_eq!(listed, registered, "{status}");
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
fn recovery_settles_pending_pre_attempt_land_of_a_writer_identity_proves_dead_and_unblocks_other_lands(
) {
    let f = Fixture::new();
    let _worktree = interrupt_land_as(&f, "dead-land", "dead-session");
    // Only Identity can speak for this writer: its recorded process names no pid, so the process
    // judge cannot call it alive or dead, and another writer's land refuses.
    set_writer_process(&f, "dead-land", |v| {
        v.as_object_mut().unwrap().remove("pid");
    });

    // Note (N1): Pre-attempt Land is legitimately settleable by another writer without proof that
    // the writer is dead (it leaves no target ref changes and settles as AbandonedBeforeAttempt).
    // The not-dead control that proves the dead check matters is exercised on attempted Land in
    // `recovery_never_touches_the_candidate_of_an_attempted_land_even_when_its_writer_is_dead`.

    // Another writer's land is refused while the chain stays open (the refusal code is proved by
    // `a_land_whose_prior_pre_attempt_chain_belongs_to_an_unjudged_writer_still_refuses`).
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
    assert!(!err.cause.is_empty());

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
    let baseline = f
        .driver
        .preflight_commit(&f.repo, vec![], None, None)
        .unwrap();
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
    let baseline = f
        .driver
        .preflight_commit(&f.repo, vec![], None, None)
        .unwrap();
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
    let _ = f.driver.catch_up_main_checkout_settling(
        &f.repo,
        vec![],
        &dest,
        &old,
        &origin,
        "dead-session",
        "dead-catch-up",
        &StopAt("catch-up-before-cas"),
        &|_| false, // never proves a writer dead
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
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            path.to_str().unwrap(),
            &tip,
        ],
    );
    fs::create_dir_all(path.join(".fgos/runtime")).unwrap();
    fs::write(path.join(".fgos/runtime/work"), "worker bytes\n").unwrap();
    fs::write(path.join("a"), "edited by the worker\n").unwrap();

    let recovered = recover_proving(&f, &|w| w == "dead-session");
    assert_eq!(
        recovered["recovered"],
        json!(["used-create"]),
        "{recovered}"
    );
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
        matches!(
            outcome,
            Some(wal::Outcome::Worktree {
                completed: false,
                ..
            })
        ),
        "{outcome:?}"
    );
}

/// Rewrites the recorded writer process of chain `id` from this process's own facts, with `edit` applied.
fn kept_ids(recovered: &Value) -> Vec<String> {
    recovered["kept"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k["operationId"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn recovery_settles_a_chain_whose_recorded_writer_process_is_dead_with_no_identity_proof() {
    let f = Fixture::new();
    // Chains begun by this live process, for writers Identity knows nothing about.
    interrupt_scoped_commit_as(&f, "live-writer", "ghost-a");
    interrupt_scoped_commit_as(&f, "gone-pid", "ghost-b");
    interrupt_scoped_commit_as(&f, "reused-pid", "ghost-c");
    interrupt_scoped_commit_as(&f, "foreign-host", "ghost-d");
    interrupt_scoped_commit_as(&f, "other-boot", "ghost-e");
    set_writer_process(&f, "gone-pid", |v| v["pid"] = json!(NEVER_A_PID));
    // Same pid as a live process, other start time: the pid was reused.
    set_writer_process(&f, "reused-pid", |v| v["startTime"] = json!("1"));
    // A foreign host is not proof: another machine's pids say nothing about this one.
    set_writer_process(&f, "foreign-host", |v| {
        v["pid"] = json!(NEVER_A_PID);
        v["host"] = json!("another-machine.invalid");
    });
    // The same host under a different boot id is a reboot, which killed the writer.
    set_writer_process(&f, "other-boot", |v| {
        v["bootId"] = json!("a-boot-that-is-not-this-one")
    });

    let recovered = recover_proving(&f, &|_| false);
    let settled: Vec<&str> = recovered["recovered"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(settled.contains(&"gone-pid"), "{recovered}");
    assert!(settled.contains(&"reused-pid"), "{recovered}");
    assert!(settled.contains(&"other-boot"), "{recovered}");
    let kept = kept_ids(&recovered);
    assert!(kept.contains(&"live-writer".to_owned()), "{recovered}");
    assert!(kept.contains(&"foreign-host".to_owned()), "{recovered}");
}

#[test]
fn a_finished_land_whose_begin_process_is_gone_is_not_a_dead_writer_for_retained_release() {
    let f = Fixture::new();
    let worktree = interrupt_land_as(&f, "finished", "live-session");
    // The writer's begin process looks dead (the short-lived land process exited) ...
    set_writer_process(&f, "finished", |v| v["pid"] = json!(NEVER_A_PID));
    f.driver
        .recover_land(&f.repo, vec![], "live-session", "finished")
        .unwrap();
    // ... but the outcome retires the record, so the live writer's session is not judged dead.
    assert!(
        !wal::writer_process_path(f.repo.common_dir(), "finished")
            .unwrap()
            .exists(),
        "the outcome deletes the writer-process record"
    );
    assert!(!wal::writer_process_dead(f.repo.common_dir(), "finished"));
    let recovered = recover_proving(&f, &|_| false);
    assert_eq!(recovered["freed"], json!([]), "{recovered}");
    assert!(worktree.exists(), "a live writer keeps its worktree");
}

#[test]
fn a_stale_writer_process_record_left_on_a_finished_land_is_never_a_dead_writer() {
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "stale-record", "live-session");
    // A crash between installing the outcome and deleting the record leaves a record naming an exited pid.
    set_writer_process(&f, "stale-record", |v| v["pid"] = json!(NEVER_A_PID));
    assert!(
        !wal::writer_process_dead(f.repo.common_dir(), "stale-record"),
        "a chain with an outcome is never judged dead by its process record"
    );
    for identity in [&(|_: &str| false) as &dyn Fn(&str) -> bool, &|w: &str| {
        w != "live-session"
    }] {
        let recovered = recover_proving(&f, identity);
        assert_eq!(recovered["freed"], json!([]), "{recovered}");
        assert_eq!(recovered["recovered"], json!([]), "{recovered}");
        assert!(worktree.exists(), "the live writer keeps its worktree");
    }
}

#[test]
fn retained_release_never_settles_through_the_process_proof_alone() {
    // A finished Land has no process record left, so only Identity can prove its writer gone.
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "no-identity", "gone-session");
    let none = recover_proving(&f, &|_| false);
    assert_eq!(none["freed"], json!([]), "{none}");
    assert!(worktree.exists());
    let with_identity = recover_proving(&f, &|w| w == "gone-session");
    assert_eq!(
        with_identity["freed"],
        json!(["no-identity"]),
        "{with_identity}"
    );
}

#[test]
fn a_chain_with_no_recorded_writer_process_is_settled_only_by_the_identity_proof() {
    let f = Fixture::new();
    interrupt_scoped_commit_as(&f, "legacy", "ghost-legacy");
    let path = wal::writer_process_path(f.repo.common_dir(), "legacy").unwrap();
    fs::remove_file(path).unwrap();

    let kept = recover_proving(&f, &|_| false);
    assert_eq!(kept["recovered"], json!([]));
    assert_eq!(kept_ids(&kept), vec!["legacy".to_owned()]);
    let recovered = recover_proving(&f, &|w| w == "ghost-legacy");
    assert_eq!(recovered["recovered"], json!(["legacy"]));
}

#[test]
fn a_land_catch_up_settles_a_pending_land_whose_recorded_writer_process_is_gone_with_no_identity_proof(
) {
    let f = Fixture::new();
    git(&f.main, &["checkout", "-qb", "ahead"]);
    fs::write(f.main.join("remote-file"), "ahead\n").unwrap();
    git(&f.main, &["add", "remote-file"]);
    git(&f.main, &["commit", "-qm", "ahead"]);
    let next = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &next]);
    let _worktree = interrupt_land_as(&f, "ghost-land", "ghost-session");
    let dest = RefName::parse("refs/heads/trunk").unwrap();
    let origin = RefName::parse("refs/remotes/origin/trunk").unwrap();
    let old = Oid::parse(&f.request.target, f.repo.object_format()).unwrap();
    let catch_up = |id: &str| {
        f.driver.catch_up_main_checkout_settling(
            &f.repo,
            vec![],
            &dest,
            &old,
            &origin,
            "fixture",
            id,
            &wal::OsFileSystem,
            &|_| false, // Identity knows nothing of the writer
        )
    };
    // The recorded process is this live one: not proof, the chain still blocks the catch-up.
    let refused = catch_up("while-alive").unwrap_err();
    assert_eq!(refused.cause, "resource-recovery-required");
    set_writer_process(&f, "ghost-land", |v| v["pid"] = json!(NEVER_A_PID));
    catch_up("after-exit").expect("the dead recorded process settles the chain");
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), next);
}

#[test]
fn reading_the_status_never_creates_a_state_root_that_is_gone() {
    let f = Fixture::new();
    let gone = f.temp.join("state-gone");
    let status = serde_json::to_value(read_git_status(&gone, &f.main)).unwrap();
    assert!(!gone.exists(), "a read must not create the state root");
    // A real repository with the root gone is reported as such, never as "not a repository".
    assert!(status
        .get("repository")
        .is_some_and(|r| r.get("notARepository").is_none()));
    assert!(
        status["repository"]["error"]
            .as_str()
            .is_some_and(|e| e.starts_with("state-root-absent")),
        "{status}"
    );
    assert!(fgos_git::incidents::pending_writers(&gone, &f.main).is_err());
    assert!(!gone.exists());
    // Outside any repository the answer needs no state root at all.
    let outside = f.temp.join("outside");
    fs::create_dir_all(&outside).unwrap();
    let status = serde_json::to_value(read_git_status(&gone, &outside)).unwrap();
    assert_eq!(status, json!({"repository": {"notARepository": true}}));
    assert!(!gone.exists());
}

/// Moves the destination branch to `commit` without touching any checkout, as a land that delivered it would.
fn deliver_to_trunk(f: &Fixture, commit: &str) {
    git(&f.main, &["update-ref", "refs/heads/trunk", commit]);
}

fn kept_cause(recovered: &Value, id: &str) -> String {
    recovered["kept"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["operationId"] == id)
        .unwrap_or_else(|| panic!("{id} is not named in {recovered}"))["cause"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_delivered_dead_writers_candidate_holding_an_untracked_file_the_destination_lacks_is_kept() {
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "dead-delivered", "gone-session");
    let tip = git(&worktree, &["rev-parse", "HEAD"]);
    deliver_to_trunk(&f, &tip);
    fs::write(worktree.join("stray-untracked"), "x\n").unwrap();

    let recovered = recover_proving(&f, &|w| w == "gone-session");
    // An untracked file the destination lacks is work it does not hold: kept, not freed.
    assert_eq!(recovered["freed"], json!([]), "{recovered}");
    assert!(worktree.exists());
    let cause = kept_cause(&recovered, "dead-delivered");
    assert!(cause.contains("stray-untracked"), "{cause}");
    assert!(cause.contains(&worktree.display().to_string()), "{cause}");
    assert!(cause.contains("git -C"), "{cause}");
}

#[test]
fn a_candidate_delivered_by_tree_equality_with_dirt_the_destination_holds_is_reclaimed() {
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "dead-by-tree", "gone-session");
    let tip = git(&worktree, &["rev-parse", "HEAD"]);
    // The destination holds the tip's tree through a different commit (the tip is not its ancestor), then
    // changes `b` on top of it.
    let same_tree = git(
        &f.main,
        &["commit-tree", &format!("{tip}^{{tree}}"), "-m", "same tree"],
    );
    let scratch = f.temp.join("scratch-checkout");
    git(
        &f.main,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            scratch.to_str().unwrap(),
            &same_tree,
        ],
    );
    fs::write(scratch.join("b"), "changed on the destination\n").unwrap();
    git(&scratch, &["commit", "-qam", "change b"]);
    let later = git(&scratch, &["rev-parse", "HEAD"]);
    git(
        &f.main,
        &["worktree", "remove", "--force", scratch.to_str().unwrap()],
    );
    deliver_to_trunk(&f, &later);
    // The candidate holds that same change to a tracked file, uncommitted: its release is refused as dirty, and
    // only the reclaim, which proves the bytes equal the destination's, can free it.
    fs::write(worktree.join("b"), "changed on the destination\n").unwrap();

    let recovered = recover_proving(&f, &|w| w == "gone-session");
    assert_eq!(recovered["freed"], json!(["dead-by-tree"]), "{recovered}");
    assert!(!worktree.exists(), "a delivered candidate is removed");
}

#[test]
fn a_dead_writers_candidate_whose_commits_are_not_on_the_destination_is_kept_and_named() {
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "dead-unmerged", "gone-session");
    fs::write(worktree.join("c"), "unique work\n").unwrap();
    git(&worktree, &["commit", "-qam", "unique candidate work"]);

    let recovered = recover_proving(&f, &|w| w == "gone-session");
    assert_eq!(recovered["freed"], json!([]), "{recovered}");
    assert!(worktree.exists(), "undelivered work is never deleted");
    let cause = kept_cause(&recovered, "dead-unmerged");
    assert!(cause.contains("unique candidate work"), "{cause}");
    assert!(cause.contains(&worktree.display().to_string()), "{cause}");
    assert!(cause.contains("fgos worktree remove"), "{cause}");
    assert!(cause.contains("--delivered-to"), "{cause}");
}

#[test]
fn a_dead_writers_candidate_with_dirt_the_destination_lacks_is_kept_and_names_the_files() {
    let f = Fixture::new();
    let worktree = finished_land_as(&f, "dead-dirty", "gone-session");
    let tip = git(&worktree, &["rev-parse", "HEAD"]);
    deliver_to_trunk(&f, &tip);
    fs::write(worktree.join("d"), "never committed\n").unwrap();

    let recovered = recover_proving(&f, &|w| w == "gone-session");
    assert_eq!(recovered["freed"], json!([]), "{recovered}");
    assert_eq!(
        fs::read_to_string(worktree.join("d")).unwrap(),
        "never committed\n",
        "dirty work is preserved"
    );
    let cause = kept_cause(&recovered, "dead-dirty");
    assert!(cause.contains("dirty file"), "{cause}");
    assert!(cause.contains("fgos worktree remove"), "{cause}");
}

/// Begins a non-event RemoteFetch chain on `id` and takes it as far as `finish` says: `None` leaves it attempted,
/// `Some(unknown)` records its transfer outcome.
fn transfer_chain(f: &Fixture, id: &str, finish: Option<bool>) {
    transfer_chain_as(f, id, &format!("refs/remotes/origin/{id}"), finish, WRITER);
}

fn transfer_chain_as(f: &Fixture, id: &str, mirror: &str, finish: Option<bool>, writer: &str) {
    use fgos_git::wal::*;
    struct Seed;
    impl PublicationAuthority for Seed {
        fn validate_publication_borrow(&self, _: &Intent) -> WalResult<()> {
            Ok(())
        }
    }
    let wal = Wal::open(&f.repo).unwrap();
    let mirror = mirror.to_string();
    let tip = Tip::Oid(git(&f.main, &["rev-parse", "HEAD"]));
    let intent = Intent {
        request_digest: canonical_digest(&(id, "transfer")).unwrap(),
        kind: OperationKind::RemoteFetch {
            url: "file:///nowhere".into(),
            refspecs: vec![format!("refs/heads/{id}:{mirror}")],
            targets: vec![(mirror.clone(), Tip::Absent, tip)],
        },
        repo_identity: wal.repository_identity().into(),
        resource_set: vec![mirror],
        authority_binding: "fixture".into(),
        writer_identity: writer.into(),
        object_format: f.repo.object_format(),
        expected: Tip::Absent,
        next: Tip::Absent,
    };
    let Begin::Created(chain) = wal.begin(id, intent, &Seed).unwrap() else {
        panic!("wal begin failed");
    };
    let chain = wal.append(&chain, Phase::Prepared).unwrap();
    let chain = wal
        .append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: Tip::Absent,
                next: Tip::Absent,
            },
        )
        .unwrap();
    if let Some(unknown) = finish {
        wal.append(
            &chain,
            Phase::Outcome(Outcome::Transfer {
                acknowledged: !unknown,
                unknown,
                observations: vec![],
                details: vec![],
            }),
        )
        .unwrap();
    }
}

#[test]
fn compaction_drains_settled_transfer_chains_and_keeps_an_interrupted_one_recoverable() {
    let f = Fixture::new();
    let now = std::time::SystemTime::now();
    let state = f.temp.join("state");
    for n in 0..5 {
        transfer_chain(&f, &format!("settled-{n}"), Some(false));
    }
    transfer_chain(&f, "unknown-outcome", Some(true));
    transfer_chain(&f, "interrupted", None);
    // Mirrors under refs/fgos/: a claim or presence transfer settles like any other; a `remote-*` chain there is
    // Publication's to compact.
    for (id, space, finish) in [
        ("claim-settled", "presence", Some(false)),
        ("claim-unknown", "claims/plan", Some(true)),
        ("claim-interrupted", "claims/plan", None),
        ("remote-settled", "claims/plan", Some(false)),
    ] {
        let mirror = format!("refs/fgos/remotes/origin/{space}/{id}");
        transfer_chain_as(&f, id, &mirror, finish, WRITER);
    }
    let drained = fgos_git::incidents::compact_git_journal(
        &state,
        &f.main,
        now,
        false,
        &wal::PassBound::UNBOUNDED,
    )
    .unwrap();
    assert!(drained.drained.skipped.is_empty(), "{:?}", drained.drained);
    let mut compacted = drained.drained.compacted.clone();
    compacted.sort();
    let mut expected = vec!["claim-settled".to_string()];
    expected.extend((0..5).map(|n| format!("settled-{n}")));
    assert_eq!(compacted, expected);
    let mut left: Vec<String> = wal::Wal::open(&f.repo)
        .unwrap()
        .retained(wal::WAL_SCAN_BOUND)
        .unwrap()
        .iter()
        .map(|chain| chain.last().operation_id.clone())
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            "claim-interrupted",
            "claim-unknown",
            "interrupted",
            "remote-settled",
            "unknown-outcome"
        ]
    );
    // The interrupted transfer is still pending evidence that status reads and recovery reaches.
    let before = status(&f);
    let recovered = recover(&f);
    for id in ["interrupted", "claim-interrupted"] {
        assert!(
            before["pendingOperations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|operation| operation["operationId"] == id),
            "status lost the transfer {id}: {before}"
        );
        assert!(
            recovered["recovered"]
                .as_array()
                .unwrap()
                .iter()
                .any(|reached| reached == id),
            "recovery did not recover the transfer {id}: {recovered}"
        );
    }
    let again = fgos_git::incidents::compact_git_journal(
        &state,
        &f.main,
        now,
        false,
        &wal::PassBound::UNBOUNDED,
    )
    .unwrap();
    assert!(!again
        .drained
        .compacted
        .iter()
        .any(|id| id.starts_with("settled")));
}

/// Why no existing test proves it: the archive tests in `wal.rs` pass one age for every entry; this is the per-kind
/// rule `compact_git_journal` applies.
#[test]
fn compaction_archives_remote_transfer_receipts_older_than_6_hours_and_keeps_other_ledger_entries_for_30_days(
) {
    let f = Fixture::new();
    let now = std::time::SystemTime::now();
    let state = f.temp.join("state");
    let ago = |hours: u64| now - std::time::Duration::from_secs(hours * 3_600);
    // (id, age of its ledger entry, archived by the pass)
    let cases = [
        ("remote-1-7-0", ago(7), true),
        ("remote-1-1-0", ago(1), false),
        ("settled-10-days", ago(10 * 24), false),
        ("settled-31-days", ago(31 * 24), true),
    ];
    for (id, _, _) in cases {
        transfer_chain(&f, id, Some(false));
    }
    let compact = |restore| {
        fgos_git::incidents::compact_git_journal(
            &state,
            &f.main,
            now,
            restore,
            &wal::PassBound::UNBOUNDED,
        )
        .unwrap()
    };
    // The first pass compacts the chains into the ledger; entries are only as old as their mtime says.
    assert_eq!(compact(false).drained.compacted.len(), cases.len());
    let git = f.repo.common_dir().join("fgos/git");
    for (id, written, _) in cases {
        fs::File::open(git.join("compacted").join(id))
            .unwrap()
            .set_modified(written)
            .unwrap();
    }
    let pass = compact(false);
    assert_eq!(pass.archived.moved, 2, "{:?}", pass.archived);
    assert!(pass
        .message
        .contains("(remote-transfer receipts after 6 hours, others after 30 days)"));
    for (id, _, archived) in cases {
        assert_eq!(
            git.join("compacted-archive/entries").join(id).exists(),
            archived,
            "{id}"
        );
        assert_eq!(git.join("compacted").join(id).exists(), !archived, "{id}");
    }
    let restored = compact(true);
    assert_eq!(restored.archived.moved, 2, "{:?}", restored.archived);
    for (id, _, _) in cases {
        assert!(git.join("compacted").join(id).exists(), "{id}");
    }
}

#[test]
fn the_sweeps_pass_compacts_finished_chains_only_when_crowded_within_its_bound_and_keeps_unfinished_ones(
) {
    let f = Fixture::new();
    let now = std::time::SystemTime::now();
    let state = f.temp.join("state");
    for n in 0..6 {
        transfer_chain(&f, &format!("settled-{n}"), Some(false));
    }
    // An unfinished chain of this writer, one of another writer, and a transfer whose remote outcome is unknown.
    transfer_chain(&f, "interrupted", None);
    transfer_chain_as(
        &f,
        "foreign-interrupted",
        "refs/remotes/origin/foreign-interrupted",
        None,
        "someone-else",
    );
    transfer_chain(&f, "unknown-outcome", Some(true));
    let pass = |above, max_chains| {
        fgos_git::incidents::compact_git_journal_when_due(
            &state,
            &f.main,
            now,
            false,
            above,
            &wal::PassBound {
                max_chains,
                ..wal::PassBound::UNBOUNDED
            },
        )
        .unwrap()
    };
    let left = || {
        let mut ids: Vec<String> = wal::Wal::open(&f.repo)
            .unwrap()
            .retained(wal::WAL_SCAN_BOUND)
            .unwrap()
            .iter()
            .map(|chain| chain.last().operation_id.clone())
            .collect();
        ids.sort();
        ids
    };
    // Nine chains are not more than nine: a journal at the threshold is left alone.
    assert!(pass(9, usize::MAX).is_none());
    assert_eq!(left().len(), 9);
    // Past the threshold one pass stops at its bound and says so; the rest waits for the next pass.
    let first = pass(8, 4).expect("a crowded journal is compacted");
    assert_eq!(first.drained.compacted.len(), 4, "{:?}", first.drained);
    assert!(first.drained.stopped_at_bound);
    assert_eq!(left().len(), 5);
    // The next pass finishes the finished chains and never touches an unfinished one, whoever its writer is.
    let second = pass(4, usize::MAX).expect("still crowded");
    assert_eq!(second.drained.compacted.len(), 2, "{:?}", second.drained);
    assert!(!second.drained.stopped_at_bound);
    assert!(second.drained.skipped.is_empty(), "{:?}", second.drained);
    assert_eq!(
        left(),
        ["foreign-interrupted", "interrupted", "unknown-outcome"]
    );
    assert!(pass(3, usize::MAX).is_none());
}

/// Compacts one finished transfer chain per id into the ledger and dates each entry `hours` before `now`.
fn receipts_aged(f: &Fixture, now: std::time::SystemTime, hours: u64, ids: &[&str]) {
    for id in ids {
        transfer_chain(f, id, Some(false));
    }
    fgos_git::incidents::compact_git_journal(
        &f.temp.join("state"),
        &f.main,
        now,
        false,
        &wal::PassBound::UNBOUNDED,
    )
    .unwrap();
    let ledger = f.repo.common_dir().join("fgos/git/compacted");
    for id in ids {
        fs::File::open(ledger.join(id))
            .unwrap()
            .set_modified(now - std::time::Duration::from_secs(hours * 3_600))
            .unwrap();
    }
}

/// Why no existing test proves it: the sweep's pass test only ever asks about a crowded directory.
#[test]
fn an_overdue_pass_archives_old_receipts_although_the_directory_is_not_crowded() {
    let f = Fixture::new();
    let now = std::time::SystemTime::now();
    receipts_aged(&f, now, 7, &["remote-1-7-0"]);
    let pass = |overdue| {
        fgos_git::incidents::compact_git_journal_when_due(
            &f.temp.join("state"),
            &f.main,
            now,
            overdue,
            fgos_git::incidents::HOUSEKEEPING_ABOVE_CHAINS,
            &wal::PassBound::UNBOUNDED,
        )
        .unwrap()
    };
    assert!(pass(false).is_none());
    let done = pass(true).expect("an overdue pass runs");
    assert_eq!(done.archived.moved, 1, "{:?}", done.archived);
}

/// Why no existing test proves it: every other bounded pass bounds the chain count, never the time.
#[test]
fn a_pass_whose_chain_budget_is_spent_still_archives_old_receipts() {
    let f = Fixture::new();
    let now = std::time::SystemTime::now();
    receipts_aged(&f, now, 7, &["remote-1-7-0"]);
    transfer_chain(&f, "settled", Some(false));
    let pass = fgos_git::incidents::compact_git_journal(
        &f.temp.join("state"),
        &f.main,
        now,
        false,
        &wal::PassBound {
            chain_budget: Some(std::time::Duration::ZERO),
            ..wal::PassBound::UNBOUNDED
        },
    )
    .unwrap();
    assert!(pass.drained.compacted.is_empty(), "{:?}", pass.drained);
    assert!(pass.drained.stopped_at_bound);
    assert_eq!(pass.archived.moved, 1, "{:?}", pass.archived);
    assert!(!pass.archived.stopped_at_bound);
}

/// Why no existing test proves it: no other test reads what the archive says about its own bound.
#[test]
fn an_archive_that_stops_at_its_move_limit_or_budget_says_so() {
    let f = Fixture::new();
    let now = std::time::SystemTime::now();
    receipts_aged(&f, now, 7, &["remote-1-7-0", "remote-1-7-1"]);
    let pass = |bound: wal::PassBound| {
        fgos_git::incidents::compact_git_journal(&f.temp.join("state"), &f.main, now, false, &bound)
            .unwrap()
            .archived
    };
    let out_of_time = pass(wal::PassBound {
        ledger_budget: Some(std::time::Duration::ZERO),
        ..wal::PassBound::UNBOUNDED
    });
    assert_eq!((out_of_time.moved, out_of_time.stopped_at_bound), (0, true));
    let first = pass(wal::PassBound {
        max_ledger_moves: 1,
        ..wal::PassBound::UNBOUNDED
    });
    assert_eq!((first.moved, first.stopped_at_bound), (1, true));
    let rest = pass(wal::PassBound::UNBOUNDED);
    assert_eq!((rest.moved, rest.stopped_at_bound), (1, false));
}

#[test]
fn the_journal_counts_a_damaged_ledger_entry_without_opening_it_and_the_full_status_reports_it() {
    let f = Fixture::new();
    finished_land_as(&f, "kept-a", WRITER);
    let ledger = f.repo.common_dir().join("fgos/git/compacted");
    fs::create_dir_all(&ledger).unwrap();
    fs::write(ledger.join("damaged"), b"not a receipt").unwrap();
    let counts = fgos_git::incidents::journal_counts(&f.repo).unwrap();
    assert_eq!(counts.ledger_entries, 1);
    assert_eq!(counts.ledger_bytes, Some(13));
    assert!(counts.errors.is_empty(), "{:?}", counts.errors);
    let full = fgos_git::incidents::journal_facts(&f.repo).unwrap();
    assert_eq!(full.errors.len(), 1, "{:?}", full.errors);
}
