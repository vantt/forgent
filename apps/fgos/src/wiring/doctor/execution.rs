//! The execution doctor rows: what the runner config and the machine it names say about readiness. Every row is
//! judged and worded by `fgos_execution::checks` except `seat-binding-route`, which asks this binary's own route
//! and is judged here. This file only reads: the effective config through the config door, the machine, the files,
//! the account stores, the agent tiers and the prompt templates through the real doors, and hands the results to
//! the judgement.
//!
//! The config is read once per call (a failure is remembered, not read again per row). Two rows judge the config
//! as the runner loads it, after its semantic check (`executor-confinement`, `invocation-git-write-grants`; the
//! omp row takes its executors from it too): a config that does not load is not their finding, so they pass and
//! say so. The rest read the effective section as the door gives it.

use super::{judged, project_root_refusal, Rows};
use crate::wiring::dispatch_decide::HostWorkspace;
use crate::wiring::process_env;
use crate::wiring::seat_binding::{self, HostMachine, HostProbe};
use fgos_distribution::doctor::FixResult;
use fgos_distribution::doctor::{timed, RowOutcome};
use fgos_execution::accounts::provider_account_inventory;
use fgos_execution::checks::{
    agent_type_names_unique, agy_sub_homes_configured, capability_serves_valid, cleaned,
    confined_pane_accounts, executor_confinement, executor_family_unique,
    executor_profile_warnings, executor_skills_installed, invocation_git_write_grants,
    llm_accounts_default_login_home, llm_accounts_shape, model_policy_pools, omp_executors_of,
    omp_natives_present, operation_prompt_templates_valid, provider_capacity_verdict,
    runner_generated_paths, session_keep_declared, tier_fallback, tool_registry_configured,
    CheckResult, HostFiles, OmpHost, SubHomes,
};
use fgos_execution::decide::{check_loaded_runner, LoadedRunner, Workspace};
use fgos_execution::runner_check::{family_cli_commands, model_list_args, unserved_model_cells};
use fgos_execution::tools::tool_posture;
use fgos_execution_engine::accounts::login_homes::default_login_home_stores;
use fgos_execution_engine::accounts::{Accounts, SystemHost as AccountsHost};
use fgos_execution_engine::contract::templates::{
    discover_project_prompt_templates, Roots as TemplateRoots,
};
use fgos_execution_engine::transport::provider_adapter::extract_policy_shaped_flags;
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const ROWS: &[&str] = &[
    "runner-generated-paths",
    "tool-registry-configured",
    "agy-sub-homes-configured",
    "capability-serves-valid",
    "omp-natives-present",
    "executor-confinement",
    "invocation-git-write-grants",
    "executor-family-unique",
    "executor-skills-installed",
    "tier-fallback",
    "model-policy-pools",
    "llm-accounts-shape",
    "llm-accounts-default-login-home",
    "agent-type-names-unique",
    "executor-profile-warnings",
    "session-keep-declared",
    "provider-capacity-state",
    "confined-pane-accounts",
    "operation-prompt-templates-valid",
    "seat-binding-route",
    "models-served-by-cli",
    "runner-patterns-config",
];

pub const FIXES: &[&str] = &[];

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: FIXES,
    judge,
    fix,
};

fn fix(_root: &Path, _ids: &[&str]) -> Vec<FixResult> {
    Vec::new()
}

/// How long `omp --version` may take before the row reads it as not answering.
const OMP_VERSION_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a CLI's model list may take before the row reads it as not answering.
const MODEL_LIST_TIMEOUT: Duration = Duration::from_secs(10);

fn row(result: CheckResult) -> RowOutcome {
    judged(result.passed, result.message)
}

// ---- the config ------------------------------------------------------------------------------------------

/// The project's runner section with its origins, read through the one door `fgos dispatch decide` reads the
/// config by, or why it cannot be read.
fn read_runner(root: &Path) -> Result<LoadedRunner, String> {
    if let Some(refusal) = project_root_refusal(root) {
        return Err(refusal.to_owned());
    }
    HostWorkspace {
        process_cwd: root.to_path_buf(),
    }
    .load_runner(&root.to_string_lossy())
    .map_err(|failure| failure.message().to_owned())
}

/// The runner section read once; the runner's own checks run on top of it for the rows that need a loadable
/// config.
pub(super) struct Config<'a> {
    root: &'a Path,
    read: OnceCell<Result<LoadedRunner, String>>,
}

impl<'a> Config<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Config {
            root,
            read: OnceCell::new(),
        }
    }

    fn read(&self) -> &Result<LoadedRunner, String> {
        self.read.get_or_init(|| read_runner(self.root))
    }

    pub(super) fn raw(&self) -> Result<&Value, &String> {
        self.read().as_ref().map(|loaded| &loaded.runner)
    }

    /// The runner config as the loader returns it, or what it refused with.
    pub(super) fn loaded(&self) -> Result<Value, String> {
        let loaded = self.read().clone()?;
        check_loaded_runner(loaded, &self.root.to_string_lossy())
            .map(|(runner, _)| runner)
            .map_err(|failure| failure.message().to_owned())
    }
}

// ---- the machine -----------------------------------------------------------------------------------------

