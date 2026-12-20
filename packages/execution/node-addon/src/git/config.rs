//! RepositoryConfig transport. Policy and effects live in Rust.
use super::{driver_with_helper, operation, text};
use crate::{check, error};
use fgos_git::*;
use napi::Result;
use napi_derive::napi;
use serde_json::{json, Value};
use std::path::Path;
#[napi]
pub struct GitRepositoryConfig {
    driver: GitDriver,
    repo: RepoHandle,
}
#[napi]
impl GitRepositoryConfig {
    #[napi(constructor)]
    pub fn new(
        state_root: String,
        repo_path: String,
        trusted_main: String,
        helper_exe: Option<String>,
    ) -> Result<Self> {
        check()?;
        let driver = driver_with_helper(&state_root, helper_exe)?;
        let repo = match driver
            .resolve_repo(Path::new(&repo_path), Path::new(&trusted_main))
            .map_err(operation)?
        {
            ResolveRepo::Repository(repo) => repo,
            _ => return Err(error("not-a-repository")),
        };
        Ok(Self { driver, repo })
    }
    #[napi]
    pub fn call(&self, method: String, args: Value) -> Result<Value> {
        check()?;
        let path = Path::new(text(&args, "ownedPath")?);
        match method.as_str() {
            "inspectHooks" => Ok(json!(self
                .driver
                .inspect_hooks(&self.repo, path)
                .map_err(operation)?)),
            "ensureHooks" => Ok(json!(self
                .driver
                .ensure_hooks(&self.repo, path, text(&args, "operationId")?)
                .map_err(operation)?)),
            _ => Err(error("unknown Git RepositoryConfig method")),
        }
    }
}
