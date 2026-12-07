//! Where the readers get file text from.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A set of files addressed by repository-relative paths with `/` separators.
pub trait Tree {
    /// The text of file `path`, or `None` when it is not a readable UTF-8 file of this tree.
    fn read(&self, path: &str) -> Option<String>;

    /// Whether `path` is a readable file of this tree.
    fn exists(&self, path: &str) -> bool {
        self.read(path).is_some()
    }

    /// The repository-relative form of an absolute filesystem path, when this tree knows where it lives on
    /// disk and the path is inside it. A tree without a location answers `None`, so an absolute import is
    /// then not an edge.
    fn repo_path(&self, _absolute: &str) -> Option<String> {
        None
    }
}

/// A directory on disk.
#[derive(Debug, Clone)]
pub struct DirTree {
    root: PathBuf,
}

impl DirTree {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn resolve(&self, path: &str) -> Option<PathBuf> {
        if path.is_empty() || path.starts_with('/') || path.split('/').any(|s| s == "..") {
            return None;
        }
        Some(self.root.join(path))
    }
}

impl Tree for DirTree {
    fn read(&self, path: &str) -> Option<String> {
        let full = self.resolve(path)?;
        if !full.is_file() {
            return None;
        }
        fs::read_to_string(full).ok()
    }

    fn exists(&self, path: &str) -> bool {
        self.resolve(path).is_some_and(|p| p.is_file())
    }

    fn repo_path(&self, absolute: &str) -> Option<String> {
        let rel = Path::new(absolute).strip_prefix(&self.root).ok()?;
        let parts: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        (!parts.is_empty()).then(|| parts.join("/"))
    }
}

/// Files held in memory: the shape a git adapter fills from a commit's tree.
#[derive(Debug, Clone, Default)]
pub struct MemTree {
    files: BTreeMap<String, String>,
    root: Option<PathBuf>,
}

impl MemTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, path: impl Into<String>, text: impl Into<String>) -> Self {
        self.files.insert(path.into(), text.into());
        self
    }

    /// Where these files would live on disk, so an absolute import resolves the way it does in a `DirTree`
    /// of that directory. A tree of another commit of a checkout is located at the checkout.
    pub fn located_at(mut self, root: impl Into<PathBuf>) -> Self {
        self.root = Some(root.into());
        self
    }

    pub fn insert(&mut self, path: impl Into<String>, text: impl Into<String>) {
        self.files.insert(path.into(), text.into());
    }

    pub fn paths(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }
}

impl Tree for MemTree {
    fn read(&self, path: &str) -> Option<String> {
        self.files.get(path).cloned()
    }

    fn repo_path(&self, absolute: &str) -> Option<String> {
        DirTree::new(self.root.as_ref()?).repo_path(absolute)
    }
}
