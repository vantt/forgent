//! Where the body of a version 3 `mailbox.message-sent` lives on the receiving machine: one blob,
//! named by the body's sha256, in the tree of the tip of the sender machine's mail-body ref as this
//! clone mirrors it (`refs/fgos/remotes/<remote>/mail-bodies/<machine>`). The read goes through the
//! Git driver's ref and path reads, the same door the Store reads through; the mirror is
//! never part of the Store.
//!
//! The mirror is filled by [`fetch`], which the sync child runs after the Store sync and
//! before ingest: events first, then bodies, so a header never waits on a body that the same sync
//! could have brought.
use fgos_git::{
    CommitInput, ExpectedTip, HolderAuthority, Identity, Inspect, ObjectType, Oid, OperationError,
    PathValue, Publication, PublicationPort, RefFamily, RefName, RefValue, Remote, RemoteGrant,
    RepoHandle, ResultCode, TreeEntry,
};
use fgos_holder_lock::{Acquire, Handle, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::mailbox_remote::{ago, WIRE_MAX_BODY_BYTES};
use super::store_host::{self, StoreClone};

/// What the mirror holds for one mail header.
#[derive(Debug, PartialEq, Eq)]
pub enum Resolved {
    /// The blob is there and its bytes are the body the header signed.
    Body(String),
    /// The ref or the blob is absent: only the header is left.
    Expired,
    /// A blob is there but is not the body the header names.
    Malformed,
}

/// The mailbox's own ref family: one ref per machine, which its owner resets to a new root. Local writes of it are
/// made holding `mail-body-ref`; earlier releases made them holding `event-seal`.
pub const FAMILY: RefFamily = RefFamily {
    retired_lock: Some("event-seal"),
    remote: true,
    remote_replace: true,
    ..RefFamily::local("refs/fgos/mail-bodies/", "mail-body-ref")
};
const FAMILIES: &[RefFamily] = &[FAMILY];

/// The one writer id of every transfer on this machine's mail-body ref, fetch and push alike. A
/// transfer left half done is recovered only under the writer that began it, so it is named for the
/// ref, never for the operation, and never varies.
pub(crate) const BODY_WRITER: &str = "mailbox-body";

/// Whether this sync brought the mail-body mirrors up to date after its event fetch. A header whose
/// body is absent is expired only after a [`BodyFetch::Fetched`]; otherwise nothing is known about
/// the body and the header is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyFetch {
    Fetched,
    /// Why the mirrors were not fetched.
    NotFetched(String),
}

/// Fetches the mail-body mirrors of `remote` into the clone `main` is in. Call it only after the
/// Store sync of the same run returned. The transfer holds no lock.
pub fn fetch(main: &Path, remote: &str) -> BodyFetch {
    match try_fetch(main, remote) {
        Ok(()) => BodyFetch::Fetched,
        Err(why) => BodyFetch::NotFetched(why),
    }
}

fn try_fetch(main: &Path, remote: &str) -> Result<(), String> {
    let clone = open_clone(main, None)?;
    // The mapping the clone needs is the granted one the Store sync does not require; a clone
    // that has not run `fgos doctor --fix` again lacks it, and nothing is fetched without it.
    let mapping = FAMILY.fetch_mapping(remote);
    let configured = clone
        .driver
        .configured_fetch_refspecs(&clone.repo, remote)
        .map_err(|e| format!("fetch mapping read: {e:?}"))?;
    if !configured
        .iter()
        .any(|fact| fact.value == mapping.as_bytes())
    {
        return Err("the mail-body fetch mapping is not installed; run doctor --fix".into());
    }
    let (_, grant) = body_remote(&clone, remote)?;
    mirror_bodies(&clone, &grant)
}

/// The clone of `main`, whose driver carries this family; `timeout` bounds each of its transfers.
fn open_clone(main: &Path, timeout: Option<Duration>) -> Result<StoreClone, String> {
    let clone = store_host::clone_at(main)?.ok_or_else(|| "not a repository".to_owned())?;
    let mut driver = clone.driver.with_ref_families(FAMILIES);
    if let Some(timeout) = timeout {
        driver = driver.with_transfer_timeout(timeout);
    }
    Ok(StoreClone { driver, ..clone })
}

/// This machine's mail-body ref and the pinned remote it is sent to, with every record an earlier release made of
/// the ref under its retired lock finished first: such a record would refuse the next operation of the ref.
fn body_remote(clone: &StoreClone, remote: &str) -> Result<(RefName, RemoteGrant), String> {
    if !fgos_identity::machine::valid_machine_id(&clone.machine) {
        return Err("this machine id is not a ref component".into());
    }
    let reference = RefName::parse(&format!("{}{}", FAMILY.prefix, clone.machine))
        .map_err(|e| e.to_string())?;
    let pinned_url = fgos_store_open::refspec::pinned_url(&clone.driver, &clone.repo, remote)
        .map_err(|e| e.to_string())?;
    let retired = fgos_store_open::publication_lock(&clone.layout.common_dir).path;
    let failed = |e: OperationError| format!("body transfer recovery: {e:?}");
    if fgos_git::has_retired_chains(&clone.repo, FAMILIES, &reference, &retired).map_err(failed)? {
        fgos_git::drain_ref_chains(
            &clone.driver,
            &clone.repo,
            FAMILIES,
            &retired,
            Some(&reference),
            millis(LOCK_WAIT),
        )
        .map_err(failed)?;
    }
    Ok((
        reference,
        RemoteGrant {
            name: remote.to_owned(),
            pinned_url,
        },
    ))
}

