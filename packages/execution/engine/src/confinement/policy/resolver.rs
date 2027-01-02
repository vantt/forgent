//! Resolves the grants of a confinement policy into the host resources a driver binds or masks, in the order a
//! driver applies them (a bind over a directory hides every mount made in it before). Every path is canonically
//! resolved; a symlink that leaves its declared root refuses the grant by name and is never clamped.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use fgos_run_supervisor::machine_capacity::inbox_dir;
use serde::Serialize;
use serde_json::Value;

use super::error::ConfinementResourceError;
use super::paths::{
    basename, dirname, exists, is_inside_root, join, lstat_if_present, real_or_null, resolve,
};
use super::roots::{
    canonicalize_and_verify_subpath, confinement_temp_root_for, create_blind_roots_when_missing,
    ensure_session_socket_dir, make_dir, resolve_blind_hidden_roots, resolve_machine_private_roots,
    MachineRootsInput, SESSION_SOCKET_DIR,
};
use super::workspace_paths::{
    validate_workspace_paths, BUILD_TARGET_RESOURCE, LINKED_WORKTREE_RESOURCE,
    MAILBOX_RECORD_RESOURCE, PEER_SESSIONS_RESOURCE, PROJECT_TRANSCRIPTS_RESOURCE,
};

type Resolved<T> = Result<T, ConfinementResourceError>;

/// Where a resource is delivered from: always the host here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExecutionTarget {
    pub location: &'static str,
    pub path: String,
}

/// One resolved resource: what to bind or mask, where, and how.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedResource {
    pub resource: String,
    pub identity: String,
    pub host_target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temp_root: Option<String>,
    pub execution_target: ExecutionTarget,
    pub delivery: &'static str,
    pub collect: &'static str,
    pub access: String,
    pub allocation: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine_private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confinement_root: Option<bool>,
    /// A launch value this resource's `env` replaced, so the result names the replacement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
}

/// One grant of the effective policy.
#[derive(Debug, Clone, Default)]
pub struct Grant {
    pub resource: String,
    pub access: String,
    /// `run-output` only: which subdirectory of the run directory the worker writes.
    pub subpath: Option<String>,
    /// `workspace-paths` only: the named paths of the project root.
    pub paths: Option<Value>,
    /// `project-transcripts` only: the plain name of the private drafts directory under `.fgos/observe/private/`.
    pub drafts: Option<String>,
}

/// What the launch knows about where it runs.
#[derive(Debug, Clone, Default)]
pub struct ResolveContext {
    pub run_dir: Option<String>,
    pub fgos_dir: Option<String>,
    pub repo_root: Option<String>,
    pub cwd: Option<String>,
    pub adapter: Option<String>,
    pub assignment_launch_context: bool,
    pub launch_command: Option<String>,
    pub launch_path: Option<String>,
    /// A head session's role: the name its own cargo build directory is keyed by (a role outlives every attempt of it). `None` for
    /// every launch that is not a head session.
    pub head_key: Option<String>,
    /// The `CARGO_TARGET_DIR` of the launch's own environment.
    pub launch_cargo_target_dir: Option<String>,
}

/// Everything a resolution reads: the grants, the launch context and every machine fact, passed in.
#[derive(Debug, Clone, Default)]
pub struct ResolveInput {
    pub dispatch_id: String,
    pub context: ResolveContext,
    pub grants: Vec<Grant>,
    pub private_home_root: Option<String>,
    pub temp_root: Option<String>,
    /// The confinement temp root when the backend names none.
    pub default_temp_root: String,
    pub credentials_path: Option<String>,
    pub credentials_dir: Option<String>,
    /// `<global fgOS dir>/credentials`, where credentials sit when the provider names no path.
    pub default_credentials_dir: String,
    pub blind: bool,
    pub home_dir: String,
    pub claude_socket_base: String,
    pub xdg_runtime_dir: Option<String>,
    pub xdg_config_home: Option<String>,
    pub herdr_socket_path: Option<String>,
    pub login_stores: Vec<String>,
    pub confinement_roots: Vec<String>,
    /// The holder-lock registry's path of the `mailbox` lock for this project's `.fgos`.
    pub mailbox_lock_path: String,
    pub uid: Option<u32>,
    /// The host process's `CARGO_HOME`; used only when absolute.
    pub cargo_home: Option<String>,
    /// The host process's `RUSTUP_HOME`; used only when absolute.
    pub rustup_home: Option<String>,
}

fn root_of(context: &ResolveContext) -> Option<&str> {
    [context.repo_root.as_deref(), context.cwd.as_deref()]
        .into_iter()
        .flatten()
        .find(|r| !r.is_empty())
}

fn host(path: &str) -> ExecutionTarget {
    ExecutionTarget {
        location: "host",
        path: path.to_string(),
    }
}

/// A resource that is an existing host path, mounted as is.
fn mount(
    resource: &str,
    identity: String,
    host_target: &str,
    collect: &'static str,
    access: &str,
) -> ResolvedResource {
    ResolvedResource {
        resource: resource.to_string(),
        identity,
        host_target: Some(host_target.to_string()),
        temp_root: None,
        execution_target: host(host_target),
        delivery: "mount",
        collect,
        access: access.to_string(),
        allocation: "existing",
        env: None,
        machine_private: None,
        confinement_root: None,
        replaces: None,
    }
}

fn hidden(root: &str, machine_private: bool, confinement_root: bool) -> ResolvedResource {
    ResolvedResource {
        resource: "hidden-root".to_string(),
        identity: format!("hidden-root:{root}"),
        host_target: Some(root.to_string()),
        temp_root: None,
        execution_target: host(root),
        delivery: "mask",
        collect: "none",
        access: "hidden".to_string(),
        allocation: "existing",
        env: None,
        machine_private: machine_private.then_some(true),
        confinement_root: confinement_root.then_some(true),
        replaces: None,
    }
}

/// `rel` under `root` as one real path: `root` is resolved once, and every component below it that exists must be
/// what it names, never a symbolic link, so a link at the target or at any directory between them cannot redirect a
/// grant elsewhere (`runtime/mailbox -> ..` would grant all of `.fgos`, `docs -> .` the whole project).
fn unredirected_path(root: &str, rel: &str, label: &str) -> Resolved<(String, String)> {
    let real_root = fs::canonicalize(root)
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|err| io_error(label, &err))?;
    let mut at = real_root.clone();
    for part in rel.split(['/', '\\']).filter(|p| !p.is_empty()) {
        at = join(&at, part);
        let seen = lstat_if_present(&at).map_err(|err| io_error(label, &err))?;
        if seen.is_some_and(|m| m.file_type().is_symlink()) {
            let shown = at
                .strip_prefix(&format!("{real_root}/"))
                .unwrap_or(&at)
                .to_string();
            return Err(ConfinementResourceError::invalid(format!(
                "{label}: \"{shown}\" under {real_root} is a symbolic link; a grant names real paths only."
            )));
        }
    }
    Ok((real_root, at))
}

