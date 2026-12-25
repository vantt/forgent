//! The worker's parts: each is kept by the rules the guard keeps its worker by ([`Supervisor`]), started
//! through the process door the pulses use and looked at without ever waiting for it.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::path::PathBuf;
use std::time::Duration;

use fgos_fgosd::decide::{Act, Child, Exit, Seen, Supervisor, Worker};
use fgos_fgosd::files::{PartStatus, Wanted};
use fgos_fgosd::parts::{Part, PARTS, PART_STOP_LIMIT_MS, READY};
use fgos_process::control::{signal_by_identity, Signal};
use fgos_process::facts::{self, ProcTuple};
use fgos_process::supervised::{spawn_supervised, wait_any, SupervisedChild, SupervisedSpawn};
use fgos_process::ProcId;

use crate::image::{self, log, now_ms, now_text, Watched};
use crate::{Context, EXIT_LOCK_HELD};

/// Between two looks at a part that is not up yet.
pub const STARTING_LOOK: Duration = Duration::from_millis(100);
/// A part's output longer than this is emptied.
const OUTPUT_CAP: u64 = 64 * 1024;

struct Kept {
    part: &'static Part,
    program: Option<Watched>,
    output: PathBuf,
    rules: Supervisor,
    child: Option<SupervisedChild>,
    identity: Option<ProcTuple>,
    ready: bool,
    started: u64,
    /// A part an earlier worker left running, and since when. Its input closed with that worker.
    left: Option<(ProcTuple, u64)>,
    view: PartStatus,
}

pub struct Keeper {
    parts: Vec<Kept>,
}

impl Keeper {
    pub fn restore(context: &Context, boot_id: &Option<String>) -> Self {
        let status = context
            .machine
            .read_status()
            .ok()
            .flatten()
            .filter(|status| status.boot_id == *boot_id)
            .unwrap_or_default();
        let beside = image::own_path()
            .ok()
            .and_then(|path| Some(path.parent()?.to_path_buf()));
        let parts = PARTS
            .iter()
            .map(|part| {
                let file =
                    PathBuf::from(part.program).with_extension(std::env::consts::EXE_EXTENSION);
                let left = status
                    .parts
                    .get(part.name)
                    .and_then(|row| row.process.as_ref())
                    .and_then(|recorded| {
                        let identity = facts::identity_of(ProcId(recorded.pid))?;
                        (identity.start_time == recorded.start_time).then_some((identity, now_ms()))
                    });
                Kept {
                    part,
                    program: beside.as_ref().map(|dir| Watched::new(dir.join(file))),
                    output: context
                        .machine
                        .dir()
                        .join("parts")
                        .join(format!("{}.log", part.name)),
                    rules: Supervisor::stopping_within(PART_STOP_LIMIT_MS),
                    child: None,
                    identity: None,
                    ready: false,
                    started: 0,
                    left,
                    view: PartStatus::default(),
                }
            })
            .collect();
        Self { parts }
    }

    /// One turn of every part; answers how long the loop may sleep, in milliseconds.
    pub fn turn(&mut self, context: &Context, now: u64) -> u64 {
        self.parts
            .iter_mut()
            .map(|kept| kept.turn(context, now))
            .min()
            .unwrap_or(u64::MAX)
    }

    pub fn starting(&self) -> bool {
        self.parts
            .iter()
            .any(|kept| kept.child.is_some() && !kept.ready)
    }

    pub fn children(&mut self) -> impl Iterator<Item = &mut SupervisedChild> {
        self.parts.iter_mut().filter_map(|kept| kept.child.as_mut())
    }

    pub fn view(&self) -> BTreeMap<String, PartStatus> {
        self.parts
            .iter()
            .map(|kept| (kept.part.name.to_owned(), kept.view.clone()))
            .collect()
    }

    /// Ask every part to stop, and end what has not stopped in time. The one wait for a part, at the worker's end.
    pub fn stop_all(&mut self) {
        let asked = now_ms();
        let mut children: Vec<&mut SupervisedChild> = self.children().collect();
        for child in &mut children {
            child.close_input();
        }
        let running = |child: &mut &mut SupervisedChild| !matches!(child.try_wait(), Ok(Some(_)));
        children.retain_mut(running);
        while !children.is_empty() && now_ms() < asked + PART_STOP_LIMIT_MS {
            let left = Duration::from_millis((asked + PART_STOP_LIMIT_MS).saturating_sub(now_ms()));
            if wait_any(&mut children, left).is_err() {
                break;
            }
            children.retain_mut(running);
        }
        for child in children {
            let _ = child.kill();
        }
    }
}

