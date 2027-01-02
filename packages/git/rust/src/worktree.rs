//! Worktree administration. One rank-40 hold spans inspection and mutation.
use crate::{
    driver::Policy,
    refs::{admission, byte_path, install_pin, pending, release_pin, Authority},
    wal::{self, Begin, Intent, OperationKind, Outcome, Phase, Tip, Wal},
    *,
};
use fgos_holder_lock::{BorrowedHandle, LockScope};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

/// The one untracked entry a provisioned worktree carries: its link to the main checkout's installation.
const INSTALLATION_LINK: &str = ".fgos/installation";

impl GitDriver {
    /// Whether the repository's configuration names any remote, under any name.
    pub fn has_remote(&self, repo: &RepoHandle) -> Result<bool> {
        Ok(!self.checked(repo, &["remote"], Policy::Inspect)?.is_empty())
    }

    /// Whether the repository's configuration names the remote `name`.
    pub fn has_remote_named(&self, repo: &RepoHandle, name: &str) -> Result<bool> {
        Ok(self
            .checked(repo, &["remote"], Policy::Inspect)?
            .split(|byte| *byte == b'\n')
            .any(|line| line == name.as_bytes()))
    }
}

/// `<worktree>/.fgos/installation` when it is a link to the main checkout's own; anything else there is not.
fn installation_link(main: &Path, worktree: &Path) -> Option<PathBuf> {
    let link = worktree.join(INSTALLATION_LINK);
    let is_link = fs::symlink_metadata(&link).ok()?.file_type().is_symlink();
    let same =
        fs::canonicalize(&link).ok()? == fs::canonicalize(main.join(INSTALLATION_LINK)).ok()?;
    (is_link && same).then_some(link)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeHandle {
    pub path: PathBuf,
    pub git_dir: PathBuf,
    pub branch: Option<String>,
    pub tip: Oid,
    pub creation_identity: String,
}
/// Where a half-made registration is kept, under the common directory.
const SET_ASIDE_REGISTRATIONS: &str = "fgos/git/set-aside-registrations";

/// Whether the registration `admin` is still locked by the `git worktree add` that was making it.
fn initializing(admin: &Path) -> bool {
    fs::read_to_string(admin.join("locked")).is_ok_and(|reason| reason.trim() == "initializing")
}

/// The pid a `git worktree lock` reason names: the number after a `pid`
/// token (`pid 42`, `(pid=42`, `pid:42`). Generic, not tied to any harness.
#[cfg(target_os = "linux")]
fn pid_named_by(reason: &str) -> Option<u32> {
    let lower = reason.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find("pid") {
        let rest = lower[from + at + 3..].trim_start_matches([' ', ':', '=']);
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(pid) = digits.parse() {
            return Some(pid);
        }
        from += at + 3;
    }
    None
}
/// True when the lock reason names a process that was already running when the
/// lock file was written and still is (pid plus start time, never a bare pid:
/// a process started after the lock is a reused pid). Unknown is false, so the
/// registration stays a finding.
#[cfg(target_os = "linux")]
fn lock_names_live_process(lock: &Path) -> bool {
    use fgos_process::facts::{boot_ticks_now, observe, Observed};
    use fgos_process::ProcId;
    let Some(pid) = fs::read_to_string(lock)
        .ok()
        .as_deref()
        .and_then(pid_named_by)
    else {
        return false;
    };
    let Observed::Live { start_time } = observe(ProcId(pid)) else {
        return false;
    };
    let (Ok(started), Some(now_ticks)) = (start_time.parse::<u64>(), boot_ticks_now()) else {
        return false;
    };
    let Some(age) = fs::metadata(lock)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
    else {
        return false;
    };
    // SAFETY: sysconf only reads a limit.
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if hz <= 0 {
        return false;
    }
    let lock_ticks = now_ticks.saturating_sub(age.as_secs() * hz as u64);
    started <= lock_ticks + hz as u64
}
#[cfg(not(target_os = "linux"))]
fn lock_names_live_process(_lock: &Path) -> bool {
    false
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeIssue {
    pub path: PathBuf,
    pub registration: String,
    pub reason: String,
}
#[derive(Debug)]
pub struct WorktreeCreate {
    pub path: PathBuf,
    pub branch: Option<RefName>,
    pub base: Oid,
    pub session_id: Option<String>,
}
/// What reclaiming a refused land candidate did: removed, or kept with a note that names its path, its work not on
/// the destination and the verb that recovers or removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CandidateReclaim {
    Freed,
    Kept(String),
}
/// How one dirty path of a candidate stands against the destination.
enum DirtState {
    OnDestination,
    StagedOnDestination,
    Other,
}
#[derive(Debug)]
pub struct WorktreeDelivery {
    pub expected_tip: Oid,
    pub delivered_to: Oid,
    pub evidence_digest: String,
}
/// What remove does with ignored bytes in the checkout. `Preserve` refuses
/// while any exist; `Discard` deletes them once every other check has passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IgnoredBytes {
    Preserve,
    Discard,
}
/// Ignored bytes a remove discarded: every non-directory entry (a symlink
/// counts as itself, never its target) and the sum of their lstat sizes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DiscardedIgnored {
    pub files: u64,
    pub bytes: u64,
}
impl DiscardedIgnored {
    /// Count `p` and, for a real directory, everything below it, never
    /// following a symlink. A nested repository (any `.git` entry) has its
    /// own history and work, so it refuses instead of being counted.
    fn count(&mut self, p: &Path) -> Result<()> {
        if p.file_name() == Some(std::ffi::OsStr::new(".git")) {
            return Err(failure("worktree-ignored-repository-preserved"));
        }
        let metadata = fs::symlink_metadata(p).map_err(failure)?;
        if metadata.is_dir() {
            for entry in fs::read_dir(p).map_err(failure)? {
                self.count(&entry.map_err(failure)?.path())?;
            }
        } else {
            self.files += 1;
            self.bytes += metadata.len();
        }
        Ok(())
    }
}
/// The one spelling two paths are compared in: `.` and `..` folded away, forward slashes, plain drive prefix.
/// The lexical `..` fold is correct only because admin directories contain no symlinks.
fn spelling(path: &Path) -> String {
    use std::path::Component;
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if out.file_name().is_some() => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    let text = crate::driver::text_path(&out).unwrap_or_default();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text
    }
}
/// Whether a `gitdir` backlink (absolute, or relative to the admin directory) names `<checkout>/.git`.
fn backlink_is(admin: &Path, backlink: &str, checkout: &Path) -> bool {
    spelling(&crate::driver::backlink_target(admin, backlink.trim_end()))
        == spelling(&checkout.join(".git"))
}
/// A path as git is given it and as it is recorded: the driver's plain spelling.
fn text(p: &Path) -> Result<String> {
    crate::driver::text_path(p).map_err(|_| failure("worktree-path-not-utf8"))
}
fn missing(p: &Path) -> Result<bool> {
    match fs::symlink_metadata(p) {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(failure(e)),
    }
}
/// Splits one `ls-files -v -s -z` entry (`S <mode> <oid> <stage>\t<path>`).
fn staged_entry(entry: &[u8]) -> Result<(&[u8], &[u8], &[u8])> {
    let tab = entry
        .iter()
        .position(|b| *b == b'\t')
        .ok_or_else(|| failure("worktree-index-entry-malformed"))?;
    let mut fields = entry[..tab].split(|b| *b == b' ').skip(1);
    match (fields.next(), fields.next()) {
        (Some(mode), Some(oid)) => Ok((mode, oid, &entry[tab + 1..])),
        _ => Err(failure("worktree-index-entry-malformed")),
    }
}
fn canonical_destination(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute()
        || path.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )
        })
    {
        return Err(failure("worktree-path-must-be-absolute"));
    }
    let parent = path
        .parent()
        .ok_or_else(|| failure("worktree-root-refused"))?
        .canonicalize()
        .map_err(failure)?;
    Ok(parent.join(
        path.file_name()
            .ok_or_else(|| failure("worktree-root-refused"))?,
    ))
}
/// Whether a finished chain is still the proof a worktree door reads: a create chain stays while its checkout or
/// its registration exists, because prune proves ownership from it. Anything unreadable counts as in use.
pub(crate) fn worktree_chain_in_use(repo: &RepoHandle, chain: &wal::Chain) -> bool {
    let OperationKind::WorktreeCreate {
        path, registration, ..
    } = &chain.intent().kind
    else {
        return false;
    };
    let exists = |p: &Path| !matches!(missing(p), Ok(true));
    exists(Path::new(path.as_ref()))
        || exists(
            &repo
                .common_dir()
                .join("worktrees")
                .join(registration.as_ref()),
        )
}
fn registration(kind: &OperationKind) -> Result<&str> {
    match kind {
        OperationKind::WorktreeCreate { registration, .. }
        | OperationKind::WorktreeMove { registration, .. }
        | OperationKind::WorktreeRemove { registration, .. } => Ok(registration),
        _ => Err(failure("not-a-worktree-operation")),
    }
}
impl GitDriver {
    /// The one literal ref grammar for base and delivery names: a full `refs/`
    /// name, or a short name tried as a branch, a tag, then a remote-tracking
    /// ref. Returns the name that matched with its direct value; `None` when no
    /// candidate exists.
    pub fn resolve_literal_ref(
        &self,
        repo: &RepoHandle,
        name: &str,
    ) -> Result<Option<(RefName, Oid)>> {
        let names = if name.starts_with("refs/") {
            vec![name.to_owned()]
        } else {
            vec![
                format!("refs/heads/{name}"),
                format!("refs/tags/{name}"),
                format!("refs/remotes/{name}"),
            ]
        };
        for full in names {
            let full = RefName::parse(&full).map_err(failure)?;
            match self.resolve_ref(repo, &full)? {
                RefValue::Direct(oid) => return Ok(Some((full, oid))),
                RefValue::Absent => (),
                RefValue::Symbolic(_) => return Err(failure("worktree-base-not-direct")),
            }
        }
        Ok(None)
    }
    /// Resolve a literal base once; the mutation binds the resulting commit.
    pub fn resolve_worktree_base(&self, repo: &RepoHandle, base: Option<&str>) -> Result<Oid> {
        let base = match base {
            None | Some("HEAD") => {
                return match self.resolve_head(repo)? {
                    HeadFact::Attached { commit, .. } | HeadFact::Detached { commit } => Ok(commit),
                    _ => Err(failure("worktree-base-unborn")),
                }
            }
            Some(base) => base,
        };
        let oid = if let Ok(oid) = Oid::parse(base, repo.object_format()) {
            oid
        } else {
            self.resolve_literal_ref(repo, base)?
                .map(|(_, oid)| oid)
                .ok_or_else(|| failure("worktree-base-not-direct"))?
        };
        let peeled = self.checked(
            repo,
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{}^{{commit}}", oid.as_str()),
            ],
            Policy::Inspect,
        )?;
        Oid::parse(
            std::str::from_utf8(&peeled)
                .map_err(failure)?
                .trim_end_matches('\n'),
            repo.object_format(),
        )
        .map_err(failure)
    }
    fn worktree_scope<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'a>>,
    ) -> Result<LockScope<'a>> {
        crate::refs::adopt_worktree_admin(repo, held)
    }
    fn worktree_call(&self, repo: &RepoHandle, scope: &LockScope<'_>, args: &[&str]) -> Result<()> {
        scope.validate().map_err(failure)?;
        self.preflight(repo)?;
        let admin = scope
            .handle("worktree-admin")
            .ok_or_else(|| failure("worktree-admin-required"))?;
        let out = self.invoke(
            Some(repo),
            repo.trusted_main_root(),
            args,
            Policy::Publication,
            Some(admin),
            true,
            1024 * 1024,
            Duration::from_secs(120),
        )?;
        if out.success {
            Ok(())
        } else {
            Err(out.error("worktree-command-failed"))
        }
    }
    fn worktree_rows(&self, repo: &RepoHandle) -> Result<Vec<WorktreeFact>> {
        let mut rows = vec![];
        let mut cursor = None;
        loop {
            let page = self.list_worktrees(repo, cursor, 4096)?;
            rows.extend(page.entries);
            if page.complete {
                return Ok(rows);
            }
            cursor = page.next_cursor;
        }
    }
    fn exclude_nested(&self, repo: &RepoHandle, path: &Path, rows: &[WorktreeFact]) -> Result<()> {
        for row in rows {
            let registered = byte_path(&row.path)?;
            let registered = if missing(&registered)? {
                registered
            } else {
                registered.canonicalize().map_err(failure)?
            };
            if (registered != repo.trusted_main_root() && path.starts_with(&registered))
                || registered.starts_with(path)
                || path.starts_with(repo.common_dir())
            {
                return Err(failure("worktree-nested-path-refused"));
            }
        }
        Ok(())
    }
    pub(crate) fn worktree_handle(&self, repo: &RepoHandle, path: &Path) -> Result<WorktreeHandle> {
        let target = self.linked_target(repo, path)?;
        self.handle_in(repo, path, &target)
    }
    /// The repository the checkout at `path` resolves to.
    fn linked_target(&self, repo: &RepoHandle, path: &Path) -> Result<RepoHandle> {
        match self.resolve_repo(path, repo.trusted_main_root())? {
            ResolveRepo::Repository(target) => Ok(target),
            _ => Err(recovery("worktree-registration-missing")),
        }
    }
    fn handle_in(
        &self,
        repo: &RepoHandle,
        path: &Path,
        target: &RepoHandle,
    ) -> Result<WorktreeHandle> {
        if target.work_tree.as_deref() != Some(path)
            || target.common_dir() != repo.common_dir()
            || path == repo.trusted_main_root()
        {
            return Err(failure("worktree-identity-refused"));
        }
        let (branch, tip) = match self.resolve_head(target)? {
            HeadFact::Attached { target, commit } => (Some(target.as_str().into()), commit),
            HeadFact::Detached { commit } => (None, commit),
            _ => return Err(failure("worktree-unborn-refused")),
        };
        let creation_identity = format!(
            "{}@{}",
            admin_identity(path)?,
            admin_identity(target.git_dir())?
        );
        Ok(WorktreeHandle {
            creation_identity,
            path: path.into(),
            git_dir: target.git_dir.clone(),
            branch,
            tip,
        })
    }
    fn worktree_clean(&self, repo: &RepoHandle, path: &Path) -> Result<()> {
        self.worktree_clean_with(repo, path, IgnoredBytes::Preserve)
    }
    /// Ignored paths as Git names them: a wholly ignored directory collapsed
    /// to `dir/`, NUL separated.
    fn ignored_entries(&self, target: &RepoHandle) -> Result<Vec<u8>> {
        self.checked(
            target,
            &[
                "ls-files",
                "--others",
                "--directory",
                "--ignored",
                "--exclude-standard",
                "-z",
            ],
            Policy::Inspect,
        )
    }
    /// Whether `file` is a regular file whose bytes and executable bit are
    /// exactly what the index records. Anything else (a link, a submodule, a
    /// filtered or edited file) counts as different.
    fn same_as_index(
        &self,
        target: &RepoHandle,
        file: &Path,
        mode: &[u8],
        oid: &[u8],
    ) -> Result<bool> {
        let metadata = fs::symlink_metadata(file).map_err(failure)?;
        if !metadata.is_file() {
            return Ok(false);
        }
        #[cfg(unix)]
        let executable = {
            use std::os::unix::fs::PermissionsExt;
            metadata.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let executable = mode == b"100755";
        let expected_mode: &[u8] = if executable { b"100755" } else { b"100644" };
        if mode != expected_mode {
            return Ok(false);
        }
        let hashed = self.checked(
            target,
            &["hash-object", "--no-filters", "--", &text(file)?],
            Policy::Inspect,
        )?;
        Ok(hashed.trim_ascii() == oid)
    }
    /// Delivered when the tip is an ancestor of `delivered_to`, or when the tip's tree equals the tree
    /// of a commit reachable from `delivered_to` that the tip does not contain (a land that rewrote the
    /// commit keeps the content; a revert to an older tree of the tip's own history does not count).
    /// The refusal names the tip, its tree and the target it compared against.
    pub fn delivery_by_ancestry_or_content(
        &self,
        repo: &RepoHandle,
        tip: &Oid,
        delivered_to: &Oid,
    ) -> Result<()> {
        if self.ancestry(repo, tip, delivered_to)? {
            return Ok(());
        }
        let tree_of = |commit: &str| -> Result<String> {
            let out = self.checked(
                repo,
                &["rev-parse", "--verify", &format!("{commit}^{{tree}}")],
                Policy::Inspect,
            )?;
            Ok(String::from_utf8_lossy(&out).trim().to_owned())
        };
        let tip_tree = tree_of(tip.as_str())?;
        let reachable = self.checked(
            repo,
            &[
                "log",
                "--format=%H %T",
                delivered_to.as_str(),
                "--not",
                tip.as_str(),
                "--",
            ],
            Policy::Inspect,
        )?;
        let reachable = String::from_utf8_lossy(&reachable);
        let mut compared = 0usize;
        for line in reachable.lines() {
            compared += 1;
            if line.split(' ').nth(1) == Some(tip_tree.as_str()) {
                return Ok(());
            }
        }
        Err(failure(format!(
            "worktree-delivery-unproven: tip {} (tree {tip_tree}) is not an ancestor of {} and its tree matches none of the {compared} commits reachable from it",
            tip.as_str(),
            delivered_to.as_str(),
        )))
    }
    /// Whether the linked checkout at `path` holds a modified or untracked entry that is its own: the link to
    /// the installation of the main checkout `main` is not one. Worktree removal and session finish both ask here.
    pub fn has_uncommitted_work(
        &self,
        target: &RepoHandle,
        path: &Path,
        main: &Path,
    ) -> Result<bool> {
        let linked = installation_link(main, path).is_some();
        let (entries, _) = self.status_read(
            target,
            Untracked::All,
            Submodules::Configured,
            Ignored::Excluded,
            &[],
        )?;
        Ok(entries
            .iter()
            .any(|e| !(linked && e.untracked && e.path == INSTALLATION_LINK.as_bytes())))
    }
    /// `IgnoredBytes::Discard` skips only the ignored-bytes refusal; every
    /// other preservation rule still refuses.
    fn worktree_clean_with(
        &self,
        repo: &RepoHandle,
        path: &Path,
        ignored: IgnoredBytes,
    ) -> Result<()> {
        let target = self.linked_target(repo, path)?;
        self.worktree_clean_in(repo, path, &target, ignored)
    }
    fn worktree_clean_in(
        &self,
        repo: &RepoHandle,
        path: &Path,
        target: &RepoHandle,
        ignored: IgnoredBytes,
    ) -> Result<()> {
        if !missing(&path.join(".fgos"))? {
            let tracked = self.checked(
                target,
                &["ls-files", "-v", "-s", "-z", "--", ".fgos"],
                Policy::Inspect,
            )?;
            if tracked.is_empty() {
                return Err(failure("worktree-worker-state-preserved"));
            }
            for entry in tracked.split(|b| *b == 0).filter(|e| !e.is_empty()) {
                if matches!(entry.first(), Some(b'S' | b's')) {
                    let (mode, oid, rel) = staged_entry(entry)?;
                    let file = path.join(byte_path(rel)?);
                    // Git itself writes a skip-worktree path back when a checkout or
                    // rebase moves HEAD across a commit that changed it. A file that
                    // is exactly what the index records holds nothing worker-made.
                    if !missing(&file)? && !self.same_as_index(target, &file, mode, oid)? {
                        return Err(failure("worktree-worker-state-preserved"));
                    }
                }
            }
        }
        if self.has_uncommitted_work(target, path, repo.trusted_main_root())? {
            return Err(failure("worktree-dirty-preserved"));
        }
        if ignored == IgnoredBytes::Preserve && !self.ignored_entries(target)?.is_empty() {
            return Err(failure("worktree-ignored-bytes-preserved"));
        }
        if !missing(&target.git_dir().join("locked"))? {
            return Err(failure("worktree-user-locked"));
        }
        if !missing(&path.join(".gitmodules"))?
            || self
                .checked(target, &["ls-files", "--stage"], Policy::Inspect)?
                .split(|b| *b == b'\n')
                .any(|line| line.starts_with(b"160000 "))
        {
            return Err(failure("worktree-submodules-preserved"));
        }
        if crate::scoped_commit::native_state_probe(target.git_dir(), &[])?.is_some() {
            return Err(recovery("worktree-state-uncertain"));
        }
        Ok(())
    }
    /// Delete the ignored bytes of a verified linked worktree. Every listed
    /// path must reach `path` only through real directories; a symlink is
    /// removed as itself and never followed. Nothing is deleted unless every
    /// listed path was counted first.
    fn discard_ignored(&self, repo: &RepoHandle, path: &Path) -> Result<DiscardedIgnored> {
        let target = match self.resolve_repo(path, repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => r,
            _ => return Err(recovery("worktree-registration-missing")),
        };
        // The caller verified identity already; this guard keeps the delete
        // itself from ever acting on the main checkout or another repository.
        if path == repo.trusted_main_root()
            || target.work_tree.as_deref() != Some(path)
            || target.common_dir() != repo.common_dir()
            || target.git_dir() == repo.common_dir()
        {
            return Err(failure("worktree-identity-refused"));
        }
        let listed = self.ignored_entries(&target)?;
        let mut rels = listed
            .split(|b| *b == 0)
            .filter(|e| !e.is_empty())
            .map(|entry| byte_path(entry.strip_suffix(b"/").unwrap_or(entry)))
            .collect::<Result<Vec<_>>>()?;
        // Git lists an untracked directory holding only ignored bytes and
        // the ignored paths inside it; a parent sorts before its children.
        rels.sort();
        let mut discarded = DiscardedIgnored::default();
        let mut doomed: Vec<PathBuf> = Vec::new();
        for rel in rels {
            if doomed.iter().any(|kept| path.join(&rel).starts_with(kept)) {
                continue;
            }
            let parts: Vec<_> = rel.components().collect();
            if parts.is_empty()
                || !parts
                    .iter()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
            {
                return Err(failure("worktree-ignored-path-refused"));
            }
            let mut ancestor = path.to_path_buf();
            for part in &parts[..parts.len() - 1] {
                ancestor.push(part);
                if !fs::symlink_metadata(&ancestor).map_err(failure)?.is_dir() {
                    return Err(failure("worktree-ignored-path-refused"));
                }
            }
            let doomed_path = path.join(&rel);
            discarded.count(&doomed_path)?;
            doomed.push(doomed_path);
        }
        for doomed_path in doomed {
            // remove_dir_all removes a symlink inside the tree as itself.
            if fs::symlink_metadata(&doomed_path)
                .map_err(failure)?
                .is_dir()
            {
                fs::remove_dir_all(&doomed_path)
            } else {
                fs::remove_file(&doomed_path)
            }
            .map_err(failure)?;
        }
        Ok(discarded)
    }
    fn worktree_custody(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        path: &Path,
    ) -> Result<()> {
        let lock = crate::refs::custody_lock_path(repo, path)?;
        if let Some(held) = scope.handle("dispatch-cwd") {
            if held.path() == lock {
                scope.validate().map_err(failure)?;
                return Ok(());
            }
        }
        if !missing(&lock)? {
            match fgos_holder_lock::probe(&fgos_holder_lock::Resource::new("dispatch-cwd", lock))
                .map_err(failure)?
            {
                fgos_holder_lock::Probe::Free => (),
                _ => return Err(failure("worktree-custody-held-or-unknown")),
            }
        }
        Ok(())
    }
    fn worktree_not_live(&self, path: &Path) -> Result<()> {
        use fgos_process::facts::{scan, Scan, ScanFilter};
        // One warning line per process, however many operations it performs.
        static WARNED: AtomicBool = AtomicBool::new(false);
        let mut unreadable = Vec::new();
        match scan(&ScanFilter {
            include_self: true,
            ..Default::default()
        }) {
            Scan::Views(rows) => {
                for row in rows {
                    if row.cwd.as_ref().is_some_and(|p| p.starts_with(path)) {
                        return Err(failure("worktree-live-cwd-preserved"));
                    }
                    if !WARNED.load(Ordering::Relaxed)
                        && row.cwd.is_none()
                        && row.unreadable.iter().any(|s| s.starts_with("cwd:"))
                        && cwd_owner_requires_judgment(row.effective_uid, current_euid())
                    {
                        use fgos_process::facts::{observe, Observed};
                        if !matches!(observe(row.pid), Observed::Absent | Observed::Zombie) {
                            let comm = fgos_process::facts::command_name_of(row.pid)
                                .or_else(|| {
                                    row.cmdline.as_ref().and_then(|args| args.first()).cloned()
                                })
                                .unwrap_or_else(|| "unknown".into());
                            unreadable.push(format!("pid={} comm={:?}", row.pid, comm.trim()));
                        }
                    }
                }
            }
            Scan::Unsupported => return Err(recovery("worktree-cwd-unknown")),
        }
        if !unreadable.is_empty() && !WARNED.swap(true, Ordering::Relaxed) {
            eprintln!("warning: worktree-cwd-unreadable {}", unreadable.join(", "));
        }
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn begin_worktree<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        wal: &Wal<F>,
        kind: OperationKind,
        writer: &str,
        id: &str,
        old: Tip,
        next: Tip,
    ) -> Result<wal::Chain> {
        if writer.is_empty() {
            return Err(failure("writer-required"));
        }
        let resource_set = wal::worktree_resources(&kind)?;
        let resource_set = {
            let mut resource_set = resource_set;
            let existing = match &kind {
                OperationKind::WorktreeRemove { path, .. } => Some(path.as_ref()),
                OperationKind::WorktreeMove { source, .. } => Some(source.as_ref()),
                _ => None,
            };
            if let Some(path) = existing {
                if !missing(Path::new(path))? {
                    let custody = crate::refs::custody_lock_path(repo, Path::new(path))?;
                    resource_set.push(format!("worktree:{path}:custody:{}", custody.display()));
                    resource_set.sort();
                }
            }
            resource_set
        };
        admission(wal, id, &resource_set)?;
        let request_digest = wal::canonical_digest(&(&kind, &old, &next, writer))?;
        let binding = wal::canonical_digest(&(wal.repository_identity(), "worktree-admin"))?;
        let intent = Intent {
            kind,
            request_digest,
            repo_identity: wal.repository_identity().into(),
            resource_set,
            authority_binding: binding.clone(),
            writer_identity: writer.into(),
            object_format: repo.object_format(),
            expected: old,
            next,
        };
        let authority = Authority { scope, binding };
        match wal.begin(id, intent, &authority)? {
            Begin::Created(chain) => {
                let candidate = match chain.intent().candidate() {
                    Tip::Oid(s) => Oid::parse(s, repo.object_format()).map_err(failure)?,
                    _ => return Err(failure("worktree-candidate-missing")),
                };
                install_pin(
                    self,
                    repo,
                    scope.handle("worktree-admin").expect("acquired"),
                    id,
                    &candidate,
                )?;
                wal.append(&chain, Phase::Prepared).map_err(failure)
            }
            _ => Err(recovery("worktree-operation-already-exists")),
        }
    }
    fn finish_worktree<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        wal: &Wal<F>,
        chain: &wal::Chain,
        completed: bool,
        details: Vec<String>,
    ) -> Result<()> {
        let admin_root = repo.common_dir().join("worktrees");
        if !missing(&admin_root)? {
            fgos_durable_file::sync_directory(&admin_root).map_err(failure)?;
        }
        let terminal = wal.append(
            chain,
            Phase::Outcome(Outcome::Worktree { completed, details }),
        )?;
        release_pin(
            self,
            repo,
            scope.handle("worktree-admin").expect("acquired"),
            wal,
            &terminal,
        )
    }
    /// A caller supplies a full immutable base; provisioning happens after return.
    pub fn create_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        input: &WorktreeCreate,
        writer: &str,
        id: &str,
    ) -> Result<WorktreeHandle> {
        let scope = self.worktree_scope(repo, held)?;
        // Like commit/sync, cache stamp-validated facts only for this operation.
        // Every child still revalidates topology, config stamps and its borrower.
        let current = self.checkout_repository(repo)?;
        self.create_worktree_locked(&current, &scope, input, writer, id, false)
    }
    /// Detached session allocation owns only its mkdtemp directory on failure.
    #[allow(clippy::too_many_arguments)]
    pub fn create_detached_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        parent: &Path,
        session_id: &str,
        base: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<WorktreeHandle> {
        let scope = self.worktree_scope(repo, held)?;
        let current = self.checkout_repository(repo)?;
        let repo = &current;
        if !wal::valid_id(session_id) {
            return Err(failure("invalid-session-id"));
        }
        let parent = parent.canonicalize().map_err(failure)?;
        let path = create_session_directory(&parent, session_id)?;
        let input = WorktreeCreate {
            path: path.clone(),
            branch: None,
            base: base.clone(),
            session_id: Some(session_id.into()),
        };
        let result = self.create_worktree_locked(repo, &scope, &input, writer, id, true);
        if result.is_err() {
            // Never recursively remove: after Git registration every byte
            // belongs to a potentially interrupted checkout.
            let admin = repo
                .common_dir()
                .join("worktrees")
                .join(path.file_name().expect("session directory name"));
            if missing(&admin).unwrap_or(false) {
                let _ = fs::remove_dir(&path);
            }
        }
        result
    }
    #[allow(clippy::too_many_arguments)]
    fn create_worktree_locked(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        input: &WorktreeCreate,
        writer: &str,
        id: &str,
        owned_empty: bool,
    ) -> Result<WorktreeHandle> {
        if input.session_id.as_ref().is_some_and(|s| !wal::valid_id(s)) {
            return Err(failure("invalid-session-id"));
        }
        let path = canonical_destination(&input.path)?;
        let wal = Wal::open(repo)?;
        if let Some(chain) = existing(&wal, id)? {
            let matches = match &chain.intent().kind {
                OperationKind::WorktreeCreate {
                    path: recorded,
                    branch,
                    session_id,
                    ..
                } => {
                    recorded.as_ref() == text(&path)?
                        && *branch == input.branch.as_ref().map(|r| r.as_str().into())
                        && session_id.as_deref() == input.session_id.as_deref()
                }
                _ => false,
            };
            if !matches
                || chain.intent().writer_identity != writer
                || chain.intent().next != Tip::Oid(input.base.as_str().into())
            {
                return Err(failure("operation-id-conflict"));
            }
            if matches!(
                chain.outcome(),
                Some(Outcome::Worktree {
                    completed: false,
                    ..
                })
            ) {
                release_pin(
                    self,
                    repo,
                    scope.handle("worktree-admin").expect("acquired"),
                    &wal,
                    &chain,
                )?;
                return Err(failure("worktree-operation-not-completed"));
            }
            if !matches!(
                chain.outcome(),
                Some(Outcome::Worktree {
                    completed: true,
                    ..
                })
            ) {
                return Err(pending(
                    recovery("worktree-operation-recovery-required"),
                    id,
                ));
            }
            release_pin(
                self,
                repo,
                scope.handle("worktree-admin").expect("acquired"),
                &wal,
                &chain,
            )?;
            let handle = self.worktree_handle(repo, &path)?;
            if handle.tip != input.base
                || handle.branch.as_deref() != input.branch.as_ref().map(|b| b.as_str())
            {
                return Err(recovery("worktree-create-identity-changed"));
            }
            return Ok(handle);
        }
        // One admin-held Git inventory supplies nesting and branch-use facts.
        // Git worktree add checks branch occupancy again at the actual effect.
        let rows = self.worktree_rows(repo)?;
        self.exclude_nested(repo, &path, &rows)?;
        if !missing(&path)?
            && !(owned_empty && fs::read_dir(&path).map_err(failure)?.next().is_none())
        {
            return Err(failure("worktree-destination-exists"));
        }
        if self.checked(
            repo,
            &["cat-file", "-t", input.base.as_str()],
            Policy::Inspect,
        )? != b"commit\n"
        {
            return Err(failure("worktree-base-not-commit"));
        }
        if let Some(branch) = &input.branch {
            if !branch.as_str().starts_with("refs/heads/") {
                return Err(failure("worktree-branch-invalid"));
            }
            for fact in &rows {
                // Reuse Git's inventory for HEAD facts, but retain reciprocal
                // topology and rebase/bisect branch reservations on disk.
                let target = self.registered_topology(repo, fact)?;
                if crate::refs::branch_in_use(fact, target.as_ref(), branch)? {
                    return Err(failure("branch-in-use"));
                }
            }
            match self.resolve_ref(repo, branch)? {
                RefValue::Absent => (),
                RefValue::Direct(oid) if oid == input.base => (),
                _ => return Err(failure("worktree-branch-tip-stale")),
            }
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| failure("worktree-path-not-utf8"))?
            .to_owned();
        if !missing(&repo.common_dir().join("worktrees").join(&name))? {
            return Err(recovery("worktree-admin-name-in-use"));
        }
        let kind = OperationKind::WorktreeCreate {
            path: text(&path)?.into(),
            registration: name.into(),
            branch: input.branch.as_ref().map(|r| r.as_str().into()),
            session_id: input.session_id.clone().map(String::into_boxed_str),
        };
        let chain = self.begin_worktree(
            repo,
            scope,
            &wal,
            kind,
            writer,
            id,
            Tip::Absent,
            Tip::Oid(input.base.as_str().into()),
        )?;
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: chain.intent().expected.clone(),
                next: chain.intent().next.clone(),
            },
        )?;
        let result = (|| {
            // The checkout writes the same files and modes with several workers, sooner. It is
            // most of what a land candidate costs.
            let mut args = vec!["-c", "checkout.workers=8", "worktree", "add", "--quiet"];
            let branch;
            let mut checkout = input.base.as_str();
            if let Some(reference) = &input.branch {
                branch = reference.as_str().strip_prefix("refs/heads/").unwrap();
                if matches!(self.resolve_ref(repo, reference)?, RefValue::Absent) {
                    args.extend(["-b", branch]);
                } else {
                    checkout = branch;
                }
            } else {
                args.push("--detach");
            }
            let path_text = text(&path)?;
            args.extend(["--", path_text.as_str(), checkout]);
            self.worktree_call(repo, scope, &args)?;
            // The worker index records intentionally absent state files. This
            // makes a stripped checkout clean without teaching cleanup to ignore
            // arbitrary dirty paths. A reappearing .fgos is always preserved.
            let worker_repo = match self.resolve_repo(&path, repo.trusted_main_root())? {
                ResolveRepo::Repository(r) => r,
                _ => return Err(recovery("worktree-registration-missing")),
            };
            let state_paths = self.checked(
                &worker_repo,
                &["ls-files", "-z", "--", ".fgos"],
                Policy::Inspect,
            )?;
            let state_paths = state_paths
                .split(|b| *b == 0)
                .filter(|p| !p.is_empty())
                .map(|p| std::str::from_utf8(p).map_err(failure))
                .collect::<Result<Vec<_>>>()?;
            self.skip_worktree_call(&worker_repo, scope, &state_paths)?;
            self.strip_worktree_state(repo, scope, &path)?;
            let handle = self.worktree_handle(repo, &path)?;
            self.finish_worktree(
                repo,
                scope,
                &wal,
                &attempted,
                true,
                vec!["registered-and-stripped".into()],
            )?;
            Ok(handle)
        })();
        result.map_err(|e| self.reconcile_worktree_error(repo, scope, id, e))
    }
    fn skip_worktree_call(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        paths: &[&str],
    ) -> Result<()> {
        for batch in paths.chunks(64) {
            let mut args = vec!["update-index", "--skip-worktree", "--"];
            args.extend(batch.iter().copied());
            self.worktree_call(repo, scope, &args)?;
        }
        Ok(())
    }
    /// Mark tracked `paths` of the linked checkout `repo` skip-worktree, so a local edit to them stays
    /// invisible to status. With no `held` handles the worktree-admin hold is taken here. Every path must be
    /// tracked; Git refuses an untracked one.
    pub fn mark_skip_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        paths: &[&str],
    ) -> Result<()> {
        if repo.work_tree().is_none() {
            return Err(failure("worktree-identity-refused"));
        }
        let scope = if held.is_empty() {
            self.worktree_scope(repo, held)?
        } else {
            LockScope::seeded(held).map_err(failure)?
        };
        self.skip_worktree_call(repo, &scope, paths)
    }
    fn strip_worktree_state(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        path: &Path,
    ) -> Result<()> {
        // Never follow a worker .fgos symlink into the shared state.
        let worker_state = path.join(".fgos");
        if !missing(&worker_state)? {
            let metadata = fs::symlink_metadata(&worker_state).map_err(failure)?;
            let strip = if metadata.is_dir() && !metadata.file_type().is_symlink() {
                fs::remove_dir_all(&worker_state)
            } else {
                fs::remove_file(&worker_state)
            };
            if let Err(cause) = strip {
                // Only Git may roll back registered effects, without force.
                let _ =
                    self.worktree_call(repo, scope, &["worktree", "remove", "--", &text(path)?]);
                return Err(failure(cause));
            }
        }
        Ok(())
    }
    /// Materialize a registered linked checkout's tracked `.fgos` paths from
    /// the given commit, clearing their skip-worktree bit and restoring them in
    /// index and worktree. The main checkout is refused by name.
    pub fn materialize_committed_state(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        commit: &str,
    ) -> Result<()> {
        let path = repo
            .work_tree()
            .ok_or_else(|| failure("worktree-identity-refused"))?;
        let target = match self.resolve_repo(path, repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => r,
            _ => return Err(recovery("worktree-registration-missing")),
        };
        if path == repo.trusted_main_root()
            || target.work_tree.as_deref() != Some(path)
            || target.common_dir() != repo.common_dir()
            || target.git_dir() == repo.common_dir()
            || target.git_dir() != repo.git_dir()
        {
            return Err(failure("worktree-identity-refused"));
        }
        let scope = if held.is_empty() {
            self.worktree_scope(repo, held)?
        } else {
            let scope = LockScope::seeded(held).map_err(failure)?;
            scope.validate().map_err(failure)?;
            scope
        };
        let h = scope
            .handle("worktree-admin")
            .or_else(|| scope.handle("merge-slot"))
            .or_else(|| scope.handle("main-checkout"))
            .ok_or_else(|| failure("worktree-admin-required"))?;
        let candidate_repo = self.checkout_repository(&target)?;
        let state = self.checkout_call_borrowed(
            &candidate_repo,
            h,
            &["ls-files", "-z", "--", ".fgos"],
            &[],
            false,
        )?;
        if !state.success {
            return Err(state.error("worktree-state-paths-unreadable"));
        }
        if !state.stdout.is_empty() {
            let update = self.checkout_call_borrowed(
                &candidate_repo,
                h,
                &["update-index", "--no-skip-worktree", "-z", "--stdin"],
                &state.stdout,
                false,
            )?;
            if !update.success {
                return Err(update.error("worktree-command-failed"));
            }
            let restore = self.checkout_call_borrowed(
                &candidate_repo,
                h,
                &[
                    "--literal-pathspecs",
                    "restore",
                    "--source",
                    commit,
                    "--staged",
                    "--worktree",
                    "--pathspec-from-file=-",
                    "--pathspec-file-nul",
                ],
                &state.stdout,
                false,
            )?;
            if !restore.success {
                return Err(restore.error("worktree-command-failed"));
            }
        }
        Ok(())
    }
    /// Remove a delivered linked worktree. With `IgnoredBytes::Discard` its
    /// ignored bytes are deleted after every other check passed, and the
    /// result says how many; a replayed id discards nothing again.
    #[allow(clippy::too_many_arguments)]
    pub fn remove_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        path: &Path,
        proof: &WorktreeDelivery,
        writer: &str,
        id: &str,
        ignored: IgnoredBytes,
    ) -> Result<DiscardedIgnored> {
        self.remove_land_candidate(repo, held, path, proof, writer, id, None, ignored)
    }
    /// Discards a linked checkout whose branch is under `branches` (a `refs/heads/<name>/` prefix, for
    /// branches that hold only generated bytes), whatever its state: dirty, holding a commit nobody has,
    /// locked, or with its directory gone. The main checkout, an unregistered path and a checkout on any
    /// other branch (or on none) are refused `worktree-discard-refused`. The branch is left to the caller.
    /// Nothing is journalled: a discard that dies is finished by running it again.
    pub fn discard_generated_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        path: &Path,
        branches: &str,
    ) -> Result<()> {
        let refused = |why: &str| {
            failure(format!(
                "worktree-discard-refused: {}: {why}",
                path.display()
            ))
        };
        if !branches
            .strip_prefix("refs/heads/")
            .is_some_and(|name| name.len() > 1 && name.ends_with('/'))
        {
            return Err(refused("the branch prefix is not refs/heads/<name>/"));
        }
        let scope = self.worktree_scope(repo, held)?;
        let target = canonical_destination(path)?;
        let row = self
            .worktree_rows(repo)?
            .into_iter()
            .find(|row| byte_path(&row.path).is_ok_and(|registered| registered == target))
            .ok_or_else(|| refused("not a registered worktree"))?;
        if target == repo.trusted_main_root() {
            return Err(refused("the main checkout"));
        }
        if !row
            .branch
            .is_some_and(|branch| branch.as_str().starts_with(branches))
        {
            return Err(refused("not on a branch under the prefix"));
        }
        let target = text(&target)?;
        // `--force` twice also removes a locked one.
        self.worktree_call(
            repo,
            &scope,
            &["worktree", "remove", "--force", "--force", "--", &target],
        )
    }
    /// Sets aside what a `git worktree add` killed part way left: a registration still locked `initializing` refuses
    /// every land of the clone, and no other door settles it. It acts only on an unfinished creation of the Git
    /// journal that names this path and registration, whose writer is proven dead, while the lock still says
    /// `initializing`. It deletes nothing: the registration directory is renamed, whole, to
    /// `<common>/fgos/git/set-aside-registrations/<operation id>`, which Git does not read, and the creation is
    /// closed as not completed. The checkout directory is not touched. A chain that cannot be handled is left as it
    /// is and the others are still handled.
    pub fn set_aside_half_made_registrations(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
    ) -> Result<()> {
        let admin_root = repo.common_dir().join("worktrees");
        let aside_root = repo.common_dir().join(SET_ASIDE_REGISTRATIONS);
        // A call that stopped between the rename and the closing left an open chain, which refuses later operations
        // on its branch: that is still work to do.
        let unclosed = || {
            fs::read_dir(&aside_root).is_ok_and(|rows| {
                let Ok(wal) = Wal::open_existing(repo.common_dir(), wal::OsFileSystem) else {
                    return false;
                };
                rows.flatten().any(|row| {
                    wal.inspect(&row.file_name().to_string_lossy())
                        .is_ok_and(|chain| chain.outcome().is_none())
                })
            })
        };
        // Nothing half made, the usual case: take no hold.
        if !fs::read_dir(&admin_root)
            .is_ok_and(|rows| rows.flatten().any(|row| initializing(&row.path())))
            && !unclosed()
        {
            return Ok(());
        }
        let scope = self.worktree_scope(repo, held)?;
        let wal = Wal::open(repo)?;
        for chain in wal.active(wal::WAL_SCAN_BOUND)? {
            // An error skips this chain only; what stays is refused as before.
            let _ = self.set_aside_registration(repo, &scope, &wal, &chain);
        }
        Ok(())
    }
    fn set_aside_registration<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        wal: &Wal<F>,
        chain: &wal::Chain,
    ) -> Result<()> {
        let OperationKind::WorktreeCreate {
            path, registration, ..
        } = &chain.intent().kind
        else {
            return Ok(());
        };
        let id = &chain.last().operation_id;
        if chain.outcome().is_some()
            || wal.operation_live(id)
            || !crate::incidents::writer_proven_dead(
                repo.common_dir(),
                id,
                &chain.intent().writer_identity,
                &|_| false,
            )
        {
            return Ok(());
        }
        let admin = repo.common_dir().join("worktrees").join(&**registration);
        let aside_root = repo.common_dir().join(SET_ASIDE_REGISTRATIONS);
        let aside = aside_root.join(id);
        // Already there: an earlier call stopped before it closed the chain.
        if missing(&aside)? {
            if !initializing(&admin) {
                return Ok(());
            }
            // Refuses an admin directory that is a link or another user's.
            admin_identity(&admin)?;
            // The link may not be written yet; one that names another path is not this creation's.
            match fs::read_to_string(admin.join("gitdir")) {
                Ok(link) if backlink_is(&admin, &link, Path::new(&**path)) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Ok(()),
            }
            scope.validate().map_err(failure)?;
            fs::create_dir_all(&aside_root).map_err(failure)?;
            fs::rename(&admin, &aside).map_err(failure)?;
        }
        fgos_durable_file::sync_directory(&aside_root).map_err(failure)?;
        self.finish_worktree(
            repo,
            scope,
            wal,
            chain,
            false,
            vec![format!(
                "half-made registration of a dead writer set aside at {}",
                aside.display()
            )],
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn remove_land_candidate(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        path: &Path,
        proof: &WorktreeDelivery,
        writer: &str,
        id: &str,
        discarded_land: Option<&str>,
        ignored: IgnoredBytes,
    ) -> Result<DiscardedIgnored> {
        let scope = self.worktree_scope(repo, held)?;
        let path = canonical_destination(path)?;
        let wal = Wal::open(repo)?;
        if let Some(chain) = existing(&wal, id)? {
            let matches = match &chain.intent().kind {
                OperationKind::WorktreeRemove {
                    path: recorded,
                    delivery,
                    ..
                } => {
                    recorded.as_ref() == text(&path)?
                        && delivery.delivered_to == proof.delivered_to.as_str()
                        && delivery.evidence_digest == proof.evidence_digest
                }
                _ => false,
            };
            if !matches
                || chain.intent().writer_identity != writer
                || chain.intent().expected != Tip::Oid(proof.expected_tip.as_str().into())
            {
                return Err(failure("operation-id-conflict"));
            }
            if matches!(
                chain.outcome(),
                Some(Outcome::Worktree {
                    completed: false,
                    ..
                })
            ) {
                release_pin(
                    self,
                    repo,
                    scope.handle("worktree-admin").expect("acquired"),
                    &wal,
                    &chain,
                )?;
                return Err(failure("worktree-operation-not-completed"));
            }
            if !matches!(
                chain.outcome(),
                Some(Outcome::Worktree {
                    completed: true,
                    ..
                })
            ) {
                return Err(pending(
                    recovery("worktree-operation-recovery-required"),
                    id,
                ));
            }
            return release_pin(
                self,
                repo,
                scope.handle("worktree-admin").expect("acquired"),
                &wal,
                &chain,
            )
            .map(|()| DiscardedIgnored::default());
        }
        let path = path.canonicalize().map_err(failure)?;
        if path.parent().is_none() {
            return Err(failure("worktree-root-refused"));
        }
        let handle = self.worktree_handle(repo, &path)?;
        self.worktree_not_live(&path)?;
        self.worktree_custody(repo, &scope, &path)?;
        self.worktree_clean_with(repo, &path, ignored)?;
        let discarded = if let Some(land_id) = discarded_land {
            let land = wal.inspect(land_id)?;
            matches!(&land.intent().kind, OperationKind::Land(p) if p.candidate.worktree == path && p.candidate.candidate == handle.tip.as_str())
                // The caller proved its right to settle this Land (its own writer, or a
                // writer proven dead); the removal chain records the caller.
                && matches!(
                    land.outcome(),
                    Some(Outcome::AbandonedBeforeAttempt | Outcome::Loss { .. })
                )
        } else {
            false
        };
        if proof.evidence_digest.len() != 64
            || !proof.evidence_digest.bytes().all(|b| b.is_ascii_hexdigit())
            || proof.expected_tip != handle.tip
        {
            return Err(failure("worktree-delivery-unproven"));
        }
        self.delivery_by_ancestry_or_content(repo, &handle.tip, &proof.delivered_to)?;
        let reachable = self.checked(
            repo,
            &[
                "for-each-ref",
                "--format=%(refname)",
                &format!("--contains={}", proof.delivered_to.as_str()),
            ],
            Policy::Inspect,
        )?;
        if !discarded
            && !reachable
                .split(|b| *b == b'\n')
                .any(|name| name.starts_with(b"refs/") && !name.starts_with(b"refs/fgos/"))
        {
            return Err(failure("worktree-delivery-unreachable"));
        }
        // Discard only once every proof passed, then judge the checkout again
        // in full so nothing ignored that appeared meanwhile is lost silently.
        let discarded_ignored = match ignored {
            IgnoredBytes::Discard => {
                let counted = self.discard_ignored(repo, &path)?;
                self.worktree_clean(repo, &path)?;
                counted
            }
            IgnoredBytes::Preserve => DiscardedIgnored::default(),
        };
        let registration = text(
            handle
                .git_dir
                .file_name()
                .map(Path::new)
                .ok_or_else(|| failure("worktree-registration-missing"))?,
        )?
        .into();
        let chain = self.begin_worktree(
            repo,
            &scope,
            &wal,
            OperationKind::WorktreeRemove {
                path: text(&path)?.into(),
                registration,
                registration_identity: admin_identity(&handle.git_dir)?.into_boxed_str(),
                delivery: Box::new(wal::WorktreeDeliveryBinding {
                    delivered_to: proof.delivered_to.as_str().into(),
                    evidence_digest: proof.evidence_digest.clone(),
                }),
            },
            writer,
            id,
            Tip::Oid(handle.tip.as_str().into()),
            Tip::Absent,
        )?;
        self.worktree_custody(repo, &scope, &path)?;
        self.worktree_not_live(&path)?;
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: chain.intent().expected.clone(),
                next: Tip::Absent,
            },
        )?;
        self.worktree_custody(repo, &scope, &path)?;
        self.worktree_not_live(&path)?;
        // Git refuses a checkout holding an untracked entry, so the link goes first; only the link is removed.
        if let Some(link) = installation_link(repo.trusted_main_root(), &path) {
            fs::remove_file(link).map_err(failure)?;
        }
        self.worktree_call(repo, &scope, &["worktree", "remove", "--", &text(&path)?])
            .map_err(|e| self.reconcile_worktree_error(repo, &scope, id, e))?;
        if !missing(&path)? || !missing(&handle.git_dir)? {
            return Err(pending(recovery("worktree-remove-incomplete"), id));
        }
        self.finish_worktree(
            repo,
            &scope,
            &wal,
            &attempted,
            true,
            vec![proof.evidence_digest.clone()],
        )?;
        Ok(discarded_ignored)
    }
    /// Decides from its real state what a land candidate whose release was refused (`worktree-dirty-preserved`,
    /// `worktree-delivery-unproven` or `resource-recovery-required`) is. A candidate whose tip is on the destination
    /// (by ancestry or by content) and whose dirt, if any, is exactly what the destination holds is removed through
    /// the one removal door, the same one `fgos worktree remove --delivered-to` uses. Anything else is kept and
    /// named with its path, its commits not on the destination, its dirty files and the verb that recovers or
    /// removes it. Nothing is deleted that the destination does not already hold.
    pub(crate) fn reclaim_refused_land_candidate(
        &self,
        repo: &RepoHandle,
        writer: &str,
        id: &str,
        cause: &str,
    ) -> Result<CandidateReclaim> {
        let (path, destination, identity) = {
            let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
            let chain = wal.inspect(id)?;
            let OperationKind::Land(land) = &chain.intent().kind else {
                return Err(failure("not-land-operation"));
            };
            (
                land.candidate.worktree.clone(),
                land.request.destination.clone(),
                wal.repository_identity().to_owned(),
            )
        };
        let named = path.display().to_string();
        let inspect = format!("inspect it with `git -C {named} status`");
        let Ok(path) = path.canonicalize() else {
            return Ok(CandidateReclaim::Kept(format!(
                "{cause}; candidate {named} cannot be resolved on disk; {inspect}"
            )));
        };
        let handle = self.worktree_handle(repo, &path)?;
        let Some((dest_ref, dest_oid)) = self.resolve_literal_ref(repo, &destination)? else {
            return Ok(CandidateReclaim::Kept(format!(
                "{cause}; candidate {named} cannot be judged: destination {destination} cannot be read; {inspect}"
            )));
        };
        let target = match self.resolve_repo(&path, repo.trusted_main_root())? {
            ResolveRepo::Repository(r) => r,
            _ => return Err(recovery("worktree-registration-missing")),
        };
        let delivered = self
            .delivery_by_ancestry_or_content(repo, &handle.tip, &dest_oid)
            .is_ok();
        let dirt = self
            .status(
                &target,
                Untracked::All,
                Submodules::Configured,
                Ignored::Excluded,
                None,
                4096,
            )?
            .entries;
        let mut on_destination = Vec::new();
        let mut staged = Vec::new();
        let mut other_dirt = Vec::new();
        for entry in &dirt {
            let label = String::from_utf8_lossy(&entry.path).into_owned();
            match self.dirt_against_destination(repo, &path, &dest_oid, &handle.tip, entry)? {
                DirtState::OnDestination => on_destination.push(entry),
                DirtState::StagedOnDestination => staged.push(label),
                DirtState::Other => other_dirt.push(label),
            }
        }
        let verbs = format!(
            "{inspect}; once its work is on {dest}, remove it with `fgos worktree remove {named} --delivered-to {dest} --discard-ignored`",
            dest = dest_ref.as_str(),
        );
        if !delivered || !other_dirt.is_empty() || !staged.is_empty() {
            let mut held = Vec::new();
            if !delivered {
                let unmerged = self.checked(
                    repo,
                    &[
                        "log",
                        "--format=%h %s",
                        "-n",
                        "5",
                        handle.tip.as_str(),
                        "--not",
                        dest_oid.as_str(),
                        "--",
                    ],
                    Policy::Inspect,
                )?;
                let unmerged: Vec<String> = String::from_utf8_lossy(&unmerged)
                    .lines()
                    .map(str::to_owned)
                    .collect();
                held.push(format!(
                    "tip {} is not on {} (unmerged commits: {})",
                    handle.tip.as_str(),
                    dest_ref.as_str(),
                    if unmerged.is_empty() {
                        "none listed".to_owned()
                    } else {
                        unmerged.join("; ")
                    }
                ));
            }
            let listed =
                |files: &[String]| files.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
            if !other_dirt.is_empty() {
                held.push(format!(
                    "{} dirty file(s) the destination does not hold: {}",
                    other_dirt.len(),
                    listed(&other_dirt)
                ));
            }
            if !staged.is_empty() {
                held.push(format!(
                    "{} staged file(s) equal to the destination but still staged (unstage with `git -C {named} restore --staged -- <file>`): {}",
                    staged.len(),
                    listed(&staged)
                ));
            }
            return Ok(CandidateReclaim::Kept(format!(
                "{cause}; candidate {named} holds work not on {}: {}; {verbs}",
                dest_ref.as_str(),
                held.join("; ")
            )));
        }
        // The removal runs under the destination's merge slot, as a land's own release does; a slot another
        // holder has keeps the candidate for a later pass.
        let slot = match self.acquire_merge_slot(repo, &dest_ref, 0) {
            Ok(slot) => slot,
            Err(e) => {
                return Ok(CandidateReclaim::Kept(format!(
                    "{cause}; candidate {named} is delivered to {} but the merge slot is not free ({}); {verbs}",
                    dest_ref.as_str(),
                    e.cause
                )))
            }
        };
        // No file is rewritten before the checkout is proven idle: liveness and custody first, then the
        // settling, all under the worktree-admin scope (dropped before the removal door takes its own).
        {
            let scope = self.worktree_scope(repo, slot.lend()?)?;
            let idle = self
                .worktree_not_live(&path)
                .and_then(|()| self.worktree_custody(repo, &scope, &path));
            if let Err(e) = idle {
                return Ok(CandidateReclaim::Kept(format!(
                    "{cause}; candidate {named} is delivered to {} but is in use ({}); {verbs}",
                    dest_ref.as_str(),
                    e.cause
                )));
            }
            for entry in on_destination {
                self.settle_dirt_to_tip(&path, &handle.tip, &target, entry)?;
            }
        }
        let proof = WorktreeDelivery {
            expected_tip: handle.tip.clone(),
            delivered_to: dest_oid.clone(),
            evidence_digest: wal::canonical_digest(&(
                identity.as_str(),
                id,
                "land-candidate-delivered",
                dest_oid.as_str(),
                writer,
            ))?,
        };
        // The id carries the destination's oid as the evidence digest does, so a retry after the destination
        // moved opens a new removal instead of conflicting with an interrupted one.
        let removal_id = format!(
            "lr-{}",
            wal::canonical_digest(&("land-cleanup", id, "delivered", dest_oid.as_str(), writer))?
        );
        let removed = self.remove_land_candidate(
            repo,
            slot.lend()?,
            &path,
            &proof,
            writer,
            &removal_id,
            None,
            IgnoredBytes::Discard,
        );
        match removed {
            Ok(_) => Ok(CandidateReclaim::Freed),
            Err(e) if e.cause.contains("resource-recovery-required") => {
                Ok(CandidateReclaim::Kept(format!(
                    "{cause}; candidate {named} is delivered to {} but operation {} on it is unsettled; run `fgos git recover`, then {verbs}",
                    dest_ref.as_str(),
                    e.operation_id.as_deref().unwrap_or("(unnamed)"),
                )))
            }
            Err(e) => Ok(CandidateReclaim::Kept(format!(
                "{cause}; candidate {named} is delivered to {} but its removal was refused ({}); {verbs}",
                dest_ref.as_str(),
                e.cause
            ))),
        }
    }
    /// Judges one dirty path of a candidate against what the destination holds at that path (a deleted file
    /// against a path the destination lacks counts as held). A change the destination holds in content and mode
    /// is `OnDestination`; one that is staged and otherwise equal is `StagedOnDestination` (unstaging is not
    /// this door's to do); a conflict, a non-plain file, a differing executable bit or anything else is `Other`.
    fn dirt_against_destination(
        &self,
        repo: &RepoHandle,
        root: &Path,
        dest: &Oid,
        tip: &Oid,
        entry: &StatusEntry,
    ) -> Result<DirtState> {
        if entry.unmerged {
            return Ok(DirtState::Other);
        }
        let staged = !entry.untracked && entry.index != b'.';
        let name = String::from_utf8_lossy(&entry.path).into_owned();
        let file = root.join(byte_path(&entry.path)?);
        // The mode and blob oid a commit holds at the path, if any.
        let entry_at = |commit: &Oid| -> Option<(String, String)> {
            let listed = self
                .checked(
                    repo,
                    &["ls-tree", commit.as_str(), "--", &name],
                    Policy::Inspect,
                )
                .ok()?;
            let line = String::from_utf8_lossy(&listed).into_owned();
            let (mode, rest) = line.split_once(' ')?;
            let (_, rest) = rest.split_once(' ')?;
            let (oid, _) = rest.split_once('\t')?;
            Some((mode.to_owned(), oid.to_owned()))
        };
        let at_destination = entry_at(dest);
        let equal = if missing(&file)? {
            // A tracked file the candidate deleted is delivered only when the destination lacks it too.
            !staged && at_destination.is_none() && entry_at(tip).is_some()
        } else if !fs::symlink_metadata(&file).map_err(failure)?.is_file() {
            false
        } else if let Some((mode, oid)) = at_destination {
            let hashed = self.checked(
                repo,
                &["hash-object", "--no-filters", "--", &text(&file)?],
                Policy::Inspect,
            )?;
            // A change of the executable bit is a change the destination must hold in mode too.
            #[cfg(unix)]
            let mode_held = {
                use std::os::unix::fs::PermissionsExt;
                let executable =
                    fs::metadata(&file).map_err(failure)?.permissions().mode() & 0o111 != 0;
                executable == (mode == "100755")
            };
            #[cfg(not(unix))]
            let mode_held = {
                let _ = mode;
                true
            };
            oid == String::from_utf8_lossy(&hashed).trim() && mode_held
        } else {
            false
        };
        Ok(match (equal, staged) {
            (true, false) => DirtState::OnDestination,
            (true, true) => DirtState::StagedOnDestination,
            (false, _) => DirtState::Other,
        })
    }
    /// Puts one dirty path proven equal to the destination back to the candidate tip's content (an untracked
    /// file is removed), so the checkout is clean for the removal door.
    fn settle_dirt_to_tip(
        &self,
        root: &Path,
        tip: &Oid,
        target: &RepoHandle,
        entry: &StatusEntry,
    ) -> Result<()> {
        let file = root.join(byte_path(&entry.path)?);
        if entry.untracked {
            return fs::remove_file(&file).map_err(failure);
        }
        let name = String::from_utf8_lossy(&entry.path).into_owned();
        let blob = self.checked(
            target,
            &["cat-file", "blob", &format!("{}:{name}", tip.as_str())],
            Policy::Inspect,
        )?;
        #[cfg(unix)]
        let listed = self.checked(
            target,
            &["ls-tree", tip.as_str(), "--", &name],
            Policy::Inspect,
        )?;
        fs::write(&file, blob).map_err(failure)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let bits = if listed.starts_with(b"100755") {
                0o755
            } else {
                0o644
            };
            fs::set_permissions(&file, fs::Permissions::from_mode(bits)).map_err(failure)?;
        }
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn relocate_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        source: &Path,
        destination: &Path,
        expected: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<WorktreeHandle> {
        let scope = self.worktree_scope(repo, held)?;
        let source = canonical_destination(source)?;
        let destination = canonical_destination(destination)?;
        let wal = Wal::open(repo)?;
        if let Some(chain) = existing(&wal, id)? {
            let matches = match &chain.intent().kind {
                OperationKind::WorktreeMove {
                    source: recorded,
                    destination: recorded_destination,
                    ..
                } => {
                    recorded.as_ref() == text(&source)?
                        && recorded_destination.as_ref() == text(&destination)?
                }
                _ => false,
            };
            if !matches
                || chain.intent().writer_identity != writer
                || chain.intent().expected != Tip::Oid(expected.as_str().into())
            {
                return Err(failure("operation-id-conflict"));
            }
            if matches!(
                chain.outcome(),
                Some(Outcome::Worktree {
                    completed: false,
                    ..
                })
            ) {
                release_pin(
                    self,
                    repo,
                    scope.handle("worktree-admin").expect("acquired"),
                    &wal,
                    &chain,
                )?;
                return Err(failure("worktree-operation-not-completed"));
            }
            if !matches!(
                chain.outcome(),
                Some(Outcome::Worktree {
                    completed: true,
                    ..
                })
            ) {
                return Err(pending(
                    recovery("worktree-operation-recovery-required"),
                    id,
                ));
            }
            release_pin(
                self,
                repo,
                scope.handle("worktree-admin").expect("acquired"),
                &wal,
                &chain,
            )?;
            return self.worktree_handle(repo, &destination);
        }
        let source = source.canonicalize().map_err(failure)?;
        self.exclude_nested(repo, &destination, &self.worktree_rows(repo)?)?;
        if !missing(&destination)? {
            return Err(failure("worktree-destination-exists"));
        }
        let handle = self.worktree_handle(repo, &source)?;
        self.worktree_not_live(&source)?;
        self.worktree_custody(repo, &scope, &source)?;
        self.worktree_clean(repo, &source)?;
        if &handle.tip != expected {
            return Err(failure("worktree-tip-stale"));
        }
        let registration = handle
            .git_dir
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| failure("worktree-registration-missing"))?
            .into();
        let tip = Tip::Oid(expected.as_str().into());
        let chain = self.begin_worktree(
            repo,
            &scope,
            &wal,
            OperationKind::WorktreeMove {
                source: text(&source)?.into(),
                destination: text(&destination)?.into(),
                registration,
                registration_identity: admin_identity(&handle.git_dir)?.into_boxed_str(),
            },
            writer,
            id,
            tip.clone(),
            tip.clone(),
        )?;
        self.worktree_custody(repo, &scope, &source)?;
        self.worktree_not_live(&source)?;
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: tip.clone(),
                next: tip,
            },
        )?;
        self.worktree_custody(repo, &scope, &source)?;
        self.worktree_not_live(&source)?;
        self.worktree_call(
            repo,
            &scope,
            &[
                "worktree",
                "move",
                "--",
                &text(&source)?,
                &text(&destination)?,
            ],
        )
        .map_err(|e| self.reconcile_worktree_error(repo, &scope, id, e))?;
        let handle = self
            .worktree_handle(repo, &destination)
            .map_err(|e| pending(e, id))?;
        self.finish_worktree(
            repo,
            &scope,
            &wal,
            &attempted,
            true,
            vec!["relocated".into()],
        )?;
        Ok(handle)
    }
    /// Includes raw admin directories omitted by worktree list after a partial prune.
    pub fn inspect_worktree_orphans(&self, repo: &RepoHandle) -> Result<Vec<WorktreeIssue>> {
        self.inspect_worktrees(repo, 1)
    }
    /// `inspect_worktree_orphans` checking up to `at_once` registrations at a time; the issues keep the
    /// directory's order.
    pub(crate) fn inspect_worktrees(
        &self,
        repo: &RepoHandle,
        at_once: usize,
    ) -> Result<Vec<WorktreeIssue>> {
        let directory = repo.common_dir().join("worktrees");
        if missing(&directory)? {
            return Ok(vec![]);
        }
        admin_identity(&directory)?;
        let entries = fs::read_dir(&directory)
            .map_err(failure)?
            .collect::<std::io::Result<Vec<_>>>()
            .map_err(failure)?;
        let next = std::sync::atomic::AtomicUsize::new(0);
        let check = || {
            let mut checked = Vec::new();
            loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(entry) = entries.get(n) else {
                    return checked;
                };
                checked.push((n, self.registration_issue(repo, entry)));
            }
        };
        let mut checked = std::thread::scope(|scope| {
            let others: Vec<_> = (1..at_once.min(entries.len()))
                .map(|_| scope.spawn(check))
                .collect();
            let mut checked = check();
            for other in others {
                checked.extend(
                    other
                        .join()
                        .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                );
            }
            checked
        });
        checked.sort_by_key(|(n, _)| *n);
        checked
            .into_iter()
            .filter_map(|(_, issue)| issue.transpose())
            .collect()
    }
    /// What is wrong with one worktree registration, if anything.
    fn registration_issue(
        &self,
        repo: &RepoHandle,
        entry: &fs::DirEntry,
    ) -> Result<Option<WorktreeIssue>> {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.file_type().map_err(failure)?.is_dir() {
            return Ok(Some(WorktreeIssue {
                path: entry.path(),
                registration: name,
                reason: "partial-admin-entry".into(),
            }));
        }
        let admin = entry.path();
        let backlink = fs::read_to_string(admin.join("gitdir"));
        let path = backlink
            .as_ref()
            .ok()
            .map(|s| {
                crate::driver::backlink_target(&admin, s.trim_end_matches('\n'))
                    .parent()
                    .unwrap_or(Path::new("/"))
                    .to_owned()
            })
            .unwrap_or_default();
        let reason = if backlink.is_err() {
            Some("partial-admin-entry")
        } else if missing(&path)? {
            Some("missing-worktree-preserved")
        } else if !missing(&admin.join("locked"))? {
            Some(if lock_names_live_process(&admin.join("locked")) {
                "locked-by-live-process"
            } else {
                "locked-registration"
            })
        } else {
            // The repository is resolved once and shared by both checks.
            let resolved = self.linked_target(repo, &path).and_then(|target| {
                self.handle_in(repo, &path, &target)?;
                Ok(target)
            });
            match resolved {
                Err(_) => Some("registration-backlink-mismatch"),
                Ok(target) => self
                    .worktree_clean_in(repo, &path, &target, IgnoredBytes::Preserve)
                    .is_err()
                    .then_some("dirty-or-stale-checkout-preserved"),
            }
        };
        Ok(reason.map(|reason| WorktreeIssue {
            path,
            registration: name,
            reason: reason.into(),
        }))
    }
    /// Inspect an absent checkout's registration and require a successful owned
    /// create record. Record the exact removal before touching admin evidence.
    pub fn prune_missing_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        path: &Path,
        writer: &str,
        id: &str,
    ) -> Result<()> {
        let scope = self.worktree_scope(repo, held)?;
        let path = canonical_destination(path)?;
        if !missing(&path)? {
            return Err(failure("worktree-prune-path-present"));
        }
        let wal = Wal::open(repo)?;
        if existing(&wal, id)?.is_some() {
            return self.repair_worktree_locked(repo, &scope, id);
        }
        let issues = self.inspect_worktree_orphans(repo)?;
        let issue = issues
            .iter()
            .find(|issue| {
                issue.reason == "missing-worktree-preserved"
                    && spelling(&issue.path) == spelling(&path)
            })
            .ok_or_else(|| failure("worktree-prune-registration-unproven"))?;
        let admin = repo
            .common_dir()
            .join("worktrees")
            .join(&issue.registration);
        let identity = admin_identity(&admin)?;
        if !missing(&admin.join("locked"))? {
            return Err(failure("worktree-user-locked"));
        }
        let common = fs::read_to_string(admin.join("commondir")).map_err(failure)?;
        if admin
            .join(common.trim_end())
            .canonicalize()
            .map_err(failure)?
            != repo.common_dir()
        {
            return Err(recovery("worktree-admin-backlink-changed"));
        }
        let scan = wal.scan(crate::wal::WAL_SCAN_BOUND)?;
        if !scan.complete || scan.entries.iter().any(|entry| entry.error.is_some()) {
            return Err(recovery("git-wal-unreadable"));
        }
        let mut owned = None;
        for entry in scan.entries {
            let Some(chain) = existing(&wal, &entry.operation_id)? else {
                continue;
            };
            if matches!(&chain.intent().kind, OperationKind::WorktreeCreate {
                path: created, registration, ..
            } if created.as_ref() == text(&path)? && registration.as_ref() == issue.registration)
                && matches!(
                    chain.outcome(),
                    Some(Outcome::Worktree {
                        completed: true,
                        ..
                    })
                )
            {
                owned = Some(entry.operation_id);
                break;
            }
        }
        let owned = owned.ok_or_else(|| failure("worktree-prune-ownership-unproven"))?;
        // Resolve the registered admin HEAD, never a vanished worker gitfile.
        let head = fs::read_to_string(admin.join("HEAD")).map_err(failure)?;
        let tip = if let Some(name) = head.trim_end().strip_prefix("ref: ") {
            match self.resolve_ref(repo, &RefName::parse(name).map_err(failure)?)? {
                RefValue::Direct(tip) => tip,
                _ => return Err(failure("worktree-prune-tip-unproven")),
            }
        } else {
            Oid::parse(head.trim_end(), repo.object_format()).map_err(failure)?
        };
        // A vanished detached checkout can still be the only root of valuable
        // history. Preserve its registration unless a non-operation ref owns it.
        let reachable = self.checked(
            repo,
            &[
                "for-each-ref",
                "--format=%(refname)",
                &format!("--contains={}", tip.as_str()),
            ],
            Policy::Inspect,
        )?;
        if !reachable
            .split(|b| *b == b'\n')
            .any(|name| name.starts_with(b"refs/") && !name.starts_with(b"refs/fgos/"))
        {
            return Err(failure(
                "worktree-prune-tip-unreachable: registration preserved",
            ));
        }
        let evidence = wal::canonical_digest(&(owned, text(&path)?, &identity))?;
        let chain = self.begin_worktree(
            repo,
            &scope,
            &wal,
            OperationKind::WorktreeRemove {
                path: text(&path)?.into(),
                registration: issue.registration.clone().into(),
                registration_identity: identity.clone().into(),
                delivery: Box::new(wal::WorktreeDeliveryBinding {
                    delivered_to: tip.as_str().into(),
                    evidence_digest: evidence.clone(),
                }),
            },
            writer,
            id,
            Tip::Oid(tip.as_str().into()),
            Tip::Absent,
        )?;
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: chain.intent().expected.clone(),
                next: Tip::Absent,
            },
        )?;
        self.prune_owned_registration(repo, &scope, &admin, &text(&path)?, &identity)
            .map_err(|error| pending(error, id))?;
        self.finish_worktree(
            repo,
            &scope,
            &wal,
            &attempted,
            true,
            vec![format!(
                "missing checkout; owned create evidence: {evidence}"
            )],
        )
    }
    /// Prune is operation-specific; Git's global prune could destroy unrelated evidence.
    pub fn prune_worktree(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        id: &str,
    ) -> Result<()> {
        if held.iter().any(|h| h.as_ref().name() == "dispatch-cwd") {
            return Err(failure("worktree-prune-custody-not-allowed"));
        }
        let wal = Wal::open(repo)?;
        if !matches!(
            wal.inspect(id)?.intent().kind,
            OperationKind::WorktreeRemove { .. }
        ) {
            return Err(failure("worktree-prune-remove-evidence-required"));
        }
        self.repair_worktree_registration(repo, held, id)
    }
    fn prune_owned_registration(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        admin: &Path,
        removed_path: &str,
        identity: &str,
    ) -> Result<()> {
        if !admin_recorded_as(repo, admin, identity)? {
            return Err(recovery("worktree-admin-identity-changed"));
        }
        match fs::read_to_string(admin.join("gitdir")) {
            Ok(backlink) if backlink_is(admin, &backlink, Path::new(removed_path)) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            _ => return Err(recovery("worktree-admin-backlink-changed")),
        }
        // Validate the entire remainder before removing a single file. Unknown
        // files, symlinks, subdirectories and native locks are preserved.
        let mut files = vec![];
        let mut directories = vec![];
        for entry in fs::read_dir(admin).map_err(failure)? {
            let entry = entry.map_err(failure)?;
            let name = entry.file_name();
            let kind = entry.file_type().map_err(failure)?;
            if kind.is_file()
                && [
                    "gitdir",
                    "commondir",
                    "HEAD",
                    "index",
                    "ORIG_HEAD",
                    "COMMIT_EDITMSG",
                ]
                .iter()
                .any(|s| name == *s)
            {
                files.push(entry.path());
            } else if kind.is_dir() && (name == "logs" || name == "refs") {
                for child in fs::read_dir(entry.path()).map_err(failure)? {
                    let child = child.map_err(failure)?;
                    if name != "logs"
                        || child.file_name() != "HEAD"
                        || !child.file_type().map_err(failure)?.is_file()
                    {
                        return Err(recovery("worktree-admin-residue-uncertain"));
                    }
                    files.push(child.path());
                }
                directories.push(entry.path());
            } else {
                return Err(recovery("worktree-admin-residue-uncertain"));
            }
        }
        scope.validate().map_err(failure)?;
        if !admin_recorded_as(repo, admin, identity)? || !missing(Path::new(removed_path))? {
            return Err(recovery("worktree-admin-identity-changed"));
        }
        for file in files {
            fs::remove_file(file).map_err(failure)?;
        }
        for directory in directories {
            fs::remove_dir(directory).map_err(failure)?;
        }
        fs::remove_dir(admin).map_err(failure)?;
        fgos_durable_file::sync_directory(admin.parent().expect("admin parent")).map_err(failure)
    }
    fn reconcile_worktree_error(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        id: &str,
        mut error: OperationError,
    ) -> OperationError {
        if self.repair_worktree_locked(repo, scope, id).is_ok() {
            error.operation_id = Some(id.into());
            error
        } else {
            pending(error, id)
        }
    }
    fn unchanged_registration(
        &self,
        repo: &RepoHandle,
        path: &Path,
        admin: &Path,
        identity: &str,
        chain: &wal::Chain,
    ) -> Result<bool> {
        if missing(path)? || missing(admin)? {
            return Ok(false);
        }
        if !admin_recorded_as(repo, admin, identity)? {
            return Err(recovery("worktree-admin-identity-changed"));
        }
        let handle = self.worktree_handle(repo, path)?;
        Ok(handle.git_dir == admin
            && Tip::Oid(handle.tip.as_str().into()) == chain.intent().expected
            && backlink_is(
                admin,
                &fs::read_to_string(admin.join("gitdir")).map_err(failure)?,
                path,
            ))
    }
    /// Reconciliation never repeats a TargetAttempt's move/destroy/create.
    pub fn repair_worktree_registration(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        id: &str,
    ) -> Result<()> {
        if held.iter().any(|h| h.as_ref().name() == "dispatch-cwd") {
            return Err(failure("worktree-repair-custody-not-allowed"));
        }
        let mut scope = self.worktree_scope(repo, held)?;
        crate::recovery::leaf(&mut scope, repo)?;
        self.repair_worktree_locked(repo, &scope, id)
    }
    fn repair_worktree_locked(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        id: &str,
    ) -> Result<()> {
        let wal = Wal::open(repo)?;
        let chain = wal.inspect(id)?;
        let kind = &chain.intent().kind;
        wal::worktree_resources(kind)?;
        if chain.outcome().is_some() {
            return release_pin(
                self,
                repo,
                scope.handle("worktree-admin").expect("acquired"),
                &wal,
                &chain,
            );
        }
        if !chain
            .records()
            .iter()
            .any(|r| matches!(r.phase, Phase::TargetAttempt { .. }))
        {
            let terminal = wal.append(&chain, Phase::Outcome(Outcome::AbandonedBeforeAttempt))?;
            return release_pin(
                self,
                repo,
                scope.handle("worktree-admin").expect("acquired"),
                &wal,
                &terminal,
            );
        }
        let admin = repo
            .common_dir()
            .join("worktrees")
            .join(registration(kind)?);
        // Record-only reconciliation: never repeat a possibly attempted effect.
        let unchanged = match kind {
            OperationKind::WorktreeCreate { path, .. } => {
                missing(&admin)?
                    && (missing(Path::new(&**path))?
                        || (admin_identity(Path::new(&**path)).is_ok()
                            && fs::read_dir(&**path).map_err(failure)?.next().is_none()))
            }
            OperationKind::WorktreeMove {
                source,
                destination,
                registration_identity,
                ..
            } => {
                missing(Path::new(&**destination))?
                    && self.unchanged_registration(
                        repo,
                        Path::new(&**source),
                        &admin,
                        registration_identity,
                        &chain,
                    )?
            }
            OperationKind::WorktreeRemove {
                path,
                registration_identity,
                ..
            } => self.unchanged_registration(
                repo,
                Path::new(&**path),
                &admin,
                registration_identity,
                &chain,
            )?,
            _ => false,
        };
        if unchanged {
            return self.finish_worktree(
                repo,
                scope,
                &wal,
                &chain,
                false,
                vec![format!(
                    "effect-not-observed: {:?}; registration/backlink/path/tip checked",
                    kind
                )],
            );
        }
        match kind {
            OperationKind::WorktreeMove {
                source,
                destination,
                registration_identity,
                ..
            } => {
                if !admin_recorded_as(repo, &admin, registration_identity)? {
                    return Err(recovery("worktree-admin-identity-changed"));
                }
                if !missing(Path::new(&**source))? || missing(Path::new(&**destination))? {
                    return Err(recovery("worktree-move-outcome-unknown"));
                }
                // Destination gitfile must already point to this operation's admin.
                let gitfile =
                    fs::read_to_string(Path::new(&**destination).join(".git")).map_err(failure)?;
                let names_admin =
                    gitfile
                        .trim_end()
                        .strip_prefix("gitdir: ")
                        .is_some_and(|target| {
                            spelling(&Path::new(&**destination).join(target)) == spelling(&admin)
                        });
                if !names_admin {
                    return Err(recovery("worktree-destination-identity-unknown"));
                }
                self.worktree_call(repo, scope, &["worktree", "repair", "--", destination])?;
                let handle = self.worktree_handle(repo, Path::new(&**destination))?;
                if handle.git_dir != admin
                    || Tip::Oid(handle.tip.as_str().into()) != chain.intent().next
                {
                    return Err(recovery("worktree-move-identity-changed"));
                }
            }
            OperationKind::WorktreeCreate { path, branch, .. } => {
                let handle = self.worktree_handle(repo, Path::new(&**path))?;
                if handle.git_dir != admin
                    || handle.branch.as_deref() != branch.as_deref()
                    || Tip::Oid(handle.tip.as_str().into()) != chain.intent().next
                {
                    return Err(recovery("worktree-create-identity-changed"));
                }
                let lock = admin.join("locked");
                if !missing(&lock)? {
                    if fs::read_to_string(&lock).map_err(failure)?.trim() != "initializing" {
                        return Err(recovery("worktree-lock-not-operation-owned"));
                    }
                    self.worktree_call(repo, scope, &["worktree", "unlock", "--", path])?;
                }
                // This repair never writes into the checkout, so a checkout that holds
                // worker state, changes or ignored bytes (a dead writer's checkout that
                // was used since) is kept as it is and the create is recorded as not
                // completed, rather than refused for good and blocking the journal.
                let kept = if !missing(&Path::new(&**path).join(".fgos"))? {
                    Some("worktree-create-strip-incomplete".to_owned())
                } else {
                    self.worktree_clean(repo, Path::new(&**path))
                        .err()
                        .map(|e| e.cause)
                };
                if let Some(cause) = kept {
                    return self.finish_worktree(
                        repo,
                        scope,
                        &wal,
                        &chain,
                        false,
                        vec![format!("registered-checkout-preserved: {cause}")],
                    );
                }
            }
            OperationKind::WorktreeRemove {
                path,
                registration_identity,
                ..
            } => {
                if !missing(Path::new(&**path))? {
                    return Err(recovery("worktree-remove-outcome-unknown"));
                }
                if !missing(&admin)? {
                    self.prune_owned_registration(
                        repo,
                        scope,
                        &admin,
                        path,
                        registration_identity,
                    )?;
                }
            }
            _ => unreachable!(),
        }
        self.finish_worktree(
            repo,
            scope,
            &wal,
            &chain,
            true,
            vec!["effect-observed-only".into()],
        )?;
        Ok(())
    }
}
/// Whether the registration identity `recorded` still names the admin directory `admin`.
fn admin_recorded_as(repo: &RepoHandle, admin: &Path, recorded: &str) -> Result<bool> {
    let current = admin_identity(admin)?;
    crate::common_dir_identity::accepts_within(repo.common_dir(), admin, &current, recorded)
        .map_err(failure)
}
fn admin_identity(path: &Path) -> Result<String> {
    let m = fs::symlink_metadata(path).map_err(failure)?;
    if !m.is_dir() || m.file_type().is_symlink() {
        return Err(recovery("worktree-admin-untrusted"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if m.uid() != unsafe { libc::geteuid() } {
            return Err(recovery("worktree-admin-owner-unknown"));
        }
        crate::common_dir_identity::of_path(path).map_err(failure)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // A junction is a directory reparse point that `is_symlink` does not name.
        if m.file_attributes()
            & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
            != 0
        {
            return Err(recovery("worktree-admin-untrusted"));
        }
        let key = crate::refs::file_key(path)?;
        Ok(format!("{}:{}", key.device, key.index))
    }
}
/// A new empty directory `<session_id>-<six random characters>` under `parent`, created exclusively.
fn create_session_directory(parent: &Path, session_id: &str) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let template = parent.join(format!("{session_id}-XXXXXX"));
        let mut bytes = std::ffi::CString::new(template.as_os_str().as_bytes())
            .map_err(failure)?
            .into_bytes_with_nul();
        if unsafe { libc::mkdtemp(bytes.as_mut_ptr().cast()) }.is_null() {
            return Err(failure(std::io::Error::last_os_error()));
        }
        byte_path(&bytes[..bytes.len() - 1])
    }
    #[cfg(not(unix))]
    {
        use std::hash::{BuildHasher, Hasher};
        const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
        // `create_dir` fails on an existing name, so a collision retries and never reuses a directory.
        for _ in 0..64 {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u32(std::process::id());
            let mut bits = hasher.finish();
            let suffix: String = (0..6)
                .map(|_| {
                    let c = ALPHABET[(bits % ALPHABET.len() as u64) as usize] as char;
                    bits /= ALPHABET.len() as u64;
                    c
                })
                .collect();
            let path = parent.join(format!("{session_id}-{suffix}"));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(failure(e)),
            }
        }
        Err(failure("session-directory-unavailable"))
    }
}