fn io_error(label: &str, err: &io::Error) -> ConfinementResourceError {
    ConfinementResourceError::invalid(format!("{label}: {err}"))
}

/// Makes the directory `rel` of `real_root` one component at a time, refusing a link or a non-directory on the way.
fn ensure_real_dir(
    real_root: &str,
    rel: &str,
    mode: u32,
    label: &str,
) -> Result<String, ConfinementResourceError> {
    let mut at = real_root.to_string();
    for part in rel.split('/') {
        at = join(&at, part);
        match make_dir(&at, mode, false) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(unavailable_io(real_root, &err)),
        }
        let seen = fs::symlink_metadata(&at).map_err(|err| unavailable_io(real_root, &err))?;
        if seen.file_type().is_symlink() || !seen.is_dir() {
            return Err(ConfinementResourceError::invalid(format!(
                "{label}: {at} is not a real directory; a grant names real paths only."
            )));
        }
    }
    Ok(at)
}

fn unavailable_io(fgos_dir: &str, err: &io::Error) -> ConfinementResourceError {
    ConfinementResourceError::new(
        "mailbox-record-unavailable",
        format!("the mailbox record under {fgos_dir} cannot be prepared: {err}"),
    )
}

/// Opens the lock file in place (created when missing, never replaced) and closes it. The open never follows a link
/// at the path, so a link planted after the component check cannot make it create a file elsewhere.
fn touch_lock_file(lock: &str) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW).mode(0o644);
    }
    options.open(lock).map(drop)
}

