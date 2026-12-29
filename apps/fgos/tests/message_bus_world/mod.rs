//! Two of the owner's machines on one host, for the end-to-end proofs of the message bus: each has its own home,
//! state root and clone of one project on a local bare origin, a real `fgos` installed as the project's active
//! release, a stand-in `tailscale` that answers loopback, and a real bus process (this test binary again, through
//! the program's library).
//!
//! The sending side of `fgos` finds the bus under the account's own home, which the account database names, not
//! `HOME`. Every process of a machine therefore loads a small shim (built here with `cc`) that answers that one
//! lookup with the machine's temporary home, so nothing of the real account is read or written. No product code has
//! a switch for this. [`bus_child_body`] checks the shim holds before a bus starts.
// Three test binaries load this module and each uses a part of it.
#![allow(dead_code)]

#[path = "../support/store_fixture.rs"]
pub mod store_fixture;

use fgos_fgosd::files::{Machine as Account, ProjectEntry};
use fgos_git::{GitDriver, ResolveRepo};
use fgos_identity::{pins, signing};
use fgos_message_bus_program::{run, Args};
use fgos_process::test_support::{record_owner, remove_dead_dirs};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, UdpSocket};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CHILD: &str = "MBUS_E2E_CHILD";
const PUBLISH: &str = "MBUS_E2E_PUBLISH";
const ACCOUNT_HOME: &str = "MBUS_ACCOUNT_HOME";
pub const PROJECT_ID: &str = "0123456789abcdef0123456789abcdef";
/// How long the world of a failed or killed test run stays for a look; a later run removes it.
const KEEP_DEAD_WORLD: Duration = Duration::from_secs(24 * 60 * 60);

const SHIM: &str = r#"
#define _GNU_SOURCE
#include <errno.h>
#include <pwd.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

/* The account database of a test process: its home is the one the test names. */
int getpwuid_r(uid_t uid, struct passwd *pw, char *buf, size_t len, struct passwd **result) {
    const char *home = getenv("MBUS_ACCOUNT_HOME");
    *result = NULL;
    if (home == NULL) return ENOENT;
    size_t need = strlen(home) + 1;
    if (len < need + 2) return ERANGE;
    memcpy(buf, home, need);
    buf[need] = 'u';
    buf[need + 1] = 0;
    memset(pw, 0, sizeof *pw);
    pw->pw_uid = uid;
    pw->pw_gid = getgid();
    pw->pw_dir = buf;
    pw->pw_name = buf + need;
    pw->pw_passwd = buf + need + 1;
    pw->pw_gecos = buf + need + 1;
    pw->pw_shell = "/bin/sh";
    *result = pw;
    return 0;
}
"#;

fn shim() -> &'static Path {
    static SHIM_FILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    SHIM_FILE.get_or_init(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let source = dir.join(format!("account-home-{}.c", std::process::id()));
        let library = source.with_extension("so");
        fs::write(&source, SHIM).unwrap();
        let built = Command::new("cc")
            .args(["-shared", "-fPIC", "-o"])
            .arg(&library)
            .arg(&source)
            .status()
            .expect("a C compiler");
        assert!(built.success());
        library
    })
}

/// The body of the `bus_child` test: a bus process of one machine. Does nothing when not asked for.
pub fn bus_child_body() {
    let Some(root) = std::env::var_os(CHILD).map(PathBuf::from) else {
        return;
    };
    assert_eq!(
        fgos_process::facts::account_home(),
        Some(root.join("home")),
        "the shim must hide the real account before anything runs"
    );
    let code = run(Args {
        home: root.join("home"),
        state_root: state_of(&root),
        publish: std::env::var(PUBLISH).ok().map(|at| at.parse().unwrap()),
    });
    std::process::exit(i32::from(code));
}

