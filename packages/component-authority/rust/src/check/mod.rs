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
mod rules;
mod run;
mod rust;
mod rust_lex;
mod scan;
mod score;
mod tree;

pub use cargo::CargoReader;
pub use domain_scope::DomainScopeReader;
pub use edges::{
    covered_files, read_edges, readers, Edge, EdgeKind, EdgeReader, EdgeSet, UNCHECKED_EXTENSIONS,
};
pub use node::NodeReader;
pub use rules::{
    changes_nothing_text, check_consumer_claims, check_model_coverage, check_rule,
    check_status_claims, exception_changes_nothing, exceptions_changing_nothing, is_covered,
    isolation, layering_value_for_file, order_downward, owner_of, port_wiring, Basis, ClaimGap,
    CoverageGaps, Judge, Owner, RuleError, Violation, ISOLATION, ORDER_DOWNWARD, PORT_WIRING,
};
pub use run::{
    check_all, check_diff, check_plan, tree_edges, BacklogRows, Change, Counts, DiffInput,
    ExceptionLine, Finding, PlanRow, Problem, Report, RuleCount, Side, Status,
};
pub use rust::RustReader;
pub use score::{Measure, Rise, UNOWNED_COMPONENT};
pub use tree::{DirTree, MemTree, Tree};