/// What a mailbox-record grant binds, created when missing so the bind can be made: the lock file of the holder-lock
/// registry's `mailbox` row (an existing inode, opened and flocked in place) and the mailbox runtime directory,
/// where the record is written by temp file and rename. Exactly those two real paths of the real `.fgos`: a
/// symbolic link at either or at any directory between them refuses the grant, and nothing is created through one.
fn mailbox_record_paths(fgos_dir: &str, lock_path: &str) -> Resolved<[(&'static str, String); 2]> {
    let label = MAILBOX_RECORD_RESOURCE;
    let base = resolve(fgos_dir);
    let lock_rel = lock_path
        .strip_prefix(&format!("{base}/"))
        .unwrap_or(lock_path)
        .to_string();
    let dir_rel = "runtime/mailbox";
    let (real_root, lock) =
        unredirected_path(fgos_dir, &lock_rel, label).map_err(|e| to_unavailable(e, fgos_dir))?;
    unredirected_path(fgos_dir, dir_rel, label).map_err(|e| to_unavailable(e, fgos_dir))?;
    ensure_real_dir(&real_root, &dirname(&lock_rel), 0o755, label)?;
    touch_lock_file(&lock).map_err(|err| {
        #[cfg(unix)]
        if err.raw_os_error() == Some(libc::ELOOP) {
            return ConfinementResourceError::invalid(format!(
                "{label}: {lock} is a symbolic link; a grant names real paths only."
            ));
        }
        unavailable_io(fgos_dir, &err)
    })?;
    let meta = fs::symlink_metadata(&lock).map_err(|err| unavailable_io(fgos_dir, &err))?;
    if meta.file_type().is_symlink() {
        return Err(ConfinementResourceError::invalid(format!(
            "{label}: {lock} is a symbolic link; a grant names real paths only."
        )));
    }
    if !meta.is_file() {
        return Err(ConfinementResourceError::invalid(format!(
            "{label}: {lock} is not a regular file."
        )));
    }
    let dir = ensure_real_dir(&real_root, dir_rel, 0o700, label)?;
    Ok([("lock", lock), ("record", dir)])
}

/// A failure that is not already a named refusal is "unavailable": the `.fgos` cannot take the record.
fn to_unavailable(err: ConfinementResourceError, fgos_dir: &str) -> ConfinementResourceError {
    if err.code == "confinement-grant-invalid" && err.message.contains("a symbolic link") {
        return err;
    }
    ConfinementResourceError::new(
        "mailbox-record-unavailable",
        format!(
            "the mailbox record under {fgos_dir} cannot be prepared: {}",
            err.message
        ),
    )
}

/// The git directory of the checkout rooted at `workspace_root` (a linked worktree's own git directory, not the
/// shared one), or `None` when `workspace_root` is not itself a checkout root. The Git port's disk-only topology
/// check answers it: a linked worktree's `.git` file is only a hint, trusted when the main checkout's registration
/// names it back, so a forged `.git` file can never point the grant at a directory of its choosing.
pub fn resolve_workspace_git_metadata(workspace_root: &str) -> Resolved<Option<String>> {
    if !exists(&join(workspace_root, ".git")) {
        return Ok(None);
    }
    let unreadable = |cause: &str| {
        ConfinementResourceError::invalid(format!(
            "git metadata of workspace \"{workspace_root}\" is unreadable: {cause}"
        ))
    };
    let repo = fgos_git::GitDriver::topology_at(Path::new(workspace_root))
        .map_err(|err| unreadable(&err.cause))?;
    let Some(repo) = repo.filter(|repo| repo.work_tree().is_some()) else {
        return Ok(None);
    };
    let git_dir = repo.git_dir().to_string_lossy().into_owned();
    real_or_null(&git_dir)
        .map(Some)
        .ok_or_else(|| unreadable(&format!("{git_dir} does not exist.")))
}

/// The directory that belongs to this dispatch alone under the hidden roots: its assignment round directory
/// (`<assignments>/<unit run>/<role>/<round>`, the parent of `runs/<attempt>`), or the run directory itself when the
/// dispatch has no assignment.
fn own_dispatch_dir(run_dir: &str) -> String {
    let run = resolve(run_dir);
    if basename(&dirname(&run)) == "runs" {
        dirname(&dirname(&run))
    } else {
        run
    }
}

fn real_dir(path: &str) -> Option<String> {
    real_or_null(path).filter(|real| fs::metadata(real).map(|m| m.is_dir()).unwrap_or(false))
}

/// The directories a peer-sessions grant binds, read-write: the host's session socket directory at its own path, and
/// the host's session registry (`{home}/.claude/sessions`) where the head's Claude Code reads it, under its config
/// directory: the private home when the launch has one, else the host's own. A directory that does not exist is not
/// bound (no session ever ran there, so there is nobody to reach); a symbolic link is followed to the real directory.
fn peer_session_resources(
    input: &ResolveInput,
    private_home: Option<&str>,
    access: &str,
) -> Vec<ResolvedResource> {
    let base = resolve(&input.claude_socket_base);
    ensure_session_socket_dir(&base, input.uid);
    let sockets = real_dir(&join(&base, SESSION_SOCKET_DIR));
    let registry = real_dir(&join(
        &join(&resolve(&input.home_dir), ".claude"),
        "sessions",
    ));
    let runtime_is_base = input
        .xdg_runtime_dir
        .as_deref()
        .is_some_and(|x| x.starts_with('/') && resolve(x) == base);
    let base_env = if runtime_is_base {
        "XDG_RUNTIME_DIR"
    } else {
        "CLAUDE_CODE_TMPDIR"
    };
    let mut out = Vec::new();
    if let Some(sockets) = sockets {
        let target = join(&base, SESSION_SOCKET_DIR);
        let mut resource = mount(
            PEER_SESSIONS_RESOURCE,
            format!("{PEER_SESSIONS_RESOURCE}:sockets"),
            &sockets,
            "none",
            access,
        );
        resource.execution_target = host(&target);
        resource.env = Some(BTreeMap::from([(base_env.to_string(), base.clone())]));
        out.push(resource);
    }
    if let Some(registry) = registry {
        let target = private_home.map_or_else(|| registry.clone(), |home| join(home, "sessions"));
        let mut resource = mount(
            PEER_SESSIONS_RESOURCE,
            format!("{PEER_SESSIONS_RESOURCE}:registry"),
            &registry,
            "none",
            access,
        );
        resource.execution_target = host(&target);
        out.push(resource);
    }
    out
}

/// The install directories an agent CLI keeps inside its own login home, relative to that home; none holds a login
/// file. pi: `bin` and `install`; codex: `packages`.
const CLI_INSTALL_SUBTREES: [&str; 3] = ["bin", "install", "packages"];

/// The real path of the file `command` runs (looked up on `search_path` when it names no directory), or `None`.
fn launch_program(command: Option<&str>, search_path: Option<&str>) -> Option<String> {
    let command = command.filter(|c| !c.is_empty())?;
    let candidates: Vec<String> = if command.contains('/') {
        vec![resolve(command)]
    } else {
        search_path
            .unwrap_or("")
            .split(':')
            .filter(|d| !d.is_empty())
            .map(|dir| join(dir, command))
            .collect()
    };
    candidates
        .iter()
        .filter_map(|c| real_or_null(c))
        .find(|real| fs::metadata(real).map(|m| m.is_file()).unwrap_or(false))
}

/// What is bound back, read-only, after the masks so a program that resolves inside a masked root starts: the
/// install directories of that root that exist, else the program file alone. A directory whose real path is or
/// holds a masked root is never bound back.
fn launch_program_bind_backs(program: Option<&str>, masked: &[String]) -> Vec<String> {
    let Some(program) = program else {
        return Vec::new();
    };
    let Some(root) = masked.iter().find(|m| is_inside_root(program, m)) else {
        return Vec::new();
    };
    let exposes_masked = |real: &str| masked.iter().any(|m| is_inside_root(m, real));
    let subtrees: Vec<String> = CLI_INSTALL_SUBTREES
        .iter()
        .map(|name| join(root, name))
        .filter(|dir| real_dir(dir).is_some_and(|real| !exposes_masked(&real)))
        .collect();
    if subtrees.iter().any(|dir| is_inside_root(program, dir)) {
        subtrees
    } else {
        vec![program.to_string()]
    }
}

/// A cache directory already on the host and outside every machine-private root and confinement root; `None` when it
/// is absent (nothing was cached) or hidden (a grant never re-exposes a hidden root).
fn bindable_cache(
    real: String,
    machine_private: &[String],
    confinement_roots: &[String],
) -> Option<String> {
    (!machine_private
        .iter()
        .chain(confinement_roots)
        .any(|root| is_inside_root(&real, root)))
    .then_some(real)
}

/// The real subdirectories of `dir`, sorted; an absent or unreadable directory has none.
fn real_subdirs(dir: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter_map(|entry| real_dir(&entry.path().to_string_lossy()))
        .collect();
    out.sort();
    out
}

/// The one directory `ort-sys` unpacked its prebuilt ONNX Runtime into under a cache: `dfbin/<target-triple>/<hash>`,
/// the directory holding `libonnxruntime.a`. Only exactly one is usable: with none there is nothing to link, and with
/// several the resolver cannot tell which target the launch builds for. A link that resolves outside the cache names
/// a path the cache mount does not carry, so it is not usable either.
fn single_ort_lib_dir(cache: &str) -> Option<String> {
    let mut found: Vec<String> = real_subdirs(&join(cache, "dfbin"))
        .iter()
        .flat_map(|target| real_subdirs(target))
        .filter(|lib| is_inside_root(lib, cache))
        .collect();
    (found.len() == 1).then(|| found.remove(0))
}

/// The name of a linked worktree's link file, and of a main checkout's repository directory.
const GIT_LINK_FILE: &str = ".git";

/// The main checkout the repository at `at` belongs to, as the Git door's topology check names it.
fn main_of(at: &str) -> Option<PathBuf> {
    fgos_git::GitDriver::topology_at(Path::new(at))
        .ok()
        .flatten()
        .filter(|repo| repo.work_tree().is_some())
        .map(|repo| repo.trusted_main_root().to_path_buf())
}

/// The main checkout of `path` when `path` is a linked worktree: its link file is one the main checkout registered.
fn linked_worktree_main(path: &str) -> Option<PathBuf> {
    std::fs::symlink_metadata(Path::new(path).join(GIT_LINK_FILE))
        .is_ok_and(|m| m.is_file())
        .then(|| main_of(path))
        .flatten()
}

/// The mounts of a `linked-worktree` grant: the worktree read-write, then its `.git` file and `.fgos` read-only. The
/// path is taken only when the Git door's topology check names it a linked worktree of the project (its `.git` file is
/// registered by the main checkout), reached through no symlink.
fn linked_worktree_paths(
    context: &ResolveContext,
    paths: Option<&Value>,
) -> Resolved<Vec<(&'static str, String, &'static str)>> {
    let invalid = ConfinementResourceError::invalid;
    let path = paths
        .and_then(Value::as_array)
        .filter(|list| list.len() == 1)
        .and_then(|list| list[0].as_str())
        .filter(|p| Path::new(p).is_absolute())
        .ok_or_else(|| invalid("linked-worktree takes exactly one absolute path.".to_string()))?;
    let real = real_or_null(path)
        .filter(|real| real == path)
        .ok_or_else(|| {
            invalid(format!(
                "linked-worktree \"{path}\" does not exist or is reached through a symlink."
            ))
        })?;
    let root = root_of(context).ok_or_else(|| {
        invalid("linked-worktree requires context.repoRoot or context.cwd.".to_string())
    })?;
    if !linked_worktree_main(&real).is_some_and(|main| Some(main) == main_of(root)) {
        return Err(invalid(format!(
            "linked-worktree \"{path}\" is not a linked worktree of the project."
        )));
    }
    let mut mounts = vec![("tree", real.clone(), "read-write")];
    for name in [".git", ".fgos"] {
        // Joined natively: the Windows canonical spelling (`\\?\`) does not read `/` as a separator, and a `join`
        // that wrote one would find neither path and leave the writable tree without its read-only mounts.
        let kept = Path::new(&real).join(name).display().to_string();
        if exists(&kept) {
            mounts.push((name, kept, "read"));
        }
    }
    Ok(mounts)
}

/// Whether a confined write seat gets an on-disk build target: `runner.confinement.seatTarget`, on unless the
/// effective config says `false`.
fn seat_target_enabled(fgos_dir: &str) -> bool {
    let Some(root) = Path::new(fgos_dir).parent() else {
        return true;
    };
    // An unreadable config keeps the default (on): the target is a cache and the cage stays read-only elsewhere.
    let snapshot = fgos_config::machine::project_snapshot(root, |key| std::env::var(key).ok());
    !matches!(
        snapshot
            .ok()
            .and_then(|s| s.value.pointer("/runner/confinement/seatTarget").cloned()),
        Some(Value::Bool(false))
    )
}

/// The launch's `CARGO_TARGET_DIR` when it lies under the cage's private `/tmp`, which the seat target replaces.
fn replaced_tmp_target(launch_value: Option<&str>) -> Option<String> {
    launch_value
        .filter(|v| Path::new(v).is_absolute() && is_inside_root(v, "/tmp"))
        .map(str::to_string)
}

/// The `.fgos` directory of a launch that is given an on-disk build target: an assignment seat that writes a worktree,
/// or a head whose grant names the build target, with `runner.confinement.seatTarget` on. Any other launch keeps the
/// cage it had.
fn build_target_wanted(input: &ResolveInput) -> Option<&str> {
    let writes = grant_of(&input.grants, BUILD_TARGET_RESOURCE).is_some()
        || (input.context.assignment_launch_context
            && grant_of(&input.grants, "workspace")
                .is_some_and(|g| matches!(g.access.as_str(), "write" | "read-write")));
    let fgos_dir = input
        .context
        .fgos_dir
        .as_deref()
        .filter(|d| !d.is_empty())?;
    (writes && seat_target_enabled(fgos_dir)).then_some(fgos_dir)
}

/// The on-disk cargo target of the worktree a launch writes: the workspace of a write seat, or the one worktree a head's
/// `linked-worktree` grant names. Bound read-write and named as `CARGO_TARGET_DIR`, so two worktrees never share build
/// output and no build lands in the cage's private `/tmp`. Only this worktree's workers directory is ever bound, so a
/// confined worker's outputs stay out of the directories the gates trust. A launch `CARGO_TARGET_DIR` under `/tmp` is
/// replaced and the resource names the value it replaced. `None` when the launch writes no linked worktree.
fn worktree_target_resource(
    input: &ResolveInput,
    machine_private: &[String],
    confinement_roots: &[String],
) -> Option<ResolvedResource> {
    let fgos_dir = build_target_wanted(input)?;
    let declared = if grant_of(&input.grants, BUILD_TARGET_RESOURCE).is_some() {
        grant_of(&input.grants, LINKED_WORKTREE_RESOURCE)?
            .paths
            .as_ref()?
            .get(0)?
            .as_str()?
    } else {
        root_of(&input.context)?
    };
    let tree = real_or_null(declared)?;
    let main = linked_worktree_main(&tree)?;
    let worktrees = fgos_git::root_dir("worktrees", &main)?;
    let dirs = fgos_convention::worktree_build_directories(&worktrees, Path::new(&tree))?;
    let target = open_build_dir(
        &main,
        &dirs.workers,
        "seat-cargo-target",
        fgos_dir,
        machine_private,
        confinement_roots,
    )?;
    let mut res = mount(
        "seat-cargo-target",
        format!("seat-cargo-target:{target}"),
        &target,
        "none",
        "read-write",
    );
    res.env = Some(BTreeMap::from([(
        "CARGO_TARGET_DIR".to_string(),
        target.clone(),
    )]));
    // The launch's own `CARGO_TARGET_DIR` is the value being replaced, never the host process's.
    res.replaces = replaced_tmp_target(input.context.launch_cargo_target_dir.as_deref());
    Some(res)
}

/// Makes the build directory `dir`, which lies below the parent of the main checkout `main`, ready to bind: component
/// by component and through no link, outside the project's own state and repository directories and every forbidden
/// root, marked with `CACHEDIR.TAG` and its time refreshed, so cleanup reads it as used. `None` when it cannot be made
/// or would fall inside a root no grant opens: a build directory is an optimisation and never a reason to refuse a launch.
fn open_build_dir(
    main: &Path,
    dir: &Path,
    label: &str,
    fgos_dir: &str,
    machine_private: &[String],
    confinement_roots: &[String],
) -> Option<String> {
    let project = main.to_string_lossy().into_owned();
    let parent = main.parent()?;
    let rel = dir
        .strip_prefix(parent)
        .ok()?
        .iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    let parent = real_or_null(&parent.to_string_lossy())?;
    let dir = ensure_real_dir(&parent, &rel, 0o755, label).ok()?;
    let forbidden = [
        join(&project, ".fgos"),
        join(&project, GIT_LINK_FILE),
        resolve(fgos_dir),
    ];
    if forbidden
        .iter()
        .map(String::as_str)
        .chain(machine_private.iter().map(String::as_str))
        .chain(confinement_roots.iter().map(String::as_str))
        .any(|root| is_inside_root(&dir, root))
    {
        return None;
    }
    // Cargo writes `CACHEDIR.TAG` only into a directory it creates, and `cargo clean --target-dir` refuses one without
    // it, so the marker goes in here, also into a directory an earlier launch left.
    let _ = fgos_git::write_cachedir_tag(Path::new(&dir));
    let _ = fs::File::open(&dir).and_then(|d| d.set_modified(std::time::SystemTime::now()));
    Some(dir)
}

/// The one directory every assignment seat may write whatever its grants, so each test run it makes is recorded: the
/// project's inbox of test-run facts. A head session gets none. **What a seat writes there is untrusted**, and every
/// seat shares it, blind ones included. A directory that cannot be made real gives no mount, never a refused launch.
fn seat_test_inbox_resource(
    input: &ResolveInput,
    machine_private: &[String],
) -> Option<ResolvedResource> {
    let context = &input.context;
    if !context.assignment_launch_context || context.head_key.is_some() {
        return None;
    }
    let real_fgos = real_dir(context.fgos_dir.as_deref().filter(|d| !d.is_empty())?)?;
    if machine_private
        .iter()
        .any(|root| is_inside_root(&real_fgos, root))
    {
        return None;
    }
    // The writer's own path, taken relative to `.fgos`.
    let rel = inbox_dir(Path::new(""))
        .strip_prefix(".fgos")
        .ok()?
        .iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    let inbox = ensure_real_dir(&real_fgos, &rel, 0o755, "seat-test-inbox").ok()?;
    Some(mount(
        "seat-test-inbox",
        "seat-test-inbox".to_string(),
        &inbox,
        "none",
        "read-write",
    ))
}

/// The host binary a seat's dev-host route runs through, read-only, named as `FGOS_HOST_BIN`: a Node test in a linked
/// worktree loads its native doors only through that host (`FGOS_HOST_BIN` of the host process, else the running
/// executable). The binary is bound at its own path so a mask over its directory cannot hide it; it is never writable.
fn seat_host_binary_resource(machine_private: &[String]) -> Option<ResolvedResource> {
    let declared = std::env::var("FGOS_HOST_BIN")
        .ok()
        .filter(|v| Path::new(v).is_absolute())
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .map(|p| p.to_string_lossy().into_owned())
        })?;
    let real = real_or_null(&declared)
        .filter(|r| fs::metadata(r).map(|m| m.is_file()).unwrap_or(false))?;
    if machine_private
        .iter()
        .any(|root| is_inside_root(&real, root))
    {
        return None;
    }
    let mut res = mount(
        "seat-host-binary",
        format!("seat-host-binary:{real}"),
        &real,
        "none",
        "read",
    );
    res.env = Some(BTreeMap::from([(
        "FGOS_HOST_BIN".to_string(),
        real.clone(),
    )]));
    Some(res)
}