fn state_of(root: &Path) -> PathBuf {
    root.join("home/.local/state/fgos")
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

pub fn eventually<T>(what: &str, within: Duration, mut found: impl FnMut() -> Option<T>) -> T {
    let until = Instant::now() + within;
    loop {
        if let Some(value) = found() {
            return value;
        }
        assert!(Instant::now() < until, "waited too long for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn script(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fgos_process::test_support::install_script(path, text.as_bytes());
}

/// The release the project has active: a launcher that records each delivery and can be told to act as an older or
/// a stuck release, in front of the real `fgos` built by this test run.
fn install_release(root: &Path, release: &Path) {
    use sha2::{Digest, Sha256};
    let digest = |bytes: &[u8]| format!("sha256:{:x}", Sha256::digest(bytes));
    fs::create_dir_all(release.join("bin")).unwrap();
    // A link, never a copy: the temporary directory is often another file system, and a debug `fgos` is hundreds of
    // megabytes, which a world kept after a failed or killed test would hold on to.
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_fgos"), release.join("bin/fgos-real")).unwrap();
    let launcher = r#"#!/bin/sh
dir='@ROOT@'
real="$(dirname "$0")/fgos-real"
[ "$1 $2 $3" = "internal message-bus deliver" ] || exec "$real" "$@"
channel=$5
project=$7
echo "$(date +%s%3N) $channel start" >>"$dir/delivered.log"
case "$(cat "$dir/release-mode" 2>/dev/null)" in
  no-door) exec "$real" internal message-bus-not-here ;;
  unknown-channel) exec "$real" internal message-bus deliver --channel not-a-channel --dir "$project" ;;
  hold-answers)
    out=$("$real" "$@")
    : >"$dir/held"
    while [ "$(cat "$dir/release-mode" 2>/dev/null)" = hold-answers ]; do sleep 0.05; done
    printf '%s\n' "$out" ;;
  *)
    { "$real" "$@"; echo $? >"$dir/status.$$"; } | while IFS= read -r line; do
      echo "$(date +%s%3N) $channel $line" >>"$dir/delivered.log"
      printf '%s\n' "$line"
    done
    status=$(cat "$dir/status.$$")
    rm -f "$dir/status.$$"
    exit "$status" ;;
esac
"#
    .replace("@ROOT@", &root.to_string_lossy());
    script(&release.join("bin/fgos"), &launcher);
    let mut manifest = json!({
        "schemaVersion": 2,
        "entries": { "fgos": "target/debug/fgos" },
        "components": { "payload": { "root": ".", "digest": digest(b"[]") } },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": [],
    });
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] = json!(digest(canonical.as_bytes()));
    fs::write(release.join("manifest.json"), manifest.to_string()).unwrap();
}

/// The owner's two machines and the origin they share.
pub struct World {
    root: PathBuf,
    pub a: Host,
    pub b: Host,
}

impl World {
    /// Both machines: initialised clones of one project, pinned and confirmed both ways, mail between machines on.
    /// `b_config` is merged into the second machine's project configuration. No bus runs yet.
    pub fn new(tag: &str, b_config: Value) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        remove_dead_dirs(&std::env::temp_dir(), "mb-", KEEP_DEAD_WORLD);
        let root = std::env::temp_dir().join(format!(
            "mb-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        record_owner(&root);
        let origin = root.join("origin.git");
        git(&root, &["init", "--bare", "-q", "-b", "main", "origin.git"]);
        let a = Host::new(&root.join("a"), "alpha", &origin, true);
        let b = Host::new(&root.join("b"), "beta", &origin, false);
        for (one, other) in [(&a, &b), (&b, &a)] {
            let key = signing::own_public_key(&other.state()).unwrap();
            let print = signing::key_fingerprint(&other.state()).unwrap().unwrap();
            let pin = pins::Pin::new(&other.machine, &key, &print, "2026-01-01T00:00:00Z");
            pins::record(&one.state(), &pin).unwrap();
            pins::confirm(&one.state(), &other.machine, &print).unwrap();
        }
        a.configure(json!({ "mailbox": { "crossMachine": { "enabled": true } } }));
        let mut config = json!({ "mailbox": { "crossMachine": { "enabled": true } } });
        for (key, value) in b_config.as_object().into_iter().flatten() {
            config[key] = value.clone();
        }
        b.configure(config);
        Self { root, a, b }
    }

    /// Starts both buses and lets each learn the other's bridge record the way the product does: presence
    /// heartbeats publish it in the project's events. Returns when both links are up.
    pub fn connect(&mut self) {
        self.a.start();
        self.b.start();
        self.exchange_records();
        self.a.wait_link(&self.b.machine, true);
        self.b.wait_link(&self.a.machine, true);
        self.a.accepting();
        self.b.accepting();
    }

    /// Where the machines and their origin live; a further machine goes beside them.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Waits until both buses have said where they are reached.
    pub fn exchange_endpoints(&self) {
        for host in [&self.a, &self.b] {
            eventually("an endpoint", Duration::from_secs(20), || {
                host.state()
                    .join("message-bus/endpoint.json")
                    .is_file()
                    .then_some(())
            });
        }
    }

    pub fn exchange_records(&self) {
        self.exchange_endpoints();
        self.a.ok(&["presence", "heartbeat"]);
        self.b.ok(&["presence", "heartbeat"]);
        self.a.ok(&["store", "sync"]);
        self.a.ok(&["presence", "heartbeat"]);
    }
}

impl Drop for World {
    fn drop(&mut self) {
        // Releases anything a gate still holds before the processes are ended.
        let _ = fs::remove_file(self.a.root.join("release-mode"));
        let _ = fs::remove_file(self.b.root.join("release-mode"));
        self.a.stop_everything();
        self.b.stop_everything();
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.root);
        } else {
            eprintln!("kept for a look: {}", self.root.display());
        }
    }
}

