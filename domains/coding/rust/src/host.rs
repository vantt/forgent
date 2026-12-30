//! What the pack asks the fgOS host, through one door ([`ask`]): the state of an owner question and the status of a
//! discussion, for
//! `authority declare --approved-by` and the plan check (the host's own verb `questions show <id> --json`), and the
//! plan check's referee and Identity reads. Every call runs on the project's activated host. Only a project with no ready activation (a dev host, a test) falls back to the host
//! that started the pack (`FGOS_HOST_BIN`): a caller-set `FGOS_HOST_BIN` never stands in for an activated release.

use crate::authority::declare::{Approvals, DecisionState, QuestionState};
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
        let root = self.root.to_string_lossy();
        let output = self.run(&["questions", "show", question, "--dir", &root, "--json"])?;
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
        let data = answer_data(&output.stdout)
            .map_err(|error| format!("questions show {question}: not JSON: {error}"))?;
        let shown = &data["question"];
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

    fn decision(&self, discussion: &str, decision: &str) -> Result<DecisionState, String> {
        let Some(found) = self.find_discussion(discussion)? else {
            return Ok(DecisionState::Unknown);
        };
        // The record is keyed by the short id; some were written under the full directory name.
        let status = match self.discussion_status(&found.short)? {
            Some(status) => Some(status),
            None => self.discussion_status(&found.dir_name)?,
        };
        match status.as_deref() {
            None => return Ok(DecisionState::Unknown),
            Some("settled") => {}
            Some(_) => return Ok(DecisionState::NotSettled),
        }
        Ok(if section_four_holds(&found.text, decision) {
            DecisionState::Settled
        } else {
            DecisionState::Unknown
        })
    }
}

/// The one discussion a given id (short `ds-<id>` or full directory name) names.
struct FoundDiscussion {
    /// The short id: the `id:` of its DISCUSSION.md, else the first two dash segments of the directory name.
    short: String,
    dir_name: String,
    text: String,
}

/// The first two dash segments of `name`: `ds-<id>` of `ds-<id>-<slug>`.
fn short_id(name: &str) -> String {
    name.splitn(3, '-').take(2).collect::<Vec<_>>().join("-")
}

/// The `id:` of the frontmatter of a DISCUSSION.md.
fn frontmatter_id(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    lines
        .take_while(|line| line.trim() != "---")
        .find_map(|line| line.strip_prefix("id:"))
        .map(|id| id.trim().trim_matches(|c| c == '"' || c == '\'').to_owned())
        .filter(|id| !id.is_empty())
}

impl HostApprovals<'_> {
    /// One call of the project's host with `args`, run in the root.
    fn run(&self, args: &[&str]) -> Result<Output, String> {
        let host = host_bin(self.project, &self.release_root)?;
        ask(&host, args, self.root)
    }

    /// The status fact of `discussion:<id>` in the work-item record; `None` when the record has no such item.
    fn discussion_status(&self, discussion: &str) -> Result<Option<String>, String> {
        let address = format!("discussion:{discussion}");
        let output = self.run(&["backlog", "show", &address, "--json"])?;
        if !output.status.success() {
            let said = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            if said.contains("unknown-item") {
                return Ok(None);
            }
            return Err(format!("backlog show {address}: {}", said.trim()));
        }
        let data = answer_data(&output.stdout)
            .map_err(|error| format!("backlog show {address}: not JSON: {error}"))?;
        Ok(data["status"].as_str().map(str::to_owned))
    }

    /// The one directory of the discussions directory (the one the convention door names) whose name is
    /// `discussion` or starts with `<discussion>-`; `None` when there is no such directory with a DISCUSSION.md,
    /// or more than one.
    fn find_discussion(&self, discussion: &str) -> Result<Option<FoundDiscussion>, String> {
        // The door is asked with the short id only, to learn the directory; a full name is refused as missing-id.
        let output = self.run(&[
            "convention",
            "path",
            "--kind",
            "discussion",
            "--type",
            &short_id(discussion),
            "--slug",
            "x",
            "--json",
        ])?;
        let data = answer_data(&output.stdout)
            .map_err(|error| format!("convention path discussion: {error}"))?;
        let path = data["path"]
            .as_str()
            .ok_or("convention path discussion: no path in the answer")?;
        let Some(parent) = Path::new(path).parent().and_then(Path::parent) else {
            return Err(format!("convention path discussion: odd path {path}"));
        };
        let prefix = format!("{discussion}-");
        let Ok(entries) = std::fs::read_dir(self.root.join(parent)) else {
            return Ok(None);
        };
        let mut found = entries
            .flatten()
            .filter(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                name == discussion || name.starts_with(&prefix)
            })
            .map(|entry| {
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    entry.path().join("DISCUSSION.md"),
                )
            })
            .filter(|(_, file)| file.is_file());
        let (Some((dir_name, file)), None) = (found.next(), found.next()) else {
            return Ok(None);
        };
        let text = std::fs::read_to_string(&file)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        let short = frontmatter_id(&text).unwrap_or_else(|| short_id(&dir_name));
        Ok(Some(FoundDiscussion {
            short,
            dir_name,
            text,
        }))
    }
}

/// Whether `text` (a DISCUSSION.md) holds `decision` as the first cell of a row of the table under its section 4
/// heading, "Quyết định đã chốt", up to the next `## ` heading.
fn section_four_holds(text: &str, decision: &str) -> bool {
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            in_section = line.starts_with("## 4.") && line.contains("Quyết định đã chốt");
        } else if in_section {
            let first = line
                .trim()
                .strip_prefix('|')
                .and_then(|rest| rest.split('|').next())
                .map(str::trim);
            if first == Some(decision) {
                return true;
            }
        }
    }
    false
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

/// The data of one `--json` answer of the host. A verb the host runs itself prints the `fgos.v1` envelope; a verb
/// forwarded through a confined head's request socket prints the bare data. Both read the same here.
pub fn answer_data(stdout: &[u8]) -> serde_json::Result<serde_json::Value> {
    let mut answer: serde_json::Value = serde_json::from_slice(stdout)?;
    Ok(if answer["contract"] == "fgos.v1" {
        answer["data"].take()
    } else {
        answer
    })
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

    #[test]
    fn a_decision_counts_only_as_the_first_cell_of_a_row_under_section_four() {
        let text = "## 3. Vấn đề\n\n| D7 | not here |\n\n## 4. Quyết định đã chốt\n\n| ID | Decision |\n|----|----|\n| D1 | one, see D2 |\n| D-ADR0101 | two |\n\n## 5. Q&A log\n\n| D3 | later |\n";
        assert!(section_four_holds(text, "D1"));
        assert!(section_four_holds(text, "D-ADR0101"));
        assert!(!section_four_holds(text, "D2"), "only mentioned in a cell");
        assert!(!section_four_holds(text, "D7"), "before section 4");
        assert!(!section_four_holds(text, "D3"), "after section 4");
    }
}
