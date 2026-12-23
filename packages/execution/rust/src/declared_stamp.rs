//! What execution fixes by role and operation name: the roles that never write and the result kind a verdict
//! operation owes. An Assignment's `mutation` and evidence come from its own contract, never from a name.

use crate::run_result::evidence::{GATE_VERDICT, REVIEW_VERDICT};

pub const NORMALIZER_VERSION: &str = "1";

/// Roles whose Assignments are read-only regardless of operation.
pub const READ_ONLY_ROLES: [&str; 3] = ["reviewer", "researcher", "advisor"];

const RESULT_KIND_BY_OPERATION: [(&str, &str); 2] = [
    ("validate-plan", GATE_VERDICT),
    ("review-item", REVIEW_VERDICT),
];

/// The verdict kind an operation owes (`gate-verdict`, `review-verdict`), or `None` when it owes none.
pub fn result_kind_of(operation: &str) -> Option<&'static str> {
    RESULT_KIND_BY_OPERATION
        .iter()
        .find(|(name, _)| *name == operation)
        .map(|(_, kind)| *kind)
}
