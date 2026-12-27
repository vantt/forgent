//! The one write into another project: a hold the owner placed, or its release, made in every other project `fgosd`
//! lists on this machine, by that project's own activated `fgos`. Nothing of another project is opened here, and no
//! allocator ever comes this way. Only those two verbs can be sent: the caller chooses the flags, never the verb.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use fgos_fgosd::files::{Machine, ProjectEntry};
use fgos_host_runtime::activation::activated_host_bin;
use fgos_process::spawn::{run_bounded_command, Outcome};
use serde_json::Value;

/// How long one write in another project may take.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sent {
    Hold,
    Release,
}

impl Sent {
    fn verb(self) -> &'static str {
        match self {
            Sent::Hold => "hold",
            Sent::Release => "release-hold",
        }
    }
}

/// How the write of one project went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub directory: PathBuf,
    /// None when it was written, else why not.
    pub why: Option<String>,
}

/// Why an answer that did not succeed says it failed: its own words, else the last line of its error stream.
fn said(stdout: &[u8], stderr: &[u8]) -> String {
    let message = serde_json::from_slice::<Value>(stdout)
        .ok()
        .and_then(|v| v["error"]["message"].as_str().map(str::to_owned));
    message.unwrap_or_else(|| {
        let text = String::from_utf8_lossy(stderr);
        let line = text.lines().rfind(|l| !l.trim().is_empty());
        line.unwrap_or("it gave no reason").to_owned()
    })
}

/// Runs `sent` by `host` in `directory`; `Err` says why it was not written.
fn send_hold_verb(
    host: &Path,
    directory: &Path,
    variables: BTreeMap<String, String>,
    sent: Sent,
    flags: &[String],
    timeout: Duration,
) -> Result<(), String> {
    let mut command = Command::new(host);
    command
        .args(["supervisor", sent.verb()])
        .args(flags)
        .arg("--json")
        .current_dir(directory);
    command.envs(variables);
    match run_bounded_command(command, None, timeout, |_| ()) {
        Ok(Outcome::Exited(output)) if output.status.success() => Ok(()),
        Ok(Outcome::Exited(output)) => Err(said(&output.stdout, &output.stderr)),
        _ => Err("it did not answer".to_owned()),
    }
}

/// [`send_hold_verb`] by the `fgos` the project at `directory` has activated; `None` when it has activated none.
fn send_by_activated(
    releases: &Path,
    directory: &Path,
    variables: BTreeMap<String, String>,
    sent: Sent,
    flags: &[String],
    timeout: Duration,
) -> Option<Result<(), String>> {
    let host = activated_host_bin(directory, releases)?;
    Some(send_hold_verb(
        &host, directory, variables, sent, flags, timeout,
    ))
}

/// Sends `sent` with `flags` to every project listed under `home` but the one at `main`.
pub fn write_elsewhere(
    home: &Path,
    releases: &Path,
    main: &Path,
    sent: Sent,
    flags: &[String],
    timeout: Duration,
) -> Vec<Written> {
    let (entries, problems) = Machine::of_home(home).read_entries();
    let canonical = |dir: &Path| dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let own = canonical(main);
    let mut written: Vec<Written> = Vec::new();
    for ProjectEntry {
        directory: listed,
        env,
        ..
    } in entries
    {
        let directory = canonical(&listed);
        if directory == own || written.iter().any(|w| w.directory == directory) {
            continue;
        }
        let why = match send_by_activated(releases, &listed, env, sent, flags, timeout) {
            Some(written) => written.err(),
            None => Some("no release is activated there".to_owned()),
        };
        written.push(Written { directory, why });
    }
    // A list file that cannot be used still stands for a project: it is named, never dropped.
    for problem in problems {
        written.push(Written {
            directory: problem.file,
            why: Some("its entry cannot be read".to_owned()),
        });
    }
    written
}