/// The owner's toolchain cache mounts: the cargo home, the rustup home and ONNX Runtime's prebuilt binary cache, each
/// a real existing directory that lies neither inside a machine-private root nor inside a confinement root. The host's
/// `CARGO_HOME` / `RUSTUP_HOME` wins when absolute, else `<home>/.cargo` / `<home>/.rustup`; the ort cache is always
/// `<home>/.cache/ort.pyke.io`. Read-only, so nothing in the sandbox writes the cache; the cargo mount also forces
/// offline, credential-free fetching so a missing revision fails at once, and the ort mount names the one prebuilt
/// library directory because `ort-sys` reads that offline flag as "skip download" and never links its own cache.
fn toolchain_cache_resources(
    input: &ResolveInput,
    machine_private: &[String],
    confinement_roots: &[String],
) -> Vec<ResolvedResource> {
    let cache = |env_value: &Option<String>, fallback: &str| {
        let declared = env_value
            .as_deref()
            .filter(|v| Path::new(v).is_absolute())
            .map(str::to_string)
            .unwrap_or_else(|| join(&input.home_dir, fallback));
        real_dir(&declared)
            .and_then(|real| bindable_cache(real, machine_private, confinement_roots))
    };
    let mut out = Vec::new();
    for (name, path) in [
        ("cargo", cache(&input.cargo_home, ".cargo")),
        ("rustup", cache(&input.rustup_home, ".rustup")),
    ] {
        let Some(path) = path else { continue };
        let mut res = mount(
            "toolchain-cache",
            format!("toolchain-cache:{name}"),
            &path,
            "none",
            "read",
        );
        let mut env = BTreeMap::new();
        if name == "cargo" {
            env.insert("CARGO_HOME".to_string(), path.clone());
            env.insert("CARGO_NET_OFFLINE".to_string(), "true".to_string());
            env.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
        } else {
            env.insert("RUSTUP_HOME".to_string(), path.clone());
        }
        res.env = Some(env);
        out.push(res);
    }
    // The ort cache is one resource with the library directory it names, or none at all: a prebuilt runtime nobody can
    // point at is no cache, and a variable naming an empty path would only hide the real failure.
    if let Some(path) = cache(&None, ".cache/ort.pyke.io") {
        if let Some(lib) = single_ort_lib_dir(&path) {
            let mut res = mount(
                "toolchain-cache",
                "toolchain-cache:ort".to_string(),
                &path,
                "none",
                "read",
            );
            res.env = Some(BTreeMap::from([("ORT_LIB_PATH".to_string(), lib)]));
            out.push(res);
        }
    }
    out
}

