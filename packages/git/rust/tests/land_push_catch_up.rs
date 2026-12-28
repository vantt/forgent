// Linux only: its Git children run through a borrowed lock, which on Windows needs a helper executable that a library test harness is not; the Windows proof of this port runs from apps/fgos/tests/windows_git_custody.rs.
#![cfg(target_os = "linux")]
//! Land push from inside a live session, and the main-checkout catch-up door.
include!("support/land.rs");

fn name(text: &str) -> RefName {
    RefName::parse(text).unwrap()
}
fn oid(f: &Fixture, text: &str) -> Oid {
    Oid::parse(text, f.repo.object_format()).unwrap()
}
/// A bare remote named `origin` that already holds trunk, plus the grant for it.
fn remote(f: &Fixture) -> (RemoteGrant, PathBuf) {
    let bare = f.temp.join("remote.git");
    git(&f.temp, &["init", "-q", "--bare", bare.to_str().unwrap()]);
    git(
        &f.main,
        &["remote", "add", "origin", bare.to_str().unwrap()],
    );
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    (
        RemoteGrant {
            name: "origin".into(),
            pinned_url: bare.to_str().unwrap().into(),
        },
        bare,
    )
}
fn prepare(f: &Fixture, id: &str) -> LandSession {
    f.driver
        .prepare_land(
            &f.repo,
            vec![],
            &f.request,
            "fixture",
            id,
            &wal::OsFileSystem,
            0,
        )
        .unwrap()
}
fn push(f: &Fixture, s: &LandSession, grant: &RemoteGrant) -> Result<Receipt> {
    f.driver.push_land_candidate(
        &f.repo,
        s,
        grant,
        &name("refs/heads/trunk"),
        "fixture",
        &wal::OsFileSystem,
    )
}
/// A commit on top of trunk touching `file`, left on its own branch; trunk is unchanged.
fn commit_ahead(f: &Fixture, branch: &str, file: &str) -> String {
    git(&f.main, &["checkout", "-qb", branch]);
    fs::write(f.main.join(file), format!("{branch}\n")).unwrap();
    git(&f.main, &["commit", "-qam", branch]);
    let tip = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    tip
}
/// A tracked store file on trunk, so an incoming commit can change it; answers trunk's new tip.
fn track_store_file(f: &Fixture, body: &str) -> String {
    fs::create_dir_all(f.main.join(".fgos")).unwrap();
    fs::write(f.main.join(".fgos/config.yaml"), body).unwrap();
    git(&f.main, &["add", "--force", ".fgos/config.yaml"]);
    git(&f.main, &["commit", "-qm", "tracked store"]);
    git(&f.main, &["rev-parse", "HEAD"])
}
fn catch_up(f: &Fixture, old: &str, id: &str) -> Result<Receipt> {
    catch_up_with(f, old, id, &wal::OsFileSystem)
}
fn catch_up_with<F: wal::FileSystem>(
    f: &Fixture,
    old: &str,
    id: &str,
    filesystem: &F,
) -> Result<Receipt> {
    f.driver.catch_up_main_checkout_settling(
        &f.repo,
        vec![],
        &name("refs/heads/trunk"),
        &oid(f, old),
        &name("refs/remotes/origin/trunk"),
        "fixture",
        id,
        filesystem,
        &|_| false, // never proves a writer dead
    )
}
/// Fails the door at one named production boundary, as a crash there would leave it.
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
fn recover(f: &Fixture) -> serde_json::Value {
    serde_json::to_value(
        fgos_git::incidents::recover_git_operations(
            &f.temp.join("state"),
            &f.main,
            &|_| "fixture".to_owned(),
            &|_| false,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn land_pushes_its_candidate_while_alive_then_publishes() {
    let f = Fixture::new();
    let (grant, bare) = remote(&f);
    let mut s = prepare(&f, "push-then-publish");
    let candidate = s.candidate().unwrap().candidate.clone();
    let receipt = push(&f, &s, &grant).unwrap();
    assert!(matches!(receipt.remote, Remote::Acknowledged));
    assert_eq!(git(&bare, &["rev-parse", "refs/heads/trunk"]), candidate);
    assert_eq!(
        git(&f.main, &["branch", "--list", "fgos-land-push-*"]),
        "",
        "the push branch does not outlive the push"
    );
    assert_eq!(
        git(&f.main, &["rev-parse", "HEAD"]),
        f.request.target,
        "the push alone publishes nothing locally"
    );
    let e = evidence(&s);
    f.driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
        .unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), candidate);
    assert_eq!(git(&bare, &["rev-parse", "refs/heads/trunk"]), candidate);
}

#[test]
fn a_push_branch_moved_before_the_transfer_is_refused_and_nothing_is_sent() {
    let f = Fixture::new();
    let (grant, bare) = remote(&f);
    let s = prepare(&f, "moved-source");
    let before = git(&bare, &["rev-parse", "refs/heads/trunk"]);
    /// Another writer moves the push branch after it was created, before the transfer reads it.
    struct Swap(PathBuf, String);
    impl wal::FileSystem for Swap {
        fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
            if step == "land-push-source" {
                git(
                    &self.0,
                    &[
                        "update-ref",
                        "refs/heads/fgos-land-push-moved-source",
                        &self.1,
                    ],
                );
            }
            Ok(())
        }
    }
    let swap = Swap(f.main.clone(), f.request.source.clone());
    let error = f
        .driver
        .push_land_candidate(
            &f.repo,
            &s,
            &grant,
            &name("refs/heads/trunk"),
            "fixture",
            &swap,
        )
        .unwrap_err();
    assert_eq!(error.cause, "land-push-source-moved");
    assert_eq!(
        git(&bare, &["rev-parse", "refs/heads/trunk"]),
        before,
        "the replacement commit is never sent"
    );
    drop(s);
}

#[test]
fn another_push_to_the_land_destination_stays_refused() {
    let f = Fixture::new();
    let (grant, bare) = remote(&f);
    let s = prepare(&f, "other-push");
    let before = git(&bare, &["rev-parse", "refs/heads/trunk"]);
    let error = f
        .driver
        .push_refs(
            &f.repo,
            vec![],
            &grant,
            &[RefMapping {
                source: name("refs/heads/source"),
                destination: name("refs/heads/trunk"),
            }],
            "fixture",
            "plain-push",
        )
        .unwrap_err();
    assert_eq!(error.cause, "resource-recovery-required");
    assert_eq!(git(&bare, &["rev-parse", "refs/heads/trunk"]), before);
    drop(s);
}