/// A checkout [`Host::add_checkout`] makes.
pub struct Checkout<'a> {
    pub name: &'a str,
    pub stem: &'a str,
    pub origin: &'a Path,
    pub project_id: &'a str,
    /// The clone that pushes the first commit of its origin.
    pub first: bool,
    /// What tells its first event from another clone's.
    pub event: &'a str,
}

/// One machine of a [`World`].
pub struct Host {
    pub root: PathBuf,
    pub machine: String,
    release: PathBuf,
    /// The message-bus program of an installed release, run instead of this build's library.
    bus_program: Option<PathBuf>,
    bus: Option<Child>,
    publish: Option<SocketAddr>,
    heads: Vec<Child>,
}

impl Host {
    /// A machine with a clone of the project at `<root>/main`.
    pub fn new(root: &Path, name: &str, origin: &Path, first: bool) -> Self {
        let state = state_of(root);
        fs::create_dir_all(&state).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
        fs::create_dir_all(root.join("home/.claude/sessions")).unwrap();
        let (_, machine) = fgos_identity::machine::mint(&state, name).unwrap();
        signing::mint_key(&state).unwrap();

        let digest = "a".repeat(64);
        let release = state.join(format!("releases/sha256-{digest}"));
        install_release(root, &release);
        // The link stays on loopback: this `tailscale` names no other address.
        let status = json!({
            "BackendState": "Running",
            "Self": { "UserID": 1, "TailscaleIPs": ["127.0.0.1"] },
            "Peer": { "other": { "UserID": 1, "TailscaleIPs": ["127.0.0.1"] } },
        });
        script(
            &root.join("bin/tailscale"),
            &format!("#!/bin/sh\ncat <<'EOF'\n{status}\nEOF\n"),
        );
        let host = Self {
            root: root.to_owned(),
            machine,
            release,
            bus_program: None,
            bus: None,
            publish: None,
            heads: Vec::new(),
        };
        host.add_checkout(Checkout {
            name: "main",
            stem: "demo",
            origin,
            project_id: PROJECT_ID,
            first,
            event: name,
        });
        host
    }

