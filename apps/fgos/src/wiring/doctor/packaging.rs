//! The packaging doctor rows: what the install gave this machine and this project. Hook wiring of the five agent
//! CLIs (`agent_hooks`), the reports on a person's own agent config (`agent_config`; reports only, the one verb
//! that writes it is `wire-agents`), the project launcher, the version the build shows, the tools `fgctl init`
//! and the confinement rely on, and the global `fgos` path cache.
//!
//! Each row calls the packaging module that owns its job and words the answer; none re-derives a fact. The shim
//! probe of the hook rows runs inside `agent_hooks` through the process door (the project's own shim, never Node).

use super::{judged, project_root_refusal, Rows};
use crate::wiring::process_env;
use fgos_distribution::agent_config::{
    check_agy_permissions_configured, check_claude_plugin_marketplace, check_mailbox_claude_accept,
    claude_user_settings, program_on_path,
};
use fgos_distribution::agent_hooks::{
    check_hook, check_shell_pins, find_duplicate_hooks, install_hook, install_message,
    mailbox_opt_in, remove_owned_duplicate_hooks, BoundedRunner, DuplicateHooks, HookCheck,
    ProbeMemo,
};
use fgos_distribution::bin_cache::refresh_global_bin_cache;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome, RowResult};
use fgos_distribution::launcher::{
    check_project_launcher, fix_project_launcher, source_checkout, LauncherCheck, SearchPath,
};
use fgos_distribution::rc_lines::{dead_source_lines, detect_rc_files};
use fgos_distribution::release_rows::{
    check_activation_matches_pin, check_active_release_matches_checkout, check_payload_present,
    check_rust_host_binary_present, check_rust_host_target_supported, ReleaseEnv,
};
use fgos_distribution::{resolve_git_commit, resolve_package_version, resolve_product_root};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const ROWS: &[&str] = &[
    "cli-version-visible",
    "project-fgos-launcher",
    "dispatch-decide-hook-wired",
    "codex-hook-wired",
    "agy-hook-wired",
    "omp-hook-wired",
    "pi-hook-wired",
    "agent-hooks-not-duplicated",
    "agent-shell-pinned",
    "agy-permissions-configured",
    "curl-available",
    "bwrap-available",
    "compile-cache-tool",
    "test-runner-tool",
    "strace-available",
    "mailbox-claude-accept",
    "claude-plugin-marketplace",
    "rust-host-binary-present",
    "rust-host-target-supported",
    "payload-present",
    "active-release-matches-checkout",
    "activation-matches-pin",
    "shell-rc-source-lines-live",
    "outside-instruction-text",
];

pub const FIXES: &[&str] = &[
    "project-fgos-launcher",
    "dispatch-decide-hook-wired",
    "codex-hook-wired",
    "agy-hook-wired",
    "omp-hook-wired",
    "pi-hook-wired",
    "agent-hooks-not-duplicated",
    "bin-discovery-cache",
];

/// The hook row (and its install fix) of each agent CLI.
const HOOK_ROWS: [(&str, &str); 5] = [
    ("claude", "dispatch-decide-hook-wired"),
    ("codex", "codex-hook-wired"),
    ("agy", "agy-hook-wired"),
    ("omp", "omp-hook-wired"),
    ("pi", "pi-hook-wired"),
];

pub(super) fn cli_of_hook_row(id: &str) -> Option<&'static str> {
    HOOK_ROWS
        .iter()
        .find(|(_, row)| *row == id)
        .map(|(cli, _)| *cli)
}

/// The hook-row fix that rewrites a CLI's shell pin.
fn hook_row_of_cli(cli: &str) -> &'static str {
    HOOK_ROWS
        .iter()
        .find(|(name, _)| *name == cli)
        .map(|(_, row)| *row)
        .unwrap_or_else(|| panic!("no hook row for CLI {cli}"))
}

/// The fix field of a shell pin row whose failures only a person can repair.
const SHELL_PIN_BY_HAND: &str =
    "repair the shell pin by hand as the message says; `fgos doctor --fix` leaves it in place";

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: FIXES,
    judge,
    fix,
};

fn var(env: &[(String, String)], key: &str) -> Option<String> {
    env.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
}

fn home_of(env: &[(String, String)]) -> Option<PathBuf> {
    fgos_config::machine::home_dir(|key| var(env, key))
}

