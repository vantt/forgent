//! `fgos backlog print` (reachable only from its tests until the verb exists): main's dated copy of the backlog,
//! rendered in a private worktree on `backlog-print/<machine>` cut from origin's tip and landed by the ordinary
//! squash branch land. The print never moves the local trunk or the main checkout: its land stops once origin holds
//! the commit, so the local side is behind until the next catch-up (a land's sync step or the keeper's), and a
//! print that finds it behind drops and leaves the work to a later one.
//!
//! One print, under the lock `work-item-print` (rank 17, below the merge slot because it is held across the land):
//!
//! 1. discard the worktree and branch a dead print left;
//! 2. fetch, read the marker of origin's index, and skip when this clone's record does not cover it;
//! 3. in the worktree: move each closed row's file to the archive and render the index, then commit;
//! 4. land with the print's own consent ([`judge`]) in place of the merge consent, and remove the worktree and branch.
//!
//! The merge slot is taken only by the land, never while rendering.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use fgos_git::{
    CommitRequest, GitDriver, HeadFact, Inspect, Oid, PathValue, RefMapping, RefName, RefValue,
    RemoteGrant, RepoHandle, ResolveRepo, ResultCode,
};
use fgos_holder_lock::{Acquire, BorrowedHandle, LockScope, ScopeError, Wait};
use fgos_host_runtime::CategorisedRefusal;
use fgos_land::land::{ConsentRefusal, LandCommand, TrunkChange};
use fgos_work_item::render::{archive_moves, render_index, render_item_over};
use serde_json::Value;

use super::land::{run_land, Consent, Reached};
use super::worktree::WorktreeRequest;
use super::{backlog_host, identity_log, portfolio};

/// Every print branch is under this prefix; what is on one is generated and may be discarded.
const BRANCHES: &str = "refs/heads/backlog-print/";
const INDEX: &str = "plans/backlog.md";
const OPEN: &str = "plans/backlog/";
const ARCHIVE: &str = "plans/backlog-archive/";
const MARKER_OPEN: &str = "<!-- fgos-print: ";
const MARKER_CLOSE: &str = " -->";
/// Bytes read of one file at a commit.
const MAX_FILE_BYTES: usize = 8 * 1024 * 1024;

/// Where a print is, told to the caller's observer once the step is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The private worktree exists.
    Worktree,
    /// Its files are written, nothing is committed.
    Rendered,
    /// The print is one commit on its branch, not landed.
    Committed,
    /// Origin holds the print and its land session is released; the print worktree and branch still exist.
    Landed,
}

/// What a print did.
#[derive(Debug, Clone, PartialEq)]
pub enum Printed {
    /// The land's answer (`mainSha`, `landedPaths`, `slotHeldMs`, ...).
    Landed(Value),
    /// The trunk already shows what this record says.
    NothingToPrint,
    /// The index on origin was printed from a record this clone does not cover.
    OlderRecord,
    /// Another print holds the lock.
    Busy,
    /// The land found the local trunk behind origin, or the trunk moved on the same paths: a later print does it.
    Dropped(String),
}

fn refused(code: &str, detail: impl std::fmt::Display) -> CategorisedRefusal {
    CategorisedRefusal::new("precondition", format!("{detail} [{code}]"))
}

fn git_failed(step: &str) -> impl Fn(fgos_git::OperationError) -> CategorisedRefusal + '_ {
    move |why| refused("print-git-failed", format!("{step}: {}", why.cause))
}

fn operation_id() -> String {
    static OPERATIONS: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "print-{}-{nanos}-{}",
        std::process::id(),
        OPERATIONS.fetch_add(1, Ordering::Relaxed)
    )
}

/// The Git door on the main checkout.
struct Trunk {
    main: PathBuf,
    driver: GitDriver,
    repo: RepoHandle,
    writer: String,
}

