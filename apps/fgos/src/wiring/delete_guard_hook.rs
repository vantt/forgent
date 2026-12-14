//! `fgos hook main-checkout-delete-guard [--format=agy] [--cli=codex]`: the PreToolUse hook of every shell tool
//! call. It reads each CLI's payload and answers in its protocol; the verdict is Git's
//! (`fgos_git::delete_guard`).
//!
//! Payloads: Claude Code and Codex send `{ tool_name, tool_input: { command }, cwd }` (Codex may send the command as
//! an argv array); the OMP and Pi extensions send the same shape; agy sends `{ toolCall: { name: 'run_command',
//! args: { CommandLine, Cwd } }, workspacePaths }` and reads a JSON decision on stdout. A refusal exits 2 with the
//! reason on stderr (stdout JSON for agy). The Codex hook row passes `--cli=codex`, which turns on the trap check for
//! a CLI that cannot pin its shell; agy is told by `--format=agy` (it runs its tool under bash).
//!
//! Fails open on an unreadable payload or a panic, like the other fgOS hooks: the guard must never become the
//! reason no shell command runs, and the `*-hook-wired` doctor rows never see an exit other than 0 or 2.
use fgos_git::delete_guard::{
    delete_guard_refusal, judge_delete_command, DeleteGuardCall, DeleteGuardVerdict,
};
use serde_json::Value;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

const SHELL_TOOLS: [&str; 6] = [
    "Bash",
    "bash",
    "shell",
    "exec_command",
    "local_shell",
    "run_command",
];
const STDIN_CAP: u64 = 8 * 1024 * 1024;

/// What the hook prints and exits with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookAnswer {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The process facts a call is judged with besides the payload.
pub struct HookEnv<'a> {
    pub cwd: &'a str,
    pub home: Option<&'a str>,
    pub project_dir: Option<&'a str>,
}

/// One shell tool call read from a payload.
struct ShellCall {
    agy: bool,
    cli: Option<String>,
    shell: Option<String>,
    tool: Option<String>,
    script: Option<String>,
    cwd: Option<String>,
}

fn is_shell_c_flag(text: &str) -> bool {
    text.len() > 1
        && text.starts_with('-')
        && text[1..].chars().all(|c| c.is_ascii_alphabetic())
        && text[1..].contains('c')
}

/// The script a shell tool runs: a string, or an argv whose `sh -c <script>` form is unwrapped.
fn script_of(command: &Value) -> Option<String> {
    if let Some(text) = command.as_str() {
        return Some(text.to_owned());
    }
    let parts: Vec<&str> = command
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()?;
    if parts.len() == 3 && parts.iter().position(|p| is_shell_c_flag(p)) == Some(1) {
        return Some(parts[2].to_owned());
    }
    Some(parts.join(" "))
}

fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

/// The shell a payload names: a per-call field, or the program of an argv such as `["zsh", "-lc", script]`.
fn shell_of(input: &Value) -> Option<String> {
    text(&input["shell"])
        .or_else(|| text(&input["shell_path"]))
        .or_else(|| {
            let argv = input["command"].as_array()?;
            let flag = argv.get(1).and_then(Value::as_str).unwrap_or("");
            is_shell_c_flag(flag)
                .then(|| argv.first().and_then(Value::as_str).map(str::to_owned))
                .flatten()
        })
}

fn flag_value<'a>(flags: &'a [String], name: &str) -> Option<&'a str> {
    flags
        .iter()
        .find_map(|f| f.strip_prefix(name))
        .filter(|v| !v.is_empty())
}