#[test]
fn push_with_a_fgos_source_outside_a_land_stays_refused() {
    let f = Fixture::new();
    let (grant, bare) = remote(&f);
    let before = git(&bare, &["rev-parse", "refs/heads/trunk"]);
    git(
        &f.main,
        &[
            "update-ref",
            "refs/fgos/git-operations/loose/candidate",
            &f.request.source,
        ],
    );
    let error = f
        .driver
        .push_refs(
            &f.repo,
            vec![],
            &grant,
            &[RefMapping {
                source: name("refs/fgos/git-operations/loose/candidate"),
                destination: name("refs/heads/trunk"),
            }],
            "fixture",
            "fgos-source",
        )
        .unwrap_err();
    assert_eq!(error.cause, "invalid-remote-mappings");
    assert_eq!(git(&bare, &["rev-parse", "refs/heads/trunk"]), before);
}

#[test]
fn remote_moved_rejects_the_push_publishes_nothing_and_the_session_drops() {
    let f = Fixture::new();
    let (grant, bare) = remote(&f);
    let s = prepare(&f, "remote-moved");
    // Someone else advances the remote trunk after the candidate was built.
    let other = f.temp.join("other");
    git(
        &f.temp,
        &[
            "clone",
            "-q",
            "-b",
            "trunk",
            bare.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    git(&other, &["config", "user.name", "Other"]);
    git(&other, &["config", "user.email", "other@example.invalid"]);
    fs::write(other.join("d"), "moved\n").unwrap();
    git(&other, &["commit", "-qam", "moved"]);
    git(&other, &["push", "-q", "origin", "HEAD:refs/heads/trunk"]);
    let moved = git(&bare, &["rev-parse", "refs/heads/trunk"]);
    let receipt = push(&f, &s, &grant).unwrap();
    assert!(matches!(receipt.remote, Remote::Rejected));
    assert_eq!(git(&bare, &["rev-parse", "refs/heads/trunk"]), moved);
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
    drop(s);
    // Nothing is stuck: a later session on the same destination prepares normally.
    let again = prepare(&f, "after-moved");
    assert!(again.candidate().is_some());
}

#[test]
fn catch_up_fast_forwards_a_clean_behind_main_checkout() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    let receipt = catch_up(&f, &f.request.target, "catch-up").unwrap();
    assert!(matches!(receipt.checkout, Checkout::Reconciled));
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), tip);
    assert_eq!(fs::read_to_string(f.main.join("c")).unwrap(), "ahead\n");
    assert_eq!(
        git(&f.main, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
}

#[test]
fn catch_up_answers_busy_while_the_main_checkout_is_held() {
    use fgos_holder_lock::{LockScope, Wait};
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    let mut holder = LockScope::seeded(vec![]).unwrap();
    let params = std::collections::BTreeMap::from([(
        "fgosDir".to_string(),
        f.main.join(".fgos").to_string_lossy().into_owned(),
    )]);
    holder
        .acquire("main-checkout", &params, Wait::Ms(0))
        .unwrap();
    let busy = catch_up(&f, &f.request.target, "held").unwrap_err();
    assert_eq!(busy.cause, "main-checkout-busy");
    assert!(busy.retryable, "a held main checkout is retryable");
    drop(holder);
    catch_up(&f, &f.request.target, "released").unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
}

#[test]
fn catch_up_refuses_a_non_fast_forward_move() {
    let f = Fixture::new();
    // Trunk and the tracking tip diverge from the same base.
    fs::write(f.main.join("d"), "local\n").unwrap();
    git(&f.main, &["commit", "-qam", "local"]);
    let local = git(&f.main, &["rev-parse", "HEAD"]);
    git(
        &f.main,
        &["update-ref", "refs/remotes/origin/trunk", &f.request.source],
    );
    let error = catch_up(&f, &local, "non-ff").unwrap_err();
    assert_eq!(error.cause, "not-fast-forward");
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), local);
}

/// The Git children one catch-up of `f`'s main checkout to `tip` starts, counted by a wrapper its driver runs as
/// Git, with the catch-up's receipt. Each child's arguments are one line of `spawns.log`.
fn catch_up_spawns(f: &Fixture, tip: &str) -> (usize, Receipt) {
    use std::os::unix::fs::PermissionsExt;
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", tip]);
    let real = std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .map(|d| Path::new(d).join("git"))
        .find(|c| c.is_file())
        .expect("git on PATH");
    let log = f.temp.join("spawns.log");
    let wrapper = f.temp.join("counting-git");
    fgos_process::test_support::install_script(
        &wrapper,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            real.display()
        )
        .as_bytes(),
    );
    let state = f.temp.join("counting-state");
    fs::create_dir(&state).unwrap();
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
    let driver = GitDriver::new(&state)
        .unwrap()
        .with_git_program(&wrapper)
        .unwrap();
    let ResolveRepo::Repository(repo) = driver.resolve_repo(&f.main, &f.main).unwrap() else {
        panic!("not a repository")
    };
    let _ = fs::remove_file(&log);
    let receipt = driver
        .catch_up_main_checkout_settling(
            &repo,
            vec![],
            &name("refs/heads/trunk"),
            &oid(f, &f.request.target),
            &name("refs/remotes/origin/trunk"),
            "fixture",
            "counted",
            &wal::OsFileSystem,
            &|_| false,
        )
        .unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), *tip);
    let spawned = fs::read_to_string(&log).unwrap_or_default().lines().count();
    (spawned, receipt)
}

