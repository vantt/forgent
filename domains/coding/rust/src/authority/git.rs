//! The pack's git adapter: the files of a checkout and of the tree at a commit, the blobs the edge readers need, the
//! model files at the base, the changes between two sides (commits, the index, the working tree) and the checkout's
//! status, all through the Git door's read verbs. `authority check --diff`, test selection and `verify` read git here.
//!
//! The component authority crate sits below the git component and reads trees through its own `Tree` port; this
//! adapter fills that port with the tree at a commit.

use super::check::MemTree;
use fgos_git::{
    DiffEntry, DiffScope, DiffSides, GitDriver, Ignored, Inspect, ObjectType, Oid, PathValue,
    ReadObject, RepoHandle, Submodules, TreeCursor, Untracked,
};
use std::path::{Path, PathBuf};

const PAGE: usize = 4096;
const MAX_PAGES: usize = 200;
/// Blobs larger than this are not read: the readers read source files.
const MAX_BLOB_BYTES: usize = 16 * 1024 * 1024;

/// A checkout opened through the Git door.
pub struct Checkout {
    driver: GitDriver,
    repo: RepoHandle,
    root: PathBuf,
}

/// What a change did to the checkout since a base commit.
#[derive(Debug, Default)]
pub struct Changes {
    /// Each rename as `(old path, new path)`.
    pub renames: Vec<(String, String)>,
    /// Every path touched, the new paths of renames included.
    pub touched: Vec<String>,
}

fn text(path: &[u8]) -> String {
    String::from_utf8_lossy(path).into_owned()
}

impl Checkout {
    /// The repository holding `root`; `None` when `root` is not inside one.
    pub fn open(root: &Path) -> Result<Option<Self>, String> {
        Ok(GitDriver::open_at(root)
            .map_err(|e| e.cause)?
            .map(|(driver, repo)| Self {
                driver,
                repo,
                root: root.to_path_buf(),
            }))
    }

    /// The commit `revision` names.
    pub fn resolve(&self, revision: &str) -> Result<Oid, String> {
        self.driver
            .resolve_commit_ref(&self.repo, revision)
            .map_err(|e| e.cause)?
            .ok_or_else(|| format!("'{revision}' does not name a commit of this repository"))
    }

