//! The core of the store: the envelope of an event, the order of events, the declaration of a ledger, the ports the
//! adapters implement and the rules that hold over them. Nothing here reads or writes anything, knows a project, or
//! knows what an event means.
//!
//! A component is handed an open [`ports::ledger::Ledger`]. A program's entry opens a [`store::Store`] by putting
//! adapters into [`store::Ports`]. [`memory`] holds one adapter per port that keeps everything in memory, and
//! [`conformance`] the suite every adapter of a port has to pass.

pub mod conformance;
pub mod declaration;
pub mod envelope;
pub mod error;
pub mod floor;
pub mod ids;
pub mod ledger;
pub mod lost;
pub mod memory;
pub mod order;
pub mod pace;
pub mod ports;
pub mod record;
pub mod split;
pub mod state;
pub mod store;
pub mod sync;
pub mod window;