/// The model ids each transport's CLI serves against the model ids the tier cells name: a read-only warning that
/// names each cell, model and CLI the CLI does not serve. A CLI with no model list is skipped and named.
fn models_served_row(config: &Config, env: &[(String, String)]) -> RowOutcome {
    with_loaded(config, "served models not compared", |runner| {
        let mut unserved: Vec<String> = Vec::new();
        let mut skipped: Vec<String> = Vec::new();
        let mut compared = 0;
        // Each CLI command is listed once; its listing (None: no usable list) serves every family that shares it.
        let mut listings: Vec<(String, Option<String>)> = Vec::new();
        for (family, command) in family_cli_commands(runner) {
            let Some(command) = command else { continue };
            let Some(args) = model_list_args(&command) else {
                if !skipped.contains(&command) {
                    skipped.push(command);
                }
                continue;
            };
            let listing = match listings.iter().find(|(asked, _)| *asked == command) {
                Some((_, listing)) => listing.clone(),
                None => {
                    let listing = match fgos_process::spawn::run_bounded(
                        &command,
                        args.iter().copied(),
                        env,
                        None,
                        None,
                        MODEL_LIST_TIMEOUT,
                    ) {
                        Ok(fgos_process::spawn::Outcome::Exited(output))
                            if output.status.success() =>
                        {
                            Some(String::from_utf8_lossy(&output.stdout).into_owned())
                        }
                        _ => {
                            skipped.push(format!("{command} (its model list did not answer)"));
                            None
                        }
                    };
                    listings.push((command.clone(), listing.clone()));
                    listing
                }
            };
            let Some(listing) = listing else { continue };
            match unserved_model_cells(runner, &family, &listing) {
                Some(cells) => {
                    compared += 1;
                    unserved.extend(
                        cells
                            .into_iter()
                            .map(|cell| format!("{cell} (cli {command})")),
                    );
                }
                None => {
                    let note = format!("{command} (its model list was empty)");
                    if !skipped.contains(&note) {
                        skipped.push(note);
                    }
                }
            }
        }
        let skipped_note = if skipped.is_empty() {
            String::new()
        } else {
            format!("; no model list to compare for: {}", skipped.join(", "))
        };
        if unserved.is_empty() {
            return CheckResult {
                passed: true,
                message: format!(
                    "{compared} CLI model list(s) compared; every tier cell model is served{skipped_note}"
                ),
            };
        }
        CheckResult {
            passed: true,
            message: format!(
                "warning: tier cells name models their CLI does not serve: {}{skipped_note}",
                unserved.join(", ")
            ),
        }
    })
}

/// The person's home through the config door's one rule.
fn home_of(env: &[(String, String)]) -> PathBuf {
    fgos_config::machine::home_dir(|key| {
        env.iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value.clone())
    })
    .unwrap_or_default()
}

struct HostOmp {
    env: Vec<(String, String)>,
}

impl OmpHost for HostOmp {
    fn omp_version_output(&self) -> Result<String, String> {
        match fgos_process::spawn::run_bounded(
            "omp",
            ["--version"],
            &self.env,
            None,
            None,
            OMP_VERSION_TIMEOUT,
        ) {
            Err(error) => Err(match error.kind() {
                ErrorKind::NotFound => "ENOENT".to_owned(),
                ErrorKind::PermissionDenied => "EACCES".to_owned(),
                _ => error.to_string(),
            }),
            Ok(fgos_process::spawn::Outcome::TimedOut { .. }) => Err("ETIMEDOUT".to_owned()),
            Ok(fgos_process::spawn::Outcome::Exited(output)) if output.status.success() => {
                Ok(String::from_utf8_lossy(&output.stdout).into_owned())
            }
            Ok(fgos_process::spawn::Outcome::Exited(_)) => {
                Err("Command failed: omp --version".to_owned())
            }
        }
    }

    fn env(&self, key: &str) -> Option<String> {
        self.env
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn home(&self) -> PathBuf {
        home_of(&self.env)
    }

    fn platform(&self) -> &str {
        match std::env::consts::OS {
            "macos" => "darwin",
            "windows" => "win32",
            other => other,
        }
    }

    fn arch(&self) -> &str {
        match std::env::consts::ARCH {
            "x86_64" => "x64",
            "aarch64" => "arm64",
            other => other,
        }
    }
}

struct HostHomes {
    home: String,
}

impl SubHomes for HostHomes {
    fn home(&self) -> String {
        self.home.clone()
    }

    fn resolve(&self, path: &str) -> String {
        let given = Path::new(path);
        let absolute = if given.is_absolute() {
            given.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(given)
        };
        cleaned(&absolute).to_string_lossy().into_owned()
    }

    fn is_dir(&self, path: &str) -> bool {
        Path::new(path).is_dir()
    }
}

/// The main checkout of the repository `root` sits in, as the tool probe resolves a tool's scan target; `None`
/// outside a repository.
fn main_checkout(root: &Path) -> Option<PathBuf> {
    let repo = fgos_git::GitDriver::topology_at(root).ok().flatten()?;
    let main = repo.trusted_main_root();
    Some(std::fs::canonicalize(main).unwrap_or_else(|_| main.to_path_buf()))
}

// ---- the rows --------------------------------------------------------------------------------------------

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    let config = Config::new(root);
    let env = process_env();
    ids.iter()
        .map(|id| {
            timed(|| match *id {
                "runner-generated-paths" => with_raw(&config, runner_generated_paths),
                "capability-serves-valid" => with_raw(&config, capability_serves_valid),
                "executor-confinement" => {
                    with_loaded(&config, "confinement not evaluated", executor_confinement)
                }
                "invocation-git-write-grants" => with_loaded(
                    &config,
                    "git write grants not evaluated",
                    invocation_git_write_grants,
                ),
                "omp-natives-present" => {
                    // An unreadable runner config is its own row's failure; here it only means no executor is
                    // known to run omp.
                    let users = config
                        .loaded()
                        .map(|runner| omp_executors_of(&runner))
                        .unwrap_or_default();
                    row(omp_natives_present(&HostOmp { env: env.clone() }, &users))
                }
                "agy-sub-homes-configured" => {
                    // A config the door refuses names no sub-HOME; the config rows report the refusal itself.
                    let runner = config.raw().cloned().unwrap_or_else(|_| json!({}));
                    row(agy_sub_homes_configured(
                        &runner,
                        &HostHomes {
                            home: home_of(&env).to_string_lossy().into_owned(),
                        },
                    ))
                }
                "tool-registry-configured" => tool_row(root),
                "executor-family-unique" => {
                    with_loaded(&config, "not evaluated", executor_family_unique)
                }
                "executor-skills-installed" => with_loaded(&config, "not evaluated", |runner| {
                    let checkout = main_checkout(root).unwrap_or_else(|| root.to_path_buf());
                    let machine = HostMachine::new(None, None);
                    executor_skills_installed(runner, &checkout, &home_of(&env), &machine, &HostFs)
                }),
                "tier-fallback" => with_loaded(&config, "not evaluated", tier_fallback),
                "model-policy-pools" => with_loaded(&config, "not evaluated", |runner| {
                    model_policy_pools(runner, &HostMachine::new(None, None))
                }),
                "llm-accounts-shape" => with_loaded(&config, "not evaluated", |runner| {
                    llm_accounts_shape(runner, &HostMachine::new(None, None))
                }),
                "llm-accounts-default-login-home" => {
                    with_loaded(&config, "not evaluated", |runner| {
                        default_login_home_row(runner, &home_of(&env), &env)
                    })
                }
                "agent-type-names-unique" => match crate::active_payload_root() {
                    Ok(payload) => row(agent_type_names_row(root, &payload)),
                    Err(cause) => judged(
                        false,
                        format!(
                            "the legacy payload cannot be resolved, so the tiers a project's agent definitions replace are unknown: {cause}"
                        ),
                    ),
                },
                "executor-profile-warnings" => with_loaded(
                    &config,
                    "executor-profile warnings not evaluated",
                    |runner| executor_profile_warnings(runner, &extract_policy_shaped_flags),
                ),
                "session-keep-declared" => with_loaded(
                    &config,
                    "session directories not evaluated",
                    session_keep_declared,
                ),
                "provider-capacity-state" => row(provider_capacity_state()),
                "confined-pane-accounts" => confined_pane_accounts_row(&config, &home_of(&env)),
                "operation-prompt-templates-valid" => row(prompt_templates_row(
                    root,
                    crate::active_payload_root().unwrap_or_else(|_| root.to_path_buf()),
                )),
                "seat-binding-route" => row(seat_binding_route()),
                "models-served-by-cli" => models_served_row(&config, &env),
                "runner-patterns-config" => patterns::row(root),
                other => unreachable!("execution group asked for row {other}"),
            })
        })
        .collect()
}