fn existing<F: wal::FileSystem>(wal: &Wal<F>, id: &str) -> Result<Option<wal::Chain>> {
    match wal.inspect(id) {
        Ok(chain) => Ok(Some(chain)),
        Err(wal::WalError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(recovery(e)),
    }
}

/// An unreadable cwd is outside this check's scope only when both owners are known and
/// differ. An unknown owner, or no uid notion at all (Windows), is conservative: it needs
/// judgment, so the warning is raised rather than dropped.
fn cwd_owner_requires_judgment(owner: Option<u32>, current: Option<u32>) -> bool {
    match (owner, current) {
        (Some(owner), Some(current)) => owner == current,
        _ => true,
    }
}
#[cfg(unix)]
fn current_euid() -> Option<u32> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    Some(unsafe { libc::geteuid() })
}
#[cfg(not(unix))]
fn current_euid() -> Option<u32> {
    None
}
#[cfg(test)]
mod review_tests {
    use super::*;
    #[test]
    fn unreadable_foreign_cwd_is_outside_scope_but_unknown_and_own_are_not() {
        assert!(!cwd_owner_requires_judgment(Some(0), Some(1000)));
        assert!(!cwd_owner_requires_judgment(Some(1001), Some(1000)));
        assert!(cwd_owner_requires_judgment(Some(1000), Some(1000)));
        assert!(cwd_owner_requires_judgment(None, Some(1000)));
        assert!(cwd_owner_requires_judgment(Some(1000), None));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod strip_tests {
    use super::*;
    use std::{os::unix::fs::PermissionsExt, process::Command};
    #[test]
    fn failed_strip_keeps_original_error_and_nonforce_rollback_preserves_bytes() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-strip-review-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        git(&["init", "-q", "--initial-branch=trunk"]);
        git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--allow-empty",
            "-qm",
            "fixture",
        ]);
        let worker = root.join("worker");
        git(&["worktree", "add", "--detach", worker.to_str().unwrap()]);
        let state = worker.join(".fgos");
        fs::create_dir(&state).unwrap();
        fs::write(state.join("valuable"), [0, 255, 1]).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o500)).unwrap();
        fs::create_dir_all(root.join(".fgos/locks/activation.lock")).unwrap();
        fs::write(
            root.join(".fgos/locks/activation.lock/TOMBSTONE"),
            r#"{"lock":"activation","by":"fixture","at":"fixture"}"#,
        )
        .unwrap();
        let driver = GitDriver::new(&root).unwrap();
        let repo = match driver.resolve_repo(&root, &root).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        let scope = driver.worktree_scope(&repo, vec![]).unwrap();
        let error = driver
            .strip_worktree_state(&repo, &scope, &worker)
            .unwrap_err();
        assert!(error.cause.contains("Permission denied"), "{error:?}");
        assert_eq!(fs::read(state.join("valuable")).unwrap(), [0, 255, 1]);
        assert!(root.join(".git/worktrees/worker/gitdir").exists());
        drop(scope);
        fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
        fs::remove_dir_all(root).unwrap();
    }
}
