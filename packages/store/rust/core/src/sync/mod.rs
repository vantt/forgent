//! The rules of exchange between clones, as pure functions: what to send and ask for, what to accept or set aside,
//! and how a clone id is closed. The messages those rules speak are [`crate::ports::peers::Message`].
use crate::declaration::EventType;

/// The event types the store itself writes, in its own `store` domain. Every [`crate::declaration::Declarations`]
/// holds them.
pub fn event_types() -> Vec<EventType> {
    Vec::new()
}
