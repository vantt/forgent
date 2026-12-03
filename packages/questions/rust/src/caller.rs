//! Who is calling. The asker is never an input: it comes from a [`CallerSource`], filled by the host from Identity
//! for a process or from the head's envelope for a socket call.

use crate::refusal::Refusal;

/// The caller of one verb.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub session_id: String,
    pub handle: String,
    pub roles: Vec<String>,
    pub persona: Option<String>,
    pub pane: Option<String>,
    pub machine: String,
    /// An agent CLI is among the caller's process ancestors.
    pub is_agent: bool,
}

impl Caller {
    pub fn head_roles(&self) -> impl Iterator<Item = &String> {
        self.roles.iter().filter(|role| role.starts_with("head:"))
    }

    pub fn is_head(&self) -> bool {
        self.head_roles().next().is_some()
    }
}

/// `asker-unresolved` when the caller cannot be told from any other and carries no envelope.
pub trait CallerSource {
    fn caller(&self) -> Result<Caller, Refusal>;
}
