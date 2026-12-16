// Linux only: its Git children run through a borrowed lock, which on Windows needs a helper executable that a library test harness is not; the Windows proof of this port runs from apps/fgos/tests/windows_git_custody.rs, and its fixture uses Unix permissions.
#![cfg(target_os = "linux")]
// The tests return the library's by-value LandRefusal (see src/land.rs), so they share its allow.
#![allow(clippy::result_large_err)]
//! The landing use case against a real bare remote and a real clone. The Land port's own refusals
//! are owned by `packages/git/rust/tests/land.rs`; one pass-through proof lives here.
use fgos_git::{GitDriver, RemoteGrant, RepoHandle, ResolveRepo};
use fgos_supervision::land::{
    catch_up, clean_landed_worktree, land, land_with, BacklogPort, BacklogRef, Gate, LandCommand,
    LandConfig, LandHooks, LandOutcome, LandPorts, Regenerate, ShellRunner,
};
use std::fs;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SERIAL: AtomicU64 = AtomicU64::new(0);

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

fn git_ok(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}

struct Env {
    driver: GitDriver,
    repo: RepoHandle,
    grant: RemoteGrant,
    log_dir: PathBuf,
}

impl Env {
    fn open(temp: &Path) -> Self {
        let main = temp.join("repo");
        let driver = GitDriver::new(&temp.join("state"))
            .unwrap()
            .with_git_program(install_git_shim())
            .unwrap();
        let repo = match driver.resolve_repo(&main, &main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!("not a repository"),
        };
        let grant = RemoteGrant {
            name: "origin".into(),
            pinned_url: temp.join("remote.git").to_str().unwrap().into(),
        };
        Self {
            driver,
            repo,
            grant,
            log_dir: temp.join("land-logs"),
        }
    }
}

struct Fixture {
    temp: PathBuf,
    main: PathBuf,
    remote: PathBuf,
    other: PathBuf,
    env: Env,
    ids: AtomicU64,
}

impl Fixture {
    fn new() -> Self {
        use std::os::unix::fs::PermissionsExt;
        let temp = std::env::temp_dir().join(format!(
            "fgos-sup-land-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&temp).unwrap();
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o700)).unwrap();
        let remote = temp.join("remote.git");
        git(
            &temp,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=trunk",
                remote.to_str().unwrap(),
            ],
        );
        let main = temp.join("repo");
        git(
            &temp,
            &[
                "init",
                "-q",
                "--initial-branch=trunk",
                main.to_str().unwrap(),
            ],
        );
        git(&main, &["config", "user.name", "Fixture"]);
        git(&main, &["config", "user.email", "fixture@example.invalid"]);
        for name in ["a", "b", "c", "d", "src.txt", "census.txt"] {
            fs::write(main.join(name), "base\n").unwrap();
        }
        git(&main, &["add", "."]);
        git(&main, &["commit", "-qm", "base"]);
        git(
            &main,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        git(&main, &["push", "-q", "origin", "trunk"]);
        let fence = main.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        fs::create_dir(temp.join("state")).unwrap();
        fs::set_permissions(temp.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
        let other = temp.join("other");
        git(
            &temp,
            &[
                "clone",
                "-q",
                remote.to_str().unwrap(),
                other.to_str().unwrap(),
            ],
        );
        git(&other, &["config", "user.name", "Other"]);
        git(&other, &["config", "user.email", "other@example.invalid"]);
        let env = Env::open(&temp);
        Self {
            temp,
            main,
            remote,
            other,
            env,
            ids: AtomicU64::new(0),
        }
    }

    /// A topic branch with the given file contents, committed in the main checkout, then back on trunk.
    fn topic(&self, name: &str, files: &[(&str, &str)]) {
        git(&self.main, &["checkout", "-qb", name]);
        for (path, text) in files {
            let full = self.main.join(path);
            if let Some(parent) = full.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(&full, text).unwrap();
            git(&self.main, &["add", path]);
        }
        git(&self.main, &["commit", "-qm", name]);
        git(&self.main, &["checkout", "-q", "trunk"]);
    }

    /// Advance the remote trunk from the other clone.
    fn move_remote(&self, file: &str, text: &str) {
        git(&self.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
        fs::write(self.other.join(file), text).unwrap();
        git(&self.other, &["add", "."]);
        git(&self.other, &["commit", "-qm", "moved"]);
        git(&self.other, &["push", "-q", "origin", "trunk"]);
    }

    fn remote_tip(&self) -> String {
        git(&self.remote, &["rev-parse", "refs/heads/trunk"])
    }

    fn local_tip(&self) -> String {
        git(&self.main, &["rev-parse", "refs/heads/trunk"])
    }

    fn catch_up(&self) -> Result<(), fgos_supervision::land::LandRefusal> {
        let next = || format!("up-{}", self.ids.fetch_add(1, Ordering::Relaxed));
        catch_up(&paths(&["a"]), &ports(&self.env, &next, 30_000))
    }

    fn land(
        &self,
        command: &LandCommand,
        config: &LandConfig,
    ) -> Result<fgos_supervision::land::LandOutcome, fgos_supervision::land::LandRefusal> {
        run_land(&self.env, "op", &self.ids, command, config, 30_000)
    }
}

fn ports<'a>(env: &'a Env, next: &'a dyn Fn() -> String, wait_ms: u64) -> LandPorts<'a> {
    LandPorts {
        git: &env.driver,
        repo: &env.repo,
        remote: &env.grant,
        writer: "fixture",
        operation_id: next,
        runner: &ShellRunner,
        writer_is_dead: &|_| false,
        log_dir: &env.log_dir,
        wait_ms,
        // The fixture's one bound: a test that asks for no wait means the merge slot it takes first as well.
        slot_wait_ms: wait_ms,
        backlog_index: None,
        worktree_removal: None,
        load_1m: None,
        capacity: None,
    }
}

fn run_land(
    env: &Env,
    prefix: &str,
    ids: &AtomicU64,
    command: &LandCommand,
    config: &LandConfig,
    wait_ms: u64,
) -> Result<fgos_supervision::land::LandOutcome, fgos_supervision::land::LandRefusal> {
    let next = || format!("{prefix}-{}", ids.fetch_add(1, Ordering::Relaxed));
    land(command, config, &ports(env, &next, wait_ms))
}

/// `run_land` through `land_with`, so a test can inject the clock and read the steps a refused land reached.
fn run_land_with(
    env: &Env,
    ids: &AtomicU64,
    command: &LandCommand,
    config: &LandConfig,
    hooks: LandHooks<'_>,
) -> fgos_supervision::land::LandRun {
    let next = || format!("op-{}", ids.fetch_add(1, Ordering::Relaxed));
    land_with(command, config, &ports(env, &next, 30_000), hooks)
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.temp);
    }
}

fn gate(run: &str) -> Gate {
    Gate {
        run: run.into(),
        when: vec![],
    }
}

fn gate_when(run: &str, when: &[&str]) -> Gate {
    Gate {
        run: run.into(),
        when: when.iter().map(|s| s.to_string()).collect(),
    }
}

fn config(gates: Vec<Gate>) -> LandConfig {
    LandConfig {
        gates,
        regenerate: None,
    }
}

fn branch(name: &str) -> LandCommand {
    LandCommand {
        branch: Some(name.into()),
        target: Some("trunk".into()),
        message: format!("land {name}"),
        ..Default::default()
    }
}

fn paths(names: &[&str]) -> LandCommand {
    LandCommand {
        paths: Some(names.iter().map(|s| s.to_string()).collect()),
        target: Some("trunk".into()),
        message: "land paths".into(),
        ..Default::default()
    }
}

/// A gate script that moves the remote trunk from the other clone: every run, or only the first.
fn mover(f: &Fixture, once: bool) -> String {
    let script = f.temp.join("mover.sh");
    let marker = f.temp.join("moved-once");
    let guard = if once {
        format!("[ -e {m} ] && exit 0; touch {m}; ", m = marker.display())
    } else {
        String::new()
    };
    fs::write(
        &script,
        format!(
            "{guard}cd {o} && git pull -q --ff-only origin trunk && echo $$ > moved-$$ && git add . && git commit -qm moved && git push -q origin trunk\n",
            o = f.other.display()
        ),
    )
    .unwrap();
    format!("sh {}", script.display())
}

#[test]
fn a_clean_merge_lands_pushes_and_local_main_equals_the_remote_tip() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(out.landed_paths, vec!["a".to_string()]);
    assert_eq!(out.retries, 0);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
}

#[test]
fn a_delivered_land_releases_its_candidate_checkout() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let exclude = f.main.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "*.out\n").unwrap();
    f.land(
        &branch("topic"),
        &config(vec![gate("echo built > build.out")]),
    )
    .unwrap();
    let candidates = f.main.join(".fgos/runtime/git-candidates");
    let left = fs::read_dir(&candidates).map(|d| d.count()).unwrap_or(0);
    assert_eq!(left, 0, "a delivered land leaves no candidate checkout");
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

#[test]
fn a_conflicting_census_lands_regenerated() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[("src.txt", "topic-src\n"), ("census.txt", "topic-census\n")],
    );
    f.move_remote("census.txt", "trunk-census\n");
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "cp src.txt census.txt".into(),
            files: vec!["census.txt".into()],
            when: Vec::new(),
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("census.txt")).unwrap(),
        "topic-src\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("src.txt")).unwrap(),
        "topic-src\n"
    );
}

#[test]
fn two_branches_that_change_a_file_under_a_declared_glob_land_one_after_the_other_the_second_regenerated(
) {
    let f = Fixture::new();
    f.topic(
        "one",
        &[("gen/data.txt", "one-gen\n"), ("src-one.txt", "one\n")],
    );
    f.topic(
        "two",
        &[
            ("gen/data.txt", "two-gen\n"),
            ("gen/obsolete.txt", "obsolete\n"),
            ("src-two.txt", "two\n"),
        ],
    );

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "mkdir -p gen && rm -f gen/obsolete.txt && cat src-*.txt > gen/data.txt".into(),
            files: vec!["gen/**".into()],
            when: Vec::new(),
        }),
    };

    let out1 = f.land(&branch("one"), &cfg).unwrap();
    assert_eq!(out1.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("gen/data.txt")).unwrap(),
        "one\n"
    );

    let out2 = f.land(&branch("two"), &cfg).unwrap();
    assert_eq!(out2.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("gen/data.txt")).unwrap(),
        "one\ntwo\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("src-two.txt")).unwrap(),
        "two\n"
    );
    assert!(
        !f.main.join("gen/obsolete.txt").exists(),
        "a tracked glob match the command deletes stays deleted in the landed commit"
    );
    let tree = git(&f.main, &["ls-tree", "-r", "--name-only", &out2.main_sha]);
    assert!(
        !tree.lines().any(|l| l == "gen/obsolete.txt"),
        "deleted file must not exist in landed commit tree"
    );
}

#[test]
fn regeneration_ignores_unrelated_non_utf8_tracked_filename() {
    use std::os::unix::ffi::OsStrExt;
    let f = Fixture::new();
    let non_utf8_name = std::ffi::OsStr::from_bytes(b"unrelated-\xff.txt");
    fs::write(f.other.join(non_utf8_name), "unrelated\n").unwrap();
    let o = Command::new("git")
        .arg("-C")
        .arg(&f.other)
        .arg("add")
        .arg(non_utf8_name)
        .output()
        .unwrap();
    assert!(o.status.success());
    git(&f.other, &["commit", "-qm", "add non-utf8 on trunk"]);
    git(&f.other, &["push", "-q", "origin", "trunk"]);
    git(&f.main, &["pull", "-q", "--ff-only", "origin", "trunk"]);

    f.topic(
        "topic",
        &[("census.txt", "topic-census\n"), ("src.txt", "topic-src\n")],
    );
    f.move_remote("census.txt", "trunk-census\n");

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "cp src.txt census.txt".into(),
            files: vec!["census.txt".into(), "gen/**".into()],
            when: Vec::new(),
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("census.txt")).unwrap(),
        "topic-src\n"
    );
}

#[test]
fn matching_symlink_on_disk_refuses_and_referent_is_untouched() {
    let f = Fixture::new();
    f.move_remote("outside.txt", "original-target\n");
    git(&f.main, &["pull", "-q", "--ff-only", "origin", "trunk"]);

    f.topic(
        "topic",
        &[("census.txt", "topic-census\n"), ("src.txt", "src\n")],
    );
    f.move_remote("census.txt", "trunk-census\n");

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "mkdir -p gen && ln -sf ../outside.txt gen/symlink.txt".into(),
            files: vec!["census.txt".into(), "gen/**".into()],
            when: Vec::new(),
        }),
    };

    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-regenerate-failed");
    assert!(
        refusal.detail.contains("gen/symlink.txt"),
        "must name the offending symlink path: {}",
        refusal.detail
    );
    assert_eq!(
        fs::read_to_string(f.other.join("outside.txt")).unwrap(),
        "original-target\n",
        "referent of the symlink must be untouched"
    );
}

#[test]
fn matching_tracked_symlink_refuses_and_referent_is_untouched() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    f.move_remote("outside.txt", "original-target\n");
    git(&f.main, &["pull", "-q", "--ff-only", "origin", "trunk"]);

    git(&f.main, &["checkout", "-qb", "topic"]);
    fs::create_dir_all(f.main.join("gen")).unwrap();
    symlink("../outside.txt", f.main.join("gen/symlink.txt")).unwrap();
    git(&f.main, &["add", "gen/symlink.txt"]);
    git(&f.main, &["commit", "-qm", "topic with symlink"]);
    git(&f.main, &["checkout", "-q", "trunk"]);

    f.move_remote("src.txt", "trunk-src\n");

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "true".into(),
            files: vec!["gen/**".into()],
            when: Vec::new(),
        }),
    };

    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-regenerate-failed");
    assert!(
        refusal.detail.contains("gen/symlink.txt"),
        "must name the offending symlink path: {}",
        refusal.detail
    );
    assert_eq!(
        fs::read_to_string(f.other.join("outside.txt")).unwrap(),
        "original-target\n",
        "referent must remain untouched"
    );
}

#[test]
fn a_conflict_outside_the_declared_files_refuses_before_any_candidate_is_prepared() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "topic\n")]);
    f.move_remote("a", "trunk\n");
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "echo gen > gen/out.txt".into(),
            files: vec!["gen/**".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(refusal.detail.contains('a'));
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_in_a_reformatted_file_with_different_edits_refuses_without_moving_remote() {
    let f = Fixture::new();
    f.topic("topic", &[("code.rs", "fn  topic_word()  {}\n")]);
    f.move_remote("code.rs", "fn  trunk_word()  {}\n");
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "sed 's/  */ /g' code.rs > code.rs.tmp && mv code.rs.tmp code.rs".into(),
            files: vec!["*.rs".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.starts_with("code.rs:"),
        "must start with the differing conflicted file: {}",
        refusal.detail
    );
    assert!(
        refusal.detail.contains(
            "merge the target into the branch, keep both sides' edits, regenerate, land again"
        ),
        "{}",
        refusal.detail
    );
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_in_a_reformatted_file_alongside_a_generated_file_refuses_naming_only_the_differing_one(
) {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[
            ("code.rs", "fn  topic_word()  {}\n"),
            ("src.txt", "topic-src\n"),
            ("census.txt", "topic-census\n"),
        ],
    );
    f.move_remote("code.rs", "fn  trunk_word()  {}\n");
    f.move_remote("census.txt", "trunk-census\n");
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "sed 's/  */ /g' code.rs > code.rs.tmp && mv code.rs.tmp code.rs && cp src.txt census.txt"
                .into(),
            files: vec!["*.rs".into(), "census.txt".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.starts_with("code.rs:"),
        "must name only the conflicted file whose regenerated bytes differ: {}",
        refusal.detail
    );
    assert!(
        !refusal.detail.contains("census.txt"),
        "settled generated file should not be blamed: {}",
        refusal.detail
    );
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_outside_a_regenerated_block_refuses_without_moving_remote() {
    let f = Fixture::new();
    f.move_remote(
        "doc.md",
        "prose base\n<!-- gen:start -->\nold\n<!-- gen:end -->\n",
    );
    git(&f.main, &["pull", "-q", "--ff-only", "origin", "trunk"]);
    f.topic(
        "topic",
        &[
            ("src.txt", "new-gen\n"),
            (
                "doc.md",
                "prose topic\n<!-- gen:start -->\ntopic-gen\n<!-- gen:end -->\n",
            ),
        ],
    );
    f.move_remote(
        "doc.md",
        "prose trunk\n<!-- gen:start -->\ntrunk-gen\n<!-- gen:end -->\n",
    );
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "awk '/<!-- gen:start -->/{print; system(\"cat src.txt\"); skip=1; next} /<!-- gen:end -->/{skip=0} !skip{print}' doc.md > doc.md.tmp && mv doc.md.tmp doc.md"
                .into(),
            files: vec!["doc.md".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.starts_with("doc.md:"),
        "must name the partly generated file: {}",
        refusal.detail
    );
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_in_a_listed_file_when_regeneration_does_not_run_refuses_at_once() {
    let f = Fixture::new();
    f.topic("topic", &[("doc.md", "topic prose\n")]);
    f.move_remote("doc.md", "trunk prose\n");
    let before = f.remote_tip();
    let ran = f.temp.join("regen-ran");
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: format!("touch {}", ran.display()),
            files: vec!["doc.md".into()],
            when: vec!["src/**".into()],
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.starts_with("doc.md:"),
        "must name the conflicted listed file: {}",
        refusal.detail
    );
    assert!(!ran.exists(), "regeneration command must not run");
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_whose_target_copy_breaks_regeneration_refuses_as_conflict_naming_the_file() {
    let f = Fixture::new();
    f.topic("topic", &[("code.rs", "ok\n")]);
    f.move_remote("code.rs", "BROKEN\n");
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "if grep -q BROKEN code.rs; then echo broken-syntax >&2; exit 1; fi".into(),
            files: vec!["*.rs".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.contains("code.rs"),
        "must name the conflicted file: {}",
        refusal.detail
    );
    assert!(
        refusal.detail.contains("broken-syntax"),
        "must carry the command failure output: {}",
        refusal.detail
    );
    assert!(
        refusal.gate_log.is_some(),
        "must carry the failure log path"
    );
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_whose_two_sides_differ_only_in_formatting_lands_regenerated() {
    let f = Fixture::new();
    f.topic("topic", &[("code.rs", "fn   main()  {}\n")]);
    f.move_remote("code.rs", "fn  main()   {}\n");
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "sed 's/  */ /g' code.rs > code.rs.tmp && mv code.rs.tmp code.rs".into(),
            files: vec!["*.rs".into()],
            when: Vec::new(),
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("code.rs")).unwrap(),
        "fn main() {}\n"
    );
}

#[test]
fn a_formatting_only_conflict_as_the_only_change_under_non_empty_when_lands_regenerated() {
    let f = Fixture::new();
    f.topic("topic", &[("code.rs", "fn   main()  {}\n")]);
    f.move_remote("code.rs", "fn main() {}\n");
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "sed 's/  */ /g' code.rs > code.rs.tmp && mv code.rs.tmp code.rs".into(),
            files: vec!["*.rs".into()],
            when: vec!["*.rs".into()],
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("code.rs")).unwrap(),
        "fn main() {}\n"
    );
}

#[test]
fn a_conflict_whose_branch_copy_breaks_regeneration_refuses_as_conflict_naming_the_file() {
    let f = Fixture::new();
    f.topic("topic", &[("code.rs", "BROKEN\n")]);
    f.move_remote("code.rs", "ok\n");
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "if grep -q BROKEN code.rs; then echo branch-broken >&2; exit 1; fi".into(),
            files: vec!["*.rs".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.contains("code.rs"),
        "must name the conflicted file: {}",
        refusal.detail
    );
    assert!(
        refusal.detail.contains("branch-broken"),
        "must carry the command failure output: {}",
        refusal.detail
    );
    assert!(
        refusal.gate_log.is_some(),
        "must carry the failure log path"
    );
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_where_branch_deleted_a_reformatted_file_refuses() {
    let f = Fixture::new();
    fs::create_dir_all(f.other.join("sub")).unwrap();
    f.move_remote("sub/code.rs", "base\n");
    git(&f.main, &["pull", "-q", "--ff-only", "origin", "trunk"]);
    git(&f.main, &["checkout", "-qb", "topic"]);
    git(&f.main, &["rm", "-q", "sub/code.rs"]);
    git(&f.main, &["commit", "-qm", "delete sub/code.rs"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    f.move_remote("sub/code.rs", "trunk\n");
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "if [ -f sub/code.rs ]; then sed 's/  */ /g' sub/code.rs > sub/code.rs.tmp && mv sub/code.rs.tmp sub/code.rs; fi".into(),
            files: vec!["sub/**".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.starts_with("sub/code.rs:"),
        "{}",
        refusal.detail
    );
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_where_branch_deleted_a_generated_file_lands_regenerated() {
    let f = Fixture::new();
    git(&f.main, &["checkout", "-qb", "topic"]);
    git(&f.main, &["rm", "-q", "census.txt"]);
    fs::write(f.main.join("src.txt"), "rebuilt\n").unwrap();
    git(&f.main, &["add", "src.txt"]);
    git(&f.main, &["commit", "-qm", "delete census"]);
    git(&f.main, &["checkout", "-q", "trunk"]);
    f.move_remote("census.txt", "trunk-census\n");
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "cp src.txt census.txt".into(),
            files: vec!["census.txt".into()],
            when: Vec::new(),
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("census.txt")).unwrap(),
        "rebuilt\n"
    );
}

#[test]
fn a_conflict_where_only_another_regenerated_file_differs_names_all_conflicted_files() {
    let f = Fixture::new();
    f.topic("topic", &[("code.rs", "same\n")]);
    f.move_remote("code.rs", "other\n");
    let before = f.remote_tip();
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "cp code.rs census.txt && echo fixed > code.rs".into(),
            files: vec!["code.rs".into(), "census.txt".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(
        refusal.detail.starts_with("code.rs:"),
        "must name all remaining conflicted files when only another file differs: {}",
        refusal.detail
    );
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_conflict_with_empty_when_recompares_when_trunk_moves() {
    let f = Fixture::new();
    f.topic("topic", &[("code.rs", "fn   main()  {}\n")]);
    f.move_remote("code.rs", "fn  main()   {}\n");
    let count = f.temp.join("regen-count");
    let cfg = LandConfig {
        gates: vec![gate(&mover(&f, true))],
        regenerate: Some(Regenerate {
            run: format!(
                "echo x >> {} && sed 's/  */ /g' code.rs > code.rs.tmp && mv code.rs.tmp code.rs",
                count.display()
            ),
            files: vec!["*.rs".into()],
            when: Vec::new(),
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.retries, 1);
    assert_eq!(
        fs::read_to_string(&count).unwrap().lines().count(),
        4,
        "empty `when` must run both comparison passes on both attempts"
    );
}

#[test]
fn a_conflict_with_non_empty_when_skips_regeneration_when_trunk_moves_outside_when() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[("src.txt", "topic-src\n"), ("code.rs", "fn   main()  {}\n")],
    );
    f.move_remote("code.rs", "fn  main()   {}\n");
    let count = f.temp.join("regen-count");
    let cfg = LandConfig {
        gates: vec![gate_when(&mover(&f, true), &["src.txt"])],
        regenerate: Some(Regenerate {
            run: format!(
                "echo x >> {} && sed 's/  */ /g' code.rs > code.rs.tmp && mv code.rs.tmp code.rs",
                count.display()
            ),
            files: vec!["*.rs".into()],
            when: vec!["src.txt".into()],
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.retries, 1);
    assert_eq!(
        fs::read_to_string(&count).unwrap().lines().count(),
        2,
        "non-empty `when` moved outside `when` and `files` reuses the earlier comparison via Carried"
    );
}

#[test]
fn invalid_regenerate_glob_refuses_naming_entry() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "topic\n")]);
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "true".into(),
            files: vec!["/abs/path".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-regenerate-failed");
    assert!(refusal.detail.contains("/abs/path"));
}

#[test]
fn a_failing_gate_refuses_and_publishes_nothing() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let remote_before = f.remote_tip();
    let local_before = f.local_tip();
    let refusal = f
        .land(
            &branch("topic"),
            &config(vec![gate("echo boom >&2; exit 1")]),
        )
        .unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(refusal.detail.contains("boom"));
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(f.local_tip(), local_before);
}

#[test]
fn a_red_check_gate_stops_the_gates_after_it_and_names_its_repair_without_check() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let marker = f.temp.join("expensive-gate-ran");
    let red = "sh -c 'echo needs formatting >&2; exit 1' --check";
    let cfg = config(vec![
        gate(red),
        gate(&format!("touch {}", marker.display())),
    ]);
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(refusal.detail.contains(red));
    assert!(refusal
        .detail
        .contains("\nrepair: sh -c 'echo needs formatting >&2; exit 1'"));
    assert!(!refusal
        .detail
        .contains("repair: sh -c 'echo needs formatting >&2; exit 1' --check"));
    assert!(!marker.exists(), "the expensive gate ran after a red one");

    // A red gate without a `--check` token names no repair.
    f.topic("topic2", &[("b", "incoming\n")]);
    let plain = config(vec![gate("echo boom >&2; exit 1")]);
    let refusal = f.land(&branch("topic2"), &plain).unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(!refusal.detail.contains("repair:"));
}

#[test]
fn a_failing_gate_names_its_failing_test_keeps_the_full_log_and_settles_its_own_operation() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let refs_before = git(&f.main, &["for-each-ref"]);
    let noisy = "i=0; while [ $i -lt 400 ]; do echo \"   Compiling crate$i v0.1.0\" >&2; i=$((i+1)); done; \
                 echo 'not ok 7 - the pin survives'; echo '    Finished dev profile' >&2; exit 1";
    let refusal = f
        .land(&branch("topic"), &config(vec![gate(noisy)]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(refusal.detail.contains("not ok 7 - the pin survives"));
    assert!(!refusal.detail.contains("Compiling crate10 "));
    let log = refusal.gate_log.clone().expect("gate log named");
    assert!(refusal.detail.contains(log.to_str().unwrap()));
    let full = fs::read_to_string(&log).unwrap();
    assert!(full.contains("Compiling crate0 ") && full.contains("not ok 7"));
    assert_eq!(git(&f.main, &["for-each-ref"]), refs_before);
    // Nothing is left pending: a fixed branch lands at once, with no recover.
    let fixed = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(fixed.main_sha, f.remote_tip());
}

#[test]
fn a_failing_gate_that_leaves_ignored_bytes_names_the_gate_first_and_leaves_no_candidate() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let exclude = f.main.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "*.out\n").unwrap();
    let refusal = f
        .land(
            &branch("topic"),
            &config(vec![gate("echo junk > build.out; echo boom >&2; exit 1")]),
        )
        .unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(refusal.detail.starts_with("echo junk"));
    assert!(refusal.detail.contains("boom"));
    assert_eq!(refusal.cleanup_note, None);
    let candidates = f.main.join(".fgos/runtime/git-candidates");
    let left = fs::read_dir(&candidates).map(|d| d.count()).unwrap_or(0);
    assert_eq!(
        left, 0,
        "the candidate checkout is removed with its ignored bytes"
    );
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

fn pins(f: &Fixture) -> String {
    git(&f.main, &["for-each-ref", "refs/fgos/git-operations"])
}

#[test]
fn a_push_that_cannot_reach_the_remote_is_not_settled_and_names_the_recovery_verb() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let away = f.temp.join("remote-away.git");
    let hide = format!("mv {} {}", f.remote.display(), away.display());
    let refusal = f
        .land(&branch("topic"), &config(vec![gate(&hide)]))
        .unwrap_err();
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
}

#[test]
fn a_publish_that_fails_after_the_push_is_not_settled_and_names_the_recovery_verb() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    // A file the land writes in the main checkout is edited right after the push reached the remote:
    // publish refuses the dirty overlap with the remote already holding the candidate. (A gate runs
    // before the slotted prepare, which would refuse the same edit before any push.)
    lose_push_answer(&f, "after");
    after_push(
        &f,
        &format!("echo local > {}\n", f.main.join("a").display()),
    );
    let refusal = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap_err();
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert!(
        !refusal.retryable,
        "a refusal after the push is recovery, not busy"
    );
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
}

#[test]
fn a_rejected_push_settles_the_operation_and_a_second_land_works() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let refusal = f
        .land(&branch("topic"), &config(vec![gate(&mover(&f, false))]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert_eq!(pins(&f), "", "every rejected attempt was settled");
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn the_remote_moving_once_between_prepare_and_push_lands_on_the_second_try() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let out = f
        .land(&branch("topic"), &config(vec![gate(&mover(&f, true))]))
        .unwrap();
    assert_eq!(out.retries, 1);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
}

#[test]
fn two_land_candidates_gating_at_once_never_hold_the_same_target_slot_and_build_after_taking_it() {
    // Owns: concurrent candidates never share build output. Two lands gating at once hold different slots of the
    // land target pool, a third waits (`target-wait`) and proceeds once one frees, every candidate checkout is made
    // only after its attempt took its slot, and a caller that names its own target keeps it.
    let f = Fixture::new();
    f.topic("first", &[("a", "one\n")]);
    f.topic("second", &[("b", "two\n")]);
    f.topic("third", &[("c", "three\n")]);
    // The runner decides the caller's environment, so the proof does not depend on the machine running it.
    struct CallerTarget(Option<&'static str>);
    impl fgos_supervision::land::CommandRunner for CallerTarget {
        fn run(&self, cwd: &Path, command: &str, output: &File) -> std::io::Result<bool> {
            let mut shell = Command::new("sh");
            match self.0 {
                Some(own) => shell.env("CARGO_TARGET_DIR", own),
                None => shell.env_remove("CARGO_TARGET_DIR"),
            };
            Ok(shell
                .arg("-c")
                .arg(command)
                .current_dir(cwd)
                .stdout(output.try_clone()?)
                .stderr(output.try_clone()?)
                .status()?
                .success())
        }
    }
    // Each land's gate prints its target, says it started, then waits until the test releases that land's gate, so
    // the lands publish one at a time and never fetch at once.
    let land_printing_target = |topic: &str, caller: CallerTarget| {
        let seen = f.temp.join(format!("target-{topic}"));
        let started = f.temp.join(format!("started-{topic}"));
        let release = f.temp.join(format!("release-{topic}"));
        let config = config(vec![gate(&format!(
            "printf %s \"$CARGO_TARGET_DIR\" > {seen}; touch {started}; \
             while [ ! -e {release} ]; do sleep 0.05; done",
            seen = seen.display(),
            started = started.display(),
            release = release.display()
        ))]);
        let phases = std::cell::RefCell::new(Vec::<String>::new());
        let waiting = f.temp.join(format!("waiting-{topic}"));
        let progress = |phase: &str, _: Option<&str>, _: u32| {
            if phase == "target-wait" {
                let _ = fs::write(&waiting, "");
            }
            phases.borrow_mut().push(phase.to_owned());
        };
        let next = || format!("{topic}-{}", f.ids.fetch_add(1, Ordering::Relaxed));
        let ports = LandPorts {
            runner: &caller,
            ..ports(&f.env, &next, 30_000)
        };
        let run = land_with(
            &branch(topic),
            &config,
            &ports,
            LandHooks {
                progress: Some(&progress),
                now: None,
            },
        );
        run.result.unwrap();
        (fs::read_to_string(&seen).unwrap(), phases.into_inner())
    };
    let open = |topic: &str| fs::write(f.temp.join(format!("release-{topic}")), "").unwrap();
    /// Opens every gate even when an assertion fails, so a failed test ends instead of hanging.
    struct Release<'a>(&'a Path);
    impl Drop for Release<'_> {
        fn drop(&mut self) {
            for topic in ["first", "second", "third"] {
                let _ = fs::write(self.0.join(format!("release-{topic}")), "");
            }
        }
    }
    let (first, second, third) = std::thread::scope(|s| {
        let opener = Release(&f.temp);
        let first = s.spawn(|| land_printing_target("first", CallerTarget(None)));
        wait_for(&f.temp.join("started-first"), || first.is_finished());
        let second = s.spawn(|| land_printing_target("second", CallerTarget(None)));
        wait_for(&f.temp.join("started-second"), || second.is_finished());
        let third = s.spawn(|| land_printing_target("third", CallerTarget(None)));
        assert!(
            wait_for(&f.temp.join("waiting-third"), || third.is_finished()),
            "a third land waits while both slots are held"
        );
        assert!(
            !f.temp.join("started-third").exists(),
            "the waiting land gated before a slot freed"
        );
        // The first land's gate ends: its slot frees and the waiting land gates in it.
        open("first");
        let first = first.join().unwrap();
        wait_for(&f.temp.join("started-third"), || third.is_finished());
        open("second");
        let second = second.join().unwrap();
        open("third");
        let third = third.join().unwrap();
        drop(opener);
        (first, second, third)
    });
    let pool = fs::canonicalize(&f.main)
        .unwrap()
        .join(fgos_git::LAND_CARGO_TARGET)
        .join("pool");
    assert_ne!(
        first.0, second.0,
        "two candidates gating at once share one cargo target"
    );
    for (target, _) in [&first, &second, &third] {
        assert!(
            Path::new(target).starts_with(&pool),
            "{target} is outside the target pool"
        );
    }
    assert_eq!(
        fs::read_to_string(
            f.main
                .join(fgos_git::LAND_CARGO_TARGET)
                .join("CACHEDIR.TAG")
        )
        .unwrap(),
        fgos_git::CACHEDIR_TAG_SIGNATURE,
        "taking a pool slot tags the land target root so trim covers branch-first projects"
    );
    assert!(
        third.0 == first.0 || third.0 == second.0,
        "the pool has two slots: {} is a third",
        third.0
    );
    for (_, phases) in [&first, &second, &third] {
        // Every attempt starts at `sync` and holds its slot before it makes its candidate checkout.
        let mut held = false;
        for phase in phases {
            match phase.as_str() {
                "sync" => held = false,
                "target-held" => held = true,
                "candidate" => assert!(held, "a candidate was made before its slot: {phases:?}"),
                _ => {}
            }
        }
    }
    let wait_at = third.1.iter().position(|p| p == "target-wait").unwrap();
    let held_at = third.1.iter().position(|p| p == "target-held").unwrap();
    assert!(wait_at < held_at, "{:?}", third.1);
    // A caller that names its own target keeps it.
    f.topic("fourth", &[("d", "four\n")]);
    open("fourth");
    let fourth = land_printing_target("fourth", CallerTarget(Some("/named/target")));
    assert_eq!(fourth.0, "/named/target");
}

