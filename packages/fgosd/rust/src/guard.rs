//! `fgosd guard`: what the OS starts. It keeps one worker alive by the pure rules ([`Supervisor`]) and takes
//! over a replaced binary only after that binary's worker has finished a turn; a new file that cannot do that is
//! remembered, and `<path>.prev` runs instead.

use std::fs::File;
use std::path::PathBuf;
use std::time::Duration;

use fgos_fgosd::decide::{Act, Child, Exit, Seen, Supervisor, Worker, STOP_LIMIT_MS};
use fgos_fgosd::files::{previous_of, GuardView, Wanted, Wish};
use fgos_holder_lock::{probe, Handle, Probe, Resource};
use fgos_process::facts::{self, ProcTuple};
use fgos_process::supervised::{spawn_supervised, wait_any, SupervisedChild, SupervisedSpawn};
use fgos_process::ProcId;

use crate::image::{self, log, now_ms, now_text, Watched};
use crate::{Context, EXIT_LOCK_HELD};

/// How long a guard waits for the guard lock: the one it replaces may still be ending.
const LOCK_WAIT_MS: u64 = 10_000;
/// A binary gone this long, with nothing kept beside it, ends the guard.
const GONE_LIMIT_MS: u64 = 10_000;
/// Between two looks at a worker that is not up yet.
const STARTING_LOOK: Duration = Duration::from_millis(100);

/// The worker this guard started.
struct Spawned {
    child: SupervisedChild,
    identity: Option<ProcTuple>,
    /// Started from `<path>.prev`, not from the installed file.
    from_previous: bool,
    digest: String,
    restart_id: Option<String>,
    ready: bool,
}

struct Guard<'a> {
    context: &'a Context,
    view: GuardView,
    /// Digests that did not come up.
    bad: Vec<String>,
    spawned: u64,
}

pub fn guard(context: &Context) -> u8 {
    let machine = &context.machine;
    let lock = match image::lock(machine, "fgosd-guard", LOCK_WAIT_MS) {
        Ok(lock) => lock,
        Err(reason) => {
            eprintln!("fgosd guard: {reason}");
            return EXIT_LOCK_HELD;
        }
    };
    let started = image::own_path().and_then(|path| Ok((image::own_digest(&path)?, path)));
    let (digest, installed) = match started {
        Ok(started) => started,
        Err(error) => {
            log(machine, &format!("guard cannot read its own file: {error}"));
            return 1;
        }
    };
    let Some(me) = facts::self_identity() else {
        log(machine, "guard cannot read its own identity");
        return 1;
    };
    let guard = Guard {
        context,
        view: GuardView {
            process: image::process_ref(&me),
            boot_id: facts::boot_id(),
            version: env!("CARGO_PKG_VERSION").into(),
            digest,
            restarts: 0,
            last_death_at: None,
            last_death: None,
        },
        bad: Vec::new(),
        spawned: 0,
    };
    guard.keep(lock, installed)
}

