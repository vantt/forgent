//! The allocator's core, in its own words: one [`snapshot::Snapshot`] of a project goes in, and what it needs from
//! the outside comes through the seven ports of [`ports`]. Nothing here reads a file, a process, a clock or a store,
//! and no type of another component appears.

pub mod ports;
pub mod snapshot;
