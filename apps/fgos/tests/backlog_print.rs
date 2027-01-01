//! `wiring/backlog_print.rs` over real git (a bare origin and two clones) and the real work-item record, with the
//! real `run_land`. The host's modules are compiled here from their source, for the steps only a caller can observe;
//! the verb and the doctor row are proved here too.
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
    use crate::wiring::backlog_print::{land_print, print, Print, Printed, Skip, Step};
    use crate::wiring::doctor;
    use crate::wiring::identity_log;
    use crate::wiring::land::{run_land, Consent, Reached};
    use crate::wiring::portfolio::{AddCaller, DoorCall, NewBacklogRow};
    use fgos_distribution::doctor::RowOutcome;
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
            (
                "the_verb_prints_and_waits_for_the_running_job",
                the_verb_prints_and_waits_for_the_running_job,
            ),
            ("doctor_row", doctor_row),
            ("broken_row", broken_row),
            ("plain_clone", plain_clone),
            ("unmatched_text", unmatched_text),
            ("hand_edited", hand_edited),
            ("hand_edit_imported", hand_edit_imported),
            ("hand_edit_under_long_history", hand_edit_under_long_history),
            ("hand_edit_look_back", hand_edit_look_back),
            ("hand_edit_under_a_print", hand_edit_under_a_print),
            ("left_file_under_a_print", left_file_under_a_print),
            ("unreadable_print_base", unreadable_print_base),
            ("hand_edited_left_list", hand_edited_left_list),
            ("no_origin", no_origin),
            ("running_discussions", running_discussions),
            ("a_project_with_old_files", a_project_with_old_files),
            ("size_proof", size_proof),
        ];
        let args: Vec<String> = std::env::args().skip(1).collect();
        let exact = args.iter().any(|a| a == "--exact");
        let names: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
        let picked: Vec<_> = tests
            .iter()
            .filter(|(name, _)| {
                // The size proof takes minutes, so it runs only when named.
                (names.is_empty() && *name != "size_proof")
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
        })
        .map(|print| print.outcome);
        println!("{printed:?}");
        match job {
            "print-unchanged" => assert_eq!(printed.ok(), Some(Printed::NothingToPrint)),
            _ => assert!(matches!(printed, Ok(Printed::Landed(_))), "{printed:?}"),
        }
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
            self.full_print().outcome
        }

        fn full_print(&self) -> Print {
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

    // ---- the full print -------------------------------------------------------------------------------------------

    const THIRD_ROW: &str = "p-cccccccccc";
    const FOURTH_ROW: &str = "p-dddddddddd";
    const INDEX: &str = "plans/backlog.md";

    impl Scene {
        /// A row in the record only, with no file on the trunk; `prose` empty records no text.
        fn record(&self, id: &str, title: &str, prose: &str) {
            let row = NewBacklogRow {
                id: id.into(),
                title: title.into(),
                priority: "P2".into(),
                area: "supervision".into(),
                path: open_path(id),
                prose: prose.into(),
                discovered_from: None,
                value: None,
                work_type: None,
            };
            backlog_host::record_row(&self.project, Self::shipped, &row, &Self::caller()).unwrap();
        }

        /// The record takes `why` as the row's Why section, as the import of its edited file does.
        fn take_why(&self, id: &str, why: &str) {
            let file = self.root.join("import.md");
            // The file names the status the record has, so only its text is taken.
            let text = item_text(id)
                .replace("# Why\n\nbecause", &format!("# Why\n\n{why}"))
                .replace("status: proposed", "status: wontfix");
            fs::write(&file, text).unwrap();
            let call = DoorCall {
                sub: "import".into(),
                positional: vec![file.display().to_string()],
                ..Default::default()
            };
            backlog_host::run_call(&self.project, Self::shipped, &call, &Self::caller()).unwrap();
        }

        /// What the ordinary catch-up does after a print: the main checkout takes what origin holds.
        fn catch_up(&self) {
            git(&self.project, &["pull", "-q", "--ff-only"]);
        }

        /// A commit of `files` made on the trunk by hand, not by a print.
        fn by_hand(&self, files: &[(&str, &str)]) {
            self.catch_up();
            for (path, text) in files {
                self.write(&self.project, path, text);
                git(&self.project, &["add", path]);
            }
            git(&self.project, &["commit", "-qm", "by hand"]);
            git(&self.project, &["push", "-q", "origin", "trunk"]);
        }

        /// The path the index on origin links for `id`.
        fn linked(&self, id: &str) -> String {
            let index = self.origin_file(INDEX).unwrap();
            let open = format!("| [{id}](");
            let line = index
                .lines()
                .find(|line| line.starts_with(&open))
                .unwrap_or_else(|| panic!("{id} is not in the index:\n{index}"));
            let link = line[open.len()..].split(')').next().unwrap();
            format!("plans/{link}")
        }
    }

    fn landed(print: &Print) {
        assert!(
            matches!(print.outcome, Printed::Landed(_)),
            "{:?}",
            print.outcome
        );
    }

    fn left(print: &Print) -> Vec<&str> {
        print.left_alone.iter().map(|n| n.path.as_str()).collect()
    }

    /// A row whose file cannot be rendered, a row the copy refuses and a row file added by hand after the first
    /// print are each named; every other row prints.
    fn broken_row() {
        let scene = Scene::new("broken");
        // A title over the largest scalar a frontmatter block takes: no new file of this row can be rendered.
        scene.record(THIRD_ROW, &"t".repeat(1_100_000), "# Why\n\nkept text\n");
        // A file with no text at all. Where the record holds the row's text the copy answers that the file differs;
        // where neither holds any it refuses the row.
        let no_text = |id: &str| format!("---\nid: {id}\ntitle: a row\nstatus: proposed\n---\n");
        let empty = no_text(ROW);
        scene.record(FOURTH_ROW, "no text anywhere", "");
        scene.by_hand(&[
            (&open_path(ROW), &empty),
            (&open_path(FOURTH_ROW), &no_text(FOURTH_ROW)),
        ]);
        scene.close(OTHER_ROW);

        let first = scene.full_print();
        landed(&first);
        assert_eq!(left(&first), [open_path(ROW), open_path(FOURTH_ROW)]);
        assert!(
            first.left_alone[0]
                .reason
                .contains("differs from the record"),
            "{:?}",
            first.left_alone
        );
        assert_eq!(first.left_alone[1].reason, "the file holds no text");
        assert_eq!(
            scene.origin_file(&open_path(ROW)).unwrap(),
            empty.trim_end()
        );
        assert!(scene.origin_file(&archive_path(OTHER_ROW)).is_some());
        let broken = scene.linked(THIRD_ROW);
        assert_eq!(first.warned.len(), 1, "{:?}", first.warned);
        assert_eq!(first.warned[0].path, broken);
        let text = scene.origin_file(&broken).unwrap();
        assert!(
            text.contains("> fgos print: ") && text.contains("kept text"),
            "{text}"
        );

        let added = "plans/backlog/p-eeeeeeeeee-by-hand.md";
        scene.by_hand(&[(added, &item_text("p-eeeeeeeeee"))]);
        scene.close(ROW);
        let second = scene.full_print();
        landed(&second);
        assert_eq!(
            left(&second),
            [open_path(ROW), open_path(FOURTH_ROW), added.to_owned()]
        );
        let index = scene.origin_file(INDEX).unwrap();
        assert!(
            index.contains(&format!("| [{added}](")) && index.contains("holds no such row"),
            "{index}"
        );
        // The broken row printed the same bytes again.
        assert_eq!(scene.origin_file(&broken).unwrap(), text);
    }

    /// A clone read with git and a text reader shows the index, every row's text, what is running and when it was
    /// printed.
    fn plain_clone() {
        let scene = Scene::new("plain");
        scene.record(
            THIRD_ROW,
            "A row with no file yet",
            "# Why\n\nonly in the record\n\n# Done when\n\nseen\n",
        );
        scene.record(FOURTH_ROW, "Closed before it had a file", "# Why\n\nold\n");
        scene.close(FOURTH_ROW);
        assert!(matches!(scene.print(), Printed::Landed(_)));

        let clone = scene.root.join("plain");
        git(
            &scene.root,
            &["clone", "-q", scene.remote.to_str().unwrap(), "plain"],
        );
        let read = |path: &str| fs::read_to_string(clone.join(path)).unwrap();
        let index = read(INDEX);
        assert!(index.starts_with("<!-- fgos-print: 2"), "{index}");
        for (id, text) in [
            (ROW, "because"),
            (OTHER_ROW, "because"),
            (THIRD_ROW, "only in the record"),
            (FOURTH_ROW, "old"),
        ] {
            let row = read(&scene.linked(id));
            assert!(
                row.contains(&format!("id: {id}")) && row.contains(text),
                "{row}"
            );
        }
        assert_eq!(
            scene.linked(THIRD_ROW),
            format!("plans/backlog/{THIRD_ROW}-a-row-with-no-file-yet.md")
        );
        assert_eq!(
            scene.linked(FOURTH_ROW),
            format!("plans/backlog-archive/{FOURTH_ROW}-closed-before-it-had-a-file.md")
        );
        for line in [
            "| [x](x/plan.md) | draft | - | - |",
            "| [ds-aaaaaaaaaa](discussions/ds-aaaaaaaaaa-x/DISCUSSION.md) | open | - | - |",
        ] {
            assert!(index.contains(line), "{line}\n{index}");
        }
    }

    /// The first print waits while a file holds text the record does not; a file whose text differs from the
    /// record's is then never printed over.
    fn unmatched_text() {
        let scene = Scene::new("unmatched");
        scene.record(THIRD_ROW, "not copied", "");
        scene.record(FOURTH_ROW, "no text anywhere", "");
        let waiting = item_text(THIRD_ROW);
        let differs = item_text(ROW).replace("because", "another reason");
        let empty = format!("---\nid: {FOURTH_ROW}\ntitle: a row\nstatus: proposed\n---\n");
        scene.by_hand(&[
            (&open_path(THIRD_ROW), &waiting),
            (&open_path(ROW), &differs),
            (&open_path(FOURTH_ROW), &empty),
        ]);
        let tip = scene.origin_tip();

        let first = scene.full_print();
        assert_eq!(first.outcome, Printed::TextNotCopied(1));
        // The waiting answer also names the files the copy will not take, each with why.
        assert_eq!(left(&first), [open_path(ROW), open_path(FOURTH_ROW)]);
        assert!(
            first.left_alone[0]
                .reason
                .contains("differs from the record"),
            "{:?}",
            first.left_alone
        );
        assert_eq!(first.left_alone[1].reason, "the file holds no text");
        assert_eq!(first.answer()["leftAlone"][0]["path"], open_path(ROW));
        assert_eq!(first.answer()["result"], "text-not-copied");
        assert_eq!(first.answer()["command"], "fgos backlog import --text");
        assert_eq!(scene.origin_tip(), tip);
        scene.assert_no_leftovers();

        // The copy refuses a file that names a row the record has text of and reads otherwise; it stops no print.
        let readable = item_text(THIRD_ROW).replace(
            "# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n",
            "",
        );
        scene.by_hand(&[(&open_path(THIRD_ROW), &readable)]);
        let printed = scene.full_print();
        landed(&printed);
        let all = [open_path(ROW), open_path(THIRD_ROW), open_path(FOURTH_ROW)];
        assert_eq!(left(&printed), all);
        assert_eq!(
            scene.origin_file(&open_path(ROW)).unwrap(),
            differs.trim_end()
        );

        // Still left alone by the print after, which has its file as it was left in the last print's tree.
        scene.catch_up();
        scene.close(OTHER_ROW);
        let again = scene.full_print();
        landed(&again);
        assert_eq!(left(&again), all);
        assert_eq!(
            scene.origin_file(&open_path(ROW)).unwrap(),
            differs.trim_end()
        );
    }

    /// A file changed by hand after a print is left alone, by that print and every later one, until it says what the
    /// record says.
    fn hand_edited() {
        let scene = Scene::new("hand");
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let printed = scene.origin_file(&open_path(ROW)).unwrap() + "\n";
        let edited = printed.replace("because", "a better reason");
        scene.by_hand(&[(&open_path(ROW), &edited)]);
        scene.close(ROW);

        let first = scene.full_print();
        landed(&first);
        assert_eq!(left(&first), [open_path(ROW)]);
        assert!(first.left_alone[0]
            .reason
            .contains(&format!("fgos backlog import {}", open_path(ROW))));
        // The closed row's file is left where it is: no archive twin of it is printed beside it.
        assert!(scene.origin_file(&archive_path(ROW)).is_none());

        scene.catch_up();
        scene.close(OTHER_ROW);
        let second = scene.full_print();
        landed(&second);
        assert_eq!(left(&second), [open_path(ROW)]);
        assert_eq!(
            scene.origin_file(&open_path(ROW)).unwrap(),
            edited.trim_end()
        );
        assert!(scene.origin_file(&archive_path(OTHER_ROW)).is_some());

        // The file now says exactly what the record says, as after its import: the print takes it over again.
        // Taken from the print of the other row, closed the same way.
        let record = scene
            .origin_file(&archive_path(OTHER_ROW))
            .unwrap()
            .replace(OTHER_ROW, ROW)
            + "\n";
        scene.by_hand(&[(&open_path(ROW), &record)]);
        let third = scene.full_print();
        landed(&third);
        assert!(third.left_alone.is_empty(), "{:?}", third.left_alone);
        assert!(scene.origin_file(&open_path(ROW)).is_none());
        assert!(scene.origin_file(&archive_path(ROW)).is_some());
    }

    /// After a hand edit is in the record, the file is printed again although the record has since moved other facts
    /// of the row; a value the record does not hold still keeps it.
    fn hand_edit_imported() {
        let scene = Scene::new("imported");
        scene.record(THIRD_ROW, "third", "# Why\n\nbecause\n");
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let third = scene.linked(THIRD_ROW);
        let edit = |path: &str, from: &str, to: &str| {
            scene.origin_file(path).unwrap().replace(from, to) + "\n"
        };
        let text = edit(&open_path(ROW), "because", "a better reason");
        let fact = edit(&third, "area: supervision", "area: elsewhere");
        scene.by_hand(&[(&open_path(ROW), &text), (&third, &fact)]);
        scene.close(ROW);
        scene.close(THIRD_ROW);

        let first = scene.full_print();
        landed(&first);
        assert_eq!(left(&first), [open_path(ROW), third.clone()]);

        // The one edit's text goes into the record; the other file's area never does.
        scene.take_why(ROW, "a better reason");
        scene.catch_up();
        let second = scene.full_print();
        landed(&second);
        assert_eq!(left(&second), [third.clone()]);
        assert!(scene.origin_file(&open_path(ROW)).is_none());
        let printed = scene.origin_file(&archive_path(ROW)).unwrap();
        assert!(
            printed.contains("a better reason") && printed.contains("status: wontfix"),
            "{printed}"
        );
        assert_eq!(scene.origin_file(&third).unwrap(), fact.trim_end());
    }

    /// A file changed by hand stays left alone however many commits of the index follow the print: the look back for
    /// that print goes past one page of history.
    fn hand_edit_under_long_history() {
        let scene = Scene::new("history");
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let edited = scene
            .origin_file(&open_path(ROW))
            .unwrap()
            .replace("because", "a better reason")
            + "\n";
        scene.by_hand(&[(&open_path(ROW), &edited)]);
        let mut index = scene.origin_file(INDEX).unwrap() + "\n";
        for n in 0..300 {
            index.push_str(&format!("note {n}\n"));
            scene.write(&scene.project, INDEX, &index);
            git(&scene.project, &["commit", "-qm", "index", "--", INDEX]);
        }
        git(&scene.project, &["push", "-q", "origin", "trunk"]);
        scene.close(ROW);

        let print = scene.full_print();
        landed(&print);
        assert_eq!(left(&print), [open_path(ROW)]);
        assert_eq!(
            scene.origin_file(&open_path(ROW)).unwrap(),
            edited.trim_end()
        );
    }

    /// A hand edit that reaches origin after a print's fetch and before its land, on a file that print does not
    /// write, is inside the print commit's tree and is still not printed over; its base is the commit the print
    /// rendered from, so it comes back once the record holds its text.
    fn hand_edit_under_a_print() {
        let scene = Scene::new("under");
        assert!(matches!(scene.print(), Printed::Landed(_)));
        scene.catch_up();
        scene.close(ROW);
        let rendered_from = scene.origin_tip();
        let printed = scene.origin_file(&open_path(OTHER_ROW)).unwrap() + "\n";
        let edited = printed.replace("because", "a better reason");
        let racing = print(&scene.project, &|step| {
            if step == Step::Committed {
                scene.by_hand(&[(&open_path(OTHER_ROW), &edited)]);
            }
        })
        .unwrap();
        landed(&racing);
        assert!(racing.left_alone.is_empty(), "{:?}", racing.left_alone);

        scene.catch_up();
        scene.close(OTHER_ROW);
        let next = scene.full_print();
        landed(&next);
        assert_eq!(left(&next), [open_path(OTHER_ROW)]);
        assert_eq!(
            scene.origin_file(&open_path(OTHER_ROW)).unwrap(),
            edited.trim_end()
        );
        let index = scene.origin_file(INDEX).unwrap();
        assert!(index.contains(&format!(" | {rendered_from} |")), "{index}");

        scene.take_why(OTHER_ROW, "a better reason");
        scene.catch_up();
        let back = scene.full_print();
        landed(&back);
        assert!(back.left_alone.is_empty(), "{:?}", back.left_alone);
        assert!(scene.origin_file(&archive_path(OTHER_ROW)).is_some());
    }

    /// A file already left alone has no base once a hand reaches it under a print: the older commit its line names
    /// does not stand in, so a hand that puts that commit's text back is not taken for no change.
    fn left_file_under_a_print() {
        let scene = Scene::new("under-left");
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let printed = scene.origin_file(&open_path(OTHER_ROW)).unwrap() + "\n";
        let edited = printed.replace("because", "a better reason");
        scene.by_hand(&[(&open_path(OTHER_ROW), &edited)]);
        scene.close(ROW);
        let listed = scene.full_print();
        landed(&listed);
        assert_eq!(left(&listed), [open_path(OTHER_ROW)]);

        scene.catch_up();
        scene.record(THIRD_ROW, "third", "# Why\n\nbecause\n");
        let racing = print(&scene.project, &|step| {
            if step == Step::Committed {
                scene.by_hand(&[(&open_path(OTHER_ROW), &printed)]);
            }
        })
        .unwrap();
        landed(&racing);

        scene.catch_up();
        scene.close(OTHER_ROW);
        let next = scene.full_print();
        landed(&next);
        assert_eq!(left(&next), [open_path(OTHER_ROW)]);
        assert_eq!(
            scene.origin_file(&open_path(OTHER_ROW)).unwrap(),
            printed.trim_end()
        );
        let index = scene.origin_file(INDEX).unwrap();
        let line = index
            .lines()
            .find(|line| line.starts_with(&format!("| [{}](", open_path(OTHER_ROW))))
            .unwrap();
        assert!(line.ends_with(" | - |"), "{line}");
    }

    /// When the commit a print says it rendered from cannot be read, no file that print did not write is taken for
    /// its own.
    fn unreadable_print_base() {
        let scene = Scene::new("unbased");
        let from = scene.origin_tip();
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let index = scene.origin_file(INDEX).unwrap() + "\n";
        let nobody = "1".repeat(40);
        assert!(index.contains(&format!("base={from}")), "{index}");
        scene.by_hand(&[(INDEX, &index.replace(&from, &nobody))]);
        scene.close(ROW);

        let print = scene.full_print();
        landed(&print);
        assert_eq!(left(&print), [open_path(ROW)]);
        assert!(scene.origin_file(&open_path(ROW)).is_some());
    }

    /// The index on the trunk is a file a hand can edit: its `Last printed` value does not replace the one the
    /// print itself wrote, a line only the trunk has still keeps its file, and a commit nobody has keeps that file
    /// without stopping another file's look back.
    fn hand_edited_left_list() {
        let scene = Scene::new("list");
        scene.record(THIRD_ROW, "third", "# Why\n\nbecause\n");
        assert!(matches!(scene.print(), Printed::Landed(_)));
        let third = scene.linked(THIRD_ROW);
        let fact = scene
            .origin_file(&open_path(ROW))
            .unwrap()
            .replace("area: supervision", "area: elsewhere")
            + "\n";
        // A text edit the record takes later: its look back reads a real commit beside the one nobody has.
        let text = scene
            .origin_file(&open_path(OTHER_ROW))
            .unwrap()
            .replace("because", "a better reason")
            + "\n";
        scene.by_hand(&[(&open_path(ROW), &fact), (&open_path(OTHER_ROW), &text)]);
        let hand = scene.origin_tip();
        let listed = scene.full_print();
        landed(&listed);
        assert_eq!(left(&listed), [open_path(ROW), open_path(OTHER_ROW)]);

        // The hand's own commit in the column would make its change look like the print's; the other line is new.
        let index = scene.origin_file(INDEX).unwrap();
        let line = index
            .lines()
            .find(|line| line.starts_with(&format!("| [{}](", open_path(ROW))))
            .unwrap();
        let (cells, printed) = line.strip_suffix(" |").unwrap().rsplit_once(" | ").unwrap();
        assert_ne!(printed, hand);
        let link = third.strip_prefix("plans/").unwrap();
        let added = format!("| [{third}]({link}) | by hand | {} |", "1".repeat(40));
        let edited = index.replace(line, &format!("{cells} | {hand} |\n{added}")) + "\n";
        scene.by_hand(&[(INDEX, &edited)]);
        scene.close(THIRD_ROW);
        scene.close(OTHER_ROW);
        scene.take_why(OTHER_ROW, "a better reason");

        let next = scene.full_print();
        landed(&next);
        assert_eq!(left(&next), [open_path(ROW), third.clone()]);
        assert!(scene.origin_file(&archive_path(OTHER_ROW)).is_some());
        assert_eq!(scene.origin_file(&open_path(ROW)).unwrap(), fact.trim_end());
        let index = scene.origin_file(INDEX).unwrap();
        assert!(index.contains(&format!(" | {printed} |")), "{index}");
    }

    /// A project with no origin cannot publish a print: the run is skipped, not refused, so the scheduled job does
    /// not fail.
    fn no_origin() {
        let scene = Scene::new("no-origin");
        scene.close(ROW);
        git(&scene.project, &["remote", "remove", "origin"]);
        let answer = scene.verb();
        assert_eq!(answer["result"], "skipped", "{answer}");
        assert_eq!(
            answer["reason"],
            "the project has no origin remote to publish a print to"
        );
        assert_eq!(scene.status(), "");
    }

    /// The Git processes one print starts, when several files a hand touched are read against what a print held: as
    /// many for five of them as for one. Counted by a `git` first on the print's `PATH` that writes one line per
    /// start. A file no print ever accepted stays left alone, with no commit named, over two later prints.
    fn hand_edit_look_back() {
        let processes = |rows: usize| {
            let scene = Scene::new(&format!("look-{rows}"));
            let differs = item_text(OTHER_ROW).replace("because", "another reason");
            scene.by_hand(&[(&open_path(OTHER_ROW), &differs)]);
            let ids: Vec<String> = (0..rows).map(|n| format!("p-{n:010}")).collect();
            for id in &ids {
                scene.record(id, "touched", "# Why\n\nbecause\n");
            }
            landed(&scene.full_print());

            let never = format!("| [{}](", open_path(OTHER_ROW));
            let never_line = |scene: &Scene| {
                let index = scene.origin_file(INDEX).unwrap();
                let line = index.lines().find(|line| line.starts_with(&never));
                line.unwrap_or_else(|| panic!("{index}")).to_owned()
            };
            assert!(
                never_line(&scene).ends_with(" | - |"),
                "{}",
                never_line(&scene)
            );

            // A value the record does not hold, by hand in every file: each is read against the first print.
            let edited: Vec<(String, String)> = ids
                .iter()
                .map(|id| {
                    let path = scene.linked(id);
                    let text = scene.origin_file(&path).unwrap() + "\n";
                    (path, text.replace("area: supervision", "area: elsewhere"))
                })
                .collect();
            let files: Vec<(&str, &str)> = edited
                .iter()
                .map(|(path, text)| (path.as_str(), text.as_str()))
                .collect();
            scene.by_hand(&files);
            let second = scene.full_print();
            landed(&second);
            assert_eq!(left(&second).len(), rows + 1, "{:?}", second.left_alone);
            scene.catch_up();

            let log = scene.root.join("git.log");
            let bin = scene.root.join("bin");
            fs::create_dir_all(&bin).unwrap();
            let path = std::env::var_os("PATH").unwrap();
            let real = std::env::split_paths(&path)
                .map(|dir| dir.join("git"))
                .find(|git| git.is_file())
                .unwrap();
            let shim = bin.join("git");
            let script = format!(
                "#!/bin/sh\necho x >>'{}'\nexec '{}' \"$@\"\n",
                log.display(),
                real.display()
            );
            fs::write(&shim, script).unwrap();
            fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
            let path =
                std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path)))
                    .unwrap();
            let out = scene
                .child("print-unchanged")
                .env("PATH", path)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(
                never_line(&scene).ends_with(" | - |"),
                "{}",
                never_line(&scene)
            );
            assert_eq!(
                scene.origin_file(&open_path(OTHER_ROW)).unwrap(),
                differs.trim_end()
            );
            fs::read_to_string(log).unwrap().lines().count()
        };
        assert_eq!(processes(5), processes(1));
    }

    /// A discussion the record knows under the address with its topic is one line of the open work, with its holder,
    /// and one the record says is settled is not listed although its file still says open.
    fn running_discussions() {
        let scene = Scene::new("running");
        let file = |dir: &str| format!("plans/discussions/{dir}/DISCUSSION.md");
        let open = "---\nstatus: open\n---\n\none\n";
        scene.by_hand(&[
            (&file("ds-bbbbbbbbbb-y"), open),
            (&file("ds-cccccccccc-z"), open),
            (&file("ds-dddddddddd-w"), open),
        ]);
        let call = |sub: &str, address: &str, status: Option<&str>, holder: Option<&str>| {
            let call = DoorCall {
                sub: sub.into(),
                positional: vec![address.into()],
                status: status.map(Into::into),
                holder: holder.map(Into::into),
                reason: Some("test".into()),
                ..Default::default()
            };
            backlog_host::run_call(&scene.project, Scene::shipped, &call, &Scene::caller())
                .unwrap();
        };
        // The two forms of address: with the topic, and without.
        call("claim", "discussion:ds-aaaaaaaaaa-x", None, Some("shaper"));
        call("set", "discussion:ds-bbbbbbbbbb", Some("paused"), None);
        call("set", "discussion:ds-cccccccccc-z", Some("settled"), None);
        call("set", "discussion:ds-dddddddddd", Some("settled"), None);
        // One the record holds that has no file.
        call("set", "discussion:ds-eeeeeeeeee", Some("paused"), None);
        landed(&scene.full_print());

        let index = scene.origin_file(INDEX).unwrap();
        let running: Vec<&str> = index
            .lines()
            .filter(|line| line.contains("ds-") && line.starts_with("| "))
            .collect();
        assert_eq!(running.len(), 3, "{index}");
        assert_eq!(
            running[2], "| discussion:ds-eeeeeeeeee | paused | - | - |",
            "{index}"
        );
        assert!(
            running[0].contains("ds-aaaaaaaaaa") && running[0].contains("| open | shaper |"),
            "{index}"
        );
        assert!(
            running[1].contains("ds-bbbbbbbbbb") && running[1].contains("| paused | - | - |"),
            "{index}"
        );
    }

    /// A project whose files predate the print: stale frontmatter, a retired priority line, a line no render knows
    /// and a second `# ` heading are all kept through the first print.
    fn a_project_with_old_files() {
        let scene = Scene::new("old");
        let old = format!(
            "---\nid: {ROW}\ntitle: stale title\nstatus: proposed\npriority: P3\nplanner: kim\n---\n\n# Why\n\nbecause\n\n# Done when\n\ndone\n\n# Notes\n\nnone\n"
        );
        scene.by_hand(&[(&open_path(ROW), &old)]);

        let first = scene.full_print();
        landed(&first);
        assert!(first.left_alone.is_empty(), "{:?}", first.left_alone);
        let row = scene.origin_file(&open_path(ROW)).unwrap();
        for line in [
            "title: row p-aaaaaaaaaa",
            "priority: P3",
            "planner: kim",
            "because",
        ] {
            assert!(row.contains(line), "{line}\n{row}");
        }
        scene.catch_up();
        assert_eq!(scene.print(), Printed::NothingToPrint);
    }

    /// Not run by default: the whole print over 2,100 recorded rows of a few kilobytes each, and what the next print
    /// costs. Name it to run it.
    fn size_proof() {
        let scene = Scene::new("size");
        let started = Instant::now();
        let paragraph = "A sentence of the row's text, long enough to count. ".repeat(20);
        for n in 0..2100 {
            scene.record(
                &format!("p-{n:010}"),
                &format!("generated row number {n}"),
                &format!("# Why\n\n{paragraph}\n\n# Done when\n\n{paragraph}\n\n# Notes\n\n{paragraph}\n"),
            );
        }
        eprintln!("size: recorded 2100 rows in {:?}", started.elapsed());
        for (round, close) in [("first", Some(ROW)), ("one row closed", None)] {
            let started = Instant::now();
            let print = scene.full_print();
            let total = started.elapsed();
            let Printed::Landed(answer) = &print.outcome else {
                panic!("{:?}", print.outcome)
            };
            eprintln!(
                "size: {round} print took {total:?}, slot held {} ms, {} left alone, {} warned",
                answer["slotHeldMs"],
                print.left_alone.len(),
                print.warned.len()
            );
            if let Some(id) = close {
                scene.catch_up();
                scene.close(id);
            }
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
            matches!(&dropped, Printed::Skipped(Skip::Behind(why)) if why.contains("land-target-behind")),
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

        let behind = print(&scene.other, &|_| {}).unwrap().outcome;
        assert_eq!(behind, Printed::Skipped(Skip::OlderRecord));
        assert_eq!(scene.origin_tip(), tip);

        scene.sync(&scene.project);
        scene.sync(&scene.other);
        let synced = print(&scene.other, &|_| {}).unwrap().outcome;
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
        let second = second.into_inner().unwrap();
        assert_eq!(second.outcome, Printed::Skipped(Skip::Busy));
        assert_eq!(
            second.answer(),
            serde_json::json!({
                "result": "skipped",
                "reason": "another print is running",
                "leftAlone": [],
                "warned": [],
            })
        );
        landed(&first);
        assert_eq!(first.answer()["result"], "printed");
        assert_eq!(first.answer()["land"]["mainSha"], scene.origin_tip());
        let tip = scene.origin_tip();
        let third = scene.full_print();
        assert_eq!(third.outcome, Printed::NothingToPrint);
        assert_eq!(
            third.answer(),
            serde_json::json!({ "result": "nothing-to-print", "leftAlone": [], "warned": [] })
        );
        assert_eq!(scene.origin_tip(), tip);
        scene.assert_no_leftovers();
    }

    impl Scene {
        /// `fgos backlog print --json` as the scheduler's job starts it: no head role in the environment.
        fn verb(&self) -> serde_json::Value {
            self.verb_as(None)
        }

        /// The verb run with `persona` as the head role in the environment.
        fn verb_as(&self, persona: Option<&str>) -> serde_json::Value {
            let mut command = Command::new(env!("CARGO_BIN_EXE_fgos"));
            command
                .current_dir(&self.project)
                .env_remove("FGOS_HEAD_PERSONA")
                .env_remove("FGOS_SESSION_ID")
                .env_remove("CLAUDE_CODE_SESSION_ID")
                .env_remove("CODEX_THREAD_ID")
                .env_remove("PI_SESSION_ID")
                .args(["backlog", "print", "--json"]);
            if let Some(persona) = persona {
                command.env("FGOS_HEAD_PERSONA", persona);
            }
            let out = command.output().unwrap();
            let envelope: serde_json::Value =
                serde_json::from_slice(&out.stdout).unwrap_or_else(|why| panic!("{why}: {out:?}"));
            assert!(out.status.success(), "{out:?}");
            envelope["data"].clone()
        }

        /// The message of the doctor's `backlog-print` row over the project.
        fn doctor_row(&self) -> String {
            let mut rows = (doctor::backlog::GROUP.judge)(&self.project, &["backlog-print"]);
            let RowOutcome::Judged(row) = rows.remove(0) else {
                panic!("the row was not judged")
            };
            assert!(row.passed, "a pointer row never fails: {:?}", row.message);
            row.message.unwrap()
        }
    }

    /// `fgos backlog print` runs with no head role and with one it cannot resolve a caller for, prints, and skips
    /// while the scheduler job's lock is held.
    fn the_verb_prints_and_waits_for_the_running_job() {
        let scene = Scene::new("verb");
        let job = crate::wiring::scheduler::job_lock(&scene.project, "backlog-print");
        fs::create_dir_all(job.path.parent().unwrap()).unwrap();
        let held = fgos_holder_lock::acquire(
            &job,
            fgos_holder_lock::Mode::Ex,
            fgos_holder_lock::Wait::Try,
            0,
        );
        assert!(matches!(held, fgos_holder_lock::Acquire::Acquired(_)));
        let tip = scene.origin_tip();
        assert_eq!(scene.verb()["reason"], "another print is running");
        assert_eq!(scene.origin_tip(), tip);
        drop(held);
        assert_eq!(scene.verb_as(Some("lead"))["result"], "printed");
        assert_ne!(scene.origin_tip(), tip);
    }

    /// The doctor row counts the rows not copied before the first print and the files left alone after it, and warns
    /// for either; a fresh print with neither is no warning.
    fn doctor_row() {
        let scene = Scene::new("doctor");
        scene.record(THIRD_ROW, "not copied", "");
        scene.by_hand(&[(&open_path(THIRD_ROW), &item_text(THIRD_ROW))]);
        assert_eq!(
            scene.doctor_row(),
            "warning: never printed, 0 files left alone, 1 rows not copied; run `fgos backlog print`"
        );

        scene.take_why(THIRD_ROW, "now recorded");
        // The copy refuses nothing here, and the file with no text of its own in the record is gone from the count.
        scene.by_hand(&[(&open_path(THIRD_ROW), "no frontmatter at all\n")]);
        landed(&scene.full_print());
        scene.catch_up();
        assert_eq!(
            scene.doctor_row(),
            "warning: last printed 0 minutes ago, 1 files left alone, 0 rows not copied; run `fgos backlog print`"
        );

        fs::remove_file(scene.project.join(open_path(THIRD_ROW))).unwrap();
        git(&scene.project, &["commit", "-qam", "drop"]);
        git(&scene.project, &["push", "-q", "origin", "trunk"]);
        landed(&scene.full_print());
        scene.catch_up();
        assert_eq!(
            scene.doctor_row(),
            "last printed 0 minutes ago, 0 files left alone, 0 rows not copied"
        );

        // After the first print a file whose row has no recorded text is counted from the print's own list.
        scene.record(FOURTH_ROW, "no text", "");
        scene.by_hand(&[(&open_path(FOURTH_ROW), &item_text(FOURTH_ROW))]);
        landed(&scene.full_print());
        scene.catch_up();
        assert_eq!(
            scene.doctor_row(),
            "warning: last printed 0 minutes ago, 1 files left alone, 1 rows not copied; run `fgos backlog print`"
        );
    }
}
