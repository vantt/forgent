//! Runs one [`Run`]: `fgos internal message-bus deliver` of the project's active release, the items on its standard
//! input, its answer lines reported as they come, because a merged receiver says `began` while it still works.

use crate::decide::{End, Run};
use crate::item::{channel, Flow, Reply};
use fgos_holder_lock::state_root::state_root_from;
use fgos_host_runtime::activation::activated_host_bin;
use fgos_process::spawn::{run_stoppable_lines, Outcome};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a delivery may take. A `notice` delivery runs the watcher and has no limit.
pub const LIMIT: Duration = Duration::from_secs(20);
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
    /// answer line as the child writes it. Setting `stop` ends the child at once.
    pub fn deliver(&self, run: &Run, stop: &AtomicBool, on_answer: impl FnMut(Reply)) -> End {
        self.run_child(run, limit_of(run), stop, on_answer)
    }

    /// [`Deliverer::deliver`] with the time limit named.
    pub fn deliver_within(
        &self,
        run: &Run,
        limit: Option<Duration>,
        on_answer: impl FnMut(Reply),
    ) -> End {
        self.run_child(run, limit, &AtomicBool::new(false), on_answer)
    }

    fn run_child(
        &self,
        run: &Run,
        limit: Option<Duration>,
        stop: &AtomicBool,
        mut on_answer: impl FnMut(Reply),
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
        let mut input = Vec::new();
        for item in &run.items {
            if serde_json::to_writer(&mut input, item).is_ok() {
                input.push(b'\n');
            }
        }
        let mut mismatch = false;
        let command = command(&bin, run, &env);
        let outcome = run_stoppable_lines(command, Some(&input), limit, stop, |line| {
            if let Ok(answer) = serde_json::from_slice::<Reply>(line) {
                on_answer(answer);
            } else {
                mismatch |= says_mismatch(line);
            }
        });
        // A stopped child did nothing wrong, so its directory is not left alone for it.
        if stop.load(Ordering::Relaxed) {
            return End::Done;
        }
        match outcome {
            Ok(Outcome::Exited(out)) if out.status.success() => End::Done,
            Ok(Outcome::Exited(out)) if mismatch && out.status.code() == Some(EXIT_MISMATCH) => {
                if let Ok(mut known) = self.no_door.lock() {
                    known.insert(bin);
                }
                End::NoDoor
            }
            _ => End::Failed,
        }
    }
}

/// A coalesced delivery is timed by the bus, which stops it; a query or a command has until its deadline.
fn limit_of(run: &Run) -> Option<Duration> {
    if channel(&run.channel).is_some_and(|row| row.flow == Flow::Coalesced) {
        return None;
    }
    let deadline = channel(&run.channel)
        .filter(|row| row.replies())
        .and_then(|_| run.items.iter().map(|item| item.deadline_ms).max());
    let Some(deadline) = deadline else {
        return Some(LIMIT);
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    Some(Duration::from_millis(deadline.saturating_sub(now)).max(LIMIT))
}

fn command(bin: &Path, run: &Run, env: &BTreeMap<String, String>) -> Command {
    let mut command = Command::new(bin.join(HOST_NAME));
    command
        .args(["internal", "message-bus", "deliver", "--channel"])
        .arg(&run.channel)
        .arg("--dir")
        .arg(&run.project.dir)
        .current_dir(&run.project.dir)
        .env_clear()
        .envs(env);
    command
}

/// The line a release without the delivery door prints: the host's own refusal of an unknown internal route.
fn says_mismatch(line: &[u8]) -> bool {
    serde_json::from_slice::<Value>(line)
        .is_ok_and(|value| value["code"] == "host-version-mismatch")
}