impl Trunk {
    fn open(root: &Path) -> Result<Self, CategorisedRefusal> {
        let main = fgos_git::main_checkout_root(root)
            .map_err(git_failed("root"))?
            .ok_or_else(|| refused("print-not-a-repository", root.display()))?;
        let (state, _) = fgos_holder_lock::state_root();
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let helper = fgos_holder_lock::HelperExe::current()
            .map_err(|why| refused("print-git-failed", why))?;
        let driver = GitDriver::new(&state)
            .map_err(git_failed("driver"))?
            .with_helper(helper)
            .with_commit_for(&writer);
        let repo = repo_at(&driver, &main, &main)?;
        Ok(Self {
            main,
            driver,
            repo,
            writer,
        })
    }

    fn resolve(&self, name: &str) -> Result<Option<Oid>, CategorisedRefusal> {
        let name = RefName::parse(name).map_err(|why| refused("print-git-failed", why))?;
        match self
            .driver
            .resolve_ref(&self.repo, &name)
            .map_err(git_failed("resolve"))?
        {
            RefValue::Direct(oid) => Ok(Some(oid)),
            _ => Ok(None),
        }
    }

    /// The branch the main checkout has checked out: the one the print is cut from and lands on.
    fn target(&self) -> Result<String, CategorisedRefusal> {
        match self.driver.resolve_head(&self.repo) {
            Ok(HeadFact::Attached { target, .. }) => target
                .as_str()
                .strip_prefix("refs/heads/")
                .map(str::to_owned),
            _ => None,
        }
        .ok_or_else(|| {
            refused(
                "print-target-unknown",
                "the main checkout is not on a branch",
            )
        })
    }

    /// Origin's tip of `target`, after a fetch.
    fn fetch(&self, target: &str) -> Result<Oid, CategorisedRefusal> {
        let name = |text: &str| RefName::parse(text).map_err(|w| refused("print-git-failed", w));
        let tracking = format!("refs/remotes/origin/{target}");
        let grant = RemoteGrant {
            name: "origin".to_owned(),
            pinned_url: Inspect::remote_url(&self.driver, &self.repo, "origin")
                .map_err(git_failed("remote"))?,
        };
        let mapping = RefMapping {
            source: name(&format!("refs/heads/{target}"))?,
            destination: name(&tracking)?,
        };
        let receipt = self
            .driver
            .fetch_refs(
                &self.repo,
                vec![],
                &grant,
                std::slice::from_ref(&mapping),
                &self.writer,
                &operation_id(),
            )
            .map_err(git_failed("fetch"))?;
        if !matches!(receipt.remote, fgos_git::Remote::Acknowledged) {
            return Err(refused("print-fetch-failed", "origin did not answer"));
        }
        self.resolve(&tracking)?
            .ok_or_else(|| refused("print-fetch-failed", format!("{tracking} is absent")))
    }

    fn read(&self, at: &Oid, path: &str) -> Result<PathValue, CategorisedRefusal> {
        let read = Inspect::read_paths_at(
            &self.driver,
            &self.repo,
            at,
            &[path.as_bytes().to_vec()],
            MAX_FILE_BYTES,
        )
        .map_err(git_failed("read"))?;
        Ok(read
            .into_iter()
            .next()
            .map_or(PathValue::Absent, |entry| entry.value))
    }

    fn text(&self, at: &Oid, path: &str) -> Result<Option<String>, CategorisedRefusal> {
        match self.read(at, path)? {
            PathValue::Blob(bytes) => Ok(String::from_utf8(bytes).ok()),
            _ => Ok(None),
        }
    }