/// What a row says when the agent-config readers have no home directory to read under.
fn no_home(what: &str) -> RowOutcome {
    judged(
        false,
        format!("{}; {what}", fgos_config::machine::home_unset_message()),
    )
}

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    let env = process_env();
    // The rows of one call share the shim probes of the hook rows: each distinct probe runs once.
    let memo = ProbeMemo::default();
    ids.iter()
        .map(|id| {
            timed(|| match *id {
                "cli-version-visible" => version_row(),
                "project-fgos-launcher" => launcher_row(&env),
                id if cli_of_hook_row(id).is_some() => {
                    agent_hook_row(root, cli_of_hook_row(id).unwrap(), &env, &memo)
                }
                "agent-hooks-not-duplicated" => duplicate_hooks_row(root),
                "agent-shell-pinned" => shell_pinned_row(root, &env),
                "agy-permissions-configured" => agy_permissions_row(&env),
                "curl-available" => curl_row(&env),
                "bwrap-available" => bwrap_row(&env),
                "compile-cache-tool" => compile_cache_row(root, &env),
                "test-runner-tool" => test_runner_row(root, &env),
                "strace-available" => strace_row(cfg!(target_os = "linux"), &env),
                "mailbox-claude-accept" => mailbox_accept_row(root, &env),
                "claude-plugin-marketplace" => {
                    let check = check_claude_plugin_marketplace(&env, &BoundedRunner);
                    judged(check.passed, check.message)
                }
                "rust-host-binary-present" => release_row(root, check_rust_host_binary_present),
                "rust-host-target-supported" => RowOutcome::Judged(
                    check_rust_host_target_supported(std::env::consts::OS, std::env::consts::ARCH),
                ),
                "payload-present" => release_row(root, check_payload_present),
                "active-release-matches-checkout" => {
                    release_row(root, check_active_release_matches_checkout)
                }
                "activation-matches-pin" => RowOutcome::Judged(check_activation_matches_pin(root)),
                "shell-rc-source-lines-live" => shell_rc_row(&env),
                "outside-instruction-text" => outside_text_row(root),
                other => unreachable!("packaging group asked for row {other}"),
            })
        })
        .collect()
}

fn fix(root: &Path, ids: &[&str]) -> Vec<FixResult> {
    let env = process_env();
    ids.iter()
        .map(|id| match *id {
            "project-fgos-launcher" => launcher_fix(id, &env),
            id if cli_of_hook_row(id).is_some() => {
                agent_hook_fix(root, id, cli_of_hook_row(id).unwrap())
            }
            "agent-hooks-not-duplicated" => duplicate_hooks_fix(root, id),
            "bin-discovery-cache" => bin_cache_fix(id, &env),
            other => unreachable!("packaging group asked for fix {other}"),
        })
        .collect()
}

/// A fix that answers `{ fixed, message }` says nothing about `changed`, as its report entry always did.
fn said(id: &str, message: String) -> FixResult {
    FixResult {
        id: id.to_owned(),
        changed: None,
        message: Some(message),
    }
}

// cli-version-visible ----------------------------------------------------------------------------------------

/// The running build's own version and commit made legible on demand: the first thing to compare when a verb
/// answers differently from what its source says. The commit is read only where the build sits in a checkout.
fn version_row() -> RowOutcome {
    version_text(&resolve_package_version(), resolve_git_commit().as_deref())
}

fn version_text(version: &str, commit: Option<&str>) -> RowOutcome {
    if version.is_empty() {
        return judged(false, "the build did not resolve a package version");
    }
    let commit = commit.map_or(
        " (no git commit -- not a git checkout)".to_owned(),
        |commit| format!(" ({commit})"),
    );
    judged(true, format!("fgos {version}{commit}"))
}

// The rows over the active release ------------------------------------------------------------------------------

/// One row over the active release and the checkout, judged with the process environment and directory.
fn release_row(root: &Path, check: fn(&Path, &ReleaseEnv) -> RowResult) -> RowOutcome {
    let process_cwd = std::env::current_dir().unwrap_or_default();
    RowOutcome::Judged(check(
        root,
        &ReleaseEnv {
            get: &|key| std::env::var(key).ok(),
            process_cwd: &process_cwd,
        },
    ))
}

// project-fgos-launcher ---------------------------------------------------------------------------------------

fn pathext_of(env: &[(String, String)]) -> String {
    var(env, "PATHEXT").unwrap_or_else(|| ".EXE;.CMD;.BAT".to_owned())
}

fn launcher_row(env: &[(String, String)]) -> RowOutcome {
    let path = var(env, "PATH").unwrap_or_default();
    let pathext = pathext_of(env);
    let search = SearchPath {
        path: &path,
        pathext: &pathext,
        windows: cfg!(windows),
    };
    let from_source = resolve_product_root().is_some_and(|root| source_checkout(&root));
    let LauncherCheck { passed, message } = check_project_launcher(search, from_source);
    judged(passed, message)
}

fn launcher_fix(id: &str, env: &[(String, String)]) -> FixResult {
    let path = var(env, "PATH").unwrap_or_default();
    let pathext = pathext_of(env);
    let search = SearchPath {
        path: &path,
        pathext: &pathext,
        windows: cfg!(windows),
    };
    match fix_project_launcher(search) {
        Ok(fixed) => said(id, fixed.message),
        Err(failure) => FixResult::done(id, false, failure.to_string()),
    }
}

// The hook rows and their fixes -------------------------------------------------------------------------------