    /// Another checkout on this machine, listed for its bus: a clone of a second project, or a second clone.
    pub fn add_checkout(&self, checkout: Checkout<'_>) -> PathBuf {
        let Checkout {
            name,
            stem,
            origin,
            project_id,
            first,
            event,
        } = checkout;
        let root = &self.root;
        let state = state_of(root);
        let main = root.join(name);
        git(root, &["init", "-q", "-b", "main", name]);
        git(
            &main,
            &["remote", "add", "origin", origin.to_str().unwrap()],
        );
        git(&main, &["config", "user.name", "t"]);
        git(&main, &["config", "user.email", "t@example.invalid"]);
        fs::write(main.join(".git/info/exclude"), ".fgos/\n").unwrap();
        if first {
            fs::write(main.join("README.md"), "demo\n").unwrap();
            git(&main, &["add", "README.md"]);
            git(&main, &["commit", "-q", "-m", "init"]);
            git(&main, &["push", "-q", "-u", "origin", "main"]);
        } else {
            git(&main, &["fetch", "-q", "origin"]);
            git(&main, &["reset", "-q", "--hard", "origin/main"]);
            git(&main, &["branch", "-q", "--set-upstream-to=origin/main"]);
        }
        git(&main, &["remote", "set-head", "origin", "main"]);
        fs::set_permissions(&main, fs::Permissions::from_mode(0o700)).unwrap();
        let fgos = main.join(".fgos");
        fs::create_dir_all(fgos.join("locks/activation.lock")).unwrap();
        fs::write(
            fgos.join("locks/activation.lock/TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        fs::write(fgos.join("events"), "fence\n").unwrap();
        fs::write(
            fgos.join("project.json"),
            format!(r#"{{"v":1,"projectId":"{project_id}","handle":"{stem}","createdAt":"2026-10-24T00:00:00.000Z"}}"#),
        )
        .unwrap();
        let (driver, repo, layout) = store(&state, &main);
        fs::create_dir_all(layout.root.join("locks")).unwrap();
        for dir in [layout.common_dir.join("fgos"), layout.root.join("locks")] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
        }
        fgos_git::RepositoryConfig::ensure_fetch_mapping(
            &driver,
            &repo,
            "origin",
            &fgos_git::publication_fetch_mappings("origin").unwrap(),
            "test-mapping-setup",
        )
        .unwrap();

        // The clone's store, made before any release claims it: the activated program here is a shell launcher,
        // so the real binary behind it may use a store but not make one.
        store_fixture::append(
            &state,
            &main,
            "project",
            "fixture",
            vec![("work.add", json!({ "id": format!("p-{event}") }))],
        );
        let digest = "a".repeat(64);
        fs::create_dir_all(fgos.join("installation")).unwrap();
        fs::write(
            fgos.join("installation/activation.json"),
            json!({ "status": "ready", "artifactDigest": format!("sha256:{digest}") }).to_string(),
        )
        .unwrap();
        Account::of_home(&root.join("home"))
            .write_entry(&ProjectEntry {
                stem: stem.into(),
                directory: main.clone(),
                env: Default::default(),
            })
            .unwrap();
        main
    }

    pub fn main(&self) -> PathBuf {
        self.root.join("main")
    }

    /// The lock this machine's bus holds while it accepts items.
    pub fn bus_lock(&self) -> PathBuf {
        Account::of_home(&self.root.join("home"))
            .lock_root()
            .join("message-bus-open.lock")
    }

    /// [`Self::ok`] in another checkout of this machine.
    pub fn ok_in(&self, dir: &Path, args: &[&str]) -> Output {
        let out = self
            .command(args, "test-operator")
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "{} {args:?}: {out:?}", self.machine);
        out
    }

    pub fn state(&self) -> PathBuf {
        state_of(&self.root)
    }

    /// The lock a sync of this machine's clone holds while it runs.
    pub fn sync_lock(&self) -> PathBuf {
        fgos_store_open::publication_lock(&store(&self.state(), &self.main()).2.common_dir).path
    }

    pub fn configure(&self, config: Value) {
        fs::write(self.main().join(".fgos/config.json"), config.to_string()).unwrap();
    }

    /// The machine's global configuration.
    pub fn global_config(&self, yaml: &str) {
        let dir = self.root.join("home/.fgos");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("config.yaml"), yaml).unwrap();
    }