// No other test counts what a catch-up spawns: its cost follows the move, not the linked worktrees (each listing is
// one `worktree list`, none resolves or reads a worktree's HEAD with its own child) nor the untracked tree (the
// overlap reads the status of the move's paths only).
#[test]
fn catch_up_starts_as_many_git_children_beside_linked_worktrees_and_untracked_files_as_without() {
    let lone = Fixture::new();
    let lone_tip = commit_ahead(&lone, "ahead", "c");
    let busy = Fixture::new();
    let busy_tip = commit_ahead(&busy, "ahead", "c");
    for i in 0..6 {
        let tree = busy.temp.join(format!("linked-{i}"));
        git(
            &busy.main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                &format!("linked-{i}"),
                tree.to_str().unwrap(),
            ],
        );
    }
    fs::create_dir(busy.main.join("scratch")).unwrap();
    for i in 0..300 {
        fs::write(busy.main.join(format!("scratch/u{i}")), "untracked\n").unwrap();
    }
    // A tracked edit outside the move: allowed, and the receipt says the checkout kept unrelated dirt.
    fs::write(busy.main.join("d"), "local edit outside the move\n").unwrap();
    let (alone, receipt) = catch_up_spawns(&lone, &lone_tip);
    assert!(matches!(receipt.checkout, Checkout::Reconciled));
    let (beside, receipt) = catch_up_spawns(&busy, &busy_tip);
    assert!(matches!(receipt.checkout, Checkout::Pending));
    assert_eq!(
        beside, alone,
        "six linked worktrees and 300 untracked files start no Git child of their own"
    );
    // Neither catch-up overlaps a dirty path, so neither judges file content or writes index entries itself.
    for f in [&lone, &busy] {
        let calls = fs::read_to_string(f.temp.join("spawns.log")).unwrap();
        for call in ["hash-object", "--index-info"] {
            assert!(!calls.contains(call), "{call}: {calls}");
        }
    }
    assert_eq!(
        fs::read_to_string(busy.main.join("d")).unwrap(),
        "local edit outside the move\n"
    );
}

#[test]
fn catch_up_refuses_a_dirty_path_the_move_changes() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    fs::write(f.main.join("c"), "local edit\n").unwrap();
    let error = catch_up(&f, &f.request.target, "dirty").unwrap_err();
    assert_eq!(error.cause, "main-checkout-dirty-overlap");
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
    assert_eq!(
        fs::read_to_string(f.main.join("c")).unwrap(),
        "local edit\n"
    );
    // An untracked file where the move needs a directory stands in its way: refused, naming it.
    git(&f.main, &["checkout", "-q", "--", "c"]);
    git(&f.main, &["checkout", "-qb", "nested"]);
    fs::create_dir(f.main.join("e")).unwrap();
    fs::write(f.main.join("e/f"), "nested\n").unwrap();
    git(&f.main, &["add", "e/f"]);
    git(&f.main, &["commit", "-qm", "nested"]);
    let nested = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    git(
        &f.main,
        &["update-ref", "refs/remotes/origin/trunk", &nested],
    );
    fs::write(f.main.join("e"), "untracked\n").unwrap();
    let error = catch_up(&f, &f.request.target, "in-the-way").unwrap_err();
    assert_eq!(error.cause, "main-checkout-dirty-overlap");
    assert!(
        format!("{error:?}").contains("dirty path e is written"),
        "{error:?}"
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
}

fn put(f: &Fixture, path: &str, bytes: &str, executable: bool) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(f.main.join(path), bytes).unwrap();
    let mode = if executable { 0o755 } else { 0o644 };
    fs::set_permissions(f.main.join(path), fs::Permissions::from_mode(mode)).unwrap();
}
fn stage(f: &Fixture, path: &str) {
    git(&f.main, &["--literal-pathspecs", "add", "--", path]);
}
/// Commits `files` (path, bytes, executable) on top of trunk on their own branch; answers that tip.
fn incoming_commit(f: &Fixture, files: &[(&str, &str, bool)]) -> String {
    git(&f.main, &["checkout", "-qb", "incoming"]);
    for (path, bytes, executable) in files {
        put(f, path, bytes, *executable);
        stage(f, path);
    }
    git(&f.main, &["commit", "-qm", "incoming"]);
    let tip = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    tip
}
/// Moves trunk from `base` to `tip` through one of the two doors that move the main checkout.
fn move_trunk(f: &mut Fixture, door: &str, base: &str, tip: &str) -> Result<Receipt> {
    if door == "catch-up" {
        git(&f.main, &["update-ref", "refs/remotes/origin/trunk", tip]);
        return catch_up(f, base, "equal");
    }
    f.request.target = base.to_owned();
    f.request.source = tip.to_owned();
    let mut s = f.driver.prepare_land(
        &f.repo,
        vec![],
        &f.request,
        "fixture",
        "equal",
        &wal::OsFileSystem,
        0,
    )?;
    let e = evidence(&s);
    f.driver
        .publish_land(&f.repo, &mut s, &e, &wal::OsFileSystem, 0)
}

// No existing test moves the main checkout over a dirty path it writes: every other one refuses or has no overlap.
#[test]
fn a_dirty_path_already_at_the_incoming_content_does_not_refuse_the_move() {
    #[derive(Clone, Copy)]
    struct Case {
        name: &'static str,
        /// Committed on trunk before the move, in order.
        base: &'static [(&'static str, &'static str)],
        path: &'static str,
        incoming: &'static str,
        working: &'static str,
        executable: bool,
        staged: bool,
    }
    let plain = Case {
        name: "edited",
        base: &[],
        path: "c",
        incoming: "ahead\n",
        working: "ahead\n",
        executable: false,
        staged: false,
    };
    const CRLF_ATTRIBUTE: &[(&str, &str)] = &[
        (".gitattributes", "*.txt text eol=crlf\n"),
        ("w.txt", "base\n"),
    ];
    let cases = [
        plain,
        Case {
            name: "staged-edit",
            staged: true,
            ..plain
        },
        Case {
            name: "untracked-new",
            path: "new",
            ..plain
        },
        Case {
            name: "staged-new",
            path: "new",
            staged: true,
            ..plain
        },
        Case {
            name: "executable",
            executable: true,
            ..plain
        },
        Case {
            name: "colon-name",
            path: ":colon",
            ..plain
        },
        Case {
            name: "eol-crlf-attribute-lf-file",
            base: CRLF_ATTRIBUTE,
            path: "w.txt",
            ..plain
        },
        Case {
            name: "eol-crlf-attribute-crlf-file",
            base: CRLF_ATTRIBUTE,
            path: "w.txt",
            working: "ahead\r\n",
            ..plain
        },
        Case {
            name: "crlf-blob-under-text-auto",
            base: &[("w.txt", "base\r\n"), (".gitattributes", "* text=auto\n")],
            path: "w.txt",
            incoming: "ahead\r\n",
            working: "ahead\r\n",
            ..plain
        },
    ];
    for case in &cases {
        for door in ["catch-up", "land"] {
            let label = format!("{} through {door}", case.name);
            let mut f = Fixture::new();
            for (path, bytes) in case.base {
                put(&f, path, bytes, false);
                stage(&f, path);
                git(&f.main, &["commit", "-qm", path]);
            }
            let base = git(&f.main, &["rev-parse", "HEAD"]);
            let tip = incoming_commit(&f, &[(case.path, case.incoming, case.executable)]);
            put(&f, case.path, case.working, case.executable);
            if case.staged {
                stage(&f, case.path);
            }
            let receipt =
                move_trunk(&mut f, door, &base, &tip).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            assert!(
                matches!(receipt.checkout, Checkout::Reconciled),
                "{label}: {:?}",
                receipt.checkout
            );
            assert_eq!(
                fs::read_to_string(f.main.join(case.path)).unwrap(),
                case.working,
                "{label}"
            );
            assert_eq!(
                git(
                    &f.main,
                    &[
                        "--literal-pathspecs",
                        "status",
                        "--porcelain",
                        "--",
                        case.path
                    ]
                ),
                "",
                "{label}"
            );
            assert_eq!(
                git(&f.main, &["diff", "--cached", "--name-only", "HEAD"]),
                "",
                "{label}"
            );
            let moved = if door == "land" { "HEAD^2" } else { "HEAD" };
            assert_eq!(git(&f.main, &["rev-parse", moved]), tip, "{label}");
        }
    }
}