/// A row over the effective section as the door gives it; a config the door refuses fails the row with the
/// refusal.
fn with_raw(config: &Config, judge: fn(&Value) -> CheckResult) -> RowOutcome {
    match config.raw() {
        Ok(runner) => row(judge(runner)),
        Err(message) => judged(false, message.clone()),
    }
}

/// A row over the config as the runner loads it; a config that does not load is not this row's finding.
fn with_loaded(
    config: &Config,
    not_evaluated: &str,
    judge: impl FnOnce(&Value) -> CheckResult,
) -> RowOutcome {
    match config.loaded() {
        Ok(runner) => row(judge(&runner)),
        Err(message) => judged(
            true,
            format!("runner config not loadable here, {not_evaluated}: {message}"),
        ),
    }
}

/// The posture of the tools the main checkout's config declares, probed live on this machine.
fn tool_row(root: &Path) -> RowOutcome {
    let Some(main) = main_checkout(root) else {
        return judged(true, "not inside a git checkout \u{2014} nothing to check");
    };
    let runner = match read_runner(&main) {
        Ok(loaded) => loaded.runner,
        Err(message) => return judged(false, message),
    };
    let machine = HostMachine::new(None, None);
    let probe = HostProbe::new(&machine, Some(main));
    row(tool_registry_configured(&tool_posture(&runner, &probe)))
}

// ---- executor families, tiers and accounts -----------------------------------------------------------------

// ---- reading for the rows ---------------------------------------------------------------------------------

/// The files a row reads, from the real file system.
struct HostFs;

impl HostFiles for HostFs {
    fn read_text(&self, file: &Path) -> Option<String> {
        std::fs::read_to_string(file).ok()
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}

/// The stores sitting on a CLI's default login home, read from the real home and environment.
fn default_login_home_row(runner: &Value, home: &Path, env: &[(String, String)]) -> CheckResult {
    let lookup = |key: &str| {
        env.iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value.clone())
    };
    llm_accounts_default_login_home(&default_login_home_stores(
        runner,
        &home.to_string_lossy(),
        &lookup,
    ))
}

/// Provider-capacity state of the machine's account inventory, read through the accounts reader.
fn provider_capacity_state() -> CheckResult {
    let runner = match super::confinement::machine_runner() {
        Ok(runner) => runner,
        Err(reason) => {
            return CheckResult {
                passed: false,
                message: format!("provider-capacity state unreadable: {reason}"),
            }
        }
    };
    let inventory = provider_account_inventory(&runner, &HostMachine::new(None, None));
    let host = AccountsHost::new();
    match Accounts::from_environment(&host) {
        Ok(accounts) => {
            provider_capacity_verdict(&accounts.inspect_provider_capacity(&inventory, None, None))
        }
        Err(error) => CheckResult {
            passed: false,
            message: format!("provider-capacity state unreadable: {error}"),
        },
    }
}

/// The executors a confined-pane row judges: the project's loaded config, else the machine's own executors.
fn confined_pane_accounts_row(config: &Config, home: &Path) -> RowOutcome {
    let machine = HostMachine::new(None, None);
    let global = super::confinement::machine_runner();
    let inventory = match &global {
        Ok(runner) => provider_account_inventory(runner, &machine),
        Err(reason) => {
            return judged(
                false,
                format!("provider account inventory is unreadable: {reason}"),
            )
        }
    };
    let runner = match config.loaded() {
        Ok(runner) => runner,
        Err(message) => match global
            .as_ref()
            .ok()
            .and_then(|g| g.get("executors"))
            .filter(|e| e.is_object())
        {
            Some(executors) => json!({ "executors": executors }),
            None => {
                return judged(
                    true,
                    format!(
                        "runner config not loadable here, confined pane accounts not evaluated: {message}"
                    ),
                )
            }
        },
    };
    row(confined_pane_accounts(
        &runner, &inventory, home, &machine, &HostFs,
    ))
}

/// The agent tiers of the project and the installed release, read from disk and judged.
fn agent_type_names_row(project: &Path, payload: &Path) -> CheckResult {
    use crate::wiring::dispatch_decide::resolve_path;
    let (tiers, shipped) = crate::wiring::agents::tiers_of(project, payload);
    // A tier is the project's when its folder is not inside the installed release.
    let inside_install = resolve_path(&project.to_string_lossy(), Path::new("/"))
        .starts_with(resolve_path(&payload.to_string_lossy(), Path::new("/")));
    agent_type_names_unique(&tiers, shipped.as_deref(), !inside_install)
}

/// The project's operation prompt templates, discovered by the engine and judged.
fn prompt_templates_row(root: &Path, package_root: PathBuf) -> CheckResult {
    let roots = TemplateRoots {
        cwd: root.to_path_buf(),
        package_root,
    };
    match discover_project_prompt_templates(&roots) {
        Ok(found) => operation_prompt_templates_valid(Ok(found.len())),
        Err(error) => operation_prompt_templates_valid(Err(&error.message)),
    }
}