/// Runs one transfer, which holds no lock. Another process's transfer or local write of the same ref can be in its
/// way, and ends by itself: `attempt` is asked again, under a new operation id, until it does or the wait is over.
/// `Ok(None)` from `attempt` says a mirror moved while it was fetched.
fn transfer<T>(
    step: &str,
    mut attempt: impl FnMut(&str) -> Result<Option<T>, OperationError>,
) -> Result<T, String> {
    let started = std::time::Instant::now();
    loop {
        let id = format!(
            "mail-body-{step}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        );
        match attempt(&id) {
            Ok(Some(done)) => return Ok(done),
            Ok(None) if started.elapsed() < LOCK_WAIT => {}
            Ok(None) => return Err(format!("body {step}: the mirrors kept moving")),
            Err(e)
                if started.elapsed() < LOCK_WAIT
                    && matches!(e.code, ResultCode::RecoveryRequired | ResultCode::Busy) => {}
            Err(e) => return Err(format!("body {step}: {e:?}")),
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Mirrors every machine's mail-body ref.
fn mirror_bodies(clone: &StoreClone, grant: &RemoteGrant) -> Result<(), String> {
    transfer("fetch", |id| {
        clone
            .driver
            .fetch_family(&clone.repo, grant, &FAMILY, BODY_WRITER, id)
            .map(|done| done.then_some(()))
    })
}

/// Sends this machine's mail-body ref over the remote's, only while the remote still holds `expected`; `false` when
/// it holds something else now.
fn push_body_ref(
    clone: &StoreClone,
    grant: &RemoteGrant,
    reference: &RefName,
    expected: Option<&Oid>,
) -> Result<bool, String> {
    let receipt = transfer("push", |id| {
        clone
            .driver
            .push_replacing(&clone.repo, grant, reference, expected, BODY_WRITER, id)
            .map(Some)
    })?;
    match receipt.remote {
        Remote::Acknowledged => Ok(true),
        Remote::Rejected => Ok(false),
        other => Err(format!("mail body push not acknowledged: {other:?}")),
    }
}

/// Runs `work`, local ref work only, on a publication port bound to this machine's mail-body ref and
/// [`BODY_WRITER`], holding `mail-body-ref`.
fn on_body_ref<T>(
    clone: &StoreClone,
    reference: &RefName,
    work: impl FnOnce(&PublicationPort<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let resource = fgos_git::ref_lock(&clone.repo, FAMILIES, reference)
        .map_err(|e| format!("mail body lock: {e:?}"))?;
    let mut handle = take_lock(&resource, LOCK_WAIT)?;
    let done = (|| {
        let authority = HolderAuthority::new(
            &clone.repo,
            &mut handle,
            &resource.path,
            FAMILIES,
            reference.clone(),
            BODY_WRITER,
        )
        .map_err(|e| format!("{e:?}"))?;
        work(&PublicationPort::new(&clone.driver, authority))
    })();
    // A release that cannot be proven is reported, never ignored; the work's result stands.
    let released = fgos_holder_lock::release(handle);
    match (done, released) {
        (Err(why), _) => Err(why),
        (Ok(value), fgos_holder_lock::Release::Released { .. }) => Ok(value),
        (Ok(_), stuck) => Err(format!("mail-body-ref release: {stuck:?}")),
    }
}

/// How long local work on the body ref waits for its lock, and a transfer for another one of the same ref. A
/// rotation's push is bounded by [`PUSH_TIMEOUT`].
const LOCK_WAIT: Duration = Duration::from_secs(60);

fn millis(wait: Duration) -> u64 {
    u64::try_from(wait.as_millis()).unwrap_or(u64::MAX)
}

/// Takes the lock `resource`, waiting up to `wait` for another holder to release it.
fn take_lock(resource: &Resource, wait: Duration) -> Result<Handle, String> {
    match fgos_holder_lock::acquire(
        resource,
        Mode::Ex,
        Wait::Ms(millis(wait)),
        DEFAULT_KILL_WAIT_MS,
    ) {
        Acquire::Acquired(handle) => Ok(handle),
        other => Err(format!("{} not taken: {other:?}", resource.name)),
    }
}

/// What a body push may take. A send waits on it, so it is bounded well under the Remote port's
/// default; an acknowledgement that did not arrive in time refuses the send.
const PUSH_TIMEOUT: Duration = Duration::from_secs(30);

/// How often a send rebuilds its commit on a remote that moved under it: another send or a rotation of this machine.
const PUBLISH_ATTEMPTS: u32 = 4;

/// Stores `body` as one blob, named by its sha256, in the tree of this machine's mail-body ref and
/// pushes the ref to `remote`; `Ok` only after the remote acknowledged the push. `machine` is the
/// id the event will name as its sender: a receiver looks the blob up under that id, so a store
/// that names its refs otherwise is refused.
///
/// The push builds on what the remote holds: it first fetches the mail-body mirrors, and the new
/// commit's tree is the union of the mirror tip's tree, this clone's own tip's tree (bodies a
/// refused earlier push left only here) and the new blob, with the mirror tip as its parent. The
/// push is leased on that mirror tip, so a remote that moved since the fetch (another clone of the
/// same machine, a rotation) refuses it and nothing the remote holds is replaced. A body already
/// in the tree adds nothing but is pushed again, so a push that failed earlier is made up by the
/// next send of the same text.
pub fn publish(main: &Path, remote: &str, machine: &str, body: &str) -> Result<(), String> {
    let clone = open_clone(main, Some(PUSH_TIMEOUT))?;
    if clone.machine != machine {
        return Err(format!(
            "the store names this machine {}, not {machine}",
            clone.machine
        ));
    }
    let (reference, grant) = body_remote(&clone, remote)?;
    for _ in 0..PUBLISH_ATTEMPTS {
        mirror_bodies(&clone, &grant)?;
        let lease = on_body_ref(&clone, &reference, |port| {
            stage_body(&clone, port, &reference, remote, body)
        })?;
        if push_body_ref(&clone, &grant, &reference, lease.as_ref())? {
            return Ok(());
        }
    }
    Err("mail body push not acknowledged: Rejected".into())
}

/// Sets the own ref to a commit that holds `body` on top of what the mirror and the own ref hold, and answers the
/// mirror tip it was built on, which the push is leased on.
fn stage_body(
    clone: &StoreClone,
    port: &PublicationPort<'_>,
    reference: &RefName,
    remote: &str,
    body: &str,
) -> Result<Option<Oid>, String> {
    let repo = &clone.repo;
    let failed = |what: &str, e: &dyn std::fmt::Debug| format!("{what}: {e:?}");
    let base = read_base(clone, port, reference, remote)?;
    let mut entries = base.entries;
    let name = sha256_hex(body.as_bytes()).into_bytes();
    if !entries.iter().any(|e| e.name == name) {
        let blob = port
            .write_blob(repo, body.as_bytes())
            .map_err(|e| failed("mail body write", &e))?;
        entries.push(TreeEntry {
            name,
            mode: 0o100644,
            oid: blob,
        });
    }
    let next = if entries.len() > base.mirrored {
        let tree = port
            .write_tree(repo, &entries)
            .map_err(|e| failed("mail body tree write", &e))?;
        let parents = base.mirror.iter().cloned().collect();
        Some(write_root(port, repo, tree, parents)?)
    } else {
        // Everything is on the mirror already: the own ref only has to stand on it.
        base.mirror.clone()
    };
    if let Some(next) = next.filter(|next| base.own.as_ref() != Some(next)) {
        move_ref(port, repo, reference, &base.expected, next)?;
    }
    Ok(base.mirror)
}

/// What a body fetch left to build on: the remote's tip as mirrored, this clone's own tip, and the
/// union of their trees.
struct Base {
    mirror: Option<Oid>,
    own: Option<Oid>,
    /// The own ref's current value, for the compare-and-swap that moves it.
    expected: ExpectedTip,
    /// The blobs of the mirror tip's tree, then those of the own tip's tree that it lacks (bodies a
    /// refused earlier push left only here).
    entries: Vec<TreeEntry>,
    /// How many of `entries` the mirror tip already holds.
    mirrored: usize,
}

/// Reads the tips and trees a new commit builds on, as the last mirroring left them.
fn read_base(
    clone: &StoreClone,
    port: &PublicationPort<'_>,
    reference: &RefName,
    remote: &str,
) -> Result<Base, String> {
    let repo = &clone.repo;
    let failed = |what: &str, e: &dyn std::fmt::Debug| format!("{what}: {e:?}");
    let mirror = clone
        .driver
        .resolve_commit_ref(repo, &mirror_ref(remote, &clone.machine))
        .map_err(|e| failed("mail body mirror read", &e))?;
    let (own, expected) = match port
        .read_ref(repo, reference)
        .map_err(|e| failed("mail body ref read", &e))?
    {
        RefValue::Direct(tip) => (Some(tip.clone()), ExpectedTip::Oid(tip)),
        RefValue::Absent => (None, ExpectedTip::Absent),
        RefValue::Symbolic(_) => return Err("the mail-body ref is symbolic".into()),
    };
    let (entries, mirrored) = union_entries(clone, mirror.as_ref(), own.as_ref())?;
    Ok(Base {
        mirror,
        own,
        expected,
        entries,
        mirrored,
    })
}

/// The blobs of the mirror tip's tree followed by those of the own tip's tree the first lacks, and
/// how many the mirror tip holds.
fn union_entries(
    clone: &StoreClone,
    mirror: Option<&Oid>,
    own: Option<&Oid>,
) -> Result<(Vec<TreeEntry>, usize), String> {
    let mut entries = match mirror {
        Some(tip) => tree_entries(clone, tip)?,
        None => Vec::new(),
    };
    let mirrored = entries.len();
    if let Some(tip) = own {
        for entry in tree_entries(clone, tip)? {
            if !entries.iter().any(|e| e.name == entry.name) {
                entries.push(entry);
            }
        }
    }
    Ok((entries, mirrored))
}

/// A commit of the mail-body ref over `tree`, dated now, with the identity every body commit carries.
fn write_root(
    port: &PublicationPort<'_>,
    repo: &RepoHandle,
    tree: Oid,
    parents: Vec<Oid>,
) -> Result<Oid, String> {
    let identity = || Identity {
        name: "fgOS Mailbox".into(),
        email: "mailbox@fgos.invalid".into(),
    };
    let date = format!("{} +0000", now_secs());
    port.write_commit(
        repo,
        &CommitInput {
            tree,
            parents,
            author: identity(),
            committer: identity(),
            author_date: date.clone(),
            committer_date: date,
            message: b"mail bodies".to_vec(),
        },
    )
    .map_err(|e| format!("mail body commit: {e:?}"))
}

/// Moves the own mail-body ref from `expected` to `next`.
fn move_ref(
    port: &PublicationPort<'_>,
    repo: &RepoHandle,
    reference: &RefName,
    expected: &ExpectedTip,
    next: Oid,
) -> Result<(), String> {
    let operation = format!("mail-body-{}-{}", std::process::id(), next.as_str());
    port.compare_and_swap(
        repo,
        reference,
        expected,
        &ExpectedTip::Oid(next),
        &operation,
    )
    .map_err(|e| {
        // A refusal that names another operation is a record in the way; say how to finish it.
        let clear = if e.operation_id.as_deref().is_some_and(|id| id != operation) {
            "; run `fgos internal git drain-ref-chains`, which finishes the record or says why it stays"
        } else {
            ""
        };
        format!("mail body ref update: {e:?}{clear}")
    })?;
    // Compacted at once: a finished record kept under this lock would stop a release that binds another.
    port.release_pin_and_compact(repo, &operation)
        .map(|_| ())
        .map_err(|e| format!("mail body ref update: {e:?}"))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// How long a blob with no mail that names it is spared after the newest commit of the ref. A
/// send pushes its body before it appends the event, so a blob may lead its header by a moment; a
/// blob still without one after this long is the leftover of a send that never recorded.
const ORPHAN_GRACE_SECS: u64 = 600;

/// What a rotation did.
#[derive(Debug, PartialEq, Eq)]
pub enum Rotation {
    /// Every body kept is younger than the lifetime: nothing to cut.
    Idle,
    Rotated {
        kept: usize,
        dropped: usize,
    },
}

/// A rotation's new root, built and set as the own ref but not yet pushed.
#[derive(Debug)]
struct Staged {
    kept: usize,
    dropped: usize,
    /// The mirror tip the root was built on, which the push is leased on.
    lease: Option<Oid>,
}

/// The age rule of a rotation: `sent` names each body's send time (see
/// `mailbox_remote::body_sent_times`), `lifetime_secs` is how long a body is kept.
pub struct Retention<'a> {
    pub sent: &'a BTreeMap<String, u64>,
    pub now_secs: u64,
    pub lifetime_secs: u64,
}

impl Retention<'_> {
    /// Splits `entries` into those kept and the count dropped. A body is kept while the mail that
    /// names it was sent less than the lifetime ago. A body no mail names is dropped once
    /// `orphans_expired`, otherwise kept for now.
    fn split(&self, entries: Vec<TreeEntry>, orphans_expired: bool) -> (Vec<TreeEntry>, usize) {
        let total = entries.len();
        let kept: Vec<TreeEntry> = entries
            .into_iter()
            .filter(|e| {
                match std::str::from_utf8(&e.name)
                    .ok()
                    .and_then(|n| self.sent.get(n))
                {
                    Some(sent) => self.now_secs.saturating_sub(*sent) < self.lifetime_secs,
                    None => !orphans_expired,
                }
            })
            .collect();
        let dropped = total - kept.len();
        (kept, dropped)
    }
}

/// The newest commit time among `tips`, in seconds; 0 when there is none.
fn newest_commit_secs(clone: &StoreClone, tips: &[Option<&Oid>]) -> Result<u64, String> {
    let mut newest = 0;
    for tip in tips.iter().flatten() {
        let time = clone
            .driver
            .commit_time(&clone.repo, tip)
            .map_err(|e| format!("mail body commit time: {e:?}"))?;
        newest = newest.max(u64::try_from(time).unwrap_or(0));
    }
    Ok(newest)
}

/// What `retention` keeps of the union of `mirror`'s and `own`'s trees.
fn retained(
    clone: &StoreClone,
    mirror: Option<&Oid>,
    own: Option<&Oid>,
    retention: &Retention<'_>,
) -> Result<(Vec<TreeEntry>, usize), String> {
    let (entries, _) = union_entries(clone, mirror, own)?;
    let newest = newest_commit_secs(clone, &[mirror, own])?;
    let orphans_expired = retention.now_secs.saturating_sub(newest) >= ORPHAN_GRACE_SECS;
    Ok(retention.split(entries, orphans_expired))
}

/// Resets this machine's mail-body ref on `remote` to a new root commit whose tree holds only the
/// bodies `retention` keeps, when it would drop at least one. Every body in the ref is in its tip's
/// tree (a push only adds), so a body older than the lifetime is cut by the first rotation after it
/// ages; the new root has no parent, so the dropped blobs are no longer reachable from the ref.
///
/// The root is built on what a fresh fetch of the mirrors brought, never on a copy of an earlier
/// look, and pushed under the lease on that mirror tip: a remote that moved since the fetch refuses
/// the push, nothing the remote holds is replaced, and the next sync tries again. The look before
/// the fetch reads the mirrors the sync's own body fetch just filled and takes no lock, so a sync
/// with nothing to cut costs no network call.
pub fn rotate(main: &Path, remote: &str, retention: &Retention<'_>) -> Result<Rotation, String> {
    let clone = open_clone(main, Some(PUSH_TIMEOUT))?;
    let resolve = |name: String| {
        clone
            .driver
            .resolve_commit_ref(&clone.repo, &name)
            .map_err(|e| format!("mail body ref read: {e:?}"))
    };
    let mirror = resolve(mirror_ref(remote, &clone.machine))?;
    let own = resolve(format!("{}{}", FAMILY.prefix, clone.machine))?;
    if retained(&clone, mirror.as_ref(), own.as_ref(), retention)?.1 == 0 {
        return Ok(Rotation::Idle);
    }
    let (reference, grant) = body_remote(&clone, remote)?;
    mirror_bodies(&clone, &grant)?;
    let staged = on_body_ref(&clone, &reference, |port| {
        stage_rotation(&clone, port, &reference, remote, retention)
    })?;
    match staged {
        None => Ok(Rotation::Idle),
        Some(staged) => {
            if !push_body_ref(&clone, &grant, &reference, staged.lease.as_ref())? {
                return Err("mail body push not acknowledged: Rejected".into());
            }
            Ok(Rotation::Rotated {
                kept: staged.kept,
                dropped: staged.dropped,
            })
        }
    }
}

/// Builds the new root from what the mirrors hold and sets the own ref to it; `None` when the
/// mirrored state has nothing to cut.
fn stage_rotation(
    clone: &StoreClone,
    port: &PublicationPort<'_>,
    reference: &RefName,
    remote: &str,
    retention: &Retention<'_>,
) -> Result<Option<Staged>, String> {
    let repo = &clone.repo;
    let base = read_base(clone, port, reference, remote)?;
    let (kept, dropped) = retained(clone, base.mirror.as_ref(), base.own.as_ref(), retention)?;
    if dropped == 0 {
        return Ok(None);
    }
    let tree = port
        .write_tree(repo, &kept)
        .map_err(|e| format!("mail body tree write: {e:?}"))?;
    let root = write_root(port, repo, tree, Vec::new())?;
    move_ref(port, repo, reference, &base.expected, root)?;
    Ok(Some(Staged {
        kept: kept.len(),
        dropped,
        lease: base.mirror,
    }))
}

/// What this machine's own mail-body ref holds, read from the clone without the network.
#[derive(Debug, PartialEq, Eq)]
pub struct Held {
    pub count: usize,
    /// When the oldest body whose mail is known was sent, in seconds.
    pub oldest_sent_secs: Option<u64>,
    /// Bodies no mail names.
    pub unnamed: usize,
}

impl Held {
    /// The `fgos mailbox status` line for a machine whose `bodyRef` is on: how many bodies its ref
    /// keeps and how old the oldest is, by the send time of the mail that names it.
    pub fn text(&self, now_secs: u64, lifetime_secs: u64) -> String {
        let head = "cross-machine: mail bodies are kept in this machine's mail-body ref (mailbox.remote.bodyRef is on)";
        if self.count == 0 {
            return format!("{head}; none kept");
        }
        let oldest = match self.oldest_sent_secs {
            Some(sent) => format!(
                "the oldest was sent {} ago",
                ago(now_secs.saturating_sub(sent))
            ),
            None => "the age of none is known".to_owned(),
        };
        let unnamed = if self.unnamed > 0 && self.oldest_sent_secs.is_some() {
            format!(", {} with no mail that names it", self.unnamed)
        } else {
            String::new()
        };
        format!(
            "{head}; {} kept, {oldest}{unnamed}; a body is kept for {}",
            self.count,
            ago(lifetime_secs)
        )
    }
}

/// The bodies on this machine's own mail-body ref, dated by `sent`.
pub fn held(main: &Path, sent: &BTreeMap<String, u64>) -> Result<Held, String> {
    let clone = open_clone(main, None)?;
    let tip = clone
        .driver
        .resolve_commit_ref(
            &clone.repo,
            &format!("refs/fgos/mail-bodies/{}", clone.machine),
        )
        .map_err(|e| format!("mail body ref read: {e:?}"))?;
    let entries = match &tip {
        Some(tip) => tree_entries(&clone, tip)?,
        None => Vec::new(),
    };
    let times: Vec<u64> = entries
        .iter()
        .filter_map(|e| std::str::from_utf8(&e.name).ok().and_then(|n| sent.get(n)))
        .copied()
        .collect();
    Ok(Held {
        count: entries.len(),
        oldest_sent_secs: times.iter().min().copied(),
        unnamed: entries.len() - times.len(),
    })
}

/// The blobs of the flat tree of the commit `tip`; an entry that is not a blob is refused.
fn tree_entries(clone: &StoreClone, tip: &Oid) -> Result<Vec<TreeEntry>, String> {
    let failed = |e: &dyn std::fmt::Debug| format!("mail body tree read: {e:?}");
    let mut entries = Vec::new();
    let mut cursor = None;
    loop {
        let page = clone
            .driver
            .list_tree(&clone.repo, tip, b"", cursor, 10_000)
            .map_err(|e| failed(&e))?;
        for listed in page.entries {
            if listed.kind != ObjectType::Blob || listed.path.contains(&b'/') {
                return Err("the mail-body ref holds an entry that is not a blob".into());
            }
            entries.push(TreeEntry {
                name: listed.path,
                mode: listed.mode,
                oid: listed.oid,
            });
        }
        match page.next_cursor {
            Some(next) if !page.complete => cursor = Some(next),
            _ => return Ok(entries),
        }
    }
}

/// The mirror of `machine`'s mail-body ref in this clone, for fetch remote `remote`.
pub fn mirror_ref(remote: &str, machine: &str) -> String {
    format!("refs/fgos/remotes/{remote}/mail-bodies/{machine}")
}

/// Reads bodies from the mirrors of one clone; opens the clone and resolves each machine's tip once.
pub struct BodyMirror<'a> {
    main: &'a Path,
    remote: &'a str,
    clone: Option<Option<StoreClone>>,
    tips: BTreeMap<String, Option<Oid>>,
}

impl<'a> BodyMirror<'a> {
    pub fn new(main: &'a Path, remote: &'a str) -> Self {
        Self {
            main,
            remote,
            clone: None,
            tips: BTreeMap::new(),
        }
    }

    /// The body `hash` names in `machine`'s mirror, checked against `hash` and `bytes`. An `Err`
    /// is a Git read that failed, never a verdict on the mail.
    pub fn resolve(&mut self, machine: &str, hash: &str, bytes: u64) -> Result<Resolved, String> {
        if !fgos_identity::machine::valid_machine_id(machine) {
            return Ok(Resolved::Malformed);
        }
        if self.clone.is_none() {
            let opened = store_host::clone_at(self.main)?;
            self.clone = Some(opened);
        }
        let clone = self.clone.as_ref().and_then(Option::as_ref);
        let Some(clone) = clone else {
            return Ok(Resolved::Expired);
        };
        if !self.tips.contains_key(machine) {
            let tip = clone
                .driver
                .resolve_commit_ref(&clone.repo, &mirror_ref(self.remote, machine))
                .map_err(|e| format!("mail body mirror of {machine}: {e:?}"))?;
            self.tips.insert(machine.to_owned(), tip);
        }
        let Some(tip) = &self.tips[machine] else {
            return Ok(Resolved::Expired);
        };
        let read = clone
            .driver
            .read_paths_at(
                &clone.repo,
                tip,
                &[hash.as_bytes().to_vec()],
                WIRE_MAX_BODY_BYTES as usize,
            )
            .map_err(|e| format!("mail body read of {machine}: {e:?}"))?
            .pop();
        Ok(match read.map(|r| r.value) {
            Some(PathValue::Blob(blob)) => check(&blob, hash, bytes),
            None | Some(PathValue::Absent) => Resolved::Expired,
            Some(PathValue::NotABlob(_)) => Resolved::Malformed,
            Some(PathValue::Error(e)) if e.cause == "blob-too-large" => Resolved::Malformed,
            Some(PathValue::Error(e)) => {
                return Err(format!("mail body read of {machine}: {}", e.cause))
            }
        })
    }
}

/// The sha256 of `bytes` as 64 lowercase hex digits: a body's `bodyHash` and the name of its blob.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `blob` is the body of a header that signed `hash` and `bytes`: same digest, same length, text.
pub fn check(blob: &[u8], hash: &str, bytes: u64) -> Resolved {
    if sha256_hex(blob) != hash || blob.len() as u64 != bytes {
        return Resolved::Malformed;
    }
    match std::str::from_utf8(blob) {
        Ok(text) => Resolved::Body(text.to_owned()),
        Err(_) => Resolved::Malformed,
    }
}

#[cfg(test)]
mod tests {
    use super::{check, mirror_ref, BodyMirror, Resolved};
    use sha2::{Digest, Sha256};
    use std::path::Path;
    use std::process::Command;

    fn hex(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn git(dir: &Path, args: &[&str], stdin: Option<&str>) -> String {
        use std::io::Write;
        let mut child = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.unwrap_or("").as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    #[test]
    fn a_body_is_taken_only_when_its_digest_length_and_text_match_the_signed_header() {
        let body = "hello";
        let hash = hex(body.as_bytes());
        assert_eq!(
            check(body.as_bytes(), &hash, 5),
            Resolved::Body("hello".into())
        );
        assert_eq!(check(body.as_bytes(), &hash, 4), Resolved::Malformed);
        assert_eq!(check(b"hellO", &hash, 5), Resolved::Malformed);
        let binary = [0xff, 0xfe];
        assert_eq!(check(&binary, &hex(&binary), 2), Resolved::Malformed);
    }

    #[test]
    fn a_body_is_read_from_the_senders_mirror_and_a_missing_ref_or_blob_is_expired() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-body-mirror-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q"], None);
        // The reader's own id is the clone's configured one, so the test never reads this host's.
        git(&dir, &["config", "fgos.machineid", "reader-abcdef"], None);
        let held = "held body";
        let hash = hex(held.as_bytes());
        let blob = git(&dir, &["hash-object", "-w", "--stdin"], Some(held));
        // A tree entry whose name is another body's hash but whose bytes are not that body.
        let wrong_hash = hex(b"another body");
        let wrong = git(&dir, &["hash-object", "-w", "--stdin"], Some("not it"));
        let tree = git(
            &dir,
            &["mktree"],
            Some(&format!(
                "100644 blob {blob}\t{hash}\n100644 blob {wrong}\t{wrong_hash}\n"
            )),
        );
        let commit = git(&dir, &["commit-tree", &tree, "-m", "bodies"], None);
        let machine = "alpha-abcdef";
        git(
            &dir,
            &["update-ref", &mirror_ref("origin", machine), &commit],
            None,
        );

        let mut mirror = BodyMirror::new(&dir, "origin");
        assert_eq!(
            mirror.resolve(machine, &hash, held.len() as u64),
            Ok(Resolved::Body(held.into()))
        );
        assert_eq!(
            mirror.resolve(machine, &wrong_hash, 12),
            Ok(Resolved::Malformed)
        );
        assert_eq!(
            mirror.resolve(machine, &hex(b"gone"), 4),
            Ok(Resolved::Expired),
            "a blob the tip does not hold"
        );
        assert_eq!(
            mirror.resolve("beta-abcdef", &hash, held.len() as u64),
            Ok(Resolved::Expired),
            "a machine whose mirror was never fetched"
        );
        assert_eq!(
            mirror.resolve("../x", &hash, 1),
            Ok(Resolved::Malformed),
            "a machine id that is not a ref component"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The rotation's push is leased on the mirror its root was built on: when the remote moved
    /// after that fetch, the push is refused and the remote keeps the tip it has.
    #[test]
    fn a_rotation_built_before_the_remote_moved_is_refused_and_the_remote_keeps_its_tip() {
        use super::{
            body_remote, mirror_bodies, on_body_ref, push_body_ref, stage_body, stage_rotation,
            Retention, FAMILIES,
        };
        use crate::wiring::store_host::StoreClone;
        use fgos_git::{GitDriver, ResolveRepo};
        use fgos_store_open::Layout;
        use std::collections::BTreeMap;
        use std::os::unix::fs::PermissionsExt;

        let t = fgos_process::test_support::temp_dir()
            .join(format!("fgos-body-rotate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        std::fs::set_permissions(&t, std::fs::Permissions::from_mode(0o700)).unwrap();
        let (remote, owner, other) = (t.join("remote"), t.join("owner"), t.join("other"));
        for dir in [&remote, &owner, &other] {
            git(&t, &["init", "-q", "--bare", dir.to_str().unwrap()], None);
        }
        git(
            &owner,
            &["remote", "add", "origin", remote.to_str().unwrap()],
            None,
        );
        let driver = GitDriver::new(&t).unwrap().with_ref_families(FAMILIES);
        let repo = match driver.resolve_repo(&owner, &owner).unwrap() {
            ResolveRepo::Repository(repo) => repo,
            _ => panic!("the owner is a repository"),
        };
        let fence = repo.trusted_main_root().join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        std::fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let clone = StoreClone {
            layout: Layout::new(repo.common_dir()).unwrap(),
            machine: "alpha-abcdef".into(),
            driver,
            repo,
        };
        // The clone approved the remote, as a sync does before its first fetch.
        fgos_git::RepositoryConfig::ensure_fetch_mapping(
            &clone.driver,
            &clone.repo,
            "origin",
            &fgos_git::granted_fetch_mappings("origin").unwrap(),
            "approve",
        )
        .unwrap();
        let (reference, grant) = body_remote(&clone, "origin").unwrap();

        // The remote holds one commit with an old and a young body.
        for text in ["old body", "young body"] {
            mirror_bodies(&clone, &grant).unwrap();
            let lease = on_body_ref(&clone, &reference, |port| {
                stage_body(&clone, port, &reference, "origin", text)
            })
            .unwrap();
            assert!(push_body_ref(&clone, &grant, &reference, lease.as_ref()).unwrap());
        }
        let (old, young) = (hex(b"old body"), hex(b"young body"));

        let now = super::now_secs();
        let sent = BTreeMap::from([(old, now - 8 * 86_400), (young, now - 86_400)]);
        let retention = Retention {
            sent: &sent,
            now_secs: now,
            lifetime_secs: 7 * 86_400,
        };
        mirror_bodies(&clone, &grant).unwrap();
        let staged = on_body_ref(&clone, &reference, |port| {
            stage_rotation(&clone, port, &reference, "origin", &retention)
        })
        .unwrap()
        .expect("the old body is due to be cut");
        assert_eq!((staged.kept, staged.dropped), (1, 1));

        // Another writer of the ref moves the remote after the rotation's fetch.
        let moved = git(
            &other,
            &[
                "-c",
                "user.name=Other",
                "-c",
                "user.email=other@example.invalid",
                "commit-tree",
                "-m",
                "moved",
                &git(&other, &["mktree"], None),
            ],
            None,
        );
        git(
            &other,
            &[
                "push",
                "--force",
                remote.to_str().unwrap(),
                &format!("{moved}:refs/fgos/mail-bodies/alpha-abcdef"),
            ],
            None,
        );
        assert!(!push_body_ref(&clone, &grant, &reference, staged.lease.as_ref()).unwrap());
        assert_eq!(
            git(
                &remote,
                &["rev-parse", "refs/fgos/mail-bodies/alpha-abcdef"],
                None
            ),
            moved
        );
        let _ = std::fs::remove_dir_all(&t);
    }

    /// A body transfer takes no lock a Store sync holds, and a finished record an earlier release left under
    /// `event-seal` (it never compacted a body record) does not stop the first body after the upgrade.
    #[test]
    fn a_body_is_published_over_an_earlier_record_and_not_behind_a_held_event_seal() {
        use super::{publish, write_root, BODY_WRITER, FAMILIES};
        use fgos_git::{
            ExpectedTip, GitDriver, HolderAuthority, Publication, PublicationPort, RefFamily,
            RefName, ResolveRepo,
        };
        use fgos_holder_lock::{acquire, release, Acquire, Mode, Resource, Wait};
        use std::os::unix::fs::PermissionsExt;

        const EARLIER: &[RefFamily] = &[RefFamily::local("refs/fgos/mail-bodies/", "event-seal")];
        let t = fgos_process::test_support::temp_dir()
            .join(format!("fgos-body-upgrade-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        std::fs::set_permissions(&t, std::fs::Permissions::from_mode(0o700)).unwrap();
        let (remote, owner) = (t.join("remote"), t.join("owner"));
        git(
            &t,
            &["init", "-q", "--bare", remote.to_str().unwrap()],
            None,
        );
        git(&t, &["init", "-q", owner.to_str().unwrap()], None);
        // Its own machine id: the test must not need one from the machine that runs it.
        git(&owner, &["config", "fgos.machineid", "body-fixture"], None);
        git(
            &owner,
            &["remote", "add", "origin", remote.to_str().unwrap()],
            None,
        );
        let fence = owner.join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        std::fs::write(
            fence.join("TOMBSTONE"),
            "{\"at\":\"fixture\",\"v\":1,\"lock\":\"activation\",\"by\":\"fgos git\"}\n",
        )
        .unwrap();
        let driver = GitDriver::new(&t).unwrap().with_ref_families(FAMILIES);
        let ResolveRepo::Repository(repo) = driver.resolve_repo(&owner, &owner).unwrap() else {
            panic!("the owner is a repository");
        };
        fgos_git::RepositoryConfig::ensure_fetch_mapping(
            &driver,
            &repo,
            "origin",
            &fgos_git::granted_fetch_mappings("origin").unwrap(),
            "approve",
        )
        .unwrap();
        let clone = crate::wiring::store_host::clone_at(&owner)
            .unwrap()
            .unwrap();
        fgos_store_open::prepare_directories(&clone.layout).unwrap();
        let machine = clone.machine.clone();
        let reference = RefName::parse(&format!("refs/fgos/mail-bodies/{machine}")).unwrap();
        let seal = fgos_store_open::publication_lock(&clone.layout.common_dir).path;
        let hold_seal = || match acquire(
            &Resource::new("event-seal", &seal),
            Mode::Ex,
            Wait::Try,
            2_000,
        ) {
            Acquire::Acquired(handle) => handle,
            other => panic!("{other:?}"),
        };

        let mut handle = hold_seal();
        {
            let authority = HolderAuthority::new(
                &repo,
                &mut handle,
                &seal,
                EARLIER,
                reference.clone(),
                BODY_WRITER,
            )
            .unwrap();
            let port = PublicationPort::new(&driver, authority);
            let tree = port.write_tree(&repo, &[]).unwrap();
            let root = write_root(&port, &repo, tree, Vec::new()).unwrap();
            port.compare_and_swap(
                &repo,
                &reference,
                &ExpectedTip::Absent,
                &ExpectedTip::Oid(root),
                "earlier-body",
            )
            .unwrap();
        }
        let _ = release(handle);

        publish(&owner, "origin", &machine, "first body").unwrap();

        // The earlier record is gone, so a send takes no `event-seal` at all: held, as a sync holds it.
        let held = hold_seal();
        let asked = std::time::Instant::now();
        publish(&owner, "origin", &machine, "second body").unwrap();
        assert!(
            asked.elapsed() < std::time::Duration::from_secs(30),
            "the send waited for the seal"
        );
        let _ = release(held);

        // A record of another writer in the way of the ref: the refused send names the command that finishes it.
        let lock = fgos_git::ref_lock(&repo, FAMILIES, &reference).unwrap();
        let mut handle = match acquire(&lock, Mode::Ex, Wait::Try, 2_000) {
            Acquire::Acquired(handle) => handle,
            other => panic!("{other:?}"),
        };
        {
            let authority = HolderAuthority::new(
                &repo,
                &mut handle,
                &lock.path,
                FAMILIES,
                reference.clone(),
                "another-writer",
            )
            .unwrap();
            let tip = driver
                .resolve_commit_ref(&repo, reference.as_str())
                .unwrap()
                .unwrap();
            PublicationPort::new(&driver, authority)
                .compare_and_swap(
                    &repo,
                    &reference,
                    &ExpectedTip::Oid(tip.clone()),
                    &ExpectedTip::Oid(tip),
                    "in-the-way",
                )
                .unwrap();
        }
        let _ = release(handle);
        let refused = publish(&owner, "origin", &machine, "third body").unwrap_err();
        assert!(
            refused.contains("in-the-way") && refused.contains("drain-ref-chains"),
            "{refused}"
        );
        let _ = std::fs::remove_dir_all(&t);
    }

    /// Local body work waits for the lock another process holds and takes it once it is free; a
    /// lock held past the wait is refused with the lock named.
    #[test]
    fn the_body_lock_is_waited_for_up_to_the_bound_and_refused_past_it() {
        use super::take_lock;
        use fgos_holder_lock::{acquire, release, Acquire, Mode, Resource, Wait};
        use std::os::unix::fs::DirBuilderExt;
        use std::time::Duration;

        let t = fgos_process::test_support::temp_dir()
            .join(format!("fgos-body-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::DirBuilder::new().mode(0o700).create(&t).unwrap();
        let lock = Resource::new("mail-body-ref", t.join("body.lock"));
        let hold = || match acquire(&lock, Mode::Ex, Wait::Try, 2_000) {
            Acquire::Acquired(handle) => handle,
            other => panic!("{other:?}"),
        };

        let holder = hold();
        let freed = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1_500));
            let _ = release(holder);
        });
        let taken = take_lock(&lock, Duration::from_secs(20));
        freed.join().unwrap();
        let handle = taken.expect("a hold that ends within the wait is waited out");
        let _ = release(handle);

        let holder = hold();
        let why = take_lock(&lock, Duration::from_millis(300)).unwrap_err();
        let _ = release(holder);
        assert!(why.starts_with("mail-body-ref not taken: Timeout"), "{why}");
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_body_is_kept_while_the_mail_naming_it_is_younger_than_the_lifetime_and_a_nameless_one_only_until_the_grace_ends(
    ) {
        use super::Retention;
        use fgos_git::{Oid, TreeEntry};
        use std::collections::BTreeMap;
        let (young, old, nameless) = (hex(b"young"), hex(b"old"), hex(b"nameless"));
        let oid = Oid::parse(&"1".repeat(40), fgos_git::ObjectFormat::Sha1).unwrap();
        let entries = || {
            [&young, &old, &nameless]
                .into_iter()
                .map(|name| TreeEntry {
                    name: name.as_bytes().to_vec(),
                    mode: 0o100644,
                    oid: oid.clone(),
                })
                .collect::<Vec<_>>()
        };
        let sent = BTreeMap::from([(young.clone(), 900), (old.clone(), 100)]);
        let retention = Retention {
            sent: &sent,
            now_secs: 1000,
            lifetime_secs: 500,
        };
        let names = |kept: Vec<TreeEntry>| {
            kept.into_iter()
                .map(|e| String::from_utf8(e.name).unwrap())
                .collect::<Vec<_>>()
        };
        let (kept, dropped) = retention.split(entries(), false);
        assert_eq!(names(kept), [young.clone(), nameless.clone()]);
        assert_eq!(dropped, 1);
        let (kept, dropped) = retention.split(entries(), true);
        assert_eq!(names(kept), [young]);
        assert_eq!(dropped, 2);
    }
}