// The other refusal tests hold one dirty path; these hold an acceptable one beside it, sorted first, so a check
// that stops at the first hit or accepts too much moves trunk.
#[test]
fn a_dirty_path_that_would_lose_bytes_still_refuses_beside_an_equal_one() {
    for case in [
        "other-content",
        "other-executable-bit",
        "staged-third-version",
        "staged-deletion-file-back",
        "symlink",
    ] {
        for door in ["catch-up", "land"] {
            let label = format!("{case} through {door}");
            let mut f = Fixture::new();
            let base = f.request.target.clone();
            let tip = incoming_commit(&f, &[("a", "ahead\n", false), ("c", "ahead\n", false)]);
            put(&f, "a", "ahead\n", false);
            match case {
                "other-content" => put(&f, "c", "local\n", false),
                "other-executable-bit" => put(&f, "c", "ahead\n", true),
                "staged-third-version" => {
                    put(&f, "c", "third\n", false);
                    stage(&f, "c");
                    put(&f, "c", "ahead\n", false);
                }
                "staged-deletion-file-back" => {
                    git(&f.main, &["rm", "-q", "--cached", "c"]);
                    put(&f, "c", "ahead\n", false);
                }
                _ => {
                    fs::write(f.temp.join("elsewhere"), "ahead\n").unwrap();
                    fs::remove_file(f.main.join("c")).unwrap();
                    std::os::unix::fs::symlink(f.temp.join("elsewhere"), f.main.join("c")).unwrap();
                }
            }
            let index = git(&f.main, &["ls-files", "--stage"]);
            let bytes = fs::read(f.main.join("c")).unwrap();
            let link = fs::read_link(f.main.join("c")).ok();
            let error = move_trunk(&mut f, door, &base, &tip).unwrap_err();
            assert_eq!(error.cause, "main-checkout-dirty-overlap", "{label}");
            assert!(
                format!("{error:?}").contains("dirty path c is written"),
                "{label}: {error:?}"
            );
            assert_eq!(git(&f.main, &["rev-parse", "trunk"]), base, "{label}");
            assert_eq!(git(&f.main, &["ls-files", "--stage"]), index, "{label}");
            assert_eq!(fs::read(f.main.join("c")).unwrap(), bytes, "{label}");
            assert_eq!(fs::read_link(f.main.join("c")).ok(), link, "{label}");
            assert_eq!(
                fs::read_to_string(f.main.join("a")).unwrap(),
                "ahead\n",
                "{label}"
            );
        }
    }
}

// The interrupted catch-up tests below recover a checkout whose files are all old; here two files already hold the
// incoming bytes and the index may already name them.
#[test]
fn an_interrupted_catch_up_with_an_equal_dirty_path_is_settled_by_recovery() {
    for step in ["catch-up-before-read-tree", "catch-up-after-accepted-index"] {
        for edited_after_the_stop in [false, true] {
            let label = format!("{step}, edited={edited_after_the_stop}");
            let f = Fixture::new();
            let base = f.request.target.clone();
            // `c` changed and equal, `m` new and equal, `d` changed, `n` new.
            let tip = incoming_commit(
                &f,
                &[
                    ("c", "ahead c\n", false),
                    ("d", "ahead d\n", false),
                    ("m", "ahead m\n", false),
                    ("n", "ahead n\n", false),
                ],
            );
            put(&f, "c", "ahead c\n", false);
            put(&f, "m", "ahead m\n", false);
            git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
            catch_up_with(&f, &base, "cut", &StopAt(step)).unwrap_err();
            assert_eq!(
                git(&f.main, &["rev-parse", "trunk"]),
                tip,
                "{label}: cut after the swap"
            );
            if edited_after_the_stop {
                put(&f, "c", "edited later\n", false);
            }
            let recovered = recover(&f);
            let read = |p: &str| fs::read_to_string(f.main.join(p)).unwrap();
            // An edit made before the index named the incoming entry leaves `read-tree` to refuse.
            if edited_after_the_stop && step == "catch-up-before-read-tree" {
                assert_eq!(recovered["recovered"], serde_json::json!([]), "{label}");
                assert_eq!(read("c"), "edited later\n", "{label}");
                assert_eq!(read("m"), "ahead m\n", "{label}");
                continue;
            }
            assert_eq!(
                recovered["recovered"],
                serde_json::json!(["cut"]),
                "{label}: {recovered}"
            );
            let c = if edited_after_the_stop {
                "edited later\n"
            } else {
                "ahead c\n"
            };
            assert_eq!(read("c"), c, "{label}");
            assert_eq!(read("m"), "ahead m\n", "{label}");
            assert_eq!(read("d"), "ahead d\n", "{label}");
            assert_eq!(read("n"), "ahead n\n", "{label}");
            assert_eq!(
                git(&f.main, &["diff", "--cached", "--name-only", "HEAD"]),
                "",
                "{label}"
            );
            assert_eq!(
                git(&f.main, &["status", "--porcelain", "--untracked-files=no"]),
                if edited_after_the_stop { "M c" } else { "" },
                "{label}"
            );
        }
    }
}

