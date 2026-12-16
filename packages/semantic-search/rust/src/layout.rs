//! Where a space keeps its files. This module is the only code that derives an index path: every name below is
//! fixed, and the directory is derived from the space id, so no caller ever holds or passes one.
//!
//! ```text
//! <project>/.fgos/runtime/search-spaces/<id>/
//!   profile.yaml        the profile the index reads: the owner's text plus the space's threshold
//!   <pack file>...      the owner's pack files, beside the profile
//!   declaration.sha256  the digest of what decides the shape of the index
//!   corpus-root         a tree space: the directory the owner last opened it on
//!   tree/               a mirror space: the copy of the files the owner handed in
//!   graph.db            the graph index (a view)
//!   search/             the search index and its lock and state files (a view)
//!   worker.log          the output of an external worker
//! ```

use std::path::{Path, PathBuf};

use crate::space::SpaceId;

/// The directory under `.fgos/runtime` that holds one directory per space.
const SPACES_DIR: &str = "search-spaces";

/// The file name of the search index inside [`SpaceDir::search_dir`]; its lock and state files sit beside it.
const SEARCH_DB: &str = "search.db";

/// The file name of the graph index.
const GRAPH_DB: &str = "graph.db";

/// The suffixes a database file leaves beside itself while open.
const DB_SIDECARS: [&str; 4] = ["", "-wal", "-shm", "-journal"];

/// The directory of one space in one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpaceDir {
    dir: PathBuf,
}

impl SpaceDir {
    /// The directory of `space` in the project at `project_root` (the directory that holds `.fgos`).
    pub(crate) fn of(project_root: &Path, space: &SpaceId) -> SpaceDir {
        SpaceDir {
            dir: project_root
                .join(".fgos")
                .join("runtime")
                .join(SPACES_DIR)
                .join(space.as_str()),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.dir
    }

    pub(crate) fn profile(&self) -> PathBuf {
        self.dir.join("profile.yaml")
    }

    pub(crate) fn digest(&self) -> PathBuf {
        self.dir.join("declaration.sha256")
    }

    pub(crate) fn corpus_root(&self) -> PathBuf {
        self.dir.join("corpus-root")
    }

    pub(crate) fn tree(&self) -> PathBuf {
        self.dir.join("tree")
    }

    pub(crate) fn graph_db(&self) -> PathBuf {
        self.dir.join(GRAPH_DB)
    }

    pub(crate) fn search_dir(&self) -> PathBuf {
        self.dir.join("search")
    }

    pub(crate) fn search_db(&self) -> PathBuf {
        self.search_dir().join(SEARCH_DB)
    }

    pub(crate) fn worker_log(&self) -> PathBuf {
        self.dir.join("worker.log")
    }

    /// The files of the graph index: the database and what it leaves beside itself.
    pub(crate) fn graph_files(&self) -> Vec<PathBuf> {
        DB_SIDECARS
            .iter()
            .map(|suffix| self.dir.join(format!("{GRAPH_DB}{suffix}")))
            .collect()
    }

    /// The names the space directory itself uses, which a pack file may therefore not take.
    pub(crate) fn is_reserved(name: &str) -> bool {
        matches!(
            name,
            "profile.yaml"
                | "declaration.sha256"
                | "corpus-root"
                | "tree"
                | "search"
                | "worker.log"
        ) || name.starts_with(GRAPH_DB)
    }
}