    /// The paths the index tracks.
    pub fn tracked(&self) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        let mut cursor = None;
        for _ in 0..MAX_PAGES {
            let page = self
                .driver
                .tracked_paths(&self.repo, cursor, PAGE)
                .map_err(|e| e.cause)?;
            out.extend(page.entries.iter().map(|p| text(p)));
            if page.complete {
                return Ok(out);
            }
            cursor = page.next_cursor;
        }
        Err("the checkout tracks too many paths to read".to_owned())
    }

    /// The files (blobs) of the tree at `commit`.
    pub fn listed_at(&self, commit: &Oid) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        let mut cursor: Option<TreeCursor> = None;
        for _ in 0..MAX_PAGES {
            let page = self
                .driver
                .list_tree(&self.repo, commit, b"", cursor, 100_000)
                .map_err(|e| e.cause)?;
            out.extend(
                page.entries
                    .iter()
                    .filter(|e| e.kind == ObjectType::Blob)
                    .map(|e| text(&e.path)),
            );
            if page.complete {
                return Ok(out);
            }
            cursor = page.next_cursor;
        }
        Err("the tree holds too many paths to read".to_owned())
    }

    /// The text of the files of `paths` at `commit`; a path that is absent, not a blob, too large or not text
    /// is left out.
    pub fn read_at(&self, commit: &Oid, paths: &[String]) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        for chunk in paths.chunks(PAGE) {
            let wanted: Vec<Vec<u8>> = chunk.iter().map(|p| p.as_bytes().to_vec()).collect();
            let reads = self
                .driver
                .read_paths_at(&self.repo, commit, &wanted, MAX_BLOB_BYTES)
                .map_err(|e| e.cause)?;
            for read in reads {
                if let PathValue::Blob(bytes) = read.value {
                    if let Ok(body) = String::from_utf8(bytes) {
                        out.push((text(&read.path), body));
                    }
                }
            }
        }
        Ok(out)
    }

    /// The tree at `commit` as the edge readers see it: the source files they read, located at this checkout.
    pub fn tree_at(&self, commit: &Oid, listed: &[String]) -> Result<MemTree, String> {
        let sources: Vec<String> = listed.iter().filter(|p| is_source(p)).cloned().collect();
        let mut tree = MemTree::new().located_at(&self.root);
        for (path, body) in self.read_at(commit, &sources)? {
            tree.insert(path, body);
        }
        Ok(tree)
    }

    /// What the working tree changed since `base`, renames detected.
    pub fn changes_since(&self, base: &Oid) -> Result<Changes, String> {
        let mut changes = Changes::default();
        for entry in self.diff_entries(DiffSides::WorktreeAgainst(base))? {
            let path = text(&entry.path);
            if let Some(old) = &entry.from {
                changes.renames.push((text(old), path.clone()));
            }
            changes.touched.push(path);
        }
        Ok(changes)
    }

    /// Every entry of the diff between `sides`, renames detected.
    pub fn diff_entries(&self, sides: DiffSides<'_>) -> Result<Vec<DiffEntry>, String> {
        let mut out = Vec::new();
        let mut cursor = None;
        let scope = DiffScope {
            prefix: None,
            renames: true,
        };
        for _ in 0..MAX_PAGES {
            let page = self
                .driver
                .diff(&self.repo, sides, &scope, cursor, PAGE)
                .map_err(|e| e.cause)?;
            out.extend(page.entries);
            if page.complete {
                return Ok(out);
            }
            cursor = page.next_cursor;
        }
        Err("the change touches too many paths to read".to_owned())
    }

    /// The paths `git status` reports, ignored files left out: `(path, untracked)` for every changed tracked path
    /// and every untracked file.
    pub fn status(&self) -> Result<Vec<(String, bool)>, String> {
        let mut out = Vec::new();
        let mut cursor = None;
        for _ in 0..MAX_PAGES {
            let page = self
                .driver
                .status(
                    &self.repo,
                    Untracked::All,
                    Submodules::Configured,
                    Ignored::Excluded,
                    cursor,
                    PAGE,
                )
                .map_err(|e| e.cause)?;
            out.extend(page.entries.iter().map(|e| (text(&e.path), e.untracked)));
            if page.complete {
                return Ok(out);
            }
            cursor = page.next_cursor;
        }
        Err("the checkout reports too many changed paths to read".to_owned())
    }

    /// The merge base of two commits.
    pub fn merge_base(&self, left: &Oid, right: &Oid) -> Result<Oid, String> {
        let facts = self
            .driver
            .compare_commits(&self.repo, left, right)
            .map_err(|e| e.cause)?;
        let base = facts["mergeBase"].as_str().unwrap_or_default();
        if base.is_empty() {
            return Err("no merge base".to_owned());
        }
        self.resolve(base)
    }

    /// The tree a commit records.
    pub fn tree_of(&self, commit: &Oid) -> Result<String, String> {
        let read = self
            .driver
            .read_objects(&self.repo, std::slice::from_ref(commit), 1024 * 1024)
            .map_err(|e| e.cause)?;
        match read.into_iter().next() {
            Some(ReadObject::Present { bytes, .. }) => String::from_utf8_lossy(&bytes)
                .lines()
                .next()
                .and_then(|line| line.strip_prefix("tree "))
                .map(str::to_owned)
                .ok_or_else(|| format!("{} is not a commit", commit.as_str())),
            _ => Err(format!("{} cannot be read", commit.as_str())),
        }
    }

    /// The text of one file at `commit`: `None` when it is absent there, an error when it cannot be read as text.
    pub fn text_at(&self, commit: &Oid, path: &str) -> Result<Option<String>, String> {
        let reads = self
            .driver
            .read_paths_at(
                &self.repo,
                commit,
                &[path.as_bytes().to_vec()],
                32 * 1024 * 1024,
            )
            .map_err(|e| e.cause)?;
        match reads.into_iter().next().map(|r| r.value) {
            Some(PathValue::Blob(bytes)) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
            Some(PathValue::Absent) => Ok(None),
            Some(PathValue::NotABlob(kind)) => {
                Err(format!("{path} at {}: {kind:?}", commit.as_str()))
            }
            Some(PathValue::Error(error)) => {
                Err(format!("{path} at {}: {}", commit.as_str(), error.cause))
            }
            None => Err(format!("{path} at {}: no answer", commit.as_str())),
        }
    }
}

/// Files an edge reader reads: JavaScript, Rust and `Cargo.toml`.
fn is_source(path: &str) -> bool {
    path.ends_with(".mjs")
        || path.ends_with(".js")
        || path.ends_with(".cjs")
        || path.ends_with(".rs")
        || path.rsplit('/').next() == Some("Cargo.toml")
}

/// A directory made for one run and removed when it ends.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(label: &str) -> Result<Self, String> {
        let dir = std::env::temp_dir().join(format!(
            "fgos-authority-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Self(dir))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