/// A head role's cargo build directory below the worktrees directory (the declared `head` build directory), the role
/// as one plain name (anything but a name character is flattened, never a path step). `None` for an empty role.
pub fn head_cargo_target_path(role: &str) -> Option<String> {
    let key: String = role
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    (!key.is_empty()).then(|| fgos_convention::build_directory("head").path_for(&key))
}

/// The role key inside a head build directory's name: the name without the declared prefix.
fn key_of_head_dir(name: &str) -> &str {
    fgos_convention::build_directory("head")
        .entry_pattern()
        .and_then(|(_, prefix, _)| name.strip_prefix(prefix))
        .unwrap_or(name)
}

/// The cargo build directory of a head role: [`head_cargo_target_path`] below `<worktrees>`, where `<worktrees>` is the
/// `<project>-worktrees` directory beside the project (the place `fgos worktree targets` lists and reaps lane targets
/// from). Real disk, outside `.fgos`, `.git`, every machine-private root and confinement root, and keyed by the
/// head's role, not by the attempt, so a rotated head finds the build it left. Writable, with `CARGO_TARGET_DIR` set to it,
/// because the tracked `.cargo/config.toml` points cargo into the main checkout's `.fgos`, which a head never writes.
/// `None` for a launch that is not a head session, when the directory would fall inside a root a grant never opens, or
/// when it cannot be made at all — a build directory is an optimisation and never a reason to refuse a launch, the same
/// way the seat target is skipped.
fn head_cargo_target_resource(
    input: &ResolveInput,
    machine_private: &[String],
    confinement_roots: &[String],
) -> Option<ResolvedResource> {
    let context = &input.context;
    let (Some(key), Some(fgos_dir)) = (
        context.head_key.as_deref(),
        context.fgos_dir.as_deref().filter(|d| !d.is_empty()),
    ) else {
        return None;
    };
    let below = head_cargo_target_path(key)?;
    let project = PathBuf::from(dirname(&resolve(fgos_dir)));
    let worktrees = fgos_git::root_dir("worktrees", &project)?;
    let dir = open_build_dir(
        &project,
        &worktrees.join(&below),
        "head-cargo-target",
        fgos_dir,
        machine_private,
        confinement_roots,
    )?;
    let mut res = mount(
        "head-cargo-target",
        format!("head-cargo-target:{}", key_of_head_dir(&basename(&below))),
        &dir,
        "none",
        "read-write",
    );
    res.env = Some(BTreeMap::from([("CARGO_TARGET_DIR".to_string(), dir)]));
    Some(res)
}

/// The Claude config directories of this machine, real-pathed, deduplicated and each holding a real `projects/`
/// directory: the login stores of the resolver input, the account inventory's login stores (`machine_login_stores`
/// over the project's `runner` section, which the launch's resolver input does not carry) and `<home>/.claude`. A
/// store of another agent CLI has no `projects/` and drops out.
fn claude_config_dirs(input: &ResolveInput, project: &str) -> Vec<String> {
    let lookup = |key: &str| std::env::var(key).ok();
    // An unreadable config leaves the inventory out; the input's stores and `<home>/.claude` still count.
    let runner = fgos_config::machine::project_snapshot(Path::new(project), lookup)
        .ok()
        .and_then(|s| s.value.get("runner").cloned())
        .unwrap_or(Value::Null);
    let inventory =
        crate::accounts::login_homes::machine_login_stores(&runner, &input.home_dir, &lookup, None);
    let mut out: Vec<String> = Vec::new();
    for store in input
        .login_stores
        .iter()
        .chain(&inventory)
        .cloned()
        .chain([join(&input.home_dir, ".claude")])
    {
        if !Path::new(&store).is_absolute() {
            continue;
        }
        let Some(real) = real_dir(&store) else {
            continue;
        };
        let projects = join(&real, "projects");
        let is_real_projects = fs::symlink_metadata(&projects)
            .is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink());
        if is_real_projects && !out.contains(&real) {
            out.push(real);
        }
    }
    out
}