/// The host answers `ladder` on the seat-binding route at the protocol the client speaks. The host is this very
/// binary, so the route is asked in process.
fn seat_binding_route() -> CheckResult {
    let exe = std::env::current_exe()
        .map_or_else(|_| "fgos".to_owned(), |path| path.display().to_string());
    let protocol = seat_binding::PROTOCOL;
    let (code, answer) = seat_binding::run(
        &[
            "ladder".to_owned(),
            "--protocol".to_owned(),
            protocol.to_string(),
        ],
        &json!({ "v": protocol }).to_string(),
    );
    if code != 0 || answer.get("result").and_then(Value::as_str) != Some("ok") {
        let code_name = answer
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("error");
        let message = answer
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default();
        return CheckResult {
            passed: false,
            message: format!("{exe} -> {code_name}: {message}"),
        };
    }
    let tiers = answer
        .pointer("/ladder/vocabulary")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    CheckResult {
        passed: true,
        message: format!(
            "{exe} (host in reach) answers ladder at protocol {protocol}, hostVersion {}, {tiers} tiers",
            answer.get("hostVersion").and_then(Value::as_str).unwrap_or_default()
        ),
    }
}

#[cfg(test)]
mod row_tests {
    use super::*;

    /// A fresh directory with `files` (relative path, text) written under it.
    fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("fgos-agent-row-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, text) in files {
            let file = dir.join(rel);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_project_template_with_a_forbidden_variable_fails_and_a_broken_packaged_one_is_not_read() {
        let package = tree(
            "templates-package",
            &[(
                "core/prompt-templates/broken.md",
                "Forbidden: {forbiddenVar}",
            )],
        );
        let plain = tree("templates-plain", &[]);
        let clean = prompt_templates_row(&plain, package.clone());
        assert!(clean.passed, "{}", clean.message);
        assert!(
            clean
                .message
                .starts_with("0 project operation prompt template"),
            "{}",
            clean.message
        );
        let project = tree(
            "templates-project",
            &[(
                ".fgos/prompt-templates/invalid-tmpl.md",
                "Forbidden: {forbiddenVar}",
            )],
        );
        let broken = prompt_templates_row(&project, package.clone());
        assert!(!broken.passed);
        assert!(
            broken
                .message
                .starts_with("malformed operation prompt template -- ")
                && broken.message.contains("forbiddenVar"),
            "{}",
            broken.message
        );
        for dir in [package, plain, project] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn the_seat_binding_route_answers_ladder_at_its_protocol() {
        let result = seat_binding_route();
        assert!(result.passed, "{}", result.message);
        assert!(
            result.message.contains("protocol 2, hostVersion"),
            "{}",
            result.message
        );
    }
}

// ---- runner-patterns-config --------------------------------------------------------------------------------------

/// `runner-patterns-config`: the pattern catalog (`runner.patterns`) and the loop tuning (`runner.loops`) are well
/// formed and cumulative, no retired key remains, and what a project tunes is said back as warnings, information and
/// hints. It reads the config through the config door with the origins of its values, so a refusal names the file
/// and line it came from.
pub(crate) mod patterns {
    use super::super::judged;
    use fgos_config::files::{select_source, Source, JSON_NAME};
    use fgos_config::snapshot::{Context, SnapshotError, SnapshotRequest};
    use fgos_distribution::doctor::RowOutcome;
    use fgos_execution::hosts::CrateTables;
    use fgos_execution::patterns::{
        check_catalog, deep_equal, detect_retired_pattern_keys, format_retired_key_sentence,
        RESERVED_PATTERN_NAMES, SEAT_BINDING_MARKER_PATH,
    };
    use fgos_execution::runner_check::validate_runner_loops_shape;
    use fgos_execution::runner_config::attributed_message;
    use fgos_execution::seat_resolver::own_min_checkers_of;
    use serde_json::{json, Value};
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    const LEGACY_ROW: &str = "config-format-legacy-json";

    /// How long `fgctl status` may take before the warning says compatibility was not established.
    const FGCTL_TIMEOUT: Duration = Duration::from_secs(3);

    /// The row for the project at `root`, over the machine's config door and the running payload's definitions.
    pub fn row(root: &Path) -> RowOutcome {
        #[cfg(unix)]
        {
            let payload = crate::active_payload_root().unwrap_or_else(|_| root.to_path_buf());
            let (passed, message) =
                match super::super::config::door::with_roots(root, |ctx, req| {
                    judge(root, ctx, req, &payload)
                }) {
                    Ok(verdict) => verdict,
                    Err(message) => (false, message),
                };
            judged(passed, message)
        }
        #[cfg(not(unix))]
        {
            let _ = root;
            judged(false, "config-platform-unsupported (write)")
        }
    }

    /// A refusal of the config door as one sentence.
    fn snapshot_text(error: SnapshotError) -> String {
        match error {
            SnapshotError::Refused(list) => list
                .iter()
                .map(super::super::config_refusal_text)
                .collect::<Vec<_>>()
                .join("; "),
            SnapshotError::Io(io) => format!("config-io ({:?})", io.kind()),
        }
    }

    /// A JSON number or other value as JavaScript prints it in a message.
    fn js(value: &Value) -> String {
        match value {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }
    }

    fn bound_text(bound: Option<&Value>, none: &str) -> String {
        bound.map_or_else(|| none.to_owned(), js)
    }

    /// Whether `val` lies outside `[min, max]`, each side only when declared.
    fn beyond(val: f64, min: Option<&Value>, max: Option<&Value>) -> bool {
        min.and_then(Value::as_f64).is_some_and(|min| val < min)
            || max.and_then(Value::as_f64).is_some_and(|max| val > max)
    }

    /// The retired-key advice a legacy JSON file at `scope_dir/.fgos` carries, or why it cannot be read.
    fn legacy_advice(scope_dir: &Path, target: &str) -> Result<Option<String>, String> {
        let root =
            std::fs::canonicalize(scope_dir).map_err(|e| format!("config-io ({:?})", e.kind()))?;
        let max = fgos_yaml_doc::Profile::StrictConfig.limits().input_bytes;
        let source = select_source(&root, Path::new(".fgos"), max)
            .map_err(|error| snapshot_text(SnapshotError::from(error)))?;
        let Source::LegacyJson(file) = source else {
            return Err(format!("{target}: cannot read the legacy JSON config file"));
        };
        let named = scope_dir
            .join(".fgos")
            .join(JSON_NAME)
            .display()
            .to_string();
        let parsed = fgos_yaml_doc::parse(&file.bytes, fgos_yaml_doc::Profile::Tool, &named)
            .map_err(|refusal| {
                let place = match (refusal.line, refusal.column) {
                    (Some(line), Some(column)) => format!(" (line {line}, column {column})"),
                    _ => String::new(),
                };
                format!("{named}: {}{place}", refusal.rule)
            })?
            .value()
            .to_json();
        let runner = parsed
            .get("runner")
            .filter(|r| !r.is_null())
            .unwrap_or(&parsed);
        let empty = json!({});
        let patterns = runner
            .get("patterns")
            .filter(|p| !p.is_null())
            .unwrap_or(&empty);
        let retired = detect_retired_pattern_keys(Some(patterns));
        if retired.is_empty() {
            return Ok(None);
        }
        let edits: Vec<String> = retired
            .iter()
            .map(|item| format_retired_key_sentence(Some(&item.to_json()), None))
            .collect();
        Ok(Some(format!(
            "{target}: {LEGACY_ROW}: {}; edit {target}, then run `fgos config migrate`",
            edits.join("; ")
        )))
    }

    /// What `fgctl` says of the releases installed here, as the note of the global-catalog warning.
    fn older_releases_note(root: &Path) -> &'static str {
        const UNKNOWN: &str =
            "older releases may refuse that file (compatibility with older releases was not established)";
        let mut command = std::process::Command::new("fgctl");
        command.args(["status", "--json"]).current_dir(root);
        let Ok(fgos_process::spawn::Outcome::Exited(output)) =
            fgos_process::spawn::run_bounded_command(command, None, FGCTL_TIMEOUT, |_| ())
        else {
            return UNKNOWN;
        };
        if !output.status.success() {
            return UNKNOWN;
        }
        let Ok(parsed) = serde_json::from_slice::<Value>(&output.stdout) else {
            return UNKNOWN;
        };
        let releases = parsed
            .as_array()
            .or_else(|| parsed.get("releases").and_then(Value::as_array));
        match releases {
            Some(list) if list.len() > 1 => "older releases installed here may refuse that file (compatibility with older releases was not established)",
            Some(_) => "older releases may refuse that file if installed (compatibility with older releases was not established)",
            None => UNKNOWN,
        }
    }

    /// The row over one read of the config door (`ctx`, `req`) for the project at `root`, with the Workflow
    /// definitions of `root` over `payload_root`.
    pub(crate) fn judge(
        root: &Path,
        ctx: &Context,
        req: &SnapshotRequest,
        payload_root: &Path,
    ) -> (bool, String) {
        let global_dir = &req.global_dir;
        let display = |file: Option<&str>| match file {
            Some(file) if file.starts_with("global:") => global_dir
                .join(&file["global:".len()..])
                .display()
                .to_string(),
            Some(file) if file.starts_with("project:") => root
                .join(".fgos")
                .join(&file["project:".len()..])
                .display()
                .to_string(),
            Some(file) => file.to_owned(),
            None => "<file>".to_owned(),
        };
        let scope =
            |file: Option<&str>| file.map(|f| f.split(':').next().unwrap_or_default().to_owned());

        // The legacy JSON format itself is the config row's finding; this row adds which retired pattern key to
        // change and what replaces it, in a YAML or a legacy JSON file alike.
        let findings = super::super::config::door::findings(ctx, req);
        let legacy: Vec<_> = findings.iter().filter(|f| f.row == LEGACY_ROW).collect();
        let legacy_scopes: Vec<Option<String>> =
            legacy.iter().map(|f| scope(f.file.as_deref())).collect();
        let mut problems: Vec<String> = Vec::new();
        let mut note = |message: String| {
            if !problems.contains(&message) {
                problems.push(message);
            }
        };
        for finding in &legacy {
            let target = display(finding.file.as_deref());
            let scope_dir: PathBuf = match finding.file.as_deref() {
                Some(file) if file.starts_with("global:") => global_dir
                    .parent()
                    .map_or_else(|| global_dir.clone(), Path::to_path_buf),
                _ => root.to_path_buf(),
            };
            match legacy_advice(&scope_dir, &target) {
                Ok(Some(advice)) => note(advice),
                Ok(None) => {}
                Err(message) if message.starts_with(&target) => note(message),
                Err(message) => note(format!("{target}: {message}")),
            }
        }
        for finding in &findings {
            if finding.row == LEGACY_ROW || legacy_scopes.contains(&scope(finding.file.as_deref()))
            {
                continue;
            }
            let Some(path) = &finding.path else { continue };
            for item in detect_retired_pattern_keys(Some(&json!(path))) {
                let line = finding
                    .line
                    .map(|line| format!(":{line}"))
                    .unwrap_or_default();
                note(format!(
                    "{}{line}: {}.",
                    display(finding.file.as_deref()),
                    format_retired_key_sentence(Some(&item.to_json()), None)
                ));
            }
        }
        if !problems.is_empty() {
            return (false, problems.join("; "));
        }
        if !legacy.is_empty() {
            return (
                true,
                "not evaluated: a legacy JSON config file is reported by config-format-legacy-json"
                    .to_owned(),
            );
        }

        let snapshot = match fgos_config::snapshot::snapshot(ctx, req) {
            Ok(snapshot) => snapshot,
            Err(error) => return (false, snapshot_text(error)),
        };
        let loaded = crate::wiring::dispatch_decide::loaded_runner(&snapshot);
        let runner = &loaded.runner;
        let origins: Vec<Value> = loaded.origins.iter().map(|o| o.to_json()).collect();
        let project_dir = root.to_string_lossy();
        let empty = json!({});
        let effective_patterns = runner
            .get("patterns")
            .filter(|p| !p.is_null())
            .unwrap_or(&empty);
        let effective_loops = runner
            .get("loops")
            .filter(|l| !l.is_null())
            .unwrap_or(&empty);

        if let Err(failure) = validate_runner_loops_shape(effective_loops, "runner.loops") {
            let paths: Vec<String> = if failure.paths.is_empty() {
                failure.path.iter().cloned().collect()
            } else {
                failure.paths.clone()
            };
            let detail = failure.detail.as_deref().unwrap_or(&failure.error.message);
            let attributed = (failure.error.name == "RunnerConfigError" && !paths.is_empty())
                .then(|| attributed_message(&paths, detail, &origins, &project_dir))
                .flatten();
            return (false, attributed.unwrap_or(failure.error.message));
        }

        let shipped = fgos_config::standard::shipped_runner_catalog();
        let shipped_patterns = shipped.get("patterns");
        let checked = match check_catalog(
            shipped_patterns,
            Some(effective_patterns),
            Some(&Value::Array(origins.clone())),
            false,
            &CrateTables,
        ) {
            Ok(checked) => checked,
            Err(error) => return (false, error.message),
        };
        if !checked.problems.is_empty() {
            let formatted: Vec<String> = checked
                .problems
                .iter()
                .map(|p| {
                    p.path
                        .as_ref()
                        .and_then(|path| {
                            attributed_message(
                                std::slice::from_ref(path),
                                &p.detail,
                                &origins,
                                &project_dir,
                            )
                        })
                        .unwrap_or_else(|| p.message.clone())
                })
                .collect();
            return (false, formatted.join("; "));
        }
        let entries = &checked.entries;

        let (mut warnings, mut info, mut hints) = (Vec::new(), Vec::new(), Vec::new());

        // A project that tunes runner.loops sets the seat-binding marker, so older releases refuse its file.
        let has_project_loops = loaded
            .origins
            .iter()
            .any(|o| o.layer == "project" && o.path.starts_with("runner.loops"));
        if has_project_loops {
            let marker = loaded
                .origins
                .iter()
                .any(|o| o.path == SEAT_BINDING_MARKER_PATH && o.layer == "project");
            let value = runner
                .pointer("/patterns/seatBinding/schema")
                .and_then(Value::as_f64);
            if !marker || value.is_none_or(|v| v < 2.0) {
                warnings.push(format!(
                    "set `{SEAT_BINDING_MARKER_PATH}` to 2 so older releases refuse this file"
                ));
            }
        }

        // 1. Warnings: defaults beyond the bounds of their loop.
        let mut catalog: Option<Vec<fgos_workflow::definition::CatalogEntry>> = None;
        for (loop_name, loop_cfg) in effective_loops.as_object().into_iter().flatten() {
            let Some(bounds) = loop_cfg.get("bounds").and_then(Value::as_object) else {
                continue;
            };
            for (param, bound) in bounds {
                let Some(bound) = bound.as_object() else {
                    continue;
                };
                let (min, max) = (bound.get("min"), bound.get("max"));
                let range = format!("[{}, {}]", bound_text(min, "-inf"), bound_text(max, "+inf"));
                for (name, entry) in entries {
                    if entry.get("loop").and_then(Value::as_str) != Some(loop_name.as_str()) {
                        continue;
                    }
                    let Some(val) = entry
                        .pointer(&format!("/defaults/{param}"))
                        .filter(|v| v.is_number())
                    else {
                        continue;
                    };
                    if beyond(val.as_f64().unwrap_or_default(), min, max) {
                        warnings.push(format!(
                            "pattern \"{name}\" default {param}={} is beyond loop \"{loop_name}\" bounds {range} (runs unclamped)",
                            js(val)
                        ));
                    }
                }
                let catalog = catalog.get_or_insert_with(|| {
                    super::super::workflow::read_catalog(root, payload_root)
                        .map(|c| c.entries)
                        .unwrap_or_default()
                });
                for wf in catalog.iter() {
                    for activity in super::super::workflow::declared_activities(&wf.raw) {
                        let Some(unit) = activity.get("unit").filter(|u| u.is_object()) else {
                            continue;
                        };
                        let Some(pattern) = unit
                            .get("pattern")
                            .and_then(Value::as_str)
                            .filter(|p| !p.is_empty())
                        else {
                            continue;
                        };
                        let pattern_entry = entries
                            .get(pattern)
                            .or_else(|| shipped_patterns.and_then(|p| p.get(pattern)));
                        let act_loop = pattern_entry
                            .and_then(|e| e.get("loop"))
                            .and_then(Value::as_str)
                            .unwrap_or("solo");
                        if act_loop != loop_name {
                            continue;
                        }
                        let Some(val) = unit
                            .get("params")
                            .and_then(|p| p.get(param))
                            .filter(|v| v.is_number())
                        else {
                            continue;
                        };
                        if beyond(val.as_f64().unwrap_or_default(), min, max) {
                            warnings.push(format!(
                                "workflow \"{}\" activity \"{}\" default {param}={} is beyond loop \"{loop_name}\" bounds {range} (runs unclamped)",
                                wf.workflow.get("id").map(js).unwrap_or_default(),
                                activity.get("id").map(js).unwrap_or_else(|| "undefined".to_owned()),
                                js(val)
                            ));
                        }
                    }
                }
            }
        }

        // 2. Warnings: catalog entries or runner.loops in the global file.
        if let Ok(machine) = fgos_config::machine::snapshot(ctx, global_dir, req.class) {
            let has_global = machine.origins.iter().any(|origin| {
                let path = fgos_yaml_doc::path::format_path(&origin.path);
                origin.provenance.layer == "global"
                    && (path.starts_with("runner.loops.")
                        || path.strip_prefix("runner.patterns.").is_some_and(|rest| {
                            !RESERVED_PATTERN_NAMES.contains(&rest)
                                && path != SEAT_BINDING_MARKER_PATH
                        }))
            });
            if has_global {
                warnings.push(format!(
                    "global config declares pattern catalog entries or runner.loops; {}",
                    older_releases_note(root)
                ));
            }
        }

        // 3. Information: a code capability whose own minCheckers leaves out red-team.
        for name in runner
            .get("capabilities")
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|section| section.keys())
        {
            if name != "code" && !name.starts_with("code:") {
                continue;
            }
            if let Some(Value::Array(checkers)) = own_min_checkers_of(runner, Some(name)) {
                if !checkers.contains(&json!("red-team")) {
                    info.push(format!(
                        "capability \"{name}\" minCheckers explicitly omits red-team"
                    ));
                }
            }
        }

        // 4. Hints: two patterns with the same loop, parameters and invariants.
        let names: Vec<&String> = entries
            .keys()
            .filter(|name| !RESERVED_PATTERN_NAMES.contains(&name.as_str()))
            .collect();
        for (i, a_name) in names.iter().enumerate() {
            for b_name in &names[i + 1..] {
                let (a, b) = (&entries[a_name.as_str()], &entries[b_name.as_str()]);
                let field =
                    |entry: &Value, key: &str| entry.get(key).cloned().unwrap_or_else(|| json!({}));
                if a.get("loop") == b.get("loop")
                    && deep_equal(&field(a, "defaults"), &field(b, "defaults"))
                    && deep_equal(&field(a, "invariants"), &field(b, "invariants"))
                {
                    hints.push(format!(
                        "patterns \"{a_name}\" and \"{b_name}\" have identical loop, params, and invariants"
                    ));
                }
            }
        }

        let mut notes = Vec::new();
        for (label, list) in [("warning", &warnings), ("info", &info), ("hint", &hints)] {
            if !list.is_empty() {
                notes.push(format!("{label}: {}", list.join("; ")));
            }
        }
        let notes = notes.join("; ");
        if !warnings.is_empty() || !info.is_empty() {
            (true, notes)
        } else if !hints.is_empty() {
            (
                true,
                format!("runner patterns configuration is valid; {notes}"),
            )
        } else {
            (
                true,
                "runner patterns configuration is valid and cumulative".to_owned(),
            )
        }
    }

