//! The machine's limits on test runs: real `fgos-coding` processes over declared adapters sharing one state root, so
//! the ceiling is proven by what actually runs side by side; then the build-before-seats order and the batches of a
//! nextest run, and the compile cache each check chooses.
#![cfg(unix)]

use crate::declared_adapter::{said, Project};
use crate::support::{adapters, git, keep_list, no_pressure, strings, temp, write};
use fgos_coding::settings::{JunitRunner, MachineSettings, TestSettings};
use fgos_coding::test::adapter::{RunOutcome, RunRequest};
use fgos_coding::test::run::{ChildSpec, QUEUE_SWITCH_ENV};
use fgos_coding::test::seats::{TestSeats, SEATS_ENV};
use fgos_coding::test::store::{self, RunRow, UnitRow, UnitStatus};
use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// A runner that says when it starts and ends in the shared log, and does not end while its gate is shut.
const GATED: &str = r#"#!/bin/sh
report=$1
parallel=$2
shift 2
echo "$NAME start parallel=$parallel handed=$FGOS_TEST_PARALLEL tests=$#" >>"$LOG"
# A gate whose directory is gone never opens: a runner its test left behind ends there.
while [ -n "$GATE" ] && [ ! -e "$GATE" ] && [ -d "${GATE%/*}" ]; do sleep 0.05; done
[ "$#" -gt 0 ] || set -- t
{
  printf '<testsuites><testsuite name="shell">'
  for name in "$@"; do printf '<testcase classname="c" name="%s"/>' "$name"; done
  printf '</testsuite></testsuites>'
} >"$report"
echo "$NAME end" >>"$LOG"
"#;

const RUN: &str = "[sh, gated.sh, '{report}', '{parallel}']";
const ONE: &str = "[sh, -c, 'echo t']";

/// One machine: its state root (where the seats are), its configured limits and the log its runners write.
pub(crate) struct Machine {
    pub(crate) dir: PathBuf,
}

impl Machine {
    pub(crate) fn new(label: &str, tests_at_once: u64) -> Machine {
        let dir = temp(label);
        write(
            &dir,
            "home/.fgos/config.yaml",
            &format!("verify:\n  machine:\n    testsAtOnce: {tests_at_once}\n"),
        );
        Machine { dir }
    }