/// What a `project-transcripts` grant binds: each transcript directory of this project and of its worktrees
/// (`project_transcript_dirs`, the observe component's one discovery) in every Claude config directory, read-only on
/// its own path, and nothing else of the store; then the drafts directory `.fgos/observe/private/<drafts>`, made
/// through the private store's self-ignoring door and bound read-write. The drafts resource carries
/// `FGOS_TRANSCRIPT_CONFIG_DIRS`: the config directories that yielded a bind, `:`-joined. A project with no
/// transcript yet binds none; a drafts name that is not plain, a symbolic link on a bound path, or a drafts directory
/// inside a root a grant never opens refuses the grant by name.
fn project_transcripts_resources(
    input: &ResolveInput,
    grant: &Grant,
    machine_private: &[String],
    confinement_roots: &[String],
) -> Resolved<Vec<ResolvedResource>> {
    let label = PROJECT_TRANSCRIPTS_RESOURCE;
    if grant.access != "read" {
        return Err(ConfinementResourceError::invalid(format!(
            "{label} access must be strictly \"read\", got \"{}\".",
            grant.access
        )));
    }
    let drafts = grant.drafts.as_deref().unwrap_or("");
    let fgos_dir = input
        .context
        .fgos_dir
        .as_deref()
        .filter(|d| !d.is_empty())
        .ok_or_else(|| {
            ConfinementResourceError::invalid(format!("{label} requires context.fgosDir."))
        })?;
    let project = dirname(&resolve(fgos_dir));
    let mut out = Vec::new();
    let mut yielded: Vec<String> = Vec::new();
    for config_dir in claude_config_dirs(input, &project) {
        let projects = join(&config_dir, "projects");
        let dirs = fgos_observe::sources::claude_transcripts::project_transcript_dirs(
            Path::new(&config_dir),
            Path::new(&project),
        )
        .map_err(|err| io_error(label, &err))?;
        let mut bound = false;
        for dir in dirs {
            let dir = dir.to_string_lossy().into_owned();
            let seen = fs::symlink_metadata(&dir).map_err(|err| io_error(label, &err))?;
            if seen.file_type().is_symlink() || dirname(&dir) != projects {
                return Err(ConfinementResourceError::invalid(format!(
                    "{label}: {dir} is not a real directory directly under {projects}; a grant names real paths only."
                )));
            }
            out.push(mount(
                label,
                format!("{label}:{}", basename(&dir)),
                &dir,
                "none",
                "read",
            ));
            bound = true;
        }
        if bound {
            yielded.push(config_dir);
        }
    }
    let made = fgos_observe::private_detail::ensure_private_dir(Path::new(fgos_dir), drafts)
        .map_err(|err| {
            ConfinementResourceError::invalid(format!(
                "{label}: the drafts directory \"{drafts}\" under {fgos_dir} cannot be made: {err}"
            ))
        })?
        .to_string_lossy()
        .into_owned();
    let drafts_dir = real_or_null(&made).unwrap_or(made);
    if let Some(root) = machine_private
        .iter()
        .chain(confinement_roots)
        .find(|root| is_inside_root(&drafts_dir, root))
    {
        return Err(ConfinementResourceError::invalid(format!(
            "{label}: the drafts directory {drafts_dir} lies inside {root}, which a grant never opens."
        )));
    }
    let mut writable = mount(
        label,
        format!("{label}:drafts"),
        &drafts_dir,
        "none",
        "read-write",
    );
    writable.env = Some(BTreeMap::from([(
        fgos_observe::sources::claude_transcripts::TRANSCRIPT_CONFIG_DIRS_ENV.to_string(),
        yielded.join(":"),
    )]));
    out.push(writable);
    Ok(out)
}

fn grant_of<'a>(grants: &'a [Grant], resource: &str) -> Option<&'a Grant> {
    grants.iter().rev().find(|g| g.resource == resource)
}