#[test]
fn a_land_onto_a_dirty_main_checkout_path_refuses_before_building_a_candidate() {
    // Owns: the early dirty-overlap refusal. The same rule the prepare applies refuses at the start of the attempt,
    // so no candidate is built and no gate runs; the unrelated-dirt case stays with
    // `an_unrelated_dirty_main_checkout_file_does_not_block_a_branch_land_with_a_footprint`.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    fs::write(f.main.join("a"), "dirty local\n").unwrap();
    let ran = f.temp.join("gate-ran");
    let cfg = config(vec![gate(&format!("touch {}", ran.display()))]);
    let candidates = std::cell::Cell::new(0);
    let progress = |phase: &str, _: Option<&str>, _: u32| {
        if phase == "candidate" {
            candidates.set(candidates.get() + 1);
        }
    };
    let run = run_land_with(
        &f.env,
        &f.ids,
        &branch("topic"),
        &cfg,
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    );
    let refusal = run.result.unwrap_err();
    assert_eq!(refusal.code, "main-checkout-dirty-overlap", "{refusal:?}");
    assert!(
        refusal.detail.contains("dirty path a "),
        "{}",
        refusal.detail
    );
    assert_eq!(candidates.get(), 0, "a candidate was built");
    assert!(!ran.exists(), "a gate ran");
    assert_eq!(
        fs::read_to_string(f.main.join("a")).unwrap(),
        "dirty local\n"
    );
}

#[test]
fn a_land_below_the_disk_floor_at_its_second_attempt_refuses_before_that_candidate() {
    // Owns: the capacity port is asked before each attempt's candidate, not only at call start.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let asked = std::cell::Cell::new(0);
    let capacity = || {
        asked.set(asked.get() + 1);
        (asked.get() >= 2).then(|| "free disk is under the floor".to_owned())
    };
    let candidates = std::cell::Cell::new(0);
    let progress = |phase: &str, _: Option<&str>, _: u32| {
        if phase == "candidate" {
            candidates.set(candidates.get() + 1);
        }
    };
    let next = || format!("op-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let ports = LandPorts {
        capacity: Some(&capacity),
        ..ports(&f.env, &next, 30_000)
    };
    // The gate moves the remote once, so the first attempt loses the race and a second one starts.
    let run = land_with(
        &branch("topic"),
        &config(vec![gate(&mover(&f, true))]),
        &ports,
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    );
    let refusal = run.result.unwrap_err();
    assert_eq!(refusal.code, "capacity-held", "{refusal:?}");
    assert_eq!(refusal.detail, "free disk is under the floor");
    assert_eq!(asked.get(), 2, "asked once per attempt");
    assert_eq!(candidates.get(), 1, "the second attempt built a candidate");
    assert_ne!(f.remote_tip(), git(&f.main, &["rev-parse", "topic"]));
}

#[test]
fn a_second_land_on_the_same_paths_is_not_refused_dirty_overlap_and_reports_no_checkout_warning() {
    let f = Fixture::new();
    f.topic("first", &[("a", "one\n")]);
    let first = f
        .land(&branch("first"), &config(vec![gate("true")]))
        .unwrap();
    assert!(first.checkout_warning.is_none());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "one\n");
    // Same bytes, new stat on the path the next land writes.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(f.main.join("a"), "one\n").unwrap();
    f.topic("second", &[("a", "two\n")]);
    let second = f
        .land(&branch("second"), &config(vec![gate("true")]))
        .unwrap();
    assert!(second.checkout_warning.is_none());
    assert_eq!(second.main_sha, f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "two\n");
}

#[test]
fn a_land_whose_landed_path_the_checkout_kept_stale_under_a_pending_receipt_warns_naming_that_path()
{
    let f = Fixture::new();
    // An ignored runtime-store file sits where the land writes: the checkout update is skipped, so
    // the receipt says pending while the landed path stays stale.
    f.topic(
        "topic",
        &[("a", "incoming\n"), (".fgos/kept.json", "landed\n")],
    );
    fs::write(f.main.join(".git/info/exclude"), ".fgos/\n").unwrap();
    fs::write(f.main.join(".fgos/kept.json"), "local\n").unwrap();
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    let warning = out.checkout_warning.expect("a stale landed path is warned");
    assert!(warning.contains(".fgos/kept.json"), "{warning}");
    assert!(warning.contains("fgos git recover"), "{warning}");
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_land_over_unrelated_dirt_whose_landed_paths_are_current_reports_no_checkout_warning() {
    let f = Fixture::new();
    fs::write(f.main.join("b"), "unrelated dirt\n").unwrap();
    f.topic("topic", &[("a", "incoming\n")]);
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert!(out.checkout_warning.is_none(), "{:?}", out.checkout_warning);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    assert_eq!(
        fs::read_to_string(f.main.join("b")).unwrap(),
        "unrelated dirt\n"
    );
}

#[test]
fn a_retry_whose_trunk_moved_only_outside_every_gate_reuses_the_gates_it_passed_and_lands() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    // The gate moves the trunk every time it runs, by a path outside its own `when`: only a retry that reuses the
    // passed gate, instead of running it again, can land.
    let out = f
        .land(
            &branch("topic"),
            &config(vec![gate_when(&mover(&f, false), &["a"])]),
        )
        .unwrap();
    assert_eq!(out.retries, 1);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
}

#[test]
fn a_retry_whose_trunk_moved_a_path_a_gate_names_runs_that_gate_again() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let refusal = f
        .land(
            &branch("topic"),
            &config(vec![gate_when(&mover(&f, false), &["a", "moved-*"])]),
        )
        .unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
}

#[test]
fn the_remote_moving_every_time_ends_retries_exhausted_with_no_local_land() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let local_before = f.local_tip();
    let refusal = f
        .land(&branch("topic"), &config(vec![gate(&mover(&f, false))]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert_ne!(f.remote_tip(), local_before);
    assert!(git_ok(
        &f.main,
        &["merge-base", "--is-ancestor", "trunk", "origin/trunk"]
    ));
    assert!(!git_ok(
        &f.main,
        &["merge-base", "--is-ancestor", "topic", "trunk"]
    ));
}

#[test]
fn a_land_that_keeps_losing_races_stops_after_its_retry_budget_naming_each_attempt() {
    // Why no other test proves it: the retry-count test above ends on attempts, never on elapsed time. The clock is
    // injected, so each reading advances 400 s and the second attempt ends past the 15-minute budget.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let base = std::time::Instant::now();
    let reads = std::cell::Cell::new(0u64);
    let clock = || {
        reads.set(reads.get() + 1);
        base + std::time::Duration::from_secs(reads.get() * 400)
    };
    let run = run_land_with(
        &f.env,
        &f.ids,
        &branch("topic"),
        &config(vec![gate(&mover(&f, false))]),
        LandHooks {
            progress: None,
            now: Some(&clock),
        },
    );
    let refusal = run.result.unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert!(
        refusal.detail.contains("2 attempts") && refusal.detail.contains("400000, 400000"),
        "{}",
        refusal.detail
    );
    // A refused land's answer carries the steps it reached.
    let names: Vec<&str> = run.outside_steps.iter().map(|s| s.name.as_str()).collect();
    assert!(
        names.contains(&"sync") && names.contains(&"candidate"),
        "{names:?}"
    );
}

#[test]
fn a_branch_path_outside_the_footprint_refuses_and_names_the_path() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["b".into()]);
    let refusal = f.land(&cmd, &config(vec![gate("true")])).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
    assert!(refusal.detail.contains('a'));
}

#[test]
fn a_footprint_listed_store_file_lands_and_an_unlisted_or_wildcard_covered_one_is_refused() {
    let f = Fixture::new();
    f.topic("topic", &[(".fgos/config.yaml", "gate: 1\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec![".fgos/config.yaml".into()]);
    f.land(&cmd, &config(vec![gate("true")])).unwrap();
    assert_eq!(
        git(&f.main, &["show", "trunk:.fgos/config.yaml"]),
        "gate: 1"
    );

    let g = Fixture::new();
    g.topic("other", &[(".fgos/other.yaml", "x: 1\n")]);
    let mut cmd = branch("other");
    cmd.footprint = Some(vec![".fgos/config.yaml".into(), ".fgos/**".into()]);
    let refusal = g.land(&cmd, &config(vec![gate("true")])).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
    assert!(refusal.detail.contains(".fgos/other.yaml"));
}

#[test]
fn a_paths_land_commits_an_edited_tracked_store_file_it_names_literally() {
    let f = Fixture::new();
    f.topic("topic", &[(".fgos/config.yaml", "gate: 1\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec![".fgos/config.yaml".into()]);
    let cfg = config(vec![gate("true")]);
    f.land(&cmd, &cfg).unwrap();

    fs::write(f.main.join(".fgos/config.yaml"), "gate: 2\n").unwrap();
    f.land(&paths(&[".fgos/config.yaml"]), &cfg).unwrap();
    assert_eq!(
        git(&f.main, &["show", "trunk:.fgos/config.yaml"]),
        "gate: 2"
    );
}

#[test]
fn an_unrelated_dirty_main_checkout_file_does_not_block_a_branch_land_with_a_footprint() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("plans/p")).unwrap();
    fs::write(f.main.join("plans/p/tracked.md"), "base plan\n").unwrap();
    git(&f.main, &["add", "plans/p/tracked.md"]);
    git(&f.main, &["commit", "-qm", "add tracked plan file"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);

    f.topic("topic", &[("a", "incoming\n")]);
    fs::write(f.main.join("d"), "keep local\n").unwrap();
    fs::create_dir_all(f.main.join("plans/p/reports")).unwrap();
    fs::write(f.main.join("plans/p/reports/note.md"), "untracked note\n").unwrap();
    fs::write(f.main.join("plans/p/tracked.md"), "modified tracked\n").unwrap();

    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["a".into(), "plans/p/**".into()]);
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("d")).unwrap(),
        "keep local\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("plans/p/reports/note.md")).unwrap(),
        "untracked note\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("plans/p/tracked.md")).unwrap(),
        "modified tracked\n"
    );
}

#[test]
fn a_git_refusal_passes_through_with_its_own_code() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    fs::write(f.main.join("a"), "dirty\n").unwrap();
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["a".into()]);
    let refusal = f.land(&cmd, &config(vec![gate("true")])).unwrap_err();
    assert_eq!(refusal.code, "main-checkout-dirty-overlap");
}

#[test]
fn empty_gates_refuse_before_anything_is_touched() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let refusal = f.land(&branch("topic"), &config(vec![])).unwrap_err();
    assert_eq!(refusal.code, "land-gate-missing");
    assert_eq!(f.ids.load(Ordering::Relaxed), 0);
}

#[test]
fn a_tests_gate_receives_the_test_paths_and_an_unknown_test_is_refused() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let out_file = f.temp.join("tests.out");
    let cfg = config(vec![gate(&format!(
        "printf '%s\\n' {{tests}} > {}",
        out_file.display()
    ))]);
    let mut cmd = branch("topic");
    cmd.tests = vec!["b".into(), "c".into()];
    f.land(&cmd, &cfg).unwrap();
    assert_eq!(fs::read_to_string(out_file).unwrap(), "b\nc\n");

    f.topic("topic2", &[("d", "incoming\n")]);
    let mut cmd = branch("topic2");
    cmd.tests = vec!["no-such-test".into()];
    assert_eq!(f.land(&cmd, &cfg).unwrap_err().code, "land-test-unknown");
}

#[test]
fn a_test_path_the_tests_gate_cannot_run_is_refused_by_name_before_any_gate_runs() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[
            ("thing.rs", "// a rust file, not a node module\n"),
            ("cases.mjs", "// a node module\n"),
            ("cases.ts", "// a typescript module\n"),
        ],
    );
    let marker = f.temp.join("gate-ran");
    // The gate's own command names the runner, so the door reads the rule from it: past the leading
    // `env` and its assignment, `node` without a loader flag takes `.mjs`, `.js`, `.cjs`, `.ts`,
    // `.mts` or `.cts`.
    let cfg = config(vec![gate(&format!(
        "env LAND_GATE_ENV=1 node -e \"require('fs').appendFileSync('{}', 'ran\\n')\" {{tests}}",
        marker.display()
    ))]);
    let remote_before = f.remote_tip();
    let mut cmd = branch("topic");
    cmd.tests = vec!["thing.rs".into()];
    let refusal = f.land(&cmd, &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-test-unrunnable");
    assert!(refusal.detail.contains("thing.rs"), "{}", refusal.detail);
    assert!(refusal.detail.contains(".mjs"), "{}", refusal.detail);
    assert!(!marker.exists(), "a gate ran before the path was judged");
    assert_eq!(f.remote_tip(), remote_before);

    // The same command accepts `.mjs` and `.ts` modules it can run, so the refusal is the path, not the gate.
    let mut cmd = branch("topic");
    cmd.tests = vec!["cases.mjs".into(), "cases.ts".into()];
    f.land(&cmd, &cfg).unwrap();
    assert_eq!(fs::read_to_string(&marker).unwrap(), "ran\n");

    // A loader flag lets `node` run other suffixes (such as `.tsx`), so the gate names no rule.
    f.topic("topic_loader", &[("cases.tsx", "// a tsx module\n")]);
    let loader_cfg = config(vec![gate(&format!(
        "node --import data:text/javascript, -e \"require('fs').appendFileSync('{}', 'loader\\n')\" {{tests}}",
        marker.display()
    ))]);
    let mut cmd = branch("topic_loader");
    cmd.tests = vec!["cases.tsx".into()];
    f.land(&cmd, &loader_cfg).unwrap();
    assert_eq!(fs::read_to_string(&marker).unwrap(), "ran\nloader\n");

    // A `{tests}` gate whose `when` globs skip the branch's changed files does not judge its `--test` paths.
    f.topic("topic_when", &[("only.rs", "// only rust changed\n")]);
    let when_cfg = config(vec![
        gate_when("node -e \"process.exit(1)\" {tests}", &["web/**"]),
        gate("true"),
    ]);
    let mut cmd = branch("topic_when");
    cmd.tests = vec!["only.rs".into()];
    f.land(&cmd, &when_cfg).unwrap();
}

fn crates_gate_config(out_file: &Path, pass: bool) -> LandConfig {
    let exit = if pass {
        ""
    } else {
        "; echo 'test red' >&2; exit 1"
    };
    config(vec![gate_when(
        &format!("printf '%s\\n' {{crates}} > {}{exit}", out_file.display()),
        &["**/*.rs", "**/Cargo.toml"],
    )])
}

#[test]
fn a_land_changing_one_crate_renders_its_package_name_from_its_manifest() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[
            (
                "crates/dir-name/Cargo.toml",
                "[package]\nname = \"real-name\"\nversion = \"0.1.0\"\n",
            ),
            ("crates/dir-name/src/lib.rs", "// a\n"),
            ("crates/dir-name/src/nested/mod.rs", "// b\n"),
            ("docs/note.md", "text\n"),
        ],
    );
    let out_file = f.temp.join("crates.out");
    f.land(&branch("topic"), &crates_gate_config(&out_file, true))
        .unwrap();
    assert_eq!(fs::read_to_string(out_file).unwrap(), "-p\nreal-name\n");
}

#[test]
fn a_crate_the_root_manifest_excludes_from_the_workspace_is_not_named_to_the_crate_gate() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"member\"]\nexclude = [\n    \"outside\", # not a member\n]\n",
            ),
            ("member/Cargo.toml", "[package]\nname = \"member-crate\"\n"),
            ("member/src/lib.rs", "// a\n"),
            ("outside/Cargo.toml", "[package]\nname = \"outside-crate\"\n"),
            ("outside/src/lib.rs", "// b\n"),
        ],
    );
    let out_file = f.temp.join("crates.out");
    f.land(&branch("topic"), &crates_gate_config(&out_file, true))
        .unwrap();
    assert_eq!(fs::read_to_string(out_file).unwrap(), "-p\nmember-crate\n");
}

#[test]
fn a_red_crate_test_refuses_the_land_and_publishes_nothing() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[
            ("red/Cargo.toml", "[package]\nname = \"red\"\n"),
            ("red/src/lib.rs", "// a\n"),
        ],
    );
    let remote_before = f.remote_tip();
    let out_file = f.temp.join("crates.out");
    let refusal = f
        .land(&branch("topic"), &crates_gate_config(&out_file, false))
        .unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(refusal.detail.contains("test red"));
    assert_eq!(f.remote_tip(), remote_before);
}

#[test]
fn a_land_with_no_rust_change_runs_no_crate_gate() {
    let f = Fixture::new();
    f.topic("topic", &[("docs/note.md", "text\n")]);
    let out_file = f.temp.join("crates.out");
    // No `when`, so only the empty crate list can skip it.
    let cfg = config(vec![gate(&format!(
        "printf '%s\\n' {{crates}} > {}",
        out_file.display()
    ))]);
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert!(!out_file.exists());
    assert!(out.gates_run.is_empty());
}

#[test]
fn a_base_gate_receives_the_trunk_tip_for_a_branch_land_and_a_paths_land() {
    let f = Fixture::new();
    let out_file = f.temp.join("base.out");
    let cfg = config(vec![gate(&format!(
        "printf '%s\\n' {{base}} > {}",
        out_file.display()
    ))]);
    f.topic("topic", &[("a", "incoming\n")]);
    let tip = f.local_tip();
    f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(fs::read_to_string(&out_file).unwrap().trim(), tip);

    let tip = f.local_tip();
    fs::write(f.main.join("p.txt"), "paths\n").unwrap();
    f.land(&paths(&["p.txt"]), &cfg).unwrap();
    assert_eq!(fs::read_to_string(&out_file).unwrap().trim(), tip);
}

#[test]
fn gate_report_lines_reach_the_outcome_in_order_and_a_failing_gate_still_refuses() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let cfg = config(vec![
        gate("echo 'land-report: first'; echo noise"),
        gate("echo 'land-report: second'"),
    ]);
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(
        out.gate_reports,
        vec!["first".to_string(), "second".to_string()]
    );

    f.topic("topic2", &[("b", "incoming\n")]);
    let cfg = config(vec![gate(
        "echo 'land-report: lost'; echo broke >&2; exit 1",
    )]);
    let refusal = f.land(&branch("topic2"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(refusal.detail.contains("broke"));
}

#[test]
fn a_paths_land_whose_gate_gets_plans_fails_when_handed_the_plan() {
    let f = Fixture::new();
    let plan_dir = f.main.join("plans").join("my-plan");
    fs::create_dir_all(&plan_dir).unwrap();
    fs::write(plan_dir.join("plan.md"), "content\n").unwrap();
    let remote_before = f.remote_tip();
    let local_before = f.local_tip();
    let script = f.temp.join("gate.sh");
    fs::write(
        &script,
        "#!/bin/sh\nfor arg in \"$@\"; do if [ \"$arg\" = \"plans/my-plan\" ]; then echo \"plan rejected\" >&2; exit 1; fi; done\nexit 0\n",
    )
    .unwrap();
    let cfg = config(vec![gate_when(
        &format!("sh {} {{plans}}", script.display()),
        &["plans/*/plan.md"],
    )]);
    let refusal = f
        .land(&paths(&["plans/my-plan/plan.md"]), &cfg)
        .unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    assert!(refusal.detail.contains("plan rejected"));
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(f.local_tip(), local_before);
}

#[test]
fn a_paths_land_whose_gate_gets_plans_expands_plan_directories() {
    let f = Fixture::new();
    let plan_dir1 = f.main.join("plans").join("plan-a");
    let plan_dir2 = f.main.join("plans").join("plan-b");
    fs::create_dir_all(&plan_dir1).unwrap();
    fs::create_dir_all(&plan_dir2).unwrap();
    fs::write(plan_dir1.join("plan.md"), "content a\n").unwrap();
    fs::write(plan_dir2.join("plan.md"), "content b\n").unwrap();
    let out_file = f.temp.join("plans.out");
    let cfg = config(vec![gate_when(
        &format!("printf '%s\\n' {{plans}} > {}", out_file.display()),
        &["plans/*/plan.md"],
    )]);
    let out = f
        .land(
            &paths(&["plans/plan-a/plan.md", "plans/plan-b/plan.md"]),
            &cfg,
        )
        .unwrap();
    assert_eq!(
        out.landed_paths,
        vec![
            "plans/plan-a/plan.md".to_string(),
            "plans/plan-b/plan.md".to_string()
        ]
    );
    assert_eq!(
        fs::read_to_string(out_file).unwrap(),
        "--plan\nplans/plan-a\n--plan\nplans/plan-b\n"
    );
}

#[test]
fn a_paths_land_plans_placeholder_ignores_excluded_and_missing_plan_dirs() {
    let f = Fixture::new();
    let backlog_dir = f.main.join("plans").join("backlog");
    fs::create_dir_all(&backlog_dir).unwrap();
    fs::write(backlog_dir.join("p-1.md"), "content\n").unwrap();
    let no_plan_dir = f.main.join("plans").join("no-plan-md");
    fs::create_dir_all(&no_plan_dir).unwrap();
    fs::write(no_plan_dir.join("other.md"), "content\n").unwrap();
    let out_file = f.temp.join("plans.out");
    let cfg = config(vec![gate(&format!(
        "printf 'P:%s\\n' \"{{plans}}\" > {}",
        out_file.display()
    ))]);
    let out = f
        .land(
            &paths(&["plans/backlog/p-1.md", "plans/no-plan-md/other.md"]),
            &cfg,
        )
        .unwrap();
    assert!(out.gates_run.is_empty(), "{:?}", out.gates_run);
    assert!(!out_file.exists());
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_paths_land_naming_a_directory_runs_the_gates_its_changed_files_would_trigger_by_name() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("plans/x")).unwrap();
    fs::write(f.main.join("plans/x/plan.md"), "plan\n").unwrap();
    fs::write(f.main.join("plans/x/notes.txt"), "notes\n").unwrap();
    fs::write(f.main.join("elsewhere"), "not named\n").unwrap();
    let plans_out = f.temp.join("plans.out");
    let cfg = config(vec![
        gate_when(
            &format!("printf '%s\\n' {{plans}} > {}", plans_out.display()),
            &["plans/*/plan.md"],
        ),
        gate_when("touch ran-for-elsewhere", &["elsewhere"]),
    ]);
    let by_directory = f.land(&paths(&["plans/x"]), &cfg).unwrap();
    assert_eq!(
        by_directory.gates_run.len(),
        1,
        "{:?}",
        by_directory.gates_run
    );
    assert_eq!(
        fs::read_to_string(&plans_out).unwrap().trim(),
        "--plan\nplans/x"
    );
    assert!(!f.main.join("ran-for-elsewhere").exists());
    assert_eq!(
        git(&f.main, &["show", "--name-only", "--format=", "HEAD"]),
        "plans/x/notes.txt\nplans/x/plan.md"
    );

    // The same files named one by one trigger the same gates.
    fs::write(f.main.join("plans/x/plan.md"), "plan 2\n").unwrap();
    fs::write(f.main.join("plans/x/notes.txt"), "notes 2\n").unwrap();
    fs::remove_file(&plans_out).unwrap();
    let by_files = f
        .land(&paths(&["plans/x/plan.md", "plans/x/notes.txt"]), &cfg)
        .unwrap();
    assert_eq!(by_files.gates_run, by_directory.gates_run);
}

#[test]
fn a_paths_land_commits_exactly_the_named_paths_and_runs_only_matching_gates() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    fs::write(f.main.join("b"), "still dirty\n").unwrap();
    let cfg = config(vec![
        gate_when("true", &["a"]),
        gate_when("touch ran-for-b", &["b"]),
    ]);
    let out = f.land(&paths(&["a"]), &cfg).unwrap();
    assert_eq!(out.gates_run, vec!["true".to_string()]);
    assert_eq!(out.landed_paths, vec!["a".to_string()]);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        git(&f.main, &["show", "--name-only", "--format=", "HEAD"]),
        "a"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("b")).unwrap(),
        "still dirty\n"
    );
    assert!(!f.main.join("ran-for-b").exists());

    // A path no gate's `when` matches lands with no gate run, though the gate list is not empty.
    fs::write(f.main.join("c"), "no gate\n").unwrap();
    let out = f.land(&paths(&["c"]), &cfg).unwrap();
    assert!(out.gates_run.is_empty(), "{:?}", out.gates_run);
    assert_eq!(out.main_sha, f.remote_tip());
    assert!(!f.main.join("ran-for-b").exists());
}

#[test]
fn catch_up_settles_a_pending_land_only_for_a_writer_the_ports_prove_dead() {
    use fgos_git::{wal, LandRequest};
    let f = Fixture::new();
    f.topic("left", &[("b", "left\n")]);
    let request = LandRequest {
        source: git(&f.main, &["rev-parse", "refs/heads/left"]),
        target: f.local_tip(),
        destination: "refs/heads/trunk".into(),
        message: "left by a crash".into(),
        squash: false,
        footprint: Some(vec![]),
        subtree: None,
        files: vec![],
    };
    let session = f
        .env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            "dead-session",
            "left-land",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    drop(session);
    f.move_remote("moved.txt", "from elsewhere\n");
    let next = || format!("up-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut live = ports(&f.env, &next, 30_000);
    let refusal = catch_up(&paths(&["a"]), &live).unwrap_err();
    assert_eq!(refusal.code, "resource-recovery-required", "{refusal}");
    assert_ne!(f.local_tip(), f.remote_tip());
    let proof = |writer: &str| writer == "dead-session";
    live.writer_is_dead = &proof;
    catch_up(&paths(&["a"]), &live).unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
}

/// The child half of the killed-writer proof: a real process that begins a land as its own writer, leaves the
/// pending chain in the write-ahead log, then waits to be killed. Does nothing unless the parent started it.
#[test]
fn killed_writer_child_begins_a_land_and_waits() {
    use fgos_git::{wal, LandRequest};
    let Some(temp) = std::env::var_os("FGOS_TEST_KILLED_WRITER_TEMP") else {
        return;
    };
    let temp = PathBuf::from(temp);
    let env = Env::open(&temp);
    let request = LandRequest {
        source: std::env::var("FGOS_TEST_KILLED_WRITER_SOURCE").unwrap(),
        target: std::env::var("FGOS_TEST_KILLED_WRITER_TARGET").unwrap(),
        destination: "refs/heads/trunk".into(),
        message: "left by a killed writer".into(),
        squash: false,
        footprint: Some(vec![]),
        subtree: None,
        files: vec![],
    };
    let _session = env
        .driver
        .prepare_land(
            &env.repo,
            vec![],
            &request,
            &std::process::id().to_string(),
            "killed-land",
            &wal::OsFileSystem,
            0,
        )
        .unwrap();
    fs::write(temp.join("child-began"), "").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(600));
}

