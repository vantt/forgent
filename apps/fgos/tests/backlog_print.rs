//! `wiring/backlog_print.rs` over real git (a bare origin and two clones) and the real work-item record, with the
//! real `run_land`. No command reaches the print yet, so the host's modules are compiled here from their source.
//!
//! The target has its own `main` (`harness = false`): the host's modules carry their own unit tests, which the bin
//! target already runs, and without the harness `cfg(test)` is off so they are not run a second time here. A name
//! on the command line keeps the tests whose name contains it.
#![cfg_attr(not(target_os = "linux"), allow(unused))]
#![allow(dead_code, unused_imports, clippy::all)]

#[path = "../src/cli_presenter.rs"]
mod cli_presenter;
#[path = "../src/cli_projector.rs"]
mod cli_projector;
#[path = "../src/help.rs"]
mod help;
#[path = "../src/invocation_doors.rs"]
mod invocation_doors;
#[path = "../src/legacy_exec.rs"]
mod legacy_exec;
#[path = "../src/pack_exec.rs"]
mod pack_exec;
#[path = "../src/routing.rs"]
mod routing;
#[path = "../src/wiring/mod.rs"]
mod wiring;

use fgos_host_runtime::exit_codes;
const REF_FAMILIES: &[fgos_git::RefFamily] = &[];

/// What `main.rs` gives the modules above: no release is installed here.
pub(crate) fn active_payload_root() -> Result<std::path::PathBuf, String> {
    Err("no payload".to_owned())
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main()
}

#[cfg(target_os = "linux")]
mod linux {
    use crate::wiring::backlog_host;
    use crate::wiring::backlog_print::{land_print, print, Printed, Step};
    use crate::wiring::identity_log;
    use crate::wiring::land::{run_land, Consent, Reached};
    use crate::wiring::portfolio::{AddCaller, DoorCall, NewBacklogRow};
    use fgos_git::Oid;
    use fgos_land::land::LandCommand;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::ExitStatusExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::{Duration, Instant};

    /// What a child of this binary does: `print`, `print-stop:<step>` or `land:<branch>`.
    const CHILD: &str = "FGOS_PRINT_TEST_CHILD";
    const CHILD_ROOT: &str = "FGOS_PRINT_TEST_ROOT";
    /// The file a `print-stop` child writes its pid to, for an origin hook to kill it.
    const CHILD_PID: &str = "FGOS_PRINT_TEST_PIDFILE";

    const ROW: &str = "p-aaaaaaaaaa";
    const OTHER_ROW: &str = "p-bbbbbbbbbb";

    pub fn main() {
        if let Ok(job) = std::env::var(CHILD) {
            child(&job);
            return;
        }
        let tests: &[(&str, fn())] = &[
            ("stopped_at_each_step", stopped_at_each_step),
            (
                "a_print_leaves_the_checkout_to_the_next_land",
                a_print_leaves_the_checkout_to_the_next_land,
            ),
            ("older_record", older_record),
            ("authored_files", authored_files),
            ("consent", consent),
            (
                "archive_moves_land_and_ask_nothing",
                archive_moves_land_and_ask_nothing,
            ),
            (
                "a_second_print_is_busy_then_has_nothing",
                a_second_print_is_busy_then_has_nothing,
            ),
        ];
        let args: Vec<String> = std::env::args().skip(1).collect();
        let exact = args.iter().any(|a| a == "--exact");
        let names: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
        let picked: Vec<_> = tests
            .iter()
            .filter(|(name, _)| {
                names.is_empty()
                    || names.iter().any(|want| {
                        if exact {
                            name == want
                        } else {
                            name.contains(want.as_str())
                        }
                    })
            })
            .collect();
        if args.iter().any(|a| a == "--list") {
            for (name, _) in &picked {
                println!("{name}: test");
            }
            return;
        }
        println!("\nrunning {} tests", picked.len());
        let mut failed = 0;
        for (name, test) in &picked {
            let ok = std::panic::catch_unwind(test).is_ok();
            failed += usize::from(!ok);
            println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        }
        println!(
            "\ntest result: {}. {} passed; {failed} failed; {} filtered out",
            if failed == 0 { "ok" } else { "FAILED" },
            picked.len() - failed,
            tests.len() - picked.len()
        );
        if failed > 0 {
            std::process::exit(101);
        }
    }

