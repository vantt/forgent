//! What the pack asks the fgOS host, through one door ([`ask`]): the state of an owner question, for
//! `authority declare --approved-by` and the plan check (the host's own verb `questions show <id> --json`), and the
//! plan check's referee and Identity reads. Every call runs on the project's activated host. Only a project with no ready activation (a dev host, a test) falls back to the host
//! that started the pack (`FGOS_HOST_BIN`): a caller-set `FGOS_HOST_BIN` never stands in for an activated release.

use crate::authority::declare::{Approvals, QuestionState};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The variable the host sets to its own binary when it starts the pack.
pub use fgos_host_runtime::child_env::HOST_BIN_VAR as HOST_BIN_ENV;

/// The host binary the pack asks: the project's activated host, else `FGOS_HOST_BIN` when the project has no ready
/// activation, else `host-missing`. `project` is the main checkout, which holds the activation.
pub fn host_bin(project: &Path, release_root: &Path) -> Result<PathBuf, String> {
    if fgos_host_runtime::activation::ready_activation(project).is_some() {
        return fgos_host_runtime::activation::activated_host_bin(project, release_root)
            .ok_or_else(|| {
                "host-missing: the project's activation names no executable host inside its release"
                    .to_owned()
            });
    }
    match std::env::var_os(HOST_BIN_ENV).filter(|value| !value.is_empty()) {
        Some(bin) => Ok(PathBuf::from(bin)),
        None => Err(format!(
            "host-missing: the project has no activated release and {HOST_BIN_ENV} is not set"
        )),
    }
}

/// The question store of the project at `root`, read through the host.
pub struct HostApprovals<'a> {
    /// The root the call acts on; `questions show` runs with `--dir` set to it.
    pub root: &'a Path,
    /// The main checkout of `root`, which holds the activation.
    pub project: &'a Path,
    /// The `<state root>/releases` store the activation must name a release of.
    pub release_root: PathBuf,
}

impl Approvals for HostApprovals<'_> {
    fn state(&self, question: &str) -> Result<QuestionState, String> {
        let host = host_bin(self.project, &self.release_root)?;
        let root = self.root.to_string_lossy();
        let output = ask(
            &host,
            &["questions", "show", question, "--dir", &root, "--json"],
            self.root,
        )?;
        if !output.status.success() {
            let said = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            if said.contains("question-unknown") {
                return Ok(QuestionState::Unknown);
            }
            return Err(format!("questions show {question}: {}", said.trim()));
        }
        let envelope: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|error| format!("questions show {question}: not an envelope: {error}"))?;
        let shown = &envelope["data"]["question"];
        state_of(
            shown["state"].as_str().unwrap_or_default(),
            !shown["answer"].is_null(),
        )
        .ok_or_else(|| {
            format!(
                "questions show {question}: unknown state {}",
                shown["state"]
            )
        })
    }
}

/// One call of the host binary `host` with `args`, run in `cwd` with no stdin: its output whatever its exit, or why it
/// could not start.
pub fn ask(host: &Path, args: &[&str], cwd: &Path) -> Result<Output, String> {
    Command::new(host)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("{}: {error}", host.display()))
}

/// The approval state of a shown question. `show` prints an acked question without an answer as `defaulted`; an
/// acked one with an answer still carries it.
fn state_of(state: &str, has_answer: bool) -> Option<QuestionState> {
    Some(match state {
        "open" | "defaulted" => QuestionState::Open,
        "answered" => QuestionState::Answered,
        "acked" if has_answer => QuestionState::Answered,
        "acked" => QuestionState::Open,
        "cancelled" => QuestionState::Cancelled,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_acked_question_with_an_answer_is_answered_and_an_open_defaulted_or_unanswered_ack_is_not()
    {
        assert_eq!(state_of("answered", true), Some(QuestionState::Answered));
        assert_eq!(state_of("acked", true), Some(QuestionState::Answered));
        assert_eq!(state_of("acked", false), Some(QuestionState::Open));
        assert_eq!(state_of("defaulted", false), Some(QuestionState::Open));
        assert_eq!(state_of("open", false), Some(QuestionState::Open));
        assert_eq!(state_of("cancelled", false), Some(QuestionState::Cancelled));
        assert_eq!(
            state_of("snoozed", false),
            None,
            "an unknown state is no state"
        );
    }
}
