//! The Playbook proposer's host: a playbook case advanced in this process. Each Unit runs through the in-process
//! [`HostUnitRun`](super::unit_run_host::host::HostUnitRun) over the case port held under the proposer's own
//! `advance`; the checkouts a writing Unit runs in are made and removed through the checkout door and the Git driver.
//! `workflow answer`, `start` and `resume` advance a case through [`advance_case`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fgos_execution::run_unit_contract::RunUnitError;
use fgos_git::{GitDriver, Ignored, Oid, RefName, Submodules, TrunkFact, Untracked};
use fgos_workflow::admission::consent::ConsentPort;
use fgos_workflow::admission::port::CasePort;
use fgos_workflow::ledger::LedgerError;
use fgos_workflow::lock::AdvanceHold;
use fgos_workflow::proposer::{
    advance_workflow_run, ProposerHost, UnitRunEvents, ADVANCE_DETACHED_ENV,
};
use serde_json::{json, Value};

use super::execution_routes::{self, RunPort};
use super::workflow::HostAdmission;

/// The proposer's host for the project at `root`.
pub(crate) struct HostProposer {
    root: PathBuf,
    admission: HostAdmission,
    /// The runner config's patterns, read once per advance.
    config: Value,
    payload_root: Option<PathBuf>,
    /// Only the detached advance prints progress: its output is a log nobody watches live.
    print_progress: bool,
}

impl HostProposer {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            admission: HostAdmission::new(root),
            config: super::unit_run_host::machine::load_runner_config(root).unwrap_or(Value::Null),
            payload_root: crate::active_payload_root().ok(),
            print_progress: std::env::var(ADVANCE_DETACHED_ENV).ok().as_deref() == Some("1"),
        }
    }
}

fn open(dir: &Path) -> Result<(GitDriver, fgos_git::RepoHandle), String> {
    GitDriver::open_at(dir)
        .map_err(|e| format!("{} cannot be read as a repository: {e:?}", dir.display()))?
        .ok_or_else(|| format!("{} is not in a repository", dir.display()))
}

fn writer() -> String {
    fgos_identity::resolve::resolve_current().id.to_string()
}

impl HostProposer {
    fn delete_branch(&self, branch: &str, expected: &str) -> Result<(), String> {
        let (driver, repo) = open(&self.root)?;
        let name = RefName::parse(&format!("refs/heads/{branch}")).map_err(|e| format!("{e:?}"))?;
        let oid = Oid::parse(expected, repo.object_format()).map_err(|e| format!("{e:?}"))?;
        driver
            .delete_ref(
                &repo,
                Vec::new(),
                &name,
                &oid,
                &writer(),
                &fgos_git::wal::operation_id("workflow"),
            )
            .map(drop)
            .map_err(|e| format!("branch {branch} cannot be deleted: {e:?}"))
    }
}

impl ProposerHost for HostProposer {
    fn run_unit(
        &self,
        hold: &Arc<AdvanceHold>,
        options: Value,
        events: UnitRunEvents,
    ) -> Result<Value, RunUnitError> {
        let object = options.as_object().cloned().unwrap_or_default();
        // Only the contract's options cross, as they did over the `run-unit` route.
        let checked = fgos_execution::run_unit_contract::request(&object)
            .map_err(|e| RunUnitError::other("error", e))?;
        let options = &checked["options"];
        let port = RunPort::Case(CasePort::held(
            &self.root,
            Arc::clone(hold),
            HostAdmission::new(&self.root),
        ));
        let mut host = execution_routes::unit_run_host(options, Some(port))
            .map_err(|e| RunUnitError::other("error", e))?;
        let UnitRunEvents {
            on_unit_run_created,
            on_case_admitted,
        } = events;
        host.on_unit_run_created = Some(Box::new(move |unit_run_id, _| {
            on_unit_run_created(unit_run_id)
        }));
        host.on_case_admitted = Some(Box::new(move |_, reservation_id| {
            on_case_admitted(reservation_id)
        }));
        host.run_unit(options)
    }

    fn loop_of(&self, pattern: Option<&str>) -> Option<String> {
        fgos_execution::patterns::loop_of(pattern.map(|p| json!(p)).as_ref(), Some(&self.config))
    }

    fn consent(&self) -> &dyn ConsentPort {
        &self.admission
    }

    fn commit(&self, dir: &Path, name: &str) -> Option<String> {
        let (driver, repo) = open(dir).ok()?;
        driver
            .resolve_commit_ref(&repo, name)
            .ok()
            .flatten()
            .map(|oid| oid.as_str().to_string())
    }