    pub(crate) fn log(&self) -> Vec<String> {
        fs::read_to_string(self.dir.join("log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub(crate) fn open(&self, gate: &str) {
        fs::write(self.dir.join(gate), "").unwrap();
    }

    /// A project whose adapter asks for `parallel` tests at once.
    fn project(&self, run: &str, parallel: u64) -> Project {
        let project = Project::new(ONE, run, &format!("        parallel: {parallel}\n"));
        fs::write(project.root.join("gated.sh"), GATED).unwrap();
        project
    }

    /// `test run` of `project` on this machine, as the runner `name`; its output goes to `<name>.out`. An empty
    /// `gate` is an open one.
    fn command(&self, project: &Project, name: &str, gate: &str) -> Command {
        self.command_of(project, &["test", "run"], name, gate)
    }

    /// [`Self::command`] of any call of the pack.
    pub(crate) fn command_of(
        &self,
        project: &Project,
        args: &[&str],
        name: &str,
        gate: &str,
    ) -> Command {
        let mut command = project.command(args);
        let out = fs::File::create(self.dir.join(format!("{name}.out"))).unwrap();
        let gate = match gate {
            "" => PathBuf::new(),
            gate => self.dir.join(gate),
        };
        command
            .env_remove(QUEUE_SWITCH_ENV)
            .env_remove(SEATS_ENV)
            .env_remove("FGOS_FULL_SUITE_QUEUE_HELD")
            .env("HOME", self.dir.join("home"))
            .env("FGOS_STATE_ROOT", self.dir.join("state"))
            .env(
                "FGOS_VERIFY_WAIT_FILE",
                self.dir.join(format!("{name}.wait")),
            )
            .env("NAME", name)
            .env("LOG", self.dir.join("log"))
            .env("GATE", gate)
            .stdout(out.try_clone().unwrap())
            .stderr(out)
            .process_group(0);
        command
    }

    fn start(&self, project: &Project, name: &str, gate: &str) -> Run {
        Run {
            child: self.command(project, name, gate).spawn().unwrap(),
        }
    }

    pub(crate) fn output(&self, name: &str) -> String {
        fs::read_to_string(self.dir.join(format!("{name}.out"))).unwrap_or_default()
    }

    pub(crate) fn until(&self, what: &str, holds: impl Fn(&Machine) -> bool) {
        let since = Instant::now();
        while !holds(self) {
            assert!(
                since.elapsed() < Duration::from_secs(60),
                "never: {what}; log {:?}; {:?}",
                self.log(),
                ["a", "b"].map(|name| self.output(name))
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub(crate) fn logged(&self, line: &str) -> bool {
        self.log().iter().any(|l| l.starts_with(line))
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        // Lets a runner a dead run left behind end.
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A started run, whose process group dies with it when a test fails.
pub(crate) struct Run {
    pub(crate) child: Child,
}

impl Run {
    pub(crate) fn green(mut self) {
        let status = self.child.wait().unwrap();
        assert!(status.success(), "{status}");
    }

    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let group = format!("-{}", self.child.id());
            let _ = Command::new("kill")
                .args(["-TERM", "--", &group])
                .stderr(Stdio::null())
                .status();
            self.kill();
        }
    }
}

#[test]
fn limits_two_verifies_at_once_never_pass_the_machines_ceiling_and_the_waiter_names_the_holder() {
    let machine = Machine::new("limits-two", 2);
    let (first, second) = (machine.project(RUN, 2), machine.project(RUN, 2));
    let a = machine.start(&first, "a", "gate-a");
    machine.until("a runs", |m| m.logged("a start parallel=2 handed=2"));
    let b = machine.start(&second, "b", "");
    let holder = format!("pid {}", a.child.id());
    machine.until("b names the holder in its ticket's progress", |m| {
        fs::read_to_string(m.dir.join("b.wait")).is_ok_and(|text| text.contains(&holder))
    });
    let held = format!("all 2 test seats of this machine are held ({holder})");
    assert!(
        machine.output("b").contains(&held),
        "{}",
        machine.output("b")
    );
    assert!(!machine.logged("b start"), "{:?}", machine.log());
    machine.open("gate-a");
    a.green();
    b.green();
    assert_eq!(
        machine.log(),
        [
            "a start parallel=2 handed=2 tests=0",
            "a end",
            "b start parallel=2 handed=2 tests=0",
            "b end"
        ]
    );
}

#[test]
fn limits_a_small_run_gets_the_seats_left_while_a_large_one_is_still_running() {
    let machine = Machine::new("limits-small", 4);
    let (large, small) = (machine.project(RUN, 3), machine.project(RUN, 2));
    let a = machine.start(&large, "a", "gate-a");
    machine.until("a runs", |m| m.logged("a start parallel=3"));
    machine.start(&small, "b", "").green();
    assert!(
        machine.logged("b start parallel=1 handed=1"),
        "{:?}",
        machine.log()
    );
    assert!(!machine.logged("a end"), "{:?}", machine.log());
    machine.open("gate-a");
    a.green();
}

#[test]
fn limits_a_killed_holder_frees_its_seats() {
    let machine = Machine::new("limits-killed", 1);
    let (first, second) = (machine.project(RUN, 1), machine.project(RUN, 1));
    let mut a = machine.start(&first, "a", "gate-a");
    machine.until("a runs", |m| m.logged("a start"));
    let b = machine.start(&second, "b", "");
    machine.until("b waits", |m| m.dir.join("b.wait").exists());
    assert!(!machine.logged("b start"), "{:?}", machine.log());
    // Only the run dies; its runner, in a group of its own, holds no seat and is let go below.
    a.kill();
    b.green();
    machine.open("gate-a");
    assert!(machine.logged("b end"), "{:?}", machine.log());
    machine.until("the left runner ends", |m| m.logged("a end"));
}

#[test]
fn limits_a_run_inside_another_takes_no_seat_and_uses_the_parents_number() {
    let machine = Machine::new("limits-nested", 1);
    let inner = machine.project(RUN, 1);
    let outer = machine.project("[sh, outer.sh, '{report}']", 1);
    fs::write(
        outer.root.join("outer.sh"),
        format!(
            "cd '{}' && NAME=inner GATE= timeout 30 '{}' test run\ncode=$?\n\
             printf '<testsuites><testsuite name=\"s\"><testcase classname=\"c\" name=\"t\"/></testsuite></testsuites>' >\"$1\"\n\
             exit $code\n",
            inner.root.display(),
            env!("CARGO_BIN_EXE_fgos-coding")
        ),
    )
    .unwrap();
    machine.start(&outer, "a", "").green();
    assert!(
        machine.logged("inner start parallel=1 handed=1"),
        "{:?}; {}",
        machine.log(),
        machine.output("a")
    );
}

#[test]
fn parallel_setting_above_the_machines_limit_is_lowered_and_the_run_says_so() {
    let machine = Machine::new("limits-lowered", 2);
    let project = machine.project(RUN, 9);
    machine.start(&project, "a", "").green();
    assert!(machine.logged("a start parallel=2"), "{:?}", machine.log());
    assert!(
        machine.output("a").contains(
            "verify.tests.adapters.shell.parallel is 9, above this machine's limit of 2 tests at once: lowered to 2."
        ),
        "{}",
        machine.output("a")
    );
}

#[test]
fn limits_a_run_that_cannot_open_the_seats_runs_two_tests_at_once_and_says_so() {
    let machine = Machine::new("limits-closed", 8);
    let project = machine.project(RUN, 6);
    // The state root is a file: no lock directory can be made under it.
    fs::write(machine.dir.join("state"), "").unwrap();
    machine.start(&project, "a", "").green();
    assert!(
        machine.logged("a start parallel=2 handed=2"),
        "{:?}",
        machine.log()
    );
    assert!(
        machine
            .output("a")
            .contains("the test seats cannot be opened"),
        "{}",
        machine.output("a")
    );
}

#[test]
fn limits_the_queue_switched_off_takes_no_seat() {
    let machine = Machine::new("limits-off", 1);
    let (first, second) = (machine.project(RUN, 1), machine.project(RUN, 1));
    let a = machine.start(&first, "a", "gate-a");
    machine.until("a runs", |m| m.logged("a start"));
    let mut unqueued = machine.command(&second, "b", "");
    unqueued.env(QUEUE_SWITCH_ENV, "off");
    assert!(unqueued.status().unwrap().success());
    assert!(
        machine.logged("b start parallel=1 handed= "),
        "{:?}",
        machine.log()
    );
    machine.open("gate-a");
    a.green();
}

#[test]
fn limits_a_run_gives_its_seats_back_between_two_batches_to_a_run_that_waits() {
    let machine = Machine::new("limits-batches", 1);
    // Twenty-two tests, one left out by its kept list: twenty-one of unknown time, a batch of twenty and one of one.
    let inputs: String = (1..=21)
        .map(|n| format!("          t{n}: [math.txt]\n"))
        .collect();
    let first = Project::new(
        "[sh, -c, 'seq -f t%g 1 22']",
        "[sh, gated.sh, '{report}', '{parallel}', '{tests}']",
        &format!("        parallel: 1\n        inputs:\n{inputs}          t22: [notes.txt]\n"),
    );
    fs::write(first.root.join("gated.sh"), GATED).unwrap();
    keep_list(&first.root, "shell", "t22", &["notes.txt"], false);
    fs::write(first.root.join("math.txt"), "2\n").unwrap();
    let second = machine.project(RUN, 1);
    let a = machine.start(&first, "a", "gate-a");
    machine.until("a runs", |m| m.logged("a start"));
    let b = machine.start(&second, "b", "");
    machine.until("b waits", |m| m.dir.join("b.wait").exists());
    machine.open("gate-a");
    a.green();
    b.green();
    assert_eq!(
        machine.log(),
        [
            "a start parallel=1 handed=1 tests=20",
            "a end",
            "b start parallel=1 handed=1 tests=0",
            "b end",
            "a start parallel=1 handed=1 tests=1",
            "a end"
        ],
        "{}",
        machine.output("a")
    );
}

#[test]
fn parallel_setting_reaches_the_node_runner_as_its_test_concurrency() {
    let root = temp("parallel-node");
    write(&root, "test/a.test.mjs", "");
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            node_run: Some(strings(&["node", "--test"])),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    let machine = MachineSettings {
        tests_at_once: Some(8),
        ..MachineSettings::default()
    };
    let seats = TestSeats::at(&root.join("locks"), &machine);
    let held = seats.take(3);
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| -> i32 {
        calls.borrow_mut().push(spec.args.clone());
        0
    };
    let units = strings(&["test/a.test.mjs"]);
    let _ = adapters(&["node"])[0].run(&RunRequest {
        root: &root,
        main: &root,
        settings: &settings,
        units: Some(&units),
        listed: &[],
        only_tests: &[],
        rest: &[],
        queued: false,
        rerun_limit: 0,
        spawn: &spawn,
        pressure: &no_pressure,
        compile_cache: &|| None,
        seats: &seats,
        held: Some(&held),
        record: false,
        release_queue: None,
    });
    let calls = calls.into_inner();
    assert!(
        calls[0].iter().any(|w| w == "--test-concurrency=3"),
        "{calls:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A workspace of the crates `a` and `b`, each with one test.
fn two_crates(label: &str) -> PathBuf {
    let root = temp(label);
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n",
    );
    for name in ["a", "b"] {
        write(
            &root,
            &format!("{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        write(&root, &format!("{name}/src/lib.rs"), "#[test]\nfn t() {}\n");
    }
    root
}

#[test]
fn parallel_setting_reaches_nextest_which_builds_before_it_takes_seats_and_runs_in_batches() {
    let nextest = Command::new("cargo")
        .args(["nextest", "--version"])
        .output();
    if !nextest.is_ok_and(|out| out.status.success()) {
        eprintln!("skipped: cargo-nextest is not installed");
        return;
    }
    let root = two_crates("limits-nextest");
    write(
        &root,
        ".config/nextest.toml",
        "[profile.default.junit]\npath = \"junit.xml\"\n",
    );
    // Crate `a` was timed above one batch of the three seats the run gets, so `b` runs in the next.
    let row = RunRow {
        units: vec![UnitRow {
            adapter: "rust".to_owned(),
            unit: "a".to_owned(),
            status: Some(UnitStatus::Passed),
            millis: Some(1_000_000),
            ..UnitRow::default()
        }],
        ..RunRow::default()
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    store::record(&root, &row, 14, now).unwrap();
    let settings = TestSettings {
        tools: fgos_coding::settings::ToolSettings {
            rust_junit: Some(JunitRunner {
                run: strings(&["cargo", "nextest", "run", "--test-threads=24"]),
                report: "junit.xml".into(),
            }),
            ..Default::default()
        },
        ..TestSettings::default()
    };
    let machine = MachineSettings {
        tests_at_once: Some(4),
        ..MachineSettings::default()
    };
    let locks = root.join("locks");
    let seats = TestSeats::at(&locks, &machine);
    // Each child's words, and for the build the seats another run could take while it ran.
    let calls: RefCell<Vec<(Vec<String>, u64)>> = RefCell::new(Vec::new());
    let spawn = |spec: &ChildSpec| -> i32 {
        let build = spec.args.iter().any(|w| w == "list");
        let free = match build {
            true => TestSeats::at(&locks, &machine).take(4).count(),
            false => 0,
        };
        calls.borrow_mut().push((spec.args.clone(), free));
        if spec.args.iter().any(|w| w == "run") {
            let name = match spec.args.iter().any(|w| w == "package(=a)") {
                true => "a",
                false => "b",
            };
            write(
                &root,
                "junit.xml",
                &format!("<testsuites><testsuite name=\"{name}\"><testcase classname=\"{name}\" name=\"t\"/></testsuite></testsuites>"),
            );
        }
        0
    };
    let units = strings(&["a", "b"]);
    let outcome: RunOutcome = adapters(&["rust"])[0]
        .run(&RunRequest {
            root: &root,
            main: &root,
            settings: &settings,
            units: Some(&units),
            listed: &[],
            only_tests: &[],
            rest: &[],
            queued: false,
            rerun_limit: 10,
            spawn: &spawn,
            pressure: &no_pressure,
            compile_cache: &|| None,
            seats: &seats,
            held: None,
            record: false,
            release_queue: None,
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.detail));
    let calls = calls.into_inner();
    let (build, free) = &calls[0];
    let words = ["-p", "a", "-p", "b", "--list-type", "binaries-only"];
    assert!(build.ends_with(&strings(&words)), "{build:?}");
    assert_eq!(*free, 4, "no seat is held while it builds");
    let runs: Vec<&Vec<String>> = calls
        .iter()
        .map(|(args, _)| args)
        .filter(|args| args.iter().any(|w| w == "run"))
        .collect();
    assert_eq!(runs.len(), 2, "{calls:?}");
    for (args, filter) in runs.iter().zip(["package(=a)", "package(=b)"]) {
        assert!(args.iter().any(|w| w == "--test-threads=3"), "{args:?}");
        let tail = ["--no-tests=pass", "-E", filter];
        assert!(args.ends_with(&strings(&tail)), "{args:?}");
    }
    assert_eq!(
        (outcome.status, outcome.results.len()),
        (0, 2),
        "{outcome:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A stand-in `sccache` that notes each compiler it wraps and then runs it.
const SCCACHE: &str = "#!/bin/sh\ncase $1 in\n--version) echo sccache 0.23.0 ;;\n--start-server|--show-stats) ;;\n\
                       *) printf '%s %s\\n' \"$SCCACHE_CACHE_SIZE\" \"$1\" >>\"$WRAPPED\"; exec \"$@\" ;;\nesac\n";

/// `test run` over a fresh crate on a machine configured by `config`, with the stand-in on the search path or not:
/// its output and what the stand-in wrapped.
fn build_with_cache(
    label: &str,
    config: &str,
    installed: bool,
    flags: &[&str],
) -> (String, String) {
    let base = temp(label);
    let root = base.join("project");
    write(&base, "home/.fgos/config.yaml", config);
    write(
        &root,
        ".fgos/config.yaml",
        "startContext:\n  languages: [rust]\n",
    );
    write(&root, ".gitignore", ".fgos/runtime/\ntarget/\n");
    write(
        &root,
        "Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
    );
    write(&root, "src/lib.rs", "#[test]\nfn t() {}\n");
    // The search path holds the toolchain and the stand-in only, never a real sccache.
    let bin = base.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    for tool in ["cargo", "rustc", "rustdoc", "git"] {
        let real = std::env::split_paths(&path)
            .map(|dir| dir.join(tool))
            .find(|at| at.is_file())
            .unwrap();
        symlink(real, bin.join(tool)).unwrap();
    }
    if installed {
        fs::write(bin.join("sccache"), SCCACHE).unwrap();
        fs::set_permissions(bin.join("sccache"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let toolchains =
        |var: &str, dir: &str| std::env::var_os(var).map_or(home.join(dir), PathBuf::from);
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgos-coding"));
    command
        .args(["test", "run"])
        .args(flags)
        .current_dir(&root)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("RUSTUP_HOME", toolchains("RUSTUP_HOME", ".rustup"))
        .env("CARGO_HOME", toolchains("CARGO_HOME", ".cargo"))
        .env("HOME", base.join("home"))
        .env("XDG_CACHE_HOME", base.join("cache"))
        .env("FGOS_STATE_ROOT", base.join("state"))
        .env("CARGO_TARGET_DIR", base.join("target"))
        .env("WRAPPED", base.join("wrapped"))
        .env(QUEUE_SWITCH_ENV, "off")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("FGOS_CONFINED")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .env_remove("FGOS_VERIFY_REPORT")
        .env_remove("FGOS_TEST_ONLY_NAMES");
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", said(&output));
    let wrapped = fs::read_to_string(base.join("wrapped")).unwrap_or_default();
    let _ = fs::remove_dir_all(&base);
    (said(&output), wrapped)
}

#[test]
fn compile_cache_per_check_serves_only_the_run_that_asks_for_it_at_the_machines_size() {
    let sized = "verify:\n  machine:\n    compileCacheGb: 3\n";
    let (said, wrapped) = build_with_cache("cache-asked", sized, true, &["--compile-cache"]);
    assert!(wrapped.starts_with("3G "), "{wrapped:?} {said}");
    // A worker editing code runs without the flag: no cache, whatever the machine allows.
    let written = "verify:\n  compileCache: sccache\n";
    let (said, wrapped) = build_with_cache("cache-unasked", written, true, &[]);
    assert_eq!(wrapped, "", "{said}");
    assert!(!said.contains("compile cache"), "{said}");
}

#[test]
fn compile_cache_per_check_goes_on_and_says_why_when_the_machine_or_the_tool_refuses() {
    let off = "verify:\n  compileCache: off\n";
    let (said, wrapped) = build_with_cache("cache-off", off, true, &["--compile-cache"]);
    assert_eq!(wrapped, "", "{said}");
    assert!(
        said.contains("no compile cache (verify.compileCache is off on this machine)"),
        "{said}"
    );
    let (said, _) = build_with_cache("cache-missing", "", false, &["--compile-cache"]);
    assert!(
        said.contains("no compile cache (sccache is not on the search path)"),
        "{said}"
    );
}