    #[cfg(all(test, unix))]
    mod tests {
        use super::super::super::workflow::tests::Scratch;
        use super::*;
        use fgos_config::snapshot::SessionClass;

        /// A project and a home of its own: the row reads the machine's files from the home, never the account's.
        struct World {
            repo: Scratch,
            home: Scratch,
            payload: Scratch,
        }

        const HEADER: &str = "# @fgos:v1\n\n";

        impl World {
            fn new() -> Self {
                World {
                    repo: Scratch::new("patterns-repo"),
                    home: Scratch::new("patterns-home"),
                    payload: Scratch::new("patterns-payload"),
                }
            }

            fn project(&self, value: Value) -> &Self {
                self.repo.write(
                    ".fgos/config.yaml",
                    &format!(
                        "{HEADER}{}\n",
                        serde_json::to_string_pretty(&value).unwrap()
                    ),
                );
                self
            }

            fn legacy(&self, text: &str) -> &Self {
                let _ = std::fs::remove_file(self.repo.0.join(".fgos/config.yaml"));
                self.repo.write(".fgos/config.json", text);
                self
            }

            fn global(&self, value: Value) -> &Self {
                use std::os::unix::fs::PermissionsExt;
                let dir = self.home.0.join(".fgos");
                self.home.write(
                    ".fgos/config.yaml",
                    &format!(
                        "{HEADER}{}\n",
                        serde_json::to_string_pretty(&value).unwrap()
                    ),
                );
                std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
                std::fs::set_permissions(
                    dir.join("config.yaml"),
                    std::fs::Permissions::from_mode(0o600),
                )
                .unwrap();
                self
            }

