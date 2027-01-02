//! The person port: what this project asks of the person, and what every other project `fgosd` lists on this machine
//! asks, told by that project's own activated `fgos`. Nothing of another project is opened here, its store least of
//! all: it may run another release. Both reads change nothing and are bounded in time.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use fgos_fgosd::files::{Machine, ProjectEntry};
use fgos_host_runtime::activation::activated_host_bin;
use fgos_process::spawn::{run_bounded_command, Outcome};
use fgos_supervision::allocator::ports::{Person, PortError};
use fgos_supervision::allocator::snapshot::{PersonLoad, Project};
use serde_json::Value;

/// How long one read of another project may take.
pub const ASK_TIMEOUT: Duration = Duration::from_secs(20);

/// The projects of this machine.
pub struct Neighbours {
    /// This project. Its `working` is what the core counts itself; its `waiting` the open owner questions.
    pub own: Project,
    /// The main checkout of this project.
    pub main: PathBuf,
    /// The home `fgosd` keeps its list of projects under; none when the account names no home.
    pub home: Option<PathBuf>,
    /// The machine release store.
    pub releases: PathBuf,
    /// The machine state root, for reading the other projects' committed ids.
    pub state: PathBuf,
    pub timeout: Duration,
}

/// The `data` of one JSON answer of `host` run in the project of `entry`, with the variables its pulse runs with.
fn ask(host: &Path, entry: &ProjectEntry, args: &[&str], timeout: Duration) -> Option<Value> {
    let ProjectEntry { directory, env, .. } = entry;
    let mut command = Command::new(host);
    command.args(args).arg("--json").current_dir(directory);
    command.envs(env);
    let outcome = run_bounded_command(command, None, timeout, |_| ()).ok()?;
    let Outcome::Exited(output) = outcome else {
        return None;
    };
    if !output.status.success() {
        return None;
    }
    let answer: Value = serde_json::from_slice(&output.stdout).ok()?;
    Some(answer.get("data")?.clone())
}

impl Neighbours {
    /// The load of the project of `entry`: its open questions, and its entries with the person as its board counts
    /// them. `None` when either answer is missing: half an answer would be a guess.
    fn load(&self, entry: &ProjectEntry, id: &str) -> Option<PersonLoad> {
        let host = activated_host_bin(&entry.directory, &self.releases)?;
        let questions = ask(&host, entry, &["questions"], self.timeout)?;
        let waiting = questions["questions"]
            .as_array()?
            .iter()
            .filter(|q| q["state"] == "open")
            .count();
        let board = ask(
            &host,
            entry,
            // Only itself: a project asked by another asks no third one.
            &["supervisor", "board", "--own-project", "--limit", "1"],
            self.timeout,
        )?;
        let working = board["projects"]
            .as_array()?
            .iter()
            .find(|p| p["id"] == id && p["readable"] == true)?["working"]
            .as_u64()?;
        Some(PersonLoad {
            working: u32::try_from(working).ok()?,
            waiting: u32::try_from(waiting).ok()?,
        })
    }
}

/// A project that is named without an answer.
fn unanswered(id: String) -> Project {
    Project {
        id,
        load: None,
        place_request: None,
    }
}

impl Person for Neighbours {
    fn projects(&self) -> Result<Vec<Project>, PortError> {
        let mut projects = vec![self.own.clone()];
        let Some(home) = &self.home else {
            return Ok(projects);
        };
        let (entries, problems) = Machine::of_home(home).read_entries();
        let canonical = |dir: &Path| dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        let main = canonical(&self.main);
        for entry in entries {
            if canonical(&entry.directory) == main {
                continue;
            }
            let id = fgos_identity::project_info(&self.state, &entry.directory)
                .ok()
                .map(|p| p.id);
            let load = id.as_deref().and_then(|id| self.load(&entry, id));
            let id = id.unwrap_or(entry.stem);
            // Two checkouts of one project are one project.
            if !projects.iter().any(|p| p.id == id) {
                projects.push(Project {
                    load,
                    ..unanswered(id)
                });
            }
        }
        // A list file that cannot be used still stands for a project: it is named, never dropped.
        for problem in problems {
            if let Some(stem) = problem.file.file_stem() {
                projects.push(unanswered(stem.to_string_lossy().into_owned()));
            }
        }
        Ok(projects)
    }
}
