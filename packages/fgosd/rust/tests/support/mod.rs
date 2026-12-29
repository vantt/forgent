//! One temporary account for the real binary: its home, its installed `fgosd`, a release store of stand-ins and
//! projects activated on them. Every process is started with `--home`, so none reads the real account's files.
#![allow(dead_code)] // each test binary uses its own part

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use fgos_fgosd::files::{previous_of, Machine, ProjectEntry, Status, Wanted, Wish};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts::{identity_of, ProcTuple};
use fgos_process::test_support::Scratch;
use fgos_process::ProcId;

pub const FGOSD: &str = env!("CARGO_BIN_EXE_fgosd");
pub const STAND_IN: &str = env!("CARGO_BIN_EXE_fixture-fgosd-stand-in");

pub fn wait_for<T>(what: &str, within: Duration, mut look: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < within, "{what}: not within {within:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Put an executable at `to`, replacing what is there the way an install door does: a new file, then a rename.
pub fn put(from: &Path, to: &Path) {
    let staged = to.with_extension("staged");
    #[cfg(unix)]
    fgos_process::test_support::install_executable(from, &staged);
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(from, &staged).unwrap();
    }
    // Windows refuses to rename over an executable that runs; it lets it be renamed away.
    #[cfg(windows)]
    if to.exists() {
        let since = std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos();
        std::fs::rename(to, to.with_extension(format!("old-{since}"))).unwrap();
    }
    std::fs::rename(staged, to).unwrap();
}

pub fn alive(pid: u32) -> Option<ProcTuple> {
    identity_of(ProcId(pid))
}

pub fn kill(pid: u32) {
    if let Some(identity) = alive(pid) {
        signal_by_identity(&identity, Signal::Kill);
    }
}

/// One line of a project's `pulses` file.
pub struct Sent {
    pub at_ms: u128,
    pub release: String,
}

pub struct Account {
    pub home: Scratch,
    pub machine: Machine,
    pub binary: PathBuf,
    guards: Vec<Child>,
}

impl Account {
    pub fn new(name: &str) -> Self {
        let home = Scratch::new(&format!("fgosd-{name}-"));
        let machine = Machine::of_home(&home);
        let binary = home.join("bin").join(Path::new(FGOSD).file_name().unwrap());
        put(Path::new(FGOSD), &binary);
        for tool in ["node", "claude", "herdr"] {
            let tool = format!("{tool}{}", std::env::consts::EXE_SUFFIX);
            put(Path::new(STAND_IN), &home.join("tools").join(tool));
        }
        Self {
            home,
            machine,
            binary,
            guards: Vec::new(),
        }
    }

    /// Stage a stand-in release named by 64 times `digit`, and answer its directory name.
    pub fn release(&self, digit: char) -> String {
        let hex: String = std::iter::repeat_n(digit, 64).collect();
        let name = if cfg!(windows) {
            format!("sha256-{hex}")
        } else {
            format!("sha256:{hex}")
        };
        let host = format!("fgos{}", std::env::consts::EXE_SUFFIX);
        let bin = self.releases().join(&name).join("bin");
        put(Path::new(STAND_IN), &bin.join(host));
        name
    }

    fn releases(&self) -> PathBuf {
        self.home.join("state").join("releases")
    }

    /// Point the project's activation record at the release of `digit`.
    pub fn activate(&self, project: &str, digit: char) {
        let record = self.home.join(project).join(".fgos").join("installation");
        std::fs::create_dir_all(&record).unwrap();
        let digest: String = std::iter::repeat_n(digit, 64).collect();
        let value =
            serde_json::json!({ "status": "ready", "artifactDigest": format!("sha256:{digest}") });
        std::fs::write(record.join("next"), value.to_string()).unwrap();
        std::fs::rename(record.join("next"), record.join("activation.json")).unwrap();
    }

