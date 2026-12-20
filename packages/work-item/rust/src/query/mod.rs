//! The read side of the item set: each query reads a [`View`] and returns only the rows asked for (ids, and
//! the fields the query names), never the view itself. Queries do not write, and keep no state between calls.
//!
//! Time arguments (`now`, cutoffs) are full UTC timestamps such as `2026-12-10T00:00:00Z`, compared as plain
//! strings; a bare date also works as a prefix of a timestamp on that day.

mod goals;
mod health;
mod order;
mod ready;
mod stale;
mod suggest;
mod unblock;
mod value;

pub use goals::{goals, theme_gaps, GoalRow};
pub use health::{health, Health};
pub use order::{order, Order};
pub use ready::{ready, what_if};
pub use stale::{stale_blocked, StaleRow};
pub use suggest::{mentions, suggest, Mention, Suggestion};
pub use unblock::{goal_scope, top_unblock, Pick};
pub use value::{
    agent_lens, deviation_of, owner_lens, reaches, Bucket, Criterion, Filter, LensFacts, Ordered,
    OwnerOrder, Reason, Signal, SignalKind, ValueInput, ValueProjection, Vector, OWNER_CRITERIA,
};

/// A dependency that no longer holds its dependents back.
pub(crate) fn satisfies_dependents(status: &str) -> bool {
    matches!(status, "done" | "delivered")
}

/// An item that needs no more work: it is out of the open set.
pub(crate) fn is_resolved(status: &str) -> bool {
    matches!(status, "done" | "delivered" | "wontfix")
}
