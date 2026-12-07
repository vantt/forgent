//! Dependency edges between the files of a tree, read statically per language behind one port.
//!
//! A [`Tree`] is where file text comes from (a directory, or the files of a git tree materialised by the
//! caller); an [`EdgeReader`] turns the files of one language into `(from, to)` edges of repository-relative
//! paths. The same readers run over the working tree and over a tree at another commit, so a diff compares
//! like with like. The git adapter of [`Tree`] lives with the caller: this crate sits below the git component
//! and never depends on it.

mod cargo;
mod domain_scope;
mod edges;
mod js_lex;
mod node;
mod paths;
mod rust;
mod rust_lex;
mod scan;
mod tree;

pub use cargo::CargoReader;
pub use domain_scope::DomainScopeReader;
pub use edges::{
    covered_files, read_edges, readers, Edge, EdgeKind, EdgeReader, EdgeSet, UNCHECKED_EXTENSIONS,
};
pub use node::NodeReader;
pub use rust::RustReader;
pub use tree::{DirTree, MemTree, Tree};
