//! Case admission: may a proposed activity run now, and the port the execution engine asks before it runs a Unit for
//! a case. The consent guard is the fold of a gate answer into the milestones its step produces; the rules are the pure
//! predicate over the projection; the port reads the ledger and the bindings under the case's `advance`.

pub mod consent;
pub mod port;
pub mod rules;
