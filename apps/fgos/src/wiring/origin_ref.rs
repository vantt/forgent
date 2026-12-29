//! The one door to fgOS's own refs on origin: read a ref whose commit message is one JSON document, publish the next
//! value by compare-and-swap, take it over from the value just read, and delete it under an exact lease. The ref
//! name, the signature domain and the table of ref families are the caller's.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fgos_git::RefFamily;
use fgos_work_item::Refusal;
use serde_json::Value;

/// How long a ref read or write waits for its family's lock unless its caller asks for less.
const LOCK_WAIT_MS: u64 = 10_000;

/// How many times a read asks origin again when its fetch fails.
const FETCH_ATTEMPTS: u32 = 3;

/// The most the commits of one read may weigh together.
const MAX_DOCUMENT_BYTES: usize = 16 * 1024 * 1024;

/// One ref read from origin: its name, and its document with the commit that carries it.
pub type Listed = (fgos_git::RefName, Result<(Value, fgos_git::Oid), Refusal>);

/// Distinguishes the operations one process starts within one clock reading.
static OPERATIONS: AtomicU64 = AtomicU64::new(0);

pub struct OriginRef<'a> {
    held: Option<&'a fgos_holder_lock::Handle>,
    driver: fgos_git::GitDriver,
    repo: fgos_git::RepoHandle,
    grant: fgos_git::RemoteGrant,
    writer: String,
    /// The machine state root: its key signs every ref written here and checks every signature read.
    state: PathBuf,
    families: &'static [RefFamily],
    lock_wait_ms: u64,
}

/// The JSON document that is the message of a commit.
fn document(object: fgos_git::ReadObject) -> Result<Value, Refusal> {
    let unreadable = || Refusal::new("claim-unreadable");
    let fgos_git::ReadObject::Present {
        kind: fgos_git::ObjectType::Commit,
        bytes,
    } = object
    else {
        return Err(unreadable());
    };
    bytes
        .windows(2)
        .position(|w| w == b"\n\n")
        .and_then(|at| serde_json::from_slice(&bytes[at + 2..]).ok())
        .ok_or_else(unreadable)
}

fn git_error(e: fgos_git::OperationError) -> Refusal {
    Refusal::new("claim-git-unavailable").with("detail", e.cause)
}

/// The bytes a signature covers: the document's canonical JSON without `sig`, under `domain`, so a signature of one
/// kind of ref is never a valid signature of another.
fn signed_bytes(domain: &str, unsigned: &Value) -> Result<Vec<u8>, String> {
    let canonical = fgos_canonical_json::canonical_json(unsigned).map_err(|e| e.to_string())?;
    Ok(format!("{domain}{canonical}").into_bytes())
}

impl<'a> OriginRef<'a> {
    pub fn open(
        root: &Path,
        state: &Path,
        writer: &str,
        families: &'static [RefFamily],
    ) -> Result<Self, Refusal> {
        let driver = fgos_git::GitDriver::new(state).map_err(git_error)?;
        Self::open_with_driver(root, driver, state, writer, families)
    }

    /// Uses the supplied Git spawn door, including its trusted program and state root.
    pub fn open_with_driver(
        root: &Path,
        driver: fgos_git::GitDriver,
        state: &Path,
        writer: &str,
        families: &'static [RefFamily],
    ) -> Result<Self, Refusal> {
        use fgos_git::Inspect;
        let repo = match driver.resolve_repo(root, root).map_err(git_error)? {
            fgos_git::ResolveRepo::Repository(repo) => repo,
            _ => {
                return Err(Refusal::new("claim-git-unavailable").with("detail", "not a repository"))
            }
        };
        let grant = fgos_git::RemoteGrant {
            name: "origin".into(),
            pinned_url: driver.remote_url(&repo, "origin").map_err(git_error)?,
        };
        Ok(Self {
            held: None,
            driver: driver.with_ref_families(families),
            repo,
            grant,
            writer: writer.into(),
            state: state.to_path_buf(),
            families,
            lock_wait_ms: LOCK_WAIT_MS,
        })
    }

    /// Carry the caller's mutex into every Git admission and seal acquisition.
    pub fn with_held_lock(mut self, held: &'a fgos_holder_lock::Handle) -> Self {
        self.held = Some(held);
        self
    }