#[test]
fn catch_up_refuses_a_dirty_tracked_store_path_the_move_changes() {
    let f = Fixture::new();
    // `.fgos/config.yaml` is tracked and upstream changes it (F11).
    let base = track_store_file(&f, "mode: base\n");
    let tip = commit_ahead(&f, "ahead", ".fgos/config.yaml");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    fs::write(f.main.join(".fgos/config.yaml"), "mode: local\n").unwrap();
    let error = catch_up(&f, &base, "dirty-store").unwrap_err();
    assert_eq!(error.cause, "main-checkout-dirty-overlap");
    assert!(
        format!("{error:?}").contains(".fgos/config.yaml"),
        "the refusal names the store path: {error:?}"
    );
    assert_eq!(
        git(&f.main, &["rev-parse", "refs/heads/trunk"]),
        base,
        "main's ref does not move before the refusal"
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), base);
    assert_eq!(
        fs::read_to_string(f.main.join(".fgos/config.yaml")).unwrap(),
        "mode: local\n"
    );
    assert_eq!(
        git(
            &f.main,
            &["status", "--porcelain", "--", ".fgos/config.yaml"]
        ),
        "M .fgos/config.yaml",
        "the local edit is left as it was"
    );
}

#[test]
fn catch_up_lands_over_untracked_store_bytes_beside_a_changed_tracked_store_path() {
    let f = Fixture::new();
    let base = track_store_file(&f, "mode: base\n");
    let tip = commit_ahead(&f, "ahead", ".fgos/config.yaml");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    fs::create_dir_all(f.main.join(".fgos/runtime")).unwrap();
    fs::write(f.main.join(".fgos/runtime/scratch.json"), "{}\n").unwrap();
    let receipt = catch_up(&f, &base, "untracked-store").unwrap();
    assert!(matches!(receipt.checkout, Checkout::Reconciled));
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
    assert_eq!(
        fs::read_to_string(f.main.join(".fgos/config.yaml")).unwrap(),
        "ahead\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join(".fgos/runtime/scratch.json")).unwrap(),
        "{}\n",
        "untracked store bytes ride through untouched"
    );
}

#[test]
fn catch_up_lands_over_a_dirty_tracked_store_path_the_move_leaves_alone() {
    let f = Fixture::new();
    let base = track_store_file(&f, "mode: base\n");
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    fs::write(f.main.join(".fgos/config.yaml"), "mode: local\n").unwrap();
    let receipt = catch_up(&f, &base, "store-untouched").unwrap();
    assert!(
        matches!(receipt.checkout, Checkout::Pending),
        "a tracked store edit counts as dirt like any tracked path"
    );
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
    assert_eq!(fs::read_to_string(f.main.join("c")).unwrap(), "ahead\n");
    assert_eq!(
        fs::read_to_string(f.main.join(".fgos/config.yaml")).unwrap(),
        "mode: local\n"
    );
}

#[test]
fn catch_up_does_not_need_recovery_for_a_staged_tracked_store_edit_the_move_leaves_alone() {
    let f = Fixture::new();
    let base = track_store_file(&f, "mode: base\n");
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    fs::write(f.main.join(".fgos/config.yaml"), "mode: staged\n").unwrap();
    git(&f.main, &["add", "--force", ".fgos/config.yaml"]);
    let receipt = catch_up(&f, &base, "store-staged").unwrap();
    assert!(
        matches!(receipt.checkout, Checkout::Pending),
        "a staged tracked store edit gets what other tracked staged paths get"
    );
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
    assert_eq!(
        fs::read_to_string(f.main.join(".fgos/config.yaml")).unwrap(),
        "mode: staged\n"
    );
}

#[test]
fn catch_up_refuses_a_deleted_tracked_store_path_the_move_changes() {
    let f = Fixture::new();
    let base = track_store_file(&f, "mode: base\n");
    let tip = commit_ahead(&f, "ahead", ".fgos/config.yaml");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    fs::remove_file(f.main.join(".fgos/config.yaml")).unwrap();
    let error = catch_up(&f, &base, "deleted-store").unwrap_err();
    assert_eq!(error.cause, "main-checkout-dirty-overlap");
    assert_eq!(
        git(&f.main, &["rev-parse", "refs/heads/trunk"]),
        base,
        "main's ref does not move before the refusal"
    );
}

#[test]
fn catch_up_refuses_while_a_land_chain_is_active_on_the_ref() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    let s = prepare(&f, "live-land");
    let error = catch_up(&f, &f.request.target, "during-land").unwrap_err();
    assert_eq!(error.cause, "resource-recovery-required");
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
    drop(s);
}

/// A Land of `writer` prepared and then abandoned by a crash: its chain stays pending on trunk.
fn leave_pending_land(f: &Fixture, writer: &str, id: &str) {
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
    drop(session);
}
fn catch_up_proving(
    f: &Fixture,
    old: &str,
    id: &str,
    writer_is_dead: &dyn Fn(&str) -> bool,
) -> Result<Receipt> {
    f.driver.catch_up_main_checkout_settling(
        &f.repo,
        vec![],
        &name("refs/heads/trunk"),
        &oid(f, old),
        &name("refs/remotes/origin/trunk"),
        "fixture",
        id,
        &wal::OsFileSystem,
        writer_is_dead,
    )
}

#[test]
fn catch_up_settles_a_pending_land_of_a_writer_proven_dead_and_lands() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    leave_pending_land(&f, "dead-session", "dead-land");
    let receipt = catch_up_proving(&f, &f.request.target, "after-dead", &|w| {
        w == "dead-session"
    })
    .unwrap();
    assert!(matches!(receipt.checkout, Checkout::Reconciled));
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), tip);
    assert_eq!(fs::read_to_string(f.main.join("c")).unwrap(), "ahead\n");

    // A retry by the same writer meets the chain its own earlier run left when that run died: the chain's
    // recorded process is judged dead, so the catch-up settles it with no Identity proof and no `recover`.
    drop(f);
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    leave_pending_land(&f, "fixture", "own-dead-land");
    set_writer_process(&f, "own-dead-land", |v| {
        v["pid"] = serde_json::json!(NEVER_A_PID)
    });
    let receipt = catch_up_proving(&f, &f.request.target, "after-own-dead", &|_| false).unwrap();
    assert!(matches!(receipt.checkout, Checkout::Reconciled));
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), tip);
    let wal = wal::Wal::open(&f.repo).unwrap();
    assert!(
        wal.inspect("own-dead-land").unwrap().outcome().is_some(),
        "the own dead chain was settled: it has an outcome"
    );
}

