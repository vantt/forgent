//! The doctor rows of the machine daemon. Facts come from `fgos_distribution`'s install door; this adapter words
//! them. `machine-daemon` says whether this project gets its pulse from `fgosd`, and its fix is the door's
//! `ensure` then `settle_move`. A daemon the owner stopped is warned about and left stopped.

use super::{judged, project_root_refusal, Rows};
use crate::wiring::daemon::install_env;
use fgos_distribution::daemon_entry::State;
use fgos_distribution::daemon_install::{InstallEnv, Outcome};
use fgos_distribution::daemon_move::Move;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome};
use fgos_fgosd::files::Wish;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const ROWS: &[&str] = &[
    "machine-daemon",
    "machine-daemon-linger",
    "machine-daemon-projects",
];
pub const FIXES: &[&str] = &["machine-daemon", "machine-daemon-projects"];

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: FIXES,
    judge,
    fix,
};

/// How long after its entry was written a project may wait for its first good pulse, and how old the last good
/// one may be.
const WITHIN: Duration = Duration::from_secs(15 * 60);

const NO_HOME: &str = "no home directory is known, so the machine daemon cannot be looked at";

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    let env = install_env();
    ids.iter()
        .map(|id| {
            timed(|| {
                let Some(env) = &env else {
                    return judged(false, NO_HOME);
                };
                match *id {
                    "machine-daemon" => match project_root_refusal(root) {
                        Some(refusal) => judged(false, refusal),
                        None => daemon_row(env, root, now_ms()),
                    },
                    "machine-daemon-linger" => linger_row(env),
                    "machine-daemon-projects" => projects_row(env),
                    other => unreachable!("daemon group asked for row {other}"),
                }
            })
        })
        .collect()
}

fn fix(root: &Path, ids: &[&str]) -> Vec<FixResult> {
    let env = install_env();
    ids.iter()
        .map(|id| {
            let Some(env) = &env else {
                return FixResult::done(id, false, NO_HOME);
            };
            match *id {
                "machine-daemon" => match project_root_refusal(root) {
                    Some(refusal) => FixResult::done(id, false, refusal),
                    None => daemon_fix(env, root),
                },
                "machine-daemon-projects" => projects_fix(env),
                other => unreachable!("daemon group asked for fix {other}"),
            }
        })
        .collect()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |at| at.as_millis() as u64)
}

fn warn(message: impl AsRef<str>) -> RowOutcome {
    judged(true, format!("warning: {}", message.as_ref()))
}

/// The other projects that still use their own timer, and why: they are on their own, and none fails this row.
fn others(env: &InstallEnv, root: &Path) -> String {
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let named: Vec<String> = env
        .own_timers()
        .into_iter()
        .filter(|(project, _)| {
            std::fs::canonicalize(project).map_or(true, |project| project != root)
        })
        .map(|(project, why)| format!("{} ({why})", project.display()))
        .collect();
    if named.is_empty() {
        String::new()
    } else {
        format!("; still on their own timer: {}", named.join(", "))
    }
}