            fn judge(&self) -> (bool, String) {
                let ctx = fgos_config::machine::context(&fgos_config::detect::NoDetectors).unwrap();
                let req = SnapshotRequest {
                    project_root: self.repo.0.clone(),
                    trusted_root: self.repo.0.clone(),
                    global_dir: self.home.0.join(".fgos"),
                    class: SessionClass::Unconfined,
                };
                judge(&self.repo.0, &ctx, &req, &self.payload.0)
            }
        }

        #[test]
        fn the_standard_alone_is_valid_and_cumulative_and_a_valid_override_passes() {
            let world = World::new();
            assert_eq!(
                world.judge(),
                (
                    true,
                    "runner patterns configuration is valid and cumulative".to_owned()
                )
            );
            world.project(json!({ "runner": { "patterns": { "reviewed": { "defaults": { "maxRounds": 3 } } } } }));
            let (passed, message) = world.judge();
            assert!(passed && message.contains("valid"), "{message}");
        }

        #[test]
        fn a_custom_pattern_with_no_promise_names_the_line_of_its_entry_once() {
            let world = World::new();
            world
                .global(json!({ "runner": {} }))
                .project(json!({ "runner": { "patterns": { "mine": { "loop": "solo" } } } }));
            let (passed, message) = world.judge();
            assert!(!passed);
            assert!(
                message.starts_with("runner config (") && message.contains("config.yaml:"),
                "{message}"
            );
            assert!(
                message.contains("custom pattern \"mine\" must declare a non-empty \"promise\""),
                "{message}"
            );
            assert!(!message.contains("source layer"), "{message}");
        }