    /// List the project for `fgosd`; answers its directory.
    pub fn enter(&self, project: &str) -> PathBuf {
        let directory = self.home.join(project);
        let text = |path: PathBuf| path.to_str().unwrap().to_owned();
        let env = [
            ("FGOS_STATE_HOME".to_owned(), text(self.home.join("state"))),
            ("PATH".to_owned(), text(self.home.join("tools"))),
            ("FGOSD_TEST_ENTRY".to_owned(), project.to_owned()),
        ];
        self.machine
            .write_entry(&ProjectEntry {
                stem: project.to_owned(),
                directory: directory.clone(),
                env: env.into(),
            })
            .unwrap();
        directory
    }

    /// A project on the release of `digit`, listed.
    pub fn project(&self, project: &str, digit: char) -> PathBuf {
        self.release(digit);
        self.activate(project, digit);
        self.enter(project)
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.binary);
        command
            .args(args)
            .arg("--home")
            .arg(&*self.home)
            .env_clear()
            .env("HOME", &*self.home)
            .env("FGOSD_TEST_INHERITED", "yes")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        command.envs(std::env::var_os("SystemRoot").map(|root| ("SystemRoot", root)));
        command
    }

    /// Start the guard, as the OS entry does; answers its pid.
    pub fn start_guard(&mut self) -> u32 {
        let child = self.command(&["guard"]).spawn().unwrap();
        let pid = child.id();
        self.guards.push(child);
        pid
    }

    /// Kill the guard with that pid and reap it.
    pub fn kill_guard(&mut self, pid: u32) {
        let guard = self.guards.iter_mut().find(|g| g.id() == pid).unwrap();
        guard.kill().unwrap();
        guard.wait().unwrap();
    }

    pub fn guard_runs(&mut self, pid: u32) -> bool {
        let guard = self.guards.iter_mut().find(|g| g.id() == pid).unwrap();
        guard.try_wait().unwrap().is_none()
    }

    pub fn status(&self) -> Option<Status> {
        self.machine.read_status().ok().flatten()
    }

    /// The pid of a live worker that has finished a turn and is not `other_than`.
    pub fn worker(&self, other_than: u32) -> u32 {
        wait_for("a worker", Duration::from_secs(10), || {
            let pid = self.status()?.worker?.pid;
            (pid != other_than && alive(pid).is_some()).then_some(pid)
        })
    }

    pub fn want(&self, wish: Wish) {
        let wanted = Wanted {
            wish,
            restart_id: None,
        };
        self.machine.write_wanted(&wanted).unwrap();
    }

    pub fn previous(&self) -> PathBuf {
        previous_of(&self.binary)
    }

    pub fn sent(&self, project: &str) -> Vec<Sent> {
        std::fs::read_to_string(self.home.join(project).join("pulses"))
            .unwrap_or_default()
            .lines()
            .map(|line| {
                let mut words = line.split(' ');
                let at_ms = words.next().unwrap().parse().unwrap();
                let release = words.nth(1).unwrap().to_owned();
                Sent { at_ms, release }
            })
            .collect()
    }

    pub fn note(&self, project: &str) -> Option<String> {
        self.status()?.projects.get(project)?.note.clone()
    }
}

/// End everything this account started, a test that failed included.
impl Drop for Account {
    fn drop(&mut self) {
        self.want(Wish::Uninstall);
        let status = self.status().unwrap_or_default();
        for guard in &mut self.guards {
            let _ = guard.kill();
            let _ = guard.wait();
        }
        for part in status
            .parts
            .values()
            .filter_map(|part| part.process.as_ref())
        {
            kill(part.pid);
        }
        if let Some(worker) = status.worker {
            kill(worker.pid);
        }
        for pulse in status.running {
            kill(pulse.process.pid);
        }
        for project in std::fs::read_dir(&*self.home)
            .into_iter()
            .flatten()
            .flatten()
        {
            if let Ok(pid) = std::fs::read_to_string(project.path().join("session")) {
                if let Ok(pid) = pid.parse() {
                    kill(pid);
                }
            }
        }
    }
}