#[test]
fn a_land_by_another_writer_settles_the_pending_chain_of_a_killed_writer_and_lands() {
    let f = Fixture::new();
    f.topic("left", &[("b", "left\n")]);
    f.topic("next", &[("c", "next\n")]);
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "killed_writer_child_begins_a_land_and_waits",
            "--nocapture",
        ])
        .env("FGOS_TEST_KILLED_WRITER_TEMP", &f.temp)
        .env(
            "FGOS_TEST_KILLED_WRITER_SOURCE",
            git(&f.main, &["rev-parse", "refs/heads/left"]),
        )
        .env("FGOS_TEST_KILLED_WRITER_TARGET", f.local_tip())
        .spawn()
        .unwrap();
    let pid = child.id();
    struct KillOnDrop(std::process::Child);
    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut child = KillOnDrop(child);
    let began = f.temp.join("child-began");
    for _ in 0..600 {
        if began.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(began.exists(), "the writer began its land");

    // Alive, the writer holds the merge slot with its chain: another writer's land is refused busy and the trunk is
    // untouched. The guard kills the child if an assertion fails before the explicit kill below.
    let tip = f.local_tip();
    let process = PathBuf::from(format!("/proc/{pid}"));
    let proof = |writer: &str| writer == pid.to_string() && !process.exists();
    let next = || format!("by-other-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut other = ports(&f.env, &next, 300);
    other.writer = "other-writer";
    other.writer_is_dead = &proof;
    let cfg = config(vec![gate("true")]);
    let refusal = land(&branch("next"), &cfg, &other).unwrap_err();
    assert_eq!(refusal.code, "merge-slot-busy", "{refusal}");
    assert_eq!(f.local_tip(), tip);

    // Killed and reaped, the writer is proven gone by the OS: the same land settles the chain and lands.
    child.0.kill().unwrap();
    child.0.wait().unwrap();
    assert!(!process.exists(), "the killed writer is gone");
    other.wait_ms = 30_000;
    other.slot_wait_ms = 30_000;
    // The chain is the dead writer's, so the port's proof is what frees it: the retried land itself settles it under
    // the merge slot, with no privileged verb, and lands.
    f.move_remote("moved.txt", "from elsewhere\n");
    let landed = land(&branch("next"), &cfg, &other)
        .expect("the retried land settles the dead writer's chain and lands");
    assert_eq!(landed.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert!(f.main.join("c").exists());
}

#[test]
fn catch_up_alone_fast_forwards_and_refuses_a_local_branch_with_commits_the_remote_lacks() {
    let f = Fixture::new();
    f.move_remote("moved.txt", "from elsewhere\n");
    f.catch_up().unwrap();
    assert_eq!(f.local_tip(), f.remote_tip());
    assert!(f.main.join("moved.txt").exists());

    fs::write(f.main.join("a"), "unpushed\n").unwrap();
    git(&f.main, &["commit", "-qam", "unpushed"]);
    f.move_remote("moved-again.txt", "again\n");
    let (local, remote) = (f.local_tip(), f.remote_tip());
    let refusal = f.catch_up().unwrap_err();
    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert_eq!(f.local_tip(), local);
    assert_eq!(f.remote_tip(), remote);
}

#[test]
fn a_paths_land_finishes_an_unpublished_land_door_commit_without_a_hand_push() {
    let f = Fixture::new();
    // Simulate a paths land stopping after scoped_commit:
    let slot = f
        .env
        .driver
        .acquire_merge_slot(
            &f.env.repo,
            &fgos_git::RefName::parse("refs/heads/trunk").unwrap(),
            30_000,
        )
        .unwrap();
    let baseline = f
        .env
        .driver
        .preflight_commit(&f.env.repo, slot.lend().unwrap(), None)
        .unwrap();
    fs::write(f.main.join("a"), "first unpushed commit\n").unwrap();
    // Simulate an interrupted land door where compaction was not completed, leaving the chain retained:
    let fgos_dir = f.main.join(".git/fgos");
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(&fgos_dir).unwrap();
    fs::set_permissions(&fgos_dir, fs::Permissions::from_mode(0o700)).unwrap();
    let comp_dir = fgos_dir.join("git/compacted");
    fs::create_dir_all(&comp_dir).unwrap();
    fs::set_permissions(fgos_dir.join("git"), fs::Permissions::from_mode(0o700)).unwrap();
    fs::set_permissions(&comp_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let commit_res = f
        .env
        .driver
        .scoped_commit(
            &f.env.repo,
            slot.lend().unwrap(),
            &baseline,
            &fgos_git::CommitRequest {
                writes: vec!["a".into()],
                message: "first unpushed commit".into(),
            },
            "writer-1",
            "land-orphan-1",
            &fgos_git::wal::OsFileSystem,
        )
        .unwrap();
    let first_commit = commit_res.oid.unwrap();
    fs::set_permissions(&comp_dir, fs::Permissions::from_mode(0o700)).unwrap();
    drop(slot);

    assert_eq!(f.local_tip(), first_commit.as_str());
    assert_ne!(f.remote_tip(), first_commit.as_str());

    // A second writer's paths land succeeds with no hand push:
    fs::write(f.main.join("b"), "second landed commit\n").unwrap();
    let cmd = LandCommand {
        message: "second landed commit".into(),
        ..paths(&["b"])
    };
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();

    assert_eq!(out.main_sha, f.remote_tip());
    let log = git(&f.remote, &["log", "--oneline", "refs/heads/trunk"]);
    assert!(log.contains("first unpushed commit"), "remote log: {log}");
    assert!(log.contains("second landed commit"), "remote log: {log}");
}

#[test]
fn a_by_hand_commit_on_local_main_still_refuses_land_target_ahead_and_is_never_pushed() {
    let f = Fixture::new();
    let remote_before = f.remote_tip();

    fs::write(f.main.join("a"), "by-hand commit\n").unwrap();
    git(&f.main, &["commit", "-qam", "by-hand commit"]);
    let local = f.local_tip();
    assert_ne!(local, remote_before);

    fs::write(f.main.join("b"), "second\n").unwrap();
    let refusal = f
        .land(&paths(&["b"]), &config(vec![gate("true")]))
        .unwrap_err();

    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert!(
        refusal.detail.contains(&local),
        "detail must name foreign commit {local}: {refusal}"
    );
    assert_eq!(f.remote_tip(), remote_before);
}

#[test]
fn a_linked_worktree_commit_fast_forwarded_to_main_still_refuses_land_target_ahead() {
    use std::os::unix::fs::MetadataExt;
    let f = Fixture::new();
    let remote_before = f.remote_tip();

    let wt = f.temp.join("linked-wt");
    git(
        &f.main,
        &["worktree", "add", "-qb", "feature", wt.to_str().unwrap()],
    );

    let m = fs::metadata(&wt).unwrap();
    let birth = m
        .created()
        .unwrap_or(std::time::SystemTime::now())
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let key = format!("dispatch-cwd--{}-{}-{}.lock", m.dev(), m.ino(), birth);
    let lease = match fgos_holder_lock::acquire(
        &fgos_holder_lock::Resource::new("dispatch-cwd", f.main.join(".fgos/locks").join(key)),
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Ms(100),
        5000,
    ) {
        fgos_holder_lock::Acquire::Acquired(h) => h,
        other => panic!("{other:?}"),
    };
    let wt_repo = match f.env.driver.resolve_repo(&wt, &f.main).unwrap() {
        fgos_git::ResolveRepo::Repository(r) => r,
        _ => panic!(),
    };
    let baseline = f
        .env
        .driver
        .preflight_commit(
            &wt_repo,
            vec![fgos_holder_lock::BorrowedHandle::new(&lease).unwrap()],
            None,
        )
        .unwrap();
    fs::write(wt.join("c"), "worktree commit\n").unwrap();
    let commit_res = f
        .env
        .driver
        .scoped_commit(
            &wt_repo,
            vec![fgos_holder_lock::BorrowedHandle::new(&lease).unwrap()],
            &baseline,
            &fgos_git::CommitRequest {
                writes: vec!["c".into()],
                message: "worktree commit".into(),
            },
            "writer-wt",
            "scoped-wt-1",
            &fgos_git::wal::OsFileSystem,
        )
        .unwrap();
    let wt_commit = commit_res.oid.unwrap();
    drop(lease);

    git(&f.main, &["merge", "--ff-only", wt_commit.as_str()]);
    assert_eq!(f.local_tip(), wt_commit.as_str());
    assert_ne!(f.remote_tip(), wt_commit.as_str());

    fs::write(f.main.join("b"), "second\n").unwrap();
    let refusal = f
        .land(&paths(&["b"]), &config(vec![gate("true")]))
        .unwrap_err();

    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert!(
        refusal.detail.contains(wt_commit.as_str()),
        "detail must name foreign commit {}: {refusal}",
        wt_commit.as_str()
    );
    assert_eq!(f.remote_tip(), remote_before);
}

#[test]
fn a_branch_land_does_not_push_unpushed_commits_without_holding_a_slot() {
    let f = Fixture::new();
    let slot = f
        .env
        .driver
        .acquire_merge_slot(
            &f.env.repo,
            &fgos_git::RefName::parse("refs/heads/trunk").unwrap(),
            30_000,
        )
        .unwrap();
    let baseline = f
        .env
        .driver
        .preflight_commit(&f.env.repo, slot.lend().unwrap(), None)
        .unwrap();
    fs::write(f.main.join("a"), "unpushed\n").unwrap();
    let commit_res = f
        .env
        .driver
        .scoped_commit(
            &f.env.repo,
            slot.lend().unwrap(),
            &baseline,
            &fgos_git::CommitRequest {
                writes: vec!["a".into()],
                message: "unpushed".into(),
            },
            "writer-1",
            "land-orphan-1",
            &fgos_git::wal::OsFileSystem,
        )
        .unwrap();
    let unpushed_commit = commit_res.oid.unwrap();
    drop(slot);

    f.topic("topic", &[("b", "branch change\n")]);
    let refusal = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-target-ahead", "{refusal}");
    assert_ne!(f.remote_tip(), unpushed_commit.as_str());
}

#[test]
fn a_paths_land_fast_forwards_to_a_remote_that_moved_first() {
    let f = Fixture::new();
    f.move_remote("moved.txt", "from elsewhere\n");
    let moved = f.remote_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let out = f.land(&paths(&["a"]), &config(vec![gate("true")])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(git(&f.main, &["rev-parse", "HEAD^"]), moved);
    assert!(f.main.join("moved.txt").exists());
}

#[test]
fn an_empty_paths_set_is_refused() {
    let f = Fixture::new();
    let refusal = f
        .land(&paths(&[]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-paths-empty");
}

#[test]
fn a_land_after_an_interrupted_one_completes_or_names_the_recovery_verb() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    // A land that stopped after prepare: its session is gone, its WAL intent and candidate remain.
    let main = git(&f.main, &["rev-parse", "refs/heads/trunk"]);
    let source = git(&f.main, &["rev-parse", "refs/heads/topic"]);
    let request = fgos_git::LandRequest {
        source,
        target: main,
        destination: "refs/heads/trunk".into(),
        message: "interrupted".into(),
        squash: false,
        footprint: None,
        subtree: None,
        files: vec![],
    };
    let session = f
        .env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            "fixture",
            "interrupted",
            &fgos_git::wal::OsFileSystem,
            0,
        )
        .unwrap();
    drop(session);
    match f.land(&branch("topic"), &config(vec![gate("true")])) {
        Ok(out) => assert_eq!(out.main_sha, f.remote_tip()),
        Err(refusal) => {
            assert_eq!(refusal.code, "land-recovery-required");
            assert!(refusal.detail.contains("fgos git recover"));
        }
    }
}

#[test]
fn two_concurrent_lands_into_one_target_serialize() {
    let f = Fixture::new();
    f.topic("one", &[("a", "one\n")]);
    f.topic("two", &[("b", "two\n")]);
    let ids = AtomicU64::new(0);
    let second = Env::open(&f.temp);
    let cfg = config(vec![gate("true")]);
    let (first_result, second_result) = std::thread::scope(|s| {
        let h1 = s.spawn(|| run_land(&f.env, "one", &ids, &branch("one"), &cfg, 30_000));
        let h2 = s.spawn(|| run_land(&second, "two", &ids, &branch("two"), &cfg, 30_000));
        (h1.join().unwrap(), h2.join().unwrap())
    });
    for result in [&first_result, &second_result] {
        if let Err(refusal) = result {
            assert_eq!(refusal.code, "land-slot-already-held", "{refusal}");
        }
    }
    assert!(first_result.is_ok() || second_result.is_ok());
}

#[test]
fn a_branch_edit_of_a_regenerated_file_outside_the_footprint_refuses() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[("a", "incoming\n"), ("census.txt", "hand-edited\n")],
    );
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "cp src.txt census.txt".into(),
            files: vec!["census.txt".into()],
            when: Vec::new(),
        }),
    };
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["a".into()]);
    let before = f.remote_tip();
    let refusal = f.land(&cmd, &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
    assert_eq!(refusal.detail, "census.txt");
    assert_eq!(f.remote_tip(), before);
}

#[test]
fn a_gate_that_edits_a_tracked_candidate_file_refuses_with_nothing_pushed() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let remote_before = f.remote_tip();
    let local_before = f.local_tip();
    let refusal = f
        .land(&branch("topic"), &config(vec![gate("echo gated > b")]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-candidate-dirty");
    assert!(refusal.detail.contains('b'), "{refusal}");
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(f.local_tip(), local_before);
}

#[test]
fn a_paths_land_whose_hook_changes_the_commit_refuses_with_nothing_pushed() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    let hooks = f.temp.join("hooks");
    fs::create_dir(&hooks).unwrap();
    let hook = hooks.join("pre-commit");
    fs::write(&hook, "#!/bin/sh\nprintf hook > c\ngit add c\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    git(
        &f.main,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let before = f.remote_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let refusal = f
        .land(&paths(&["a"]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-commit-contract-violation");
    assert_eq!(f.remote_tip(), before);
    assert_eq!(f.local_tip(), before, "the unpublished commit was undone");
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
}

#[test]
fn a_paths_land_whose_commit_call_ends_containment_unproven_undoes_the_commit_and_leaves_main_not_ahead(
) {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    // The commit lands, then its hook leaves a process outside the call's domain (no inherited
    // descriptor, its own session, started before the hook exits): the call succeeded in Git but its
    // containment cannot be proven.
    let hooks = f.temp.join("hooks");
    fs::create_dir(&hooks).unwrap();
    let hook = hooks.join("post-commit");
    fs::write(
        &hook,
        format!(
            "#!/bin/sh\n\
             for fd in 3 4 5 6 7 8 9; do eval \"exec $fd>&-\" 2>/dev/null; done\n\
             (setsid sh -c 'echo $$ > {0}/escapee.pid; exec sleep 5' </dev/null >/dev/null 2>&1 &)\n\
             while [ ! -s {0}/escapee.pid ]; do sleep 0.05; done\n",
            f.temp.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    git(
        &f.main,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let before = f.remote_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    // Where the driver proves the escapee contained (namespace containment ends it with the call) the
    // land succeeds; where it cannot, the land refuses and undoes its commit. Either way main is never
    // ahead of the remote and no operation is left pending.
    match f.land(&paths(&["a"]), &config(vec![gate("true")])) {
        Err(refusal) => {
            assert_eq!(refusal.code, "containment-unproven", "{refusal}");
            assert!(refusal.retryable, "{refusal}");
            assert!(refusal.detail.contains("was undone"), "{refusal}");
            assert_eq!(f.remote_tip(), before);
            assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
        }
        Ok(out) => {
            assert_ne!(f.remote_tip(), before, "the land delivered");
            assert_eq!(out.main_sha, f.remote_tip());
        }
    }
    assert_eq!(
        f.local_tip(),
        f.remote_tip(),
        "main is not ahead of the remote"
    );
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
    assert_eq!(pins(&f), "", "no operation is left pending");
}

#[test]
fn a_paths_land_whose_push_is_rejected_undoes_its_commit_and_lands_on_the_retry() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let out = f
        .land(&paths(&["a"]), &config(vec![gate(&mover(&f, true))]))
        .unwrap();
    assert_eq!(out.retries, 1);
    assert_eq!(out.gates_run.len(), 1);
    assert_eq!(
        out.gates_slotted.len(),
        2,
        "every slotted gate run across the lost attempt and the delivered attempt is kept: {:?}",
        out.gates_slotted
    );
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
}

/// Loses the answer of the next push to the fixture remote, the way a dropped connection does. The
/// fixture driver runs a shim `git` (see `install_git_shim`) as its transport: `after` sends the push and answers nothing, `before` sends nothing and
/// answers nothing, `unreadable` sends the push and then cannot read the remote at all. The shim
/// passes every other call, and every fixture without a mode file, straight to the real git.
fn lose_push_answer(f: &Fixture, mode: &str) {
    fs::write(f.temp.join("fault-mode"), mode).unwrap();
}

/// Writes the fault-injecting `git` once and returns its path; every driver in this file is given it through
/// `with_git_program`, so no test changes the process environment.
fn install_git_shim() -> &'static Path {
    use std::os::unix::fs::PermissionsExt;
    static SHIM: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    SHIM.get_or_init(|| {
        let path = std::env::var("PATH").unwrap_or_default();
        let real = path
            .split(':')
            .map(|d| Path::new(d).join("git"))
            .find(|c| c.is_file())
            .expect("git on PATH");
        let dir = std::env::temp_dir().join(format!("fgos-sup-land-shim-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let script = r#"#!/bin/sh
cmd=''; dir=''
for a in "$@"; do
  case "$a" in
    push|ls-remote) [ -z "$cmd" ] && cmd=$a ;;
    */remote.git) dir=$(dirname "$a") ;;
  esac
done
mode=$(cat "$dir/fault-mode" 2>/dev/null)
case "$cmd:$mode" in
  push:after) REAL "$@" >/dev/null 2>&1; [ -f "$dir/after-push" ] && sh "$dir/after-push" >/dev/null 2>&1; exit 1 ;;
  push:before) : > "$dir/fault-ls-once"; exit 1 ;;
  push:unreadable) REAL "$@" >/dev/null 2>&1; : > "$dir/fault-ls-all"; exit 1 ;;
  ls-remote:*)
    if [ -e "$dir/fault-ls-once" ]; then rm -f "$dir/fault-ls-once"; exit 128; fi
    if [ -e "$dir/fault-ls-all" ]; then exit 128; fi ;;
esac
exec REAL "$@"
"#
        .replace("REAL", &format!("'{}'", real.display()));
        let shim = dir.join("git");
        fs::write(&shim, script).unwrap();
        fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
        shim
    })
}

/// Owns the unknown push outcome of a branch land: the remote holds the candidate, so the land
/// settles as delivered with nothing pending and its candidate freed.
#[test]
fn a_branch_land_whose_push_answer_is_lost_after_the_remote_moved_settles_as_delivered() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let before = f.remote_tip();
    lose_push_answer(&f, "after");
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert_ne!(f.remote_tip(), before);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(pins(&f), "", "no pending Land and no kept candidate");
}

/// Runs `script` right after the next lost-answer push reached the remote, to move the remote on.
fn after_push(f: &Fixture, script: &str) {
    fs::write(f.temp.join("after-push"), script).unwrap();
}

/// A commit on top of the remote trunk, pushed from the other clone; `fetch` also brings it into
/// the main checkout so that repository knows the object.
fn descendant_script(f: &Fixture, fetch: bool) -> String {
    let mut s = format!(
        "set -e\ngit -C {o} pull -q --ff-only origin trunk\necho more > {o}/d\ngit -C {o} add d\ngit -C {o} commit -qm more\ngit -C {o} push -q origin trunk\n",
        o = f.other.display()
    );
    if fetch {
        s.push_str(&format!(
            "git -C {} fetch -q origin trunk\n",
            f.main.display()
        ));
    }
    s
}

/// Owns the delivered decision for a remote tip that descends from the candidate: another push
/// landed on top of it, so the land settles as delivered.
#[test]
fn a_branch_land_whose_remote_tip_descends_from_the_candidate_settles_as_delivered() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "after");
    after_push(&f, &descendant_script(&f, true));
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(pins(&f), "", "no pending Land and no kept candidate");
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
    assert!(git_ok(
        &f.main,
        &[
            "merge-base",
            "--is-ancestor",
            &out.main_sha,
            &f.remote_tip()
        ]
    ));
}

/// Owns the cannot-decide case: the remote tip is an object this repository does not have, so the
/// land is never rolled back and keeps the recovery refusal.
#[test]
fn a_branch_land_whose_remote_tip_is_unknown_locally_stays_for_recover_and_is_not_rolled_back() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "after");
    after_push(&f, &descendant_script(&f, false));
    let refusal = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap_err();
    assert!(
        refusal.code.ends_with("remote-outcome-unknown"),
        "{refusal:?}"
    );
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert!(!refusal.retryable);
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
}

/// Owns the delivered path when the push record cannot close: a recovery already running holds its
/// lock, yet the remote holds the candidate, so the land still publishes locally.
#[test]
fn a_delivered_branch_land_publishes_even_when_the_push_record_cannot_be_closed() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "after");
    let scope = hold_recovery_lock(&f);
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    drop(scope);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip(), "published locally");
    let warning = out.push_record_warning.expect("open push record is warned");
    assert!(warning.contains("-push"), "{warning}");
    assert!(warning.contains("fgos git recover"), "{warning}");
}

/// A recovery already running holds the recovery lock, so a push record cannot be closed.
fn hold_recovery_lock(f: &Fixture) -> fgos_holder_lock::LockScope<'_> {
    use std::os::unix::fs::PermissionsExt;
    let mut scope = fgos_holder_lock::LockScope::seeded(vec![]).unwrap();
    let run_dir = f.main.join(".git/fgos/git");
    fs::create_dir_all(&run_dir).unwrap();
    for dir in [f.main.join(".git/fgos"), run_dir.clone()] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
    scope
        .acquire(
            "recovery",
            &std::collections::BTreeMap::from([(
                "runDir".to_string(),
                run_dir.to_string_lossy().into_owned(),
            )]),
            fgos_holder_lock::Wait::Ms(0),
        )
        .unwrap();
    scope
}

/// Owns the delivered paths land whose push record cannot close: the commit is kept, the land
/// settles as delivered, and the open record is warned about.
#[test]
fn a_delivered_paths_land_keeps_its_commit_and_warns_when_the_push_record_cannot_be_closed() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    lose_push_answer(&f, "after");
    let scope = hold_recovery_lock(&f);
    let out = f.land(&paths(&["a"]), &config(vec![gate("true")])).unwrap();
    drop(scope);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip(), "the commit is kept");
    let warning = out.push_record_warning.expect("open push record is warned");
    assert!(warning.contains("fgos git recover"), "{warning}");
}

/// Owns the unknown push outcome of a branch land whose push never reached the remote: the attempt
/// is abandoned and settled, and the refusal is retryable with the push's own code.
#[test]
fn a_branch_land_whose_push_answer_is_lost_before_the_remote_moved_is_abandoned_and_retryable() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let before = f.remote_tip();
    lose_push_answer(&f, "before");
    let refusal = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap_err();
    assert!(refusal.retryable, "{refusal:?}");
    assert!(!refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert_eq!(f.remote_tip(), before);
    assert_eq!(pins(&f), "", "the abandoned attempt is settled");
    fs::remove_file(f.temp.join("fault-mode")).unwrap();
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

/// Owns the unknown push outcome of a branch land whose remote cannot be read: today's refusal that
/// names `fgos git recover` and leaves the operation pending.
#[test]
fn a_branch_land_whose_push_answer_is_lost_and_remote_unreadable_names_recover() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    lose_push_answer(&f, "unreadable");
    let refusal = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "remote-outcome-unknown", "{refusal:?}");
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert!(!refusal.retryable);
    assert!(!pins(&f).is_empty(), "the operation stays for recovery");
}

/// Owns the unknown push outcome of a paths land: the remote holds the commit, so the commit stays
/// and the land is delivered.
#[test]
fn a_paths_land_whose_push_answer_is_lost_after_the_remote_moved_settles_as_delivered() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    lose_push_answer(&f, "after");
    let out = f.land(&paths(&["a"]), &config(vec![gate("true")])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(pins(&f), "");
}

/// Owns the unknown push outcome of a paths land whose push never reached the remote: the commit is
/// undone, local main is back, and the bytes stay.
#[test]
fn a_paths_land_whose_push_answer_is_lost_before_the_remote_moved_undoes_its_commit() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let (local, remote) = (f.local_tip(), f.remote_tip());
    lose_push_answer(&f, "before");
    let refusal = f
        .land(&paths(&["a"]), &config(vec![gate("true")]))
        .unwrap_err();
    assert!(refusal.retryable, "{refusal:?}");
    assert_eq!(f.remote_tip(), remote);
    assert_eq!(f.local_tip(), local, "local main is back where it was");
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
}

/// Owns the unknown push outcome of a paths land whose remote cannot be read: today's refusal.
#[test]
fn a_paths_land_whose_push_answer_is_lost_and_remote_unreadable_keeps_the_commit_for_recover() {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let local = f.local_tip();
    lose_push_answer(&f, "unreadable");
    let refusal = f
        .land(&paths(&["a"]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "remote-outcome-unknown", "{refusal:?}");
    assert!(refusal.detail.contains("fgos git recover"), "{refusal:?}");
    assert_ne!(f.local_tip(), local, "the commit stays for the next sync");
}

#[test]
fn a_paths_land_whose_push_is_rejected_every_time_leaves_local_main_not_ahead_and_the_bytes_in_place(
) {
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let refusal = f
        .land(&paths(&["a"]), &config(vec![gate(&mover(&f, false))]))
        .unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert!(
        git_ok(
            &f.main,
            &["merge-base", "--is-ancestor", "trunk", "origin/trunk"]
        ),
        "local main holds no commit the remote lacks"
    );
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
    assert_eq!(git(&f.main, &["status", "--porcelain", "--", "a"]), "M a");
    f.catch_up().unwrap();
}

#[test]
fn a_paths_land_whose_push_is_refused_before_sending_undoes_its_commit_and_restores_the_bytes() {
    let f = Fixture::new();
    f.topic("topic", &[("c", "incoming\n")]);
    // A land that stopped after prepare leaves a dead pending chain on the target ref: the commit
    // of the checkout is admitted, the push to that ref is refused before anything is sent.
    let main = git(&f.main, &["rev-parse", "refs/heads/trunk"]);
    let source = git(&f.main, &["rev-parse", "refs/heads/topic"]);
    let request = fgos_git::LandRequest {
        source,
        target: main,
        destination: "refs/heads/trunk".into(),
        message: "interrupted".into(),
        squash: false,
        footprint: None,
        subtree: None,
        files: vec![],
    };
    drop(
        f.env
            .driver
            .prepare_land(
                &f.env.repo,
                vec![],
                &request,
                "fixture",
                "interrupted",
                &fgos_git::wal::OsFileSystem,
                0,
            )
            .unwrap(),
    );
    let remote_before = f.remote_tip();
    let local_before = f.local_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let refusal = f
        .land(&paths(&["a"]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "resource-recovery-required", "{refusal:?}");
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(
        f.local_tip(),
        local_before,
        "the refused push leaves local main where it was"
    );
    assert_eq!(
        f.local_tip(),
        f.remote_tip(),
        "the refused push leaves local main equal to origin"
    );
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
}

/// Why a land-door commit was once refused as foreign: the journal of a finished commit is compacted
/// as soon as the next commit of the checkout is admitted, leaving only a ledger receipt that holds
/// a digest of the checkout it was taken for. Recognition read only the retained journals, so every
/// compacted commit counted as "not ours" and the catch-up refused `land-target-ahead`. Recognition
/// now also matches the ledger receipt against this checkout's resource set and lock identity.
#[test]
fn a_paths_land_finishes_a_land_door_commit_whose_journal_was_compacted_by_a_later_scoped_commit() {
    let f = Fixture::new();
    let slot = f
        .env
        .driver
        .acquire_merge_slot(
            &f.env.repo,
            &fgos_git::RefName::parse("refs/heads/trunk").unwrap(),
            30_000,
        )
        .unwrap();
    let commit = |name: &str, id: &str| {
        let baseline = f
            .env
            .driver
            .preflight_commit(&f.env.repo, slot.lend().unwrap(), None)
            .unwrap();
        fs::write(f.main.join(name), format!("{name}\n")).unwrap();
        f.env
            .driver
            .scoped_commit(
                &f.env.repo,
                slot.lend().unwrap(),
                &baseline,
                &fgos_git::CommitRequest {
                    writes: vec![name.into()],
                    message: format!("unpushed {name}"),
                },
                "writer-1",
                id,
                &fgos_git::wal::OsFileSystem,
            )
            .unwrap()
            .oid
            .unwrap()
    };
    let first = commit("a", "land-orphan-1");
    let second = commit("b", "land-orphan-2");
    drop(slot);
    assert_eq!(f.local_tip(), second.as_str());
    assert_ne!(f.remote_tip(), first.as_str());
    fs::write(f.main.join("c"), "third\n").unwrap();
    let cmd = LandCommand {
        message: "third landed".into(),
        ..paths(&["c"])
    };
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    let log = git(&f.remote, &["log", "--oneline", "refs/heads/trunk"]);
    assert!(
        log.contains("unpushed a") && log.contains("unpushed b"),
        "{log}"
    );
}

#[test]
fn a_paths_land_into_a_target_the_main_checkout_is_not_on_refuses() {
    let f = Fixture::new();
    git(&f.main, &["branch", "other"]);
    git(&f.main, &["push", "-q", "origin", "other"]);
    let other_before = git(&f.remote, &["rev-parse", "refs/heads/other"]);
    let trunk_before = f.local_tip();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let mut cmd = paths(&["a"]);
    cmd.target = Some("other".into());
    let refusal = f.land(&cmd, &config(vec![gate("true")])).unwrap_err();
    assert_eq!(refusal.code, "land-target-not-checked-out");
    assert_eq!(
        git(&f.remote, &["rev-parse", "refs/heads/other"]),
        other_before
    );
    assert_eq!(f.local_tip(), trunk_before);
}

#[test]
fn a_paths_land_refuses_busy_while_a_land_of_its_target_holds_the_merge_slot() {
    let f = Fixture::new();
    f.topic("topic", &[("b", "incoming\n")]);
    let request = fgos_git::LandRequest {
        source: git(&f.main, &["rev-parse", "refs/heads/topic"]),
        target: f.local_tip(),
        destination: "refs/heads/trunk".into(),
        message: "branch land".into(),
        squash: false,
        footprint: None,
        subtree: None,
        files: vec![],
    };
    let session = f
        .env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            "fixture",
            "branch-land",
            &fgos_git::wal::OsFileSystem,
            0,
        )
        .unwrap();
    let (remote_before, local_before) = (f.remote_tip(), f.local_tip());
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let phases = std::cell::RefCell::new(Vec::<String>::new());
    let progress =
        |phase: &str, _: Option<&str>, _: u32| phases.borrow_mut().push(phase.to_owned());
    let next = || format!("paths-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let run = land_with(
        &paths(&["a"]),
        &config(vec![gate("true")]),
        &ports(&f.env, &next, 0),
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    );
    let refusal = run.result.unwrap_err();
    assert_eq!(refusal.code, "merge-slot-busy", "{refusal}");
    // The wait that ended in a refusal is still reached and timed, once.
    assert_eq!(*phases.borrow(), ["slot-wait"]);
    let steps: Vec<&str> = run.outside_steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(steps, ["slot-wait"]);
    assert_eq!(f.local_tip(), local_before);
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "landed\n");
    drop(session);
}

#[test]
fn a_paths_land_reports_its_phases_and_times_its_slot_wait_as_an_outside_step() {
    // Why no other test proves it: the branch-land tests read the phases and steps of a branch attempt, and the
    // busy-slot refusal above stops before the gate; this is the paths land that delivers.
    let f = Fixture::new();
    fs::write(f.main.join("a"), "landed\n").unwrap();
    let seen = std::cell::RefCell::new(Vec::<(String, Option<String>)>::new());
    let progress = |phase: &str, gate: Option<&str>, _: u32| {
        seen.borrow_mut()
            .push((phase.to_owned(), gate.map(str::to_owned)));
    };
    let next = counter(&f);
    let run = land_with(
        &paths(&["a"]),
        &config(vec![gate("true")]),
        &ports(&f.env, &next, 30_000),
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    );
    let out = run.result.unwrap();
    let expected = |phase: &str, gate: Option<&str>| (phase.to_owned(), gate.map(str::to_owned));
    assert_eq!(
        *seen.borrow(),
        [
            expected("slot-wait", None),
            expected("slot-held", None),
            expected("gate", Some("true")),
            expected("pushing", None),
            expected("tail", None),
        ]
    );
    let names: Vec<&str> = out.outside_steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["slot-wait"]);
    assert_eq!(run.outside_steps, out.outside_steps);
}

#[test]
fn with_no_target_and_no_remote_head_a_main_checkout_on_a_side_branch_refuses_target_unknown() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    git(&f.main, &["checkout", "-qb", "side"]);
    let (remote_before, side_before) = (
        f.remote_tip(),
        git(&f.main, &["rev-parse", "refs/heads/side"]),
    );
    let mut cmd = branch("topic");
    cmd.target = None;
    let refusal = f.land(&cmd, &config(vec![gate("true")])).unwrap_err();
    assert_eq!(refusal.code, "land-target-unknown", "{refusal}");
    assert_eq!(f.remote_tip(), remote_before);
    assert_eq!(git(&f.main, &["rev-parse", "refs/heads/side"]), side_before);
}

const PLAN_PATH: &str = "plans/260101-0000-demo/plan.md";

fn plan_text(footprint: &[&str]) -> String {
    let lines: String = footprint.iter().map(|f| format!("  - {f}\n")).collect();
    format!("---\ncontract: plan-v1\ntitle: demo\nstatus: running\npriority: P2\nfootprint:\n{lines}created: 2026-01-01\n---\n\n# Demo\n\n## Phases\n\n| Phase | Title | Depends on | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 01 | one | - | src/** | 1 | pending |\n")
}

/// Commit a plan file on trunk and push it, so the trunk tip holds the plan as a lead found it.
fn commit_plan(f: &Fixture, footprint: &[&str]) {
    fs::create_dir_all(f.main.join("plans/260101-0000-demo")).unwrap();
    fs::write(f.main.join(PLAN_PATH), plan_text(footprint)).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "plan"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
}

fn lead_paths(names: &[&str]) -> LandCommand {
    LandCommand {
        footprint: Some(vec!["plans/260101-0000-demo/**".into()]),
        ..paths(names)
    }
}

