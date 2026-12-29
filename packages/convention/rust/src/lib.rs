pub mod operations;
pub mod provider;
pub mod rules;

pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["name", "path", "check", "classify"];

pub use operations::{
    check_all, check_paths, classify, classify_paths, convention_name, convention_path,
    is_valid_backlog_id, is_valid_discussion_id, CheckOutcome, ClassifyAllOutcome, ClassifyEntry,
    ClassifyOutcome, ConventionError, NameInput, NameOutcome, PathOutcome, Violation,
};
pub use provider::{
    ConventionOperation, ConventionProvider, ConventionRequest, CONVENTION_DESCRIPTOR,
};
pub use rules::{
    branch_point_cache_directory, build_dir_env_names, build_directory, discussion_root, gate_seat_directory,
    packaged_rules, worktree_build_directories, BuildDirectory, Cardinality, Posture, Rule,
    RuleError, RuleSet, RuleShape, WorktreeBuildDirectories, CARGO_TARGET_DIR_ENV,
};