    // ---- the child ------------------------------------------------------------------------------------------------

    fn child(job: &str) {
        let root = PathBuf::from(std::env::var_os(CHILD_ROOT).unwrap());
        // A session id that is this process's pid: once it has exited, Identity can prove it dead.
        std::env::set_var("FGOS_SESSION_ID", std::process::id().to_string());
        if let Some(file) = std::env::var_os(CHILD_PID) {
            fs::write(file, std::process::id().to_string()).unwrap();
        }
        if let Some(branch) = job.strip_prefix("land:") {
            let command = LandCommand {
                branch: Some(branch.to_owned()),
                message: format!("land {branch}"),
                squash: true,
                ..LandCommand::default()
            };
            let landed = run_land(
                &root,
                &command,
                30_000,
                Consent::Merge,
                &mut Reached::default(),
            );
            println!("{}", landed.map(|v| v.to_string()).unwrap());
            return;
        }
        let stop = job.strip_prefix("print-stop:").map(str::to_owned);
        let printed = print(&root, &|step| {
            if stop.as_deref() == Some(&format!("{step:?}")) {
                unsafe { libc::kill(libc::getpid(), libc::SIGKILL) };
            }
        });
        println!("{printed:?}");
        assert!(matches!(printed, Ok(Printed::Landed(_))), "{printed:?}");
    }