fn daemon_row(env: &InstallEnv, root: &Path, now: u64) -> RowOutcome {
    if let Some(reason) = env.entry.skip_reason(Some(root)) {
        return judged(true, format!("not needed here: {reason}"));
    }
    match (env.jobs_enabled)(root) {
        Ok(true) => {}
        Ok(false) => {
            return judged(
                true,
                "no scheduler job is enabled, so nothing needs a pulse",
            )
        }
        Err(why) => return judged(false, why),
    }
    let look = match env.look() {
        Ok(look) => look,
        Err(why) => return judged(false, why),
    };
    let Some(running) = look.running else {
        return warn("cannot tell whether fgosd runs: its lock cannot be read here");
    };
    match look.wish {
        Wish::Stop => {
            return warn("fgosd is stopped by the owner, so no project is pulsed; run `fgos daemon start` (fgos doctor --fix leaves it stopped)")
        }
        Wish::Uninstall => return judged(false, "an uninstall of fgosd is unfinished"),
        Wish::Run => {}
    }
    if !env.ships_fgosd(root) {
        return warn(format!(
            "this project's active release ships no fgosd, so fgosd is not set up for it{}",
            others(env, root)
        ));
    }
    if look.installed.is_none() {
        return judged(false, "fgosd is not installed");
    }
    match env.entry.state(&look.binary) {
        Ok(State::Current) => {}
        Ok(state) => return judged(false, format!("the OS entry of fgosd is {state:?}")),
        Err(why) => return judged(false, why),
    }
    if !running {
        return judged(false, "fgosd is not running");
    }
    let project = match env.look_project(root) {
        Ok(project) => project,
        Err(why) => return judged(false, why),
    };
    if project.entry != State::Current {
        return judged(
            false,
            format!("this project's entry in fgosd is {:?}", project.entry),
        );
    }
    let recent =
        |at: Option<u64>| at.is_some_and(|at| now.saturating_sub(at) <= WITHIN.as_millis() as u64);
    let fresh = recent(project.entry_written_ms);
    let moving = project.old_timer && (project.mover_lives || fresh);
    if project.old_timer && !moving {
        return judged(false, "the project still has its own timer beside fgosd");
    }
    if !project.pulsing && !recent(project.pulsed_ms) && !fresh && !moving {
        return judged(
            false,
            "fgosd has had no good pulse of this project in 15 minutes",
        );
    }
    let message = if moving {
        "move in progress: fgosd runs and the project's own timer goes after a good pulse"
    } else {
        "fgosd runs and pulses this project"
    };
    judged(true, format!("{message}{}", others(env, root)))
}

fn daemon_fix(env: &InstallEnv, root: &Path) -> FixResult {
    let id = "machine-daemon";
    if let Some(reason) = env.entry.skip_reason(Some(root)) {
        return FixResult::done(id, false, format!("skipped: {reason}"));
    }
    let done = || -> Result<(bool, String), String> {
        let jobs = (env.jobs_enabled)(root)?;
        let Some(release) = env.active_release(root) else {
            return Ok((
                false,
                "skipped: the project has no active release".to_string(),
            ));
        };
        let outcome = env.ensure(root, &release)?;
        // With nothing to pulse, the old timer has no successor to wait for.
        if !jobs && env.entry.has_old_timer(root) {
            env.entry.remove_old_timer(root)?;
        }
        let moved = env.settle_move(root)?;
        let changed = matches!(
            outcome,
            Outcome::Installed | Outcome::Replacing | Outcome::Replaced
        ) || moved == Move::Settled;
        let mut message = match outcome {
            Outcome::Skipped(reason) => format!("skipped: {reason}"),
            Outcome::NotShipped => "the active release ships no fgosd".to_string(),
            Outcome::NoJobs => {
                "no scheduler job is enabled, so the project has no entry".to_string()
            }
            Outcome::Unchanged => "fgosd is as it should be".to_string(),
            Outcome::Installed => "installed fgosd".to_string(),
            Outcome::Replacing => "a newer fgosd is being put in place".to_string(),
            Outcome::Replaced => "replaced fgosd".to_string(),
        };
        match moved {
            Move::Settled => message.push_str("; removed the project's old timer"),
            Move::Waiting(why) => message.push_str(&format!("; the old timer stays: {why}")),
            Move::Skipped(_) | Move::NothingToMove => {}
        }
        Ok((changed, message))
    };
    match done() {
        Ok((changed, message)) => FixResult::done(id, changed, message),
        Err(why) => FixResult::done(id, false, why),
    }
}

/// A user service manager ends a user's services when the last session ends, unless lingering is on.
fn linger_row(env: &InstallEnv) -> RowOutcome {
    if env.entry.host.platform != "linux" {
        return judged(true, "only Linux needs lingering");
    }
    if let Some(reason) = env.entry.skip_reason(None) {
        return judged(true, format!("not needed here: {reason}"));
    }
    let uid = env.entry.host.uid.to_string();
    let args: Vec<String> = ["show-user", &uid, "--property=Linger", "--value"]
        .map(String::from)
        .into();
    match (env.entry.call)("loginctl", &args) {
        Ok(answer) if answer.trim() == "yes" => judged(true, "lingering is on"),
        Ok(_) => warn("lingering is off, so fgosd stops when you log out and does not run before you log in; run `loginctl enable-linger`"),
        Err(why) => warn(format!(
            "cannot tell whether lingering is on ({why}); `loginctl enable-linger` turns it on"
        )),
    }
}

