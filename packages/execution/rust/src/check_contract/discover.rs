//! Source discovery on disk for check contracts and eval suites:
//! release payload (`core/**/checks/*.json`, `domains/**/checks/*.json`,
//! `core|domains/**/eval/suites/<id>/suite.json`) and project (`.fgos/checks/*.json`,
//! `.fgos/eval/suites/<id>/suite.json`).
//!
//! Traversal stops at depth 12 and never follows symlinks, matching Observe's kind discovery
//! (`packages/observe/rust/src/record/registry/discover.rs`).

use super::types::CheckContractError;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const PAYLOAD_TREES: &[&str] = &["core", "domains"];
pub const MAX_DEPTH: usize = 12;

/// One declaration file read from a source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub origin: String,
    pub path: PathBuf,
    pub text: String,
}

/// Check contracts under `core/**/checks/*.json` and `domains/**/checks/*.json`, in lexical path order.
pub fn discover_payload_checks(payload_root: &Path) -> Result<Vec<SourceFile>, CheckContractError> {
    let mut found = Vec::new();
    for tree in PAYLOAD_TREES {
        collect_checks_dirs(&payload_root.join(tree), 0, &mut found)?;
    }
    found.sort();
    read_files("payload", payload_root, found)
}

/// Check contracts under `.fgos/checks/*.json`, in lexical path order.
pub fn discover_project_checks(project_root: &Path) -> Result<Vec<SourceFile>, CheckContractError> {
    let fgos_dir = project_root.join(".fgos");
    if !is_real_dir(&fgos_dir)? {
        return Ok(Vec::new());
    }
    let dir = fgos_dir.join("checks");
    let mut found = json_files_in(&dir)?;
    found.sort();
    read_files("project", project_root, found)
}

/// Eval suites under `core/**/eval/suites/<id>/suite.json` and `domains/**/eval/suites/<id>/suite.json`.
pub fn discover_payload_suites(payload_root: &Path) -> Result<Vec<SourceFile>, CheckContractError> {
    let mut found = Vec::new();
    for tree in PAYLOAD_TREES {
        collect_suite_files(&payload_root.join(tree), 0, &mut found)?;
    }
    found.sort();
    read_files("payload", payload_root, found)
}

/// Eval suites under `.fgos/eval/suites/<id>/suite.json`.
pub fn discover_project_suites(project_root: &Path) -> Result<Vec<SourceFile>, CheckContractError> {
    let fgos_dir = project_root.join(".fgos");
    if !is_real_dir(&fgos_dir)? {
        return Ok(Vec::new());
    }
    let eval_dir = fgos_dir.join("eval");
    if !is_real_dir(&eval_dir)? {
        return Ok(Vec::new());
    }
    let suites_dir = eval_dir.join("suites");
    let mut found = suite_files_in(&suites_dir)?;
    found.sort();
    read_files("project", project_root, found)
}

fn io_error(path: &Path, e: &std::io::Error) -> CheckContractError {
    CheckContractError::Io {
        origin: path.display().to_string(),
        message: e.to_string(),
    }
}

fn is_real_dir(dir: &Path) -> Result<bool, CheckContractError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => Ok(meta.is_dir() && !meta.file_type().is_symlink()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_error(dir, &e)),
    }
}

fn is_real_file(file: &Path) -> Result<bool, CheckContractError> {
    match fs::symlink_metadata(file) {
        Ok(meta) => Ok(meta.is_file() && !meta.file_type().is_symlink()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_error(file, &e)),
    }
}

/// Symlinks are never followed, so a link cannot pull in declarations from outside the tree.
fn collect_checks_dirs(
    dir: &Path,
    depth: usize,
    found: &mut Vec<PathBuf>,
) -> Result<(), CheckContractError> {
    if !is_real_dir(dir)? {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(dir, &e)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| io_error(dir, &e))?;
        let file_type = entry.file_type().map_err(|e| io_error(&entry.path(), &e))?;
        if !file_type.is_dir() || file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if path.file_name().is_some_and(|n| n == "checks") {
            found.extend(json_files_in(&path)?);
        } else if depth < MAX_DEPTH {
            collect_checks_dirs(&path, depth + 1, found)?;
        }
    }
    Ok(())
}

/// Collects `suite.json` files under `**/eval/suites/<id>/suite.json` within `MAX_DEPTH`.
fn collect_suite_files(
    dir: &Path,
    depth: usize,
    found: &mut Vec<PathBuf>,
) -> Result<(), CheckContractError> {
    if !is_real_dir(dir)? {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(io_error(dir, &e)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| io_error(dir, &e))?;
        let file_type = entry.file_type().map_err(|e| io_error(&entry.path(), &e))?;
        if !file_type.is_dir() || file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        let is_eval_suites = path.file_name().is_some_and(|n| n == "suites")
            && path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|n| n == "eval");
        if is_eval_suites {
            found.extend(suite_files_in(&path)?);
        } else if depth < MAX_DEPTH {
            collect_suite_files(&path, depth + 1, found)?;
        }
    }
    Ok(())
}

fn suite_files_in(suites_dir: &Path) -> Result<Vec<PathBuf>, CheckContractError> {
    if !is_real_dir(suites_dir)? {
        return Ok(Vec::new());
    }
    let entries = match fs::read_dir(suites_dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_error(suites_dir, &e)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| io_error(suites_dir, &e))?;
        let file_type = entry.file_type().map_err(|e| io_error(&entry.path(), &e))?;
        if !file_type.is_dir() || file_type.is_symlink() {
            continue;
        }
        let suite_json = entry.path().join("suite.json");
        if is_real_file(&suite_json)? {
            files.push(suite_json);
        }
    }
    Ok(files)
}

fn json_files_in(dir: &Path) -> Result<Vec<PathBuf>, CheckContractError> {
    if !is_real_dir(dir)? {
        return Ok(Vec::new());
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_error(dir, &e)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| io_error(dir, &e))?;
        let file_type = entry.file_type().map_err(|e| io_error(&entry.path(), &e))?;
        let path = entry.path();
        if file_type.is_file()
            && !file_type.is_symlink()
            && path.extension().is_some_and(|x| x == "json")
        {
            files.push(path);
        }
    }
    Ok(files)
}

fn read_files(
    label: &str,
    root: &Path,
    paths: Vec<PathBuf>,
) -> Result<Vec<SourceFile>, CheckContractError> {
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).map_err(|e| io_error(&path, &e))?;
            let relative = path.strip_prefix(root).unwrap_or(&path);
            let shown: Vec<String> = relative
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            Ok(SourceFile {
                origin: format!("{label}:{}", shown.join("/")),
                path,
                text,
            })
        })
        .collect()
}
