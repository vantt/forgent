//! Protocol identifier grammar beyond the core's.
pub use fgos_store_core::ids::{lowercase_hex, valid_store_id};
pub fn valid_object_id(value: &str) -> bool {
    lowercase_hex(value, 40) || lowercase_hex(value, 64)
}