/// Resolves a dispatch's grants into host resources (run output, workspace, named workspace paths, the mailbox
/// record, git metadata, private home, credentials, peer sessions), then the machine-private masks, the launch
/// program's bind-backs, and — for a blind launch — the hidden roots and the dispatch's own directory.
pub fn resolve_confinement_resources(input: &ResolveInput) -> Resolved<Vec<ResolvedResource>> {
    if input.dispatch_id.is_empty() {
        return Err(ConfinementResourceError::invalid("dispatchId is required."));
    }
    let context = &input.context;
    let mut resolved: Vec<ResolvedResource> = Vec::new();
    let temp_root = confinement_temp_root_for(
        input.private_home_root.as_deref(),
        input.temp_root.as_deref(),
        &input.default_temp_root,
    );

    // 1. run-output (required for dispatch)
    if let Some(grant) = grant_of(&input.grants, "run-output") {
        let run_dir = context
            .run_dir
            .as_deref()
            .filter(|d| !d.is_empty())
            .ok_or_else(|| {
                ConfinementResourceError::invalid(
                    "run-output resource requires context.runDir to be specified.",
                )
            })?;
        let fgos_dir = context.fgos_dir.as_deref().filter(|d| !d.is_empty()).ok_or_else(|| {
            ConfinementResourceError::invalid("run-output resource requires context.fgosDir so its containment boundary can be verified.")
        })?;
        // The subdirectory that must be writable depends on which adapter runs in the sandbox: herdr-spawn's worker
        // writes a bare `outbox` under the run directory, cli-spawn's worker commits to `worker-output/outbox`.
        let subpath = grant.subpath.as_deref();
        let target = if context.adapter.as_deref() == Some("herdr-spawn") {
            let dir = join(run_dir, "outbox");
            let _ = fs::create_dir_all(&dir);
            dir
        } else if context.assignment_launch_context
            || subpath == Some("worker-output")
            || subpath == Some("worker-output/outbox")
        {
            let dir = join(&join(run_dir, "worker-output"), "outbox");
            let _ = fs::create_dir_all(&dir);
            dir
        } else {
            run_dir.to_string()
        };
        let canonical = canonicalize_and_verify_subpath(&target, fgos_dir, "run-output")?;
        resolved.push(mount(
            "run-output",
            format!("run-output:{}", input.dispatch_id),
            &canonical.host_target,
            "artifact",
            &grant.access,
        ));
    }

    // 2. workspace
    if let Some(grant) = grant_of(&input.grants, "workspace") {
        let declared = root_of(context).ok_or_else(|| {
            ConfinementResourceError::invalid(
                "workspace resource requires context.repoRoot or context.cwd.",
            )
        })?;
        let canonical = canonicalize_and_verify_subpath(declared, &dirname(declared), "workspace")?;
        if canonical.host_target != resolve(declared) {
            return Err(ConfinementResourceError::invalid(format!(
                "workspace root \"{declared}\" resolves through a symlink to \"{}\"; use its canonical path.",
                canonical.host_target
            )));
        }
        resolved.push(mount(
            "workspace",
            format!("workspace:{}", basename(&canonical.host_target)),
            &canonical.host_target,
            "workspace-change",
            &grant.access,
        ));
    }

    // 2b. workspace-paths: named paths of the project root; a granted directory is bound writable on its own, a
    // granted file stays read-only, and nothing else of the root is writable.
    if let Some(grant) = grant_of(&input.grants, "workspace-paths") {
        let root = root_of(context).ok_or_else(|| {
            ConfinementResourceError::invalid(
                "workspace-paths requires context.repoRoot or context.cwd.",
            )
        })?;
        validate_workspace_paths(grant.paths.as_ref(), "workspace-paths grant")
            .map_err(|err| ConfinementResourceError::invalid(err.0))?;
        let mut directories: Vec<(String, String)> = Vec::new();
        for rel in grant
            .paths
            .as_ref()
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let target = join(root, rel);
            let seen =
                lstat_if_present(&target).map_err(|err| io_error("workspace-paths", &err))?;
            let Some(seen) = seen else {
                return Err(ConfinementResourceError::new(
                    "workspace-path-missing",
                    format!(
                        "workspace-paths entry \"{rel}\" does not exist under {root}; create it before the session starts."
                    ),
                ));
            };
            if seen.file_type().is_symlink() {
                return Err(ConfinementResourceError::invalid(format!(
                    "workspace-paths entry \"{rel}\" is a symbolic link; name the real path."
                )));
            }
            let (_, real) = unredirected_path(root, rel, "workspace-paths")?;
            canonicalize_and_verify_subpath(&real, root, "workspace-paths")?;
            // A granted file gets no bind at all: the sandbox reads it live through the read-only project, and only
            // the head's supervisor writes it, so its directory and every sibling stay read-only whatever the host
            // replaces. A granted directory is bound writable.
            if seen.is_dir() {
                directories.push((rel.to_string(), real));
            }
        }
        for (rel, host_target) in directories {
            resolved.push(mount(
                "workspace-paths",
                format!("workspace-paths:{rel}"),
                &host_target,
                "none",
                &grant.access,
            ));
        }
    }

    // 2b'. linked-worktree: one linked worktree of the project, writable, with its `.git` file and `.fgos` bound
    // read-only over it, so the head can never repoint its git or rewrite the project files the host trusts.
    if let Some(grant) = grant_of(&input.grants, LINKED_WORKTREE_RESOURCE) {
        for (kind, host_target, access) in linked_worktree_paths(context, grant.paths.as_ref())? {
            resolved.push(mount(
                LINKED_WORKTREE_RESOURCE,
                format!("{LINKED_WORKTREE_RESOURCE}:{kind}"),
                &host_target,
                "none",
                access,
            ));
        }
    }

    // 2c. mailbox-record: the project's mailbox lock file and the mailbox runtime directory, writable, and nothing
    // else of `.fgos`.
    if let Some(grant) = grant_of(&input.grants, MAILBOX_RECORD_RESOURCE) {
        let fgos_dir = context
            .fgos_dir
            .as_deref()
            .filter(|d| !d.is_empty())
            .ok_or_else(|| {
                ConfinementResourceError::invalid(format!(
                    "{MAILBOX_RECORD_RESOURCE} requires context.fgosDir."
                ))
            })?;
        for (kind, host_target) in mailbox_record_paths(fgos_dir, &input.mailbox_lock_path)? {
            resolved.push(mount(
                MAILBOX_RECORD_RESOURCE,
                format!("{MAILBOX_RECORD_RESOURCE}:{kind}"),
                &host_target,
                "none",
                &grant.access,
            ));
        }
    }

    // 3. workspace-git-metadata
    if let Some(grant) = grant_of(&input.grants, "workspace-git-metadata") {
        let root = root_of(context).ok_or_else(|| {
            ConfinementResourceError::invalid(
                "workspace-git-metadata requires context.repoRoot or context.cwd.",
            )
        })?;
        if let Some(git_dir) = resolve_workspace_git_metadata(root)? {
            resolved.push(mount(
                "workspace-git-metadata",
                format!("workspace-git-metadata:{}", basename(&git_dir)),
                &git_dir,
                "none",
                &grant.access,
            ));
        }
    }

    // 4. private-home
    if let Some(grant) = grant_of(&input.grants, "private-home") {
        let allocated = join(&join(&temp_root, &input.dispatch_id), "home");
        // Validate before any mutation: a hostile dispatch id must never leave an escaped directory behind.
        let canonical = canonicalize_and_verify_subpath(&allocated, &temp_root, "private-home")?;
        let mut home = mount(
            "private-home",
            format!("private-home:{}", input.dispatch_id),
            &canonical.host_target,
            "none",
            &grant.access,
        );
        home.temp_root = Some(canonical.declared_root);
        home.allocation = "temporary";
        resolved.push(home);
    }

    // 5. executor-credentials
    if let Some(grant) = grant_of(&input.grants, "executor-credentials") {
        if grant.access != "read" {
            return Err(ConfinementResourceError::invalid(format!(
                "executor-credentials resource access must be strictly \"read\", got \"{}\".",
                grant.access
            )));
        }
        let credentials = [
            input.credentials_path.as_deref(),
            input.credentials_dir.as_deref(),
        ]
        .into_iter()
        .flatten()
        .find(|p| !p.is_empty())
        .unwrap_or(&input.default_credentials_dir);
        if exists(credentials) {
            let canonical = canonicalize_and_verify_subpath(
                credentials,
                &dirname(credentials),
                "executor-credentials",
            )?;
            resolved.push(mount(
                "executor-credentials",
                format!("executor-credentials:{}", basename(&canonical.host_target)),
                &canonical.host_target,
                "none",
                "read",
            ));
        }
    }

    // 5b. peer-sessions: the host's session sockets and session registry, read-write, after the private home they
    // may land in (a bind over a directory hides every mount made in it before).
    if let Some(grant) = grant_of(&input.grants, PEER_SESSIONS_RESOURCE) {
        if grant.access != "read-write" {
            return Err(ConfinementResourceError::invalid(format!(
                "{PEER_SESSIONS_RESOURCE} access must be strictly \"read-write\", got \"{}\".",
                grant.access
            )));
        }
        let private_home = resolved
            .iter()
            .find(|r| r.resource == "private-home")
            .map(|r| r.execution_target.path.clone());
        resolved.extend(peer_session_resources(
            input,
            private_home.as_deref(),
            "read-write",
        ));
    }

    // 6. machine-private roots: hidden from every dispatch, whatever its hostRead
    let machine_input = MachineRootsInput {
        home_dir: input.home_dir.clone(),
        claude_socket_base: input.claude_socket_base.clone(),
        xdg_runtime_dir: input.xdg_runtime_dir.clone(),
        xdg_config_home: input.xdg_config_home.clone(),
        herdr_socket_path: input.herdr_socket_path.clone(),
        login_stores: input.login_stores.clone(),
        confinement_roots: input.confinement_roots.clone(),
        uid: input.uid,
    };
    let machine_private = resolve_machine_private_roots(&machine_input)?;
    let real_confinement_roots: Vec<String> = input
        .confinement_roots
        .iter()
        .map(|root| real_or_null(root).unwrap_or_else(|| root.clone()))
        .collect();
    for root in &machine_private {
        resolved.push(hidden(root, true, real_confinement_roots.contains(root)));
    }
    let program = launch_program(
        context.launch_command.as_deref(),
        context.launch_path.as_deref(),
    );
    for target in launch_program_bind_backs(program.as_deref(), &machine_private) {
        let mut bound = mount(
            "launch-program",
            format!("launch-program:{target}"),
            &target,
            "none",
            "read",
        );
        bound.host_target = real_or_null(&target);
        resolved.push(bound);
    }
    // After every grant mount, so a writable grant over a parent cannot make the cache writable.
    resolved.extend(toolchain_cache_resources(
        input,
        &machine_private,
        &real_confinement_roots,
    ));
    // A head granted its worktree's build target builds there, not into one of its own; with that target off,
    // unavailable or without a worktree it keeps its own.
    let worktree_target =
        worktree_target_resource(input, &machine_private, &real_confinement_roots);
    if grant_of(&input.grants, BUILD_TARGET_RESOURCE).is_none() || worktree_target.is_none() {
        resolved.extend(head_cargo_target_resource(
            input,
            &machine_private,
            &real_confinement_roots,
        ));
    }
    // After the masks: the transcript directories sit inside a masked login store and are bound back on their own.
    if let Some(grant) = grant_of(&input.grants, PROJECT_TRANSCRIPTS_RESOURCE) {
        resolved.extend(project_transcripts_resources(
            input,
            grant,
            &machine_private,
            &real_confinement_roots,
        )?);
    }

    // 7. hostRead: blind — hide the hidden roots, keep the dispatch's own directory
    if input.blind {
        let run_dir = context
            .run_dir
            .as_deref()
            .filter(|d| !d.is_empty())
            .ok_or_else(|| {
                ConfinementResourceError::invalid("hostRead: blind requires context.runDir.")
            })?;
        let fgos_dir = context.fgos_dir.as_deref().unwrap_or("");
        // The mask is fixed when the worker starts, so the mailbox record is created before it is resolved.
        if let Err(err) = create_blind_roots_when_missing(fgos_dir) {
            return Err(ConfinementResourceError::invalid(format!(
                "hostRead: blind cannot prepare its hidden roots: {err}"
            )));
        }
        let hidden_roots = resolve_blind_hidden_roots(fgos_dir, &temp_root)?;
        let own = canonicalize_and_verify_subpath(
            &own_dispatch_dir(run_dir),
            fgos_dir,
            "own-assignment",
        )?;
        if !exists(&own.host_target) {
            return Err(ConfinementResourceError::invalid(format!(
                "hostRead: blind needs the dispatch's own directory \"{}\" to exist before launch.",
                own.host_target
            )));
        }
        for root in &hidden_roots {
            if !machine_private.iter().any(|mp| is_inside_root(root, mp)) {
                resolved.push(hidden(root, false, false));
            }
        }
        resolved.push(mount(
            "own-assignment",
            format!("own-assignment:{}", basename(&own.host_target)),
            &own.host_target,
            "none",
            "read",
        ));
    }

    // Last, so no hidden-root mask above can cover the writable target.
    resolved.extend(worktree_target);
    if build_target_wanted(input).is_some() || regenerate_host_binary_needed(input) {
        resolved.extend(seat_host_binary_resource(&machine_private));
    }
    resolved.extend(seat_test_inbox_resource(input, &machine_private));

    Ok(resolved)
}