    /// Discards every print worktree of this clone and the branch of `machine`, whatever a dead print left in
    /// them. Only the holder of the print lock calls it, so nobody is using them.
    fn discard_leftovers(&self, branch: &str) -> Result<(), CategorisedRefusal> {
        let mut leftovers = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .driver
                .list_worktrees(&self.repo, cursor, 4096)
                .map_err(git_failed("worktrees"))?;
            leftovers.extend(
                page.entries
                    .iter()
                    .filter(|row| {
                        row.branch
                            .as_ref()
                            .is_some_and(|name| name.as_str().starts_with(BRANCHES))
                    })
                    .map(|row| PathBuf::from(String::from_utf8_lossy(&row.path).into_owned())),
            );
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        for path in leftovers {
            self.driver
                .discard_generated_worktree(&self.repo, vec![], &path, BRANCHES)
                .map_err(git_failed("discard"))?;
        }
        // A print killed while its worktree was being made leaves that creation open in the Git journal, holding
        // the branch, and no door settles a worktree creation by itself. This records what is on disk and creates
        // nothing again. A journal that cannot be listed is left to the admission of the next step.
        let pending = self
            .driver
            .list_pending(&self.repo, fgos_git::wal::WAL_SCAN_BOUND)
            .unwrap_or_default();
        for operation in pending["operations"].as_array().into_iter().flatten() {
            let intent = &operation["intent"];
            let holds_branch = intent["resourceSet"]
                .as_array()
                .is_some_and(|held| held.iter().any(|resource| resource == branch));
            let Some(id) = operation["operationId"].as_str() else {
                continue;
            };
            if holds_branch && intent["kind"]["WorktreeCreate"].is_object() {
                self.driver
                    .repair_worktree_registration(&self.repo, vec![], id)
                    .map_err(git_failed("settle the dead print's worktree"))?;
            }
        }
        let Some(tip) = self.resolve(branch)? else {
            return Ok(());
        };
        let name = RefName::parse(branch).map_err(|why| refused("print-git-failed", why))?;
        self.driver
            .delete_ref(
                &self.repo,
                vec![],
                &name,
                &tip,
                &self.writer,
                &operation_id(),
            )
            .map(drop)
            .map_err(git_failed("delete the print branch"))
    }
}

fn repo_at(driver: &GitDriver, path: &Path, main: &Path) -> Result<RepoHandle, CategorisedRefusal> {
    match driver
        .resolve_repo(path, main)
        .map_err(git_failed("repository"))?
    {
        ResolveRepo::Repository(repo) => Ok(repo),
        ResolveRepo::NotARepository => Err(refused("print-not-a-repository", path.display())),
    }
}

/// The print lock, or `None` while another print holds it.
fn lock(main: &Path) -> Result<Option<LockScope<'static>>, CategorisedRefusal> {
    let failed = |why: ScopeError| refused("print-lock-failed", why);
    let mut scope = LockScope::seeded(Vec::new()).map_err(failed)?;
    let params = BTreeMap::from([(
        "fgosDir".to_owned(),
        main.join(".fgos").to_string_lossy().into_owned(),
    )]);
    match scope.acquire("work-item-print", &params, Wait::Ms(0)) {
        Ok(_) => Ok(Some(scope)),
        Err(ScopeError::Acquire { acquire, .. })
            if matches!(*acquire, Acquire::Held { .. } | Acquire::Timeout { .. }) =>
        {
            Ok(None)
        }
        Err(why) => Err(failed(why)),
    }
}

/// The record positions a print was made from, per writer.
type Positions = BTreeMap<String, u64>;

/// The marker line of a print made at `at` from `positions`.
fn marker(at: &str, positions: &Positions) -> String {
    let mut line = format!("{MARKER_OPEN}{at}");
    for (writer, last) in positions {
        line.push_str(&format!(" {writer}:{last}"));
    }
    line.push_str(MARKER_CLOSE);
    line
}

/// The positions the marker of `index` names; `None` for no marker or one that cannot be read, which makes this a
/// first print: nobody is newer.
fn marked(index: &str) -> Option<Positions> {
    let line = index.lines().find(|line| line.starts_with(MARKER_OPEN))?;
    let mut tokens = line
        .strip_prefix(MARKER_OPEN)?
        .strip_suffix(MARKER_CLOSE)?
        .split(' ');
    tokens.next()?;
    tokens
        .map(|pair| {
            let (writer, last) = pair.rsplit_once(':')?;
            Some((writer.to_owned(), last.parse().ok()?))
        })
        .collect()
}

fn without_marker(index: &str) -> String {
    index
        .lines()
        .filter(|line| !line.starts_with(MARKER_OPEN))
        .map(|line| format!("{line}\n"))
        .collect()
}

