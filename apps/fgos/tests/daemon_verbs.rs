//! `fgos daemon` over its two boundaries: the install door it calls, against a temporary account with a fake
//! service manager, and the binary's wiring under a temporary `HOME`, where nothing of the account is looked at.
//! Installing, replacing and the wishes against a real `fgosd` are owned by
//! `packages/distribution/rust/tests/daemon_install.rs`.
#![cfg(unix)]

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use fgos_distribution::daemon_entry::{render_systemd, EntryEnv, WindowsFacts};
use fgos_distribution::daemon_install::InstallEnv;
use fgos_distribution::timer::Host;
use fgos_process::test_support::Scratch;

/// An account in a temporary folder.
struct World {
    home: Scratch,
    calls: RefCell<Vec<String>>,
}

impl World {
    fn new(name: &str) -> Self {
        Self {
            home: Scratch::new(&format!("fgos-daemon-verbs-{name}-")),
            calls: RefCell::default(),
        }
    }

    fn dir(&self) -> PathBuf {
        self.home.join(".local/state/fgos/fgosd")
    }

    fn put(&self, file: PathBuf, text: &str) {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn with<T>(&self, body: impl FnOnce(&InstallEnv) -> T) -> T {
        let call = |program: &str, args: &[String]| {
            self.calls
                .borrow_mut()
                .push(format!("{program} {}", args.join(" ")));
            Ok(String::new())
        };
        let jobs = |_: &Path| Ok(true);
        let detach = |_: &[OsString]| Ok(0);
        let env = InstallEnv {
            entry: EntryEnv {
                host: Host {
                    platform: "linux".into(),
                    home: self.home.to_path_buf(),
                    uid: 501,
                    xdg_config_home: Some(self.home.join("cfg").to_string_lossy().into_owned()),
                    state_root: self.home.join(".local/state/fgos"),
                    tool_dirs: Vec::new(),
                    herdr_env: Vec::new(),
                    scratch_roots: Vec::new(),
                },
                account_home: Some(self.home.to_path_buf()),
                windows: WindowsFacts::default(),
                call: &call,
            },
            install_dir: self.home.join("bin"),
            store_root: self.home.join("store"),
            jobs_enabled: &jobs,
            replacer: Vec::new(),
            mover: Vec::new(),
            detach: &detach,
            move_within: Duration::ZERO,
            up_within: Duration::ZERO,
            back_within: Duration::ZERO,
            step: &|_| {},
        };
        body(&env)
    }
}

#[test]
fn a_free_lock_reads_not_running_whatever_the_status_file_says() {
    let world = World::new("status");
    let me = fgos_process::facts::self_identity().unwrap();
    let status = serde_json::json!({
        "v": 1,
        "at": "2026-01-01T00:00:00.000Z",
        "bootId": fgos_process::facts::boot_id(),
        "worker": { "pid": me.pid.0, "startTime": me.start_time },
        "version": "0.1.0",
        "digest": "sha256:1",
        "startedAt": "2026-01-01T00:00:00.000Z",
        "turns": 9,
        "projects": {},
        "running": [],
        "problems": [],
    });
    world.put(world.dir().join("status.json"), &status.to_string());
    let look = world.with(|env| env.look()).unwrap();
    assert_eq!(look.running, Some(false));
    assert_eq!(look.status, None);
}

#[test]
fn an_uninstall_removes_the_os_entry_and_the_daemons_files_and_no_project_data() {
    let world = World::new("uninstall");
    let binary = world.home.join("bin/fgosd");
    let unit = world.home.join("cfg/systemd/user/fgosd.service");
    world.put(binary.clone(), "fgosd");
    world.put(
        unit.clone(),
        &render_systemd(&binary.to_string_lossy()).unwrap(),
    );
    let project = world.home.join("project");
    world.put(project.join(".fgos/config.yaml"), "kept\n");
    world.with(|env| env.entry.write_project(&project)).unwrap();

    let done = world.with(|env| env.uninstall()).unwrap();
    assert!(done.removed);
    assert_eq!(done.projects, std::slice::from_ref(&project));
    assert!(!unit.exists() && !binary.exists() && !world.dir().exists());
    assert_eq!(
        std::fs::read_to_string(project.join(".fgos/config.yaml")).unwrap(),
        "kept\n"
    );
    let calls = world.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c == "systemctl --user disable --now fgosd.service"),
        "{calls:?}"
    );
}

/// One `fgos daemon` call under a temporary `HOME`, which is not the account's own.
fn fgos(home: &Path, args: &[&str]) -> (i32, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgos"));
    command
        .arg("daemon")
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("FGOS_STATE_HOME", home.join("state"))
        .env_remove("XDG_CONFIG_HOME");
    let out = command.output().unwrap();
    let said = [out.stdout, out.stderr].concat();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&said).into_owned(),
    )
}

#[test]
fn under_a_home_that_is_not_the_accounts_own_no_verb_looks_or_writes() {
    let home = Scratch::new("fgos-daemon-verbs-cli-");
    let (code, said) = fgos(&home, &["status", "--json"]);
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("not looked at") && said.contains("not the account's own home"),
        "{said}"
    );
    let (code, said) = fgos(&home, &["uninstall", "--json"]);
    assert_eq!(code, 0, "{said}");
    for verb in ["start", "stop", "restart"] {
        let (code, said) = fgos(&home, &[verb]);
        assert_ne!(code, 0, "{verb}: {said}");
        assert!(
            said.contains("not the account's own home"),
            "{verb}: {said}"
        );
    }
    assert!(!home.join(".local").exists() && !home.join(".config").exists());
    let (code, said) = fgos(&home, &["revive"]);
    assert_ne!(code, 0);
    assert!(said.contains("revive"), "{said}");
}
