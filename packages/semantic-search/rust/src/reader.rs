//! Reading an index this call may not write: the checks that stand in for `prepare`, and the private copy of the
//! graph index the engine's session needs.
//!
//! `prepare` writes the profile, the digest and the corpus record, and starts the index over when they differ. A
//! reader writes none of it: it takes the profile, packs and database as the process that owns the index left
//! them, and answers [`Unreadable`] where `prepare` would have built or rebuilt. The engine (pkm `v0.9.0`) has no
//! read-only session: opening one opens the graph database for writing. So the session works on a private copy of
//! `graph.db` in the caller's temporary directory, taken while holding a shared lock on `graph.db.lock`, and
//! removed when the session closes. The search index is read in the role that starts no worker.

use fgos_holder_lock::port::{lock_description, DescriptionLock, Mode, Wait};
use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::{SearchError, Unreadable};
use crate::inputs::{Corpus, SpaceInputs};
use crate::layout::SpaceDir;
use crate::prepare::{compose_profile, declaration_digest, recorded_for_another_root};
use crate::space::{SpaceId, WorkerKind};

/// A private copy of the graph database, removed when dropped.
pub(crate) struct PrivateCopy {
    dir: PathBuf,
}

impl PrivateCopy {
    pub(crate) fn graph_db(&self) -> PathBuf {
        self.dir.join("graph.db")
    }
}

impl Drop for PrivateCopy {
    fn drop(&mut self) {
        // Only the directory this copy created, named by this process and a counter.
        let _ = fs::remove_dir_all(&self.dir);
    }
}

static COPIES: AtomicU64 = AtomicU64::new(0);

/// Whether a file can be created in `dir`, or in the nearest directory above it when it does not exist yet. A
/// probe file is created and removed at once; where it cannot be created (read-only file system, no permission)
/// nothing is written.
pub(crate) fn writable(dir: &Path) -> bool {
    let mut at = dir;
    while !at.exists() {
        match at.parent() {
            Some(parent) => at = parent,
            None => return false,
        }
    }
    let probe = at.join(format!(".fgos-write-probe-{}", std::process::id()));
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Whether `space` is read through a process of its own that may write the directory, so that a directory this call
/// cannot write is read as it is instead of failing.
pub(crate) fn readable_without_writing(space: &SpaceId, dir: &SpaceDir) -> bool {
    space.space().worker == WorkerKind::External && !writable(dir.path())
}

/// What a read-only open checks instead of `prepare`: the space holds an index built from this declaration, for
/// this corpus. Returns the directory and the corpus root the index reads.
pub(crate) fn check(
    space: &SpaceId,
    inputs: &SpaceInputs<'_>,
) -> Result<(SpaceDir, PathBuf), SearchError> {
    let decl = space.space();
    if decl.worker != WorkerKind::External {
        return Err(SearchError::NotExternal(space.clone()));
    }
    if inputs.corpus.kind() != decl.corpus.kind {
        return Err(SearchError::CorpusMismatch {
            space: space.clone(),
            declared: decl.corpus.kind,
            given: inputs.corpus.kind(),
        });
    }
    let Corpus::Tree(root) = inputs.corpus else {
        return Err(SearchError::InvalidInput(format!(
            "search space {space} reads a mirror corpus, which a read-only open does not support"
        )));
    };
    let unreadable = |why| SearchError::Unreadable {
        space: space.clone(),
        why,
    };
    let profile = compose_profile(decl, inputs.profile)?;
    let dir = SpaceDir::of(inputs.project_root, space);
    let stored = fs::read_to_string(dir.digest()).ok();
    if stored.is_none()
        || !dir.profile().is_file()
        || !dir.search_db().is_file()
        || !dir.graph_db().is_file()
    {
        return Err(unreadable(Unreadable::NotBuilt));
    }
    let digest = declaration_digest(decl, &profile, inputs.packs);
    if stored.as_deref() != Some(digest.as_str()) {
        return Err(unreadable(Unreadable::OtherDeclaration(
            "it was built from another declaration (packs or profile)".to_owned(),
        )));
    }
    if !root.is_dir() {
        return Err(SearchError::InvalidInput(format!(
            "the corpus of search space {space} is not a directory: {}",
            root.display()
        )));
    }
    let root = std::path::absolute(root).map_err(|e| SearchError::io(root, e))?;
    if recorded_for_another_root(&dir, &root) {
        return Err(unreadable(Unreadable::OtherDeclaration(format!(
            "it was built for another corpus directory than {}",
            root.display()
        ))));
    }
    Ok((dir, root))
}

/// A private copy of the graph database of `dir`, with its `-wal` file, taken while holding a shared lock on
/// `graph.db.lock` so a process writing the index cannot tear it. A busy lock is [`Unreadable::Busy`].
pub(crate) fn private_graph(space: &SpaceId, dir: &SpaceDir) -> Result<PrivateCopy, SearchError> {
    let target = std::env::temp_dir().join(format!(
        "fgos-search-reader-{}-{}",
        std::process::id(),
        COPIES.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&target).map_err(|e| SearchError::io(&target, e))?;
    let copy = PrivateCopy { dir: target };
    let graph = dir.graph_db();
    let mut lock_name = graph.file_name().unwrap_or_default().to_os_string();
    lock_name.push(".lock");
    // No lock file: nobody has ever written the index through the engine's build lock, so nothing can be torn.
    let lock = File::open(graph.with_file_name(lock_name)).ok();
    if let Some(lock) = &lock {
        match lock_description(lock, Mode::Sh, Wait::Try) {
            Ok(DescriptionLock::Locked) => {}
            Ok(DescriptionLock::Held | DescriptionLock::Timeout { .. }) => {
                return Err(SearchError::Unreadable {
                    space: space.clone(),
                    why: Unreadable::Busy,
                })
            }
            // A file system without locks: copy as it is.
            Err(e) if e.kind() == ErrorKind::Unsupported => {}
            Err(e) => return Err(SearchError::io(&graph, e)),
        }
    }
    let mut wal = graph.as_os_str().to_owned();
    wal.push("-wal");
    let wal = PathBuf::from(wal);
    let copied = (|| {
        fs::copy(&graph, copy.graph_db())?;
        if wal.is_file() {
            let mut to = copy.graph_db().into_os_string();
            to.push("-wal");
            fs::copy(&wal, to)?;
        }
        Ok::<(), std::io::Error>(())
    })();
    drop(lock);
    copied.map_err(|e| SearchError::io(&graph, e))?;
    Ok(copy)
}