fn agent_hook_row(
    root: &Path,
    cli: &str,
    env: &[(String, String)],
    memo: &ProbeMemo,
) -> RowOutcome {
    // Claude Code's table is read whether or not the project has a `.claude/` directory, so it reads the mailbox
    // opt-in through the config door, which refuses a project directory it cannot open: the row says so as its
    // failure. The other CLIs first look for their own directory and are not required without one.
    if cli == "claude" {
        if let Some(refusal) = project_root_refusal(root) {
            return judged(false, refusal);
        }
    }
    match check_hook(
        root,
        cli,
        &|key| std::env::var(key).ok(),
        env,
        &BoundedRunner,
        Some(memo),
    ) {
        Ok(HookCheck {
            passed, message, ..
        }) => judged(passed, message),
        Err(failure) => judged(false, failure.to_string()),
    }
}

/// The shell pin of every wired agent CLI. It fails, never warns: a missing pin or bash is the failure, and its
/// repair is the hook-row install fix of the CLI the message names.
fn shell_pinned_row(root: &Path, env: &[(String, String)]) -> RowOutcome {
    if let Some(refusal) = project_root_refusal(root) {
        return judged(false, refusal);
    }
    let HookCheck {
        passed,
        message,
        by_hand_only,
    } = check_shell_pins(root, env, &BoundedRunner, &hook_row_of_cli);
    // A pin only a person can repair must not carry the engine's `doctor --fix` pointer: that fix leaves it alone.
    match judged(passed, message) {
        RowOutcome::Judged(mut row) if by_hand_only => {
            row.fix_command = Some(SHELL_PIN_BY_HAND.to_owned());
            RowOutcome::Judged(row)
        }
        other => other,
    }
}

fn agent_hook_fix(root: &Path, id: &str, cli: &str) -> FixResult {
    if let Some(refusal) = project_root_refusal(root) {
        return FixResult::done(id, false, refusal);
    }
    match install_hook(root, cli, &|key| std::env::var(key).ok()) {
        Ok(result) => FixResult::done(id, result.written, install_message(cli, &result)),
        Err(failure) => FixResult::done(id, false, failure.to_string()),
    }
}

/// Hook registrations repeated under one event: fgOS's own extra copies fail the row (the fix removes them); copies
/// that belong to another tool only warn, since fgOS edits only the entries it wrote.
fn duplicate_hooks_row(root: &Path) -> RowOutcome {
    if let Some(refusal) = project_root_refusal(root) {
        return judged(false, refusal);
    }
    match find_duplicate_hooks(root) {
        Err(failure) => judged(false, failure.to_string()),
        Ok(found) if !found.owned.is_empty() => judged(
            false,
            format!(
                "fgOS hook registered more than once: {}{}",
                found.owned.join("; "),
                foreign_tail(&found)
            ),
        ),
        Ok(found) if !found.foreign.is_empty() => judged(
            true,
            format!(
                "warning: hooks of another tool are registered more than once (fgOS leaves them; remove the extra copies by hand or run that tool's own repair): {}",
                found.foreign.join("; ")
            ),
        ),
        Ok(_) => judged(true, "no hook is registered twice under one event"),
    }
}

fn foreign_tail(found: &DuplicateHooks) -> String {
    if found.foreign.is_empty() {
        String::new()
    } else {
        format!(
            "; another tool's, left for you to remove: {}",
            found.foreign.join("; ")
        )
    }
}

fn duplicate_hooks_fix(root: &Path, id: &str) -> FixResult {
    if let Some(refusal) = project_root_refusal(root) {
        return FixResult::done(id, false, refusal);
    }
    match remove_owned_duplicate_hooks(root) {
        Err(failure) => FixResult::done(id, false, failure.to_string()),
        Ok(done) => {
            let removed = if done.owned.is_empty() {
                "no fgOS hook was registered twice".to_owned()
            } else {
                format!("removed the extra copies of: {}", done.owned.join("; "))
            };
            let backup = if done.backups.is_empty() {
                String::new()
            } else {
                let names: Vec<String> = done
                    .backups
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect();
                format!("; backup: {}", names.join(", "))
            };
            said(id, format!("{removed}{backup}{}", foreign_tail(&done)))
        }
    }
}

/// Outside instruction text still in a project file: a pointer that warns and never fails; `fgos init` holds it.
fn outside_text_row(root: &Path) -> RowOutcome {
    match crate::wiring::outside_text::not_held_count(root) {
        Ok(0) => judged(
            true,
            "no outside instruction text is left in a project file",
        ),
        Ok(count) => judged(
            true,
            format!("warning: {count} outside units not held, run `fgos init`"),
        ),
        Err(why) => judged(
            true,
            format!("warning: the held outside text cannot be read: {why}"),
        ),
    }
}

