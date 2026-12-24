//! The install door against the real `fgosd` of temporary accounts. A fake service manager stands for the OS:
//! it answers the entry calls of the platform and starts the guard the entry would start, with `--home` naming
//! the temporary home. Nothing here reaches the account's real service manager or home.

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use fgos_distribution::daemon_entry::{EntryEnv, WindowsFacts};
use fgos_distribution::daemon_install::{InstallEnv, Outcome, Release, Step};
use fgos_distribution::timer::Host;
use fgos_distribution::to_canonical_json;
use fgos_fgosd::files::{previous_of, InstalledBinary, Machine, Wanted, Wish};
use fgos_holder_lock::{probe, Probe, Resource};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts::identity_of;
use fgos_process::test_support::{install_script, retry_on_busy, Scratch};
use fgos_process::ProcId;
use sha2::{Digest, Sha256};

const EXE: &str = std::env::consts::EXE_SUFFIX;
const PATIENCE: Duration = Duration::from_secs(40);

/// The built `fgosd` and the stand-in release host of the daemon's crate.
fn built() -> &'static (Vec<u8>, Vec<u8>) {
    static BUILT: OnceLock<(Vec<u8>, Vec<u8>)> = OnceLock::new();
    BUILT.get_or_init(|| {
        let out = Command::new(env!("CARGO"))
            .args(["build", "--locked", "-p", "fgos-fgosd", "--bins"])
            .arg("--message-format=json")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .stderr(Stdio::inherit())
            .output()
            .unwrap();
        assert!(out.status.success(), "fgosd does not build");
        let text = String::from_utf8(out.stdout).unwrap();
        let binary = |name: &str| {
            let path = text
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .filter(|message| message["target"]["name"] == name)
                .find_map(|message| message["executable"].as_str().map(PathBuf::from))
                .unwrap_or_else(|| panic!("no binary {name}"));
            std::fs::read(path).unwrap()
        };
        (binary("fgosd"), binary("fixture-fgosd-stand-in"))
    })
}

