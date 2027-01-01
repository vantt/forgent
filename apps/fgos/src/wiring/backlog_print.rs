//! `fgos backlog print`, also the scheduler's `backlog-print` job: main's dated copy of the backlog,
//! rendered in a private worktree on `backlog-print/<machine>-<operation id>` cut from origin's tip and landed by
//! the ordinary squash branch land. The print never moves the local trunk or the main checkout: its land stops once
//! origin holds the commit, so the local side is behind until the next catch-up (a land's sync step or the keeper's), and a
//! print that finds it behind drops and leaves the work to a later one.
//!
//! One print, under the lock `work-item-print` (rank 17, below the merge slot because it is held across the land):
//!
//! 1. discard what it can of the worktrees and branches dead prints left;
//! 2. fetch, read the marker of origin's index, and skip when this clone's record does not cover it;
//! 3. in the worktree: write every recorded row's file, move closed ones to the archive, render the index
//!    ([`render`]), then commit;
//! 4. land with the print's own consent ([`judge`]) in place of the merge consent, and remove the worktree and branch.
//!
//! The merge slot is taken only by the land, never while rendering.
//!
//! A print never overwrites what it did not write. At the first print (no marker in origin's index) a file is written
//! only when it says the record's text, and nothing at all is printed while a file's text still waits for the one-time
//! copy. After that a file is written only when its bytes are those of the last commit that changed the marker line.
//! A file left alone is listed in the index, which is how the next print still knows it, with the commit of the last
//! print that accepted it, or `-` when none did. It is written again once the record holds everything changed in it:
//! its text, and each frontmatter value that differs from what the named print held. With no such commit to read, it
//! is written only when it says exactly what the record says.
//!
//! A print renders from the fetched tip, which its marker line names as `base=`, and may land on a trunk that moved
//! on row files it does not write. The next print counts those as changed by hand too ([`changed_under`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use fgos_git::{
    CommitRequest, GitDriver, HeadFact, Inspect, ObjectFormat, Oid, PathRead, PathValue,
    RefMapping, RefName, RefPrefix, RefValue, RemoteGrant, RepoHandle, ResolveRepo, ResultCode,
    WalkChanges,
};
use fgos_holder_lock::{Acquire, BorrowedHandle, LockScope, ScopeError, Wait};
use fgos_host_runtime::CategorisedRefusal;
use fgos_land::land::{ConsentRefusal, LandCommand, TrunkChange};
use fgos_work_item::model::item::Item;
use fgos_work_item::model::text::{join_body, TextRow};
use fgos_work_item::model::view::{same_artifact, View};
use fgos_work_item::render::{
    archive_moves, item_fields_of_text, render_index, render_item, render_item_over, split,
    CitingDiscussion, CitingPlan,
};
use serde_json::{json, Value};

use super::backlog_door::RowSource;
use super::backlog_host::{self, PRINT_WARNING};
use super::land::{run_land, Consent, Reached};
use super::portfolio::AddCaller;
use super::worktree::WorktreeRequest;
use super::{identity_log, portfolio};

/// Every print branch is under this prefix; what is on one is generated and may be discarded.
const BRANCHES: &str = "refs/heads/backlog-print/";
const INDEX: &str = "plans/backlog.md";
const OPEN: &str = "plans/backlog/";
const ARCHIVE: &str = "plans/backlog-archive/";
const MARKER_OPEN: &str = "<!-- fgos-print: ";
const MARKER_CLOSE: &str = " -->";
/// The marker's word for the commit the print rendered from.
const MARKER_BASE: &str = "base=";
/// Bytes read of one file at a commit.
const MAX_FILE_BYTES: usize = 8 * 1024 * 1024;
/// Files read by one Git process.
const READ_GROUP: usize = 500;
/// Commits of the index walked in one page while looking back for the last print.
const MARKER_COMMITS: usize = 256;
/// Characters of a title that go into a new row file's name.
const SLUG_CHARS: usize = 60;
const PLANS_HEADING: &str = "## Plans and discussions not ended";
const LEFT_HEADING: &str = "## Files left alone";
const COPY_COMMAND: &str = "fgos backlog import --text";
/// Why a file whose row has no recorded text is left alone; the doctor row counts the lines that say it.
const NO_TEXT: &str = "the record holds no text of this row";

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

