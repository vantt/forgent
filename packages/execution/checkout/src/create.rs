use crate::admin::DEFAULT_ADMIN_WAIT_MS;
use crate::context::Context;
use crate::work_create::{register, BaseFrom};
use crate::{provision, Result};
use fgos_git::WorktreeHandle;
use std::path::PathBuf;

/// Whether a new checkout is provisioned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provision {
    /// Dependency install, skill roots, the project's setup commands, then the record.
    Full,
    /// The checkout only: no install, no setup command, no record, nothing placed.
    None,
}

#[derive(Debug, Clone)]
pub struct CreateRequest {
    /// The caller's directory: where the repository is resolved from.
    pub cwd: PathBuf,
    /// The trusted main checkout.
    pub repo_root: PathBuf,
    pub state_root: PathBuf,
    /// The identity the Git port records as the writer.
    pub writer: String,
    /// Where the checkout goes; absolute.
    pub path: PathBuf,
    /// The branch to create; `None` makes a detached checkout.
    pub branch: Option<String>,
    /// Literal base (`HEAD` when `None`).
    pub base: Option<String>,
    pub provision: Provision,
    /// How long to wait for the worktree-admin lock; `DEFAULT_ADMIN_WAIT_MS` when `None`.
    pub wait_ms: Option<u64>,
    /// A checkout made only to run a check in (see `provision`).
    pub disposable: bool,
}

#[derive(Debug)]
pub struct Created {
    pub handle: WorktreeHandle,
    pub provisioned: bool,
}

/// Make the checkout, then provision it unless asked not to. The Git port returns and releases its holds before
/// any setup command runs. A provisioning failure leaves the created checkout in place: the error names its path.
pub fn create(request: &CreateRequest) -> Result<Created> {
    let ctx = Context {
        repo_root: request.repo_root.clone(),
        state_root: request.state_root.clone(),
        writer: request.writer.clone(),
    };
    let handle = register(
        &ctx,
        request.wait_ms.unwrap_or(DEFAULT_ADMIN_WAIT_MS),
        &request.path,
        request.branch.as_deref(),
        BaseFrom {
            cwd: &request.cwd,
            base: request.base.as_deref(),
        },
    )?;
    let provisioned = request.provision == Provision::Full;
    if provisioned {
        provision::provision(
            &handle.path,
            &request.repo_root,
            &request.state_root,
            request.disposable,
        )
        .map_err(|e| {
            if e.worktree_path.is_some() {
                e
            } else {
                e.at(&handle.path)
            }
        })?;
    }
    Ok(Created {
        handle,
        provisioned,
    })
}