    /// The environment of every process of this machine.
    fn env(&self, command: &mut Command) {
        let mut paths = vec![self.root.join("bin")];
        paths.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        command
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::join_paths(paths).unwrap())
            .env("LD_PRELOAD", shim())
            .env(ACCOUNT_HOME, self.root.join("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(fgos_mailbox::cli::ADAPTERS_CONTRACT_PATH_ENV, adapters());
        for kept in ["TMPDIR", "CARGO_TARGET_TMPDIR"] {
            if let Some(value) = std::env::var_os(kept) {
                command.env(kept, value);
            }
        }
    }

    pub fn fgos(&self) -> PathBuf {
        self.release.join("bin/fgos-real")
    }

    pub fn command(&self, args: &[&str], writer: &str) -> Command {
        let mut command = Command::new(self.fgos());
        self.env(&mut command);
        command
            .current_dir(self.main())
            .env("FGOS_SESSION_ID", writer)
            .args(args)
            .stdin(Stdio::null());
        command
    }

    pub fn run_as(&self, writer: &str, args: &[&str]) -> Output {
        self.command(args, writer).output().unwrap()
    }

    /// Runs `args` as the registered head `index`.
    pub fn run_as_head(&self, index: usize, args: &[&str]) -> Output {
        self.run_as(&head_key(index), args)
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.run_as("test-operator", args)
    }

    pub fn ok(&self, args: &[&str]) -> Output {
        let out = self.run(args);
        assert!(out.status.success(), "{} {args:?}: {out:?}", self.machine);
        out
    }

    /// Runs `args` with `stdin`.
    pub fn ok_with(&self, args: &[&str], stdin: &str) -> Output {
        let mut child = self
            .command(args, "test-operator")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{} {args:?}: {out:?}", self.machine);
        out
    }

    /// Publishes `at` as where this machine's bus is reached, and makes its bus listen on `port`.
    pub fn publish_through(&mut self, at: SocketAddr, port: u16) {
        self.publish = Some(at);
        let dir = self.state().join("message-bus");
        fgos_holder_lock::state_root::create_state_root(&dir).unwrap();
        fs::write(dir.join("port"), format!("{port}\n")).unwrap();
    }

    /// Makes this machine run the installed release at `dir`: its `fgos` and its message bus.
    pub fn install_previous(&mut self, dir: &Path) {
        assert!(self.bus.is_none());
        let real = self.fgos();
        fs::remove_file(&real).unwrap();
        fs::copy(dir.join("bin/fgos"), &real).unwrap();
        self.bus_program = Some(dir.join("bin/fgos-message-bus"));
    }

    pub fn start(&mut self) {
        assert!(self.bus.is_none());
        let here = std::env::current_exe().unwrap();
        let mut command = Command::new(self.bus_program.as_ref().unwrap_or(&here));
        self.env(&mut command);
        match self.bus_program {
            Some(_) => command.arg("run"),
            None => command
                .args(["--exact", "bus_child", "--nocapture"])
                .env(CHILD, &self.root),
        };
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        if let Some(at) = self.publish {
            command.env(PUBLISH, at.to_string());
        }
        let mut child = command.spawn().unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        assert!(
            lines.any(|line| line.unwrap().ends_with("ready")),
            "the bus of {} never said ready",
            self.machine
        );
        std::thread::spawn(move || lines.for_each(drop));
        self.bus = Some(child);
    }

    /// Kills the bus, as a crash would.
    pub fn kill(&mut self) {
        if let Some(mut child) = self.bus.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub fn stop_everything(&mut self) {
        self.kill();
        for mut head in self.heads.drain(..) {
            let _ = head.kill();
            let _ = head.wait();
        }
        // Detached children of this machine (mailbox syncs, ticks, announcements) name its directory.
        for _ in 0..600 {
            let left = self.processes();
            if left.is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        for pid in self.processes() {
            let _ = Command::new("kill").arg("-9").arg(pid.to_string()).status();
        }
    }

    /// The processes of this machine whose command line holds `words` next to each other.
    pub fn running(&self, words: &[&str]) -> Vec<u32> {
        self.processes()
            .into_iter()
            .filter(|pid| {
                fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|argv| {
                    let argv: Vec<&[u8]> = argv.split(|b| *b == 0).collect();
                    argv.windows(words.len())
                        .any(|held| held.iter().zip(words).all(|(a, b)| *a == b.as_bytes()))
                })
            })
            .collect()
    }

    /// The processes still running with this machine's home.
    fn processes(&self) -> Vec<u32> {
        let mark = format!("{ACCOUNT_HOME}={}", self.root.join("home").display());
        fs::read_dir("/proc")
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
            .filter(|pid| {
                fs::read(format!("/proc/{pid}/environ"))
                    .is_ok_and(|env| env.split(|b| *b == 0).any(|var| var == mark.as_bytes()))
            })
            .collect()
    }

    pub fn status(&self) -> Value {
        read_json(&self.state().join("message-bus/status.json"))
    }

    pub fn accepting(&self) {
        eventually("the bus to accept items", Duration::from_secs(20), || {
            (self.status()["state"] == "accepting").then_some(())
        });
    }

    pub fn wait_link(&self, other: &str, up: bool) {
        eventually("the link state", Duration::from_secs(60), || {
            (self.status()["peers"][other]["up"] == up).then_some(())
        });
    }

    /// Registers a head: a shell under the name `codex` runs its first hook and stays alive. Returns the name the
    /// record gave it.
    pub fn head(&mut self, index: usize) -> String {
        let key = head_key(index);
        let codex = self.root.join("bin/codex");
        if !codex.exists() {
            let shell = fs::canonicalize("/bin/sh").unwrap();
            assert!(Command::new("install")
                .args(["-m", "755"])
                .arg(shell)
                .arg(&codex)
                .status()
                .unwrap()
                .success());
        }
        let mut payload: Value = serde_json::from_slice(
            &fs::read(
                repo_root()
                    .join("packages/mailbox/contracts/fixtures/hooks/codex/post-tool-use.json"),
            )
            .unwrap(),
        )
        .unwrap();
        payload["session_id"] = Value::from(key.clone());
        let payload_file = self.root.join(format!("payload-{index}.json"));
        let done = self.root.join(format!("hooked-{index}"));
        fs::write(&payload_file, payload.to_string()).unwrap();
        let mut command = Command::new(codex);
        self.env(&mut command);
        let head = command
            .args([
                "-c",
                "\"$0\" hook mailbox --cli codex --event post-tool-use < \"$1\"; : > \"$2\"; exec sleep 600",
            ])
            .arg(self.fgos())
            .arg(&payload_file)
            .arg(&done)
            .current_dir(self.main())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        self.heads.push(head);
        eventually("the head's first hook", Duration::from_secs(20), || {
            done.exists().then_some(())
        });
        self.snapshot()["bindings"][key.as_str()]["name"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// The full Identity id of the head `index`.
    pub fn head_id(&self, index: usize) -> String {
        let key = head_key(index);
        fgos_identity::session_for(
            &self.state(),
            &fgos_identity::resolve::WriterKey {
                source: "CODEX_THREAD_ID",
                value: &key,
            },
            None,
        )
        .unwrap()
        .info
        .id
    }

    /// One run of the mailbox's sync child, after any detached one has ended.
    pub fn sync_mail(&self) {
        let main = self.main();
        let main = main.to_str().unwrap();
        eventually("detached syncs to end", Duration::from_secs(60), || {
            self.running(&["mailbox-sync"]).is_empty().then_some(())
        });
        self.ok(&["hook", "mailbox-sync", "--dir", main, "--remote", "origin"]);
    }

    pub fn snapshot(&self) -> Value {
        read_json(
            &self
                .main()
                .join(".fgos/runtime/mailbox/record/snapshot.json"),
        )
    }

    /// The bodies of the mail this machine's record holds.
    pub fn bodies(&self) -> Vec<String> {
        self.snapshot()["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|mail| {
                let id = mail["id"].as_str()?;
                let file = format!(".fgos/runtime/mailbox/record/bodies/{id}.body");
                fs::read_to_string(self.main().join(file)).ok()
            })
            .collect()
    }

    pub fn receipts(&self) -> Vec<Value> {
        read_json(&self.main().join(".fgos/runtime/mailbox/link-receipts.json"))
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    /// Every line the release's deliveries wrote: `<ms> <channel> start|<answer>`.
    pub fn deliveries(&self) -> Vec<(u64, String, String)> {
        fs::read_to_string(self.root.join("delivered.log"))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| {
                let mut words = line.splitn(3, ' ');
                Some((
                    words.next()?.parse().ok()?,
                    words.next()?.to_owned(),
                    words.next()?.to_owned(),
                ))
            })
            .collect()
    }

    /// The instants at which a notice delivery said its tick began.
    pub fn ticks_begun(&self) -> Vec<u64> {
        self.deliveries()
            .into_iter()
            .filter(|(_, channel, said)| channel == "broadcast" && said.contains("\"began\""))
            .map(|(at, _, _)| at)
            .collect()
    }

    /// How the project's release behaves from now on; `""` as the product does.
    pub fn release_mode(&self, mode: &str) {
        fs::write(self.root.join("release-mode"), mode).unwrap();
    }
}

fn head_key(index: usize) -> String {
    format!("00000000-0000-4000-8000-0000000001{index:02}")
}

fn store(state: &Path, main: &Path) -> (GitDriver, fgos_git::RepoHandle, fgos_store_open::Layout) {
    let driver = GitDriver::new(state).unwrap();
    let repo = match driver.resolve_repo(main, main).unwrap() {
        ResolveRepo::Repository(repo) => repo,
        _ => panic!("the main checkout is a repository"),
    };
    let layout = fgos_store_open::Layout::new(repo.common_dir()).unwrap();
    (driver, repo, layout)
}

fn read_json(path: &Path) -> Value {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null)
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The adapters contract with every CLI's hook facts stated for this platform, so the head below registers.
fn adapters() -> &'static Path {
    static FILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        let text =
            fs::read_to_string(repo_root().join("packages/mailbox/contracts/adapters.v1.json"))
                .unwrap();
        let mut contract: Value = serde_json::from_str(&text).unwrap();
        for facts in contract["hookFacts"].as_object_mut().unwrap().values_mut() {
            facts["measuredOn"]["platform"] = Value::from(std::env::consts::OS);
            if facts["hookShell"].is_string() {
                facts["hookShell"] = Value::from("/bin/sh");
            }
        }
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("message-bus-adapters-{}.json", std::process::id()));
        fs::write(&path, contract.to_string()).unwrap();
        path
    })
}