/// What a print did, and the files it did not write as the record says.
#[derive(Debug, Clone, PartialEq)]
pub struct Print {
    pub outcome: Printed,
    /// Files on the trunk the print did not write, each with why.
    pub left_alone: Vec<Named>,
    /// Row files written with a warning line, each with why.
    pub warned: Vec<Named>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Printed {
    /// The land's answer (`mainSha`, `landedPaths`, `slotHeldMs`, ...).
    Landed(Value),
    /// The trunk already shows what this record says.
    NothingToPrint,
    /// This run does nothing; a later one does.
    Skipped(Skip),
    /// The first print waits: this many row files hold text the record does not, until the copy runs.
    TextNotCopied(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Skip {
    /// The index on origin was printed from a record this clone does not cover.
    OlderRecord,
    /// Another print holds the lock.
    Busy,
    /// The project has no `origin` remote to publish a print to.
    NoOrigin,
    /// The land found the local trunk behind origin, or the trunk moved on the same paths.
    Behind(String),
}

impl Print {
    fn nothing(outcome: Printed) -> Self {
        Self {
            outcome,
            left_alone: Vec::new(),
            warned: Vec::new(),
        }
    }

    /// The answer of `print`: `result` is `printed`, `nothing-to-print`, `skipped` or `text-not-copied`.
    pub fn answer(&self) -> Value {
        let named = |list: &[Named]| {
            list.iter()
                .map(|n| json!({ "path": n.path, "reason": n.reason }))
                .collect::<Vec<_>>()
        };
        let mut answer = match &self.outcome {
            Printed::Landed(land) => json!({ "result": "printed", "land": land }),
            Printed::NothingToPrint => json!({ "result": "nothing-to-print" }),
            Printed::Skipped(skip) => {
                let why = match skip {
                    Skip::OlderRecord => "this record is older than the one last printed",
                    Skip::Busy => "another print is running",
                    Skip::NoOrigin => "the project has no origin remote to publish a print to",
                    Skip::Behind(why) => why,
                };
                json!({ "result": "skipped", "reason": why })
            }
            Printed::TextNotCopied(rows) => {
                json!({ "result": "text-not-copied", "rows": rows, "command": COPY_COMMAND })
            }
        };
        answer["leftAlone"] = json!(named(&self.left_alone));
        answer["warned"] = json!(named(&self.warned));
        answer
    }
}

/// The verb: one print of the clone `root` is in, under the scheduler job's own lock, which the pulse reads to skip
/// a print still running.
pub fn run(root: &Path) -> Result<Value, portfolio::AddRefusal> {
    let trunk = Trunk::open(root).map_err(door_refusal)?;
    let job = super::scheduler::job_lock(&trunk.main, "backlog-print");
    let unlocked = |why: String| door_refusal(refused("print-lock-failed", why));
    if let Some(dir) = job.path.parent() {
        std::fs::create_dir_all(dir).map_err(|why| unlocked(why.to_string()))?;
    }
    let _job = match fgos_holder_lock::acquire(
        &job,
        fgos_holder_lock::Mode::Ex,
        fgos_holder_lock::Wait::Try,
        0,
    ) {
        Acquire::Acquired(handle) => handle,
        Acquire::Held { .. } | Acquire::Timeout { .. } => {
            return Ok(Print::nothing(Printed::Skipped(Skip::Busy)).answer())
        }
        Acquire::Unavailable { reason, detail } => {
            return Err(unlocked(format!("{}: {detail}", reason.as_str())))
        }
    };
    print(&trunk.main, &|_| {})
        .map(|print| print.answer())
        .map_err(door_refusal)
}

/// A print's refusal, and a land's, reads `detail [code]`; the door's answer names the code first.
fn door_refusal(why: CategorisedRefusal) -> portfolio::AddRefusal {
    let named = why
        .message
        .strip_suffix(']')
        .and_then(|message| message.rsplit_once(" ["));
    match named {
        Some((detail, code)) => portfolio::AddRefusal {
            code: code.to_owned(),
            detail: detail.to_owned(),
        },
        None => portfolio::AddRefusal {
            code: "print-refused".to_owned(),
            detail: why.message,
        },
    }
}

/// What the last print left, read from origin's tip as this clone last fetched it and from the main checkout.
/// Nothing is fetched or written.
pub struct LastPrint {
    /// Seconds since the print the marker names; `None` when no marker on origin's index can be read.
    pub age_sec: Option<u64>,
    /// The files that print lists as left alone.
    pub left_alone: usize,
    /// Row files whose text the record does not hold.
    pub not_copied: usize,
}

/// `None` when origin's tip holds no backlog index.
pub fn last_print_facts(root: &Path) -> Result<Option<LastPrint>, CategorisedRefusal> {
    let trunk = Trunk::open(root)?;
    let tracking = format!("refs/remotes/origin/{}", trunk.target()?);
    let Some(tip) = trunk.resolve(&tracking)? else {
        return Ok(None);
    };
    let Some(index) = trunk.text(&tip, INDEX)? else {
        return Ok(None);
    };
    let printed_at = marker_line(&index)
        .filter(|_| marked(&index).is_some())
        .and_then(|line| line.strip_prefix(MARKER_OPEN)?.split(' ').next())
        .and_then(iso_secs);
    let left = left_in(&index, trunk.repo.object_format());
    // Before the first print every file is judged by the copy, as the print judges it. After it, the print itself
    // names the files whose row has no text, so the count costs no read of the rows.
    let not_copied = match printed_at {
        None => row_files(&trunk, &trunk.main)?
            .values()
            .filter(|file| file.verdict == "copied")
            .count(),
        Some(_) => left
            .values()
            .filter(|left| left.reason.starts_with(NO_TEXT))
            .count(),
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    Ok(Some(LastPrint {
        age_sec: printed_at.map(|at| now.saturating_sub(at)),
        left_alone: left.len(),
        not_copied,
    }))
}

/// The seconds of a marker's instant, which carries milliseconds.
fn iso_secs(at: &str) -> Option<u64> {
    let whole = at.split(['.', 'Z']).next()?;
    fgos_identity::text::iso_utc_secs(&format!("{whole}Z"))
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

    /// Housekeeping: discards the worktrees and deletes the branches of dead prints as far as it can. A leftover it
    /// cannot remove is skipped. Only the holder of the print lock calls it, so nobody is using them.
    fn discard_leftovers(&self) {
        // A half-made one refuses the print's own creation, which comes before any land.
        let _ = self
            .driver
            .set_aside_half_made_registrations(&self.repo, vec![]);
        let mut worktrees = Vec::new();
        let mut cursor = None;
        while let Ok(page) = self.driver.list_worktrees(&self.repo, cursor, 4096) {
            worktrees.extend(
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
        for path in worktrees {
            let _ = self
                .driver
                .discard_generated_worktree(&self.repo, vec![], &path, BRANCHES);
        }
        let Ok(prefix) = RefPrefix::parse(BRANCHES) else {
            return;
        };
        let mut branches = Vec::new();
        let mut cursor = None;
        while let Ok(page) = Inspect::list_refs(
            &self.driver,
            &self.repo,
            std::slice::from_ref(&prefix),
            cursor,
            4096,
        ) {
            branches.extend(page.entries);
            if page.complete {
                break;
            }
            cursor = page.next_cursor;
        }
        for branch in branches {
            if let RefValue::Direct(tip) = branch.value {
                let _ = self.driver.delete_ref(
                    &self.repo,
                    vec![],
                    &branch.name,
                    &tip,
                    &self.writer,
                    &operation_id(),
                );
            }
        }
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

/// The marker line of a print made at `at` from `positions`, rendered over the trunk at `base`.
fn marker(at: &str, base: &Oid, positions: &Positions) -> String {
    let mut line = format!("{MARKER_OPEN}{at} {MARKER_BASE}{}", base.as_str());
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
        .filter(|token| !token.starts_with(MARKER_BASE))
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
pub fn print(root: &Path, observe: &dyn Fn(Step)) -> Result<Print, CategorisedRefusal> {
    let trunk = Trunk::open(root)?;
    let Some(_lock) = lock(&trunk.main)? else {
        return Ok(Print::nothing(Printed::Skipped(Skip::Busy)));
    };
    let (state, _) = fgos_holder_lock::state_root();
    let machine = fgos_identity::machine::read(&state)
        .map_err(|why| refused("print-machine-unknown", format!("{why:?}")))?;
    // A name of its own: an unfinished operation a dead print left in the Git journal holds the exact branch and
    // path it named, so no later print ever asks for either.
    let name = format!(
        "backlog-print/{}-{}",
        fgos_identity::machine::handle(&machine, None),
        operation_id()
    );
    trunk.discard_leftovers();
    if !trunk
        .driver
        .has_remote_named(&trunk.repo, "origin")
        .map_err(git_failed("remote"))?
    {
        return Ok(Print::nothing(Printed::Skipped(Skip::NoOrigin)));
    }
    let target = trunk.target()?;
    let tip = trunk.fetch(&target)?;

    // The positions are read before the view, so the marker never claims more than the print shows.
    let positions = record_positions(&trunk.main, &trunk.writer)?;
    let on_trunk = trunk.text(&tip, INDEX)?.unwrap_or_default();
    if marked(&on_trunk).is_some_and(|theirs| !covers(&positions, &theirs)) {
        return Ok(Print::nothing(Printed::Skipped(Skip::OlderRecord)));
    }

    let printed = in_worktree(&trunk, &name, &tip, |checkout| {
        observe(Step::Worktree);
        let rendered = render(&trunk, checkout, &tip, &on_trunk, &positions)?;
        let mut print = Print {
            outcome: Printed::NothingToPrint,
            left_alone: rendered.left_alone,
            warned: rendered.warned,
        };
        if rendered.not_copied > 0 {
            print.outcome = Printed::TextNotCopied(rendered.not_copied);
            return Ok(print);
        }
        if rendered.writes.is_empty() {
            return Ok(print);
        }
        observe(Step::Rendered);
        commit(&trunk, checkout, &rendered.writes)?;
        observe(Step::Committed);
        print.outcome = land(&trunk.main, &name, &tip)?;
        if matches!(print.outcome, Printed::Landed(_)) {
            observe(Step::Landed);
        }
        Ok(print)
    });
    // Whatever the print did, its worktree and branch are done with. What a land left busy the next print's own
    // housekeeping removes, so nothing here replaces what the print did.
    trunk.discard_leftovers();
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
    work: impl FnOnce(&Path) -> Result<Print, CategorisedRefusal>,
) -> Result<Print, CategorisedRefusal> {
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

/// What the render put into the print's checkout.
#[derive(Default)]
struct Rendered {
    /// The paths it changed; none when the trunk already shows this record.
    writes: Vec<String>,
    left_alone: Vec<Named>,
    warned: Vec<Named>,
    /// At the first print, the row files whose text waits for the copy; nothing else is written then.
    not_copied: usize,
}

/// One row file of the checkout.
struct RowFile {
    /// The row the file names.
    id: Option<String>,
    text: Result<String, String>,
    /// Holds nothing but a print's own warning.
    stub: bool,
    /// The copy's word for it (`already`, `copied`, `unmatched`, `broken`) and, for `broken`, why.
    verdict: String,
    detail: String,
}

fn write_failed(why: impl std::fmt::Display) -> CategorisedRefusal {
    refused("print-write-failed", why)
}

/// The row files of `checkout` by repository path, each judged by the copy over these very files.
fn row_files(
    trunk: &Trunk,
    checkout: &Path,
) -> Result<BTreeMap<String, RowFile>, CategorisedRefusal> {
    let mut files = BTreeMap::new();
    let mut sources: Vec<RowSource> = Vec::new();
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
            let text = std::fs::read_to_string(entry.path())
                .map_err(|why| format!("the file cannot be read: {why}"));
            let id = text.as_deref().ok().and_then(backlog_host::id_of_file);
            let source = backlog_host::row_source(path.clone(), text.clone());
            let file = RowFile {
                id,
                text,
                stub: source.is_none(),
                verdict: String::new(),
                detail: String::new(),
            };
            sources.extend(source);
            files.insert(path, file);
        }
    }
    let (state, _) = fgos_holder_lock::state_root();
    let machine = fgos_identity::machine::read(&state)
        .map_err(|why| refused("print-machine-unknown", format!("{why:?}")))?;
    let caller = AddCaller {
        persona: "print".to_owned(),
        handle: "print".to_owned(),
        writer: trunk.writer.clone(),
        machine: fgos_identity::machine::handle(&machine, None),
        is_agent: true,
    };
    let answer = backlog_host::check_copy(&trunk.main, &caller, &sources)
        .map_err(|why| refused("print-record-unreadable", why))?;
    for row in answer["rows"].as_array().into_iter().flatten() {
        let word = |key: &str| row[key].as_str().unwrap_or_default().to_owned();
        if let Some(file) = files.get_mut(&word("path")) {
            file.verdict = word("verdict");
            file.detail = word("detail");
        }
    }
    Ok(files)
}

/// The recorded row a file is of: the one it names, and for a file that names none, the one its name starts with.
fn row_of(view: &View, path: &str, named: Option<&str>) -> Option<String> {
    if let Some(id) = named {
        return view.items.contains_key(id).then(|| id.to_owned());
    }
    let name = portfolio::backlog_item_name(path)?.strip_suffix(".md")?;
    std::iter::once(name.len())
        .chain(name.rmatch_indices('-').map(|(at, _)| at))
        .map(|end| &name[..end])
        .find(|id| view.items.contains_key(*id))
        .map(str::to_owned)
}

fn closed(item: &Item) -> bool {
    matches!(item.status.as_str(), "done" | "wontfix")
}

/// A new row file's path, under the name the convention door gives; a row the door gives none is named by its id.
fn new_path(item: &Item) -> String {
    // The door makes the slug of what it is given and refuses a title it can make none of.
    let title: String = item.title.chars().take(SLUG_CHARS).collect();
    let named = |slug: &str| {
        let input = fgos_convention::NameInput {
            kind: "backlog-item",
            artifact_type: Some(&item.id),
            slug,
            at: None,
            now_millis: 0,
            local_offset_seconds: 0,
        };
        fgos_convention::convention_path(&input, None)
    };
    let path = named(&title)
        .or_else(|_| named("row"))
        .map_or_else(|_| format!("{OPEN}{}.md", item.id), |named| named.path);
    match path.strip_prefix(OPEN) {
        Some(name) if closed(item) => format!("{ARCHIVE}{name}"),
        _ => path,
    }
}

/// The file a row's print is, and the warning it carries when it could not be written whole. `old` is the row's file
/// on the trunk.
fn printed_row(
    view: &View,
    id: &str,
    row: &TextRow,
    old: Option<&str>,
) -> (String, Option<&'static str>) {
    let recorded = row.has_text().then(|| join_body(&row.text()));
    let parts = old.and_then(split);
    let front = parts
        .as_ref()
        .map(|p| format!("{}{}{}", p.head, p.front, p.close));
    let kept_body = parts
        .as_ref()
        .map(|p| backlog_host::without_print_warning(p.body).0);
    // Whether a whole new file of the row can be written decides alike at every print.
    let renders = render_item(view, id, "").is_ok();
    let warning = match (renders, &recorded) {
        (false, _) => Some("this row's facts cannot be rendered; below is its last good text"),
        (true, None) => Some("the record holds no text of this row"),
        (true, Some(_)) => None,
    };
    let text = recorded.as_deref().or(kept_body).unwrap_or_default();
    let prose = match warning {
        Some(warning) => format!("\n{PRINT_WARNING}{warning}\n{text}"),
        None => text.to_owned(),
    };
    let whole = match &front {
        Some(front) if renders => render_item_over(view, id, &format!("{front}{prose}")),
        Some(front) => return (format!("{front}{prose}"), warning),
        None => render_item(view, id, &prose),
    };
    let text = whole.map_or_else(
        |_| {
            let meta = vec![("id".to_owned(), fgos_yaml_doc::Value::Str(id.to_owned()))];
            // A one-scalar block always renders; without it the next print leaves the file alone as naming no id.
            fgos_yaml_doc::write_frontmatter(meta, &prose, id).unwrap_or_else(|_| prose.clone())
        },
        |rendered| rendered.text,
    );
    (text, warning)
}

/// Whether a file already says exactly what the record says, so writing it loses nothing.
fn says_the_record(view: &View, id: &str, file: &RowFile) -> bool {
    file.verdict == "already"
        && file.text.as_deref().is_ok_and(|text| {
            render_item_over(view, id, text).is_ok_and(|rendered| rendered.text == text)
        })
}

/// The marker line of an index.
fn marker_line(index: &str) -> Option<&str> {
    index.lines().find(|line| line.starts_with(MARKER_OPEN))
}

/// The row files `at` holds, by path, each with its mode and blob id. One Git process for the whole tree.
fn tree(trunk: &Trunk, at: &Oid) -> Result<BTreeMap<String, String>, CategorisedRefusal> {
    Ok(trunk
        .driver
        .tree_lines(&trunk.repo, at)
        .map_err(git_failed("tree"))?
        .into_iter()
        .filter_map(|line| {
            let (held, path) = line.split_once('\t')?;
            portfolio::backlog_item_name(path)?;
            Some((path.to_owned(), held.to_owned()))
        })
        .collect())
}

/// A print as the trunk's history holds it.
#[derive(Clone)]
struct LastCommit {
    commit: Oid,
    /// The trunk the print landed on.
    parent: Option<Oid>,
    /// The index it wrote.
    index: String,
}

/// The commit of the last print on the first-parent line of `tip`, which holds a marker: the oldest commit of those
/// that hold the tip's marker line. A page's index versions are read together.
fn last_print(trunk: &Trunk, tip: &Oid) -> Result<LastCommit, CategorisedRefusal> {
    let unread = |why: &str| refused("print-history-unread", why);
    let mut from = tip.clone();
    // The oldest commit read so far that holds the marker.
    let mut held: Option<LastCommit> = None;
    loop {
        let walked = trunk
            .driver
            .walk_changes(
                &trunk.repo,
                &WalkChanges {
                    tips: std::slice::from_ref(&from),
                    first_parent: true,
                    since: None,
                    paths: &[INDEX],
                    renames: false,
                    max_commits: MARKER_COMMITS,
                    max_bytes: MAX_FILE_BYTES,
                },
            )
            .map_err(git_failed("history"))?;
        // A later page starts at the commit the one before ended with.
        let mut older = Vec::new();
        let mut parents = Vec::new();
        for c in walked.commits {
            if held.as_ref().is_none_or(|last| last.commit != c.oid) {
                older.push((c.oid, vec![INDEX.as_bytes().to_vec()]));
                parents.push(c.parent);
            }
        }
        if walked.truncated && older.is_empty() {
            return Err(unread("a page of the history brought no older commit"));
        }
        let indexes =
            Inspect::read_paths_at_many(&trunk.driver, &trunk.repo, &older, MAX_FILE_BYTES)
                .map_err(git_failed("read"))?;
        for (((oid, _), parent), read) in older.into_iter().zip(parents).zip(indexes) {
            let index = match read.into_iter().next().map(|entry| entry.value) {
                Some(PathValue::Blob(bytes)) => String::from_utf8_lossy(&bytes).into_owned(),
                Some(PathValue::Error(why)) => return Err(git_failed("read")(why)),
                _ => String::new(),
            };
            if let Some(newer) = &held {
                if marker_line(&newer.index) != marker_line(&index) {
                    return Ok(newer.clone());
                }
            }
            held = Some(LastCommit {
                commit: oid,
                parent,
                index,
            });
        }
        match &held {
            Some(last) if walked.truncated => from = last.commit.clone(),
            _ => break,
        }
    }
    held.filter(|last| marker_line(&last.index).is_some())
        .ok_or_else(|| unread("no commit of the history holds a marker"))
}

/// The row files changed on the trunk since a print: those that differ from `then`, the tree of its commit. A file
/// that commit lacks was added since.
fn changed_since(
    trunk: &Trunk,
    tip: &Oid,
    then: &BTreeMap<String, String>,
) -> Result<BTreeSet<String>, CategorisedRefusal> {
    Ok(tree(trunk, tip)?
        .into_iter()
        .filter(|(path, held)| then.get(path) != Some(held))
        .map(|(path, _)| path)
        .collect())
}

/// The row files `last` did not write that may carry a hand's change from before it landed: it rendered from the
/// commit its marker names and landed on its parent, and they differ between the two. `then` is its own tree. Each
/// comes with its base: the rendered commit, when that held the file and did not list it as left alone. A marker
/// whose commit cannot be read leaves every file the print did not write in doubt, with no base.
fn changed_under(
    trunk: &Trunk,
    last: &LastCommit,
    then: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, Option<Oid>>, CategorisedRefusal> {
    let format = trunk.repo.object_format();
    let Some(parent) = &last.parent else {
        return Ok(BTreeMap::new());
    };
    let base = marker_line(&last.index)
        .into_iter()
        .flat_map(|line| line.split(' '))
        .find_map(|token| Oid::parse(token.strip_prefix(MARKER_BASE)?, format).ok());
    if base.as_ref() == Some(parent) {
        return Ok(BTreeMap::new());
    }
    let rendered = base.and_then(|base| {
        let files = tree(trunk, &base).ok()?;
        let index = trunk.text(&base, INDEX).ok()?.unwrap_or_default();
        Some((files, left_in(&index, format), base))
    });
    let mut found = BTreeMap::new();
    for (path, held) in tree(trunk, parent)? {
        if then.get(&path) != Some(&held) {
            continue;
        }
        let accepted = match &rendered {
            Some((before, _, _)) if before.get(&path) == Some(&held) => continue,
            Some((before, left, base)) => {
                (before.contains_key(&path) && !left.contains_key(&path)).then(|| base.clone())
            }
            None => None,
        };
        found.insert(path, accepted);
    }
    Ok(found)
}

/// Each read's files, all by one call. A read that cannot be answered, as of a commit nobody has, is `None`.
fn read_versions(trunk: &Trunk, reads: &[(Oid, Vec<Vec<u8>>)]) -> Vec<Option<Vec<PathRead>>> {
    let many = |reads: &[(Oid, Vec<Vec<u8>>)]| {
        Inspect::read_paths_at_many(&trunk.driver, &trunk.repo, reads, MAX_FILE_BYTES)
    };
    match many(reads) {
        Ok(answers) => answers.into_iter().map(Some).collect(),
        // One of them is refused: ask each alone, so it stops no other.
        Err(_) => reads
            .chunks(1)
            .map(|one| many(one).ok().and_then(|mut answers| answers.pop()))
            .collect(),
    }
}

/// The files of `candidates` (path to row id and the commit of the print that last accepted it) in which the record
/// holds every frontmatter value changed by hand: each value that differs from the file as that print held it is the
/// record's own. A value the record moved on since is not a hand's, so it does not keep the file. A version that
/// cannot be read keeps it.
fn hand_changes_held(
    trunk: &Trunk,
    view: &View,
    files: &BTreeMap<String, RowFile>,
    candidates: &BTreeMap<String, (String, Oid)>,
) -> BTreeSet<String> {
    let mut by_commit: BTreeMap<&str, (&Oid, Vec<&String>)> = BTreeMap::new();
    for (path, (_, commit)) in candidates {
        by_commit
            .entry(commit.as_str())
            .or_insert_with(|| (commit, Vec::new()))
            .1
            .push(path);
    }
    let reads: Vec<(Oid, Vec<Vec<u8>>)> = by_commit
        .into_values()
        .flat_map(|(commit, paths)| {
            paths
                .chunks(READ_GROUP)
                .map(|group| {
                    let group = group.iter().map(|p| p.as_bytes().to_vec()).collect();
                    (commit.clone(), group)
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let mut held = BTreeSet::new();
    for read in read_versions(trunk, &reads).into_iter().flatten().flatten() {
        let (Ok(path), PathValue::Blob(was)) = (String::from_utf8(read.path), read.value) else {
            continue;
        };
        let (Some((id, _)), Some(Ok(now))) =
            (candidates.get(&path), files.get(&path).map(|f| &f.text))
        else {
            continue;
        };
        let (Ok(was), Ok(record)) = (String::from_utf8(was), render_item_over(view, id, now))
        else {
            continue;
        };
        let (Ok(was), Ok(now), Ok(record)) = (
            item_fields_of_text(&was),
            item_fields_of_text(now),
            item_fields_of_text(&record.text),
        ) else {
            continue;
        };
        let names: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
        if names
            .into_iter()
            .all(|name| now.get(name) == was.get(name) || now.get(name) == record.get(name))
        {
            held.insert(path);
        }
    }
    held
}

/// What the index says of one file it lists as left alone.
struct Left {
    reason: String,
    /// The commit of the last print that accepted the file; `None` for `-` or a word that is no commit.
    printed: Option<Oid>,
}

/// The files the index lists as left alone, by path.
fn left_in(index: &str, format: ObjectFormat) -> BTreeMap<String, Left> {
    index
        .lines()
        .skip_while(|line| *line != LEFT_HEADING)
        .filter_map(|line| {
            let row = line.strip_prefix("| [")?.strip_suffix(" |")?;
            let (row, printed) = row.rsplit_once(" | ")?;
            let (link, reason) = row.rsplit_once(" | ")?;
            let (path, _) = link.rsplit_once("](")?;
            let left = Left {
                reason: reason.to_owned(),
                printed: Oid::parse(printed, format).ok(),
            };
            Some((path.to_owned(), left))
        })
        .collect()
}

/// The status, holder and machine of every plan and discussion that has not ended: those of the record, and those of
/// the checkout's files the record does not know.
fn running_section(view: &View, discussions: &[CitingDiscussion], plans: &[CitingPlan]) -> String {
    // Address to its directory link and status.
    let mut work: BTreeMap<String, (Option<String>, &str)> = BTreeMap::new();
    for plan in plans {
        let link = format!("[{dir}]({dir}/plan.md)", dir = plan.dir);
        work.insert(format!("plan:{}", plan.dir), (Some(link), &plan.status));
    }
    for d in discussions {
        let link = format!("[{}](discussions/{}/DISCUSSION.md)", d.id, d.dir);
        work.insert(format!("discussion:{}", d.id), (Some(link), &d.status));
    }
    for (address, artifact) in &view.artifacts {
        if !address.contains('#') {
            // A discussion has two forms of address and one line.
            let known = work.keys().find(|key| same_artifact(key, address));
            let key = known.unwrap_or(address).clone();
            let entry = work.entry(key).or_insert((None, ""));
            if let Some(status) = &artifact.status {
                entry.1 = status;
            }
        }
    }
    let cell = |text: &str| text.replace('|', "\\|").replace('\n', " ");
    let mut out =
        format!("\n{PLANS_HEADING}\n\n| Work | Status | Holder | Machine |\n|---|---|---|---|\n");
    for (address, (link, status)) in work {
        let not_ended = match address.split_once(':') {
            Some(("plan", _)) => matches!(status, "draft" | "ready" | "running"),
            Some(("discussion", _)) => matches!(status, "open" | "paused"),
            _ => false,
        };
        if !not_ended {
            continue;
        }
        let claim = view
            .claim_address(&address)
            .and_then(|claimed| view.artifacts.get(claimed))
            .and_then(|a| a.claim.as_ref());
        out.push_str(&format!(
            "| {} | {status} | {} | {} |\n",
            link.unwrap_or_else(|| cell(&address)),
            claim.map_or("-".to_owned(), |c| cell(&c.holder)),
            claim.map_or("-".to_owned(), |c| cell(&c.host)),
        ));
    }
    out
}

fn left_section(left: &[Named], printed: &BTreeMap<String, Oid>) -> String {
    if left.is_empty() {
        return String::new();
    }
    let mut out = format!("\n{LEFT_HEADING}\n\n| File | Why | Last printed |\n|---|---|---|\n");
    for Named { path, reason } in left {
        let link = path.strip_prefix("plans/").unwrap_or(path);
        let reason = reason.replace('|', "/").replace('\n', " ");
        let commit = printed.get(path).map_or("-", Oid::as_str);
        out.push_str(&format!("| [{path}]({link}) | {reason} | {commit} |\n"));
    }
    out
}

/// Writes the print into `checkout`: every recorded row's file, the archive moves and the index. One row that cannot
/// be written as it should is warned or left alone and stops no other.
fn render(
    trunk: &Trunk,
    checkout: &Path,
    tip: &Oid,
    on_trunk: &str,
    positions: &Positions,
) -> Result<Rendered, CategorisedRefusal> {
    let (view, texts) = backlog_host::print_record(&trunk.main, &trunk.writer)
        .map_err(|why| refused("print-record-unreadable", why))?;
    let order = backlog_host::value_order(&trunk.main, &view);
    let files = row_files(trunk, checkout)?;
    // A marker nobody can read makes this a first print, as for the skip.
    let last = marker_line(on_trunk).filter(|_| marked(on_trunk).is_some());
    let mut rendered = Rendered::default();
    if last.is_none() {
        rendered.not_copied = files.values().filter(|f| f.verdict == "copied").count();
    }
    let mut changed = BTreeSet::new();
    let mut kept = BTreeMap::new();
    // Each file's base: the commit of the last print that accepted it. A file with none has no entry.
    let mut bases: BTreeMap<String, Oid> = BTreeMap::new();
    if last.is_some() {
        let format = trunk.repo.object_format();
        let print = last_print(trunk, tip)?;
        let then = tree(trunk, &print.commit)?;
        changed = changed_since(trunk, tip, &then)?;
        let under = changed_under(trunk, &print, &then)?;
        // The print's own list wins over the index on the trunk, which a hand can edit: a line taken out of that
        // frees no file, and another commit written in it moves no base.
        kept = left_in(on_trunk, format);
        kept.extend(left_in(&print.index, format));
        bases = then
            .into_keys()
            .map(|path| (path, print.commit.clone()))
            .collect();
        for (path, left) in &kept {
            match &left.printed {
                Some(commit) => bases.insert(path.clone(), commit.clone()),
                None => bases.remove(path),
            };
        }
        for (path, accepted) in under {
            changed.insert(path.clone());
            match accepted {
                // A file the print's list keeps holds that line's older base, set above.
                Some(commit) => {
                    if !kept.contains_key(&path) {
                        bases.insert(path, commit);
                    }
                }
                // In doubt: no older commit of the list stands in.
                None => {
                    bases.remove(&path);
                }
            }
        }
    }

    let mut held: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    for (path, file) in &files {
        match row_of(&view, path, file.id.as_deref()) {
            Some(id) => held.entry(id).or_default().push(path),
            None => {
                let reason = match (&file.id, &file.text) {
                    (Some(_), _) => "the record holds no such row".to_owned(),
                    (None, Err(why)) => why.clone(),
                    (None, Ok(_)) => "the file names no id in its frontmatter".to_owned(),
                };
                rendered.left_alone.push(Named {
                    path: path.clone(),
                    reason,
                });
            }
        }
    }

    // The files a hand changed whose text the record holds: they come back once their other changes are held too.
    let edited: BTreeMap<String, (String, Oid)> = held
        .iter()
        .filter_map(|(id, paths)| {
            let [path] = paths.as_slice() else {
                return None;
            };
            let touched = changed.contains(*path) || kept.contains_key(*path);
            let base = bases.get(*path)?;
            (touched && files[*path].verdict == "already")
                .then(|| ((*path).clone(), (id.clone(), base.clone())))
        })
        .collect();
    let taken_back = hand_changes_held(trunk, &view, &files, &edited);

    // Row id to the file the index links, and to the file this print may write.
    let mut linked: BTreeMap<String, String> = BTreeMap::new();
    let mut writable: BTreeMap<String, String> = BTreeMap::new();
    for (id, paths) in &held {
        // The archived file of a closed row, the open file of an open one.
        let wanted = if closed(&view.items[id]) {
            ARCHIVE
        } else {
            OPEN
        };
        let link = paths
            .iter()
            .find(|path| path.starts_with(wanted))
            .unwrap_or(&paths[0]);
        linked.insert(id.clone(), (*link).clone());
        let has_text = texts.get(id).is_some_and(TextRow::has_text);
        if let [path] = paths.as_slice() {
            let file = &files[*path];
            let untouched = !changed.contains(*path) && !kept.contains_key(*path);
            let may = file.id.is_some()
                && if file.stub {
                    last.is_none() || untouched
                } else if last.is_none() {
                    file.verdict == "already"
                } else {
                    has_text
                        && (untouched
                            || says_the_record(&view, id, file)
                            || taken_back.contains(*path))
                };
            if may {
                writable.insert(id.clone(), (*path).clone());
                continue;
            }
        }
        for path in paths {
            let file = &files[*path];
            let import = format!("`fgos backlog import {path}`");
            let reason = if paths.len() > 1 {
                format!("the row is in {} files", paths.len())
            } else if let Err(why) = &file.text {
                why.clone()
            } else if file.id.is_none() {
                "the file names no id in its frontmatter".to_owned()
            } else if last.is_none() && file.verdict == "broken" {
                file.detail.clone()
            } else if !has_text && !file.stub {
                format!("{NO_TEXT}: {import}")
            } else if let Some(before) = kept.get(*path) {
                before.reason.clone()
            } else if last.is_some() {
                format!("changed on main since the last print: {import}")
            } else {
                format!("its text differs from the record: {import}")
            };
            rendered.left_alone.push(Named {
                path: (*path).clone(),
                reason,
            });
        }
    }

    // The first print waits; its answer still names what it would leave alone.
    if rendered.not_copied > 0 {
        rendered
            .left_alone
            .retain(|named| files[&named.path].verdict != "copied");
        rendered.left_alone.sort_by(|a, b| a.path.cmp(&b.path));
        return Ok(rendered);
    }

    // A closed row whose archive place is taken stays where it is.
    let moves: BTreeMap<String, String> = archive_moves(&view, &writable)
        .into_iter()
        .filter(|moved| !files.contains_key(&moved.to))
        .map(|moved| (moved.id, moved.to))
        .collect();
    let blank = TextRow::default();
    for (id, item) in &view.items {
        let row = texts.get(id).unwrap_or(&blank);
        let (from, to) = match (writable.get(id), linked.contains_key(id)) {
            (Some(from), _) => (Some(from), moves.get(id).unwrap_or(from).clone()),
            (None, true) => continue,
            (None, false) => {
                let mut to = new_path(item);
                while files.contains_key(&to) {
                    to = format!("{}-row.md", to.trim_end_matches(".md"));
                }
                (None, to)
            }
        };
        let old = from.and_then(|from| files[from].text.as_deref().ok());
        let (text, warning) = printed_row(&view, id, row, old);
        if let Some(warning) = warning {
            rendered.warned.push(Named {
                path: to.clone(),
                reason: warning.to_owned(),
            });
        }
        linked.insert(id.clone(), to.clone());
        if from == Some(&to) && old == Some(text.as_str()) {
            continue;
        }
        let file = checkout.join(&to);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(write_failed)?;
        }
        std::fs::write(file, text).map_err(write_failed)?;
        if let Some(from) = from.filter(|from| **from != to) {
            std::fs::remove_file(checkout.join(from)).map_err(write_failed)?;
            rendered.writes.push(from.clone());
        }
        rendered.writes.push(to);
    }
    rendered.left_alone.sort_by(|a, b| a.path.cmp(&b.path));

    let paths = linked
        .iter()
        .filter_map(|(id, path)| Some((id.clone(), path.strip_prefix("plans/")?.to_owned())))
        .collect();
    let (discussions, plans) = portfolio::citing_of(checkout, &view);
    let mut index = render_index(&view, &paths, &discussions, &plans, &order)
        .map_err(|why| refused("print-index-failed", format!("{why:?}")))?;
    index.push_str(&running_section(&view, &discussions, &plans));
    index.push_str(&left_section(&rendered.left_alone, &bases));
    if rendered.writes.is_empty() && without_marker(on_trunk) == index {
        return Ok(rendered);
    }
    let at = fgos_identity::text::iso_utc_now();
    std::fs::write(
        checkout.join(INDEX),
        format!("{}\n{index}", marker(&at, tip, positions)),
    )
    .map_err(write_failed)?;
    rendered.writes.push(INDEX.to_owned());
    Ok(rendered)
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
    let own: BTreeSet<&String> = writes.iter().collect();
    baseline.dirty.retain(|(path, _)| !own.contains(path));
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
                Ok(Printed::Skipped(Skip::Behind(why.message)))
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
    // The files are read in groups: a print writes thousands, and this runs while the land holds the merge slot.
    let read = |at: &Oid, paths: &[String]| -> Result<Vec<PathValue>, String> {
        let mut values = Vec::with_capacity(paths.len());
        for group in paths.chunks(READ_GROUP) {
            let group: Vec<Vec<u8>> = group.iter().map(|p| p.clone().into_bytes()).collect();
            let read =
                Inspect::read_paths_at(&trunk.driver, &trunk.repo, at, &group, MAX_FILE_BYTES)
                    .map_err(|why| format!("read: {}", why.cause))?;
            values.extend(read.into_iter().map(|entry| entry.value));
        }
        if values.len() != paths.len() {
            return Err("the print's files cannot be read".to_owned());
        }
        Ok(values)
    };
    for (path, value) in change.writes.iter().zip(read(&tip, &change.writes)?) {
        if !matches!(value, PathValue::Blob(_)) {
            return Err(format!("{path} is not a file"));
        }
    }
    let mut twins = Vec::new();
    for path in &change.deletes {
        let twin = path
            .strip_prefix(OPEN)
            .map(|name| format!("{ARCHIVE}{name}"))
            .ok_or_else(|| format!("{path} is deleted and is not an open row"))?;
        if !written.contains(twin.as_str()) {
            return Err(format!("{path} is deleted with no archive twin"));
        }
        twins.push(twin);
    }
    let id_of = |value: &PathValue| match value {
        PathValue::Blob(bytes) => std::str::from_utf8(bytes)
            .ok()
            .and_then(backlog_host::id_of_file),
        _ => None,
    };
    let (was, now) = (read(base, &change.deletes)?, read(&tip, &twins)?);
    for (at, (path, twin)) in change.deletes.iter().zip(&twins).enumerate() {
        let id = id_of(&was[at]);
        if id.is_none() || id != id_of(&now[at]) {
            return Err(format!("{twin} does not carry the id of {path}"));
        }
    }
    Ok(())
}