#[test]
fn a_merge_slot_lent_for_another_ref_is_not_taken_for_the_destinations_and_the_settle_refuses() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    leave_pending_land(&f, "dead-session", "dead-land");
    git(&f.main, &["branch", "other"]);
    let other = f
        .driver
        .acquire_merge_slot(&f.repo, &name("refs/heads/other"), 0)
        .unwrap();
    // The lent slot guards another ref: the settle needs trunk's own slot, which cannot be taken
    // beside it, so nothing settles and trunk does not move.
    let error = f
        .driver
        .catch_up_main_checkout_settling(
            &f.repo,
            other.lend().unwrap(),
            &name("refs/heads/trunk"),
            &oid(&f, &f.request.target),
            &name("refs/remotes/origin/trunk"),
            "fixture",
            "after-dead-other-slot",
            &wal::OsFileSystem,
            &|w| w == "dead-session",
        )
        .unwrap_err();
    assert_eq!(error.cause, "resource-recovery-required");
    assert_eq!(
        git(&f.main, &["rev-parse", "refs/heads/trunk"]),
        f.request.target
    );
    drop(other);
    // Without the foreign slot the same proof settles the chain under trunk's own slot.
    let receipt = catch_up_proving(&f, &f.request.target, "after-dead", &|w| {
        w == "dead-session"
    })
    .unwrap();
    assert!(matches!(receipt.checkout, Checkout::Reconciled));
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
}

#[test]
fn catch_up_keeps_refusing_a_pending_land_of_a_writer_not_proven_dead() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    leave_pending_land(&f, "live-session", "live-land");
    // Another writer is proven dead, this one is not.
    let error = catch_up_proving(&f, &f.request.target, "during-live", &|w| {
        w == "someone-else"
    })
    .unwrap_err();
    assert_eq!(error.cause, "resource-recovery-required");
    assert_eq!(
        git(&f.main, &["rev-parse", "refs/heads/trunk"]),
        f.request.target
    );
    assert_ne!(
        git(
            &f.main,
            &["for-each-ref", "refs/fgos/git-operations/live-land/"]
        ),
        "",
        "the refused catch-up settled nothing: the chain's pins are still held"
    );

    // The caller's own chain whose recorded process is alive (this test process) is a run of the same
    // writer still going, such as a second checkpoint of the same session: it is not the retry's to settle.
    drop(f);
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    leave_pending_land(&f, "fixture", "own-live-land");
    let error = catch_up_proving(&f, &f.request.target, "beside-own-live", &|_| true).unwrap_err();
    assert_eq!(error.cause, "resource-recovery-required");
    assert_eq!(
        git(&f.main, &["rev-parse", "refs/heads/trunk"]),
        f.request.target
    );
    assert_ne!(
        git(
            &f.main,
            &["for-each-ref", "refs/fgos/git-operations/own-live-land/"]
        ),
        "",
        "the own live chain was not settled: its pins are still held"
    );
}

#[test]
fn catch_up_refuses_a_stale_expected_old() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    // The caller believes trunk is still at the source tip, but it is at the base.
    let error = catch_up(&f, &f.request.source, "stale").unwrap_err();
    assert_eq!(error.cause, "compare-and-swap-stale");
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
}

#[test]
fn catch_up_interrupted_after_its_cas_is_finished_by_the_recovery_door() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    catch_up_with(
        &f,
        &f.request.target,
        "cut",
        &StopAt("catch-up-before-read-tree"),
    )
    .unwrap_err();
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
    assert_eq!(fs::read_to_string(f.main.join("c")).unwrap(), "base\n");
    let recovered = recover(&f);
    assert_eq!(
        recovered["recovered"],
        serde_json::json!(["cut"]),
        "{recovered}"
    );
    assert_eq!(fs::read_to_string(f.main.join("c")).unwrap(), "ahead\n");
    assert_eq!(
        git(&f.main, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
    // The settled chain no longer blocks the ref: the next catch-up moves it on.
    let later = commit_ahead(&f, "later", "d");
    git(
        &f.main,
        &["update-ref", "refs/remotes/origin/trunk", &later],
    );
    catch_up(&f, &tip, "after-cut").unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), later);

    // With no `recover`: the same writer's next catch-up finishes the dead run's tree and goes on.
    drop(f);
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["checkout", "-q", "ahead"]);
    let later = commit_ahead(&f, "later", "d");
    git(&f.main, &["checkout", "-q", "trunk"]);
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    cut_then_dead(&f, "catch-up-before-read-tree", &tip, &later);
    catch_up(&f, &tip, "after-dead-cut").unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), later);
    assert_eq!(fs::read_to_string(f.main.join("c")).unwrap(), "ahead\n");
    assert_eq!(fs::read_to_string(f.main.join("d")).unwrap(), "later\n");
    assert_eq!(
        git(&f.main, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
    let wal = wal::Wal::open(&f.repo).unwrap();
    assert!(wal.inspect("cut").unwrap().outcome().is_some());
}

/// Cuts a catch-up of this writer at `step`, then points the tracking ref at `next_remote`. The next catch-up is
/// refused while the cut chain's recorded process is alive; the record is then rewritten to a dead process.
fn cut_then_dead(f: &Fixture, step: &'static str, next_old: &str, next_remote: &str) {
    catch_up_with(f, &f.request.target, "cut", &StopAt(step)).unwrap_err();
    git(
        &f.main,
        &["update-ref", "refs/remotes/origin/trunk", next_remote],
    );
    let beside = catch_up(f, next_old, "beside-own-live-cut").unwrap_err();
    assert_eq!(beside.cause, "resource-recovery-required");
    let wal = wal::Wal::open(&f.repo).unwrap();
    assert!(wal.inspect("cut").unwrap().outcome().is_none());
    set_writer_process(f, "cut", |v| v["pid"] = serde_json::json!(NEVER_A_PID));
}

#[test]
fn catch_up_interrupted_before_its_cas_settles_as_not_moved_and_a_retry_succeeds() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    catch_up_with(&f, &f.request.target, "cut", &StopAt("catch-up-before-cas")).unwrap_err();
    assert_eq!(recover(&f)["recovered"], serde_json::json!(["cut"]));
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), f.request.target);
    catch_up(&f, &f.request.target, "retry").unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), tip);

    // With no `recover`: the same writer's next catch-up settles the dead run's chain and moves trunk.
    drop(f);
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    cut_then_dead(&f, "catch-up-before-cas", &f.request.target, &tip);
    catch_up(&f, &f.request.target, "after-dead-cut").unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), tip);
    let wal = wal::Wal::open(&f.repo).unwrap();
    assert!(wal.inspect("cut").unwrap().outcome().is_some());
}