/// Warns about each fgOS integration `source` line in a person's own rc files whose script is gone. Deleting a line
/// from a person's profile stays a human act, so the row names them and repairs nothing.
fn shell_rc_row(env: &[(String, String)]) -> RowOutcome {
    let Some(home) = home_of(env) else {
        return no_home("the shell rc files cannot be read");
    };
    let platform = if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let mut dead = Vec::new();
    for rc in detect_rc_files(&home, platform) {
        match dead_source_lines(&rc) {
            Ok(lines) => dead.extend(
                lines
                    .into_iter()
                    .map(|line| format!("{}: {line}", rc.display())),
            ),
            Err(failure) => {
                return judged(
                    true,
                    format!("warning: {} cannot be read: {failure}", rc.display()),
                )
            }
        }
    }
    if dead.is_empty() {
        return judged(
            true,
            "no shell rc file sources a missing fgOS integration script",
        );
    }
    judged(
        true,
        format!(
            "warning: {} shell rc line(s) source an fgOS integration script that no longer exists; delete them by hand: {}",
            dead.len(),
            dead.join("; ")
        ),
    )
}

// The reports on a person's own agent config -----------------------------------------------------------------

fn agy_permissions_row(env: &[(String, String)]) -> RowOutcome {
    let present = program_on_path("agy", env).is_some();
    let home = home_of(env);
    if present && home.is_none() {
        return no_home("agy's settings cannot be read");
    }
    let check = check_agy_permissions_configured(&home.unwrap_or_default(), present);
    judged(check.passed, check.message)
}

fn mailbox_accept_row(root: &Path, env: &[(String, String)]) -> RowOutcome {
    if let Some(refusal) = project_root_refusal(root) {
        return judged(false, refusal);
    }
    let opt_in = match mailbox_opt_in(root, &|key| std::env::var(key).ok()) {
        Ok(opt_in) => opt_in,
        Err(failure) => return judged(false, failure.to_string()),
    };
    // Where Claude Code keeps its settings is read from the environment alone; with no home and no
    // CLAUDE_CONFIG_DIR the row has nowhere to look, which only matters once the project opted in.
    let home = home_of(env);
    if home.is_none() && var(env, "CLAUDE_CONFIG_DIR").is_none_or(|dir| dir.is_empty()) {
        if opt_in != fgos_distribution::agent_hooks::MailboxOptIn::On {
            return judged(true, "mailbox is not enabled here; no accept needed");
        }
        return no_home("Claude Code's settings cannot be read");
    }
    let location = claude_user_settings(env, &home.unwrap_or_default());
    let check = check_mailbox_claude_accept(&location, &opt_in);
    judged(check.passed, check.message)
}

// curl-available and bwrap-available ------------------------------------------------------------------------

const TOOL_TIMEOUT: Duration = Duration::from_secs(15);

/// How one run of a tool on the search path ended, as the rows word it.
enum Ran {
    Ok,
    /// The name an OS error carries (`ENOENT`) or the line the Node CLI gave (`Command failed: ...`).
    Failed(String),
}