fn covers(ours: &Positions, theirs: &Positions) -> bool {
    theirs
        .iter()
        .all(|(writer, last)| ours.get(writer).is_some_and(|mine| mine >= last))
}

/// One print of the clone `root` is in. `observe` hears each step once it is done.
pub fn print(root: &Path, observe: &dyn Fn(Step)) -> Result<Printed, CategorisedRefusal> {
    let trunk = Trunk::open(root)?;
    let Some(_lock) = lock(&trunk.main)? else {
        return Ok(Printed::Busy);
    };
    let (state, _) = fgos_holder_lock::state_root();
    let machine = fgos_identity::machine::read(&state)
        .map_err(|why| refused("print-machine-unknown", format!("{why:?}")))?;
    let name = format!(
        "backlog-print/{}",
        fgos_identity::machine::handle(&machine, None)
    );
    let branch = format!("refs/heads/{name}");
    trunk.discard_leftovers(&branch)?;
    let target = trunk.target()?;
    let tip = trunk.fetch(&target)?;

    // The positions are read before the view, so the marker never claims more than the print shows.
    let positions = record_positions(&trunk.main, &trunk.writer)?;
    let on_trunk = trunk.text(&tip, INDEX)?.unwrap_or_default();
    if marked(&on_trunk).is_some_and(|theirs| !covers(&positions, &theirs)) {
        return Ok(Printed::OlderRecord);
    }

    let printed = in_worktree(&trunk, &name, &tip, |checkout| {
        observe(Step::Worktree);
        let Some(writes) = render(&trunk.main, checkout, &on_trunk, &positions)? else {
            return Ok(Printed::NothingToPrint);
        };
        observe(Step::Rendered);
        commit(&trunk, checkout, &writes)?;
        observe(Step::Committed);
        let landed = land(&trunk.main, &name, &tip)?;
        if matches!(landed, Printed::Landed(_)) {
            observe(Step::Landed);
        }
        Ok(landed)
    });
    // Whatever the print did, its worktree and branch are done with. A land that left either busy is finished by
    // the next print's own discard, so a failure here never replaces what the print did.
    let _ = trunk.discard_leftovers(&branch);
    printed
}

fn record_positions(main: &Path, writer: &str) -> Result<Positions, CategorisedRefusal> {
    let failed =
        |why: fgos_identity::Refusal| refused("print-record-unreadable", why.detail.clone());
    let log = identity_log::StoreLogDoor
        .open_store(main, writer, backlog_host::STREAM)
        .map_err(failed)?
        .ok_or_else(|| refused("print-record-unreadable", "not in a repository"))?;
    log.read_to().map_err(failed)
}

/// Runs `work` in a new linked worktree on `branch` at `tip`.
fn in_worktree(
    trunk: &Trunk,
    branch: &str,
    tip: &Oid,
    work: impl FnOnce(&Path) -> Result<Printed, CategorisedRefusal>,
) -> Result<Printed, CategorisedRefusal> {
    let worktrees = fgos_git::root_dir("worktrees", &trunk.main)
        .ok_or_else(|| refused("print-git-failed", "the project has no worktrees directory"))?;
    std::fs::create_dir_all(&worktrees).map_err(|why| refused("print-write-failed", why))?;
    // A name of its own, so a half-made checkout of a dead print never holds the next one's place.
    let path = worktrees.join(operation_id());
    super::worktree::run(&WorktreeRequest::Create {
        cwd: trunk.main.clone(),
        path: path.to_string_lossy().into_owned(),
        branch: Some(branch.to_owned()),
        base: Some(tip.as_str().to_owned()),
        bare: true,
    })?;
    work(&path)
}