/// The cases start processes from files they have just written: one at a time.
fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn sha256(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// Other bytes that run the same.
fn build(tag: &str) -> Vec<u8> {
    let mut bytes = built().0.clone();
    bytes.extend_from_slice(tag.as_bytes());
    bytes
}

fn at(hour: u8) -> String {
    format!("2026-01-01T{hour:02}:00:00.000Z")
}

#[derive(Default)]
struct Os {
    calls: Vec<String>,
    /// No service manager answers in this shell.
    absent: bool,
    enabled: bool,
    task: Option<String>,
    guards: Vec<Child>,
}

struct World {
    home: Scratch,
    machine: Machine,
    os: RefCell<Os>,
    handed: RefCell<Vec<Vec<OsString>>>,
    jobs: Cell<bool>,
    up_within: Cell<Duration>,
    die_after: Cell<Option<Step>>,
}

impl World {
    fn new(name: &str) -> Self {
        let home = Scratch::new(&format!("fgosd-install-{name}-"));
        Self {
            machine: Machine::of_home(&home),
            os: RefCell::default(),
            handed: RefCell::default(),
            jobs: Cell::new(true),
            up_within: Cell::new(Duration::from_secs(20)),
            die_after: Cell::new(None),
            home,
        }
    }

    fn binary(&self) -> PathBuf {
        self.home.join("bin").join(format!("fgosd{EXE}"))
    }

    fn start_guard(&self, os: &mut Os) {
        if held(&self.machine, "fgosd-guard") {
            return;
        }
        let mut command = Command::new(self.binary());
        command
            .args(["guard", "--home"])
            .arg(&*self.home)
            .env_clear()
            .env("HOME", &*self.home)
            .env("FGOS_STATE_HOME", self.home.join("state"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        command.envs(std::env::var_os("SystemRoot").map(|root| ("SystemRoot", root)));
        // A file that cannot start is what a service manager would report and go on.
        let Ok(child) = retry_on_busy(|| command.spawn()) else {
            return;
        };
        os.guards.push(child);
        let guard = os.guards.last_mut().unwrap();
        let started = Instant::now();
        while !held(&self.machine, "fgosd-guard")
            && guard.try_wait().unwrap().is_none()
            && started.elapsed() < Duration::from_secs(5)
        {
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn call(&self, program: &str, args: &[String]) -> Result<String, String> {
        let mut os = self.os.borrow_mut();
        os.calls.push(format!("{program} {}", args.join(" ")));
        if os.absent {
            return Err("no service manager".into());
        }
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        match (program, &words[..]) {
            ("systemctl", ["--user", "enable", "--now", _]) => {
                os.enabled = true;
                self.start_guard(&mut os);
            }
            ("systemctl", ["--user", "disable", ..]) => {
                os.enabled = false;
                end(&mut os.guards);
            }
            ("systemctl", ["--user", "is-enabled", _]) if !os.enabled => {
                return Err("disabled".into())
            }
            ("schtasks", ["/Query", "/TN", ..]) => {
                return os.task.clone().ok_or_else(|| "none".into())
            }
            ("schtasks", ["/Create", _, _, "/XML", file, ..]) => {
                let units: Vec<u16> = std::fs::read(file)
                    .unwrap()
                    .chunks(2)
                    .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                    .collect();
                os.task = Some(String::from_utf16_lossy(&units));
            }
            ("schtasks", ["/Run", ..]) => self.start_guard(&mut os),
            ("schtasks", ["/Delete", ..]) => {
                os.task = None;
                end(&mut os.guards);
            }
            _ => {}
        }
        Ok(String::new())
    }

    fn with<T>(&self, body: impl FnOnce(&InstallEnv) -> T) -> T {
        let call = |program: &str, args: &[String]| self.call(program, args);
        let jobs = |_: &Path| Ok(self.jobs.get());
        let detach = |argv: &[OsString]| {
            self.handed.borrow_mut().push(argv.to_vec());
            Ok(())
        };
        let step = |step: Step| {
            if self.die_after.get() == Some(step) {
                self.die_after.set(None);
                panic!("the door dies after {step:?}");
            }
        };
        let platform = if cfg!(windows) { "win32" } else { "linux" };
        let env = InstallEnv {
            entry: EntryEnv {
                host: Host {
                    platform: platform.into(),
                    home: self.home.to_path_buf(),
                    uid: 501,
                    xdg_config_home: Some(self.home.join("cfg").to_string_lossy().into_owned()),
                    state_root: self.home.join(".local").join("state").join("fgos"),
                    tool_dirs: Vec::new(),
                    herdr_env: Vec::new(),
                    scratch_roots: Vec::new(),
                },
                account_home: Some(self.home.to_path_buf()),
                windows: WindowsFacts {
                    user: Some("PC\\u".into()),
                    system_root: "C:\\Windows".into(),
                    ..Default::default()
                },
                call: &call,
            },
            install_dir: self.home.join("bin"),
            store_root: self.home.join("state").join("releases"),
            jobs_enabled: &jobs,
            replacer: vec!["fgos".into(), "replace".into()],
            detach: &detach,
            up_within: self.up_within.get(),
            back_within: self.up_within.get(),
            step: &step,
        };
        body(&env)
    }

    fn project(&self, name: &str) -> PathBuf {
        let project = self.home.join(name);
        std::fs::create_dir_all(&project).unwrap();
        project
    }

    /// A release shipping `bytes` as its `fgosd`, built at `created`.
    fn release(&self, bytes: &[u8], created: Option<&str>) -> Release {
        let digest_of = sha256(bytes);
        let time = created.unwrap_or("none").replace(':', "-");
        let dir = self
            .home
            .join("built")
            .join(format!("{}-{time}", &digest_of[7..19]));
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin/fgosd"), bytes).unwrap();
        let mut manifest = serde_json::json!({
            "schemaVersion": 1,
            "target": { "os": "linux", "arch": "x64" },
            "entries": { "fgos": "bin/fgos", "fgosd": "bin/fgosd" },
            "components": {
                "legacyNode": { "root": "libexec/legacy-node", "entry": "bin/fgos.mjs", "digest": "sha256:0" }
            },
            "requires": {},
            "files": [{
                "path": "bin/fgosd", "kind": "file", "digest": digest_of,
                "mode": "755", "class": "immutable-entry"
            }]
        });
        if let Some(created) = created {
            manifest["createdAt"] = created.into();
        }
        let artifact_digest = sha256(to_canonical_json(&manifest).as_bytes());
        manifest["artifactDigest"] = artifact_digest.clone().into();
        std::fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
        Release {
            dir,
            artifact_digest,
        }
    }

    fn ensure(&self, release: &Release) -> Result<Outcome, String> {
        let project = self.project("one");
        self.with(|env| env.ensure(&project, release))
    }

    /// The door, then what the detached process it started would run.
    fn upgrade(&self, release: &Release) -> Result<Outcome, String> {
        assert_eq!(self.ensure(release)?, Outcome::Replacing);
        let argv = self.handed.borrow_mut().pop().unwrap();
        let handed = Release {
            dir: PathBuf::from(&argv[2]),
            artifact_digest: argv[3].to_string_lossy().into_owned(),
        };
        assert_eq!(&handed, release);
        self.with(|env| env.replace(&handed))
    }

    fn install(&self, bytes: &[u8]) {
        let release = self.release(bytes, Some(&at(1)));
        assert_eq!(self.ensure(&release), Ok(Outcome::Installed));
    }

    fn record(&self) -> Option<InstalledBinary> {
        self.machine.read_installed().unwrap()
    }

    fn want(&self, wish: Wish) -> Wanted {
        let wanted = Wanted {
            wish,
            restart_id: None,
        };
        self.machine.write_wanted(&wanted).unwrap();
        wanted
    }

    /// `bytes` are installed, recorded good, and are what runs.
    fn assert_runs(&self, bytes: &[u8]) {
        let digest = sha256(bytes);
        let record = self.record().unwrap();
        assert_eq!(
            (record.digest.as_str(), record.good),
            (digest.as_str(), true)
        );
        assert_eq!(std::fs::read(self.binary()).unwrap(), bytes);
        let start = Instant::now();
        loop {
            let status = self.machine.read_status().ok().flatten();
            let runs = status
                .filter(|status| status.digest == digest && status.turns > 0)
                .and_then(|status| status.worker)
                .is_some_and(|worker| identity_of(ProcId(worker.pid)).is_some());
            if runs && held(&self.machine, "fgosd") {
                return;
            }
            assert!(start.elapsed() < PATIENCE, "no worker of {digest}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn assert_nothing_installed(&self) {
        assert!(!self.binary().exists());
        assert_eq!(self.record(), None);
        assert!(!self.home.join("cfg/systemd/user/fgosd.service").exists());
        assert_eq!(self.os.borrow().task, None);
    }

    fn end_guard(&self) {
        end(&mut self.os.borrow_mut().guards);
    }
}

fn end(guards: &mut Vec<Child>) {
    for mut guard in guards.drain(..) {
        let _ = guard.kill();
        let _ = guard.wait();
    }
}

fn held(machine: &Machine, name: &str) -> bool {
    let path = machine.lock_root().join(format!("{name}.lock"));
    matches!(probe(&Resource::new(name, path)), Ok(Probe::Held))
}

fn kill(pid: u32) {
    if let Some(identity) = identity_of(ProcId(pid)) {
        signal_by_identity(&identity, Signal::Kill);
    }
}

/// End everything an account started, a case that failed included.
impl Drop for World {
    fn drop(&mut self) {
        self.want(Wish::Uninstall);
        let status = self.machine.read_status().ok().flatten();
        let status = status.unwrap_or_default();
        self.end_guard();
        let pulses = status.running.iter().map(|pulse| &pulse.process);
        for process in status.worker.iter().chain(pulses) {
            kill(process.pid);
        }
        let session = self.home.join("one").join("session");
        if let Ok(Ok(pid)) = std::fs::read_to_string(session).map(|pid| pid.parse()) {
            kill(pid);
        }
    }
}

#[test]
fn a_first_install_runs_the_releases_daemon_lists_the_project_and_a_second_run_changes_nothing() {
    let _turn = turn();
    let world = World::new("first");
    let release = world.release(&build("a"), Some(&at(1)));
    assert_eq!(world.ensure(&release), Ok(Outcome::Installed));
    world.assert_runs(&build("a"));
    assert_eq!(world.machine.read_entries().0.len(), 1);

    let record = world.record();
    world.os.borrow_mut().calls.clear();
    assert_eq!(world.ensure(&release), Ok(Outcome::Unchanged));
    assert_eq!(world.record(), record);
    let calls = world.os.borrow().calls.clone();
    assert!(
        calls
            .iter()
            .all(|c| c.contains("is-enabled") || c.contains("/Query")),
        "{calls:?}"
    );

    // A project with no job to run has no entry; the daemon stays.
    world.jobs.set(false);
    assert_eq!(world.ensure(&release), Ok(Outcome::NoJobs));
    assert!(world.machine.read_entries().0.is_empty());
    world.assert_runs(&build("a"));
}

#[test]
fn a_guard_that_does_not_run_is_started_again() {
    let _turn = turn();
    let world = World::new("dead-guard");
    let release = world.release(&build("a"), Some(&at(1)));
    assert_eq!(world.ensure(&release), Ok(Outcome::Installed));
    world.end_guard();
    assert!(!held(&world.machine, "fgosd-guard"));
    assert_eq!(world.ensure(&release), Ok(Outcome::Unchanged));
    assert!(held(&world.machine, "fgosd-guard"));
}

#[test]
fn a_shell_without_a_service_manager_installs_nothing_but_replaces_a_running_daemon() {
    let _turn = turn();
    let world = World::new("no-manager");
    let old = world.release(&build("a"), Some(&at(1)));
    world.os.borrow_mut().absent = true;
    let why = world.ensure(&old).unwrap_err();
    assert!(why.contains("service manager does not answer"), "{why}");
    world.assert_nothing_installed();
    assert!(world.machine.read_entries().0.is_empty());

    world.os.borrow_mut().absent = false;
    assert_eq!(world.ensure(&old), Ok(Outcome::Installed));
    world.os.borrow_mut().absent = true;
    let new = world.release(&build("b"), Some(&at(2)));
    assert_eq!(world.upgrade(&new), Ok(Outcome::Replaced));
    world.assert_runs(&build("b"));
}

#[test]
fn only_a_strictly_newer_release_replaces_and_the_replaced_binary_is_kept() {
    let _turn = turn();
    let world = World::new("newer");
    let (first, second) = (build("a"), build("b"));
    let installed = world.release(&first, Some(&at(2)));
    assert_eq!(world.ensure(&installed), Ok(Outcome::Installed));
    for other in [Some(at(1)), Some(at(2)), None] {
        let release = world.release(&second, other.as_deref());
        assert_eq!(world.ensure(&release), Ok(Outcome::Unchanged), "{other:?}");
    }
    // The same bytes from a newer commit only move the recorded time.
    let same = world.release(&first, Some(&at(3)));
    assert_eq!(world.ensure(&same), Ok(Outcome::Unchanged));
    assert_eq!(world.record().unwrap().source_time, Some(at(3)));
    assert!(world.handed.borrow().is_empty());

    let newer = world.release(&second, Some(&at(4)));
    assert_eq!(world.upgrade(&newer), Ok(Outcome::Replaced));
    world.assert_runs(&second);
    assert_eq!(std::fs::read(previous_of(&world.binary())).unwrap(), first);
    assert_eq!(world.record().unwrap().source_time, Some(at(4)));
}

#[test]
fn a_release_that_says_no_time_installs_only_where_nothing_is() {
    let _turn = turn();
    let world = World::new("untimed");
    let untimed = world.release(&build("a"), None);
    assert_eq!(world.ensure(&untimed), Ok(Outcome::Installed));
    let other = world.release(&build("b"), None);
    assert_eq!(world.ensure(&other), Ok(Outcome::Unchanged));
}

#[test]
fn while_the_owner_has_stopped_it_the_new_guard_takes_over_and_no_worker_runs() {
    let _turn = turn();
    let world = World::new("stopped");
    world.install(&build("a"));
    let wanted = world.want(Wish::Stop);
    let new = world.release(&build("b"), Some(&at(2)));
    assert_eq!(world.upgrade(&new), Ok(Outcome::Replaced));
    let guard = world.machine.read_guard().unwrap().unwrap();
    assert_eq!(guard.digest, sha256(&build("b")));
    std::thread::sleep(Duration::from_secs(1));
    assert!(!held(&world.machine, "fgosd"));
    assert_eq!(world.machine.read_wanted().0, wanted);
}

#[test]
fn a_session_of_a_pulse_lives_through_a_replace() {
    let _turn = turn();
    let world = World::new("session");
    let project = world.project("one");
    let release = "c".repeat(64);
    let name = if cfg!(windows) {
        format!("sha256-{release}")
    } else {
        format!("sha256:{release}")
    };
    let host = world.home.join("state/releases").join(name).join("bin");
    std::fs::create_dir_all(&host).unwrap();
    install_script(&host.join(format!("fgos{EXE}")), &built().1);
    std::fs::create_dir_all(project.join(".fgos/installation")).unwrap();
    let activation =
        serde_json::json!({ "status": "ready", "artifactDigest": format!("sha256:{release}") });
    std::fs::write(
        project.join(".fgos/installation/activation.json"),
        activation.to_string(),
    )
    .unwrap();
    std::fs::write(project.join("start-session"), "").unwrap();

    world.install(&build("a"));
    let start = Instant::now();
    let session: u32 = loop {
        let written = std::fs::read_to_string(project.join("session")).ok();
        if let Some(pid) = written.and_then(|pid| pid.parse().ok()) {
            break pid;
        }
        assert!(start.elapsed() < PATIENCE, "no session");
        std::thread::sleep(Duration::from_millis(100));
    };
    let new = world.release(&build("b"), Some(&at(2)));
    assert_eq!(world.upgrade(&new), Ok(Outcome::Replaced));
    world.assert_runs(&build("b"));
    assert!(
        identity_of(ProcId(session)).is_some(),
        "the session was ended"
    );
}

#[test]
fn a_new_binary_that_will_not_start_changes_nothing_and_is_not_tried_again() {
    let _turn = turn();
    let world = World::new("no-start");
    world.install(&build("a"));
    let broken = world.release(b"not a program", Some(&at(2)));
    let why = world.upgrade(&broken).unwrap_err();
    assert!(why.contains("does not run"), "{why}");
    world.assert_runs(&build("a"));
    assert_eq!(world.record().unwrap().rejected, [sha256(b"not a program")]);
    assert_eq!(world.ensure(&broken), Ok(Outcome::Unchanged));
}

/// Says it is `fgosd` and ends at once in every other role.
#[cfg(unix)]
const DIES: &[u8] =
    b"#!/bin/sh\n[ \"$1\" = --version ] && echo '{\"name\":\"fgosd\"}' && exit 0\nexit 1\n";

#[cfg(unix)]
#[test]
fn a_new_binary_that_dies_is_put_back_named_and_rejected() {
    let _turn = turn();
    let world = World::new("dies");
    world.install(&build("a"));
    world.up_within.set(Duration::from_secs(12));
    let dies = world.release(DIES, Some(&at(2)));
    let why = world.upgrade(&dies).unwrap_err();
    assert!(why.contains(&at(1)) && why.contains(&at(2)), "{why}");
    world.assert_runs(&build("a"));
    let record = world.record().unwrap();
    assert_eq!(record.source_time, Some(at(1)));
    assert_eq!(record.rejected, [sha256(DIES)]);
}

#[cfg(unix)]
#[test]
fn a_first_install_that_does_not_come_up_is_taken_back() {
    let _turn = turn();
    let world = World::new("first-fails");
    world.up_within.set(Duration::from_secs(5));
    let dies = world.release(DIES, Some(&at(1)));
    let why = world.ensure(&dies).unwrap_err();
    assert!(why.contains("did not come up"), "{why}");
    world.assert_nothing_installed();
}

#[test]
fn where_neither_binary_comes_up_the_newer_one_stays_and_nothing_is_rejected() {
    let _turn = turn();
    let world = World::new("machine-fault");
    world.install(&build("a"));
    // No guard runs and no service manager starts one.
    world.end_guard();
    let status = world.machine.read_status().unwrap().unwrap();
    kill(status.worker.unwrap().pid);
    world.os.borrow_mut().absent = true;
    world.up_within.set(Duration::from_secs(3));
    let new = world.release(&build("b"), Some(&at(2)));
    let why = world.upgrade(&new).unwrap_err();
    assert!(why.contains("machine is at fault"), "{why}");
    let record = world.record().unwrap();
    assert_eq!((record.digest, record.good), (sha256(&build("b")), false));
    assert!(record.rejected.is_empty());
    assert_eq!(std::fs::read(world.binary()).unwrap(), build("b"));

    // The next call settles it once the machine is well again.
    world.os.borrow_mut().absent = false;
    world.up_within.set(Duration::from_secs(20));
    assert_eq!(world.ensure(&new), Ok(Outcome::Unchanged));
    world.assert_runs(&build("b"));
}

#[test]
fn two_projects_that_ask_for_one_newer_release_replace_it_once() {
    let _turn = turn();
    let world = World::new("two");
    world.install(&build("a"));
    let new = world.release(&build("b"), Some(&at(2)));
    let (one, two) = (world.project("one"), world.project("two"));
    for project in [&one, &two] {
        let asked = world.with(|env| env.ensure(project, &new));
        assert_eq!(asked, Ok(Outcome::Replacing));
    }
    assert_eq!(world.with(|env| env.replace(&new)), Ok(Outcome::Replaced));
    assert_eq!(world.with(|env| env.replace(&new)), Ok(Outcome::Unchanged));
    world.assert_runs(&build("b"));
    assert_eq!(world.machine.read_entries().0.len(), 2);
    let kept = std::fs::read(previous_of(&world.binary())).unwrap();
    assert_eq!(kept, build("a"));
}

#[test]
fn a_first_install_that_dies_after_any_step_is_finished_by_the_next_call() {
    let _turn = turn();
    for step in [
        Step::Recorded,
        Step::Placed,
        Step::ProjectWritten,
        Step::Started,
    ] {
        let world = World::new("first-killed");
        let release = world.release(&build("a"), Some(&at(1)));
        world.die_after.set(Some(step));
        assert!(catch_unwind(AssertUnwindSafe(|| world.ensure(&release))).is_err());
        let again = world.ensure(&release);
        assert!(
            matches!(again, Ok(Outcome::Installed | Outcome::Unchanged)),
            "{step:?}: {again:?}"
        );
        world.assert_runs(&build("a"));
        assert_eq!(world.machine.read_entries().0.len(), 1, "{step:?}");
    }
}

#[test]
fn a_replace_that_dies_after_any_step_is_finished_by_the_next_call_and_keeps_a_proved_binary() {
    let _turn = turn();
    for step in [Step::HandedOver, Step::Kept, Step::Recorded, Step::Placed] {
        let world = World::new("replace-killed");
        let (first, second) = (build("a"), build("b"));
        world.install(&first);
        let new = world.release(&second, Some(&at(2)));
        world.die_after.set(Some(step));
        let died = catch_unwind(AssertUnwindSafe(|| world.upgrade(&new)));
        assert!(died.is_err(), "{step:?}");
        match world.ensure(&new) {
            // The swap had not happened: it is asked for again.
            Ok(Outcome::Replacing) => {
                assert_eq!(world.with(|env| env.replace(&new)), Ok(Outcome::Replaced))
            }
            again => assert_eq!(again, Ok(Outcome::Unchanged), "{step:?}"),
        }
        world.assert_runs(&second);
        let kept = std::fs::read(previous_of(&world.binary())).unwrap();
        assert_eq!(kept, first, "{step:?}");
    }
}
