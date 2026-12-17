//! The reader port and the whole-tree read.

use super::cargo::CargoReader;
use super::domain_scope::DomainScopeReader;
use super::node::NodeReader;
use super::paths::basename;
use super::rust::RustReader;
use super::tree::Tree;
use crate::authority::model::Coverage;

/// A dependency of file `from` on file `to`, both repository-relative.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge {
    pub from: String,
    pub to: String,
}

impl Edge {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
        }
    }
}

/// Which reader produced an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EdgeKind {
    Node,
    Rust,
    Cargo,
    DomainScope,
}

/// One language's way of reading dependency edges out of files.
pub trait EdgeReader {
    fn kind(&self) -> EdgeKind;

    /// Whether this reader reads `file`, judged by its path alone.
    fn reads(&self, file: &str) -> bool;

    /// Edges of the files of `files` this reader reads, text taken from `tree`. Each edge appears once.
    fn edges(&self, tree: &dyn Tree, files: &[String]) -> Vec<Edge>;
}

/// File extensions of source code no reader reads. A covered file with one of them is reported as
/// unchecked rather than silently passing.
pub const UNCHECKED_EXTENSIONS: [&str; 22] = [
    "ts", "tsx", "jsx", "mts", "cts", "py", "go", "java", "kt", "rb", "php", "c", "h", "cc", "cpp",
    "hpp", "cs", "swift", "sh", "bash", "ps1", "lua",
];

/// The readers of every supported language; `domains` are the domain names for the domain-scope reader.
pub fn readers(domains: &[String]) -> Vec<Box<dyn EdgeReader>> {
    vec![
        Box::new(NodeReader),
        Box::new(RustReader),
        Box::new(CargoReader),
        Box::new(DomainScopeReader::new(domains.to_vec())),
    ]
}

/// Edges of one tree, by reader, and the covered files no reader reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EdgeSet {
    pub node: Vec<Edge>,
    pub rust: Vec<Edge>,
    pub cargo: Vec<Edge>,
    pub domain_scope: Vec<Edge>,
    /// Covered files of a source language that has no reader, sorted.
    pub unchecked: Vec<String>,
}

impl EdgeSet {
    pub fn of(&self, kind: EdgeKind) -> &[Edge] {
        match kind {
            EdgeKind::Node => &self.node,
            EdgeKind::Rust => &self.rust,
            EdgeKind::Cargo => &self.cargo,
            EdgeKind::DomainScope => &self.domain_scope,
        }
    }

    /// Every edge of every reader.
    pub fn all(&self) -> impl Iterator<Item = &Edge> {
        self.node
            .iter()
            .chain(&self.rust)
            .chain(&self.cargo)
            .chain(&self.domain_scope)
    }
}

/// Read the edges of `files` (the covered files of one tree) from `tree` with every reader.
pub fn read_edges(tree: &dyn Tree, files: &[String], domains: &[String]) -> EdgeSet {
    let mut set = EdgeSet::default();
    let all = readers(domains);
    for reader in &all {
        let edges = reader.edges(tree, files);
        match reader.kind() {
            EdgeKind::Node => set.node = edges,
            EdgeKind::Rust => set.rust = edges,
            EdgeKind::Cargo => set.cargo = edges,
            EdgeKind::DomainScope => set.domain_scope = edges,
        }
    }
    set.unchecked = files
        .iter()
        .filter(|f| !all.iter().any(|r| r.reads(f)))
        .filter(|f| {
            basename(f)
                .rsplit_once('.')
                .is_some_and(|(_, ext)| UNCHECKED_EXTENSIONS.contains(&ext))
        })
        .cloned()
        .collect();
    set.unchecked.sort();
    set.unchecked.dedup();
    set
}

/// The files of `listed` (a tree's tracked files) under `coverage.roots` and not under `coverage.ignore`,
/// sorted and without duplicates. An ignore entry ending in `/` is a directory, any other a single file.
pub fn covered_files(listed: &[String], coverage: &Coverage) -> Vec<String> {
    let roots: Vec<String> = coverage
        .roots
        .iter()
        .map(|r| {
            if r.ends_with('/') {
                r.clone()
            } else {
                format!("{r}/")
            }
        })
        .collect();
    let mut files: Vec<String> = listed
        .iter()
        .filter(|f| roots.iter().any(|r| f.starts_with(r.as_str())))
        .filter(|f| {
            !coverage.ignore.iter().any(|ig| {
                if ig.ends_with('/') {
                    f.starts_with(ig.as_str())
                } else {
                    *f == ig
                }
            })
        })
        .cloned()
        .collect();
    files.sort();
    files.dedup();
    files
}
