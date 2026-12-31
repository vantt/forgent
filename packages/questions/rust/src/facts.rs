//! The outside facts the verbs need, behind one port the host fills: the clock, the id mint, the role-name
//! rule Identity owns, the names of the known machines, and the branch and commit of a checkout. The crate
//! itself reaches no infrastructure.

use std::path::Path;

pub trait Facts {
    /// The current time as an RFC 3339 UTC string with milliseconds.
    fn now(&self) -> String;

    /// A fresh question id, or the reason none could be minted.
    fn mint_question_id(&self) -> Result<String, String>;

    /// Why `role` is not a valid role identifier, `None` when it is one.
    fn role_problem(&self, role: &str) -> Option<&'static str>;

    /// The ids and short names of the machines Identity knows here, this one included.
    fn machine_names(&self) -> Vec<String>;

    /// The branch (`HEAD` when detached) and commit of the checkout `root`, or the worded reason it cannot be
    /// read (not a repository, no commit yet, unreadable).
    fn checkout_head(&self, root: &Path) -> Result<(String, String), String>;

    /// The discussion directories of the checkout `root` that a holder of one of `roles` owns by its claims: how a head
    /// whose branch names no discussion (one opened on a backlog row) has one of its own. None by default.
    fn claimed_discussions(&self, _root: &Path, _roles: &[String]) -> Vec<String> {
        Vec::new()
    }

    /// Durably replaces `file` in `dir` (created when missing) with `bytes`, or the worded reason it cannot.
    fn replace_file(&self, dir: &Path, file: &str, bytes: &[u8]) -> Result<(), String>;
}