fn read_call(data: &Value, agy_format: bool, cli: Option<&str>) -> ShellCall {
    if agy_format || data.get("toolCall").is_some() {
        let args = &data["toolCall"]["args"];
        let cwd = text(&args["Cwd"]).or_else(|| {
            data["workspacePaths"]
                .get(0)
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
        return ShellCall {
            agy: true,
            cli: Some("agy".to_owned()),
            shell: shell_of(args),
            tool: data["toolCall"]["name"].as_str().map(str::to_owned),
            script: script_of(&args["CommandLine"]),
            cwd,
        };
    }
    let input = &data["tool_input"];
    ShellCall {
        agy: false,
        cli: cli.map(str::to_owned),
        shell: shell_of(input).or_else(|| text(&data["shell"])),
        tool: data["tool_name"].as_str().map(str::to_owned),
        script: script_of(&input["command"]),
        cwd: data["cwd"].as_str().map(str::to_owned),
    }
}

/// Answers one hook call over `payload`; `judge` is the verdict, a parameter so a panic in it can be proven to
/// allow the call.
pub fn answer_with(
    payload: &str,
    flags: &[String],
    env: &HookEnv<'_>,
    judge: impl FnOnce(&DeleteGuardCall<'_>) -> DeleteGuardVerdict,
) -> HookAnswer {
    let agy_format = flags.iter().any(|f| f == "--format=agy");
    let mut agy = agy_format;
    let verdict = serde_json::from_str::<Value>(payload)
        .ok()
        .and_then(|data| {
            let call = read_call(&data, agy_format, flag_value(flags, "--cli="));
            agy = call.agy;
            let script = call.script.filter(|_| {
                call.tool
                    .as_deref()
                    .is_some_and(|t| SHELL_TOOLS.contains(&t))
            })?;
            let cwd = call
                .cwd
                .filter(|c| !c.is_empty())
                .unwrap_or_else(|| env.cwd.to_owned());
            catch_unwind(AssertUnwindSafe(|| {
                judge(&DeleteGuardCall {
                    command: &script,
                    cwd: Some(Path::new(&cwd)),
                    home: env.home,
                    project_dir: env.project_dir,
                    cli: call.cli.as_deref(),
                    shell: call.shell.as_deref(),
                })
            }))
            .ok()
        });
    let refusal = verdict
        .filter(|v| v.blocked)
        .map(|v| delete_guard_refusal(&v.reasons));
    match (agy, refusal) {
        (true, refusal) => {
            let decision = match refusal {
                Some(reason) => serde_json::json!({ "decision": "deny", "reason": reason }),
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
            stderr: format!("{reason}\n"),
        },
        (false, None) => HookAnswer {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        },
    }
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
    let cwd = std::env::current_dir()
        .map(|c| c.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".to_owned());
    let home = std::env::var("HOME").ok();
    let project_dir = std::env::var("CLAUDE_PROJECT_DIR").ok();
    let env = HookEnv {
        cwd: &cwd,
        home: home.as_deref(),
        project_dir: project_dir.as_deref(),
    };
    let answer = answer_with(
        &String::from_utf8_lossy(&raw),
        &flags,
        &env,
        judge_delete_command,
    );
    let _ = std::io::stdout().write_all(answer.stdout.as_bytes());
    let _ = std::io::stderr().write_all(answer.stderr.as_bytes());
    std::process::exit(answer.exit_code)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENV: HookEnv<'static> = HookEnv {
        cwd: "/",
        home: None,
        project_dir: None,
    };

    fn panicking(_: &DeleteGuardCall<'_>) -> DeleteGuardVerdict {
        panic!("the verdict failed")
    }

    #[test]
    fn a_verdict_that_panics_allows_the_call_in_each_format() {
        let claude = r#"{"tool_name":"Bash","tool_input":{"command":"rm -rf .fgos"},"cwd":"/"}"#;
        let answer = answer_with(claude, &[], &ENV, panicking);
        assert_eq!(
            (
                answer.exit_code,
                answer.stdout.as_str(),
                answer.stderr.as_str()
            ),
            (0, "", "")
        );
        let agy = r#"{"toolCall":{"name":"run_command","args":{"CommandLine":"rm -rf .fgos"}},"workspacePaths":["/"]}"#;
        let answer = answer_with(agy, &["--format=agy".to_owned()], &ENV, panicking);
        assert_eq!(
            (answer.exit_code, answer.stdout.as_str()),
            (0, "{\"decision\":\"allow\"}\n")
        );
    }

    #[test]
    fn the_shell_comes_from_a_payload_field_or_the_program_of_an_argv() {
        let field = |v: Value| shell_of(&v);
        assert_eq!(
            field(serde_json::json!({ "shell": "/bin/zsh" })).as_deref(),
            Some("/bin/zsh")
        );
        assert_eq!(
            field(serde_json::json!({ "shell_path": "/bin/zsh" })).as_deref(),
            Some("/bin/zsh")
        );
        assert_eq!(
            field(serde_json::json!({ "command": ["zsh", "-lc", "ls"] })).as_deref(),
            Some("zsh")
        );
        assert_eq!(field(serde_json::json!({ "command": ["ls", "-la"] })), None);
        assert_eq!(
            script_of(&serde_json::json!(["bash", "-lc", "git clean -fdx"])).as_deref(),
            Some("git clean -fdx")
        );
        assert_eq!(
            script_of(&serde_json::json!(["ls", "-la", "x", "y"])).as_deref(),
            Some("ls -la x y")
        );
    }
}