    pub fn with_lock_wait(mut self, wait_ms: u64) -> Self {
        self.lock_wait_ms = wait_ms;
        self
    }

    fn held(&self) -> Result<Vec<fgos_holder_lock::BorrowedHandle<'_>>, Refusal> {
        self.held
            .map(fgos_holder_lock::BorrowedHandle::new)
            .transpose()
            .map(|held| held.into_iter().collect())
            .map_err(|e| Refusal::new("lock-busy").with("detail", e.to_string()))
    }

    /// An id no other write of this machine carries.
    pub fn operation(&self) -> String {
        format!(
            "claim-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            OPERATIONS.fetch_add(1, Ordering::Relaxed)
        )
    }

    /// Runs `serve`, local ref work only, on a publication port of `reference` holding its family's lock.
    fn on_ref<T>(
        &self,
        reference: &fgos_git::RefName,
        serve: impl FnOnce(&fgos_git::PublicationPort<'_>) -> Result<T, Refusal>,
    ) -> Result<T, Refusal> {
        let layout = fgos_store_open::Layout::new(self.repo.common_dir())
            .map_err(|e| Refusal::new("claim-git-unavailable").with("detail", e.to_string()))?;
        // The fact of a claim is appended after its ref is published: a clone whose first Store write it is gets the
        // Store's directories here.
        fgos_store_open::prepare_directories(&layout)
            .map_err(|e| Refusal::new("claim-git-unavailable").with("detail", e.to_string()))?;
        let scope = fgos_holder_lock::LockScope::seeded(self.held()?)
            .map_err(|e| Refusal::new("lock-busy").with("detail", e.to_string()))?;
        self.finish_retired(
            &scope,
            reference,
            &fgos_store_open::publication_lock(&layout.common_dir).path,
        )?;
        let resource =
            fgos_git::ref_lock(&self.repo, self.families, reference).map_err(git_error)?;
        scope
            .assert_can_acquire(&resource.name)
            .map_err(|e| Refusal::new("lock-busy").with("detail", e.to_string()))?;
        let mut handle = match fgos_holder_lock::acquire(
            &resource,
            fgos_holder_lock::Mode::Ex,
            fgos_holder_lock::Wait::Ms(self.lock_wait_ms),
            2000,
        ) {
            fgos_holder_lock::Acquire::Acquired(handle) => handle,
            other => return Err(Refusal::new("lock-busy").with("detail", format!("{other:?}"))),
        };
        let result = (|| {
            let authority = fgos_git::HolderAuthority::new(
                &self.repo,
                &mut handle,
                &resource.path,
                self.families,
                reference.clone(),
                &self.writer,
            )
            .map_err(git_error)?;
            serve(&fgos_git::PublicationPort::new(&self.driver, authority))
        })();
        match (result, fgos_holder_lock::release(handle)) {
            (Err(e), _) => Err(e),
            (Ok(value), fgos_holder_lock::Release::Released { .. }) => Ok(value),
            (Ok(_), other) => Err(Refusal::new("claim-git-unavailable")
                .with("detail", format!("ref lock release: {other:?}"))),
        }
    }

    /// Finishes the records an earlier release made of `reference` holding `event-seal`, at `retired`: one of them
    /// would refuse this release's next operation on the ref. Only such a record takes that lock.
    fn finish_retired(
        &self,
        scope: &fgos_holder_lock::LockScope<'_>,
        reference: &fgos_git::RefName,
        retired: &Path,
    ) -> Result<(), Refusal> {
        if !fgos_git::has_retired_chains(&self.repo, self.families, reference, retired)
            .map_err(git_error)?
        {
            return Ok(());
        }
        scope
            .assert_can_acquire("event-seal")
            .map_err(|e| Refusal::new("lock-busy").with("detail", e.to_string()))?;
        fgos_git::drain_ref_chains(
            &self.driver,
            &self.repo,
            self.families,
            retired,
            Some(reference),
            self.lock_wait_ms,
        )
        .map(|_| ())
        .map_err(|e| match e.code {
            fgos_git::ResultCode::Busy => Refusal::new("lock-busy").with("detail", e.cause),
            _ => git_error(e),
        })
    }

    /// Reads the refs `advertise` names: all of their objects in one fetch, which writes no ref here, then each
    /// commit's message as one JSON document. A ref that goes while it is fetched fails that whole fetch, so the
    /// refs are asked for again.
    fn read_advertised(
        &self,
        advertise: impl Fn() -> Result<Vec<fgos_git::RemoteRef>, Refusal>,
    ) -> Result<Vec<Listed>, Refusal> {
        for _ in 0..FETCH_ATTEMPTS {
            let advertised = advertise()?;
            if advertised.is_empty() {
                return Ok(Vec::new());
            }
            let (names, oids): (Vec<_>, Vec<_>) =
                advertised.into_iter().map(|r| (r.name, r.oid)).unzip();
            let fetched = self
                .driver
                .fetch_objects(&self.repo, self.held()?, &self.grant, &names)
                .map_err(git_error)?;
            if !fetched {
                continue;
            }
            let objects = self
                .driver
                .read_objects(&self.repo, &oids, MAX_DOCUMENT_BYTES)
                .map_err(git_error)?;
            return Ok(names
                .into_iter()
                .zip(oids)
                .zip(objects)
                .map(|((name, oid), object)| (name, document(object).map(|doc| (doc, oid))))
                .collect());
        }
        Err(Refusal::new("claim-fetch-rejected"))
    }

    /// The document `reference` holds on origin, and the commit that carries it. `None` when origin holds no such
    /// ref. A ref that is read may be written next, so this waits for its family's lock and settles what an
    /// earlier release left under it, as a write does.
    pub fn read(
        &self,
        reference: &fgos_git::RefName,
    ) -> Result<Option<(Value, fgos_git::Oid)>, Refusal> {
        let found = self.read_advertised(|| {
            self.driver
                .inspect_remote(
                    &self.repo,
                    self.held()?,
                    &self.grant,
                    std::slice::from_ref(reference),
                )
                .map_err(git_error)
        })?;
        let Some((_, found)) = found.into_iter().next() else {
            return Ok(None);
        };
        self.on_ref(reference, |_| found.map(Some))
    }

    /// [`Self::read_signed`] of every ref of `families` that `wanted` picks by name, in one listing and one fetch
    /// however many they are. Each answers for itself: one that cannot be judged does not fail the others.
    pub fn read_listed_signed(
        &self,
        families: &[&RefFamily],
        domain: &str,
        wanted: impl Fn(&str) -> bool,
    ) -> Result<Vec<Listed>, Refusal> {
        let found = self.read_advertised(|| {
            let mut listed = self
                .driver
                .list_remote_families(&self.repo, self.held()?, &self.grant, families)
                .map_err(git_error)?;
            listed.retain(|r| wanted(r.name.as_str()));
            Ok(listed)
        })?;
        Ok(found
            .into_iter()
            .map(|(name, found)| {
                let judged = found.and_then(|(doc, tip)| {
                    self.check_signature(domain, &doc)?;
                    Ok((doc, tip))
                });
                (name, judged)
            })
            .collect())
    }

    /// [`Self::read`] with the signature judged: a document with a `sig` must hold for its canonical bytes under
    /// `domain` and be made by the key of the machine it names as `host`; one written before signatures has none and
    /// is read as legacy.
    pub fn read_signed(
        &self,
        reference: &fgos_git::RefName,
        domain: &str,
    ) -> Result<Option<(Value, fgos_git::Oid)>, Refusal> {
        let found = self.read(reference)?;
        if let Some((doc, _)) = &found {
            self.check_signature(domain, doc)?;
        }
        Ok(found)
    }

    fn check_signature(&self, domain: &str, doc: &Value) -> Result<(), Refusal> {
        let invalid =
            |detail: String| Refusal::new("claim-signature-invalid").with("detail", detail);
        let mut unsigned = doc.clone();
        let Some(sig) = unsigned.as_object_mut().and_then(|o| o.remove("sig")) else {
            return Ok(());
        };
        let signature: fgos_identity::signing::Signature =
            serde_json::from_value(sig).map_err(|e| invalid(e.to_string()))?;
        // A document that names the machine that gave the ref away (`from`) is signed by it; every other one is
        // signed by its own host.
        let host = unsigned["host"].as_str().unwrap_or_default();
        let handed_by = unsigned["from"].as_str().filter(|from| !from.is_empty());
        if signature.machine_id != host && handed_by != Some(signature.machine_id.as_str()) {
            return Err(invalid(format!(
                "signed by {}, not by the host {host}",
                signature.machine_id
            )));
        }
        let bytes = signed_bytes(domain, &unsigned).map_err(invalid)?;
        fgos_identity::signing::verify(&self.state, &bytes, &signature)
            .map(|_| ())
            .map_err(|r| invalid(format!("{}: {}", r.reason, r.detail)))
    }

    /// Signs `doc` under `domain` and publishes it as [`Self::publish`] does.
    pub fn publish_signed(
        &self,
        reference: &fgos_git::RefName,
        domain: &str,
        mut doc: Value,
        parent: Option<fgos_git::Oid>,
    ) -> Result<(fgos_git::Remote, fgos_git::Oid), Refusal> {
        let sign_failed = |detail: String| Refusal::new("claim-sign-failed").with("detail", detail);
        let signature = fgos_identity::signing::sign(
            &self.state,
            &signed_bytes(domain, &doc).map_err(sign_failed)?,
        )
        .map_err(|r| sign_failed(format!("{}: {}", r.reason, r.detail)))?;
        doc["sig"] = serde_json::to_value(signature).expect("Signature always serializes");
        self.publish(reference, &doc, parent)
    }

    /// Commits `doc` as the one JSON message of a commit on top of `parent`, moves the local `reference` to it
    /// (compare-and-swap) and pushes it to origin without force: what origin answered, and the commit. A `parent`
    /// read from the ref makes this a take-over of that value only: origin rejects it once the ref has moved.
    pub fn publish(
        &self,
        reference: &fgos_git::RefName,
        doc: &Value,
        parent: Option<fgos_git::Oid>,
    ) -> Result<(fgos_git::Remote, fgos_git::Oid), Refusal> {
        use fgos_git::Publication;
        let commit = self.on_ref(reference, |port| {
            let tree = port.write_tree(&self.repo, &[]).map_err(git_error)?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default();
            let date = format!("{} +0000", now.as_secs());
            let identity = || fgos_git::Identity {
                name: "fgOS claim".into(),
                email: "claim@fgos.invalid".into(),
            };
            let commit = port
                .write_commit(
                    &self.repo,
                    &fgos_git::CommitInput {
                        tree,
                        parents: parent.into_iter().collect(),
                        author: identity(),
                        committer: identity(),
                        author_date: date.clone(),
                        committer_date: date,
                        message: serde_json::to_vec(doc).unwrap(),
                    },
                )
                .map_err(git_error)?;
            let old = match port.read_ref(&self.repo, reference).map_err(git_error)? {
                fgos_git::RefValue::Absent => fgos_git::ExpectedTip::Absent,
                fgos_git::RefValue::Direct(oid) => fgos_git::ExpectedTip::Oid(oid),
                _ => return Err(Refusal::new("claim-unreadable")),
            };
            let operation = self.operation();
            port.compare_and_swap(
                &self.repo,
                reference,
                &old,
                &fgos_git::ExpectedTip::Oid(commit.clone()),
                &operation,
            )
            .map_err(git_error)?;
            // A successor is a different writer. Settle this local publication while its borrow is alive;
            // the local ref keeps the commit reachable and Remote keeps its own transfer evidence.
            port.release_pin_and_compact(&self.repo, &operation)
                .map_err(git_error)?;
            Ok(commit)
        })?;
        let receipt = self
            .driver
            .push_refs(
                &self.repo,
                self.held()?,
                &self.grant,
                &[fgos_git::RefMapping {
                    source: reference.clone(),
                    destination: reference.clone(),
                }],
                &self.writer,
                &self.operation(),
            )
            .map_err(git_error)?;
        Ok((receipt.remote, commit))
    }

    /// Deletes `reference` on origin only while it still holds `expected`: what origin answered.
    pub fn delete(
        &self,
        reference: &fgos_git::RefName,
        expected: &fgos_git::Oid,
    ) -> Result<fgos_git::Remote, Refusal> {
        let receipt = self
            .driver
            .delete_leased_ref(
                &self.repo,
                self.held()?,
                &self.grant,
                reference,
                expected,
                &self.writer,
                &self.operation(),
            )
            .map_err(git_error)?;
        Ok(receipt.remote)
    }
}
