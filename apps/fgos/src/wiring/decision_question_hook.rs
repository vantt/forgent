//! `fgos hook decision-question [--format=agy]`: the PreToolUse hook on every question tool call. It reads each
//! CLI's payload and answers in its protocol; the verdict is the questions crate's
//! (`fgos_questions::free_text::ask_verdict`).
//!
//! Payloads: Claude Code and Codex send `{ tool_name, tool_input, transcript_path }`; agy sends
//! `{ toolCall: { name, args }, workspacePaths }` and reads a JSON decision on stdout, so does any payload shaped
//! like agy's. A refusal exits 2 with `BLOCKED: <reason>` on stderr (stdout JSON for agy). The transcript a standard
//! payload names is read from its last 256 KiB: the analysis written in this turn counts toward the template.
//!
//! Fails open: an empty or unreadable payload allows the call, and so does a verdict that panics.
use fgos_questions::free_text::{ask_verdict, is_question_tool, text_of_this_turn};
use serde_json::Value;
use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

const STDIN_CAP: u64 = 8 * 1024 * 1024;
/// How much of a transcript's end the hook reads: the turn being judged is at its end.
const TRANSCRIPT_TAIL_BYTES: u64 = 256 * 1024;

/// What the hook prints and exits with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookAnswer {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The text of a transcript's last 256 KiB, or `None` when it cannot be read.
fn transcript_tail(path: &str) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let length = size.min(TRANSCRIPT_TAIL_BYTES);
    file.seek(SeekFrom::Start(size - length)).ok()?;
    let mut bytes = Vec::with_capacity(length as usize);
    file.take(length).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn answer(refusal: Option<String>, agy: bool) -> HookAnswer {
    match (agy, refusal) {
        (true, refusal) => {
            let decision = match refusal {
                Some(reason) => {
                    serde_json::json!({ "decision": "deny", "reason": format!("BLOCKED: {reason}") })
                }
                None => serde_json::json!({ "decision": "allow" }),
            };
            HookAnswer {
                exit_code: 0,
                stdout: format!("{decision}\n"),
                stderr: String::new(),
            }
        }
        (false, Some(reason)) => HookAnswer {
            exit_code: 2,
            stdout: String::new(),
            stderr: format!("BLOCKED: {reason}\n"),
        },
        (false, None) => HookAnswer {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        },
    }
}

/// Answers one hook call over `payload`; `judge` is the verdict over the tool name, its input and the turn's text,
/// a parameter so a panic in it can be proven to allow the call.
pub fn answer_with(
    payload: &str,
    flags: &[String],
    judge: impl FnOnce(Option<&str>, &Value, &str) -> Option<String>,
) -> HookAnswer {
    let agy_flag = flags.iter().any(|f| f == "--format=agy");
    let data = serde_json::from_str::<Value>(payload)
        .ok()
        .filter(Value::is_object);
    let Some(data) = data else {
        return answer(None, agy_flag);
    };
    let agy = agy_flag || data.get("toolCall").is_some();
    let (tool, input) = if agy {
        (&data["toolCall"]["name"], &data["toolCall"]["args"])
    } else {
        (&data["tool_name"], &data["tool_input"])
    };
    let empty = Value::Object(Default::default());
    let input = if input.is_object() { input } else { &empty };
    // Only a question is judged, so only a question's transcript is read.
    let transcript = (!agy && is_question_tool(tool.as_str()))
        .then(|| data["transcript_path"].as_str())
        .flatten()
        .filter(|p| !p.trim().is_empty());
    let turn = transcript
        .and_then(transcript_tail)
        .and_then(|tail| text_of_this_turn(&tail))
        .unwrap_or_default();
    let refusal =
        catch_unwind(AssertUnwindSafe(|| judge(tool.as_str(), input, &turn))).unwrap_or(None);
    answer(refusal, agy)
}

/// Reads the payload from stdin, answers in the call's protocol and ends the process.
pub fn main(args: &[OsString]) -> ! {
    let flags: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let mut raw = Vec::new();
    // An unreadable stdin is an empty payload, which allows.
    let _ = std::io::stdin().take(STDIN_CAP).read_to_end(&mut raw);
    let answer = answer_with(&String::from_utf8_lossy(&raw), &flags, ask_verdict);
    let _ = std::io::stdout().write_all(answer.stdout.as_bytes());
    let _ = std::io::stderr().write_all(answer.stderr.as_bytes());
    std::process::exit(answer.exit_code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panicking(_: Option<&str>, _: &Value, _: &str) -> Option<String> {
        panic!("the verdict failed")
    }

    #[test]
    fn a_verdict_that_panics_allows_the_call_in_each_format() {
        let standard = r#"{"tool_name":"AskUserQuestion","tool_input":{"questions":[]}}"#;
        let answer = answer_with(standard, &[], panicking);
        assert_eq!(
            (
                answer.exit_code,
                answer.stdout.as_str(),
                answer.stderr.as_str()
            ),
            (0, "", "")
        );
        let agy = r#"{"toolCall":{"name":"AskUserQuestion","args":{}},"workspacePaths":["/"]}"#;
        let answer = answer_with(agy, &[], panicking);
        assert_eq!(
            (answer.exit_code, answer.stdout.as_str()),
            (0, "{\"decision\":\"allow\"}\n")
        );
    }
}
