#![cfg(target_os = "linux")]
//! A pending Git operation's writer is told apart from a dead one by the
//! per-operation `git-operation` lock: admission answers `resource-busy`
//! while a live process holds it and `resource-recovery-required` once the
//! kernel has freed it.
include!("support/child.rs");
include!("support/land.rs");
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Stdio};

/// Parks the child inside the operation, after its intent is durable and
/// before the transfer, until the parent closes its stdin.
struct Park;
impl wal::FileSystem for Park {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == "before-remote-transfer" {
            println!("PARKED");
            std::io::stdout().flush()?;
            let mut rest = Vec::new();
            std::io::stdin().read_to_end(&mut rest)?;
        }
        Ok(())
    }
}
fn name(text: &str) -> RefName {
    RefName::parse(text).unwrap()
}
/// A bare `origin` holding trunk, an `ahead` branch one commit past trunk, and
/// a remote-tracking trunk at that commit, as a completed fetch leaves it.
fn remote(f: &Fixture) -> RemoteGrant {
    let bare = f.temp.join("remote.git");
    git(&f.temp, &["init", "-q", "--bare", bare.to_str().unwrap()]);
    git(
        &f.main,
        &["remote", "add", "origin", bare.to_str().unwrap()],
    );
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    git(&f.main, &["checkout", "-qb", "ahead"]);
    fs::write(f.main.join("a"), "ahead\n").unwrap();
    git(&f.main, &["commit", "-qam", "ahead"]);
    let ahead = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    git(
        &f.main,
        &["update-ref", "refs/remotes/origin/trunk", &ahead],
    );
    RemoteGrant {
        name: "origin".into(),
        pinned_url: bare.to_str().unwrap().into(),
    }
}
/// Set on the child to park it inside a fetch instead of a push.
const PARKED_FETCH: &str = "FGOS_TEST_PARKED_FETCH";
fn pushed() -> RefMapping {
    RefMapping {
        source: name("refs/heads/ahead"),
        destination: name("refs/heads/trunk"),
    }
}
fn fetched() -> RefMapping {
    RefMapping {
        source: name("refs/heads/trunk"),
        destination: name("refs/remotes/origin/fetched"),
    }
}
#[test]
#[ignore = "invoked as a child by the liveness test"]
fn parked_child() {
    let f = Fixture::new_in_parent_temp_dir();
    let grant = remote(&f);
    println!("FIXTURE {}", serde_json::json!({ "temp": f.temp }));
    std::io::stdout().flush().unwrap();
    let push = std::env::var_os(PARKED_FETCH).is_none();
    let _ = f.driver.transfer_refs(
        &f.repo,
        vec![],
        &grant,
        &[if push { pushed() } else { fetched() }],
        "fixture",
        if push { "pushing" } else { "fetching" },
        push,
        &Park,
    );
    std::mem::forget(f);
}
#[allow(clippy::zombie_processes)] // the caller kills and waits for the child
fn spawn_parked(fetch: bool) -> (Child, BufReader<std::process::ChildStdout>, PathBuf) {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.envs([("TMPDIR", fgos_process::test_support::temp_dir())]);
    if fetch {
        command.env(PARKED_FETCH, "1");
    }
    let mut c = command
        .args([
            "--exact",
            &child_name("parked_child"),
            "--ignored",
            "--nocapture",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(c.stdout.take().unwrap());
    let mut temp = None;
    loop {
        let mut line = String::new();
        assert!(out.read_line(&mut line).unwrap() > 0, "child exited early");
        if let Some(j) = line.strip_prefix("FIXTURE ") {
            let v: serde_json::Value = serde_json::from_str(j).unwrap();
            temp = Some(PathBuf::from(v["temp"].as_str().unwrap()));
        }
        if line.starts_with("PARKED") {
            return (c, out, temp.unwrap());
        }
    }
}
/// An operation of `writer` from this process beside the child's pending one: a catch-up of trunk beside its
/// push, or the next fetch beside its fetch.
fn second(temp: &Path, writer: &str, fetch: bool) -> std::result::Result<(), OperationError> {
    let main = temp.join("repo");
    let driver = GitDriver::new(&temp.join("state")).unwrap();
    let repo = match driver.resolve_repo(&main, &main).unwrap() {
        ResolveRepo::Repository(r) => r,
        _ => panic!(),
    };
    if fetch {
        let grant = RemoteGrant {
            name: "origin".into(),
            pinned_url: temp.join("remote.git").to_str().unwrap().into(),
        };
        return driver
            .fetch_refs(&repo, vec![], &grant, &[fetched()], writer, "second")
            .map(|_| ());
    }
    let old = Oid::parse(&git(&main, &["rev-parse", "trunk"]), repo.object_format()).unwrap();
    driver
        .catch_up_main_checkout_settling(
            &repo,
            vec![],
            &name("refs/heads/trunk"),
            &old,
            &name("refs/remotes/origin/trunk"),
            writer,
            "second",
            &wal::OsFileSystem,
            &|_| false,
        )
        .map(|_| ())
}
#[test]
fn a_live_writers_pending_operation_answers_busy_and_a_killed_ones_chain_is_settled_on_meet() {
    // "fixture" is the killed child's own writer: a session's next command keeps its writer id.
    for (writer, fetch) in [("fixture", false), ("fixture", true), ("other", false)] {
        let pending = if fetch { "fetching" } else { "pushing" };
        let (mut child, _out, temp) = spawn_parked(fetch);
        let live =
            second(&temp, writer, fetch).expect_err("nothing is admitted beside a live writer");
        assert_eq!(
            (live.code, live.cause.as_str(), live.retryable),
            (ResultCode::Busy, "resource-busy", true),
            "{writer} {pending}: {live:?}"
        );
        assert_eq!(live.operation_id.as_deref(), Some(pending));
        let driver = GitDriver::new(&temp.join("state")).unwrap();
        let main = temp.join("repo");
        let repo = match driver.resolve_repo(&main, &main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        let settled = || {
            let wal = wal::Wal::open(&repo).unwrap();
            wal.inspect(pending).unwrap().outcome().is_some()
        };
        assert!(!settled(), "the live writer's chain is not settled");
        child.kill().unwrap();
        child.wait().unwrap();
        // The killed writer's chain is settled by the operation that meets it, which goes through.
        second(&temp, writer, fetch).unwrap_or_else(|e| {
            panic!("{writer} beside a killed writer's pending {pending}: {e:?}")
        });
        assert!(settled(), "the killed writer's chain has an outcome");
        fs::remove_dir_all(&temp).unwrap();
    }
}
/// A compaction caller with no candidate ref and an always-valid borrow.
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
fn the_operation_lock_is_released_once_the_operation_has_finished() {
    let f = Fixture::new();
    let mut s = f
        .driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            "finished",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    let e = evidence(&s);
    f.driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .unwrap();
    drop(s);
    let common = fs::canonicalize(f.main.join(".git")).unwrap();
    let wal = wal::Wal::open_existing(&common, wal::OsFileSystem).unwrap();
    assert!(!wal.operation_live("finished"));
    let lock = common.join("fgos/git/locks/op--finished.lock");
    assert!(
        lock.exists(),
        "the lock file outlives the outcome until compaction"
    );
    wal.compact(
        &wal.inspect("finished").unwrap(),
        &NoCandidate,
        &NoCandidate,
    )
    .unwrap();
    assert!(!lock.exists(), "compaction removes the operation lock file");
    assert!(!wal.operation_live("finished"));
}