        #[test]
        fn a_retired_key_fails_naming_the_file_the_line_and_its_replacement() {
            let world = World::new();
            world.project(json!({ "runner": { "patterns": { "reviewed": { "maxRounds": 3 } } } }));
            let (passed, message) = world.judge();
            assert!(!passed);
            let file = world.repo.0.join(".fgos/config.yaml").display().to_string();
            assert!(message.contains(&format!("{file}:")), "{message}");
            assert!(message.contains("runner.loops.reviewed"), "{message}");
            // The same key in the global file names the global file.
            let world = World::new();
            world.global(json!({ "runner": { "patterns": { "reviewed": { "maxRounds": 3 } } } }));
            let (passed, message) = world.judge();
            assert!(!passed);
            assert!(
                message.contains(&world.home.0.join(".fgos/config.yaml").display().to_string()),
                "{message}"
            );
            assert!(message.contains("runner.loops.reviewed"), "{message}");
            // A retired catalog name is refused; custom patterns named loop and loops are not.
            let world = World::new();
            world.project(json!({ "runner": { "patterns": { "research-fan-out-gated": { "loop": "panel", "promise": "old gated" } } } }));
            let (passed, message) = world.judge();
            assert!(!passed);
            assert!(
                message.contains("runner.patterns.research-fan-out"),
                "{message}"
            );
            world.project(json!({ "runner": { "patterns": { "loop": { "loop": "solo", "promise": "pattern named loop" }, "loops": { "loop": "solo", "promise": "pattern named loops" } } } }));
            assert!(world.judge().0);
        }