#[test]
fn a_lead_paths_land_that_changes_the_footprint_of_its_plan_file_refuses_and_commits_nothing() {
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    let tip = f.remote_tip();
    // The bytes in the commit differ from the trunk tip's: the check reads the committed tree.
    fs::write(f.main.join(PLAN_PATH), plan_text(&["src/**", "docs/**"])).unwrap();
    let refusal = f
        .land(&lead_paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(
        refusal
            .detail
            .contains("changes the footprint of its own plan"),
        "{refusal}"
    );
    assert_eq!(f.remote_tip(), tip);
    // The commit was made to be judged and is undone: local main is where it was, the bytes stay.
    assert_eq!(f.local_tip(), tip);
    assert!(refusal.detail.contains("was undone"), "{refusal}");
    assert_eq!(
        fs::read_to_string(f.main.join(PLAN_PATH)).unwrap(),
        plan_text(&["src/**", "docs/**"])
    );
}

#[test]
fn a_lead_paths_land_that_changes_the_footprint_through_a_directory_path_refuses() {
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    fs::write(f.main.join(PLAN_PATH), plan_text(&[])).unwrap();
    let refusal = f
        .land(
            &lead_paths(&["plans/260101-0000-demo"]),
            &config(vec![gate("true")]),
        )
        .unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(
        refusal
            .detail
            .contains("changes the footprint of its own plan"),
        "{refusal}"
    );
}

#[test]
fn a_lead_paths_land_that_changes_the_footprint_through_a_glob_path_refuses_and_pushes_nothing() {
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    let tip = f.remote_tip();
    fs::write(f.main.join(PLAN_PATH), plan_text(&["src/**", "docs/**"])).unwrap();
    let refusal = f
        .land(
            &lead_paths(&["plans/260101-0000-demo/**"]),
            &config(vec![gate("true")]),
        )
        .unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(
        refusal
            .detail
            .contains("changes the footprint of its own plan"),
        "{refusal}"
    );
    assert_eq!(f.remote_tip(), tip);
}

#[test]
fn a_lead_paths_land_that_deletes_its_plan_file_refuses_and_pushes_nothing() {
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    let tip = f.remote_tip();
    fs::remove_file(f.main.join(PLAN_PATH)).unwrap();
    let refusal = f
        .land(&lead_paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(refusal.detail.contains("is deleted"), "{refusal}");
    assert_eq!(f.remote_tip(), tip);
}

#[test]
fn a_lead_paths_land_whose_committed_plan_file_cannot_be_read_refuses_and_pushes_nothing() {
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    let tip = f.remote_tip();
    fs::write(f.main.join(PLAN_PATH), "not a plan\n").unwrap();
    let refusal = f
        .land(&lead_paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(
        refusal
            .detail
            .contains("committed footprint cannot be read"),
        "{refusal}"
    );
    assert_eq!(f.remote_tip(), tip);
}

#[test]
fn a_lead_paths_land_of_its_plan_file_with_the_footprint_kept_lands() {
    let f = Fixture::new();
    commit_plan(&f, &["src/**", "docs/**"]);
    // The list is reordered and the body edited; the footprint is the same set.
    let mut text = plan_text(&["docs/**", "src/**"]);
    text.push_str("\nA note.\n");
    fs::write(f.main.join(PLAN_PATH), text).unwrap();
    let out = f
        .land(&lead_paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.landed_paths, vec![PLAN_PATH.to_string()]);
    assert_eq!(out.main_sha, f.remote_tip());
}

/// The plan text with a `host` line (and the given status) added to its frontmatter.
fn plan_with_host(status: &str, host: Option<&str>) -> String {
    let text = plan_text(&["src/**"]).replace("status: running", &format!("status: {status}"));
    match host {
        Some(h) => text.replace("priority: P2", &format!("priority: P2\nhost: {h}")),
        None => text,
    }
}

fn commit_plan_text(f: &Fixture, text: &str) {
    fs::create_dir_all(f.main.join("plans/260101-0000-demo")).unwrap();
    fs::write(f.main.join(PLAN_PATH), text).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "plan"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
}

#[test]
fn a_paths_land_that_changes_the_host_of_a_running_plan_refuses_and_undoes_its_commit() {
    for (before, after) in [(None, "machine-b"), (Some("machine-a"), "machine-b")] {
        let f = Fixture::new();
        commit_plan_text(&f, &plan_with_host("running", before));
        let tip = f.remote_tip();
        fs::write(
            f.main.join(PLAN_PATH),
            plan_with_host("running", Some(after)),
        )
        .unwrap();
        // No footprint is given: the host guard covers every paths land, not only a lead's.
        let refusal = f
            .land(&paths(&[PLAN_PATH]), &config(vec![gate("true")]))
            .unwrap_err();
        assert_eq!(refusal.code, "host-change-refused", "{refusal}");
        assert_eq!(f.remote_tip(), tip);
        assert_eq!(f.local_tip(), tip);
    }
}

#[test]
fn the_admission_commit_that_writes_host_while_turning_a_plan_running_lands() {
    let f = Fixture::new();
    commit_plan_text(&f, &plan_with_host("ready", None));
    fs::write(
        f.main.join(PLAN_PATH),
        plan_with_host("running", Some("machine-a")),
    )
    .unwrap();
    let out = f
        .land(&paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_paths_land_may_change_the_host_of_a_ready_plan_and_keep_the_host_of_a_running_one() {
    let f = Fixture::new();
    commit_plan_text(&f, &plan_with_host("ready", Some("machine-a")));
    fs::write(
        f.main.join(PLAN_PATH),
        plan_with_host("ready", Some("machine-b")),
    )
    .unwrap();
    f.land(&paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap();
    commit_plan_text(&f, &plan_with_host("running", Some("machine-b")));
    let mut text = plan_with_host("running", Some("machine-b"));
    text.push_str("\nA note.\n");
    fs::write(f.main.join(PLAN_PATH), text).unwrap();
    let out = f
        .land(&paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_paths_land_without_a_footprint_does_not_look_at_plan_files() {
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    fs::write(f.main.join(PLAN_PATH), plan_text(&["docs/**"])).unwrap();
    let out = f
        .land(&paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
}

/// The `plan-contract-marker-removed` guard is new, so no existing test exercises it.
#[test]
fn a_land_that_drops_the_plan_v1_marker_from_a_plan_is_refused() {
    let without_marker = plan_text(&["src/**"]).replace("contract: plan-v1\n", "");

    // Paths land removing `contract: plan-v1` from a marked plan refuses before pushing.
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    let tip = f.remote_tip();
    fs::write(f.main.join(PLAN_PATH), &without_marker).unwrap();
    let refusal = f
        .land(&paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "plan-contract-marker-removed", "{refusal}");
    assert!(refusal.detail.contains(PLAN_PATH), "{refusal}");
    assert_eq!(f.remote_tip(), tip);
    assert_eq!(f.local_tip(), tip);

    // Branch land removing `contract: plan-v1` from a marked plan refuses before pushing.
    let f = Fixture::new();
    commit_plan(&f, &["src/**"]);
    let tip = f.remote_tip();
    f.topic("drop-marker", &[(PLAN_PATH, &without_marker)]);
    let refusal = f
        .land(&branch("drop-marker"), &config(vec![gate("true")]))
        .unwrap_err();
    assert_eq!(refusal.code, "plan-contract-marker-removed", "{refusal}");
    assert!(refusal.detail.contains(PLAN_PATH), "{refusal}");
    assert_eq!(f.remote_tip(), tip);
    assert_eq!(f.local_tip(), tip);
    assert_eq!(pins(&f), "");

    // Positive case: a legacy plan without `contract: plan-v1` lands a status edit through paths.
    let f = Fixture::new();
    let legacy_before = without_marker.replace("status: running", "status: pending");
    let legacy_after = without_marker.replace("status: running", "status: done");
    commit_plan_text(&f, &legacy_before);
    fs::write(f.main.join(PLAN_PATH), &legacy_after).unwrap();
    let out = f
        .land(&paths(&[PLAN_PATH]), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join(PLAN_PATH)).unwrap(),
        legacy_after
    );
}

#[test]
fn a_regeneration_with_when_runs_only_when_a_landed_path_matches() {
    for (glob, ran) in [("*.rs", false), ("*.txt", true)] {
        let f = Fixture::new();
        let file = "src.txt";
        f.topic("topic", &[(file, "x\n")]);
        let marker = std::env::temp_dir().join(format!(
            "fgos-regen-when-{}-{}",
            std::process::id(),
            if ran { "ran" } else { "skipped" }
        ));
        let _ = fs::remove_file(&marker);
        let cfg = LandConfig {
            gates: vec![gate("true")],
            regenerate: Some(Regenerate {
                run: format!("touch {}", marker.display()),
                files: vec!["census.txt".into()],
                when: vec![glob.into()],
            }),
        };
        f.land(&branch("topic"), &cfg).unwrap();
        assert_eq!(marker.exists(), ran, "{glob}");
        let _ = fs::remove_file(&marker);
    }
}

#[test]
fn an_attempt_builds_one_candidate_and_regenerates_once() {
    // Owns: one gate candidate per attempt and one regeneration run per attempt. The door's files (the regenerated
    // index, the closed items) and the regenerated files are written into the one candidate, never into a new
    // one, and the regeneration is not run a second time to prove it stable.
    let f = Fixture::new();
    running_plan_with_items(&f);
    stale_index_on_trunk(&f);
    f.topic(
        "rows",
        &[
            (ITEM_C, &item_text(ID_C, "proposed")),
            (PLAN_PATH, &plan_with_sources("done", &CITED)),
            ("src.txt", "topic-src\n"),
        ],
    );
    let runs = f.temp.join("regenerations");
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: format!("echo run >> {}; cp src.txt census.txt", runs.display()),
            files: vec!["census.txt".into()],
            when: Vec::new(),
        }),
    };
    let candidates = std::cell::Cell::new(0);
    let progress = |phase: &str, _: Option<&str>, _: u32| {
        if phase == "candidate" {
            candidates.set(candidates.get() + 1);
        }
    };
    let next = counter(&f);
    let mut with_port = ports(&f.env, &next, 30_000);
    with_port.backlog_index = Some(BacklogPort {
        classify: &classify,
        index: &fixture_index,
        checkpoint: None,
    });
    let out = land_with(
        &branch("rows"),
        &cfg,
        &with_port,
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    )
    .result
    .unwrap();
    assert_eq!(out.retries, 0);
    assert_eq!(candidates.get(), 1, "candidate builds in the attempt");
    assert_eq!(
        fs::read_to_string(&runs).unwrap().lines().count(),
        1,
        "regeneration runs in the attempt"
    );
    let at = |path: &str| git(&f.main, &["show", &format!("{}:{path}", out.main_sha)]);
    assert_eq!(at("census.txt"), "topic-src");
    assert_eq!(
        at(INDEX),
        "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md done\np-cccccccccc-third.md proposed"
    );
}

const ITEM_A: &str = "plans/backlog/p-aaaaaaaaaa-first.md";
const ITEM_B: &str = "plans/backlog/p-bbbbbbbbbb-second.md";
const INDEX: &str = "plans/backlog.md";

const ID_A: &str = "p-aaaaaaaaaa";
const ID_B: &str = "p-bbbbbbbbbb";
const ID_C: &str = "p-cccccccccc";

fn item_text(id: &str, status: &str) -> String {
    format!("---\ncontract: backlog-item-v1\nid: {id}\ntitle: t\nstatus: {status}\npriority: P2\n---\n\n## Why\n\nBecause.\n")
}

fn plan_with_sources(status: &str, sources: &[&str]) -> String {
    let lines: String = sources.iter().map(|s| format!("  - {s}\n")).collect();
    format!("---\ncontract: plan-v1\ntitle: demo\nstatus: {status}\nsource:\n{lines}created: 2026-01-01\n---\n\n# Demo\n")
}

const CITED: [&str; 3] = [
    "p-aaaaaaaaaa",
    "plans/discussions/ds-aaaaaaaaaa-x/DISCUSSION.md",
    "p-bbbbbbbbbb",
];

thread_local! {
    /// The `committing` list of the last index request on this thread: the port boundary's one wiring proof.
    static LAST_COMMITTING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The files the last index request said the land commits, sorted.
fn last_committing() -> Vec<String> {
    let mut seen = LAST_COMMITTING.with(|c| c.borrow().clone());
    seen.sort();
    seen
}

/// Stands in for the classifier the composition root owns: minted `p-<10 base32>`, legacy `p-<8 hex>`,
/// any other `p-` entry invalid, everything else not a backlog reference.
fn classify(src: &str) -> BacklogRef {
    // A legacy id may carry dashes of its own.
    if src.starts_with("wf-") {
        return BacklogRef::Legacy;
    }
    let Some(rest) = src.strip_prefix("p-") else {
        return BacklogRef::NotBacklog;
    };
    if rest.len() == 10 && rest.bytes().all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7')) {
        BacklogRef::Minted
    } else if rest.len() == 8 && rest.bytes().all(|b| b.is_ascii_hexdigit()) {
        BacklogRef::Legacy
    } else {
        BacklogRef::Invalid
    }
}

/// Stands in for the generator: one `<file> <status>` line per item file in the checkout. It records
/// `committing` and refuses a list that holds a glob or a repeat.
fn fixture_index(
    root: &Path,
    committing: &[String],
) -> Result<String, fgos_supervision::land::IndexError> {
    let mut unique = committing.to_vec();
    unique.sort();
    unique.dedup();
    if unique.len() != committing.len() || committing.iter().any(|c| c.contains(['*', '?'])) {
        return Err(format!("committing must be concrete files: {committing:?}").into());
    }
    LAST_COMMITTING.with(|c| *c.borrow_mut() = committing.to_vec());
    let mut names: Vec<_> = fs::read_dir(root.join("plans/backlog"))
        .map_err(|e| e.to_string())?
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut out = String::new();
    for name in names {
        let text = fs::read_to_string(root.join("plans/backlog").join(&name)).unwrap();
        let status = text
            .lines()
            .find_map(|l| l.strip_prefix("status: "))
            .unwrap_or("?");
        out.push_str(&format!("{name} {status}\n"));
    }
    Ok(out)
}

fn changes_outside_runtime(f: &Fixture) -> Vec<String> {
    git(&f.main, &["status", "--porcelain"])
        .lines()
        .filter(|line| !line.contains(".fgos/"))
        .map(|line| line.trim().to_owned())
        .collect()
}

/// A trunk holding a running plan that cites two items (and a discussion path), with an index.
fn running_plan_with_items(f: &Fixture) {
    fs::create_dir_all(f.main.join("plans/backlog")).unwrap();
    fs::create_dir_all(f.main.join("plans/260101-0000-demo")).unwrap();
    fs::write(f.main.join(ITEM_A), item_text(ID_A, "in-flight")).unwrap();
    fs::write(f.main.join(ITEM_B), item_text(ID_B, "proposed")).unwrap();
    fs::write(f.main.join(INDEX), fixture_index(&f.main, &[]).unwrap()).unwrap();
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "plan and items"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
}

fn land_with_index(
    f: &Fixture,
    command: &LandCommand,
) -> Result<fgos_supervision::land::LandOutcome, fgos_supervision::land::LandRefusal> {
    let next = || format!("idx-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    land_with_index_config(f, command, &config(vec![gate("true")]), &next)
}

fn land_with_index_config(
    f: &Fixture,
    command: &LandCommand,
    config: &LandConfig,
    next: &dyn Fn() -> String,
) -> Result<fgos_supervision::land::LandOutcome, fgos_supervision::land::LandRefusal> {
    let mut with_port = ports(&f.env, next, 30_000);
    with_port.backlog_index = Some(BacklogPort {
        classify: &classify,
        index: &fixture_index,
        checkpoint: None,
    });
    land(command, config, &with_port)
}

#[test]
fn landing_a_plan_that_turns_done_commits_its_cited_items_as_done_and_the_regenerated_index() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
    // A lead whose footprint covers only its plan directory still lands: the item and index paths are
    // the door's own writes, and the footprint check reads plan files only.
    let out = land_with_index(&f, &lead_paths(&[PLAN_PATH])).unwrap();
    let mut changed: Vec<_> = git(&f.main, &["show", "--name-only", "--format=", "HEAD"])
        .lines()
        .map(str::to_owned)
        .collect();
    changed.sort();
    let mut expected = vec![INDEX, ITEM_A, ITEM_B, PLAN_PATH];
    expected.sort();
    assert_eq!(changed, expected);
    // The index generator is told the plan and the closed items, and nothing else.
    assert_eq!(last_committing(), vec![PLAN_PATH, ITEM_A, ITEM_B]);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_A)).unwrap(),
        item_text(ID_A, "done")
    );
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_B)).unwrap(),
        item_text(ID_B, "done")
    );
    assert_eq!(
        fs::read_to_string(f.main.join(INDEX)).unwrap(),
        "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md done\n"
    );
    // Runtime state under .fgos/ (the lock directories) is not a change of the checkout.
    assert_eq!(changes_outside_runtime(&f), Vec::<String>::new());
}

#[test]
fn a_plan_land_that_turns_done_commits_only_the_named_paths_and_leaves_untracked_report_siblings_untracked(
) {
    let f = Fixture::new();
    running_plan_with_items(&f);
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
    let reports = "plans/260101-0000-demo/reports";
    fs::create_dir_all(f.main.join(reports).join("sub")).unwrap();
    fs::write(f.main.join(reports).join("note.md"), "note\n").unwrap();
    fs::write(f.main.join(reports).join("sub/x.md"), "x\n").unwrap();
    let files = [format!("{reports}/note.md"), format!("{reports}/sub/x.md")];
    let out = land_with_index(&f, &lead_paths(&[PLAN_PATH])).unwrap();
    for path in &files {
        assert!(!out.landed_paths.contains(path), "{path} was not named");
        assert_eq!(git(&f.main, &["ls-files", path]).trim(), "");
        assert!(git(&f.main, &["status", "--porcelain", "--", path]).starts_with("??"));
    }
    // Naming the directory lands both.
    let glob = format!("{reports}/**");
    let out = land_with_index(&f, &lead_paths(&[&glob])).unwrap();
    for path in &files {
        assert!(
            out.landed_paths.contains(path),
            "{path} is named by the glob"
        );
        assert_eq!(git(&f.main, &["ls-files", path]).trim(), path);
    }
}

#[test]
fn a_plan_citing_an_item_that_has_no_file_is_refused_with_nothing_committed_or_changed() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let done = plan_with_sources("done", &["p-aaaaaaaaaa", "p-cccccccccc"]);
    fs::write(f.main.join(PLAN_PATH), &done).unwrap();
    let tip = f.remote_tip();
    let refusal = land_with_index(&f, &paths(&[PLAN_PATH])).unwrap_err();
    assert_eq!(refusal.code, "land-backlog-item-missing", "{refusal}");
    assert!(refusal.detail.contains("p-cccccccccc"), "{refusal}");
    assert_eq!(f.remote_tip(), tip);
    assert_eq!(f.local_tip(), tip);
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_A)).unwrap(),
        item_text(ID_A, "in-flight")
    );
    assert_eq!(fs::read_to_string(f.main.join(PLAN_PATH)).unwrap(), done);
    // Runtime state under .fgos/ (the merge-slot lock) is not a caller change.
    let status = git(&f.main, &["status", "--porcelain"]);
    let changes: Vec<_> = status
        .lines()
        .filter(|line| !line.contains(".fgos/"))
        .map(str::trim)
        .collect();
    assert_eq!(changes, vec![format!("M {PLAN_PATH}")]);
}

#[test]
fn a_legacy_id_does_not_match_the_file_of_a_longer_id_that_it_prefixes() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let longer = "plans/backlog/wf-foo-bar-x.md";
    fs::write(f.main.join(longer), item_text("wf-foo-bar", "proposed")).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "longer legacy item"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    let done = plan_with_sources("done", &["wf-foo"]);
    fs::write(f.main.join(PLAN_PATH), &done).unwrap();
    // A legacy id that names no item is not an item the door closes: the plan lands with the index
    // (which now lists the longer id's row) and the longer id's item is left as it was.
    land_with_index(&f, &paths(&[PLAN_PATH])).unwrap();
    assert_eq!(changed_in_head(&f), vec![PLAN_PATH, INDEX]);
    assert_eq!(
        fs::read_to_string(f.main.join(longer)).unwrap(),
        item_text("wf-foo-bar", "proposed")
    );
}

#[test]
fn a_plan_land_that_is_not_a_turn_to_done_touches_no_item() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let head = |f: &Fixture| git(&f.main, &["show", "--name-only", "--format=", "HEAD"]);
    // Still running: an edit that is not a transition. The door still asks the generator, with the plan
    // as the committed file, and no item changes.
    let running = plan_with_sources("running", &CITED) + "\nNote.\n";
    fs::write(f.main.join(PLAN_PATH), running).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH])).unwrap();
    assert_eq!(head(&f).trim(), PLAN_PATH);
    assert_eq!(last_committing(), vec![PLAN_PATH]);
    // Already done at the tip: a later edit of the done plan changes no item.
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH])).unwrap();
    fs::write(f.main.join(ITEM_A), item_text(ID_A, "in-flight")).unwrap();
    git(&f.main, &["commit", "-qam", "reopen"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    let more = plan_with_sources("done", &CITED) + "\nMore.\n";
    fs::write(f.main.join(PLAN_PATH), more).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH])).unwrap();
    // No item changes; the index (stale since the reopen) is the one extra file the commit carries.
    assert_eq!(changed_in_head(&f), vec![PLAN_PATH, INDEX]);
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_A)).unwrap(),
        item_text(ID_A, "in-flight")
    );
    assert_eq!(
        fs::read_to_string(f.main.join(INDEX)).unwrap(),
        "p-aaaaaaaaaa-first.md in-flight\np-bbbbbbbbbb-second.md done\n"
    );
}

const ITEM_C: &str = "plans/backlog/p-cccccccccc-third.md";
const DISCUSSION_PATH: &str = "plans/discussions/ds-aaaaaaaaaa-x/DISCUSSION.md";
const THREE_ROWS: &str =
    "p-aaaaaaaaaa-first.md in-flight\np-bbbbbbbbbb-second.md proposed\np-cccccccccc-third.md proposed";

/// Leaves the trunk's committed index stale, so a land that regenerates it shows in its commit.
fn stale_index_on_trunk(f: &Fixture) {
    fs::write(f.main.join(INDEX), "stale\n").unwrap();
    git(&f.main, &["commit", "-qam", "stale index"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
}

#[test]
fn a_paths_land_of_one_new_row_commits_that_file_and_the_regenerated_index_only() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    fs::write(f.main.join(ITEM_C), item_text(ID_C, "proposed")).unwrap();
    land_with_index(&f, &paths(&[ITEM_C])).unwrap();
    assert_eq!(changed_in_head(&f), vec![INDEX, ITEM_C]);
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{INDEX}")]),
        THREE_ROWS
    );
    assert_eq!(changes_outside_runtime(&f), Vec::<String>::new());
}

#[test]
fn a_paths_land_of_a_discussion_commits_the_regenerated_index() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    stale_index_on_trunk(&f);
    let full = f.main.join(DISCUSSION_PATH);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(&full, "---\ntitle: d\n---\n").unwrap();
    land_with_index(&f, &paths(&[DISCUSSION_PATH])).unwrap();
    assert_eq!(changed_in_head(&f), vec![INDEX, DISCUSSION_PATH]);
    assert_eq!(
        fs::read_to_string(f.main.join(INDEX)).unwrap(),
        "p-aaaaaaaaaa-first.md in-flight\np-bbbbbbbbbb-second.md proposed\n"
    );
}

#[test]
fn a_paths_land_that_touches_no_index_feeding_path_leaves_the_index_alone() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    stale_index_on_trunk(&f);
    fs::write(f.main.join("a"), "changed\n").unwrap();
    land_with_index(&f, &paths(&["a"])).unwrap();
    assert_eq!(changed_in_head(&f), vec!["a"]);
    assert_eq!(last_committing(), Vec::<String>::new());
    assert_eq!(fs::read_to_string(f.main.join(INDEX)).unwrap(), "stale\n");
}

#[test]
fn a_paths_land_carrying_a_hand_edited_index_commits_the_generators_bytes() {
    let two_rows = "p-aaaaaaaaaa-first.md in-flight\np-bbbbbbbbbb-second.md proposed";
    for scope in [INDEX, "plans"] {
        let f = Fixture::new();
        running_plan_with_items(&f);
        stale_index_on_trunk(&f);
        fs::write(f.main.join(INDEX), "hand edit\n").unwrap();
        land_with_index(&f, &paths(&[scope])).unwrap();
        assert_eq!(
            git(&f.main, &["show", &format!("HEAD:{INDEX}")]),
            two_rows,
            "scope {scope}"
        );
        assert_eq!(
            fs::read_to_string(f.main.join(INDEX)).unwrap().trim(),
            two_rows,
            "scope {scope}: the working tree holds the generator's bytes too"
        );
    }
}

fn row_branch_command() -> LandCommand {
    LandCommand {
        // The footprint omits the index: the door's index write is not a branch edit.
        footprint: Some(vec![
            "plans/260101-0000-demo/**".into(),
            "plans/backlog/**".into(),
        ]),
        ..branch("rows")
    }
}

#[test]
fn a_branch_land_that_changes_a_plan_status_and_adds_a_row_commits_the_regenerated_index() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    stale_index_on_trunk(&f);
    f.topic(
        "rows",
        &[
            (ITEM_C, &item_text(ID_C, "proposed")),
            (PLAN_PATH, &plan_with_sources("done", &CITED)),
        ],
    );
    let out = land_with_index_config(
        &f,
        &row_branch_command(),
        &config(vec![gate("true")]),
        &counter(&f),
    )
    .unwrap();
    // The plan turns done, so the door closes its two cited items in the merge result too.
    assert_eq!(
        git(&f.main, &["show", &format!("{}:{INDEX}", out.main_sha)]),
        "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md done\np-cccccccccc-third.md proposed"
    );
    assert_eq!(changes_outside_runtime(&f), Vec::<String>::new());
}

#[test]
fn a_branch_land_whose_only_feeding_change_is_a_plan_turning_done_closes_its_cited_items() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic("rows", &[(PLAN_PATH, &plan_with_sources("done", &CITED))]);
    let out = land_with_index_config(
        &f,
        &row_branch_command(),
        &config(vec![gate("true")]),
        &counter(&f),
    )
    .unwrap();
    let at = |path: &str| git(&f.main, &["show", &format!("{}:{path}", out.main_sha)]);
    assert_eq!(at(ITEM_A).trim(), item_text(ID_A, "done").trim());
    assert_eq!(at(ITEM_B).trim(), item_text(ID_B, "done").trim());
    assert_eq!(
        at(INDEX),
        "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md done"
    );
    assert_eq!(changes_outside_runtime(&f), Vec::<String>::new());
}

#[test]
fn a_branch_land_whose_only_feeding_change_is_a_plan_status_edit_regenerates_the_index() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    stale_index_on_trunk(&f);
    f.topic(
        "rows",
        &[(
            PLAN_PATH,
            &(plan_with_sources("running", &CITED) + "\nNote.\n"),
        )],
    );
    let out = land_with_index_config(
        &f,
        &row_branch_command(),
        &config(vec![gate("true")]),
        &counter(&f),
    )
    .unwrap();
    let at = |path: &str| git(&f.main, &["show", &format!("{}:{path}", out.main_sha)]);
    assert_eq!(
        at(INDEX),
        "p-aaaaaaaaaa-first.md in-flight\np-bbbbbbbbbb-second.md proposed"
    );
    assert_eq!(at(ITEM_A).trim(), item_text(ID_A, "in-flight").trim());
}

#[test]
fn a_branch_land_replaces_the_index_bytes_the_branch_itself_edited() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic(
        "rows",
        &[
            (ITEM_C, &item_text(ID_C, "proposed")),
            (INDEX, "branch hand edit\n"),
        ],
    );
    let out = land_with_index_config(
        &f,
        &row_branch_command(),
        &config(vec![gate("true")]),
        &counter(&f),
    )
    .unwrap();
    assert_eq!(
        git(&f.main, &["show", &format!("{}:{INDEX}", out.main_sha)]),
        THREE_ROWS
    );
}

#[test]
fn a_branch_land_that_touches_no_index_feeding_path_leaves_the_index_alone() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    stale_index_on_trunk(&f);
    f.topic("rows", &[("src-one.txt", "one\n")]);
    let out = land_with_index_config(
        &f,
        &branch("rows"),
        &config(vec![gate("true")]),
        &counter(&f),
    )
    .unwrap();
    assert_eq!(
        git(&f.main, &["show", &format!("{}:{INDEX}", out.main_sha)]),
        "stale"
    );
}

#[test]
fn a_paths_land_naming_a_directory_does_not_commit_a_hand_edited_index_the_door_did_not_write() {
    // No plans/backlog directory: the door writes nothing, so the index stays the caller's uncommitted bytes.
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("plans")).unwrap();
    fs::write(f.main.join(INDEX), "committed\n").unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "index"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    fs::write(f.main.join(INDEX), "hand edit\n").unwrap();
    fs::write(f.main.join("plans/notes.md"), "notes\n").unwrap();
    land_with_index(&f, &paths(&["plans"])).unwrap();
    assert_eq!(changed_in_head(&f), vec!["plans/notes.md"]);
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{INDEX}")]),
        "committed"
    );
}

#[test]
fn a_branch_land_editing_the_index_outside_its_footprint_is_refused_when_the_door_does_not_write_it(
) {
    let f = Fixture::new();
    f.topic("topic", &[(INDEX, "branch hand edit\n")]);
    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["src/**".into()]);
    let refusal = land_with_index(&f, &cmd).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
}

#[test]
fn a_conflict_in_the_index_the_door_does_not_regenerate_is_refused_as_an_undeclared_conflict() {
    let f = Fixture::new();
    f.topic("topic", &[(INDEX, "topic\n")]);
    fs::create_dir_all(f.other.join("plans")).unwrap();
    f.move_remote(INDEX, "trunk\n");
    let refusal = land_with_index(&f, &branch("topic")).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
}

#[test]
fn a_conflicted_index_the_generator_settled_to_targets_bytes_lands_when_no_when_matches() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic(
        "rows",
        &[
            (
                PLAN_PATH,
                &(plan_with_sources("running", &CITED) + "\nNote.\n"),
            ),
            (INDEX, "stale branch index\n"),
        ],
    );
    git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
    fs::write(f.other.join(ITEM_B), item_text(ID_B, "in-flight")).unwrap();
    let expected_index = fixture_index(&f.other, &[]).unwrap();
    fs::write(f.other.join(INDEX), &expected_index).unwrap();
    git(&f.other, &["add", "."]);
    git(
        &f.other,
        &["commit", "-qm", "trunk updates item b and index"],
    );
    git(&f.other, &["push", "-q", "origin", "trunk"]);

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "true".into(),
            files: vec!["*.rs".into()],
            when: vec!["src/**".into()],
        }),
    };
    let out = land_with_index_config(&f, &row_branch_command(), &cfg, &counter(&f)).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        git(&f.main, &["show", &format!("{}:{INDEX}", out.main_sha)]),
        expected_index.trim_end()
    );
    assert!(git(&f.main, &["show", &format!("{}:{PLAN_PATH}", out.main_sha)]).contains("Note."));
}

#[test]
fn a_conflict_in_a_door_written_row_file_prose_still_refuses_when_regenerated_bytes_differ() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic(
        "rows",
        &[
            (PLAN_PATH, &plan_with_sources("done", &CITED)),
            (ITEM_A, &(item_text(ID_A, "in-flight") + "\nbranch prose\n")),
        ],
    );
    git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
    fs::write(
        f.other.join(ITEM_A),
        format!("{}\ntrunk prose\n", item_text(ID_A, "in-flight")),
    )
    .unwrap();
    git(&f.other, &["add", "."]);
    git(&f.other, &["commit", "-qm", "trunk prose"]);
    git(&f.other, &["push", "-q", "origin", "trunk"]);
    let before = f.remote_tip();

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "true".into(),
            files: vec!["plans/backlog/**".into()],
            when: Vec::new(),
        }),
    };
    let refusal =
        land_with_index_config(&f, &row_branch_command(), &cfg, &counter(&f)).unwrap_err();
    assert_eq!(refusal.code, "land-conflict-aborted");
    assert!(refusal.detail.starts_with(ITEM_A), "{}", refusal.detail);
    assert_eq!(f.remote_tip(), before);
}

fn counter(f: &Fixture) -> impl Fn() -> String + '_ {
    move || format!("idx-{}", f.ids.fetch_add(1, Ordering::Relaxed))
}

#[test]
fn a_local_commit_that_stays_after_a_failed_push_keeps_the_items_it_holds_done_in_the_tree() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
    // The remote disappears after the gates: the push has no answer and the commit stays.
    let vanish = format!("mv {r} {r}.gone", r = f.remote.display());
    let next = counter(&f);
    let refusal = land_with_index_config(
        &f,
        &lead_paths(&[PLAN_PATH]),
        &config(vec![gate(&vanish)]),
        &next,
    )
    .unwrap_err();
    for item in [ITEM_A, ITEM_B] {
        let committed = git(&f.main, &["show", &format!("HEAD:{item}")]);
        let working = fs::read_to_string(f.main.join(item)).unwrap();
        assert_eq!(
            working.trim(),
            committed.trim(),
            "{item} after {refusal}: HEAD and the tree agree"
        );
    }
}