fn regenerate_host_binary_needed(input: &ResolveInput) -> bool {
    let writes = input.context.assignment_launch_context
        && grant_of(&input.grants, "workspace")
            .is_some_and(|g| matches!(g.access.as_str(), "write" | "read-write"));
    writes
        && input
            .context
            .fgos_dir
            .as_deref()
            .filter(|d| !d.is_empty())
            .is_some_and(|d| super::regenerate::regenerate_chain_command(d).is_some())
}

// The launch target the cage replaces is a POSIX `/tmp` path; the confinement backend exists on Unix only.
#[cfg(all(test, unix))]
mod seat_target_tests {
    use super::replaced_tmp_target;

    // No other test proves this: the integration tests cannot set the launch environment without racing each other.
    #[test]
    fn only_an_absolute_launch_target_under_tmp_is_named_as_replaced() {
        assert_eq!(
            replaced_tmp_target(Some("/tmp/stray/target")).as_deref(),
            Some("/tmp/stray/target")
        );
        assert_eq!(replaced_tmp_target(Some("/var/target")), None);
        assert_eq!(replaced_tmp_target(Some("relative/target")), None);
        assert_eq!(replaced_tmp_target(None), None);
    }
}

#[cfg(test)]
mod linked_worktree_tests {
    use super::{linked_worktree_paths, ResolveContext};
    use serde_json::json;
    use std::path::Path;

    fn git(cwd: &Path, args: &[&str]) {
        let status = std::process::Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .current_dir(cwd)
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    }

    // No other test proves this: only the resolver decides which directory a head's worktree grant may open.
    #[test]
    fn only_a_linked_worktree_of_the_project_is_opened_and_its_git_file_and_fgos_stay_read_only() {
        let base = fgos_process::test_support::temp_dir()
            .join(format!("fgos-linked-worktree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let main = base.join("p");
        std::fs::create_dir_all(main.join(".fgos")).unwrap();
        std::fs::write(main.join(".fgos/config.yaml"), "a: 1\n").unwrap();
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["add", "-A"]);
        git(&main, &["commit", "-qm", "one"]);
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "d/plan",
                "../p-worktrees/d-plan",
            ],
        );
        let base = std::fs::canonicalize(&base).unwrap();
        let tree = base.join("p-worktrees/d-plan").display().to_string();
        let context = ResolveContext {
            repo_root: Some(base.join("p").display().to_string()),
            ..Default::default()
        };

        let mounts = linked_worktree_paths(&context, Some(&json!([tree.clone()]))).unwrap();
        let access: Vec<_> = mounts
            .iter()
            .map(|(kind, _, access)| (*kind, *access))
            .collect();
        assert_eq!(
            access,
            [("tree", "read-write"), (".git", "read"), (".fgos", "read")]
        );
        // The main checkout and a directory that is no worktree are never opened.
        for other in [base.join("p"), base.join("p-worktrees")] {
            let other = other.display().to_string();
            assert!(linked_worktree_paths(&context, Some(&json!([other]))).is_err());
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}