        #[test]
        fn a_legacy_json_file_keeps_the_retired_key_advice_and_leaves_its_format_to_the_config_row()
        {
            let world = World::new();
            world.legacy(r#"{"runner":{"patterns":{"reviewed":{"maxRounds":3}}}}"#);
            let (passed, message) = world.judge();
            assert!(!passed);
            let file = world.repo.0.join(".fgos/config.json").display().to_string();
            assert!(message.contains(&file), "{message}");
            assert!(
                message.contains("runner.loops.reviewed.maxRounds"),
                "{message}"
            );
            assert!(
                message.contains(&format!("edit {file}, then run `fgos config migrate`")),
                "{message}"
            );
            assert!(!message.contains("config.yaml"), "{message}");
            world.legacy(r#"{"runner":{}}"#);
            assert_eq!(
                world.judge(),
                (true, "not evaluated: a legacy JSON config file is reported by config-format-legacy-json".to_owned())
            );
        }

        #[test]
        fn a_legacy_json_file_that_does_not_parse_fails_naming_the_file_and_where() {
            // The config check names a file that does not parse as a parse finding, not as a legacy one, so the row
            // fails with the door's refusal of the read.
            let world = World::new();
            world.legacy("{ invalid json:");
            assert_eq!(
                world.judge(),
                (
                    false,
                    "config-parse project:config.json:2:1 (syntax-error)".to_owned()
                )
            );
        }

        #[test]
        fn a_clean_legacy_file_in_a_directory_whose_name_holds_the_retired_wording_passes() {
            let world = World {
                repo: Scratch::new(" was retired; -base"),
                home: Scratch::new("patterns-home"),
                payload: Scratch::new("patterns-payload"),
            };
            world.legacy(r#"{"runner":{}}"#);
            let (passed, message) = world.judge();
            assert!(passed, "{message}");
            assert!(message.contains("config-format-legacy-json"), "{message}");
        }

        #[test]
        fn a_catalog_problem_is_attributed_to_the_file_and_line_its_value_came_from() {
            let world = World::new();
            world.global(json!({ "runner": {} })).project(
                json!({ "runner": { "patterns": { "solo": { "defaults": { "maxRounds": 1 } } } } }),
            );
            let (passed, message) = world.judge();
            assert!(!passed);
            assert!(message.starts_with("runner config ("), "{message}");
            assert!(
                message.contains(&world.repo.0.join(".fgos/config.yaml").display().to_string()),
                "{message}"
            );
            assert!(
                message.contains(
                    "pattern \"solo\" default parameter \"maxRounds\" is not read by loop \"solo\""
                ),
                "{message}"
            );
            let world = World::new();
            world.global(json!({ "runner": { "patterns": { "solo": { "defaults": { "maxRounds": 1 } } } } })).project(json!({ "runner": {} }));
            let (passed, message) = world.judge();
            assert!(!passed);
            assert!(
                message.starts_with("runner config (") && message.contains("~/.fgos/config.yaml:"),
                "{message}"
            );
            assert!(
                !message.contains(&world.repo.0.display().to_string()),
                "{message}"
            );
        }

        #[test]
        fn what_a_project_tunes_is_said_back_as_warnings_information_and_hints() {
            let world = World::new();
            world.project(json!({ "runner": {
                "loops": { "reviewed": { "bounds": { "maxRounds": { "min": 1, "max": 2 } } } },
                "patterns": { "seatBinding": { "schema": 2 }, "heavy-review": { "loop": "reviewed", "promise": "a heavy review", "defaults": { "maxRounds": 5 } } },
            } }));
            let (passed, message) = world.judge();
            assert!(passed);
            assert!(message.starts_with("warning: ") && message.contains("pattern \"heavy-review\" default maxRounds=5 is beyond loop \"reviewed\" bounds [1, 2] (runs unclamped)"), "{message}");
            for runner in [
                json!({ "loops": { "reviewed": { "maxRounds": 3 } }, "patterns": { "seatBinding": { "schema": 1 } } }),
                json!({ "loops": { "reviewed": { "maxRounds": 3 } } }),
            ] {
                let world = World::new();
                world.project(json!({ "runner": runner }));
                let (passed, message) = world.judge();
                assert!(passed);
                assert!(message.starts_with("warning: ") && message.contains("set `runner.patterns.seatBinding.schema` to 2 so older releases refuse this file"), "{message}");
            }
            let world = World::new();
            world.project(json!({ "runner": { "loops": { "reviewed": { "maxRounds": 3 } }, "patterns": { "seatBinding": { "schema": 2 } } } }));
            assert!(!world.judge().1.contains("seatBinding.schema"));
            // Loops in the global file alone ask no project marker; a global catalog entry warns about older releases.
            let world = World::new();
            world
                .global(json!({ "runner": { "loops": { "reviewed": { "maxRounds": 3 } } } }))
                .project(json!({ "runner": {} }));
            assert!(!world.judge().1.contains("to 2 so older releases"));
            let world = World::new();
            world.global(json!({ "runner": { "patterns": { "global-solo": { "loop": "solo", "promise": "global promise" } } } }));
            let (passed, message) = world.judge();
            assert!(passed);
            assert!(message.starts_with("warning: global config declares pattern catalog entries or runner.loops; older releases"), "{message}");
            let world = World::new();
            world.project(json!({ "runner": { "capabilities": { "code:implement": { "minCheckers": ["reviewer"] } } } }));
            assert_eq!(
                world.judge(),
                (
                    true,
                    "info: capability \"code:implement\" minCheckers explicitly omits red-team"
                        .to_owned()
                )
            );
            let world = World::new();
            world.project(json!({ "runner": { "patterns": { "pat-one": { "loop": "solo", "promise": "first promise" }, "pat-two": { "loop": "solo", "promise": "second promise" } } } }));
            let (passed, message) = world.judge();
            assert!(passed);
            assert!(message.starts_with("runner patterns configuration is valid; hint: ") && message.contains("patterns \"pat-one\" and \"pat-two\" have identical loop, params, and invariants"), "{message}");
        }

        #[test]
        fn an_activity_default_beyond_its_loop_bounds_warns_naming_the_workflow() {
            let world = World::new();
            world.payload.write("core/workflows/guide.yaml", "id: guide\nsteps:\n  - id: s\n    units:\n      - id: u\n        template: { capability: fixture:draft, objective: o }\nactivities:\n  - id: act\n    effects: none\n    unit:\n      pattern: reviewed\n      params:\n        maxRounds: 9\n");
            world.project(json!({ "runner": { "loops": { "reviewed": { "bounds": { "maxRounds": { "max": 4 } } } }, "patterns": { "seatBinding": { "schema": 2 } } } }));
            let (passed, message) = world.judge();
            assert!(passed);
            assert!(message.contains("workflow \"guide\" activity \"act\" default maxRounds=9 is beyond loop \"reviewed\" bounds [-inf, 4] (runs unclamped)"), "{message}");
        }
    }
}