impl Kept {
    fn turn(&mut self, context: &Context, now: u64) -> u64 {
        let digest = self.program.as_mut().and_then(Watched::digest);
        if let Some((identity, since)) = &self.left {
            if facts::identity_of(identity.pid).as_ref() == Some(identity) {
                // No second one beside it; it was asked to stop when its worker went.
                if now >= since + PART_STOP_LIMIT_MS {
                    signal_by_identity(identity, Signal::Kill);
                }
                self.view.state = "stopping".into();
                self.view.process = Some(image::process_ref(identity));
                return 100;
            }
            self.left = None;
        }

        let child = match &mut self.child {
            None => Child::None,
            Some(child) => match child.try_wait() {
                Ok(Some(status)) => {
                    let held = status.code() == Some(i32::from(EXIT_LOCK_HELD));
                    self.died(context, status.to_string());
                    Child::Exited(if held { Exit::LockHeld } else { Exit::Failed })
                }
                _ => {
                    if !self.ready {
                        self.ready = says_ready(&self.output);
                    }
                    Child::Alive { ready: self.ready }
                }
            },
        };
        let wanted = Wanted::default();
        let (acts, wake) = self.rules.decide(
            Seen {
                wanted: &wanted,
                own_file: digest.as_deref(),
                child,
                lock_held: false,
            },
            now,
        );
        let name = self.part.name;
        for act in acts {
            match act {
                Act::Spawn => self.spawn(context),
                Act::AskStop => {
                    if let Some(child) = &mut self.child {
                        child.close_input();
                    }
                }
                Act::Kill => {
                    if let Some(child) = &mut self.child {
                        let _ = child.kill();
                    }
                }
                Act::ReportCannotStop => {
                    log(&context.machine, &format!("{name}: cannot be stopped"))
                }
                Act::ReportFailing => log(&context.machine, &format!("{name}: keeps failing")),
            }
        }
        if std::fs::metadata(&self.output).is_ok_and(|meta| meta.len() > OUTPUT_CAP) {
            // The part appends, so it goes on at the new end.
            let _ = OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(&self.output);
        }

        self.view.process = self.identity.as_ref().map(image::process_ref);
        self.view.state = match self.rules.worker() {
            Worker::Off if digest.is_none() => "missing",
            Worker::Off => "off",
            Worker::Starting { .. } if self.ready => "ready",
            Worker::Starting { .. } => "starting",
            Worker::Ready { .. } => "ready",
            Worker::Stopping { .. } => "stopping",
            Worker::Waiting { .. } => "waiting",
            Worker::CannotStop => "cannot-stop",
        }
        .into();
        if self.view.state == "missing" {
            self.view.reason = Some("the program file is missing".into());
        } else if self.view.state == "ready" {
            self.view.reason = None;
        }
        wake
    }

    fn spawn(&mut self, context: &Context) {
        if self.started > 0 {
            self.view.restarts += 1;
        }
        self.started += 1;
        self.ready = false;
        let spawned = self.start(context);
        match spawned {
            Ok(child) => {
                self.identity = facts::identity_of_child(ProcId(child.id()));
                self.child = Some(child);
            }
            // With no child, the next turn reads this as a failed start.
            Err(error) => {
                let line = format!("could not be started: {error}");
                log(&context.machine, &format!("{}: {line}", self.part.name));
                self.view.reason = Some(line);
            }
        }
    }

    fn start(&self, context: &Context) -> std::io::Result<SupervisedChild> {
        let program = self
            .program
            .as_ref()
            .ok_or_else(|| std::io::Error::other("fgosd does not know its own directory"))?;
        if let Some(dir) = self.output.parent() {
            std::fs::create_dir_all(dir)?;
        }
        File::create(&self.output)?;
        let output = OpenOptions::new().append(true).open(&self.output)?;
        let mut argv = vec![program.path.clone().into_os_string()];
        argv.extend(self.part.args.iter().map(Into::into));
        spawn_supervised(&SupervisedSpawn {
            argv,
            cwd: context.machine.dir(),
            env: std::env::vars_os().collect(),
            output: Some(&output),
            input: true,
        })
    }

    fn died(&mut self, context: &Context, how: String) {
        log(
            &context.machine,
            &format!("{} ended: {how}", self.part.name),
        );
        self.child = None;
        self.identity = None;
        self.ready = false;
        self.view.last_death_at = Some(now_text());
        self.view.last_death = Some(how);
        self.view.reason = output_of(&self.output)
            .lines()
            .rev()
            .find(|line| !line.is_empty() && *line != READY)
            .map(|line| line.chars().take(200).collect());
    }
}

fn output_of(file: &std::path::Path) -> String {
    fgos_durable_file::read_capped(file, 2 * OUTPUT_CAP)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

fn says_ready(output: &std::path::Path) -> bool {
    output_of(output).lines().any(|line| line == READY)
}