/// Writes the print into `checkout` and answers the paths it changed; `None` when the trunk already shows it.
fn render(
    main: &Path,
    checkout: &Path,
    on_trunk: &str,
    positions: &Positions,
) -> Result<Option<Vec<String>>, CategorisedRefusal> {
    let write_failed =
        |why: std::io::Error| refused("print-write-failed", format!("{}: {why}", why.kind()));
    let (order, mut view) = backlog_host::index_inputs(main);
    // Row id to repository path, from the files the trunk holds.
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut unrecorded = Vec::new();
    for dir in [OPEN, ARCHIVE] {
        let listing = match std::fs::read_dir(checkout.join(dir)) {
            Ok(listing) => listing,
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => continue,
            Err(why) => return Err(write_failed(why)),
        };
        for entry in listing {
            let entry = entry.map_err(write_failed)?;
            let path = format!("{dir}{}", entry.file_name().to_string_lossy());
            if portfolio::backlog_item_name(&path).is_none() {
                continue;
            }
            let text = std::fs::read_to_string(entry.path()).map_err(write_failed)?;
            match backlog_host::id_of_file(&text).filter(|id| view.items.contains_key(id)) {
                Some(id) => {
                    if let Some(other) = files.insert(id.clone(), path.clone()) {
                        return Err(refused(
                            "print-duplicate-row",
                            format!("{id} is in {other} and {path}"),
                        ));
                    }
                }
                None => unrecorded.push(path),
            }
        }
    }
    // An index of the record alone would drop a row the trunk shows.
    if !unrecorded.is_empty() {
        unrecorded.sort();
        return Err(refused("print-row-not-recorded", unrecorded.join(", ")));
    }
    // A row with no file on the trunk has nothing to link: it waits for its file.
    view.items.retain(|id, _| files.contains_key(id));

    let mut writes = Vec::new();
    for moved in archive_moves(&view, &files) {
        let from = checkout.join(&moved.from);
        let to = checkout.join(&moved.to);
        let text = std::fs::read_to_string(&from).map_err(write_failed)?;
        let text = render_item_over(&view, &moved.id, &text)
            .map_err(|why| refused("print-row-broken", format!("{}: {why:?}", moved.id)))?
            .text;
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(write_failed)?;
        }
        std::fs::write(&to, text).map_err(write_failed)?;
        std::fs::remove_file(&from).map_err(write_failed)?;
        files.insert(moved.id, moved.to.clone());
        writes.extend([moved.from, moved.to]);
    }

    let paths = files
        .iter()
        .filter_map(|(id, path)| Some((id.clone(), path.strip_prefix("plans/")?.to_owned())))
        .collect();
    let (discussions, plans) = portfolio::citing_of(checkout);
    let index = render_index(&view, &paths, &discussions, &plans, &order)
        .map_err(|why| refused("print-index-failed", format!("{why:?}")))?;
    if writes.is_empty() && without_marker(on_trunk) == index {
        return Ok(None);
    }
    let at = fgos_identity::text::iso_utc_now();
    std::fs::write(
        checkout.join(INDEX),
        format!("{}\n{index}", marker(&at, positions)),
    )
    .map_err(write_failed)?;
    writes.push(INDEX.to_owned());
    Ok(Some(writes))
}

/// One commit of `writes` on the print branch.
fn commit(trunk: &Trunk, checkout: &Path, writes: &[String]) -> Result<(), CategorisedRefusal> {
    let repo = repo_at(&trunk.driver, checkout, &trunk.main)?;
    let custody =
        fgos_git::acquire_checkout_custody(&repo, checkout).map_err(git_failed("custody"))?;
    let held = || {
        BorrowedHandle::new(&custody)
            .map(|handle| vec![handle])
            .map_err(|why| refused("print-git-failed", format!("custody: {why:?}")))
    };
    let mut baseline = trunk
        .driver
        .preflight_commit(&repo, held()?, None, None)
        .map_err(git_failed("preflight"))?;
    // The render's own files are what is committed, not dirt that was there before.
    baseline.dirty.retain(|(path, _)| !writes.contains(path));
    let done = trunk
        .driver
        .scoped_commit(
            &repo,
            held()?,
            &baseline,
            &CommitRequest {
                writes: writes.to_vec(),
                message: "chore(backlog): print".to_owned(),
            },
            &trunk.writer,
            &operation_id(),
            &fgos_git::wal::OsFileSystem,
        )
        .map_err(git_failed("commit"))?;
    match done.status {
        ResultCode::Committed => Ok(()),
        status => Err(refused(
            "print-git-failed",
            format!("commit answered {status:?}"),
        )),
    }
}

