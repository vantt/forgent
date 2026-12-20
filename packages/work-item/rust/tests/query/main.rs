//! Behaviour proofs of the work-item queries, one module per query. The module names carry the `query` prefix
//! so `cargo test -p fgos-work-item query` selects them.

#[path = "goals.rs"]
mod query_goals;
#[path = "health.rs"]
mod query_health;
#[path = "order.rs"]
mod query_order;
#[path = "ready.rs"]
mod query_ready;
#[path = "stale.rs"]
mod query_stale;
#[path = "suggest.rs"]
mod query_suggest;
#[path = "unblock.rs"]
mod query_unblock;
#[path = "value_order.rs"]
mod query_value_order;
#[path = "value_projection.rs"]
mod query_value_projection;
mod support;