#[test]
fn a_cited_item_with_uncommitted_edits_is_refused_and_keeps_them() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let edited = item_text(ID_A, "in-flight") + "\nMy own notes.\n";
    fs::write(f.main.join(ITEM_A), &edited).unwrap();
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
    let tip = f.local_tip();
    let refusal = land_with_index(&f, &lead_paths(&[PLAN_PATH])).unwrap_err();
    assert_eq!(refusal.code, "land-backlog-item-dirty", "{refusal}");
    assert_eq!(f.local_tip(), tip);
    assert_eq!(fs::read_to_string(f.main.join(ITEM_A)).unwrap(), edited);
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_B)).unwrap(),
        item_text(ID_B, "proposed")
    );
}

#[test]
fn a_repeat_land_after_an_interrupted_one_commits_items_already_marked_done_in_the_tree() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    // What a crash between the door's writes and the commit leaves: items done in the tree only.
    fs::write(f.main.join(ITEM_A), item_text(ID_A, "done")).unwrap();
    fs::write(f.main.join(INDEX), "stale\n").unwrap();
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
    land_with_index(&f, &lead_paths(&[PLAN_PATH])).unwrap();
    for item in [ITEM_A, ITEM_B] {
        assert_eq!(
            git(&f.main, &["show", &format!("HEAD:{item}")]),
            item_text(if item == ITEM_A { ID_A } else { ID_B }, "done").trim(),
            "{item}"
        );
    }
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{INDEX}")]),
        "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md done"
    );
    assert_eq!(changes_outside_runtime(&f), Vec::<String>::new());
}

#[test]
fn a_source_that_looks_like_a_backlog_id_but_is_not_minted_is_refused_while_other_shapes_pass() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let bad = plan_with_sources("done", &["p-aaaaaaaaaa", "p-short"]);
    fs::write(f.main.join(PLAN_PATH), &bad).unwrap();
    let refusal = land_with_index(&f, &paths(&[PLAN_PATH])).unwrap_err();
    assert_eq!(refusal.code, "land-plan-source-invalid", "{refusal}");
    assert!(refusal.detail.contains("p-short"), "{refusal}");
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_A)).unwrap(),
        item_text(ID_A, "in-flight")
    );
    // A legacy-shaped id is not an item the door closes.
    let legacy = plan_with_sources("done", &["p-aaaaaaaaaa", "pbi-12", "legacy-7"]);
    fs::write(f.main.join(PLAN_PATH), legacy).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH])).unwrap();
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{ITEM_A}")]),
        item_text(ID_A, "done").trim()
    );
}

#[test]
fn a_dropped_cited_item_is_left_as_it_is() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let dropped = "plans/backlog/p-cccccccccc-third.md";
    fs::write(f.main.join(dropped), item_text(ID_C, "dropped")).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "dropped item"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    let sources = ["p-aaaaaaaaaa", "p-cccccccccc"];
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &sources)).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH])).unwrap();
    assert_eq!(
        fs::read_to_string(f.main.join(dropped)).unwrap(),
        item_text(ID_C, "dropped")
    );
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_A)).unwrap(),
        item_text(ID_A, "done")
    );
}

fn changed_in_head(f: &Fixture) -> Vec<String> {
    let mut changed: Vec<_> = git(&f.main, &["show", "--name-only", "--format=", "HEAD"])
        .lines()
        .map(str::to_owned)
        .collect();
    changed.sort();
    changed
}

#[test]
fn a_plan_turning_done_whose_cited_items_are_all_done_still_commits_the_regenerated_index() {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("plans/backlog")).unwrap();
    fs::create_dir_all(f.main.join("plans/260101-0000-demo")).unwrap();
    fs::write(f.main.join(ITEM_A), item_text(ID_A, "done")).unwrap();
    fs::write(f.main.join(ITEM_B), item_text(ID_B, "dropped")).unwrap();
    fs::write(f.main.join(INDEX), "stale\n").unwrap();
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "plan and settled items"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
    land_with_index(&f, &lead_paths(&[PLAN_PATH])).unwrap();
    assert_eq!(changed_in_head(&f), vec![PLAN_PATH, INDEX]);
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{INDEX}")]),
        "p-aaaaaaaaaa-first.md done\np-bbbbbbbbbb-second.md dropped"
    );
}

#[test]
fn a_legacy_id_that_names_an_item_file_is_closed_and_a_malformed_p_entry_is_refused() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let legacy = "plans/backlog/p-0123abcd-legacy.md";
    fs::write(f.main.join(legacy), item_text("p-0123abcd", "proposed")).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "legacy item"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    let bad = plan_with_sources("done", &["p-0123abcd", "p-XYZ"]);
    fs::write(f.main.join(PLAN_PATH), &bad).unwrap();
    let refusal = land_with_index(&f, &paths(&[PLAN_PATH])).unwrap_err();
    assert_eq!(refusal.code, "land-plan-source-invalid", "{refusal}");
    assert!(refusal.detail.contains("p-XYZ"), "{refusal}");
    let good = plan_with_sources("done", &["p-0123abcd"]);
    fs::write(f.main.join(PLAN_PATH), good).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH])).unwrap();
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{legacy}")]),
        item_text("p-0123abcd", "done").trim()
    );
}

#[test]
fn an_item_the_caller_names_lands_with_the_caller_bytes_set_to_done() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let edited = item_text(ID_A, "in-flight") + "\nMy own notes.\n";
    fs::write(f.main.join(ITEM_A), &edited).unwrap();
    let plan = plan_with_sources("done", &["p-aaaaaaaaaa"]);
    fs::write(f.main.join(PLAN_PATH), plan).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH, ITEM_A])).unwrap();
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{ITEM_A}")]),
        (item_text(ID_A, "done") + "\nMy own notes.\n").trim()
    );
    assert_eq!(last_committing(), vec![PLAN_PATH, ITEM_A]);
}

#[test]
fn a_new_item_landed_together_with_the_plan_that_cites_it_is_closed_in_the_same_commit() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let new_item = "plans/backlog/p-cccccccccc-third.md";
    fs::write(f.main.join(new_item), item_text(ID_C, "proposed")).unwrap();
    let plan = plan_with_sources("done", &["p-cccccccccc"]);
    fs::write(f.main.join(PLAN_PATH), plan).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH, new_item])).unwrap();
    assert_eq!(
        git(&f.main, &["show", &format!("HEAD:{new_item}")]),
        item_text(ID_C, "done").trim()
    );
}

#[test]
fn a_glob_in_the_paths_reaches_the_index_as_the_files_it_matches() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let new_item = "plans/backlog/p-cccccccccc-third.md";
    fs::write(f.main.join(new_item), item_text(ID_C, "proposed")).unwrap();
    let plan = plan_with_sources("done", &["p-aaaaaaaaaa"]);
    fs::write(f.main.join(PLAN_PATH), plan).unwrap();
    land_with_index(&f, &paths(&[PLAN_PATH, "plans/backlog/p-c*.md"])).unwrap();
    assert_eq!(last_committing(), vec![PLAN_PATH, ITEM_A, new_item]);
}

#[test]
fn branch_land_removes_clean_worktree() {
    let f = Fixture::new();

    let clean_wt = f.temp.join("clean-worktree");
    git(
        &f.main,
        &[
            "worktree",
            "add",
            clean_wt.to_str().unwrap(),
            "-b",
            "topic-clean",
        ],
    );
    fs::write(clean_wt.join("file-clean.txt"), "clean-content\n").unwrap();
    git(&clean_wt, &["add", "."]);
    git(&clean_wt, &["commit", "-qm", "clean branch commit"]);

    let clean_path_lossy = clean_wt.to_string_lossy().to_string();
    let passed_targets = std::cell::RefCell::new(Vec::new());

    let fake_remove = |path: &Path, target: &str| -> Result<(), String> {
        passed_targets
            .borrow_mut()
            .push((path.to_string_lossy().to_string(), target.to_string()));
        if path == clean_wt {
            Ok(())
        } else {
            Err("unknown-worktree".to_string())
        }
    };

    let next = || format!("rm-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut ports_clean = ports(&f.env, &next, 30_000);
    ports_clean.worktree_removal = Some(&fake_remove);

    let clean_outcome = land(
        &branch("topic-clean"),
        &config(vec![gate("true")]),
        &ports_clean,
    )
    .unwrap();
    assert_eq!(
        clean_outcome.worktrees_removed,
        vec![clean_path_lossy.clone()]
    );
    assert!(clean_outcome.worktrees_kept.is_empty());
    assert!(clean_outcome.worktree_list_error.is_none());

    let targets = passed_targets.into_inner();
    assert_eq!(targets.len(), 1);
    assert_eq!(
        targets[0],
        (clean_path_lossy, "refs/heads/trunk".to_string())
    );
}

#[test]
fn branch_land_keeps_dirty_worktree() {
    let f = Fixture::new();

    let dirty_wt = f.temp.join("dirty-worktree");
    git(
        &f.main,
        &[
            "worktree",
            "add",
            dirty_wt.to_str().unwrap(),
            "-b",
            "topic-dirty",
        ],
    );
    fs::write(dirty_wt.join("file-dirty.txt"), "dirty-content\n").unwrap();
    git(&dirty_wt, &["add", "."]);
    git(&dirty_wt, &["commit", "-qm", "dirty branch commit"]);
    fs::write(dirty_wt.join("uncommitted.txt"), "dirty changes\n").unwrap();

    let dirty_path_lossy = dirty_wt.to_string_lossy().to_string();
    let passed_targets = std::cell::RefCell::new(Vec::new());

    let fake_remove = |path: &Path, target: &str| -> Result<(), String> {
        passed_targets
            .borrow_mut()
            .push((path.to_string_lossy().to_string(), target.to_string()));
        if path == dirty_wt {
            Err("worktree-dirty-preserved".to_string())
        } else {
            Err("unknown-worktree".to_string())
        }
    };

    let next_dirty = || format!("rm-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut ports_dirty = ports(&f.env, &next_dirty, 30_000);
    ports_dirty.worktree_removal = Some(&fake_remove);

    let dirty_outcome = land(
        &branch("topic-dirty"),
        &config(vec![gate("true")]),
        &ports_dirty,
    )
    .unwrap();
    assert!(dirty_outcome.worktrees_removed.is_empty());
    assert_eq!(dirty_outcome.worktrees_kept.len(), 1);
    assert_eq!(dirty_outcome.worktrees_kept[0].path, dirty_path_lossy);
    assert_eq!(
        dirty_outcome.worktrees_kept[0].code,
        "worktree-dirty-preserved"
    );
    assert!(dirty_outcome.worktree_list_error.is_none());

    let targets = passed_targets.into_inner();
    assert_eq!(targets.len(), 1);
    assert_eq!(
        targets[0],
        (dirty_path_lossy, "refs/heads/trunk".to_string())
    );
}

#[test]
fn paths_land_removes_nothing() {
    let f = Fixture::new();

    let passed_targets = std::cell::RefCell::new(Vec::new());
    let fake_remove = |path: &Path, target: &str| -> Result<(), String> {
        passed_targets
            .borrow_mut()
            .push((path.to_string_lossy().to_string(), target.to_string()));
        Ok(())
    };

    let next_paths = || format!("rm-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut ports_paths = ports(&f.env, &next_paths, 30_000);
    ports_paths.worktree_removal = Some(&fake_remove);

    fs::write(f.main.join("a"), "paths-landed-content\n").unwrap();
    let paths_outcome = land(&paths(&["a"]), &config(vec![gate("true")]), &ports_paths).unwrap();
    assert!(paths_outcome.worktrees_removed.is_empty());
    assert!(paths_outcome.worktrees_kept.is_empty());
    assert!(paths_outcome.worktree_list_error.is_none());
    assert!(passed_targets.into_inner().is_empty());
}

#[test]
fn branch_land_worktree_listing_failure_is_reported_without_failing_land() {
    let f = Fixture::new();

    let clean_wt = f.temp.join("clean-worktree");
    git(
        &f.main,
        &[
            "worktree",
            "add",
            clean_wt.to_str().unwrap(),
            "-b",
            "topic-fail-list",
        ],
    );
    fs::write(clean_wt.join("file-fail.txt"), "fail-content\n").unwrap();
    git(&clean_wt, &["add", "."]);
    git(&clean_wt, &["commit", "-qm", "fail branch commit"]);

    let removed_called = std::cell::Cell::new(false);
    let fake_remove = |_path: &Path, _target: &str| -> Result<(), String> {
        removed_called.set(true);
        Ok(())
    };

    let next = || format!("rm-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut ports = ports(&f.env, &next, 30_000);
    ports.worktree_removal = Some(&fake_remove);

    // Temporarily rename .git in main checkout so list_worktrees fails
    let git_dir = f.main.join(".git");
    let git_dir_bak = f.main.join(".git.bak");
    fs::rename(&git_dir, &git_dir_bak).unwrap();

    let mut outcome = LandOutcome {
        main_sha: "test-sha".to_string(),
        landed_paths: vec!["file-fail.txt".to_string()],
        retries: 0,
        gates_run: vec!["true".to_string()],
        gate_reports: Vec::new(),
        worktrees_removed: Vec::new(),
        worktrees_kept: Vec::new(),
        worktree_list_error: None,
        push_record_warning: None,
        checkout_warning: None,
        retained_note: None,
        branch_deleted: None,
        branch_kept: None,
        widens_settled: Vec::new(),
        widens_dropped: Vec::new(),
        files_settled: Vec::new(),
        checkpoint_rendered: Vec::new(),
        checkpoint_deferred: Vec::new(),
        checkpoint_warning: None,
        slot_held_ms: 0,
        slot_wait_ms: 0,
        tail_ms: 0,
        gate_ms: Vec::new(),
        tail_steps: Vec::new(),
        outside_steps: Vec::new(),
        gates_reused: Vec::new(),
        gates_slotted: Vec::new(),
        journal_entries: 0,
        load_1m_centi: None,
    };

    clean_landed_worktree(&ports, "topic-fail-list", "trunk", &mut outcome);

    // Restore .git so fixture cleanup succeeds
    fs::rename(&git_dir_bak, &git_dir).unwrap();

    assert!(outcome.worktrees_removed.is_empty());
    assert!(outcome.worktrees_kept.is_empty());
    assert_eq!(
        outcome.worktree_list_error.as_deref(),
        Some("git-command-failed")
    );
    assert!(!removed_called.get());
}

#[test]
fn a_literal_declared_directory_is_compared_beneath_it_next_to_a_glob_entry() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[("gen/a/b.txt", "topic-b\n"), ("src.txt", "src\n")],
    );
    f.move_remote("trunk-only.txt", "trunk\n");

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "mkdir -p gen/a && echo regenerated > gen/a/b.txt && echo fresh > gen/a/new.txt"
                .into(),
            files: vec!["gen".into(), "x/**".into()],
            when: Vec::new(),
        }),
    };
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("gen/a/b.txt")).unwrap(),
        "regenerated\n"
    );
    assert_eq!(
        fs::read_to_string(f.main.join("gen/a/new.txt")).unwrap(),
        "fresh\n"
    );
}

#[test]
fn a_land_that_changes_a_model_file_commits_the_regenerated_view_in_the_same_commit() {
    let f = Fixture::new();
    f.topic(
        "topic",
        &[("packages/component-authority/model/a.json", "{\"v\":2}\n")],
    );
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "mkdir -p docs && cp packages/component-authority/model/a.json docs/view.md"
                .into(),
            files: vec!["docs/view.md".into()],
            when: vec!["packages/component-authority/model/**".into()],
        }),
    };
    let before = f.remote_tip();
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        fs::read_to_string(f.main.join("docs/view.md")).unwrap(),
        "{\"v\":2}\n"
    );
    // The view reaches the trunk in the same landing as the model change, never as a later one.
    let mut changed: Vec<_> = git(
        &f.main,
        &[
            "diff",
            "--name-only",
            &format!("{before}..{}", out.main_sha),
        ],
    )
    .lines()
    .map(str::to_owned)
    .collect();
    changed.sort();
    assert_eq!(
        changed,
        ["docs/view.md", "packages/component-authority/model/a.json"]
    );
}

#[test]
fn a_symlinked_directory_under_a_walk_origin_refuses_naming_the_path() {
    let f = Fixture::new();
    f.topic("topic", &[("src.txt", "src\n")]);
    f.move_remote("trunk-only.txt", "trunk\n");

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "mkdir -p ../real-gen && echo x > ../real-gen/a.txt && ln -s ../real-gen gen"
                .into(),
            files: vec!["gen/*.txt".into()],
            when: Vec::new(),
        }),
    };
    let refusal = f.land(&branch("topic"), &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-regenerate-failed");
    assert!(
        refusal.detail.contains("gen"),
        "must name the symlinked path: {}",
        refusal.detail
    );
}

/// An attempt of `writer` that ended with its candidate kept: prepared, settled as abandoned, never
/// acknowledged, so the chain is finished and its candidate worktree is still on disk.
fn leave_kept_attempt(f: &Fixture, writer: &str, id: &str, topic: &str) {
    let session = prepare_for(f, writer, id, topic, "refs/heads/trunk", f.local_tip());
    drop(session);
    f.env
        .driver
        .recover_land_within(&f.env.repo, vec![], writer, id, 0)
        .unwrap();
}

/// Prepares a candidate for `writer` merging a fresh topic into `destination`.
fn prepare_for(
    f: &Fixture,
    writer: &str,
    id: &str,
    topic: &str,
    destination: &str,
    target: String,
) -> fgos_git::LandSession {
    use fgos_git::{wal, LandRequest};
    f.topic(topic, &[("b", topic)]);
    let request = LandRequest {
        source: git(&f.main, &["rev-parse", &format!("refs/heads/{topic}")]),
        target,
        destination: destination.into(),
        message: format!("{topic} kept"),
        squash: false,
        footprint: Some(vec![]),
        subtree: None,
        files: vec![],
    };
    f.env
        .driver
        .prepare_land(
            &f.env.repo,
            vec![],
            &request,
            writer,
            id,
            &wal::OsFileSystem,
            0,
        )
        .unwrap()
}

/// A delivered land of `writer` (journal ends in a Land outcome) whose consumer never acknowledged it, so
/// its candidate worktree and pins are still held. It lands on a side branch so the trunk stays put.
fn leave_delivered_chain(f: &Fixture, writer: &str, id: &str, topic: &str) {
    use fgos_git::{wal, LandEvidence};
    let side = format!("side-{id}");
    git(&f.main, &["branch", &side, &f.local_tip()]);
    let target = git(&f.main, &["rev-parse", &format!("refs/heads/{side}")]);
    let mut session = prepare_for(f, writer, id, topic, &format!("refs/heads/{side}"), target);
    let c = session.candidate().unwrap().clone();
    let evidence = LandEvidence {
        source: c.source,
        target: c.target,
        candidate: c.candidate,
        tree_digest: c.tree_digest,
        evidence_digest: "fixture-run".into(),
    };
    f.env
        .driver
        .publish_land(&f.env.repo, &mut session, &evidence, &wal::OsFileSystem, 0)
        .unwrap();
    drop(session);
    git(&f.main, &["checkout", "-q", "trunk"]);
}

/// The retained chains whose candidate worktree is still on disk.
fn retained_with_worktree(f: &Fixture) -> Vec<String> {
    let listing = f.env.driver.list_retained_land(&f.env.repo, 4096).unwrap();
    let mut ids: Vec<String> = listing["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["worktreePresent"] == true)
        .map(|c| c["operationId"].as_str().unwrap().to_owned())
        .collect();
    ids.sort();
    ids
}

/// Owns the land door's closing step: a land frees the finished candidates earlier lands left, whether the
/// chain was delivered or abandoned and whether its writer is proven dead or is the caller itself, keeps a
/// writer not proven dead, and itself succeeds.
#[test]
fn a_land_frees_finished_candidates_of_dead_writers_and_its_own_and_keeps_a_live_writers() {
    let f = Fixture::new();
    leave_delivered_chain(&f, "dead-one", "kept-dead-delivered", "left-delivered");
    leave_kept_attempt(&f, "dead-two", "kept-dead-abandoned", "left-abandoned");
    leave_kept_attempt(&f, "fixture", "kept-own", "left-own");
    leave_kept_attempt(&f, "live-other", "kept-live", "left-live");
    assert_eq!(retained_with_worktree(&f).len(), 4);
    let listing = f.env.driver.list_retained_land(&f.env.repo, 4096).unwrap();
    let live_row = listing["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["operationId"] == "kept-live")
        .unwrap();
    assert_eq!(
        live_row["pins"],
        serde_json::json!([
            "refs/fgos/git-operations/kept-live/candidate",
            "refs/fgos/git-operations/kept-live/source/candidate",
            "refs/fgos/git-operations/kept-live/target/candidate"
        ]),
        "the listing names every pin a chain holds"
    );
    f.topic("incoming", &[("a", "incoming\n")]);

    let proof = |writer: &str| ["dead-one", "dead-two"].contains(&writer);
    let next = || format!("up-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut live = ports(&f.env, &next, 30_000);
    live.writer_is_dead = &proof;
    let out = land(&branch("incoming"), &config(vec![gate("true")]), &live).unwrap();

    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(retained_with_worktree(&f), vec!["kept-live".to_string()]);
    let note = out.retained_note.expect("the closing step reports");
    for id in [
        "kept-dead-delivered",
        "kept-dead-abandoned",
        "kept-own",
        "kept-live",
    ] {
        assert!(note.contains(id), "{note}");
    }
}

/// Owns the best-effort rule: when no writer is proven dead the closing step frees nothing, names what
/// it kept, and the land still succeeds.
#[test]
fn a_land_still_succeeds_when_the_closing_free_keeps_every_chain() {
    let f = Fixture::new();
    leave_kept_attempt(&f, "dead-one", "kept-dead-one", "left-one");
    f.topic("incoming", &[("a", "incoming\n")]);
    let out = f
        .land(&branch("incoming"), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        retained_with_worktree(&f),
        vec!["kept-dead-one".to_string()]
    );
    let note = out.retained_note.expect("kept is named");
    assert!(note.contains("kept-dead-one"), "{note}");
}

#[test]
fn a_regenerated_tracked_fgos_file_reaches_the_landed_commit_and_a_branch_edit_still_refuses() {
    let f = Fixture::new();
    fs::create_dir_all(f.other.join(".fgos")).unwrap();
    f.move_remote(".fgos/rules.json", "trunk-rules\n");
    git(&f.main, &["pull", "-q", "--ff-only", "origin", "trunk"]);

    f.topic("topic", &[("src.txt", "topic-src\n")]);
    f.topic(
        "bad",
        &[("src.txt", "bad-src\n"), (".fgos/rules.json", "hand\n")],
    );
    f.move_remote(".fgos/rules.json", "moved-rules\n");

    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "mkdir -p .fgos gen && cp src.txt .fgos/rules.json && cp src.txt gen/data.txt"
                .into(),
            files: vec![".fgos/rules.json".into(), "gen/**".into()],
            when: Vec::new(),
        }),
    };

    let mut bad_cmd = branch("bad");
    bad_cmd.footprint = Some(vec!["src.txt".into(), ".fgos/rules.json".into()]);
    let refusal = f.land(&bad_cmd, &cfg).unwrap_err();
    assert_eq!(refusal.code, "land-outside-footprint");
    assert_eq!(refusal.detail, ".fgos/rules.json");

    let mut cmd = branch("topic");
    cmd.footprint = Some(vec!["src.txt".into()]);
    let out = f.land(&cmd, &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(
        git(
            &f.main,
            &["show", &format!("{}:.fgos/rules.json", out.main_sha)]
        ),
        "topic-src"
    );
    assert_eq!(
        fs::read_to_string(f.main.join(".fgos/rules.json")).unwrap(),
        "topic-src\n"
    );

    // A non-footprint branch whose own .fgos/rules.json conflicts with trunk still lands regenerated.
    f.topic(
        "conflict",
        &[("a", "after\n"), (".fgos/rules.json", "stale-rules\n")],
    );
    f.move_remote("src.txt", "latest-src\n");
    f.move_remote(".fgos/rules.json", "other-rules\n");
    let out2 = f.land(&branch("conflict"), &cfg).unwrap();
    assert_eq!(out2.main_sha, f.remote_tip());
    assert_eq!(
        git(
            &f.main,
            &["show", &format!("{}:.fgos/rules.json", out2.main_sha)]
        ),
        "latest-src"
    );
}

#[test]
fn a_plan_close_leaves_a_source_row_the_plan_lists_under_keep_open_untouched() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    let done = plan_with_sources("done", &CITED).replace(
        "created: 2026-01-01\n",
        &format!("keepOpen:\n  - {ID_B}\ncreated: 2026-01-01\n"),
    );
    fs::write(f.main.join(PLAN_PATH), &done).unwrap();
    land_with_index(&f, &lead_paths(&[PLAN_PATH])).unwrap();
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_A)).unwrap(),
        item_text(ID_A, "done")
    );
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_B)).unwrap(),
        item_text(ID_B, "proposed"),
        "the row the plan keeps open is not rewritten"
    );
}