fn land(main: &Path, branch: &str, base: &Oid) -> Result<Printed, CategorisedRefusal> {
    let mut reached = Reached::default();
    let landed = land_print(main, branch, base, &mut reached);
    match landed {
        Ok(answer) => Ok(Printed::Landed(answer)),
        Err(why) => match reached.refusal.as_ref().map(|r| r.code.as_str()) {
            // The local trunk is behind, or the trunk moved on the same paths (other bytes, or a textual conflict).
            Some("land-target-behind" | "land-base-overlap" | "land-conflict-aborted") => {
                Ok(Printed::Dropped(why.message))
            }
            _ => Err(why),
        },
    }
}

/// The squash land of `branch`, cut from `base`, with [`judge`] in place of the merge consent.
pub(crate) fn land_print(
    main: &Path,
    branch: &str,
    base: &Oid,
    reached: &mut Reached,
) -> Result<Value, CategorisedRefusal> {
    let trunk = Trunk::open(main)?;
    let check = |change: &TrunkChange| {
        judge(&trunk, base, change).map_err(|detail| ConsentRefusal {
            code: "print-consent-refused".to_owned(),
            detail,
        })
    };
    let command = LandCommand {
        branch: Some(branch.to_owned()),
        message: "chore(backlog): print".to_owned(),
        squash: true,
        // A print stopped between a ref move and its record would leave a land only its own writer may recover,
        // so the print never moves the local trunk, not even to catch it up: the ordinary catch-up does.
        leave_local_behind: true,
        ..LandCommand::default()
    };
    run_land(
        &trunk.main,
        &command,
        fgos_holder_lock::BUSY_CEILING_MS,
        Consent::Check(&check),
        reached,
    )
}

/// The print's consent, over the real diff of the branch: only the index, row files and archived row files, and
/// each deleted file is an open row that reappears in the archive under its own name with the same id.
fn judge(trunk: &Trunk, base: &Oid, change: &TrunkChange) -> Result<(), String> {
    let allowed = |path: &str| path == INDEX || portfolio::backlog_item_name(path).is_some();
    if let Some(path) = change
        .writes
        .iter()
        .chain(&change.deletes)
        .find(|path| !allowed(path))
    {
        return Err(format!("{path} is not a printed file"));
    }
    let branch = format!("refs/heads/{}", change.branch);
    if !branch.starts_with(BRANCHES) {
        return Err(format!("{} is not a print branch", change.branch));
    }
    let tip = trunk
        .resolve(&branch)
        .map_err(|why| why.message)?
        .ok_or_else(|| format!("{branch} is absent"))?;
    let written: BTreeSet<&str> = change.writes.iter().map(String::as_str).collect();
    let id_at = |at: &Oid, path: &str| -> Result<Option<String>, String> {
        Ok(trunk
            .text(at, path)
            .map_err(|why| why.message)?
            .and_then(|text| backlog_host::id_of_file(&text)))
    };
    for path in &change.writes {
        if !matches!(
            trunk.read(&tip, path).map_err(|why| why.message)?,
            PathValue::Blob(_)
        ) {
            return Err(format!("{path} is not a file"));
        }
    }
    for path in &change.deletes {
        let twin = path
            .strip_prefix(OPEN)
            .map(|name| format!("{ARCHIVE}{name}"))
            .ok_or_else(|| format!("{path} is deleted and is not an open row"))?;
        if !written.contains(twin.as_str()) {
            return Err(format!("{path} is deleted with no archive twin"));
        }
        let was = id_at(base, path)?;
        if was.is_none() || was != id_at(&tip, &twin)? {
            return Err(format!("{twin} does not carry the id of {path}"));
        }
    }
    Ok(())
}
