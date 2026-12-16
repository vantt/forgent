//! `fgos-work-state` crate.
//!
//! The Rust Work observation source (`WorkSource`) over the Event Store project stream.

mod event_reader;
pub mod work_source;
pub use work_source::WorkSource;