impl Guard<'_> {
    fn keep(mut self, mut lock: Handle, path: PathBuf) -> u8 {
        let machine = &self.context.machine;
        let mut previous = Watched::new(previous_of(&path));
        let mut installed = Watched::new(path);
        let mut supervisor = Supervisor::default();
        let mut worker: Option<Spawned> = None;
        let mut gone_since = None;
        let _ = machine.write_guard(&self.view);
        log(machine, "guard started");

        loop {
            let now = now_ms();
            let wanted = machine.read_wanted().0;
            let current = installed.digest();
            let kept = previous.digest();
            let gone = match current {
                Some(_) => {
                    gone_since = None;
                    false
                }
                None => now - *gone_since.get_or_insert(now) >= GONE_LIMIT_MS,
            };
            if gone && kept.is_none() {
                log(machine, "guard ends: its file is gone");
                if let Some(worker) = worker.take() {
                    stop(worker);
                }
                return 0;
            }
            // Which file a worker would start from: `true` for the previous one, and its digest.
            let at_previous = |digest| (true, digest);
            let candidate = match current {
                Some(digest) if !self.bad.contains(&digest) => Some((false, digest)),
                Some(digest) => kept.map(at_previous).or(Some((false, digest))),
                // Gone for a moment replaces nothing: a running worker stays.
                None => kept.filter(|_| gone).map(at_previous),
            };

            let child = match &mut worker {
                None => Child::None,
                Some(spawned) => match spawned.child.try_wait() {
                    Ok(Some(status)) => {
                        let held = status.code() == Some(i32::from(EXIT_LOCK_HELD));
                        // An end this guard or the owner asked for says nothing against the file.
                        let asked = wanted.wish != Wish::Run
                            || wanted.restart_id != spawned.restart_id
                            || candidate.as_ref().is_none_or(|c| c.1 != spawned.digest);
                        if !spawned.ready && !held && !asked {
                            self.reject(spawned.digest.clone());
                        }
                        self.died(status.to_string());
                        worker = None;
                        Child::Exited(if held { Exit::LockHeld } else { Exit::Failed })
                    }
                    _ => {
                        if !spawned.ready {
                            spawned.ready = self.is_up(spawned);
                        }
                        Child::Alive {
                            ready: spawned.ready,
                        }
                    }
                },
            };
            if wanted.wish == Wish::Uninstall && worker.is_none() {
                log(machine, "guard ends: uninstall");
                return 0;
            }

            // A new file is taken over once its own worker is up.
            let proved = worker.as_ref().is_some_and(|spawned| {
                spawned.ready && !spawned.from_previous && spawned.digest != self.view.digest
            });
            if proved && wanted.wish == Wish::Run {
                if let Some(spawned) = worker.take() {
                    let digest = spawned.digest.clone();
                    stop(spawned);
                    lock = self.take_over(lock, &digest);
                    // Only a failed takeover comes back.
                    self.reject(digest);
                    supervisor = Supervisor::default();
                    continue;
                }
            }

            // A stopped `fgosd` has no worker to prove a new file, so the guard becomes it directly.
            if wanted.wish == Wish::Stop && worker.is_none() {
                if let Some((false, digest)) = &candidate {
                    if *digest != self.view.digest && !self.bad.contains(digest) {
                        lock = self.take_over(lock, digest);
                        self.reject(digest.clone());
                        supervisor = Supervisor::default();
                        continue;
                    }
                }
            }

            let lock_held = supervisor.worker() == Worker::CannotStop && self.worker_lock_held();
            let (acts, wake) = supervisor.decide(
                Seen {
                    wanted: &wanted,
                    own_file: candidate.as_ref().map(|c| c.1.as_str()),
                    child,
                    lock_held,
                },
                now,
            );
            for act in acts {
                match act {
                    Act::Spawn => {
                        if let Some((from_previous, digest)) = &candidate {
                            worker = self.spawn(*from_previous, digest.clone(), &wanted);
                        }
                    }
                    Act::AskStop => {
                        if let Some(spawned) = &worker {
                            ask_to_stop(spawned);
                        }
                    }
                    Act::Kill => {
                        if let Some(spawned) = &mut worker {
                            let _ = spawned.child.kill();
                        }
                    }
                    Act::ReportCannotStop => log(machine, "the worker cannot be stopped"),
                    Act::ReportFailing => log(machine, "the worker keeps failing"),
                }
            }

            let mut sleep = Duration::from_millis(wake.max(1));
            match &mut worker {
                Some(spawned) => {
                    if !spawned.ready {
                        sleep = sleep.min(STARTING_LOOK);
                    }
                    if wait_any(&mut [&mut spawned.child], sleep).is_err() {
                        std::thread::sleep(sleep);
                    }
                }
                None => std::thread::sleep(sleep),
            }
        }
    }

    fn spawn(&mut self, from_previous: bool, digest: String, wanted: &Wanted) -> Option<Spawned> {
        let machine = &self.context.machine;
        if self.spawned > 0 {
            self.view.restarts += 1;
            let _ = machine.write_guard(&self.view);
        }
        self.spawned += 1;
        let output: Option<File> = image::open_log(machine).ok();
        let start = || -> std::io::Result<SupervisedChild> {
            let own = image::own_path()?;
            let program = if from_previous {
                previous_of(&own)
            } else {
                own
            };
            spawn_supervised(&SupervisedSpawn {
                argv: vec![
                    program.into_os_string(),
                    "run".into(),
                    "--home".into(),
                    self.context.home.clone().into_os_string(),
                ],
                cwd: machine.dir(),
                env: std::env::vars_os().collect(),
                output: output.as_ref(),
                input: false,
            })
        };
        match start() {
            Ok(child) => Some(Spawned {
                identity: facts::identity_of_child(ProcId(child.id())),
                child,
                from_previous,
                digest,
                restart_id: wanted.restart_id.clone(),
                ready: false,
            }),
            Err(error) => {
                self.reject(digest);
                self.died(format!("cannot run: {error}"));
                None
            }
        }
    }

    /// Up: its status shows a finished turn. Where this guard cannot write either (a full disk), a worker of the
    /// guard's own binary that holds the lock counts.
    fn is_up(&self, spawned: &Spawned) -> bool {
        let machine = &self.context.machine;
        let identity = spawned.identity.as_ref().map(image::process_ref);
        let shown = machine.read_status().ok().flatten();
        shown.is_some_and(|status| status.turns > 0 && status.worker == identity)
            || (spawned.digest == self.view.digest
                && machine.write_guard(&self.view).is_err()
                && self.worker_lock_held())
    }

    fn worker_lock_held(&self) -> bool {
        let path = self.context.machine.lock_root().join("fgosd.lock");
        matches!(probe(&Resource::new("fgosd", path)), Ok(Probe::Held))
    }

    /// Remember a new binary that did not come up. The guard's own is never rejected: it has nothing to prefer
    /// over itself.
    fn reject(&mut self, digest: String) {
        if digest != self.view.digest && !self.bad.contains(&digest) {
            log(&self.context.machine, &format!("{digest} did not come up"));
            self.bad.push(digest);
        }
    }

    fn died(&mut self, how: String) {
        log(&self.context.machine, &format!("worker ended: {how}"));
        self.view.last_death_at = Some(now_text());
        self.view.last_death = Some(how);
        let _ = self.context.machine.write_guard(&self.view);
    }

    /// Become the installed file, keeping the lock until that has succeeded. Returns only on failure.
    #[cfg(unix)]
    fn take_over(&self, lock: Handle, _digest: &str) -> Handle {
        use std::os::unix::process::CommandExt;
        // The lock's descriptor closes on exec, so it is free for the new image exactly when exec succeeded.
        let replace = || -> std::io::Result<()> {
            let program = image::own_path()?;
            Err(std::process::Command::new(program)
                .arg("guard")
                .arg("--home")
                .arg(&self.context.home)
                .exec())
        };
        let error = replace().err();
        log(
            &self.context.machine,
            &format!("takeover failed: {error:?}"),
        );
        lock
    }

    /// Windows has no `exec`: release the lock, start the new guard and end once `guard.json` shows it.
    #[cfg(windows)]
    fn take_over(&self, lock: Handle, digest: &str) -> Handle {
        use fgos_process::control::{signal_by_identity, Signal};

        let machine = &self.context.machine;
        drop(lock);
        let log_path = image::log_path(machine);
        let started = image::own_path().and_then(|program| {
            let argv = [
                program.into_os_string(),
                "guard".into(),
                "--home".into(),
                self.context.home.clone().into_os_string(),
            ];
            fgos_process::spawn_detached(&argv, &machine.dir(), &[], &[], Some(&log_path))
        });
        match started {
            Ok(pid) => {
                let identity = facts::identity_of(ProcId(pid));
                let until = now_ms() + LOCK_WAIT_MS;
                while now_ms() < until {
                    let shown = machine.read_guard().ok().flatten();
                    if shown.is_some_and(|g| g.process.pid == pid && g.digest == digest) {
                        std::process::exit(0);
                    }
                    std::thread::sleep(STARTING_LOOK);
                }
                if let Some(identity) = identity {
                    signal_by_identity(&identity, Signal::Kill);
                }
            }
            Err(error) => log(machine, &format!("takeover failed: {error}")),
        }
        let lock = match image::lock(machine, "fgosd-guard", LOCK_WAIT_MS) {
            Ok(lock) => lock,
            // Another guard has it: this one has nothing left to keep.
            Err(_) => std::process::exit(i32::from(EXIT_LOCK_HELD)),
        };
        let _ = machine.write_guard(&self.view);
        lock
    }
}

/// `SIGTERM`; on Windows the worker sees the wish or the replaced file itself, and is killed if it does not.
fn ask_to_stop(spawned: &Spawned) {
    #[cfg(unix)]
    if let Some(identity) = &spawned.identity {
        use fgos_process::control::{signal_by_identity, Signal};
        signal_by_identity(identity, Signal::Term);
    }
    #[cfg(not(unix))]
    let _ = spawned;
}

/// End the worker and reap it, so none is left behind by a guard that ends or becomes another file.
fn stop(mut spawned: Spawned) {
    ask_to_stop(&spawned);
    let limit = Duration::from_millis(STOP_LIMIT_MS);
    if !matches!(wait_any(&mut [&mut spawned.child], limit), Ok(true)) {
        let _ = spawned.child.kill();
    }
    let _ = wait_any(&mut [&mut spawned.child], limit);
}