#[test]
fn recovery_settles_an_unknown_catch_up_only_when_trunk_already_contains_its_candidate() {
    // Each case leaves a catch-up attempted but unanswered (cut before its CAS), then moves trunk
    // the way another door would, without the chain's knowledge.
    let cut = |f: &Fixture| {
        let tip = commit_ahead(f, "ahead", "c");
        git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
        catch_up_with(f, &f.request.target, "cut", &StopAt("catch-up-before-cas")).unwrap_err();
        tip
    };
    let pin = "refs/fgos/git-operations/cut/candidate";

    // Trunk moved past the candidate: the effect is present, so the chain settles and its pin goes.
    let f = Fixture::new();
    let tip = cut(&f);
    git(&f.main, &["merge", "-q", "--ff-only", &tip]);
    let later = commit_ahead(&f, "later", "d");
    git(&f.main, &["merge", "-q", "--ff-only", &later]);
    let recovered = recover(&f);
    assert_eq!(
        recovered["recovered"],
        serde_json::json!(["cut"]),
        "{recovered}"
    );
    assert_eq!(
        git(&f.main, &["rev-parse", "HEAD"]),
        later,
        "recovery moves nothing"
    );
    assert_eq!(
        git(&f.main, &["for-each-ref", pin]),
        "",
        "the settled chain's pin is released"
    );

    // Trunk diverged: it holds neither the candidate nor its own old tip, so the chain is kept.
    let f = Fixture::new();
    cut(&f);
    git(&f.main, &["checkout", "-q", "--orphan", "elsewhere"]);
    git(
        &f.main,
        &["commit", "-q", "--allow-empty", "-m", "elsewhere"],
    );
    let elsewhere = git(&f.main, &["rev-parse", "HEAD"]);
    git(&f.main, &["checkout", "-q", "-f", "trunk"]);
    git(&f.main, &["update-ref", "refs/heads/trunk", &elsewhere]);
    let kept = recover(&f);
    assert_eq!(kept["recovered"], serde_json::json!([]), "{kept}");
    assert_eq!(kept["kept"][0]["cause"], "ref-effect-unknown", "{kept}");

    // The candidate pin no longer reads: nothing proves which candidate this chain had, so it is kept.
    let f = Fixture::new();
    let tip = cut(&f);
    git(&f.main, &["merge", "-q", "--ff-only", &tip]);
    let later = commit_ahead(&f, "later", "d");
    git(&f.main, &["merge", "-q", "--ff-only", &later]);
    git(&f.main, &["update-ref", "-d", pin]);
    let kept = recover(&f);
    assert_eq!(kept["recovered"], serde_json::json!([]), "{kept}");
    assert_eq!(kept["kept"][0]["cause"], "ref-effect-unknown", "{kept}");
}

/// Moves the remote-tracking ref at one production boundary, as a fetch landing there would.
struct FetchAt {
    step: &'static str,
    main: PathBuf,
    moved_to: String,
}
impl wal::FileSystem for FetchAt {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == self.step {
            git(
                &self.main,
                &["update-ref", "refs/remotes/origin/trunk", &self.moved_to],
            );
        }
        Ok(())
    }
}

#[test]
fn catch_up_ignores_a_remote_tracking_ref_moved_after_the_swap() {
    let f = Fixture::new();
    let tip = commit_ahead(&f, "ahead", "c");
    let newer = commit_ahead(&f, "newer", "d");
    git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
    let fetch = FetchAt {
        step: "catch-up-before-read-tree",
        main: f.main.clone(),
        moved_to: newer.clone(),
    };
    catch_up_with(&f, &f.request.target, "cut", &fetch).unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), tip);
    assert_eq!(
        git(&f.main, &["rev-parse", "refs/remotes/origin/trunk"]),
        newer
    );
}

#[test]
fn recovery_deletes_the_temporary_push_branch_a_crash_after_the_push_left() {
    let f = Fixture::new();
    let (grant, bare) = remote(&f);
    let s = prepare(&f, "cut");
    let err = f
        .driver
        .push_land_candidate(
            &f.repo,
            &s,
            &grant,
            &name("refs/heads/trunk"),
            "fixture",
            &StopAt("land-push-after-transfer"),
        )
        .unwrap_err();
    let _ = (err, bare);
    let temp = "refs/heads/fgos-land-push-cut";
    assert!(!git(&f.main, &["for-each-ref", temp]).is_empty());
    drop(s);
    let recovered = recover(&f);
    assert_eq!(
        recovered["recovered"],
        serde_json::json!(["cut"]),
        "{recovered}"
    );
    assert_eq!(git(&f.main, &["for-each-ref", temp]), "");
}

#[test]
fn recovery_keeps_a_push_branch_that_points_at_another_commit_and_still_settles() {
    let f = Fixture::new();
    let (grant, _bare) = remote(&f);
    let s = prepare(&f, "cut");
    f.driver
        .push_land_candidate(
            &f.repo,
            &s,
            &grant,
            &name("refs/heads/trunk"),
            "fixture",
            &StopAt("land-push-after-transfer"),
        )
        .unwrap_err();
    let temp = "refs/heads/fgos-land-push-cut";
    git(&f.main, &["update-ref", temp, &f.request.target]);
    drop(s);
    let recovered = recover(&f);
    assert_eq!(
        recovered["recovered"],
        serde_json::json!(["cut"]),
        "{recovered}"
    );
    assert_eq!(git(&f.main, &["rev-parse", temp]), f.request.target);
}

