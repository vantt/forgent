//! Git component contracts and hardened repository inspection.
//!
//! Publication uses caller-held opaque holder-lock authority, hardened borrowed
//! children and a file WAL. There is no public raw-argv escape hatch.
pub mod common_dir_identity;
mod driver;
mod recovery;
mod restore;
pub use restore::{RestorePreview, RestoreRequest, RestoreResult};
mod land;
/// The merge slot of one target, held across a client's own work and a paths land (`fgos_land::land::with_target_slot`).
pub use land::MergeSlot;
pub use land::{
    root_dir, write_cachedir_tag, LandCandidate, LandEvidence, LandRequest, LandSession,
    CACHEDIR_TAG_SIGNATURE,
};
pub mod delete_guard;
mod families;
pub use families::{ref_family_of, RefFamily};
mod ref_drain;
pub use ref_drain::{drain_ref_chains, has_retired_chains, ref_lock, RefDrain};
pub mod incidents;
mod inspect;
pub mod invocation_root;
mod objects;
mod refs;
#[cfg(windows)]
mod windows_fs;
pub use refs::{acquire_checkout_custody, acquire_worktree_admin};
mod worktree;
pub use worktree::{
    DiscardedIgnored, IgnoredBytes, WorktreeCreate, WorktreeDelivery, WorktreeHandle, WorktreeIssue,
};
mod remote;
mod sequence;
mod walk_changes;
pub use walk_changes::{ChangedCommit, ChangedCommits, PathChange, Since, WalkChanges};
pub mod store_admission;
pub use inspect::*;
pub use remote::{RefMapping, RemoteRef};
pub use sequence::{sequence_ref, SequenceHome, SequencePush, SequenceTip};
mod publication;
mod repository_config;
pub mod repository_facts;
pub use publication::{HolderAuthority, PublicationPort, RemoteGrant};
pub use repository_config::{
    granted_fetch_mappings, obsolete_legacy_fetch_mapping, publication_fetch_mappings,
};
pub mod wal;
use driver::WalReader;
pub use driver::{main_checkout_root, plain_path, GitDriver, COMMIT_FOR_ENV};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ObjectFormat {
    Sha1,
    Sha256,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Oid(String);
impl Oid {
    pub fn parse(value: &str, format: ObjectFormat) -> std::result::Result<Self, InvalidInput> {
        let length = match format {
            ObjectFormat::Sha1 => 40,
            ObjectFormat::Sha256 => 64,
        };
        if value.len() != length
            || !value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(InvalidInput(
                "expected full lowercase object-format-aware OID",
            ));
        }
        Ok(Self(value.into()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct RefName(String);
impl RefName {
    /// Syntax only. Namespace grants and symbolic-ref refusal belong to the
    /// operation, and must be revalidated at the irreversible boundary.
    pub fn parse(value: &str) -> std::result::Result<Self, InvalidInput> {
        if !value.starts_with("refs/")
            || value.contains("..")
            || value.contains("@{")
            || value
                .bytes()
                .any(|b| b <= 32 || b == 127 || b"~^:?*[\\".contains(&b))
            || value.split('/').any(|s| {
                s.is_empty() || s.starts_with('.') || s.ends_with('.') || s.ends_with(".lock")
            })
        {
            return Err(InvalidInput("expected full literal ref name"));
        }
        Ok(Self(value.into()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidInput(pub &'static str);
impl std::fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for InvalidInput {}

/// Only the validated driver may construct a repository handle.
pub struct RepoHandle {
    // Present only on an operation-local checkout handle; inner None fences
    // all later commands if the post-hook refresh fails.
    checkout_config: Option<std::sync::Mutex<Option<driver::ConfigCache>>>,
    common_dir: PathBuf,
    trusted_main_root: PathBuf,
    object_format: ObjectFormat,
    git_dir: PathBuf,
    work_tree: Option<PathBuf>,
    layout: RepoLayout,
}
// Effective config can contain credentials; never include it in diagnostics.
impl std::fmt::Debug for RepoHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RepoHandle")
            .field("common_dir", &self.common_dir)
            .field("trusted_main_root", &self.trusted_main_root)
            .field("object_format", &self.object_format)
            .field("git_dir", &self.git_dir)
            .field("work_tree", &self.work_tree)
            .field("layout", &self.layout)
            .finish_non_exhaustive()
    }
}
impl RepoHandle {
    pub(crate) fn same_checkout(&self, other: &Self) -> bool {
        self.git_dir == other.git_dir
            && self.common_dir == other.common_dir
            && self.work_tree == other.work_tree
    }
    pub fn layout(&self) -> &RepoLayout {
        &self.layout
    }
    pub fn git_dir(&self) -> &std::path::Path {
        &self.git_dir
    }
    pub fn work_tree(&self) -> Option<&std::path::Path> {
        self.work_tree.as_deref()
    }
    pub fn common_dir(&self) -> &std::path::Path {
        &self.common_dir
    }
    pub fn trusted_main_root(&self) -> &std::path::Path {
        &self.trusted_main_root
    }
    pub fn object_format(&self) -> ObjectFormat {
        self.object_format
    }
}
/// One value per command, held briefly and never stored in a collection, so the size gap between the variants
/// costs nothing worth a heap allocation and an API change for every caller.
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum ResolveRepo {
    Repository(RepoHandle),
    NotARepository,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "oid", rename_all = "camelCase")]
pub enum ExpectedTip {
    Absent,
    Oid(Oid),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefValue {
    Absent,
    Direct(Oid),
    Symbolic(RefName),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResultCode {
    Unchanged,
    Committed,
    Busy,
    Stale,
    Refused,
    Failed,
    CommittedButContractViolation,
    RemoteOutcomeUnknown,
    RecoveryRequired,
    Superseded,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Receipt {
    pub operation_id: String,
    pub request_digest: String,
    pub local_effect: LocalEffect,
    pub checkout: Checkout,
    pub durability: Durability,
    pub remote: Remote,
    pub consumer_settlement: ConsumerSettlement,
    pub attribution: Attribution,
    /// Facts that did not fail the operation, such as a compaction left for a later call.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LocalEffect {
    pub expected: ExpectedTip,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_oid: Option<Oid>,
    pub observed_tip: ExpectedTip,
    /// Distinct from attribution: equality cannot establish a CAS winner.
    pub publication_state: PublicationState,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PublicationState {
    NotPublished,
    CurrentlyAtCandidate,
    CasObservedSuccessful,
    Unknown,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Checkout {
    NotApplicable,
    Pending,
    Reconciled,
    RecoveryRequired,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Durability {
    pub level: DurabilityLevel,
    pub capability_evidence: Vec<String>,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DurabilityLevel {
    ProcessCrash,
    StableMedia,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Remote {
    NotRequested,
    Acknowledged,
    Unknown,
    Rejected,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConsumerSettlement {
    NotOwnedByGit,
}
pub use wal::Attribution;

#[derive(Debug)]
pub struct OperationError {
    pub code: ResultCode,
    pub cause: String,
    pub retryable: bool,
    pub operation_id: Option<String>,
    pub receipt: Option<Box<Receipt>>,
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    /// Bounded original stderr; hook-bearing commits retain it verbatim (G-062).
    pub stderr: Vec<u8>,
    pub detail: Option<Box<serde_json::Value>>,
}
pub type Result<T> = std::result::Result<T, OperationError>;

/// The one constructor of an `OperationError`; every other one names its code.
pub(crate) fn classified(code: ResultCode, cause: impl std::fmt::Display) -> OperationError {
    OperationError {
        code,
        cause: cause.to_string(),
        retryable: false,
        operation_id: None,
        receipt: None,
        exit_code: None,
        signal: None,
        stderr: vec![],
        detail: None,
    }
}
pub(crate) fn failure(cause: impl std::fmt::Display) -> OperationError {
    classified(ResultCode::Refused, cause)
}
pub(crate) fn failed(cause: impl std::fmt::Display) -> OperationError {
    classified(ResultCode::Failed, cause)
}
pub(crate) fn recovery(cause: impl std::fmt::Display) -> OperationError {
    classified(ResultCode::RecoveryRequired, cause)
}
pub(crate) fn stale(cause: impl std::fmt::Display) -> OperationError {
    classified(ResultCode::Stale, cause)
}
pub(crate) fn busy(cause: impl std::fmt::Display) -> OperationError {
    OperationError {
        retryable: true,
        ..classified(ResultCode::Busy, cause)
    }
}
impl OperationError {
    /// Free text that explains a cause belongs in `detail`, never in the cause.
    pub(crate) fn with_diagnostic(mut self, text: impl std::fmt::Display) -> Self {
        let mut detail = match self.detail.take().map(|d| *d) {
            Some(serde_json::Value::Object(map)) => map,
            _ => Default::default(),
        };
        detail.insert("diagnostic".into(), text.to_string().into());
        self.detail = Some(Box::new(detail.into()));
        self
    }
}
/// Every port names a WAL failure the same way: a refusal for a request that
/// cannot proceed, recovery-required for a log that cannot be trusted, with
/// the diagnostic text in `detail` and never in the cause.
impl From<wal::WalError> for OperationError {
    fn from(e: wal::WalError) -> Self {
        use wal::WalError::*;
        let code = match e {
            Busy
            | OperationIdConflict
            | Untrusted
            | Renumbered(_)
            | UnsafePath(_)
            | Unsupported
            | PublicationBorrowUnavailable
            | RecordTooLarge => ResultCode::Refused,
            Io(_) | Corrupt(_) | FenceMissing | RecoveryRequired => ResultCode::RecoveryRequired,
        };
        let named = classified(code, e.cause());
        match e.diagnostic() {
            Some(text) => named.with_diagnostic(text),
            None => named,
        }
    }
}

/// A journal a door cannot read is `git-wal-unreadable`. A renumbered disk keeps its own code and the text
/// that names both identities and the repair.
pub(crate) fn unreadable(e: wal::WalError) -> OperationError {
    match e {
        wal::WalError::Renumbered(_) => e.into(),
        _ => recovery("git-wal-unreadable"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    Blob,
    Tree,
    Commit,
    Tag,
}
#[derive(Debug)]
pub struct TreeEntry {
    pub name: Vec<u8>,
    pub mode: u32,
    pub oid: Oid,
}
#[derive(Debug)]
pub struct Identity {
    pub name: String,
    pub email: String,
}
/// Dates are mandatory caller inputs, never implicitly supplied by the clock.
#[derive(Debug)]
pub struct CommitInput {
    pub tree: Oid,
    pub parents: Vec<Oid>,
    pub author: Identity,
    pub committer: Identity,
    pub author_date: String,
    pub committer_date: String,
    pub message: Vec<u8>,
}
#[derive(Debug)]
pub struct WalkBounds {
    pub max_commits: usize,
    pub max_bytes: usize,
}
/// Where an unfinished walk stands. It carries what the walk has seen, so handing it back costs nothing; a caller
/// that must send it elsewhere takes its bytes, which grow with the walk and are bounded.
#[derive(Debug)]
pub struct WalkCursor(pub(crate) driver::CommitCursor);
#[derive(Debug)]
pub struct WalkCommit {
    pub oid: Oid,
    pub parents: Vec<Oid>,
    pub tree: Oid,
}
#[derive(Debug)]
pub struct WalkPage {
    pub commits: Vec<WalkCommit>,
    pub next_cursor: Option<WalkCursor>,
    pub complete: bool,
}
#[derive(Debug)]
pub enum ReadObject {
    Present { kind: ObjectType, bytes: Vec<u8> },
    Missing,
}
#[derive(Debug)]
pub enum PushOutcome {
    Accepted,
    RejectedNonFastForward { advertised_tip: Option<Oid> },
    RejectedOther { reason: String },
    RemoteOutcomeUnknown,
}
#[derive(Debug)]
pub struct PushResult {
    pub receipt: Receipt,
    pub refs: Vec<(RefName, PushOutcome)>,
}

/// Typed publication contract. PublicationPort implements it under the caller's
/// opaque event-seal authority and the signed §4/§10 WAL protocol.
pub trait Publication: Inspect {
    fn write_blob(&self, repo: &RepoHandle, bytes: &[u8]) -> Result<Oid>;
    fn write_tree(&self, repo: &RepoHandle, entries: &[TreeEntry]) -> Result<Oid>;
    fn write_commit(&self, repo: &RepoHandle, input: &CommitInput) -> Result<Oid>;
    fn read_ref(&self, repo: &RepoHandle, name: &RefName) -> Result<RefValue>;
    fn read_object(
        &self,
        repo: &RepoHandle,
        oid: &Oid,
        expected_type: ObjectType,
    ) -> Result<ReadObject>;
    fn compare_and_swap(
        &self,
        repo: &RepoHandle,
        name: &RefName,
        expected: &ExpectedTip,
        next: &ExpectedTip,
        operation_id: &str,
    ) -> Result<Receipt>;
    fn fetch_refs(&self, repo: &RepoHandle, remote: &str, refspecs: &[String]) -> Result<Receipt>;
    fn push_refs(
        &self,
        repo: &RepoHandle,
        remote: &str,
        refs: &[(RefName, RefName)],
    ) -> Result<PushResult>;
}
#[derive(Debug)]
pub struct ConfigFact {
    pub value: Vec<u8>,
    pub origin: PathBuf,
}
#[derive(Debug, Clone)]
pub struct FloorProbe {
    pub name: String,
    pub passed: bool,
    pub evidence: String,
}
#[derive(Debug, Clone)]
pub struct GitFloorVerdict {
    pub version: String,
    pub minimum: String,
    pub supported: bool,
    pub probes: Vec<FloorProbe>,
}
#[derive(Debug)]
pub struct FetchMappingProvenance {
    pub operation_id: String,
    pub remote_url: String,
    pub refspecs: Vec<String>,
}

pub trait Inspect {
    fn resolve_head(&self, repo: &RepoHandle) -> Result<HeadFact>;
    fn list_tree(
        &self,
        repo: &RepoHandle,
        revision: &Oid,
        prefix: &[u8],
        cursor: Option<TreeCursor>,
        max_entries: usize,
    ) -> Result<TreePage>;

    fn list_refs(
        &self,
        repo: &RepoHandle,
        prefixes: &[RefPrefix],
        cursor: Option<RefCursor>,
        max_entries: usize,
    ) -> Result<RefPage>;
    fn read_paths_at(
        &self,
        repo: &RepoHandle,
        revision: &Oid,
        paths: &[Vec<u8>],
        max_blob_bytes: usize,
    ) -> Result<Vec<PathRead>>;
    /// `read_paths_at` for several revisions through one object-database
    /// process: element `i` of the result answers `reads[i]`. A missing or
    /// non-commit-or-tree root is refused exactly as the single read refuses it.
    fn read_paths_at_many(
        &self,
        repo: &RepoHandle,
        reads: &[(Oid, Vec<Vec<u8>>)],
        max_blob_bytes: usize,
    ) -> Result<Vec<Vec<PathRead>>>;

    fn walk_commits(
        &self,
        repo: &RepoHandle,
        tips: &[Oid],
        stop: &[Oid],
        cursor: Option<WalkCursor>,
        bounds: WalkBounds,
    ) -> Result<WalkPage>;
    fn configured_fetch_refspecs(&self, repo: &RepoHandle, remote: &str)
        -> Result<Vec<ConfigFact>>;
    fn push_refspecs(&self, repo: &RepoHandle, remote: &str) -> Result<Vec<ConfigFact>>;
    /// Effective URL, with credentials redacted by the future driver.
    fn remote_url(&self, repo: &RepoHandle, remote: &str) -> Result<String>;
    fn machine_id(&self, repo: &RepoHandle) -> Result<Option<ConfigFact>>;
    fn git_floor_verdict(&self) -> Result<GitFloorVerdict>;
    fn fetch_mapping_provenance(
        &self,
        repo: &RepoHandle,
        remote: &str,
    ) -> Result<Option<FetchMappingProvenance>>;
    fn resolve_repo(&self, path: &std::path::Path) -> Result<ResolveRepo>;
}
pub trait RepositoryConfig {
    fn ensure_hooks(
        &self,
        repo: &RepoHandle,
        owned_path: &std::path::Path,
        operation_id: &str,
    ) -> Result<HooksReport>;
    fn remove_owned_hooks_config(
        &self,
        repo: &RepoHandle,
        owned_path: &std::path::Path,
        operation_id: &str,
    ) -> Result<HooksReport>;
    fn ensure_fetch_mapping(
        &self,
        repo: &RepoHandle,
        remote: &str,
        refspecs: &[String],
        operation_id: &str,
    ) -> Result<Receipt>;
}

/// Repository-owned compatibility features; none grants implicit network access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoLayout {
    pub refs: RefStorage,
    pub shallow: bool,
    pub alternates: bool,
    pub promisor: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefStorage {
    Files,
    Reftable,
}

/// Literal byte prefix, never a Git glob. A trailing slash selects a namespace.
#[derive(Debug, Clone)]
pub struct RefPrefix(String);
impl RefPrefix {
    pub fn parse(value: &str) -> std::result::Result<Self, InvalidInput> {
        RefName::parse(value.trim_end_matches('/'))?;
        Ok(Self(value.into()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
#[derive(Debug, Clone)]
pub struct RefCursor {
    pub(crate) binding: Vec<String>,
    pub(crate) after: String,
}
#[derive(Debug)]
pub struct RefEntry {
    pub name: RefName,
    pub value: RefValue,
}
#[derive(Debug)]
pub struct RefPage {
    pub entries: Vec<RefEntry>,
    /// The returned entry that HEAD names, when HEAD is attached to a direct branch (`refs/heads/`) that
    /// this page returned. HEAD is read once by the listing's own child, so this name and that
    /// entry's value are one observation; `None` (detached, unborn, or not listed) says nothing.
    pub head: Option<RefName>,
    pub complete: bool,
    pub next_cursor: Option<RefCursor>,
}
#[derive(Debug)]
pub enum PathValue {
    Blob(Vec<u8>),
    Absent,
    NotABlob(ObjectType),
    Error(OperationError),
}
#[derive(Debug)]
pub struct PathRead {
    pub path: Vec<u8>,
    pub value: PathValue,
}

/// Checked-out commit and symbolic target belong to this handle's worktree.
#[derive(Debug)]
pub enum HeadFact {
    Attached { target: RefName, commit: Oid },
    Detached { commit: Oid },
    Unborn { target: RefName },
}
#[derive(Debug, Clone)]
pub struct TreeCursor {
    pub(crate) revision: Oid,
    pub(crate) prefix: Vec<u8>,
    pub(crate) after: Vec<u8>,
}
impl TreeCursor {
    /// A transport resumes the same query from the last path it was given;
    /// the listing still refuses a cursor of another revision or prefix.
    pub fn resume(revision: &Oid, prefix: &[u8], after: Vec<u8>) -> Self {
        Self {
            revision: revision.clone(),
            prefix: prefix.to_vec(),
            after,
        }
    }
    pub fn after(&self) -> &[u8] {
        &self.after
    }
}
#[derive(Debug)]
pub struct ListedTreeEntry {
    pub path: Vec<u8>,
    pub mode: u32,
    pub kind: ObjectType,
    pub oid: Oid,
}
#[derive(Debug)]
pub struct TreePage {
    pub entries: Vec<ListedTreeEntry>,
    pub complete: bool,
    pub next_cursor: Option<TreeCursor>,
}

/// Versions of the public Git contracts, independent of package release versions.
pub fn contract_versions() -> serde_json::Value {
    serde_json::json!({"gitPort": 1, "receipt": 1, "walRecord": 1})
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

mod scoped_commit;
pub use scoped_commit::{CommitBaseline, CommitRequest, CommitResult};
/// Literal Git path, independent of the declaration grammar. JSON strings
/// round-trip UTF-8, including star, tab and newline; staging uses NUL input.
pub(crate) fn literal_repo_path(path: &str) -> Result<()> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\0')
        || path
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..")
    {
        return Err(failure("invalid-literal-path"));
    }
    Ok(())
}
/// Exact scope spelling suitable for literal path staging or a resolver grant.
pub(crate) fn fgos_scope_literal(path: &str) -> Result<()> {
    if fgos_write_scope::canonicalize(path).map_err(failure)? != path
        || path.contains('*')
        || path.chars().any(char::is_control)
    {
        return Err(failure("unscopable-conflict-path"));
    }
    Ok(())
}

mod sync;
pub use sync::SyncResult;

mod native_lock;
pub use native_lock::{NativeLockArtifact, NativeLockReport};
pub use repository_config::HooksReport;

/// The one place a git mutation asks for flushed bytes. `-c` beats repository
/// and global configuration, so a `core.fsyncMethod=writeout-only` setting
/// cannot turn a durable write into one that never reaches stable storage.
pub(crate) fn durable_args<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut all = vec!["-c", "core.fsync=all", "-c", "core.fsyncMethod=fsync"];
    all.extend_from_slice(args);
    all
}
