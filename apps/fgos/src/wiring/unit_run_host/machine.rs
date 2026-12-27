//! Where a unit run is and what the machine around it says: the Git roots of its directory, the project's `.fgos`,
//! herdr, the writer id, the bundled pattern catalog, the committed runner config and the sweep of attempts nobody
//! finished. Each answer comes from the door that owns it; nothing is cached across calls.

use std::path::{Path, PathBuf};

use fgos_execution::decide::{CheckoutFacts, Workspace};
use fgos_execution::ports::Machine;
use fgos_execution::runner_config::{
    fgos_dir_from_root, load_runner_config as check_runner, DoorRead,
};
use fgos_execution_engine::unit_run::host::GitRoots;
use fgos_execution_engine::unit_run::run_unit_contract::{ErrorTag, RunUnitError};
use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
use serde_json::{json, Value};

use crate::wiring::dispatch_decide::HostWorkspace;
use crate::wiring::seat_binding::HostMachine;

/// A path as the caller sees it once links are resolved, without Windows' verbatim prefix.
fn real(path: &Path) -> PathBuf {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    fgos_process::path::plain_path(&resolved)
}

/// The Git door over this machine's state root. The unit run commits a worker's edits, so its commits are an
/// agent's, named by the writer id the run already has (a runner started from a shell with no session id gets a
/// process id there, and is still an agent: the commit hook must not take it for a person).
fn driver() -> Result<GitDriver, String> {
    let helper = fgos_holder_lock::HelperExe::current().map_err(|e| e.to_string())?;
    GitDriver::new(&fgos_holder_lock::state_root::state_root().0)
        .map(|driver| {
            driver
                .with_helper(helper)
                .with_commit_for(&git_writer())
        })
        .map_err(|e| e.cause)
}

/// `resolveGitRoots` (retired Node module `src/runner/execution/run.mjs`; last at `85760c6f2`): the worktree and the trusted main checkout of `cwd`, read
/// through the Git door. A read-only caller in a directory that is no repository gets that directory as its own
/// project root; anything else outside a repository is refused with the sentence Node's `RunnerConfigError` carries.
pub fn git_roots(cwd: &Path, allow_no_repository: bool) -> Result<GitRoots, String> {
    let refused = |why: String| {
        format!(
            "fgos run must run inside a git repository (cwd: {}): {why}",
            cwd.display()
        )
    };
    let driver = driver().map_err(refused)?;
    match driver
        .resolve_repo(cwd, cwd)
        .map_err(|e| refused(e.cause))?
    {
        ResolveRepo::NotARepository if allow_no_repository => {
            let root = real(cwd);
            Ok(GitRoots {
                worktree_root: root.clone(),
                main_checkout_root: root,
                is_linked_worktree: false,
                not_a_repository: true,
            })
        }
        ResolveRepo::NotARepository => Err(refused("not a working repository".into())),
        ResolveRepo::Repository(repo) => {
            let Some(worktree) = repo.work_tree() else {
                return Err(refused("not a working repository".into()));
            };
            let (worktree_root, main_checkout_root) =
                (real(worktree), real(repo.trusted_main_root()));
            Ok(GitRoots {
                is_linked_worktree: worktree_root != main_checkout_root,
                worktree_root,
                main_checkout_root,
                not_a_repository: false,
            })
        }
    }
}

/// `fgosDirFromRoot` (`src/convention/fgos-file-registry.mjs`): the project's `.fgos` under its main checkout.
pub fn fgos_dir(main_root: &Path) -> PathBuf {
    PathBuf::from(fgos_dir_from_root(&main_root.to_string_lossy()))
}

/// `detectHerdrPresent` (retired Node module `src/runner/execution/run.mjs`; last at `85760c6f2`): herdr as the process environment shows it, the
/// machine fact the seat-binding door reads.
pub fn herdr_present() -> bool {
    HostMachine::new(None, None).herdr_present()
}

/// `gitWriter` ((retired Node module `src/git/inspect.mjs`; last at `b9912669c`)): this process's writer identity id, as text.
pub fn git_writer() -> String {
    fgos_identity::resolve_current().id.to_string()
}

/// `process.env.USER || 'system'` ((retired Node module `src/runner/execution/unit-run-start.mjs`; last at `85760c6f2`), the record's `createdBy`).
pub fn created_by() -> String {
    std::env::var("USER")
        .ok()
        .filter(|user| !user.is_empty())
        .unwrap_or_else(|| "system".into())
}

/// `shippedCatalog`: the bundled standard's `runner.patterns` and `runner.loops`, the Config crate's answer.
pub fn shipped_catalog() -> Value {
    fgos_config::standard::shipped_runner_catalog()
}