    fn create_worktree(
        &self,
        main_root: &Path,
        branch: &str,
        base: &str,
    ) -> Result<PathBuf, String> {
        let parent = std::env::temp_dir();
        let path = parent.join(format!("fgos-wf-wt-{}", fgos_git::wal::operation_id("wt")));
        // A branch an earlier attempt left keeps its commits: the checkout starts from it.
        let base = self
            .commit(main_root, &format!("refs/heads/{branch}"))
            .unwrap_or_else(|| base.to_string());
        let created = fgos_checkout::create(&fgos_checkout::CreateRequest {
            cwd: main_root.to_path_buf(),
            repo_root: main_root.to_path_buf(),
            state_root: fgos_holder_lock::state_root().0,
            writer: writer(),
            path,
            branch: Some(branch.to_string()),
            base: Some(base),
            provision: fgos_checkout::Provision::None,
            wait_ms: None,
            disposable: false,
        })
        .map_err(|e| e.to_string())?;
        Ok(std::fs::canonicalize(&created.handle.path).unwrap_or(created.handle.path))
    }

    fn remove_worktree(
        &self,
        main_root: &Path,
        worktree: &Path,
        branch: Option<&str>,
        delete_branch: bool,
        delivered_to: Option<&str>,
    ) -> Result<(), String> {
        let expected = branch.and_then(|b| self.commit(main_root, &format!("refs/heads/{b}")));
        // A checkout made for a Unit that never ran is delivered where it started.
        let delivered_to = delivered_to
            .map(str::to_string)
            .or_else(|| expected.clone())
            .ok_or_else(|| {
                format!(
                    "{} has no commit its work is delivered to",
                    worktree.display()
                )
            })?;
        fgos_checkout::remove(&fgos_checkout::RemoveRequest {
            cwd: main_root.to_path_buf(),
            repo_root: main_root.to_path_buf(),
            state_root: fgos_holder_lock::state_root().0,
            writer: writer(),
            path: worktree.to_path_buf(),
            delivered_to,
            discard_ignored: false,
        })
        .map_err(|e| e.to_string())?;
        if let (true, Some(branch), Some(expected)) = (delete_branch, branch, expected) {
            self.delete_branch(branch, &expected)?;
        }
        Ok(())
    }

    fn delivered_to(&self, main_root: &Path) -> Option<String> {
        let (driver, repo) = open(main_root).ok()?;
        match driver.resolve_trunk(&repo, None).ok()? {
            TrunkFact::Known { trunk, .. } => self.commit(main_root, trunk.as_str()),
            TrunkFact::Unknown(_) => None,
        }
    }

    fn is_ancestor(
        &self,
        main_root: &Path,
        ancestor: &str,
        descendant: &str,
    ) -> Result<bool, String> {
        let (driver, repo) = open(main_root)?;
        let oid = |v: &str| Oid::parse(v, repo.object_format()).map_err(|e| format!("{e:?}"));
        driver
            .ancestry(&repo, &oid(ancestor)?, &oid(descendant)?)
            .map_err(|e| format!("{e:?}"))
    }

    fn is_clean(&self, worktree: &Path) -> Result<bool, String> {
        let (driver, repo) = open(worktree)?;
        let page = driver
            .status(
                &repo,
                Untracked::Normal,
                Submodules::default(),
                Ignored::default(),
                None,
                1,
            )
            .map_err(|e| format!("{e:?}"))?;
        Ok(page.entries.is_empty())
    }

    fn persona_scope(&self, workflow_id: &str) -> Value {
        let Some(payload) = self.payload_root.as_deref() else {
            return Value::Null;
        };
        match fgos_workflow::definition::catalog::persona_scope(
            workflow_id,
            Some(&self.root),
            payload,
        ) {
            Some((dir, domain)) => json!({
                "workflowDir": dir.map(|d| d.to_string_lossy().into_owned()),
                "owningDomain": domain,
            }),
            None => Value::Null,
        }
    }

    fn log(&self, line: &str) {
        if self.print_progress {
            eprintln!("{line}");
        }
    }
}

/// Advance the playbook case `hold` holds until it completes, fails or parks, in this process. This process is a
/// controller: Ctrl-C and SIGTERM cancel the attempts it started.
pub(crate) fn advance_case(
    root: &Path,
    worktree: &Path,
    hold: AdvanceHold,
) -> Result<Value, LedgerError> {
    fgos_run_supervisor::controller::cancel::enable_cancel_on_signal();
    let host = HostProposer::new(root);
    advance_workflow_run(&host, Arc::new(hold), root, worktree)
}