#[test]
fn a_plan_keep_open_entry_must_be_a_backlog_id_in_that_plan_source_and_applies_to_that_plan_only() {
    let keep = |id: &str| {
        plan_with_sources("done", &CITED).replace(
            "created: 2026-01-01\n",
            &format!("keepOpen:\n  - {id}\ncreated: 2026-01-01\n"),
        )
    };
    for (entry, why) in [
        ("p-bbbbbbbbbbb", "is not a backlog id"),
        (ID_C, "is not in this plan's source"),
    ] {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::write(f.main.join(PLAN_PATH), keep(entry)).unwrap();
        let refusal = land_with_index(&f, &lead_paths(&[PLAN_PATH])).unwrap_err();
        assert_eq!(refusal.code, "land-plan-keep-open-invalid");
        assert!(refusal.detail.contains(entry), "{}", refusal.detail);
        assert!(refusal.detail.contains(why), "{}", refusal.detail);
    }

    // Plan A keeps B open; plan B in the same land cites B without keeping it, so B closes.
    let f = Fixture::new();
    running_plan_with_items(&f);
    let other = "plans/260101-0001-other/plan.md";
    fs::create_dir_all(f.main.join("plans/260101-0001-other")).unwrap();
    fs::write(f.main.join(other), plan_with_sources("running", &[ID_B])).unwrap();
    git(&f.main, &["add", "."]);
    git(&f.main, &["commit", "-qm", "other plan"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    fs::write(f.main.join(PLAN_PATH), keep(ID_B)).unwrap();
    fs::write(f.main.join(other), plan_with_sources("done", &[ID_B])).unwrap();
    let mut cmd = lead_paths(&[PLAN_PATH, other]);
    cmd.footprint = Some(vec!["plans/*/plan.md".into()]);
    land_with_index(&f, &cmd).unwrap();
    assert_eq!(
        fs::read_to_string(f.main.join(ITEM_B)).unwrap(),
        item_text(ID_B, "done"),
        "another plan's keepOpen does not hold this plan's source open"
    );
}

fn blank_outcome() -> LandOutcome {
    LandOutcome {
        main_sha: String::new(),
        landed_paths: vec![],
        retries: 0,
        gates_run: vec![],
        gate_reports: vec![],
        worktrees_removed: vec![],
        worktrees_kept: vec![],
        worktree_list_error: None,
        push_record_warning: None,
        checkout_warning: None,
        retained_note: None,
        branch_deleted: None,
        branch_kept: None,
        widens_settled: vec![],
        widens_dropped: vec![],
        files_settled: vec![],
        checkpoint_rendered: vec![],
        checkpoint_deferred: vec![],
        checkpoint_warning: None,
        slot_held_ms: 0,
        slot_wait_ms: 0,
        tail_ms: 0,
        gate_ms: Vec::new(),
        tail_steps: Vec::new(),
        outside_steps: Vec::new(),
        gates_reused: Vec::new(),
        gates_slotted: Vec::new(),
        journal_entries: 0,
        load_1m_centi: None,
    }
}

#[test]
fn a_branch_land_deletes_a_fully_merged_branch_and_reports_one_with_commits_not_on_the_target() {
    let f = Fixture::new();
    f.topic("merged", &[("a", "incoming\n")]);
    let tip = git(&f.main, &["rev-parse", "merged"]);
    let out = f
        .land(&branch("merged"), &config(vec![gate("true")]))
        .unwrap();
    assert_eq!(
        out.branch_deleted,
        Some(format!("merged at {}", tip.trim()))
    );
    assert_eq!(out.branch_kept, None);
    assert!(!git_ok(
        &f.main,
        &["rev-parse", "--verify", "-q", "refs/heads/merged"]
    ));

    // A branch holding a commit the target lacks is reported and stays.
    f.topic("extra", &[("b", "later\n")]);
    let tip = git(&f.main, &["rev-parse", "extra"]);
    let next = || format!("id-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let with_ports = ports(&f.env, &next, 30_000);
    let mut outcome = blank_outcome();
    fgos_supervision::land::delete_merged_branch(
        &with_ports,
        &config(vec![gate("true")]),
        "extra",
        "trunk",
        &mut outcome,
    );
    let kept = outcome.branch_kept.expect("an unmerged branch is reported");
    assert!(kept.starts_with("extra kept:"), "{kept}");
    assert_eq!(outcome.branch_deleted, None);
    assert_eq!(git(&f.main, &["rev-parse", "extra"]), tip);
}

fn refusing_index(
    _root: &Path,
    _committing: &[String],
) -> Result<String, fgos_supervision::land::IndexError> {
    Err(fgos_supervision::land::IndexError {
        detail: "duplicate-id: backlog id 'p-aaaaaaaaaa' is used twice".to_owned(),
        row_invalid: true,
        items: vec![fgos_supervision::land::RefusedItem {
            item: "p-aaaaaaaaaa".to_owned(),
            rule: "duplicate-id".to_owned(),
        }],
    })
}

#[test]
fn an_index_builder_refusal_reaches_the_land_refusal_with_its_items_and_row_flag() {
    // Why no existing test owns it: the fixture generator only ever refused with prose, so the carrier
    // from the generator's error to the land refusal was unproven.
    let f = Fixture::new();
    running_plan_with_items(&f);
    fs::write(
        f.main.join(PLAN_PATH),
        plan_with_sources("running", &CITED) + "\nNote.\n",
    )
    .unwrap();
    let next = || format!("idx-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut with_port = ports(&f.env, &next, 30_000);
    with_port.backlog_index = Some(BacklogPort {
        classify: &classify,
        index: &refusing_index,
        checkpoint: None,
    });
    let refusal = land(
        &paths(&[PLAN_PATH]),
        &config(vec![gate("true")]),
        &with_port,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "land-backlog-index-failed");
    assert!(refusal.row_invalid);
    assert_eq!(
        refusal.items,
        vec![fgos_supervision::land::RefusedItem {
            item: "p-aaaaaaaaaa".to_owned(),
            rule: "duplicate-id".to_owned(),
        }]
    );
}

const WIDEN_PLAN: &str = "---\ntitle: t\nstatus: running\npriority: P1\ncreated: 2026-11-01\nfootprint:\n  - src/**\n  - plans/p/**\n---\n\n## Acceptance criteria\n\n1. One.\n2. Two.\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `src/**` | 1 | running |\n";

fn widen_fixture() -> (Fixture, fgos_supervision::pending::PendingStore) {
    let f = Fixture::new();
    fs::create_dir_all(f.main.join("plans/p")).unwrap();
    fs::write(f.main.join("plans/p/plan.md"), WIDEN_PLAN).unwrap();
    git(&f.main, &["add", "plans/p/plan.md"]);
    git(&f.main, &["commit", "-qm", "add plan"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    let store = fgos_supervision::pending::PendingStore::under(&f.main);
    (f, store)
}

fn widen(phase: &str, path: &str, criterion: u32) -> fgos_supervision::pending::PendingWiden {
    fgos_supervision::pending::PendingWiden {
        phase: phase.into(),
        paths: vec![path.into()],
        criterion,
    }
}

fn commit_count(f: &Fixture) -> u64 {
    git(&f.main, &["rev-list", "--count", "refs/heads/trunk"])
        .parse()
        .unwrap()
}

#[test]
fn two_widens_of_one_phase_make_no_main_commit_and_the_next_plan_land_writes_one_plan_edit_with_both_paths_and_clears_them(
) {
    let (f, store) = widen_fixture();
    let before = commit_count(&f);
    store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
    store.record("p", &widen("1", "lib/two.rs", 2)).unwrap();
    assert_eq!(
        commit_count(&f),
        before,
        "a widen waits in the store and makes no main commit"
    );

    fs::write(f.main.join("plans/p/note.md"), "note\n").unwrap();
    let mut cmd = paths(&["plans/p"]);
    cmd.pending_widens = store.read_all().unwrap();
    // A lead's paths land is held to the plan's footprint: the commit may change it by exactly the pending widens.
    cmd.footprint = Some(fgos_supervision::portfolio::effective_footprint(
        &["src/**".into(), "plans/p/**".into()],
        &store.read("p").unwrap(),
    ));
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();

    assert_eq!(
        commit_count(&f),
        before + 1,
        "one commit carries the note and the widened plan"
    );
    let plan = git(&f.main, &["show", "refs/heads/trunk:plans/p/plan.md"]);
    for path in ["lib/one.rs", "lib/two.rs"] {
        assert!(
            plan.contains(&format!("- {path}")),
            "frontmatter lacks {path}:\n{plan}"
        );
        assert!(
            plan.contains(&format!("`{path}`")),
            "phase row lacks {path}:\n{plan}"
        );
    }
    assert!(out.landed_paths.contains(&"plans/p/plan.md".to_owned()));
    assert_eq!(out.widens_settled.len(), 1);
    assert_eq!(out.widens_settled[0].widens.len(), 2);

    for plan in &out.widens_settled {
        store.clear(&plan.dir, &plan.widens).unwrap();
    }
    assert!(store.read_all().unwrap().is_empty());
}

#[test]
fn a_widen_recorded_after_the_land_read_the_store_survives_the_clear() {
    let (_f, store) = widen_fixture();
    let first = widen("1", "lib/one.rs", 1);
    store.record("p", &first).unwrap();
    store.record("p", &widen("1", "lib/late.rs", 1)).unwrap();
    store.clear("p", std::slice::from_ref(&first)).unwrap();
    assert_eq!(store.read("p").unwrap(), [widen("1", "lib/late.rs", 1)]);
}

#[test]
fn a_branch_land_accepts_a_pending_widened_path_and_writes_the_widened_plan_in_its_merge_commit() {
    let (f, store) = widen_fixture();
    store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
    f.topic(
        "topic",
        &[("lib/one.rs", "x\n"), ("plans/p/reports/r.md", "report\n")],
    );

    let mut refused = branch("topic");
    refused.footprint = Some(vec!["src/**".into(), "plans/p/**".into()]);
    let why = f.land(&refused, &config(vec![gate("true")])).unwrap_err();
    assert_eq!(why.code, "land-outside-footprint");
    assert!(why.detail.contains("lib/one.rs"));

    let mut cmd = branch("topic");
    cmd.pending_widens = store.read_all().unwrap();
    cmd.footprint = Some(fgos_supervision::portfolio::effective_footprint(
        &["src/**".into(), "plans/p/**".into()],
        &store.read("p").unwrap(),
    ));
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();
    let plan = git(&f.main, &["show", "refs/heads/trunk:plans/p/plan.md"]);
    assert!(plan.contains("- lib/one.rs"), "{plan}");
    assert!(plan.contains("`lib/one.rs`"), "{plan}");
    assert_eq!(out.widens_settled.len(), 1);
}

const TWO_PHASE_PLAN: &str = "---\ntitle: t\nstatus: running\npriority: P1\ncreated: 2026-11-01\nfootprint:\n  - src/**\n  - plans/p/**\n---\n\n## Acceptance criteria\n\n1. One.\n2. Two.\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | `src/**` | 1 | running |\n| 2 | b | - | `src/**` | 1 | running |\n";

fn two_phase_fixture() -> (Fixture, fgos_supervision::pending::PendingStore) {
    let (f, store) = widen_fixture();
    fs::write(f.main.join("plans/p/plan.md"), TWO_PHASE_PLAN).unwrap();
    git(&f.main, &["commit", "-qam", "two phases"]);
    git(&f.main, &["push", "-q", "origin", "trunk"]);
    (f, store)
}

fn effective(store: &fgos_supervision::pending::PendingStore) -> Vec<String> {
    fgos_supervision::portfolio::effective_footprint(
        &["src/**".into(), "plans/p/**".into()],
        &store.read("p").unwrap(),
    )
}

#[test]
fn widens_of_two_phases_survive_the_land_that_marks_one_phase_done() {
    // Why no existing test owns it: the write-back used to re-check phase and plan status, so a widen of the phase
    // this very land marks done was dropped and the land refused the footprint it had itself produced.
    let (f, store) = two_phase_fixture();
    store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
    store.record("p", &widen("2", "lib/two.rs", 2)).unwrap();
    let done = TWO_PHASE_PLAN.replace("| 1 | running |\n| 2", "| 1 | done |\n| 2");
    assert_ne!(done, TWO_PHASE_PLAN);
    fs::write(f.main.join("plans/p/plan.md"), done).unwrap();

    let mut cmd = paths(&["plans/p/plan.md"]);
    cmd.pending_widens = store.read_all().unwrap();
    cmd.footprint = Some(effective(&store));
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();

    let plan = git(&f.main, &["show", "refs/heads/trunk:plans/p/plan.md"]);
    for path in ["lib/one.rs", "lib/two.rs"] {
        assert!(
            plan.contains(&format!("- {path}")),
            "frontmatter lacks {path}:\n{plan}"
        );
        assert!(
            plan.contains(&format!("`{path}`")),
            "phase row lacks {path}:\n{plan}"
        );
    }
    assert!(plan.contains("| 1 | done |"), "{plan}");
    assert!(out.widens_dropped.is_empty(), "{:?}", out.widens_dropped);
    assert_eq!(out.widens_settled[0].widens.len(), 2);
}

#[test]
fn a_widen_whose_phase_row_is_gone_is_dropped_by_name_and_the_rest_still_land() {
    let (f, store) = two_phase_fixture();
    store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
    store.record("p", &widen("9", "lib/gone.rs", 1)).unwrap();
    let mut cmd = paths(&["plans/p/plan.md"]);
    cmd.pending_widens = store.read_all().unwrap();
    cmd.footprint = Some(vec![
        "src/**".into(),
        "plans/p/**".into(),
        "lib/one.rs".into(),
    ]);
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();
    assert_eq!(out.widens_dropped, ["p phase 9: phase-not-found"]);
    let plan = git(&f.main, &["show", "refs/heads/trunk:plans/p/plan.md"]);
    assert!(
        plan.contains("- lib/one.rs") && !plan.contains("lib/gone.rs"),
        "{plan}"
    );
}

#[test]
fn with_pending_widens_a_footprint_edit_other_than_them_is_refused() {
    let (f, store) = two_phase_fixture();
    store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
    let sneaky = TWO_PHASE_PLAN.replace("  - plans/p/**\n", "  - plans/p/**\n  - elsewhere/**\n");
    assert_ne!(sneaky, TWO_PHASE_PLAN);
    fs::write(f.main.join("plans/p/plan.md"), sneaky).unwrap();
    let mut cmd = paths(&["plans/p/plan.md"]);
    cmd.pending_widens = store.read_all().unwrap();
    cmd.footprint = Some(effective(&store));
    let why = f.land(&cmd, &config(vec![gate("true")])).unwrap_err();
    assert_eq!(why.code, "footprint-change-refused");
}

#[test]
fn an_unreadable_pending_file_is_skipped_with_a_warning_and_left_in_place() {
    let (f, store) = widen_fixture();
    store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
    let broken = f.main.join(".fgos/runtime/pending-widens/p/0-broken.json");
    fs::write(&broken, "{not json").unwrap();
    let (plans, warnings) = store.read_all_with_warnings().unwrap();
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].widens, [widen("1", "lib/one.rs", 1)]);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("pending-widen-skipped") && warnings[0].contains("0-broken.json"));
    assert!(broken.exists(), "the file is left for a person");
}

#[test]
fn a_land_of_another_file_under_the_plan_directory_leaves_its_widens_waiting() {
    let (f, store) = widen_fixture();
    store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
    fs::write(f.main.join("plans/p/note.md"), "note\n").unwrap();
    let mut cmd = paths(&["plans/p/note.md"]);
    cmd.pending_widens = store.read_all().unwrap();
    let out = f.land(&cmd, &config(vec![gate("true")])).unwrap();
    assert!(out.widens_settled.is_empty());
    let plan = git(&f.main, &["show", "refs/heads/trunk:plans/p/plan.md"]);
    assert!(!plan.contains("lib/one.rs"), "{plan}");
}

// ---- Gates run outside the merge slot ----

fn target_slot_is_free(f: &Fixture) -> bool {
    let name = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
    f.env
        .driver
        .acquire_merge_slot(&f.env.repo, &name, 2_000)
        .is_ok()
}

/// Wait until `path` exists; `false` when `give_up` says the thing that should create it is gone.
fn wait_for(path: &Path, give_up: impl Fn() -> bool) -> bool {
    for _ in 0..2_400 {
        if path.exists() {
            return true;
        }
        if give_up() {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("{} never appeared", path.display());
}

/// A gate that records one line per run (`e` present or absent in its checkout), then blocks until
/// `release` exists, so a test can act while the land is inside its gate.
fn blocking_gate(f: &Fixture) -> String {
    let script = f.temp.join("blocking-gate.sh");
    fs::write(
        &script,
        format!(
            "if [ -f e ]; then echo e=present >> {t}/runs; else echo e=absent >> {t}/runs; fi\n\
             touch {t}/started\n\
             while [ ! -e {t}/release ]; do sleep 0.05; done\n",
            t = f.temp.display()
        ),
    )
    .unwrap();
    format!("sh {}", script.display())
}

fn gate_runs(f: &Fixture) -> Vec<String> {
    fs::read_to_string(f.temp.join("runs"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Land `command` in a thread; once its gate has started, run `during` on the test thread, then let the
/// gate finish. Returns the land's result.
fn land_with_gate_open(
    f: &Fixture,
    command: &LandCommand,
    cfg: &LandConfig,
    during: impl FnOnce(),
) -> Result<LandOutcome, fgos_supervision::land::LandRefusal> {
    land_while_gate_open(f, || f.land(command, cfg), during)
}

/// `land_with_gate_open` for any way of running the land (with the backlog port, say).
fn land_while_gate_open(
    f: &Fixture,
    run: impl FnOnce() -> Result<LandOutcome, fgos_supervision::land::LandRefusal> + Send,
    during: impl FnOnce(),
) -> Result<LandOutcome, fgos_supervision::land::LandRefusal> {
    /// Opens the gate even when `during` panics, so a failed test ends instead of hanging on the gate.
    struct Release<'a>(&'a Path);
    impl Drop for Release<'_> {
        fn drop(&mut self) {
            let _ = fs::write(self.0.join("release"), "");
        }
    }
    std::thread::scope(|s| {
        let land = s.spawn(run);
        let release = Release(&f.temp);
        // A land that ends before its gate started (a refusal) is the result to show.
        if wait_for(&f.temp.join("started"), || land.is_finished()) {
            during();
        }
        drop(release);
        land.join().unwrap()
    })
}

/// Another writer lands path `name` on the trunk while a branch land is inside its gate.
fn land_other_path(f: &Fixture, name: &str) {
    fs::write(f.main.join(name), "moved\n").unwrap();
    let other = AtomicU64::new(100);
    run_land(
        &f.env,
        "other",
        &other,
        &paths(&[name]),
        &config(vec![gate("true")]),
        30_000,
    )
    .unwrap();
}

#[test]
fn slot_is_free_while_branch_gates_run() {
    // Owns: a branch land holds no merge slot while its gates run, and its measured hold is the slotted
    // step alone. The older tests only see the land finish, which a slot held across the gate also does.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let cfg = config(vec![gate(&blocking_gate(&f))]);
    let mut free = false;
    let opened = std::time::Instant::now();
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || {
        free = target_slot_is_free(&f);
        std::thread::sleep(std::time::Duration::from_millis(2_000));
    })
    .unwrap();
    let gate_open_ms = opened.elapsed().as_millis() as u64;
    assert!(free, "a second writer takes the target's slot mid-gate");
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(out.retries, 0);
    assert_eq!(gate_runs(&f).len(), 1);
    assert!(
        out.slot_held_ms < gate_open_ms,
        "the slot hold ({} ms) excludes the gate ({gate_open_ms} ms)",
        out.slot_held_ms
    );
}

#[test]
fn moved_tip_outside_gates_lands_without_regating() {
    // Owns: a trunk that moved under a land during its gate, only in a path no gate names, is merged
    // again and published on the gates already passed. The old retry test moves the remote, never the
    // local tip the slotted re-read sees.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let cfg = config(vec![gate_when(&blocking_gate(&f), &["a"])]);
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || land_other_path(&f, "e")).unwrap();
    assert_eq!(gate_runs(&f), vec!["e=absent".to_string()]);
    // The prepare that found the trunk moved and the one that delivered each timed their wait once: the steps add up
    // to the wait the outcome reports.
    let waits: Vec<u64> = out
        .outside_steps
        .iter()
        .filter(|s| s.name == "slot-wait")
        .map(|s| s.ms)
        .collect();
    assert_eq!(waits.len(), 2, "{:?}", out.outside_steps);
    let summed: u64 = waits.iter().sum();
    assert!(
        summed <= out.slot_wait_ms && out.slot_wait_ms <= summed + 2,
        "{waits:?} against {} ms",
        out.slot_wait_ms
    );
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(f.local_tip(), f.remote_tip());
    assert_eq!(git(&f.main, &["show", "trunk:a"]), "incoming");
    assert_eq!(git(&f.main, &["show", "trunk:e"]), "moved");

    // Per gate: a cheap gate on `plans-*` and the expensive gate on `a`. A move of only a `plans-*` path reruns the
    // cheap gate and keeps the expensive one's result, and the outcome names the gate it reused.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n"), ("plans-a", "plan\n")]);
    let expensive = blocking_gate(&f);
    let cfg = config(vec![
        gate_when(&expensive, &["a"]),
        gate_when(&counting_gate(&f, "cheap"), &["plans-*"]),
    ]);
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || {
        land_other_path(&f, "plans-b")
    })
    .unwrap();
    assert_eq!(gate_runs(&f).len(), 1, "the expensive gate ran once");
    assert_eq!(counted_runs(&f, "cheap"), 2, "the cheap gate ran again");
    assert_eq!(out.gates_reused, vec![expensive]);
    assert_eq!(out.main_sha, f.remote_tip());
}

fn counting_gate(f: &Fixture, name: &str) -> String {
    format!("echo run >> {}/count-{name}", f.temp.display())
}

fn counted_runs(f: &Fixture, name: &str) -> usize {
    fs::read_to_string(f.temp.join(format!("count-{name}")))
        .map(|text| text.lines().count())
        .unwrap_or(0)
}

#[test]
fn moved_tip_in_gated_path_regates_on_new_tip() {
    // Owns: a trunk that moved in a gate-covered path forces the gates to run again on the new tip.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n"), ("plans-a", "plan\n")]);
    let cfg = config(vec![
        gate_when(&blocking_gate(&f), &["a", "e"]),
        gate_when(&counting_gate(&f, "cheap"), &["plans-*", "e"]),
    ]);
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || land_other_path(&f, "e")).unwrap();
    assert_eq!(
        gate_runs(&f),
        vec!["e=absent".to_string(), "e=present".to_string()],
        "the second run is on the moved tip"
    );
    assert_eq!(
        counted_runs(&f, "cheap"),
        2,
        "a code move reruns both gates"
    );
    assert!(out.gates_reused.is_empty());
    assert_eq!(out.retries, 1);
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(git(&f.main, &["show", "trunk:e"]), "moved");
}

#[test]
fn a_branch_tip_that_moved_during_the_gate_is_gated_again() {
    // Owns: gates passed on one tip of the branch are never reused for another tip of it (a retry
    // re-reads the branch; the trunk move below only forces that retry).
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let cfg = config(vec![gate_when(&blocking_gate(&f), &["a"])]);
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || {
        let tree = git(&f.main, &["rev-parse", "topic^{tree}"]);
        let tip = git(&f.main, &["rev-parse", "topic"]);
        let next = git(&f.main, &["commit-tree", &tree, "-p", &tip, "-m", "again"]);
        git(&f.main, &["update-ref", "refs/heads/topic", &next]);
        // The trunk moves too, outside every gate, so the land retries and re-reads the branch.
        land_other_path(&f, "e");
    })
    .unwrap();
    assert_eq!(
        gate_runs(&f).len(),
        2,
        "the branch moved, so the gate ran again"
    );
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn fourth_attempt_gates_under_the_slot_and_lands() {
    // Owns: after three lost races the land takes the slot first and gates under it, and the retry
    // count and the slot hold say so. Moving the remote in the gate is how a race is lost here.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let script = f.temp.join("races.sh");
    let t = f.temp.display();
    fs::write(
        &script,
        format!(
            "touch {t}/runs; n=$(wc -l < {t}/runs); echo run >> {t}/runs\n\
             if [ \"$n\" -lt 3 ]; then\n\
               cd {o} && git pull -q --ff-only origin trunk && echo $$ > moved-$$ && git add . && git commit -qm moved && git push -q origin trunk\n\
             else\n\
               touch {t}/started; while [ ! -e {t}/release ]; do sleep 0.05; done\n\
             fi\n",
            o = f.other.display()
        ),
    )
    .unwrap();
    // The first gate names only `a`: the races move `moved-*` paths, so its result is kept and never runs under the slot.
    let steady = counting_gate(&f, "steady");
    let cfg = LandConfig {
        gates: vec![
            gate_when(&steady, &["a"]),
            gate_when(&format!("sh {}", script.display()), &["a", "moved-*"]),
        ],
        regenerate: Some(Regenerate {
            run: "cp a census.txt".into(),
            files: vec!["census.txt".into()],
            when: vec!["a".into()],
        }),
    };
    let mut busy = false;
    let begun = std::time::Instant::now();
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || {
        let name = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
        busy = f
            .env
            .driver
            .acquire_merge_slot(&f.env.repo, &name, 0)
            .is_err();
        std::thread::sleep(std::time::Duration::from_millis(1_000));
    })
    .unwrap();
    let elapsed_ms = begun.elapsed().as_millis() as u64;
    assert!(busy, "the fourth gate runs under the merge slot");
    assert_eq!(out.retries, 3);
    assert_eq!(gate_runs(&f).len(), 4);
    assert_eq!(
        counted_runs(&f, "steady"),
        1,
        "only invalidated gates run under the slot"
    );
    assert_eq!(out.gates_reused, vec![steady]);
    assert_eq!(out.main_sha, f.remote_tip());
    // The steps before the slot are timed in run order and fit in the land's duration.
    let outside: Vec<&str> = out.outside_steps.iter().map(|s| s.name.as_str()).collect();
    // The first attempt runs every step in this order, ending at the slot it asks for after its gates.
    let steady_gate = format!("gate:{}", cfg.gates[0].run);
    let racing_gate = format!("gate:{}", cfg.gates[1].run);
    assert_eq!(
        outside[..8],
        [
            "sync",
            "target-wait",
            "candidate",
            "door-files",
            "regenerate",
            steady_gate.as_str(),
            racing_gate.as_str(),
            "slot-wait",
        ],
        "{outside:?}"
    );
    assert_eq!(outside.last(), Some(&"slot-wait"), "{outside:?}");
    assert!(
        out.outside_steps.iter().map(|s| s.ms).sum::<u64>() <= elapsed_ms,
        "steps {:?} fit in the {elapsed_ms} ms land",
        out.outside_steps
    );
    assert!(
        out.slot_held_ms >= 1_000 && out.slot_held_ms <= elapsed_ms,
        "the hold covers the gate it ran under the slot: {} ms of {elapsed_ms} ms",
        out.slot_held_ms
    );
    // The post-merge steps are timed apart from each other, so together they never exceed the tail.
    let step_names: Vec<&str> = out.tail_steps.iter().map(|s| s.name.as_str()).collect();
    for expected in ["release-candidate", "journal-scan"] {
        assert!(
            step_names.contains(&expected),
            "{expected} in {step_names:?}"
        );
    }
    assert!(
        out.tail_steps.iter().map(|s| s.ms).sum::<u64>() <= out.tail_ms,
        "steps {:?} fit in the {} ms tail",
        out.tail_steps,
        out.tail_ms
    );
    assert!(out.journal_entries > 0);
    assert_eq!(out.gate_ms.len(), out.gates_run.len());
    assert!(
        out.gate_ms.iter().sum::<u64>() >= 1_000,
        "each passed gate reports its own duration: {:?}",
        out.gate_ms
    );
    let slotted: Vec<&str> = out.gates_slotted.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(slotted.len(), 1, "one gate ran under the slot: {slotted:?}");

    // The same four attempts when the moves touched no gate path: every gate result is kept, so no gate runs under
    // the slot (the races come from outside the gates, as the land builds its candidate).
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let cfg = config(vec![gate_when(&counting_gate(&f, "kept"), &["a"])]);
    let moved = std::cell::Cell::new(0);
    let progress = |phase: &str, _: Option<&str>, _: u32| {
        if phase == "candidate" && moved.get() < 3 {
            moved.set(moved.get() + 1);
            git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
            fs::write(f.other.join(format!("moved-{}", moved.get())), "moved\n").unwrap();
            git(&f.other, &["add", "."]);
            git(&f.other, &["commit", "-qm", "moved"]);
            git(&f.other, &["push", "-q", "origin", "trunk"]);
        }
    };
    let run = run_land_with(
        &f.env,
        &f.ids,
        &branch("topic"),
        &cfg,
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    );
    let out = run.result.unwrap();
    assert_eq!(out.retries, 3);
    assert_eq!(
        counted_runs(&f, "kept"),
        1,
        "no gate ran after the first attempt"
    );
    assert!(out.gates_slotted.is_empty(), "{:?}", out.gates_slotted);
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn reused_gates_keep_regenerated_files() {
    // Owns: gates reused on a moved tip skip the regeneration, yet the regenerated bytes still land.
    let f = Fixture::new();
    f.topic("topic", &[("src.txt", "topic-src\n")]);
    let cfg = LandConfig {
        gates: vec![gate_when(&blocking_gate(&f), &["src.txt", "census.txt"])],
        regenerate: Some(Regenerate {
            run: "cp src.txt census.txt".into(),
            files: vec!["census.txt".into()],
            when: vec!["src.txt".into()],
        }),
    };
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || land_other_path(&f, "e")).unwrap();
    assert_eq!(gate_runs(&f).len(), 1, "the gate was reused");
    assert_eq!(git(&f.main, &["show", "trunk:census.txt"]), "topic-src");
    assert_eq!(git(&f.main, &["show", "trunk:e"]), "moved");
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_reused_gate_runs_again_when_the_door_writes_a_file_it_names_differently() {
    // Owns: reuse also sees the land's own files. The trunk moves only a row file no gate names, but the door's
    // regenerated index now differs from the one the gate passed on, so the gate that names the index runs again
    // and the gate that names neither stays reused.
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic(
        "rows",
        &[
            (ITEM_C, &item_text(ID_C, "proposed")),
            ("src.txt", "topic-src\n"),
        ],
    );
    let steady = counting_gate(&f, "steady");
    let cfg = config(vec![
        gate_when(&steady, &["src.txt"]),
        gate_when(&blocking_gate(&f), &[INDEX]),
    ]);
    let next = counter(&f);
    let out = land_while_gate_open(
        &f,
        || land_with_index_config(&f, &branch("rows"), &cfg, &next),
        || {
            git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
            fs::write(
                f.other.join("plans/backlog/p-dddddddddd-fourth.md"),
                item_text("p-dddddddddd", "proposed"),
            )
            .unwrap();
            git(&f.other, &["add", "."]);
            git(&f.other, &["commit", "-qm", "row"]);
            git(&f.other, &["push", "-q", "origin", "trunk"]);
        },
    )
    .unwrap();
    assert_eq!(gate_runs(&f).len(), 2, "the index gate ran on both indexes");
    assert_eq!(
        counted_runs(&f, "steady"),
        1,
        "the untouched gate was reused"
    );
    assert_eq!(out.gates_reused, vec![steady]);
    let index = git(&f.main, &["show", &format!("{}:{INDEX}", out.main_sha)]);
    assert!(index.contains("p-dddddddddd-fourth.md proposed"), "{index}");
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_slot_first_attempt_whose_door_writes_a_file_a_passed_gate_names_reruns_only_that_gate() {
    // Owns: on the slot-first attempt (after three lost races), both the carried-regeneration path and the
    // trunk-moved path check differing door-written files and rerun only the affected gates under the merge slot.
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic(
        "rows",
        &[
            (ITEM_C, &item_text(ID_C, "proposed")),
            ("src.txt", "topic-src\n"),
        ],
    );
    let steady = counting_gate(&f, "steady");
    let index_gate = counting_gate(&f, "index");
    let cfg = config(vec![
        gate_when(&steady, &["src.txt"]),
        gate_when(&index_gate, &[INDEX]),
    ]);
    let moved = std::cell::Cell::new(0u32);
    let progress = |phase: &str, _: Option<&str>, _: u32| {
        if phase == "candidate" && moved.get() < 3 {
            let n = moved.get() + 1;
            moved.set(n);
            git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
            if n < 3 {
                fs::write(f.other.join(format!("moved-{n}")), "m\n").unwrap();
            } else {
                fs::write(
                    f.other.join("plans/backlog/p-dddddddddd-fourth.md"),
                    item_text("p-dddddddddd", "proposed"),
                )
                .unwrap();
            }
            git(&f.other, &["add", "."]);
            git(&f.other, &["commit", "-qm", "move"]);
            git(&f.other, &["push", "-q", "origin", "trunk"]);
        }
    };
    let next = counter(&f);
    let mut land_ports = ports(&f.env, &next, 30_000);
    land_ports.backlog_index = Some(BacklogPort {
        classify: &classify,
        index: &fixture_index,
        checkpoint: None,
    });
    let out = land_with(
        &branch("rows"),
        &cfg,
        &land_ports,
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    )
    .result
    .unwrap();
    assert_eq!(out.retries, 3);
    assert_eq!(counted_runs(&f, "steady"), 1, "untouched gate stays reused");
    assert_eq!(
        counted_runs(&f, "index"),
        2,
        "door-written index changed on slot-first attempt, so the index gate reran"
    );
    assert_eq!(out.gates_reused, vec![steady]);
    let slotted: Vec<&str> = out.gates_slotted.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(slotted, vec![index_gate.as_str()]);

    // Also on the slot-first path when the trunk move itself invalidates another gate (reaching `drive` via
    // `Outside::Files`): the gate named only by the differing door file still reruns under the slot while the
    // untouched gate stays reused.
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic(
        "rows2",
        &[
            (ITEM_C, &item_text(ID_C, "proposed")),
            ("src.txt", "topic-src\n"),
        ],
    );
    let steady = counting_gate(&f, "steady");
    let moved_gate = counting_gate(&f, "moved");
    let index_gate = counting_gate(&f, "index");
    let cfg = config(vec![
        gate_when(&steady, &["src.txt"]),
        gate_when(&moved_gate, &["src.txt", "moved-*"]),
        gate_when(&index_gate, &[INDEX]),
    ]);
    let moved = std::cell::Cell::new(0u32);
    let progress = |phase: &str, _: Option<&str>, _: u32| {
        if phase == "candidate" && moved.get() < 3 {
            let n = moved.get() + 1;
            moved.set(n);
            git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
            fs::write(f.other.join(format!("moved-{n}")), "m\n").unwrap();
            if n == 3 {
                fs::write(
                    f.other.join("plans/backlog/p-dddddddddd-fourth.md"),
                    item_text("p-dddddddddd", "proposed"),
                )
                .unwrap();
            }
            git(&f.other, &["add", "."]);
            git(&f.other, &["commit", "-qm", "move"]);
            git(&f.other, &["push", "-q", "origin", "trunk"]);
        }
    };
    let next = counter(&f);
    let mut land_ports = ports(&f.env, &next, 30_000);
    land_ports.backlog_index = Some(BacklogPort {
        classify: &classify,
        index: &fixture_index,
        checkpoint: None,
    });
    let out = land_with(
        &branch("rows2"),
        &cfg,
        &land_ports,
        LandHooks {
            progress: Some(&progress),
            now: None,
        },
    )
    .result
    .unwrap();
    assert_eq!(out.retries, 3);
    assert_eq!(counted_runs(&f, "steady"), 1, "untouched gate stays reused");
    assert_eq!(
        counted_runs(&f, "index"),
        2,
        "index gate reran under the slot after door wrote a differing index"
    );
    assert_eq!(out.gates_reused, vec![steady]);
    let slotted: Vec<&str> = out.gates_slotted.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(slotted, vec![moved_gate.as_str(), index_gate.as_str()]);
}

#[test]
fn a_retry_whose_door_newly_writes_a_file_runs_a_gate_that_did_not_apply_before() {
    // Owns: when the earlier attempt skipped a gate because nothing matched its `when`, and a retry's door
    // newly writes a file that gate names, the retry runs that gate while reusing the earlier passed gates.
    let f = Fixture::new();
    running_plan_with_items(&f);
    let edited_plan = format!("{}\nNote.\n", plan_with_sources("running", &CITED));
    f.topic(
        "plan-note",
        &[(PLAN_PATH, &edited_plan), ("src.txt", "topic-src\n")],
    );
    let blocking = blocking_gate(&f);
    let index_gate = counting_gate(&f, "index");
    let cfg = config(vec![
        gate_when(&blocking, &["src.txt"]),
        gate_when(&index_gate, &[INDEX]),
    ]);
    let next = counter(&f);
    let out = land_while_gate_open(
        &f,
        || land_with_index_config(&f, &branch("plan-note"), &cfg, &next),
        || {
            git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
            fs::write(
                f.other.join("plans/backlog/p-dddddddddd-fourth.md"),
                item_text("p-dddddddddd", "proposed"),
            )
            .unwrap();
            git(&f.other, &["add", "."]);
            git(&f.other, &["commit", "-qm", "row"]);
            git(&f.other, &["push", "-q", "origin", "trunk"]);
        },
    )
    .unwrap();
    assert_eq!(gate_runs(&f).len(), 1, "the untouched gate ran once");
    assert_eq!(
        counted_runs(&f, "index"),
        1,
        "the index gate did not apply before and must run once the door newly writes the index"
    );
    assert_eq!(out.gates_reused, vec![blocking.clone()]);
    assert_eq!(out.gates_run, vec![blocking, index_gate]);
    let index = git(&f.main, &["show", &format!("{}:{INDEX}", out.main_sha)]);
    assert!(index.contains("p-dddddddddd-fourth.md proposed"), "{index}");
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn a_regeneration_that_changes_one_file_of_many_glob_matched_files_lands_with_only_that_file_in_the_intent(
) {
    // Why no other test proves it: every other regeneration test compares a handful of files, far under the
    // write-ahead record bound that carrying all the matched files would exceed.
    let f = Fixture::new();
    // The trunk already tracks the matched files; the branch changes one unrelated file. Their bytes together
    // (16 x 8 KiB) are twice the 64 KiB write-ahead record bound before any encoding, so an intent that carried
    // every matched file could not be recorded. Few large files keep the land fast: the regeneration reads each
    // matched file's committed blob once.
    git(&f.other, &["pull", "-q", "--ff-only", "origin", "trunk"]);
    let dir = f.other.join("generated/census");
    fs::create_dir_all(&dir).unwrap();
    for i in 0..16 {
        fs::write(
            dir.join(format!("entry-with-a-long-descriptive-name-{i:05}.txt")),
            &format!("entry {i}\n").repeat(1024).as_bytes()[..8 * 1024],
        )
        .unwrap();
    }
    git(&f.other, &["add", "."]);
    git(&f.other, &["commit", "-qm", "census"]);
    git(&f.other, &["push", "-q", "origin", "trunk"]);
    f.topic("topic", &[("src.txt", "topic-src\n")]);
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "echo rewritten > generated/census/entry-with-a-long-descriptive-name-00008.txt"
                .into(),
            files: vec!["generated/census/**".into()],
            when: Vec::new(),
        }),
    };
    let before = f.remote_tip();
    let out = f.land(&branch("topic"), &cfg).unwrap();
    assert_eq!(out.main_sha, f.remote_tip());
    let changed = git(
        &f.main,
        &["diff", "--name-only", &before, "trunk", "--", "generated"],
    );
    assert_eq!(
        changed,
        "generated/census/entry-with-a-long-descriptive-name-00008.txt"
    );
}

#[test]
fn moved_regeneration_input_regenerates_on_the_new_tip() {
    // Owns: a trunk that moved a regeneration input is never landed on the old regenerated bytes.
    let f = Fixture::new();
    f.topic("topic", &[("src.txt", "topic-src\n")]);
    let cfg = LandConfig {
        gates: vec![gate_when(&blocking_gate(&f), &["census.txt"])],
        regenerate: Some(Regenerate {
            run: "cat src*.txt > census.txt".into(),
            files: vec!["census.txt".into()],
            when: vec!["src*.txt".into()],
        }),
    };
    let out = land_with_gate_open(&f, &branch("topic"), &cfg, || {
        land_other_path(&f, "src2.txt")
    })
    .unwrap();
    assert_eq!(gate_runs(&f).len(), 2);
    assert_eq!(
        git(&f.main, &["show", "trunk:census.txt"]),
        "topic-src\nmoved"
    );
    assert_eq!(out.main_sha, f.remote_tip());
}

#[test]
fn files_a_gate_leaves_untracked_neither_land_nor_strand_its_candidate() {
    // Owns: the unslotted gate candidate is removed even when a gate leaves untracked, unignored files,
    // and nothing it holds reaches the landed tree. The Git door keeps such a worktree otherwise.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let out = f
        .land(
            &branch("topic"),
            &config(vec![gate(
                "echo junk > junk.tmp; mkdir -p out && echo x > out/x",
            )]),
        )
        .unwrap();
    let tree = git(&f.main, &["ls-tree", "-r", "--name-only", &out.main_sha]);
    assert!(!tree
        .lines()
        .any(|l| l == "junk.tmp" || l.starts_with("out/")));
    let candidates = f.main.join(".fgos/runtime/git-candidates");
    let left = fs::read_dir(&candidates).map(|d| d.count()).unwrap_or(0);
    assert_eq!(left, 0, "no candidate directory is left");
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

#[test]
fn a_failing_gate_that_leaves_untracked_files_leaves_no_candidate() {
    // Owns: the refusal path of a gate in the unslotted candidate also frees the worktree.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let refusal = f
        .land(
            &branch("topic"),
            &config(vec![gate("echo junk > junk.tmp; exit 1")]),
        )
        .unwrap_err();
    assert_eq!(refusal.code, "land-gate-failed");
    let candidates = f.main.join(".fgos/runtime/git-candidates");
    assert_eq!(fs::read_dir(&candidates).map(|d| d.count()).unwrap_or(0), 0);
    assert_eq!(git(&f.main, &["worktree", "list"]).lines().count(), 1);
}

/// Run `during` with a second writer that waits for the target's merge slot the moment a land holds it and,
/// when it gets the slot, moves the target once (as any other land does under the slot). It gets the slot at the
/// first instant the land releases it, so a land that releases the slot between two of its own steps loses the
/// target there. A land that never releases the slot until it is done only meets that writer after it published.
fn second_writer_takes_the_first_release<T>(f: &Fixture, during: impl FnOnce() -> T) -> T {
    let name = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
    let done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        let writer = s.spawn(|| {
            // Wait until a land holds the slot, then queue behind it.
            while !done.load(Ordering::Relaxed) {
                if f.env
                    .driver
                    .acquire_merge_slot(&f.env.repo, &name, 0)
                    .is_err()
                {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let Ok(slot) = f.env.driver.acquire_merge_slot(&f.env.repo, &name, 20_000) else {
                return;
            };
            let tree = git(&f.main, &["rev-parse", "trunk^{tree}"]);
            let tip = git(&f.main, &["rev-parse", "trunk"]);
            let next = git(
                &f.main,
                &["commit-tree", &tree, "-p", &tip, "-m", "second writer"],
            );
            git(&f.main, &["update-ref", "refs/heads/trunk", &next, &tip]);
            drop(slot);
        });
        let result = during();
        done.store(true, Ordering::Relaxed);
        writer.join().unwrap();
        result
    })
}

#[test]
fn a_branch_land_that_adds_regenerated_files_never_releases_the_slot_between_its_steps() {
    // Owns: the slotted step builds its merge result once, with the files settled outside the slot, so a
    // waiting writer never gets the slot (and never moves the target) between the prepare and the publish of
    // one attempt. The older regeneration tests only see the land finish; a release between two prepares
    // also finishes it, after a lost race.
    let f = Fixture::new();
    f.topic("topic", &[("src.txt", "topic-src\n")]);
    let cfg = LandConfig {
        gates: vec![gate("true")],
        regenerate: Some(Regenerate {
            run: "cp src.txt census.txt".into(),
            files: vec!["census.txt".into()],
            when: vec!["src.txt".into()],
        }),
    };
    let out = second_writer_takes_the_first_release(&f, || f.land(&branch("topic"), &cfg).unwrap());
    assert_eq!(
        out.retries, 0,
        "no attempt lost the target to the waiting writer"
    );
    let delivered = f.remote_tip();
    assert_eq!(
        git(&f.main, &["show", &format!("{delivered}:census.txt")]),
        "topic-src"
    );
}

#[test]
fn a_gate_candidate_a_dead_land_left_is_freed_by_the_next_land() {
    // Owns: the land door's closing step frees a gate candidate whose builder died mid-gate, which no chain
    // records. The Git door owns the sweep itself; this proves the door calls it and reports it.
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    f.topic("other", &[("b", "other\n")]);
    let request = fgos_git::LandRequest {
        source: git(&f.main, &["rev-parse", "other"]),
        target: git(&f.main, &["rev-parse", "trunk"]),
        destination: "refs/heads/trunk".into(),
        message: "scratch".into(),
        squash: false,
        footprint: None,
        subtree: None,
        files: vec![],
    };
    let scratch = f
        .env
        .driver
        .gate_candidate(&f.env.repo, &request, "fixture", "dead-gate")
        .unwrap();
    let left = scratch.worktree.clone();
    std::mem::forget(scratch);
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let dead_pid = child.id();
    child.wait().unwrap();
    let owners = f.main.join(".git/fgos/git/gate-owners");
    let record = fs::read_dir(&owners)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    json["pid"] = dead_pid.into();
    fs::write(&record, serde_json::to_vec(&json).unwrap()).unwrap();
    let out = f
        .land(&branch("topic"), &config(vec![gate("true")]))
        .unwrap();
    assert!(!left.exists(), "the dead builder's candidate is gone");
    assert!(
        out.retained_note
            .as_deref()
            .is_some_and(|n| n.contains("freed gate candidates")),
        "{:?}",
        out.retained_note
    );
}

// Why no existing test proves it: the other index tests settle the same bytes outside and under the slot. Here
// the generator answers differently after the gate ran (a gate that changes what the generator reads), so the
// slotted settle differs from the gated one: the land must not push those bytes, it gates again on them.
#[test]
fn a_land_whose_slotted_index_differs_from_the_gated_one_is_gated_again_on_the_final_bytes() {
    let f = Fixture::new();
    running_plan_with_items(&f);
    f.topic("rows", &[(ITEM_C, &item_text(ID_C, "proposed"))]);
    let ext = f.temp.join("ext");
    let seen = f.temp.join("seen");
    fs::write(&ext, "1\n").unwrap();
    let script = f.temp.join("see.sh");
    fs::write(
        &script,
        format!(
            "cat {i} >> {s}; echo -- >> {s}; echo 2 > {e}\n",
            i = INDEX,
            s = seen.display(),
            e = ext.display()
        ),
    )
    .unwrap();
    let index = |_: &Path, _: &[String]| Ok(fs::read_to_string(&ext).unwrap());
    let next = || format!("idx-{}", f.ids.fetch_add(1, Ordering::Relaxed));
    let mut with_port = ports(&f.env, &next, 30_000);
    with_port.backlog_index = Some(BacklogPort {
        classify: &classify,
        index: &index,
        checkpoint: None,
    });
    let out = land(
        &row_branch_command(),
        &config(vec![gate(&format!("sh {}", script.display()))]),
        &with_port,
    )
    .unwrap();
    assert_eq!(out.retries, 1, "the first attempt lost its gate");
    assert_eq!(
        fs::read_to_string(&seen).unwrap(),
        "1\n--\n2\n--\n",
        "the gate ran again, on the bytes that landed"
    );
    assert_eq!(
        git(&f.main, &["show", &format!("{}:{INDEX}", out.main_sha)]),
        "2"
    );
}

/// A land whose gate moves the remote on each of its first three runs (every optimistic attempt loses the
/// push), and whose regeneration moves the remote and the local target together once the slot-first attempt
/// reaches it: the target then changes between that attempt's plan and its slotted prepare.
fn target_moves_before_the_slotted_prepare(f: &Fixture, every_time: bool) -> LandConfig {
    let count = f.temp.join("gate-runs");
    let done = f.temp.join("moved-local");
    let mv = format!(
        "cd {o} && git pull -q --ff-only origin trunk && echo $$ > moved-$$ && git add . && git commit -qm moved && git push -q origin trunk",
        o = f.other.display()
    );
    let gate_sh = f.temp.join("gate.sh");
    fs::write(
        &gate_sh,
        format!(
            "n=$(cat {c} 2>/dev/null || echo 0); n=$((n+1)); echo $n > {c}\n[ $n -le 3 ] || exit 0\n{mv}\n",
            c = count.display()
        ),
    )
    .unwrap();
    let guard = if every_time {
        String::new()
    } else {
        format!("[ -e {d} ] && exit 0; touch {d}\n", d = done.display())
    };
    let regen_sh = f.temp.join("regen.sh");
    fs::write(
        &regen_sh,
        format!(
            "[ -f {c} ] && [ \"$(cat {c})\" -ge 3 ] || exit 0\n{guard}{mv} && git -C {m} fetch -q origin trunk && git -C {m} merge -q --ff-only FETCH_HEAD\n",
            c = count.display(),
            m = f.main.display()
        ),
    )
    .unwrap();
    LandConfig {
        gates: vec![gate(&format!("sh {}", gate_sh.display()))],
        regenerate: Some(Regenerate {
            run: format!("sh {}", regen_sh.display()),
            files: vec!["census.txt".into()],
            when: Vec::new(),
        }),
    }
}

// Why no existing test proves it: the slotted prepare losing a race on the local target is a different loss
// from a rejected push. It reads the target again without spending a retry, so the land still ends delivered.
#[test]
fn the_target_moving_before_the_slotted_prepare_is_read_again_without_spending_a_retry() {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let out = f
        .land(
            &branch("topic"),
            &target_moves_before_the_slotted_prepare(&f, false),
        )
        .unwrap();
    assert_eq!(out.retries, 3, "only the three lost pushes were retries");
    assert_eq!(out.main_sha, f.remote_tip());
    assert_eq!(fs::read_to_string(f.main.join("a")).unwrap(), "incoming\n");
}

#[test]
fn a_target_that_moves_under_every_slot_first_attempt_ends_after_sixteen_rereads_with_nothing_landed(
) {
    let f = Fixture::new();
    f.topic("topic", &[("a", "incoming\n")]);
    let refusal = f
        .land(
            &branch("topic"),
            &target_moves_before_the_slotted_prepare(&f, true),
        )
        .unwrap_err();
    assert_eq!(refusal.code, "land-retries-exhausted");
    assert!(
        refusal
            .detail
            .contains("the target moved under 17 attempts to take the merge slot"),
        "{}",
        refusal.detail
    );
    assert!(!git_ok(
        &f.main,
        &["merge-base", "--is-ancestor", "topic", "trunk"]
    ));
}

#[test]
fn a_gate_command_runs_without_the_session_variables_and_keeps_the_rest() {
    let dir = std::env::temp_dir().join(format!("land-runner-env-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("out.log");
    let names = [
        "CLAUDE_CONFIG_DIR",
        "CLAUDE_PROJECT_DIR",
        "FGOS_HEAD_REQUEST_SOCKET",
        "FGOS_CONFINED",
        "FGOS_HEAD_TICKET_PROGRESS",
    ];
    for name in names {
        std::env::set_var(name, "inherited");
    }
    let command = "echo \"claude_config=[$CLAUDE_CONFIG_DIR] claude_project=[$CLAUDE_PROJECT_DIR] \
        socket=[$FGOS_HEAD_REQUEST_SOCKET] confined=[$FGOS_CONFINED] progress=[$FGOS_HEAD_TICKET_PROGRESS]\"; \
        echo \"path=[$PATH] home=[$HOME]\"";
    let ok = {
        use fgos_supervision::land::CommandRunner;
        ShellRunner
            .run(&dir, command, &File::create(&log).unwrap())
            .unwrap()
    };
    let out = fs::read_to_string(&log).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(ok, "{out}");
    assert!(
        out.contains("claude_config=[] claude_project=[] socket=[] confined=[] progress=[]"),
        "{out}"
    );
    assert!(
        out.contains(&format!("path=[{}]", std::env::var("PATH").unwrap())),
        "{out}"
    );
    assert!(
        out.contains(&format!("home=[{}]", std::env::var("HOME").unwrap())),
        "{out}"
    );
}

// ---- the portfolio checkpoint ------------------------------------------------------------------------------------
//
// The land's side of the checkpoint: what it hands the port, what it commits from the answer, what it settles. The
// reverse load, the render and the owner question are the composition root's, proven in
// `apps/fgos/tests/session_write_publish.rs` over the real record.

mod checkpoint {
    use super::*;
    use fgos_supervision::land::{
        Checkpoint, CheckpointCaller, CheckpointFile, CheckpointPort, CheckpointRefusal,
        CheckpointRequest, ClosingRow, LandRefusal, PlanClose, PlanRows, RenderedBlob, RowRefusal,
        Settlement, UnclosedRow,
    };
    use fgos_supervision::pending::PendingFile;
    use std::cell::RefCell;

    fn fixture_caller() -> CheckpointCaller {
        CheckpointCaller {
            handle: "fixture".into(),
            roles: vec!["lead:P09".into()],
            machine: "m1".into(),
            is_agent: true,
        }
    }

    type LoadFn<'a> = dyn Fn(&CheckpointRequest<'_>) -> Result<Checkpoint, CheckpointRefusal> + 'a;

    /// What the stand-in checkpoint's settle saw: the caller, the pending files carried and the deferred writes.
    type Settled = RefCell<Vec<(CheckpointCaller, Vec<PendingFile>, Vec<String>)>>;

    type PendingFn<'a> = dyn Fn() -> Result<Vec<PendingFile>, CheckpointRefusal> + 'a;

    /// The stand-in store of a land that asks nothing: it knows no done plan and answers every plan's rows closed.
    fn no_done_plans(_: &Path) -> Result<Vec<String>, CheckpointRefusal> {
        Ok(Vec::new())
    }

    fn close_nothing(plans: &[PlanRows]) -> Result<Vec<PlanClose>, CheckpointRefusal> {
        Ok(plans.iter().map(|_| PlanClose::default()).collect())
    }

    fn land_settling(
        f: &Fixture,
        command: &LandCommand,
        pending: &PendingFn<'_>,
        load: &LoadFn<'_>,
        settled: &Settled,
        settle_error: Option<&str>,
    ) -> Result<LandOutcome, LandRefusal> {
        let next = || format!("ckpt-{}", f.ids.fetch_add(1, Ordering::Relaxed));
        let mut with_port = ports(&f.env, &next, 30_000);
        let caller = fixture_caller();
        let close = close_nothing;
        let settle = |s: &Settlement<'_>| {
            settled.borrow_mut().push((
                s.caller.clone(),
                s.files.to_vec(),
                s.after_publish.to_vec(),
            ));
            settle_error.map_or(Ok(()), |why| Err(why.to_owned()))
        };
        with_port.backlog_index = Some(BacklogPort {
            classify: &classify,
            index: &fixture_index,
            checkpoint: Some(CheckpointPort {
                caller: &caller,
                pending,
                load,
                done_plans: &no_done_plans,
                close_items: &close,
                settle: &settle,
            }),
        });
        land(command, &config(vec![gate("true")]), &with_port)
    }

    fn land_through(
        f: &Fixture,
        command: &LandCommand,
        pending: &[PendingFile],
        load: &LoadFn<'_>,
    ) -> Result<LandOutcome, LandRefusal> {
        let list = || Ok(pending.to_vec());
        land_settling(f, command, &list, load, &RefCell::default(), None)
    }

    #[test]
    fn the_land_settles_its_checkpoint_only_after_publishing_and_reports_a_failed_settle() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        let row = PendingFile {
            path: "plans/backlog/p-eeeeeeeeee-new.md".into(),
            bytes: item_text("p-eeeeeeeeee", "proposed").into_bytes(),
        };
        let load = |_: &CheckpointRequest<'_>| {
            Ok(Checkpoint {
                after_publish: vec!["write-1".into()],
                ..Checkpoint::default()
            })
        };
        let list = || Ok(vec![row.clone()]);
        // A land the gate refuses has no outcome and settles nothing: no deferred store write is replayed.
        let settled = Settled::default();
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let next = || format!("ckpt-{}", f.ids.fetch_add(1, Ordering::Relaxed));
        let mut with_port = ports(&f.env, &next, 30_000);
        let caller = fixture_caller();
        let close = close_nothing;
        let settle = |s: &Settlement<'_>| {
            settled.borrow_mut().push((
                s.caller.clone(),
                s.files.to_vec(),
                s.after_publish.to_vec(),
            ));
            Ok(())
        };
        with_port.backlog_index = Some(BacklogPort {
            classify: &classify,
            index: &fixture_index,
            checkpoint: Some(CheckpointPort {
                caller: &caller,
                pending: &list,
                load: &load,
                done_plans: &no_done_plans,
                close_items: &close,
                settle: &settle,
            }),
        });
        land(
            &lead_paths(&[PLAN_PATH]),
            &config(vec![gate("false")]),
            &with_port,
        )
        .unwrap_err();
        assert!(
            settled.borrow().is_empty(),
            "a refused land settles nothing"
        );

        // A published land settles once while still holding the merge slot; a failing settle is its warning.
        let settled = Settled::default();
        let slot_held_in_settle = RefCell::new(false);
        let trunk_ref = fgos_git::RefName::parse("refs/heads/trunk").unwrap();
        let settle_checking_slot = |s: &Settlement<'_>| {
            let busy = f
                .env
                .driver
                .acquire_merge_slot(&f.env.repo, &trunk_ref, 0)
                .is_err();
            *slot_held_in_settle.borrow_mut() = busy;
            settled.borrow_mut().push((
                s.caller.clone(),
                s.files.to_vec(),
                s.after_publish.to_vec(),
            ));
            Err("render record not written".to_owned())
        };
        let next = || format!("ckpt-{}", f.ids.fetch_add(1, Ordering::Relaxed));
        let mut slot_port = ports(&f.env, &next, 30_000);
        slot_port.backlog_index = Some(BacklogPort {
            classify: &classify,
            index: &fixture_index,
            checkpoint: Some(CheckpointPort {
                caller: &caller,
                pending: &list,
                load: &load,
                done_plans: &no_done_plans,
                close_items: &close,
                settle: &settle_checking_slot,
            }),
        });
        let out = land(
            &lead_paths(&[PLAN_PATH]),
            &config(vec![gate("true")]),
            &slot_port,
        )
        .unwrap();
        assert!(
            *slot_held_in_settle.borrow(),
            "paths land must settle before releasing the merge slot"
        );
        assert_eq!(
            settled.borrow().as_slice(),
            [(
                fixture_caller(),
                vec![row.clone()],
                vec!["write-1".to_owned()]
            )]
        );
        assert_eq!(
            out.checkpoint_warning.as_deref(),
            Some("render record not written")
        );

        // A branch land settles once while still holding the merge slot, and releases it after.
        f.topic("topic-slot", &[("note.txt", "hi\n")]);
        let branch_settled = Settled::default();
        let branch_slot_held = RefCell::new(false);
        let branch_settle = |s: &Settlement<'_>| {
            let busy = f
                .env
                .driver
                .acquire_merge_slot(&f.env.repo, &trunk_ref, 0)
                .is_err();
            *branch_slot_held.borrow_mut() = busy;
            branch_settled.borrow_mut().push((
                s.caller.clone(),
                s.files.to_vec(),
                s.after_publish.to_vec(),
            ));
            Ok(())
        };
        let next = || format!("ckpt-{}", f.ids.fetch_add(1, Ordering::Relaxed));
        let mut branch_port = ports(&f.env, &next, 30_000);
        branch_port.backlog_index = Some(BacklogPort {
            classify: &classify,
            index: &fixture_index,
            checkpoint: Some(CheckpointPort {
                caller: &caller,
                pending: &list,
                load: &load,
                done_plans: &no_done_plans,
                close_items: &close,
                settle: &branch_settle,
            }),
        });
        land(
            &branch("topic-slot"),
            &config(vec![gate("true")]),
            &branch_port,
        )
        .unwrap();
        assert!(
            *branch_slot_held.borrow(),
            "branch land must settle before releasing the merge slot"
        );
        assert_eq!(branch_settled.borrow().len(), 1, "branch land settled once");
        let after = f
            .env
            .driver
            .acquire_merge_slot(&f.env.repo, &trunk_ref, 0)
            .expect("branch land releases merge slot once settle finishes");
        drop(after);
    }

    const DEMO: &str = "260101-0000-demo";
    const OTHER_ROW: &str = "plans/backlog/p-hhhhhhhhhh-other.md";

    /// A stand-in store for the plans-turning-done questions: the plans it calls `done`, its answer for a plan's rows,
    /// and what the land asked and handed over.
    struct Store<'a> {
        done: Vec<String>,
        answer: &'a dyn Fn(&PlanRows) -> PlanClose,
        asked_done: std::cell::Cell<u32>,
        asks: RefCell<Vec<Vec<PlanRows>>>,
        /// The `closing` rows and `judged` plans of each load the land made.
        loads: RefCell<Vec<(Vec<ClosingRow>, Vec<String>)>>,
        /// What every load keeps as the store has it, for the land's warning.
        notes: Vec<String>,
        /// The files a load renders while it has a judged plan, as the checkpoint renders the plan's `done`.
        judged_render: Vec<CheckpointFile>,
        /// The (plan, row) pairs a load cannot close while it holds that plan judged: it answers the first pair whose
        /// plan is judged, and nothing else.
        unclosed: Vec<(String, String)>,
    }

    impl<'a> Store<'a> {
        fn new(done: &[&str], answer: &'a dyn Fn(&PlanRows) -> PlanClose) -> Self {
            Self {
                done: done.iter().map(|d| d.to_string()).collect(),
                answer,
                asked_done: std::cell::Cell::new(0),
                asks: RefCell::default(),
                loads: RefCell::default(),
                notes: Vec::new(),
                judged_render: Vec::new(),
                unclosed: Vec::new(),
            }
        }
    }

    fn knows_every_row(_: &PlanRows) -> PlanClose {
        PlanClose::default()
    }

    fn refuses_row(row: &'static str) -> impl Fn(&PlanRows) -> PlanClose {
        move |_| PlanClose {
            unknown: Vec::new(),
            refused: Some(RowRefusal {
                row: row.to_owned(),
                refusal: CheckpointRefusal {
                    code: "transition-not-allowed".into(),
                    detail: "from blocked to done".into(),
                },
            }),
        }
    }

    fn land_with_store(
        f: &Fixture,
        command: &LandCommand,
        store: &Store<'_>,
    ) -> Result<LandOutcome, LandRefusal> {
        land_with_store_config(f, command, store, &config(vec![gate("true")]))
    }

    fn land_with_store_config(
        f: &Fixture,
        command: &LandCommand,
        store: &Store<'_>,
        land_config: &LandConfig,
    ) -> Result<LandOutcome, LandRefusal> {
        let next = || format!("ckpt-{}", f.ids.fetch_add(1, Ordering::Relaxed));
        let mut with_port = ports(&f.env, &next, 30_000);
        let caller = fixture_caller();
        let pending = || Ok(Vec::new());
        let done_plans = |_: &Path| {
            store.asked_done.set(store.asked_done.get() + 1);
            Ok(store.done.clone())
        };
        let load = |request: &CheckpointRequest<'_>| {
            store
                .loads
                .borrow_mut()
                .push((request.closing.to_vec(), request.judged.to_vec()));
            if let Some((plan, row)) = store
                .unclosed
                .iter()
                .find(|(plan, _)| request.judged.contains(plan))
            {
                return Ok(Checkpoint {
                    unclosed: Some(UnclosedRow {
                        plan: plan.clone(),
                        row: row.clone(),
                        code: "transition-not-allowed".into(),
                        detail: "from blocked to done".into(),
                    }),
                    ..Checkpoint::default()
                });
            }
            Ok(Checkpoint {
                files: if request.judged.is_empty() {
                    Vec::new()
                } else {
                    store.judged_render.clone()
                },
                notes: store.notes.clone(),
                ..Checkpoint::default()
            })
        };
        let close = |plans: &[PlanRows]| {
            store.asks.borrow_mut().push(plans.to_vec());
            Ok(plans.iter().map(|plan| (store.answer)(plan)).collect())
        };
        let settle = |_: &Settlement<'_>| Ok(());
        with_port.backlog_index = Some(BacklogPort {
            classify: &classify,
            index: &fixture_index,
            checkpoint: Some(CheckpointPort {
                caller: &caller,
                pending: &pending,
                done_plans: &done_plans,
                load: &load,
                close_items: &close,
                settle: &settle,
            }),
        });
        land(command, land_config, &with_port)
    }

    /// A trunk holding the demo plan `running` over two rows, and one new row file ready to land beside it.
    fn demo_with_a_new_row(f: &Fixture) {
        running_plan_with_items(f);
        fs::write(
            f.main.join(OTHER_ROW),
            item_text("p-hhhhhhhhhh", "proposed"),
        )
        .unwrap();
    }

    fn closing(id: &str) -> ClosingRow {
        ClosingRow {
            id: id.into(),
            plan: DEMO.into(),
        }
    }

    #[test]
    fn a_plan_the_store_calls_done_is_asked_once_for_all_its_rows_and_handed_to_the_load_with_its_plan(
    ) {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let store = Store::new(&[DEMO], &knows_every_row);
        land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        assert_eq!(
            *store.asks.borrow(),
            vec![vec![PlanRows {
                plan: DEMO.into(),
                rows: vec![ID_A.into(), ID_B.into()],
            }]]
        );
        assert_eq!(store.asked_done.get(), 1);
        assert_eq!(
            *store.loads.borrow(),
            vec![(vec![closing(ID_A), closing(ID_B)], vec![DEMO.to_owned()])]
        );
        assert!(
            committed(&f, ITEM_A).contains("status: in-flight"),
            "a row the store closes after the publish is not closed through its file"
        );
    }

    #[test]
    fn a_row_the_store_does_not_know_closes_through_its_file_and_the_rest_through_the_store() {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let unknown_b = |_: &PlanRows| PlanClose {
            unknown: vec![ID_B.into()],
            refused: None,
        };
        let store = Store::new(&[DEMO], &unknown_b);
        land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        assert!(committed(&f, ITEM_B).contains("status: done"));
        assert!(committed(&f, ITEM_A).contains("status: in-flight"));
        assert_eq!(
            *store.loads.borrow(),
            vec![(vec![closing(ID_A)], vec![DEMO.to_owned()])]
        );
    }

    #[test]
    fn another_plans_row_the_table_refuses_holds_that_plan_back_and_the_warning_names_plan_and_row()
    {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let refuse_b = refuses_row(ID_B);
        let store = Store::new(&[DEMO], &refuse_b);
        let out = land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        let warning = out.checkpoint_warning.expect("the held plan is reported");
        for part in [DEMO, ID_B, "transition-not-allowed"] {
            assert!(warning.contains(part), "{part} missing from {warning}");
        }
        assert_eq!(
            *store.loads.borrow(),
            vec![(Vec::new(), Vec::new())],
            "a held plan hands the load neither its rows nor its name"
        );
        assert!(committed(&f, ITEM_B).contains("status: proposed"));
        assert!(committed(&f, OTHER_ROW).contains("p-hhhhhhhhhh"));
    }

    #[test]
    fn a_row_the_table_refuses_refuses_the_land_of_its_own_plan_naming_the_plan_and_the_row() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
        let tip = f.remote_tip();
        let refuse_b = refuses_row(ID_B);
        let store = Store::new(&[], &refuse_b);
        let refusal = land_with_store(&f, &lead_paths(&[PLAN_PATH]), &store).unwrap_err();
        assert_eq!(refusal.code, "transition-not-allowed", "{refusal}");
        assert!(
            refusal.detail.contains(DEMO) && refusal.detail.contains(ID_B),
            "{refusal}"
        );
        assert_eq!(f.remote_tip(), tip);
    }

    #[test]
    fn a_store_only_done_plan_is_the_lands_own_when_the_land_commits_another_file_of_its_directory()
    {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let notes = format!("plans/{DEMO}/notes.md");
        fs::write(f.main.join(&notes), "notes\n").unwrap();
        let refuse_b = refuses_row(ID_B);
        let store = Store::new(&[DEMO], &refuse_b);
        let refusal = land_with_store(&f, &paths(&[OTHER_ROW, &notes]), &store).unwrap_err();
        assert_eq!(refusal.code, "transition-not-allowed", "{refusal}");
        assert!(refusal.detail.contains(ID_B), "{refusal}");
    }

    #[test]
    fn a_plan_whose_cited_row_file_is_missing_is_held_when_another_plans_and_refuses_when_its_own()
    {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        git(&f.main, &["rm", "-q", "-f", ITEM_B]);
        git(&f.main, &["commit", "-qm", "drop row file"]);
        git(&f.main, &["push", "-q", "origin", "trunk"]);
        fs::write(
            f.main.join(OTHER_ROW),
            item_text("p-hhhhhhhhhh", "proposed"),
        )
        .unwrap();
        let store = Store::new(&[DEMO], &knows_every_row);
        let out = land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        let warning = out.checkpoint_warning.expect("the held plan is reported");
        assert!(
            warning.contains(DEMO)
                && warning.contains(ID_B)
                && warning.contains("land-backlog-item-missing"),
            "{warning}"
        );
        assert_eq!(*store.asks.borrow(), Vec::<Vec<PlanRows>>::new());
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
        let refusal = land_with_store(&f, &lead_paths(&[PLAN_PATH]), &store).unwrap_err();
        assert_eq!(refusal.code, "land-backlog-item-missing", "{refusal}");
        assert!(
            refusal.detail.contains(DEMO) && refusal.detail.contains(ID_B),
            "{refusal}"
        );
    }

    #[test]
    fn a_plan_done_in_its_file_and_in_the_store_is_judged_once() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
        let store = Store::new(&[DEMO], &knows_every_row);
        land_with_store(&f, &lead_paths(&[PLAN_PATH]), &store).unwrap();
        let asks = store.asks.borrow();
        assert_eq!(asks.len(), 1);
        assert_eq!(asks[0].len(), 1, "{asks:?}");
    }

    #[test]
    fn a_plan_the_target_tip_already_calls_done_is_not_judged_again() {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("done", &CITED)).unwrap();
        git(&f.main, &["add", PLAN_PATH]);
        git(&f.main, &["commit", "-qm", "plan done"]);
        git(&f.main, &["push", "-q", "origin", "trunk"]);
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let store = Store::new(&[DEMO], &knows_every_row);
        land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        assert!(store.asks.borrow().is_empty());
        assert_eq!(*store.loads.borrow(), vec![(Vec::new(), Vec::new())]);
    }

    #[test]
    fn a_land_that_does_not_feed_the_index_never_asks_the_store_about_plans() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::write(f.main.join("note.txt"), "hi\n").unwrap();
        let store = Store::new(&[DEMO], &knows_every_row);
        land_with_store(&f, &paths(&["note.txt"]), &store).unwrap();
        assert_eq!(store.asked_done.get(), 0);
        assert!(store.asks.borrow().is_empty());
        assert!(store.loads.borrow().is_empty());
    }

    #[test]
    fn a_branch_land_judges_the_plans_the_store_calls_done_and_reports_a_held_one() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        f.topic(
            "topic-done-plan",
            &[(OTHER_ROW, &item_text("p-hhhhhhhhhh", "proposed"))],
        );
        let store = Store::new(&[DEMO], &knows_every_row);
        land_with_store(&f, &branch("topic-done-plan"), &store).unwrap();
        let loads = store.loads.borrow();
        assert_eq!(
            loads.last().unwrap(),
            &(vec![closing(ID_A), closing(ID_B)], vec![DEMO.to_owned()])
        );

        let f = Fixture::new();
        running_plan_with_items(&f);
        f.topic(
            "topic-held-plan",
            &[(OTHER_ROW, &item_text("p-hhhhhhhhhh", "proposed"))],
        );
        let refuse_a = refuses_row(ID_A);
        let store = Store::new(&[DEMO], &refuse_a);
        let out = land_with_store(&f, &branch("topic-held-plan"), &store).unwrap();
        let warning = out.checkpoint_warning.expect("the held plan is reported");
        assert!(
            warning.contains(DEMO) && warning.contains(ID_A),
            "{warning}"
        );
        assert_eq!(
            store.loads.borrow().last().unwrap(),
            &(Vec::new(), Vec::new())
        );
    }

    #[test]
    fn a_note_the_checkpoint_keeps_reaches_the_warning_of_a_paths_land_and_of_a_branch_land() {
        let note = "plan demo closes row p-aaaaaaaaaa but the store keeps it at blocked";
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let mut store = Store::new(&[], &knows_every_row);
        store.notes = vec![note.to_owned()];
        let out = land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        assert_eq!(out.checkpoint_warning.as_deref(), Some(note));

        let f = Fixture::new();
        running_plan_with_items(&f);
        f.topic(
            "topic-note",
            &[(OTHER_ROW, &item_text("p-hhhhhhhhhh", "proposed"))],
        );
        let mut store = Store::new(&[], &knows_every_row);
        store.notes = vec![note.to_owned()];
        let out = land_with_store(&f, &branch("topic-note"), &store).unwrap();
        assert_eq!(out.checkpoint_warning.as_deref(), Some(note));
    }

    #[test]
    fn another_plans_row_that_turns_blocked_during_the_gates_holds_that_plan_without_refusing_a_branch_land(
    ) {
        let f = Fixture::new();
        running_plan_with_items(&f);
        f.topic(
            "topic-blocked-in-gates",
            &[(OTHER_ROW, &item_text("p-hhhhhhhhhh", "proposed"))],
        );
        // The first question finds the row closable; every later one finds it blocked.
        let asked = std::cell::Cell::new(0u32);
        let refuse_b = refuses_row(ID_B);
        let answer = |plan: &PlanRows| {
            asked.set(asked.get() + 1);
            if asked.get() == 1 {
                PlanClose::default()
            } else {
                refuse_b(plan)
            }
        };
        let done_text = plan_with_sources("done", &CITED);
        let mut store = Store::new(&[DEMO], &answer);
        // The checkpoint renders the plan's `done` while it holds it judged, and that render rides into the candidate.
        store.judged_render = vec![CheckpointFile {
            path: PLAN_PATH.into(),
            bytes: Some(done_text.into_bytes()),
        }];
        let out = land_with_store(&f, &branch("topic-blocked-in-gates"), &store)
            .expect("another plan's row never stops the land");
        let warning = out.checkpoint_warning.expect("the held plan is reported");
        assert!(
            warning.contains(DEMO) && warning.contains(ID_B),
            "{warning}"
        );
        assert!(
            committed(&f, PLAN_PATH).contains("status: running"),
            "the held plan is not rendered done"
        );
        assert!(committed(&f, OTHER_ROW).contains("p-hhhhhhhhhh"));
    }

    #[test]
    fn a_row_cited_by_two_accepted_plans_closes_once_under_the_first_plan_by_name() {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let second = "260101-0001-second";
        fs::create_dir_all(f.main.join(format!("plans/{second}"))).unwrap();
        fs::write(
            f.main.join(format!("plans/{second}/plan.md")),
            plan_with_sources("running", &[ID_A]),
        )
        .unwrap();
        git(&f.main, &["add", "."]);
        git(&f.main, &["commit", "-qm", "second plan"]);
        git(&f.main, &["push", "-q", "origin", "trunk"]);
        fs::write(
            f.main.join(OTHER_ROW),
            item_text("p-hhhhhhhhhh", "proposed"),
        )
        .unwrap();
        let store = Store::new(&[second, DEMO], &knows_every_row);
        land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        let loads = store.loads.borrow();
        let (closing_rows, judged) = loads.last().unwrap();
        assert_eq!(
            closing_rows,
            &vec![closing(ID_A), closing(ID_B)],
            "the row both plans cite closes once, under the plan that sorts first"
        );
        assert_eq!(judged, &vec![DEMO.to_owned(), second.to_owned()]);
    }

    #[test]
    fn a_plan_held_in_one_attempt_is_judged_afresh_when_the_land_retries() {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        // The first attempt finds the row blocked and moves the remote under the land; the retry finds it closable.
        let asked = std::cell::Cell::new(0u32);
        let refuse_b = refuses_row(ID_B);
        let answer = |plan: &PlanRows| {
            asked.set(asked.get() + 1);
            if asked.get() == 1 {
                f.move_remote("moved.txt", "from elsewhere\n");
                refuse_b(plan)
            } else {
                PlanClose::default()
            }
        };
        let store = Store::new(&[DEMO], &answer);
        let out = land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        assert_eq!(out.retries, 1);
        assert_eq!(
            out.checkpoint_warning, None,
            "the hold of the first attempt does not outlive it"
        );
        assert_eq!(
            store.loads.borrow().last().unwrap(),
            &(vec![closing(ID_A), closing(ID_B)], vec![DEMO.to_owned()])
        );
    }

    /// The demo plan plus a second plan citing `ID_A` as well, both landed `running`; a new row waits beside them.
    fn two_plans_sharing_a_row(f: &Fixture, second: &str) {
        demo_with_a_new_row(f);
        fs::create_dir_all(f.main.join(format!("plans/{second}"))).unwrap();
        fs::write(
            f.main.join(format!("plans/{second}/plan.md")),
            plan_with_sources("running", &[ID_A]),
        )
        .unwrap();
        git(&f.main, &["add", "."]);
        git(&f.main, &["commit", "-qm", "second plan"]);
        git(&f.main, &["push", "-q", "origin", "trunk"]);
        fs::write(
            f.main.join(OTHER_ROW),
            item_text("p-hhhhhhhhhh", "proposed"),
        )
        .unwrap();
    }

    fn closing_under(id: &str, plan: &str) -> ClosingRow {
        ClosingRow {
            id: id.into(),
            plan: plan.into(),
        }
    }

    #[test]
    fn a_plan_the_load_cannot_close_a_row_of_is_held_and_the_land_judges_again_without_it() {
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let mut store = Store::new(&[DEMO], &knows_every_row);
        store.unclosed = vec![(DEMO.into(), ID_B.into())];
        let out = land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        let warning = out.checkpoint_warning.expect("the held plan is reported");
        for part in [DEMO, ID_B, "transition-not-allowed"] {
            assert!(warning.contains(part), "{part} missing from {warning}");
        }
        assert_eq!(
            *store.loads.borrow(),
            vec![
                (vec![closing(ID_A), closing(ID_B)], vec![DEMO.to_owned()]),
                (Vec::new(), Vec::new()),
            ],
            "the second load is the one a land that never judged the plan would make"
        );
        assert!(committed(&f, ITEM_B).contains("status: proposed"));

        let f = Fixture::new();
        running_plan_with_items(&f);
        f.topic(
            "topic-unclosed",
            &[(OTHER_ROW, &item_text("p-hhhhhhhhhh", "proposed"))],
        );
        let mut store = Store::new(&[DEMO], &knows_every_row);
        store.unclosed = vec![(DEMO.into(), ID_B.into())];
        let out = land_with_store(&f, &branch("topic-unclosed"), &store).unwrap();
        let warning = out.checkpoint_warning.expect("the held plan is reported");
        assert!(
            warning.contains(DEMO) && warning.contains(ID_B),
            "{warning}"
        );
        assert_eq!(
            store.loads.borrow().last().unwrap(),
            &(Vec::new(), Vec::new())
        );
        assert!(committed(&f, ITEM_B).contains("status: proposed"));
    }

    #[test]
    fn a_row_cited_by_a_held_plan_and_an_accepted_plan_closes_under_the_accepted_plan() {
        let f = Fixture::new();
        let second = "260101-0001-second";
        two_plans_sharing_a_row(&f, second);
        let mut store = Store::new(&[second, DEMO], &knows_every_row);
        store.unclosed = vec![(DEMO.into(), ID_B.into())];
        let out = land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        let loads = store.loads.borrow();
        assert_eq!(
            *loads,
            vec![
                (
                    vec![closing(ID_A), closing(ID_B)],
                    vec![DEMO.to_owned(), second.to_owned()]
                ),
                (vec![closing_under(ID_A, second)], vec![second.to_owned()]),
            ],
            "the shared row stays open under the held plan no longer"
        );
        let warning = out.checkpoint_warning.expect("the held plan is reported");
        assert!(
            warning.contains(DEMO) && warning.contains(ID_B),
            "{warning}"
        );
    }

    #[test]
    fn a_shared_row_the_lands_own_plan_cannot_close_after_another_plan_was_held_refuses_the_land() {
        let f = Fixture::new();
        let second = "260101-0001-second";
        two_plans_sharing_a_row(&f, second);
        let own_plan = format!("plans/{second}/plan.md");
        fs::write(f.main.join(&own_plan), plan_with_sources("done", &[ID_A])).unwrap();
        let tip = f.remote_tip();
        let mut store = Store::new(&[DEMO], &knows_every_row);
        store.unclosed = vec![(DEMO.into(), ID_B.into()), (second.into(), ID_A.into())];
        let refusal = land_with_store(&f, &paths(&[&own_plan]), &store).unwrap_err();
        assert_eq!(refusal.code, "transition-not-allowed", "{refusal}");
        assert!(
            refusal.detail.contains(second) && refusal.detail.contains(ID_A),
            "{refusal}"
        );
        assert_eq!(
            store.loads.borrow().len(),
            2,
            "the held plan was dropped first"
        );
        assert_eq!(f.remote_tip(), tip);
    }

    #[test]
    fn a_row_unknown_to_the_store_that_only_a_held_plan_cites_is_not_written_done() {
        let unknown_b = |_: &PlanRows| PlanClose {
            unknown: vec![ID_B.into()],
            refused: None,
        };
        let f = Fixture::new();
        demo_with_a_new_row(&f);
        let mut store = Store::new(&[DEMO], &unknown_b);
        store.unclosed = vec![(DEMO.into(), ID_A.into())];
        land_with_store(&f, &paths(&[OTHER_ROW]), &store).unwrap();
        assert!(
            committed(&f, ITEM_B).contains("status: proposed"),
            "a held plan closes no row through its file"
        );
        assert!(committed(&f, ITEM_A).contains("status: in-flight"));

        let f = Fixture::new();
        running_plan_with_items(&f);
        f.topic(
            "topic-unknown-held",
            &[(OTHER_ROW, &item_text("p-hhhhhhhhhh", "proposed"))],
        );
        let mut store = Store::new(&[DEMO], &unknown_b);
        store.unclosed = vec![(DEMO.into(), ID_A.into())];
        land_with_store(&f, &branch("topic-unknown-held"), &store).unwrap();
        assert!(committed(&f, ITEM_B).contains("status: proposed"));
        assert!(committed(&f, ITEM_A).contains("status: in-flight"));
    }

    #[test]
    fn a_branch_land_commits_the_pending_widen_and_the_checkpoint_render_of_one_plan_file() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::create_dir_all(f.main.join("plans/p")).unwrap();
        fs::write(f.main.join("plans/p/plan.md"), WIDEN_PLAN).unwrap();
        git(&f.main, &["add", "."]);
        git(&f.main, &["commit", "-qm", "add plan p"]);
        git(&f.main, &["push", "-q", "origin", "trunk"]);
        f.topic(
            "topic-widen-render",
            &[
                (OTHER_ROW, &item_text("p-hhhhhhhhhh", "proposed")),
                ("plans/p/reports/r.md", "report\n"),
            ],
        );
        let store = fgos_supervision::pending::PendingStore::under(&f.main);
        store.record("p", &widen("1", "lib/one.rs", 1)).unwrap();
        let mut command = branch("topic-widen-render");
        command.pending_widens = store.read_all().unwrap();
        // The render reads the plan file the land holds and keeps it, as the checkpoint renders over its text.
        let load = |request: &CheckpointRequest<'_>| {
            let plan = fs::read_to_string(request.root.join("plans/p/plan.md")).unwrap();
            Ok(Checkpoint {
                files: vec![CheckpointFile {
                    path: "plans/p/plan.md".into(),
                    bytes: Some(format!("{plan}\nrendered by the checkpoint\n").into_bytes()),
                }],
                ..Checkpoint::default()
            })
        };
        let list = || Ok(Vec::new());
        let out = land_settling(&f, &command, &list, &load, &Settled::default(), None).unwrap();
        let plan = committed(&f, "plans/p/plan.md");
        assert!(plan.contains("- lib/one.rs"), "the widen is lost: {plan}");
        assert!(
            plan.contains("rendered by the checkpoint"),
            "the render is lost: {plan}"
        );
        assert_eq!(out.widens_settled.len(), 1);
    }

    #[test]
    fn a_pending_row_is_counted_by_the_index_in_the_land_that_carries_it() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        let row = PendingFile {
            path: "plans/backlog/p-ffffffffff-new.md".into(),
            bytes: item_text("p-ffffffffff", "proposed").into_bytes(),
        };
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let nothing = |_: &CheckpointRequest<'_>| Ok(Checkpoint::default());
        land_through(
            &f,
            &lead_paths(&[PLAN_PATH]),
            std::slice::from_ref(&row),
            &nothing,
        )
        .unwrap();
        assert!(
            committed(&f, INDEX).contains("p-ffffffffff-new.md"),
            "the generator saw the carried row: {}",
            committed(&f, INDEX)
        );
    }

    #[test]
    fn a_pending_row_the_checkpoint_renders_is_committed_rendered_never_as_its_raw_bytes() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        let row = PendingFile {
            path: "plans/backlog/p-gggggggggg-new.md".into(),
            bytes: item_text("p-gggggggggg", "proposed").into_bytes(),
        };
        let current = item_text("p-gggggggggg", "in-flight");
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let load = |_: &CheckpointRequest<'_>| {
            Ok(Checkpoint {
                files: vec![CheckpointFile {
                    path: row.path.clone(),
                    bytes: Some(current.clone().into_bytes()),
                }],
                ..Checkpoint::default()
            })
        };
        land_through(
            &f,
            &lead_paths(&[PLAN_PATH]),
            std::slice::from_ref(&row),
            &load,
        )
        .unwrap();
        assert_eq!(committed(&f, &row.path), current.trim_end());
    }

    fn blob(target: &str, path: &str, text: &str) -> RenderedBlob {
        RenderedBlob {
            target: target.into(),
            path: path.into(),
            sha: "0".repeat(40),
            text: text.into(),
            version: "v1".into(),
            position: 3,
        }
    }

    fn committed(f: &Fixture, path: &str) -> String {
        git(&f.main, &["show", &format!("HEAD:{path}")])
    }

    #[test]
    fn land_commits_checkpoint_answer_and_passes_the_writer() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        let edited = item_text(ID_A, "proposed");
        fs::write(f.main.join(ITEM_A), &edited).unwrap();
        let seen: RefCell<Vec<(Vec<String>, CheckpointCaller, String)>> = RefCell::default();
        let load = |req: &CheckpointRequest<'_>| {
            let text = fs::read_to_string(req.root.join(ITEM_A)).unwrap();
            seen.borrow_mut()
                .push((req.committing.to_vec(), req.caller.clone(), text.clone()));
            let rendered = text.replace("priority: P2\n", "priority: P2\nrendered: yes\n");
            Ok(Checkpoint {
                files: vec![CheckpointFile {
                    path: ITEM_A.into(),
                    bytes: Some(rendered.clone().into_bytes()),
                }],
                rendered: vec![blob(ID_A, ITEM_A, &rendered)],
                after_publish: Vec::new(),
                notes: Vec::new(),
                unclosed: None,
            })
        };
        let out = land_through(&f, &paths(&[ITEM_A]), &[], &load).unwrap();
        let seen = seen.borrow();
        let (committing, caller, text) = &seen[0];
        assert!(committing.contains(&ITEM_A.to_owned()), "{committing:?}");
        assert_eq!(
            caller,
            &fixture_caller(),
            "the resolved caller is passed through"
        );
        assert_eq!(text, &edited, "the checkpoint reads the edit as landed");
        assert!(committed(&f, ITEM_A).contains("rendered: yes"));
        assert!(committed(&f, ITEM_A).contains("status: proposed"));
        assert_eq!(out.checkpoint_rendered.len(), 1);
        assert_eq!(out.checkpoint_rendered[0].target, ID_A);
        assert!(out.files_settled.is_empty());
    }

    #[test]
    fn land_refused_by_checkpoint_leaves_tips_and_files() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        let edited = item_text(ID_A, "not-a-status");
        fs::write(f.main.join(ITEM_A), &edited).unwrap();
        let (tip, index) = (
            f.remote_tip(),
            fs::read_to_string(f.main.join(INDEX)).unwrap(),
        );
        let load = |_: &CheckpointRequest<'_>| {
            Err(CheckpointRefusal {
                code: "land-reverse-load-refused".into(),
                detail: format!("{ITEM_A}: status: status-transition-refused"),
            })
        };
        let refusal = land_through(&f, &paths(&[ITEM_A]), &[], &load).unwrap_err();
        assert_eq!(refusal.code, "land-reverse-load-refused", "{refusal}");
        assert!(refusal.detail.contains("status-transition-refused"));
        assert_eq!((f.remote_tip(), f.local_tip()), (tip.clone(), tip));
        // The caller's edit stays as it was; the door's own index write is put back.
        assert_eq!(fs::read_to_string(f.main.join(ITEM_A)).unwrap(), edited);
        assert_eq!(fs::read_to_string(f.main.join(INDEX)).unwrap(), index);
    }

    #[test]
    fn land_commits_the_checkpoint_render_over_a_hand_edit() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::write(f.main.join(ITEM_A), item_text(ID_A, "proposed")).unwrap();
        let asked = RefCell::new(0u32);
        // The store's value wins: the checkpoint asks once and answers the file re-rendered to the store's.
        let load = |_: &CheckpointRequest<'_>| {
            *asked.borrow_mut() += 1;
            let store = item_text(ID_A, "in-flight").replace("priority: P2\n", "priority: P1\n");
            Ok(Checkpoint {
                files: vec![CheckpointFile {
                    path: ITEM_A.into(),
                    bytes: Some(store.clone().into_bytes()),
                }],
                rendered: vec![blob(ID_A, ITEM_A, &store)],
                after_publish: Vec::new(),
                notes: Vec::new(),
                unclosed: None,
            })
        };
        land_through(&f, &paths(&[ITEM_A]), &[], &load).unwrap();
        assert_eq!(*asked.borrow(), 1);
        assert_eq!(
            committed(&f, ITEM_A),
            item_text(ID_A, "in-flight")
                .replace("priority: P2\n", "priority: P1\n")
                .trim_end()
        );
    }

    #[test]
    fn checkpoint_renders_changed_items() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        // The land names only the plan; the item changed in the store is not a path the caller named.
        fs::write(
            f.main.join(PLAN_PATH),
            plan_with_sources("running", &["p-bbbbbbbbbb"]),
        )
        .unwrap();
        let rendered = item_text(ID_B, "in-flight");
        let load = |req: &CheckpointRequest<'_>| {
            assert!(req.committing.contains(&PLAN_PATH.to_owned()));
            Ok(Checkpoint {
                files: vec![CheckpointFile {
                    path: ITEM_B.into(),
                    bytes: Some(rendered.clone().into_bytes()),
                }],
                rendered: vec![blob(ID_B, ITEM_B, &rendered)],
                after_publish: Vec::new(),
                notes: Vec::new(),
                unclosed: None,
            })
        };
        land_through(&f, &lead_paths(&[PLAN_PATH]), &[], &load).unwrap();
        assert_eq!(committed(&f, ITEM_B), rendered.trim_end());
        let changed = git(&f.main, &["show", "--name-only", "--format=", "HEAD"]);
        assert!(changed.lines().any(|l| l == ITEM_B), "{changed}");
        assert!(!changed.lines().any(|l| l == ITEM_A), "{changed}");
    }

    #[test]
    fn checkpoint_renders_artifact_facts() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        // A plan whose status the store holds as `ready` lands with it in its frontmatter and its phase table.
        let ready = format!(
            "{}\n| 01 | one | ready |\n",
            plan_with_sources("ready", &CITED)
        );
        let load = |_: &CheckpointRequest<'_>| {
            Ok(Checkpoint {
                files: vec![CheckpointFile {
                    path: PLAN_PATH.into(),
                    bytes: Some(ready.clone().into_bytes()),
                }],
                rendered: vec![blob("plan:260101-0000-demo", PLAN_PATH, &ready)],
                after_publish: Vec::new(),
                notes: Vec::new(),
                unclosed: None,
            })
        };
        let out = land_through(&f, &paths(&[PLAN_PATH]), &[], &load).unwrap();
        let text = committed(&f, PLAN_PATH);
        assert!(text.contains("status: ready"), "{text}");
        assert!(text.contains("| 01 | one | ready |"), "{text}");
        assert_eq!(out.checkpoint_rendered[0].target, "plan:260101-0000-demo");
    }

    #[test]
    fn pending_row_rides_next_portfolio_land() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        let row = PendingFile {
            path: "plans/backlog/p-dddddddddd-new.md".into(),
            bytes: item_text("p-dddddddddd", "proposed").into_bytes(),
        };
        let nothing = |_: &CheckpointRequest<'_>| Ok(Checkpoint::default());

        // A land that touches no portfolio file leaves the row waiting.
        fs::write(f.main.join("code.txt"), "x\n").unwrap();
        let out = land_through(
            &f,
            &paths(&["code.txt"]),
            std::slice::from_ref(&row),
            &nothing,
        )
        .unwrap();
        assert!(out.files_settled.is_empty());
        assert_eq!(git(&f.main, &["ls-files", &row.path]).trim(), "");

        // A refused land carries nothing and settles nothing.
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let tip = f.remote_tip();
        let refuse = |_: &CheckpointRequest<'_>| {
            Err(CheckpointRefusal {
                code: "land-reverse-load-refused".into(),
                detail: "no".into(),
            })
        };
        land_through(
            &f,
            &lead_paths(&[PLAN_PATH]),
            std::slice::from_ref(&row),
            &refuse,
        )
        .unwrap_err();
        assert_eq!(f.remote_tip(), tip);
        assert!(
            !f.main.join(&row.path).exists(),
            "a refused land leaves no row file"
        );

        // The next land that touches the portfolio carries it, and the outcome names exactly what it carried.
        let seen = RefCell::new(Vec::new());
        let load = |req: &CheckpointRequest<'_>| {
            seen.borrow_mut()
                .push((req.pending.to_vec(), req.committing.to_vec()));
            Ok(Checkpoint::default())
        };
        let out = land_through(
            &f,
            &lead_paths(&[PLAN_PATH]),
            std::slice::from_ref(&row),
            &load,
        )
        .unwrap();
        assert_eq!(out.files_settled, vec![row.clone()]);
        assert_eq!(seen.borrow()[0].0, vec![row.clone()]);
        assert!(seen.borrow()[0].1.contains(&row.path));
        assert_eq!(
            committed(&f, &row.path).as_bytes(),
            row.bytes.trim_ascii_end()
        );
    }

    #[test]
    fn a_branch_land_never_commits_a_stale_outside_slot_render_or_raw_pending_row() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        // `trunk` already holds v2 of ITEM_A (from land B).
        let v1 = item_text(ID_A, "proposed");
        let v2 = item_text(ID_A, "parked");
        fs::write(f.main.join(ITEM_A), &v2).unwrap();
        let nothing = |_: &CheckpointRequest<'_>| Ok(Checkpoint::default());
        land_through(&f, &paths(&[ITEM_A]), &[], &nothing).unwrap();
        assert_eq!(committed(&f, ITEM_A), v2.trim_end());

        // Branch A edits a plan file (portfolio-touching branch land).
        f.topic(
            "topic-stale",
            &[(PLAN_PATH, &plan_with_sources("draft", &CITED))],
        );
        let pending_row = PendingFile {
            path: "plans/backlog/p-9999999999-stale.md".into(),
            bytes: item_text("p-9999999999", "proposed").into_bytes(),
        };
        // Call 1 (outside slot): returns v1 for ITEM_A and sees `pending_row`.
        // Call 2 (under slot, after land B settled): pending is empty and checkpoint skips ITEM_A
        // (simulating `unchanged && !pending_row`). Neither v1 nor raw `pending_row` may reach trunk.
        let calls = RefCell::new(0u32);
        let pending = || {
            if *calls.borrow() == 0 {
                Ok(vec![pending_row.clone()])
            } else {
                Ok(Vec::new())
            }
        };
        let load = |_: &CheckpointRequest<'_>| {
            let mut n = calls.borrow_mut();
            *n += 1;
            if *n == 1 {
                Ok(Checkpoint {
                    files: vec![CheckpointFile {
                        path: ITEM_A.into(),
                        bytes: Some(v1.clone().into_bytes()),
                    }],
                    rendered: vec![blob(ID_A, ITEM_A, &v1)],
                    after_publish: Vec::new(),
                    notes: Vec::new(),
                    unclosed: None,
                })
            } else {
                Ok(Checkpoint::default())
            }
        };
        land_settling(
            &f,
            &branch("topic-stale"),
            &pending,
            &load,
            &Settled::default(),
            None,
        )
        .unwrap();
        assert_eq!(
            committed(&f, ITEM_A),
            v2.trim_end(),
            "stale outside-slot render must not revert target tip"
        );
        assert_eq!(
            git(&f.main, &["ls-files", &pending_row.path]).trim(),
            "",
            "stale outside-slot raw pending row must not reach trunk"
        );
    }

    #[test]
    fn land_refuses_when_pending_or_base_blob_read_fails() {
        let f = Fixture::new();
        running_plan_with_items(&f);
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let pending_err = || {
            Err(CheckpointRefusal {
                code: "pending-file-unreadable".into(),
                detail: "permission denied".into(),
            })
        };
        let load = |_: &CheckpointRequest<'_>| Ok(Checkpoint::default());
        let refused = land_settling(
            &f,
            &lead_paths(&[PLAN_PATH]),
            &pending_err,
            &load,
            &Settled::default(),
            None,
        )
        .unwrap_err();
        assert_eq!(refused.code, "pending-file-unreadable", "{refused}");
        assert!(refused.detail.contains("permission denied"), "{refused}");

        // `base` reading a non-UTF-8 portfolio blob at the target tip refuses instead of returning None.
        let non_utf8_path = "plans/demo/notes.md";
        fs::create_dir_all(f.main.join("plans/demo")).unwrap();
        fs::write(
            f.main.join(non_utf8_path),
            b"---\nstatus: draft\n---\n\xff\xfe\n",
        )
        .unwrap();
        git(&f.main, &["add", non_utf8_path]);
        git(&f.main, &["commit", "-qm", "non-utf8 tip blob"]);
        git(&f.main, &["push", "-q", "origin", "trunk"]);
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let load_reads_base = |req: &CheckpointRequest<'_>| {
            (req.base)(non_utf8_path)?;
            Ok(Checkpoint::default())
        };
        let refused =
            land_through(&f, &lead_paths(&[PLAN_PATH]), &[], &load_reads_base).unwrap_err();
        assert_eq!(refused.code, "invalid-field", "{refused}");
        assert!(refused.detail.contains("not UTF-8"), "{refused}");

        // `base` reading a listed blob under `plans/` whose object is missing refuses as corruption, not absent.
        let missing_path = "plans/demo/missing.md";
        fs::write(f.main.join(missing_path), "missing\n").unwrap();
        git(&f.main, &["add", missing_path]);
        git(&f.main, &["commit", "-qm", "missing blob"]);
        git(&f.main, &["push", "-q", "origin", "trunk"]);
        let missing_oid = git(&f.main, &["rev-parse", &format!("HEAD:{missing_path}")]);
        fs::remove_file(
            f.main
                .join(".git/objects")
                .join(&missing_oid[..2])
                .join(&missing_oid[2..]),
        )
        .unwrap();
        fs::write(f.main.join(PLAN_PATH), plan_with_sources("running", &CITED)).unwrap();
        let load_reads_missing = |req: &CheckpointRequest<'_>| {
            (req.base)(missing_path)?;
            Ok(Checkpoint::default())
        };
        let refused =
            land_through(&f, &lead_paths(&[PLAN_PATH]), &[], &load_reads_missing).unwrap_err();
        assert_eq!(refused.code, "land-object-unreadable", "{refused}");
        assert!(
            refused.detail.contains("missing from object store"),
            "{refused}"
        );

        // An unrelated non-UTF-8 tree entry path elsewhere under `plans/` is skipped, so landing a valid
        // portfolio path succeeds instead of stopping every land.
        let f2 = Fixture::new();
        running_plan_with_items(&f2);
        let blob_oid = git(&f2.main, &["rev-parse", &format!("HEAD:{PLAN_PATH}")]);
        let mut plans_tree_in = Command::new("git")
            .arg("-C")
            .arg(&f2.main)
            .args(["ls-tree", "-z", "HEAD:plans"])
            .output()
            .unwrap()
            .stdout;
        plans_tree_in.extend_from_slice(format!("100644 blob {blob_oid}\t").as_bytes());
        plans_tree_in.extend_from_slice(b"bad\xff.md\0");
        let mut mktree = Command::new("git")
            .arg("-C")
            .arg(&f2.main)
            .args(["mktree", "-z"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write as _;
        mktree
            .stdin
            .take()
            .unwrap()
            .write_all(&plans_tree_in)
            .unwrap();
        let plans_tree = String::from_utf8(mktree.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned();
        let root_ls = Command::new("git")
            .arg("-C")
            .arg(&f2.main)
            .args(["ls-tree", "-z", "HEAD"])
            .output()
            .unwrap()
            .stdout;
        let old_plans_oid = git(&f2.main, &["rev-parse", "HEAD:plans"]);
        let root_tree_in = String::from_utf8(root_ls)
            .unwrap()
            .replace(&old_plans_oid, &plans_tree);
        let mut root_mktree = Command::new("git")
            .arg("-C")
            .arg(&f2.main)
            .args(["mktree", "-z"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        root_mktree
            .stdin
            .take()
            .unwrap()
            .write_all(root_tree_in.as_bytes())
            .unwrap();
        let root_tree = String::from_utf8(root_mktree.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned();
        let commit = git(
            &f2.main,
            &["commit-tree", &root_tree, "-p", "HEAD", "-m", "bad path"],
        );
        git(&f2.main, &["update-ref", "refs/heads/trunk", &commit]);
        git(&f2.main, &["reset", "--hard", "-q", "HEAD"]);
        git(&f2.main, &["push", "-qf", "origin", "trunk"]);
        f2.topic(
            "topic-non-utf8",
            &[(
                PLAN_PATH,
                &format!("{}\nextra line\n", plan_with_sources("running", &CITED)),
            )],
        );
        let load_reads_plan = |req: &CheckpointRequest<'_>| {
            assert!(
                (req.base)(PLAN_PATH)?.is_some(),
                "looked-up valid UTF-8 path must still be read"
            );
            Ok(Checkpoint::default())
        };
        land_through(&f2, &branch("topic-non-utf8"), &[], &load_reads_plan)
            .expect("unrelated non-UTF-8 entry under plans/ must be skipped, not stop the land");
    }
}