    // ---- the scene ------------------------------------------------------------------------------------------------

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?} in {}: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim_end().to_owned()
    }

    fn item_text(id: &str) -> String {
        format!(
            "---\nid: {id}\ntitle: a row\nstatus: proposed\npriority: P2\narea: general\ncreated: 2026-11-21\n---\n\n# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n"
        )
    }

    fn open_path(id: &str) -> String {
        format!("plans/backlog/{id}-a-row.md")
    }

    fn archive_path(id: &str) -> String {
        format!("plans/backlog-archive/{id}-a-row.md")
    }

    /// The fences and private directories the Git door asks of a clone.
    fn admit(clone: &Path) {
        git(clone, &["config", "user.name", "Fixture"]);
        git(clone, &["config", "user.email", "fixture@example.invalid"]);
        fs::write(clone.join(".git/info/exclude"), ".fgos/\n").unwrap();
        let fence = clone.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        fs::create_dir_all(clone.join(".git/fgos/events/locks")).unwrap();
        for dir in [
            ".git",
            ".git/fgos",
            ".git/fgos/events",
            ".git/fgos/events/locks",
        ] {
            fs::set_permissions(clone.join(dir), fs::Permissions::from_mode(0o700)).unwrap();
        }
    }

    struct Scene {
        root: PathBuf,
        project: PathBuf,
        remote: PathBuf,
        other: PathBuf,
    }

    impl Drop for Scene {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                let _ = fs::remove_dir_all(&self.root);
            } else {
                eprintln!("scene kept at {}", self.root.display());
            }
        }
    }

    impl Scene {
        /// An origin and two clones; the trunk holds two open rows that the record holds too, and the other clone
        /// has synced that record.
        fn new(label: &str) -> Self {
            let root = fgos_process::test_support::temp_dir()
                .join(format!("fgos-print-{label}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("home")).unwrap();
            fs::create_dir_all(root.join("state")).unwrap();
            fs::set_permissions(root.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
            let root = fs::canonicalize(root).unwrap();
            let (project, remote, other) = (
                root.join("project"),
                root.join("remote.git"),
                root.join("other"),
            );
            for key in [
                "FGOS_SESSION_ID",
                "CLAUDE_CODE_SESSION_ID",
                "CODEX_THREAD_ID",
                "PI_SESSION_ID",
                "FGOS_HEAD_PERSONA",
                "FGOS_STATE_HOME",
            ] {
                std::env::remove_var(key);
            }
            std::env::set_var("FGOS_STATE_ROOT", root.join("state"));
            std::env::set_var("HOME", root.join("home"));
            std::env::set_var("FGOS_SESSION_ID", std::process::id().to_string());
            fgos_identity::machine::mint_here(&root.join("state")).unwrap();
            fgos_identity::signing::mint_key(&root.join("state")).unwrap();
            git(
                &root,
                &[
                    "init",
                    "-q",
                    "--bare",
                    "--initial-branch=trunk",
                    "remote.git",
                ],
            );
            git(&root, &["init", "-q", "--initial-branch=trunk", "project"]);
            admit(&project);
            let scene = Self {
                root,
                project,
                remote,
                other,
            };
            scene.write(&scene.project, "plans/backlog.md", "# Product Backlog\n");
            for id in [ROW, OTHER_ROW] {
                scene.write(&scene.project, &open_path(id), &item_text(id));
            }
            scene.write(
                &scene.project,
                "plans/x/plan.md",
                "---\nstatus: draft\n---\n\none\n",
            );
            scene.write(
                &scene.project,
                "plans/discussions/ds-aaaaaaaaaa-x/DISCUSSION.md",
                "---\nstatus: open\n---\n\none\n",
            );
            git(&scene.project, &["add", "."]);
            git(&scene.project, &["commit", "-qm", "base"]);
            git(
                &scene.project,
                &["remote", "add", "origin", scene.remote.to_str().unwrap()],
            );
            git(&scene.project, &["push", "-q", "-u", "origin", "trunk"]);
            git(&scene.project, &["remote", "set-head", "origin", "-a"]);
            git(
                &scene.root,
                &["clone", "-q", scene.remote.to_str().unwrap(), "other"],
            );
            admit(&scene.other);
            scene.map_store_refs(&scene.project);
            scene.map_store_refs(&scene.other);
            for id in [ROW, OTHER_ROW] {
                scene.add_row(id);
            }
            scene.sync(&scene.project);
            scene.sync(&scene.other);
            scene
        }

        fn write(&self, dir: &Path, path: &str, text: &str) {
            let file = dir.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }

        fn caller() -> AddCaller {
            AddCaller {
                persona: "lead".into(),
                handle: "sam".into(),
                writer: "att-own".into(),
                machine: "m-test".into(),
                is_agent: true,
            }
        }

        fn shipped() -> Result<PathBuf, String> {
            Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        }

        fn add_row(&self, id: &str) {
            let row = NewBacklogRow {
                id: id.into(),
                title: format!("row {id}"),
                priority: "P2".into(),
                area: "supervision".into(),
                path: open_path(id),
                prose: "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n".into(),
                discovered_from: None,
                value: None,
                work_type: None,
            };
            backlog_host::record_row(&self.project, Self::shipped, &row, &Self::caller()).unwrap();
        }

        /// Closes `id` in the record of the project.
        fn close(&self, id: &str) {
            let call = DoorCall {
                sub: "set".into(),
                positional: vec![id.into()],
                status: Some("wontfix".into()),
                reason: Some("not wanted".into()),
                ..Default::default()
            };
            backlog_host::run_call(&self.project, Self::shipped, &call, &Self::caller()).unwrap();
        }

        /// Records the fetch mappings of `clone`'s origin, as `fgos doctor --fix` does: a store sync asks for them.
        fn map_store_refs(&self, clone: &Path) {
            use fgos_git::RepositoryConfig;
            let driver = fgos_git::GitDriver::new(&self.root.join("state")).unwrap();
            let fgos_git::ResolveRepo::Repository(repo) =
                driver.resolve_repo(clone, clone).unwrap()
            else {
                panic!("a repository")
            };
            let mappings = fgos_git::publication_fetch_mappings("origin").unwrap();
            driver
                .ensure_fetch_mapping(&repo, "origin", &mappings, "test-mapping")
                .unwrap();
        }

        fn sync(&self, clone: &Path) {
            identity_log::sync_events(clone, "origin", false, false).unwrap();
        }

        fn origin_tip(&self) -> String {
            git(&self.remote, &["rev-parse", "trunk"])
        }

        fn origin_file(&self, path: &str) -> Option<String> {
            let listed = git(
                &self.remote,
                &["ls-tree", "--name-only", "trunk", "--", path],
            );
            (!listed.is_empty()).then(|| git(&self.remote, &["show", &format!("trunk:{path}")]))
        }

        fn status(&self) -> String {
            git(&self.project, &["status", "--porcelain"])
        }

        /// A branch of the project from its trunk holding `files` (`None` deletes), made in a worktree of its own.
        fn branch(&self, name: &str, files: &[(&str, Option<&str>)]) {
            let path = self.root.join(name.replace('/', "-"));
            git(
                &self.project,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "-b",
                    name,
                    path.to_str().unwrap(),
                    "trunk",
                ],
            );
            for (file, text) in files {
                match text {
                    Some(text) => self.write(&path, file, text),
                    None => fs::remove_file(path.join(file)).unwrap(),
                }
            }
            git(&path, &["add", "-A", "--", "plans"]);
            git(&path, &["commit", "-qm", name]);
            git(
                &self.project,
                &["worktree", "remove", "--force", path.to_str().unwrap()],
            );
        }

        /// A `PATH` whose `git` kills the process named in `pidfile`, once, at `at`. A hook on origin cannot do
        /// this: the Git door turns server hooks off for a local remote.
        fn stopping_git(&self, at: At, pidfile: &Path) -> std::ffi::OsString {
            let path = std::env::var_os("PATH").unwrap();
            let real = std::env::split_paths(&path)
                .map(|dir| dir.join("git"))
                .find(|git| git.is_file())
                .unwrap()
                .display()
                .to_string();
            let pid = pidfile.display();
            let wanted = match at {
                At::Adding | At::HalfAdded | At::Added => "*' worktree add '*".to_owned(),
                At::Deleted => "*' update-ref --no-deref -d refs/heads/backlog-print/'*".to_owned(),
                At::Push | At::Pushed => "*' push '*':refs/heads/trunk '*".to_owned(),
                At::Releasing => {
                    "*' update-ref --no-deref -d refs/fgos/git-operations/land-'*'/source/'*"
                        .to_owned()
                }
            };
            let kill = format!("kill -9 \"$(cat '{pid}')\"; rm -f '{pid}'");
            // What `git worktree add <path> <commit>` has written before it names the branch in HEAD: the
            // registration locked `initializing`, both backlinks and a placeholder HEAD.
            let half = [
                r#"for a in "$@"; do case $a in */print-*) w=$a ;; esac; done"#.to_owned(),
                format!(
                    r#"r='{}'/"${{w##*/}}""#,
                    self.project.join(".git/worktrees").display()
                ),
                r#"mkdir -p "$r" "$w""#.to_owned(),
                r#"printf initializing >"$r/locked""#.to_owned(),
                r#"printf '%s/.git\n' "$w" >"$r/gitdir""#.to_owned(),
                r#"printf 'gitdir: %s\n' "$r" >"$w/.git""#.to_owned(),
                r#"printf '%040d\n' 0 >"$r/HEAD""#.to_owned(),
                r#"printf '../..\n' >"$r/commondir""#.to_owned(),
            ]
            .join("; ");
            let stop = match at {
                At::HalfAdded => format!("{half}; {kill}; exit 1"),
                At::Adding | At::Push => format!("{kill}; exit 1"),
                _ => format!("'{real}' \"$@\"; {kill}; exit 0"),
            };
            let script = [
                "#!/bin/sh".to_owned(),
                format!("if [ -f '{pid}' ]; then"),
                format!("  case \" $* \" in {wanted}) {stop} ;;"),
                "  esac".to_owned(),
                "fi".to_owned(),
                format!("exec '{real}' \"$@\""),
                String::new(),
            ]
            .join("\n");
            let bin = self.root.join("bin");
            fs::create_dir_all(&bin).unwrap();
            let shim = bin.join("git");
            fs::write(&shim, script).unwrap();
            fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
            std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path))).unwrap()
        }

        fn child(&self, job: &str) -> Command {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .env(CHILD, job)
                .env(CHILD_ROOT, &self.project)
                .env_remove(CHILD_PID);
            command
        }

        /// Runs a child to its end and expects success.
        fn ran(&self, job: &str) -> String {
            let out = self.child(job).output().unwrap();
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(out.status.success(), "{job}: {text}");
            text
        }

        fn print(&self) -> Printed {
            print(&self.project, &|_| {}).unwrap()
        }

        fn assert_no_print_worktree(&self) {
            let worktrees = git(&self.project, &["worktree", "list", "--porcelain"]);
            assert!(!worktrees.contains("backlog-print/"), "{worktrees}");
        }

        /// No print worktree and no print branch is left.
        fn assert_no_leftovers(&self) {
            self.assert_no_print_worktree();
            let branches = git(&self.project, &["branch", "--list", "backlog-print/*"]);
            assert_eq!(branches, "");
        }
    }

    // ---- the proofs -----------------------------------------------------------------------------------------------

    #[derive(Debug, Clone, Copy)]
    enum Stop {
        /// The observer kills the print once this step is done.
        After(&'static str),
        /// A `git` on the print's `PATH` kills it at one Git call.
        Git(At),
    }

    /// The Git call a print is stopped at.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum At {
        /// The creation of its worktree, before Git has made anything.
        Adding,
        /// The creation of its worktree, once its registration exists and before its HEAD names the branch.
        HalfAdded,
        /// The deletion of a leftover print branch, once the ref is gone.
        Deleted,
        /// The creation of its worktree, once Git has made it: the creation is not recorded as done.
        Added,
        /// Its push of the trunk, which never reaches origin.
        Push,
        /// Its push of the trunk, once origin has taken it: the land session is still open.
        Pushed,
        /// The release of the land session, once it has dropped its first pin.
        Releasing,
    }

    /// A print stopped after any step, during the creation of its worktree, the deletion of a leftover branch or
    /// its land, leaves `git status` of the main checkout as it was, and both another writer's land and the next
    /// print still run. The scenes share the process environment, so they run one after another.
    fn stopped_at_each_step() {
        for (label, stop) in [
            ("adding", Stop::Git(At::Adding)),
            ("half-added", Stop::Git(At::HalfAdded)),
            ("added", Stop::Git(At::Added)),
            ("worktree", Stop::After("Worktree")),
            ("rendered", Stop::After("Rendered")),
            ("committed", Stop::After("Committed")),
            ("deleting", Stop::Git(At::Deleted)),
            ("pushing", Stop::Git(At::Push)),
            ("pushed", Stop::Git(At::Pushed)),
            ("releasing", Stop::Git(At::Releasing)),
            ("released", Stop::After("Landed")),
        ] {
            eprintln!("stopped: {label}");
            let scene = Scene::new(label);
            scene.close(ROW);
            let before = scene.status();
            let tip = scene.origin_tip();
            let pidfile = scene.root.join("print.pid");
            if matches!(stop, Stop::Git(At::Deleted)) {
                // The leftover whose branch the stopped print deletes.
                let out = scene.child("print-stop:Committed").output().unwrap();
                assert_eq!(out.status.signal(), Some(libc::SIGKILL), "{label}");
            }
            let mut command = match stop {
                Stop::After(step) => scene.child(&format!("print-stop:{step}")),
                Stop::Git(at) => {
                    let mut command = scene.child("print");
                    command
                        .env(CHILD_PID, &pidfile)
                        .env("PATH", scene.stopping_git(at, &pidfile));
                    command
                }
            };
            let out = command.output().unwrap();
            assert_eq!(
                out.status.signal(),
                Some(libc::SIGKILL),
                "{label}: the print was not stopped: {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            // The push the dead print left behind finishes on its own.
            std::thread::sleep(Duration::from_millis(500));
            assert_eq!(scene.status(), before, "{label}: after the stop");
            assert_eq!(
                scene.origin_tip() != tip,
                matches!(
                    stop,
                    Stop::Git(At::Pushed | At::Releasing) | Stop::After("Landed")
                ),
                "{label}: what reached origin"
            );

            scene.branch("feature", &[("plans/x/notes.md", Some("notes\n"))]);
            scene.ran("land:feature");
            assert_eq!(scene.status(), before, "{label}: after the other land");
            assert_eq!(
                scene.origin_file("plans/x/notes.md").as_deref(),
                Some("notes")
            );

            scene.close(OTHER_ROW);
            let printed = scene.ran("print");
            assert!(printed.contains("Landed"), "{label}: {printed}");
            assert_eq!(scene.status(), before, "{label}: after the next print");
            for id in [ROW, OTHER_ROW] {
                assert!(scene.origin_file(&open_path(id)).is_none(), "{label}: {id}");
                assert!(
                    scene.origin_file(&archive_path(id)).is_some(),
                    "{label}: {id}"
                );
            }
            // The chain of a cut-off branch deletion is not the discard's to remove, and neither is the branch an
            // unrecorded worktree creation still holds in the Git journal.
            match stop {
                Stop::Git(At::Deleted) => {}
                Stop::Git(At::Added) => scene.assert_no_print_worktree(),
                _ => scene.assert_no_leftovers(),
            }
        }
    }

    /// A complete print leaves the local trunk and the main checkout where they were. The next print reads origin,
    /// so it has nothing to print; one with something to print is dropped while the trunk is behind, moving
    /// nothing. The next land catches the checkout up and lands, and the print after it lands.
    fn a_print_leaves_the_checkout_to_the_next_land() {
        let scene = Scene::new("behind");
        scene.close(ROW);
        let head = git(&scene.project, &["rev-parse", "HEAD"]);
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let printed = scene.origin_tip();
        assert_ne!(printed, head);
        assert_eq!(git(&scene.project, &["rev-parse", "HEAD"]), head);
        assert_eq!(scene.status(), "");
        assert!(scene.project.join(open_path(ROW)).exists());

        assert_eq!(scene.print(), Printed::NothingToPrint);
        assert_eq!(scene.origin_tip(), printed);

        scene.close(OTHER_ROW);
        let dropped = scene.print();
        assert!(
            matches!(&dropped, Printed::Dropped(why) if why.contains("land-target-behind")),
            "{dropped:?}"
        );
        assert_eq!(scene.origin_tip(), printed);
        assert_eq!(git(&scene.project, &["rev-parse", "HEAD"]), head);
        assert_eq!(scene.status(), "");
        scene.assert_no_leftovers();

        scene.branch("feature", &[("plans/x/notes.md", Some("notes\n"))]);
        scene.ran("land:feature");
        assert_eq!(
            git(&scene.project, &["rev-parse", "HEAD"]),
            scene.origin_tip()
        );
        assert_eq!(scene.status(), "");
        assert!(!scene.project.join(open_path(ROW)).exists());
        assert!(scene.project.join(archive_path(ROW)).exists());
        assert!(matches!(scene.print(), Printed::Landed(_)));
        assert!(scene.origin_file(&archive_path(OTHER_ROW)).is_some());
    }

    /// A clone whose record does not cover the marker on origin prints nothing; once it has synced it does not
    /// overwrite either.
    fn older_record() {
        let scene = Scene::new("older");
        scene.close(ROW);
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let index = scene.origin_file("plans/backlog.md").unwrap();
        assert!(index.starts_with("<!-- fgos-print: "), "{index}");
        let tip = scene.origin_tip();

        let behind = print(&scene.other, &|_| {}).unwrap();
        assert_eq!(behind, Printed::OlderRecord);
        assert_eq!(scene.origin_tip(), tip);

        scene.sync(&scene.project);
        scene.sync(&scene.other);
        let synced = print(&scene.other, &|_| {}).unwrap();
        assert_eq!(synced, Printed::NothingToPrint);
        assert_eq!(scene.origin_tip(), tip);
    }

    /// A branch that edits `plan.md` and `DISCUSSION.md`, cut before a print, still lands after it.
    fn authored_files() {
        let scene = Scene::new("authored");
        scene.branch(
            "feature",
            &[
                ("plans/x/plan.md", Some("---\nstatus: done\n---\n\ntwo\n")),
                (
                    "plans/discussions/ds-aaaaaaaaaa-x/DISCUSSION.md",
                    Some("---\nstatus: settled\n---\n\ntwo\n"),
                ),
            ],
        );
        scene.close(ROW);
        assert!(matches!(scene.print(), Printed::Landed(_)));
        scene.ran("land:feature");
        assert!(scene
            .origin_file("plans/x/plan.md")
            .unwrap()
            .ends_with("two"));
    }

    /// The print's consent refuses a foreign path, a delete with no archive twin and a twin with another id, and
    /// nothing lands.
    fn consent() {
        let scene = Scene::new("consent");
        let tip = scene.origin_tip();
        let base = Oid::parse(&tip, fgos_git::ObjectFormat::Sha1).unwrap();
        let open = open_path(ROW);
        let archive = archive_path(ROW);
        let moved = item_text(ROW);
        let foreign_id = item_text(OTHER_ROW);
        let cases: [(&str, Vec<(&str, Option<&str>)>, &str); 3] = [
            (
                "backlog-print/foreign",
                vec![("plans/x/plan.md", Some("changed\n"))],
                "plans/x/plan.md is not a printed file",
            ),
            (
                "backlog-print/no-twin",
                vec![(open.as_str(), None)],
                "is deleted with no archive twin",
            ),
            (
                "backlog-print/other-id",
                vec![
                    (open.as_str(), None),
                    (archive.as_str(), Some(foreign_id.as_str())),
                ],
                "does not carry the id of",
            ),
        ];
        for (branch, files, why) in cases {
            scene.branch(branch, &files);
            let refused = land_print(&scene.project, branch, &base, &mut Reached::default())
                .expect_err(branch);
            assert!(
                refused.message.contains(why) && refused.message.contains("print-consent-refused"),
                "{branch}: {}",
                refused.message
            );
            assert_eq!(scene.origin_tip(), tip, "{branch}");
            assert_eq!(scene.status(), "", "{branch}");
        }
        // The same move with its own id is what the check lets through.
        scene.branch(
            "backlog-print/own-id",
            &[
                (open.as_str(), None),
                (archive.as_str(), Some(moved.as_str())),
            ],
        );
        land_print(
            &scene.project,
            "backlog-print/own-id",
            &base,
            &mut Reached::default(),
        )
        .unwrap();
        assert_ne!(scene.origin_tip(), tip);
    }

    /// A print that moves a closed row to the archive lands without the merge consent: no owner question.
    fn archive_moves_land_and_ask_nothing() {
        let scene = Scene::new("moves");
        scene.close(ROW);
        let printed = scene.print();
        let Printed::Landed(answer) = printed else {
            panic!("{printed:?}")
        };
        assert!(answer["slotHeldMs"].is_u64(), "{answer}");
        assert!(scene.origin_file(&open_path(ROW)).is_none());
        let archived = scene.origin_file(&archive_path(ROW)).unwrap();
        assert!(archived.contains("status: wontfix"), "{archived}");
        let index = scene.origin_file("plans/backlog.md").unwrap();
        assert!(
            index.contains(&format!("backlog-archive/{ROW}-a-row.md")),
            "{index}"
        );
        let questions = identity_log::StoreLogDoor
            .open_store(&scene.project, "reader", fgos_questions::record::STREAM)
            .unwrap()
            .unwrap()
            .envelopes()
            .unwrap()
            .0;
        assert!(questions.is_empty(), "{} question events", questions.len());
        scene.assert_no_leftovers();
    }

    /// While one print runs a second answers busy and does nothing; a print of an unchanged record commits nothing.
    fn a_second_print_is_busy_then_has_nothing() {
        let scene = Scene::new("busy");
        scene.close(ROW);
        let second = std::cell::RefCell::new(None);
        let first = print(&scene.project, &|step| {
            if step == Step::Worktree {
                *second.borrow_mut() = Some(print(&scene.project, &|_| {}).unwrap());
            }
        })
        .unwrap();
        assert_eq!(second.into_inner(), Some(Printed::Busy));
        assert!(matches!(first, Printed::Landed(_)), "{first:?}");
        let tip = scene.origin_tip();
        assert_eq!(scene.print(), Printed::NothingToPrint);
        assert_eq!(scene.origin_tip(), tip);
        scene.assert_no_leftovers();
    }
}
