//! `fgos-work-state` crate.
//!
//! The Rust Work observation source (`WorkSource`) over the Store project stream.

mod event_reader;
pub mod work_source;
pub use event_reader::{History, ReadHistory};
pub use work_source::WorkSource;