/// The Git door over `worktree` with `main_root` as its trusted main checkout (`gitPortOptions`,
/// (retired Node module `src/git/inspect.mjs`; last at `b9912669c`)).
pub fn git(worktree: &Path, main_root: &Path) -> Result<(GitDriver, RepoHandle), String> {
    let driver = driver()?;
    match driver
        .resolve_repo(worktree, main_root)
        .map_err(|e| e.cause)?
    {
        ResolveRepo::Repository(repo) => Ok((driver, repo)),
        ResolveRepo::NotARepository => Err(format!(
            "{} is not a working repository",
            worktree.display()
        )),
    }
}

/// `resolveMutatingCwdPosture(cwd).reason === 'main-checkout'` (retired Node module `src/runner/dispatch/execution-contract.mjs`; last at `85760c6f2`):
/// the repository root of `worktree` is its main checkout. Outside a repository, or a root that does not resolve,
/// is not the main checkout (the run refuses those elsewhere).
pub fn is_main_checkout(worktree: &Path) -> bool {
    let facts = HostWorkspace {
        process_cwd: worktree.to_path_buf(),
    };
    let dir = worktree.to_string_lossy();
    match (facts.main_checkout_root(&dir), facts.repo_root(&dir)) {
        (Some(main), Ok(root)) => main == root,
        _ => false,
    }
}

/// `sweepAttempts` (retired Node module `src/run-supervisor/client.mjs`; last at `85760c6f2`) as `run.mjs:303` calls it: adopt judges every attempt
/// directory under `assignments_root` that is not closed and finishes what a dead supervisor left, then the attempt
/// sockets no supervisor holds are removed. Best effort: what adopt judged comes back (the `sweep-attempts`
/// internal op reports it; a unit run ignores it).
pub fn sweep_attempts_keeping(
    assignments_root: &Path,
    keep_unit_run_id: Option<&str>,
) -> fgos_run_supervisor::controller::sweep::Swept {
    fgos_execution_engine::unit_run::machine_reads::sweep_attempts_keeping(
        assignments_root,
        keep_unit_run_id,
    )
}

pub fn sweep_attempts(assignments_root: &Path) -> fgos_run_supervisor::controller::sweep::Swept {
    fgos_execution_engine::unit_run::machine_reads::sweep_attempts(assignments_root)
}

/// A refusal of the runner config loader as the `run-unit` error the caller rethrows: its class tag, code and
/// message, and the `path`, `paths` and `detail` it carries.
fn runner_refusal(refusal: &Value) -> RunUnitError {
    let text = |key: &str| refusal.get(key).and_then(Value::as_str);
    let name = text("name").unwrap_or("Error");
    let mut error = RunUnitError::config(text("message").unwrap_or_default(), text("code"), None);
    error.tag = ErrorTag::parse(name).unwrap_or(ErrorTag::Error);
    if error.tag == ErrorTag::Error {
        error.error_class = "error".into();
        error = error.with("name", json!(name));
    }
    for key in ["path", "paths", "detail"] {
        if let Some(value) = refusal.get(key) {
            error = error.with(key, value.clone());
        }
    }
    error
}

/// `loadRunnerConfigForDir` (retired Node module `src/runner/dispatch/config.mjs`; last at `85760c6f2`): the project's runner section through the config
/// door (project over global over the standard, the detected executor filled in, nothing written), checked and its
/// confinement normalised by `fgos-execution`'s one composition. A refusal keeps the door's code.
pub fn load_runner_config(main_root: &Path) -> Result<Value, RunUnitError> {
    load_runner_config_with_origins(main_root).map(|(config, _)| config)
}

/// [`load_runner_config`] with the origins of its values (`runnerOriginsOf`, (retired Node module `src/runner/dispatch/config.mjs`; last at `85760c6f2`)),
/// which name the config layer a collaboration's pattern came from.
pub fn load_runner_config_with_origins(main_root: &Path) -> Result<(Value, Value), RunUnitError> {
    let root = main_root.to_string_lossy();
    let loaded = HostWorkspace {
        process_cwd: main_root.to_path_buf(),
    }
    .load_runner(&root)
    .map_err(|failure| match failure {
        fgos_execution::decide::DecideFailure::ConfigDoor { code, message } => {
            RunUnitError::config(message, Some(&code), None)
        }
        other => RunUnitError::config(other.message(), None, None),
    })?;
    let origins: Vec<Value> = loaded.origins.iter().map(|o| o.to_json()).collect();
    let door = DoorRead::Read {
        runner: loaded.runner,
        origins: origins.clone(),
    };
    check_runner(&root, door)
        .map(|checked| (checked.config, Value::Array(origins)))
        .map_err(|refused| runner_refusal(&refused.to_json()))
}