/// Moves trunk to `other` at one named boundary, as a concurrent writer would.
struct MoveAt {
    step: &'static str,
    main: PathBuf,
    other: String,
}
impl wal::FileSystem for MoveAt {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == self.step {
            git(&self.main, &["update-ref", "refs/heads/trunk", &self.other]);
        }
        Ok(())
    }
}
/// One unpublished commit of file `a` on trunk: (parent, commit).
fn unpublished(f: &Fixture) -> (String, String) {
    let parent = git(&f.main, &["rev-parse", "HEAD"]);
    fs::write(f.main.join("a"), "written\n").unwrap();
    git(&f.main, &["commit", "-qam", "unpublished"]);
    (parent, git(&f.main, &["rev-parse", "HEAD"]))
}
fn undo_with<F: wal::FileSystem>(
    f: &Fixture,
    commit: &str,
    parent: &str,
    id: &str,
    filesystem: &F,
) -> Result<()> {
    f.driver.undo_unpublished_commit_with(
        &f.repo,
        vec![],
        &name("refs/heads/trunk"),
        &oid(f, commit),
        &oid(f, parent),
        "fixture",
        id,
        filesystem,
    )
}

#[test]
fn an_unpublished_commit_is_undone_with_its_bytes_kept_and_refused_once_the_branch_moved() {
    let f = Fixture::new();
    let (parent, commit) = unpublished(&f);
    // A tip that is not the named commit is refused and touches nothing.
    let refused = undo_with(&f, &parent, &parent, "undo-refused", &wal::OsFileSystem).unwrap_err();
    assert_eq!(refused.cause, "undo-commit-refused: branch-moved");
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), commit);
    undo_with(&f, &commit, &parent, "undo-ok", &wal::OsFileSystem).unwrap();
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), parent);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "written\n");
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
    // The move went through the refs journal and its chain is settled.
    let chain = f.driver.inspect_operation(&f.repo, "undo-ok").unwrap();
    assert_eq!(chain["outcome"]["kind"], "success", "{chain}");
}

#[test]
fn an_undo_whose_branch_is_moved_by_another_writer_before_its_cas_refuses_and_leaves_that_move() {
    let f = Fixture::new();
    let (parent, commit) = unpublished(&f);
    let tree = format!("{commit}^{{tree}}");
    let other = git(
        &f.main,
        &["commit-tree", &tree, "-p", &commit, "-m", "other"],
    );
    let moved = MoveAt {
        step: "undo-before-cas",
        main: f.main.clone(),
        other: other.clone(),
    };
    let refused = undo_with(&f, &commit, &parent, "undo-race", &moved).unwrap_err();
    assert_eq!(refused.cause, "undo-commit-refused: branch-moved");
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/trunk"]), other);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "written\n");
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "");
    let chain = f.driver.inspect_operation(&f.repo, "undo-race").unwrap();
    assert_eq!(chain["outcome"]["kind"], "loss", "{chain}");
}

#[test]
fn recover_keeps_an_undo_pending_when_an_outside_commit_landed_on_the_unpublished_commit() {
    let f = Fixture::new();
    let (parent, commit) = unpublished(&f);
    undo_with(
        &f,
        &commit,
        &parent,
        "undo-outside",
        &StopAt("undo-before-cas"),
    )
    .unwrap_err();
    // The ref never moved; a plain commit then lands on top of the unpublished commit, so the
    // ref contains the undo's parent without the undo ever taking effect.
    fs::write(f.main.join("b"), "outside\n").unwrap();
    git(&f.main, &["add", "b"]);
    git(&f.main, &["commit", "-qm", "outside"]);
    let head = git(&f.main, &["rev-parse", "HEAD"]);
    let recovered = recover(&f);
    assert_eq!(recovered["recovered"], serde_json::json!([]), "{recovered}");
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), head);
    let chain = f.driver.inspect_operation(&f.repo, "undo-outside").unwrap();
    assert!(chain["outcome"].is_null(), "{chain}");
}

#[test]
fn an_undo_that_crashed_after_the_ref_move_is_settled_by_recover_with_the_bytes_kept() {
    let f = Fixture::new();
    let (parent, commit) = unpublished(&f);
    undo_with(
        &f,
        &commit,
        &parent,
        "undo-crash",
        &StopAt("undo-after-cas"),
    )
    .unwrap_err();
    // The branch moved, the index still holds the commit's tree: the path shows as staged.
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), parent);
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M  a");
    let recovered = recover(&f);
    assert_eq!(
        recovered["recovered"],
        serde_json::json!(["undo-crash"]),
        "{recovered}"
    );
    assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), parent);
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "written\n");
}

// The dirty-path proof above covers only what Git status reports; these two hold content it does not.
#[test]
fn catch_up_refuses_to_replace_submodule_or_nested_repository_content() {
    let mut lost = Vec::new();
    for (path, kept) in [("sub", "sub/keep"), ("n", "n/.git/HEAD")] {
        let f = Fixture::new();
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
        let base = git(&f.main, &["rev-parse", "HEAD"]);
        git(&f.main, &["checkout", "-qb", "replacing"]);
        git(&f.main, &["rm", "-rfq", "--cached", "--", path]);
        fs::remove_dir_all(f.main.join(path)).unwrap();
        fs::write(f.main.join(path), "incoming\n").unwrap();
        git(&f.main, &["add", path]);
        git(&f.main, &["commit", "-qm", "replace"]);
        let tip = git(&f.main, &["rev-parse", "HEAD"]);
        git(&f.main, &["checkout", "-q", "trunk"]);
        fs::create_dir_all(f.main.join("sub")).unwrap();
        git(&f.main, &["update-ref", "refs/remotes/origin/trunk", &tip]);
        if path == "sub" {
            fs::write(f.main.join(kept), "precious\n").unwrap();
        } else {
            git(&f.main.join("n"), &["init", "-q"]);
        }
        let Err(error) = catch_up(&f, &base, "replace") else {
            lost.push(format!(
                "{path}: the catch-up went through; {kept} exists: {}",
                f.main.join(kept).exists()
            ));
            continue;
        };
        assert_eq!(error.cause, "main-checkout-dirty-overlap", "{path}");
        let named = if path == "sub" {
            "dirty path sub/keep "
        } else {
            "dirty path n/.git "
        };
        let detail = serde_json::to_string(&error.detail).unwrap();
        assert!(detail.contains(named), "{path}: {detail}");
        assert_eq!(git(&f.main, &["rev-parse", "HEAD"]), base, "{path}");
        assert!(f.main.join(kept).exists(), "{path}");
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}
