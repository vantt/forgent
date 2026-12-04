use crate::admin::DEFAULT_ADMIN_WAIT_MS;
use crate::context::Context;
use crate::work_create::{register, BaseFrom};
use crate::record::{self, Placed};
use crate::{provision, Error, Result};
use fgos_git::WorktreeHandle;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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
        point_cargo_at_land_target(&handle.path, &request.repo_root, &request.state_root)
            .map_err(|e| Error::io("pointing cargo at the land target", &e).at(&handle.path))?;
    }
    Ok(Created {
        handle,
        provisioned,
    })
}

const CARGO_CONFIG: &str = ".cargo/config.toml";

fn git_in(worktree: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    Command::new("git")
        .arg("-C")
        .arg(worktree)
        .args(args)
        .output()
}

/// Make cargo builds in `worktree` use the one land target of the main checkout (`fgos_git::LAND_CARGO_TARGET`, the
/// same constant and root the land door and the release gate use), so no worktree grows a target of its own.
///
/// The carrier is the worktree's own `.cargo/config.toml` `[build] target-dir`: cargo reads it for every build
/// started there, with no environment to hand on. A target the file already names is kept (the land door likewise
/// keeps a caller's own). The checkout stays clean: a file the repository tracks is marked skip-worktree, and a
/// file of our own is git-excluded and recorded as placed, so remove takes it back with the rest of provisioning.
fn point_cargo_at_land_target(
    worktree: &Path,
    repo_root: &Path,
    state_root: &Path,
) -> std::io::Result<()> {
    let target = repo_root.join(fgos_git::LAND_CARGO_TARGET);
    let line = format!(
        "target-dir = {}",
        serde_json::to_string(&target.to_string_lossy()).map_err(std::io::Error::other)?
    );
    let config = worktree.join(CARGO_CONFIG);
    let tracked = git_in(
        worktree,
        &["ls-files", "--error-unmatch", "--", CARGO_CONFIG],
    )?
    .status
    .success();
    let existing = fs::read_to_string(&config).ok();
    let text = match existing.as_deref() {
        Some(t) if t.contains("target-dir") => return Ok(()),
        Some(t) if t.lines().any(|l| l.trim() == "[build]") => {
            let mut out = String::new();
            let mut done = false;
            for l in t.lines() {
                out.push_str(l);
                out.push('\n');
                if !done && l.trim() == "[build]" {
                    out.push_str(&line);
                    out.push('\n');
                    done = true;
                }
            }
            out
        }
        Some(t) => format!(
            "{t}{}[build]\n{line}\n",
            if t.ends_with('\n') { "\n" } else { "\n\n" }
        ),
        None => format!("[build]\n{line}\n"),
    };
    if let Some(parent) = config.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&config, text)?;
    if tracked {
        git_in(
            worktree,
            &["update-index", "--skip-worktree", "--", CARGO_CONFIG],
        )?;
        return Ok(());
    }
    let exclude = git_in(worktree, &["rev-parse", "--git-path", "info/exclude"])?;
    let exclude = PathBuf::from(String::from_utf8_lossy(&exclude.stdout).trim());
    let exclude = if exclude.is_absolute() {
        exclude
    } else {
        worktree.join(exclude)
    };
    let entry = format!("/{CARGO_CONFIG}");
    let current = fs::read_to_string(&exclude).unwrap_or_default();
    if !current.lines().any(|l| l == entry) {
        if let Some(parent) = exclude.parent() {
            fs::create_dir_all(parent)?;
        }
        let sep = if current.is_empty() || current.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        fs::write(&exclude, format!("{current}{sep}{entry}\n"))?;
    }
    if let Some(mut rec) = record::read(state_root, worktree) {
        if !rec.placed.iter().any(|p| p.path() == ".cargo") {
            rec.placed.push(Placed::Dir {
                path: ".cargo".to_owned(),
            });
        }
        rec.placed.retain(|p| p.path() != CARGO_CONFIG);
        rec.placed.push(Placed::File {
            path: CARGO_CONFIG.to_owned(),
            sha256: crate::provision::file_digest(&config)?,
        });
        record::write(state_root, worktree, &rec).map_err(std::io::Error::other)?;
    }
    Ok(())
}