/// Listed projects that cannot be pulsed: those whose directory is gone, and those without an active release.
fn unpulsable(env: &InstallEnv) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let gone: Vec<PathBuf> = env
        .entry
        .gone_directories()
        .into_iter()
        .map(|entry| entry.directory)
        .collect();
    let unreleased = env
        .entry
        .projects()
        .0
        .into_iter()
        .map(|entry| entry.directory)
        .filter(|dir| !gone.contains(dir) && env.active_release(dir).is_none())
        .collect();
    (gone, unreleased)
}

fn named(dirs: &[PathBuf]) -> String {
    dirs.iter()
        .map(|dir| dir.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn projects_row(env: &InstallEnv) -> RowOutcome {
    if let Some(reason) = env.entry.skip_reason(None) {
        return judged(true, format!("not needed here: {reason}"));
    }
    let (gone, unreleased) = unpulsable(env);
    let mut parts = Vec::new();
    if !gone.is_empty() {
        parts.push(format!(
            "fgosd lists projects whose directory is gone: {} (fgos doctor --fix removes them)",
            named(&gone)
        ));
    }
    if !unreleased.is_empty() {
        parts.push(format!(
            "fgosd lists projects with no active release: {}",
            named(&unreleased)
        ));
    }
    if parts.is_empty() {
        judged(true, "every project fgosd lists can be pulsed")
    } else {
        warn(parts.join("; "))
    }
}

fn projects_fix(env: &InstallEnv) -> FixResult {
    let id = "machine-daemon-projects";
    if let Some(reason) = env.entry.skip_reason(None) {
        return FixResult::done(id, false, format!("skipped: {reason}"));
    }
    let (gone, _) = unpulsable(env);
    if gone.is_empty() {
        return FixResult::done(id, false, "skipped: no listed project directory is gone");
    }
    let mut lines = Vec::new();
    for dir in &gone {
        match env.remove_project(dir) {
            Ok(removal) => {
                lines.push(format!("removed {} from fgosd's list", dir.display()));
                if removal.removed {
                    lines.push("removed fgosd with its last project".to_string());
                }
                lines.extend(removal.lines());
            }
            Err(why) => return FixResult::done(id, false, why),
        }
    }
    FixResult::done(id, true, lines.join("\n"))
}

/// Whether `root` gets its pulse: from `fgosd`, or from its own timer while the move is open. `None` where that
/// cannot be told.
pub(super) fn pulses(env: &InstallEnv, root: &Path) -> Option<bool> {
    if env.entry.skip_reason(Some(root)).is_some() {
        return None;
    }
    if env.entry.has_old_timer(root) {
        return Some(true);
    }
    let look = env.look().ok()?;
    let listed = env.look_project(root).ok()?.entry != State::Missing;
    Some(look.running? && look.wish == Wish::Run && listed)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use fgos_distribution::daemon_entry::{render_systemd, EntryEnv, WindowsFacts};
    use fgos_distribution::timer::Host;
    use fgos_fgosd::files::{InstalledBinary, Machine, ProjectStatus, Status, Wanted};
    use fgos_holder_lock::{acquire, Acquire, Handle, Mode, Resource, Wait};
    use fgos_process::test_support::Scratch;
    use std::cell::RefCell;

    struct World {
        home: Scratch,
        machine: Machine,
        calls: RefCell<Vec<String>>,
        linger: &'static str,
        /// The `HOME` of the calling process, when it is not the account's.
        other_home: Option<PathBuf>,
    }

    impl World {
        fn new(name: &str) -> Self {
            let home = Scratch::new(&format!("fgosd-doctor-{name}-"));
            Self {
                machine: Machine::of_home(&home),
                calls: RefCell::default(),
                linger: "no",
                other_home: None,
                home,
            }
        }

        fn with<T>(&self, body: impl FnOnce(&InstallEnv) -> T) -> T {
            let call = |program: &str, args: &[String]| {
                self.calls
                    .borrow_mut()
                    .push(format!("{program} {}", args.join(" ")));
                Ok(if program == "loginctl" {
                    self.linger.to_string()
                } else {
                    String::new()
                })
            };
            let jobs = |_: &Path| Ok(true);
            let detach = |_: &[std::ffi::OsString]| Ok(std::process::id());
            let env = InstallEnv {
                entry: EntryEnv {
                    host: Host {
                        platform: "linux".into(),
                        home: self
                            .other_home
                            .clone()
                            .unwrap_or_else(|| self.home.to_path_buf()),
                        uid: 501,
                        xdg_config_home: Some(self.home.join("cfg").to_string_lossy().into_owned()),
                        state_root: self.home.join(".local").join("state").join("fgos"),
                        tool_dirs: Vec::new(),
                        herdr_env: Vec::new(),
                        scratch_roots: Vec::new(),
                    },
                    account_home: Some(self.home.to_path_buf()),
                    windows: WindowsFacts::default(),
                    call: &call,
                },
                install_dir: self.home.join("bin"),
                store_root: self.home.join("state"),
                jobs_enabled: &jobs,
                replacer: Vec::new(),
                mover: Vec::new(),
                detach: &detach,
                move_within: Duration::ZERO,
                up_within: Duration::from_millis(200),
                back_within: Duration::ZERO,
                step: &|_| {},
            };
            body(&env)
        }

        /// A project whose active release ships `fgosd`.
        fn project(&self, name: &str) -> PathBuf {
            let project = self.home.join(name);
            std::fs::create_dir_all(project.join(".fgos/installation")).unwrap();
            let digest = "c".repeat(64);
            let release = self
                .home
                .join("state/releases")
                .join(format!("sha256:{digest}"));
            std::fs::create_dir_all(release.join("bin")).unwrap();
            fgos_process::test_support::install_script(&release.join("bin/fgos"), b"#!/bin/sh\n");
            let manifest = serde_json::json!({
                "schemaVersion": 1,
                "target": { "os": "linux", "arch": "x64" },
                "entries": { "fgos": "bin/fgos", "fgosd": "bin/fgosd" },
                "components": { "legacyNode": { "root": "libexec/legacy-node", "entry": "bin/fgos.mjs", "digest": "sha256:0" } },
                "requires": {},
                "files": [{ "path": "bin/fgosd", "kind": "file", "digest": "sha256:0", "mode": "755", "class": "immutable-entry" }],
                "artifactDigest": format!("sha256:{digest}"),
            });
            std::fs::write(release.join("manifest.json"), manifest.to_string()).unwrap();
            std::fs::write(
                project.join(".fgos/installation/activation.json"),
                serde_json::json!({ "status": "ready", "artifactDigest": format!("sha256:{digest}") }).to_string(),
            )
            .unwrap();
            project
        }

        /// An installed `fgosd` with its OS entry and `project` on its list.
        fn installed(&self, project: &Path) {
            let binary = self.home.join("bin/fgosd");
            self.machine
                .write_installed(&InstalledBinary {
                    digest: "sha256:1".into(),
                    source_time: None,
                    good: true,
                    rejected: Vec::new(),
                    path: Some(binary.clone()),
                    previous: None,
                })
                .unwrap();
            let units = self.home.join("cfg/systemd/user");
            std::fs::create_dir_all(&units).unwrap();
            let unit = render_systemd(&binary.to_string_lossy()).unwrap();
            std::fs::write(units.join("fgosd.service"), unit).unwrap();
            self.with(|env| env.entry.write_project(project)).unwrap();
        }

        fn running(&self) -> Handle {
            let root = self.machine.lock_root();
            std::fs::create_dir_all(&root).unwrap();
            let lock = Resource::new("fgosd", root.join("fgosd.lock"));
            match acquire(&lock, Mode::Ex, Wait::Try, 0) {
                Acquire::Acquired(handle) => handle,
                other => panic!("{other:?}"),
            }
        }

        fn pulsed(&self, at: &str) {
            let stem = self.machine.read_entries().0.remove(0).stem;
            let row = ProjectStatus {
                last_end_at: Some(at.into()),
                last_exit: Some(0),
                ..Default::default()
            };
            self.machine_status([(stem, row)].into());
        }

        fn machine_status(&self, projects: std::collections::BTreeMap<String, ProjectStatus>) {
            fgos_fgosd::files::StatusWriter::default()
                .write(
                    &self.machine,
                    &Status {
                        at: "2026-01-01T00:00:00.000Z".into(),
                        boot_id: None,
                        worker: None,
                        version: "0".into(),
                        digest: "sha256:1".into(),
                        started_at: "2026-01-01T00:00:00.000Z".into(),
                        turns: 1,
                        memory_start_bytes: None,
                        memory_bytes: None,
                        projects,
                        running: Vec::new(),
                        parts: Default::default(),
                        problems: Vec::new(),
                    },
                )
                .unwrap();
        }

        fn row(&self, project: &Path, now: u64) -> (bool, String) {
            self.with(|env| said(daemon_row(env, project, now)))
        }
    }

    fn said(outcome: RowOutcome) -> (bool, String) {
        match outcome {
            RowOutcome::Judged(row) => (row.passed, row.message.unwrap_or_default()),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_daemon_that_is_not_running_fails_and_one_the_owner_stopped_only_warns() {
        let world = World::new("down");
        let project = world.project("one");
        assert_eq!(
            world.row(&project, now_ms()),
            (false, "fgosd is not installed".into())
        );
        world.installed(&project);
        assert_eq!(
            world.row(&project, now_ms()),
            (false, "fgosd is not running".into())
        );
        world
            .machine
            .write_wanted(&Wanted {
                wish: Wish::Stop,
                restart_id: None,
            })
            .unwrap();
        let (passed, message) = world.row(&project, now_ms());
        assert!(
            passed && message.starts_with("warning:") && message.contains("fgos daemon start"),
            "{message}"
        );
        world.with(|env| daemon_fix(env, &project));
        assert_eq!(
            world.machine.read_wanted().0.wish,
            Wish::Stop,
            "a fix does not override it"
        );
    }

    #[test]
    fn a_running_daemon_passes_until_its_project_goes_15_minutes_without_a_good_pulse() {
        let world = World::new("pulse");
        let project = world.project("one");
        world.installed(&project);
        let _lock = world.running();
        let (passed, message) = world.row(&project, now_ms());
        assert!(passed, "a new entry waits for its first pulse: {message}");
        let later = now_ms() + 2 * WITHIN.as_millis() as u64;
        world.pulsed("2020-01-01T00:00:00.000Z");
        let (passed, message) = world.row(&project, later);
        assert!(!passed && message.contains("no good pulse"), "{message}");
        world.pulsed(&fgos_identity::text::iso_utc_now());
        assert_eq!(
            world.row(&project, now_ms()),
            (true, "fgosd runs and pulses this project".into())
        );
    }

    #[test]
    fn a_temporary_home_makes_no_os_call() {
        let mut world = World::new("scratch-home");
        let project = world.project("one");
        world.other_home = Some(world.home.join("elsewhere"));
        for outcome in [
            world.with(|env| daemon_row(env, &project, 0)),
            world.with(linger_row),
            world.with(projects_row),
        ] {
            assert!(said(outcome).0);
        }
        world.with(|env| daemon_fix(env, &project));
        world.with(projects_fix);
        assert!(
            world.calls.borrow().is_empty(),
            "{:?}",
            world.calls.borrow()
        );
        assert!(!world.machine.dir().exists());
    }

    #[test]
    fn lingering_off_warns_with_the_command() {
        let mut world = World::new("linger");
        let (passed, message) = world.with(|env| said(linger_row(env)));
        assert!(
            passed && message.contains("loginctl enable-linger"),
            "{message}"
        );
        world.linger = "yes\n";
        assert_eq!(
            world.with(|env| said(linger_row(env))),
            (true, "lingering is on".into())
        );
    }

    #[test]
    fn a_listed_project_that_is_gone_is_named_and_only_it_is_removed() {
        let world = World::new("gone");
        let kept = world.project("kept");
        let gone = world.project("gone");
        let bare = world.home.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        for project in [&kept, &gone, &bare] {
            world.with(|env| env.entry.write_project(project)).unwrap();
        }
        std::fs::remove_dir_all(&gone).unwrap();
        let (passed, message) = world.with(|env| said(projects_row(env)));
        assert!(
            passed
                && message.contains("directory is gone")
                && message.contains("no active release"),
            "{message}"
        );
        world.with(projects_fix);
        let mut left: Vec<PathBuf> = world
            .machine
            .read_entries()
            .0
            .into_iter()
            .map(|e| e.directory)
            .collect();
        left.sort();
        assert_eq!(left, [bare, kept]);
    }
}
