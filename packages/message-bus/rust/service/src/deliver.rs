//! Runs one [`Run`]: `fgos internal message-bus deliver` of the project's active release, the items on its standard
//! input, its answer lines reported as they come, because a merged receiver says `began` while it still works.

use crate::decide::{End, Run};
use crate::item::Answer;
use fgos_holder_lock::state_root::state_root_from;
use fgos_host_runtime::activation::activated_host_bin;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

/// How long a delivery may take. A `notice` delivery runs the watcher and has no limit.
pub const LIMIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(20);
/// How long output is still read once the child is gone: a process it left behind may hold the pipe open.
const PIPE_GRACE: Duration = Duration::from_secs(1);
/// The exit code of a host that does not speak the route it was asked for.
const EXIT_MISMATCH: i32 = 3;
/// The host's file name in a release's `bin/`.
const HOST_NAME: &str = if cfg!(windows) { "fgos.exe" } else { "fgos" };

/// The deliveries of this process. It remembers the releases that have no delivery door.
#[derive(Debug, Default)]
pub struct Deliverer {
    no_door: Mutex<HashSet<PathBuf>>,
}

impl Deliverer {
    /// Delivers `run` and returns how it ended; blocks for as long as the child runs. `on_answer` gets every
    /// answer line as the child writes it.
    pub fn deliver(&self, run: &Run, on_answer: impl FnMut(Answer)) -> End {
        let limit = (run.channel != "notice").then_some(LIMIT);
        self.deliver_within(run, limit, on_answer)
    }

    /// [`Deliverer::deliver`] with the time limit named.
    pub fn deliver_within(
        &self,
        run: &Run,
        limit: Option<Duration>,
        mut on_answer: impl FnMut(Answer),
    ) -> End {
        let mut env: BTreeMap<String, String> = std::env::vars_os()
            .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
            .collect();
        env.extend(run.project.env.clone());
        let releases = state_root_from(|key| env.get(key).cloned())
            .0
            .join("releases");
        let Some(bin) = activated_host_bin(&run.project.dir, &releases)
            .and_then(|host| Some(host.parent()?.to_path_buf()))
        else {
            return End::Failed;
        };
        // The directory names the release, so another activation is asked again.
        if self.no_door.lock().is_ok_and(|known| known.contains(&bin)) {
            return End::NoDoor;
        }
        let Ok(mut child) = start(&bin, run, &env) else {
            return End::Failed;
        };

        let mut input = Vec::new();
        for item in &run.items {
            if serde_json::to_writer(&mut input, item).is_ok() {
                input.push(b'\n');
            }
        }
        let stdin = child.stdin.take();
        thread::spawn(move || {
            if let Some(mut stdin) = stdin {
                // A child that exits without reading closes the pipe: its exit says what happened.
                let _ = stdin.write_all(&input);
            }
        });
        let (lines, received) = channel();
        let stdout = child.stdout.take();
        thread::spawn(move || {
            let Some(stdout) = stdout else { return };
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if lines.send(line).is_err() {
                    break;
                }
            }
        });

        let started = Instant::now();
        let mut exited: Option<Instant> = None;
        let mut mismatch = false;
        loop {
            match received.recv_timeout(POLL) {
                Ok(line) => {
                    if let Ok(answer) = serde_json::from_str::<Answer>(&line) {
                        on_answer(answer);
                    } else {
                        mismatch |= says_mismatch(&line);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if exited.is_none() && matches!(child.try_wait(), Ok(Some(_))) {
                exited = Some(Instant::now());
            }
            if exited.is_some_and(|at| at.elapsed() > PIPE_GRACE) {
                break;
            }
            if exited.is_none() && limit.is_some_and(|limit| started.elapsed() >= limit) {
                end(&mut child);
                return End::Failed;
            }
        }
        // Standard output closed; the child may still be on its way out.
        while matches!(child.try_wait(), Ok(None)) {
            if limit.is_some_and(|limit| started.elapsed() >= limit) {
                end(&mut child);
                return End::Failed;
            }
            thread::sleep(POLL);
        }
        match child.wait() {
            Ok(status) if status.success() => End::Done,
            Ok(status) if mismatch && status.code() == Some(EXIT_MISMATCH) => {
                if let Ok(mut known) = self.no_door.lock() {
                    known.insert(bin);
                }
                End::NoDoor
            }
            _ => End::Failed,
        }
    }
}

fn start(bin: &Path, run: &Run, env: &BTreeMap<String, String>) -> std::io::Result<Child> {
    let mut command = Command::new(bin.join(HOST_NAME));
    command
        .args(["internal", "message-bus", "deliver", "--channel"])
        .arg(&run.channel)
        .arg("--dir")
        .arg(&run.project.dir)
        .current_dir(&run.project.dir)
        .env_clear()
        .envs(env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.spawn()
}

fn end(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// The line a release without the delivery door prints: the host's own refusal of an unknown internal route.
fn says_mismatch(line: &str) -> bool {
    serde_json::from_str::<Value>(line).is_ok_and(|value| value["code"] == "host-version-mismatch")
}
