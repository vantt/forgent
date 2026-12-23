//! What execution fixes by role: the roles that never write. An Assignment's `mutation` and evidence come from its
//! own contract, never from a name.

pub const NORMALIZER_VERSION: &str = "1";

/// Roles whose Assignments are read-only regardless of operation.
pub const READ_ONLY_ROLES: [&str; 3] = ["reviewer", "researcher", "advisor"];