/// A UDP relay in front of `target` that drops every datagram, both ways, while blocked. Its threads end with it.
pub struct Relay {
    pub address: SocketAddr,
    pub blocked: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// A loopback UDP port free now.
pub fn free_port() -> u16 {
    UdpSocket::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

pub fn relay(target: SocketAddr) -> Relay {
    let front = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = front.local_addr().unwrap();
    let blocked = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let short = Some(Duration::from_millis(50));
    front.set_read_timeout(short).unwrap();
    let (dropping, ending) = (blocked.clone(), stop.clone());
    std::thread::spawn(move || {
        let mut callers = std::collections::HashMap::new();
        let mut buffer = vec![0u8; 65536];
        while !ending.load(Ordering::SeqCst) {
            let Ok((length, caller)) = front.recv_from(&mut buffer) else {
                continue;
            };
            if dropping.load(Ordering::SeqCst) {
                continue;
            }
            let back = callers.entry(caller).or_insert_with(|| {
                let back = Arc::new(UdpSocket::bind("127.0.0.1:0").unwrap());
                back.connect(target).unwrap();
                back.set_read_timeout(short).unwrap();
                let (from, front) = (back.clone(), front.try_clone().unwrap());
                let (dropping, ending) = (dropping.clone(), ending.clone());
                std::thread::spawn(move || {
                    let mut buffer = vec![0u8; 65536];
                    while !ending.load(Ordering::SeqCst) {
                        if let Ok(length) = from.recv(&mut buffer) {
                            if !dropping.load(Ordering::SeqCst) {
                                let _ = front.send_to(&buffer[..length], caller);
                            }
                        }
                    }
                });
                back
            });
            let _ = back.send(&buffer[..length]);
        }
    });
    Relay {
        address,
        blocked,
        stop,
    }
}