fn run_tool(program: &str, args: &[&str], env: &[(String, String)]) -> Ran {
    let command_line = format!("{program} {}", args.join(" "));
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    match fgos_process::spawn::run_bounded(program, &args, env, None, None, TOOL_TIMEOUT) {
        Ok(fgos_process::spawn::Outcome::Exited(out)) if out.status.success() => Ran::Ok,
        Ok(fgos_process::spawn::Outcome::Exited(_)) => {
            Ran::Failed(format!("Command failed: {command_line}"))
        }
        Ok(fgos_process::spawn::Outcome::TimedOut { .. }) => Ran::Failed(format!(
            "{command_line} did not finish within {} seconds",
            TOOL_TIMEOUT.as_secs()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ran::Failed("ENOENT".to_owned()),
        Err(error) => Ran::Failed(error.to_string()),
    }
}

/// `fgctl init` shells out to the system `curl` when it downloads a release. A machine that only ever installs
/// from a local path never needs it, so a missing curl is a warning, not a failure.
fn curl_row(env: &[(String, String)]) -> RowOutcome {
    match run_tool("curl", &["--version"], env) {
        Ran::Ok => judged(true, "curl is available on PATH"),
        Ran::Failed(cause) => judged(true, format!("warning: curl is not usable on PATH ({cause}); fgctl init cannot download a release -- install curl or pass a local --from path")),
    }
}

fn bwrap_row(env: &[(String, String)]) -> RowOutcome {
    match run_tool("bwrap", &["--ro-bind", "/", "/", "--", "true"], env) {
        Ran::Ok => judged(
            true,
            "bwrap is available on PATH and smoke test (bwrap --ro-bind / / -- true) passed",
        ),
        Ran::Failed(cause) => {
            let cause = if cause == "ENOENT" {
                "spawnSync bwrap ENOENT".to_owned()
            } else {
                cause
            };
            judged(
                false,
                format!("bwrap is unavailable or failed smoke test: {cause}"),
            )
        }
    }
}

// test-runner-tool -----------------------------------------------------------------------------------------------

/// Whether the Rust test runner a project declares is there. `fgos coding test run` falls back to `cargo test` without
/// it and says so, so this row reports and warns, never fails.
fn test_runner_row(root: &Path, env: &[(String, String)]) -> RowOutcome {
    let run = fgos_config::provider::effective_value(root, "verify.tests.rust.run")
        .ok()
        .flatten();
    let words: Vec<&str> = run
        .as_ref()
        .and_then(|v| v.as_array())
        .map(|list| list.iter().filter_map(|w| w.as_str()).collect())
        .unwrap_or_default();
    test_runner_said(&words, env)
}

/// [`test_runner_row`] once the runner is read. Only a `cargo <name>` runner is looked for: cargo names its binary.
fn test_runner_said(words: &[&str], env: &[(String, String)]) -> RowOutcome {
    let ["cargo", name, ..] = words else {
        return judged(true, "no cargo plugin is declared as the Rust test runner");
    };
    let tool = format!("cargo-{name}");
    let path = var(env, "PATH").unwrap_or_default();
    let home = var(env, "CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| var(env, "HOME").map(|home| PathBuf::from(home).join(".cargo")));
    let look = |dirs: &str| {
        fgos_process::spawn::resolve_program_in(&tool, dirs, &pathext_of(env), cfg!(windows), true)
    };
    // PATH first, then cargo's own bin directory, which a service environment often leaves out of PATH.
    match look(&path).or_else(|| look(&home?.join("bin").to_string_lossy())) {
        Some(found) => judged(true, format!("{tool} at {}", found.display())),
        None => judged(
            true,
            format!("warning: verify.tests.rust.run needs {tool}, which is not installed, so `fgos coding test run` uses cargo test -- install it with `cargo install {tool} --locked`"),
        ),
    }
}

// strace-available ----------------------------------------------------------------------------------------------

/// `fgos coding test run` traces what Rust test binaries read with strace, on Linux; without it the run goes on and
/// says so, so this row warns, never fails.
fn strace_row(linux: bool, env: &[(String, String)]) -> RowOutcome {
    if !linux {
        return judged(true, "test reads are traced on Linux only");
    }
    match run_tool("strace", &["-V"], env) {
        Ran::Ok => judged(true, "strace is available on PATH"),
        Ran::Failed(cause) => judged(
            true,
            format!("warning: strace is not usable on PATH ({cause}), so `fgos coding test run --record` cannot see what a Rust test reads and keeps no list of it -- install strace"),
        ),
    }
}

// compile-cache-tool ------------------------------------------------------------------------------------------

/// The global-only switch by which a machine refuses the local compile cache of `fgos coding test run`.
const COMPILE_CACHE_KEY: &str = "verify.compileCache";

/// Whether the tool of the compile cache is there when a check of this project would use it: the machine allows it
/// and a check passes `--compile-cache`. The cache only speeds up a build, and `fgos coding test run` checks the
/// version itself (0.21.0 or later) and says why it builds without the cache, so this row reports and warns, never
/// fails.
fn compile_cache_row(root: &Path, env: &[(String, String)]) -> RowOutcome {
    let read = |path: &str| config_value(root, path);
    compile_cache_said(compile_cache_wanted(&read), env)
}

fn config_value(root: &Path, path: &str) -> serde_json::Value {
    use fgos_config::provider::{answer, ConfigRequest, Verb};
    let request = ConfigRequest {
        root: root.to_owned(),
        verb: Verb::Show {
            path: Some(path.to_owned()),
        },
    };
    answer(&request).map_or(serde_json::Value::Null, |shown| shown.data["value"].clone())
}

/// Whether the machine allows the cache and a check asks for it: a check of the project that passes
/// `--compile-cache`, or the coding pack's own `tests` check of a Rust project, which `verify.checks` has not
/// replaced.
fn compile_cache_wanted(read: &dyn Fn(&str) -> serde_json::Value) -> bool {
    if read(COMPILE_CACHE_KEY) == "off" {
        return false;
    }
    let checks = |path: &str| read(path).as_array().cloned().unwrap_or_default();
    let (verify, release) = (checks("verify.checks"), checks("release.checks"));
    let asks = |check: &serde_json::Value| {
        check["run"]
            .as_array()
            .is_some_and(|words| words.iter().any(|word| word == "--compile-cache"))
    };
    let rust = read("startContext.languages")
        .as_array()
        .is_some_and(|languages| languages.iter().any(|language| language == "rust"));
    verify.iter().chain(&release).any(asks)
        || rust && !verify.iter().any(|check| check["name"] == "tests")
}

/// [`compile_cache_row`] once the switch is read.
fn compile_cache_said(wanted: bool, env: &[(String, String)]) -> RowOutcome {
    if !wanted {
        return judged(
            true,
            format!("no check of this project uses the local compile cache on this machine (a check asks with --compile-cache; {COMPILE_CACHE_KEY}: off refuses it)"),
        );
    }
    let path = var(env, "PATH").unwrap_or_default();
    let Some(sccache) = fgos_process::spawn::resolve_program_in(
        "sccache",
        &path,
        &pathext_of(env),
        cfg!(windows),
        true,
    ) else {
        return judged(
            true,
            "warning: a check of this project asks for the compile cache but sccache is not on PATH, so it builds without the cache -- install sccache 0.21.0 or later",
        );
    };
    let printed = match fgos_process::spawn::run_bounded(
        &sccache,
        ["--version"],
        env,
        None,
        None,
        TOOL_TIMEOUT,
    ) {
        Ok(fgos_process::spawn::Outcome::Exited(out)) if out.status.success() => {
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        }
        _ => {
            return judged(
                true,
                format!("warning: {} --version did not answer, so `fgos coding test run` builds without the cache", sccache.display()),
            )
        }
    };
    judged(
        true,
        format!("{printed} at {}: `fgos coding test run` uses it from 0.21.0 on and says when it builds without it", sccache.display()),
    )
}

// bin-discovery-cache (fix) -----------------------------------------------------------------------------------

/// The cache of the global `fgos` path is filled and refreshed only here, from `fgos doctor --fix`, never on
/// every lookup: it caches a `PATH` probe so the probe is not run again. Idempotent and always safe to re-run.
fn bin_cache_fix(id: &str, env: &[(String, String)]) -> FixResult {
    let Some(global) = fgos_config::machine::global_dir(|key| var(env, key)) else {
        return FixResult::done(id, false, fgos_config::machine::home_unset_message());
    };
    let path = var(env, "PATH").unwrap_or_default();
    match refresh_global_bin_cache(&global, &path, &pathext_of(env), cfg!(windows)) {
        Ok(done) => FixResult::done(id, done.changed, bin_cache_message(&done)),
        Err(failure) => FixResult::done(id, false, failure.to_string()),
    }
}

fn bin_cache_message(done: &fgos_distribution::bin_cache::Refreshed) -> String {
    let found = done
        .resolved
        .as_ref()
        .map(|path| path.display().to_string());
    match (done.changed, found) {
        (false, Some(path)) => format!("global bin-discovery cache already up to date: {path}"),
        (false, None) => "global bin-discovery cache already empty (no fgos on PATH)".to_owned(),
        (true, Some(path)) => format!("global bin-discovery cache refreshed: {path}"),
        (true, None) => "global bin-discovery cache cleared (no fgos on PATH)".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg_attr(
        windows,
        ignore = "the shell rc detector reads PowerShell profiles on Windows and never bash files"
    )]
    #[test]
    fn a_shell_rc_line_sourcing_a_missing_integration_script_is_a_warning_that_passes() {
        let fixture = crate::wiring::doctor::testkit::Fixture::new("shell-rc-row");
        let home = fixture.temp.clone();
        let env = vec![("HOME".to_owned(), home.to_string_lossy().into_owned())];
        let (passed, clean) = said_by(shell_rc_row(&env));
        assert!(passed && !clean.starts_with("warning:"), "{clean}");
        let gone = home.join("gone/scripts/fgos-shell-integration.sh");
        std::fs::write(
            home.join(".bashrc"),
            format!("source \"{}\"\n", gone.display()),
        )
        .unwrap();
        let (passed, warned) = said_by(shell_rc_row(&env));
        assert!(passed && warned.starts_with("warning:"), "{warned}");
        assert!(warned.contains(&gone.display().to_string()), "{warned}");
    }

    #[test]
    fn a_duplicated_fgos_hook_fails_the_row_a_foreign_duplicate_only_warns_and_the_fix_removes_only_fgos_copies(
    ) {
        // The scan and removal judgments are owned by the lib test in `agent_hooks.rs`; this proves the doctor
        // row's pass/warn/fail wording and that the fix names the backup and lists the foreign copy it left.
        let fixture = crate::wiring::doctor::testkit::Fixture::new("duplicate-hooks-row");
        let root = fixture.temp.clone();
        let ours = fgos_distribution::agent_hooks::hook_rows(
            &root,
            fgos_distribution::agent_hooks::mailbox_hook_timeout_sec().unwrap(),
        )
        .into_iter()
        .find(|row| row.cli == "claude" && row.kind == "dispatch-decide")
        .unwrap()
        .command;
        let hook = |command: &str| serde_json::json!({"type": "command", "command": command});
        let theirs = "node other-tool-guard.cjs";
        let write = |config: serde_json::Value| {
            let path = root.join(".claude").join("settings.json");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, serde_json::to_string_pretty(&config).unwrap()).unwrap();
        };
        write(serde_json::json!({"hooks": {"UserPromptSubmit": [
            {"matcher": "*", "hooks": [hook(theirs), hook(theirs)]},
        ]}}));
        let (passed, warned) = said_by(duplicate_hooks_row(&root));
        assert!(passed && warned.starts_with("warning:"), "{warned}");
        assert!(warned.contains(theirs), "{warned}");

        write(serde_json::json!({"hooks": {
            "PreToolUse": [
                {"matcher": "Agent", "hooks": [hook(&ours)]},
                {"matcher": "Agent", "hooks": [hook(&ours)]},
            ],
            "UserPromptSubmit": [{"matcher": "*", "hooks": [hook(theirs), hook(theirs)]}],
        }}));
        let (passed, failed) = said_by(duplicate_hooks_row(&root));
        assert!(
            !passed && failed.contains("fgOS hook registered more than once"),
            "{failed}"
        );
        assert!(failed.contains(theirs), "{failed}");

        let fixed = duplicate_hooks_fix(&root, "agent-hooks-not-duplicated");
        let message = fixed.message.unwrap();
        assert!(message.contains("removed the extra copies of"), "{message}");
        assert!(
            message.contains("backup:") && message.contains("settings.json"),
            "{message}"
        );
        assert!(
            message.contains("left for you to remove") && message.contains(theirs),
            "{message}"
        );
        let (passed, after) = said_by(duplicate_hooks_row(&root));
        assert!(passed && after.starts_with("warning:"), "{after}");
    }

    #[cfg(unix)]
    #[test]
    fn the_shell_pin_row_reaches_the_pin_check_and_names_the_hook_row_that_repairs_it() {
        // The pin judgments are owned by the lib tests of `fgos-distribution` (`agent_hooks.rs`); this only
        // proves the doctor row runs that check and supplies the repairing hook row's id.
        let fixture = crate::wiring::doctor::testkit::Fixture::new("shell-pin-row");
        let root = fixture.temp.clone();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let bash = bin.join("bash");
        fgos_process::test_support::install_script(
            &bash,
            b"#!/bin/sh\necho 'GNU bash, version 5.test'\n",
        );
        let env = vec![("PATH".to_owned(), bin.to_string_lossy().into_owned())];
        let (passed, absent) = said_by(shell_pinned_row(&root, &env));
        assert!(
            !passed && absent.contains("--only dispatch-decide-hook-wired"),
            "{absent}"
        );
        // a pin that is not a bash is repaired by hand: the fix field says so, not `doctor --fix`
        std::fs::create_dir_all(root.join(".claude")).unwrap();
        std::fs::write(
            root.join(".claude").join("settings.local.json"),
            r#"{"env":{"CLAUDE_CODE_SHELL":"bash"}}"#,
        )
        .unwrap();
        match shell_pinned_row(&root, &env) {
            RowOutcome::Judged(row) => {
                assert!(!row.passed);
                assert_eq!(row.fix_command.as_deref(), Some(SHELL_PIN_BY_HAND));
            }
            RowOutcome::Unavailable { message, .. } => panic!("{message}"),
        }
    }

    fn said_by(outcome: RowOutcome) -> (bool, String) {
        match outcome {
            RowOutcome::Judged(row) => (row.passed, row.message.unwrap()),
            RowOutcome::Unavailable { message, .. } => panic!("{message}"),
        }
    }

    #[test]
    fn the_version_row_names_the_version_and_the_commit_of_a_checkout_or_says_there_is_none() {
        assert_eq!(
            said_by(version_text("1.2.3", Some("0123456789ab"))),
            (true, "fgos 1.2.3 (0123456789ab)".to_owned())
        );
        assert_eq!(
            said_by(version_text("1.2.3", None)),
            (
                true,
                "fgos 1.2.3 (no git commit -- not a git checkout)".to_owned()
            )
        );
        assert!(!said_by(version_text("", None)).0);
    }

    #[test]
    fn a_missing_tool_is_the_os_error_name_and_a_failing_one_the_command_line() {
        let env: Vec<(String, String)> = vec![("PATH".to_owned(), String::new())];
        match run_tool("fgos-no-such-tool", &["--version"], &env) {
            Ran::Failed(cause) => assert_eq!(cause, "ENOENT"),
            Ran::Ok => panic!("a tool that does not exist ran"),
        }
        // Windows finds curl.exe in its system directory whatever PATH says, so only there can curl be absent.
        #[cfg(unix)]
        {
            let (passed, message) = said_by(curl_row(&env));
            assert!(passed, "a missing curl is a warning, never a failure");
            assert!(
                message.starts_with("warning: curl is not usable on PATH (ENOENT); fgctl init cannot download a release"),
                "{message}"
            );
        }
        let (passed, message) = said_by(bwrap_row(&env));
        assert!(!passed);
        assert_eq!(
            message,
            "bwrap is unavailable or failed smoke test: spawnSync bwrap ENOENT"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_tool_that_runs_passes_and_one_that_exits_non_zero_names_what_it_ran() {
        let env: Vec<(String, String)> = vec![("PATH".to_owned(), "/usr/bin:/bin".to_owned())];
        assert!(matches!(run_tool("true", &[], &env), Ran::Ok));
        match run_tool("false", &["--version"], &env) {
            Ran::Failed(cause) => assert_eq!(cause, "Command failed: false --version"),
            Ran::Ok => panic!("false succeeded"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_compile_cache_row_is_quiet_when_off_warns_without_sccache_and_names_the_version_it_finds(
    ) {
        let fixture = crate::wiring::doctor::testkit::Fixture::new("compile-cache-row");
        let empty: Vec<(String, String)> = vec![("PATH".to_owned(), String::new())];
        let (passed, off) = said_by(compile_cache_said(false, &empty));
        assert!(
            passed && off.starts_with("no check of this project uses the local compile cache"),
            "{off}"
        );
        let (passed, missing) = said_by(compile_cache_said(true, &empty));
        assert!(passed, "a missing sccache warns, never fails");
        assert!(
            missing.starts_with("warning: a check of this project asks for the compile cache"),
            "{missing}"
        );
        let bin = fixture.temp.join("bin");
        fgos_process::test_support::install_script(
            &bin.join("sccache"),
            b"#!/bin/sh\necho 'sccache 0.21.0'\n",
        );
        let found = vec![("PATH".to_owned(), bin.to_string_lossy().into_owned())];
        let (passed, named) = said_by(compile_cache_said(true, &found));
        assert!(passed && named.starts_with("sccache 0.21.0 at "), "{named}");
    }

    #[test]
    fn the_compile_cache_is_wanted_only_when_the_machine_allows_it_and_a_check_asks_for_it() {
        use serde_json::{json, Value};
        let wanted = |switch: &str, languages: &[&str], checks: Value| {
            compile_cache_wanted(&|path| match path {
                "verify.compileCache" => json!(switch),
                "startContext.languages" => json!(languages),
                "verify.checks" => checks.clone(),
                _ => json!([]),
            })
        };
        let asking = json!([{ "name": "x", "run": ["a", "--compile-cache"] }]);
        let replaced = json!([{ "name": "tests", "run": ["a"] }]);
        assert!(
            wanted("sccache", &["rust"], json!([])),
            "the pack's tests check"
        );
        assert!(wanted("sccache", &["node"], asking.clone()));
        assert!(!wanted("sccache", &["rust"], replaced));
        assert!(!wanted("sccache", &["node"], json!([])));
        assert!(!wanted("off", &["rust"], asking));
    }

    #[test]
    fn the_strace_row_warns_only_on_linux_without_strace() {
        let empty: Vec<(String, String)> = vec![("PATH".to_owned(), String::new())];
        let (passed, missing) = said_by(strace_row(true, &empty));
        assert!(passed, "a missing strace warns, never fails");
        assert!(missing.starts_with("warning:"), "{missing}");
        let (passed, elsewhere) = said_by(strace_row(false, &empty));
        assert!(passed && !elsewhere.starts_with("warning:"), "{elsewhere}");
    }

    #[cfg(unix)]
    #[test]
    fn the_test_runner_row_warns_only_for_a_declared_cargo_plugin_that_is_missing() {
        let fixture = crate::wiring::doctor::testkit::Fixture::new("test-runner-row");
        let empty: Vec<(String, String)> = vec![("PATH".to_owned(), String::new())];
        let (passed, none) = said_by(test_runner_said(&[], &empty));
        assert!(passed && none.starts_with("no cargo plugin"), "{none}");
        let declared = ["cargo", "nextest", "run"];
        let (passed, missing) = said_by(test_runner_said(&declared, &empty));
        assert!(passed, "a missing runner warns, never fails");
        assert!(missing.starts_with("warning:"), "{missing}");
        let bin = fixture.temp.join("bin");
        fgos_process::test_support::install_script(&bin.join("cargo-nextest"), b"#!/bin/sh\n");
        let found = vec![("PATH".to_owned(), bin.to_string_lossy().into_owned())];
        let (passed, named) = said_by(test_runner_said(&declared, &found));
        assert!(passed && named.starts_with("cargo-nextest at "), "{named}");
    }

    #[test]
    fn the_cache_fix_words_each_of_its_four_outcomes() {
        use fgos_distribution::bin_cache::Refreshed;
        let found = Some(PathBuf::from("/opt/fgos/bin/fgos"));
        let say = |changed, resolved| bin_cache_message(&Refreshed { resolved, changed });
        assert_eq!(
            say(false, found.clone()),
            "global bin-discovery cache already up to date: /opt/fgos/bin/fgos"
        );
        assert_eq!(
            say(false, None),
            "global bin-discovery cache already empty (no fgos on PATH)"
        );
        assert_eq!(
            say(true, found),
            "global bin-discovery cache refreshed: /opt/fgos/bin/fgos"
        );
        assert_eq!(
            say(true, None),
            "global bin-discovery cache cleared (no fgos on PATH)"
        );
    }

    #[test]
    fn the_group_names_exactly_the_rows_and_fixes_the_registry_gives_to_packaging_in_run_order() {
        let registry = crate::wiring::doctor::registry().unwrap();
        let mine = |id: &str| ROWS.contains(&id) || FIXES.contains(&id);
        let rows: Vec<&str> = registry
            .rows
            .iter()
            .map(|r| r.id.as_str())
            .filter(|id| ROWS.contains(id))
            .collect();
        assert_eq!(
            rows, ROWS,
            "the registry runs the rows in the order the group lists them"
        );
        let fixes: Vec<&str> = registry
            .fixes
            .iter()
            .map(|f| f.id.as_str())
            .filter(|id| FIXES.contains(id))
            .collect();
        assert_eq!(fixes, FIXES);
        assert!(mine("curl-available"));
        for id in ROWS {
            let row = registry.rows.iter().find(|r| r.id == *id).unwrap();
            assert_eq!(row.owner.component, "packaging", "{id}");
        }
    }
}
