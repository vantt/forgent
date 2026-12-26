//! Identifier and counter grammar shared by every record of the store.

/// Protocol counters must survive JCS binary64 encoding without identity collisions.
pub const MAX_SAFE_COUNTER: u64 = (1u64 << 53) - 1;

pub fn positive_counter(n: u64) -> bool {
    n > 0 && n <= MAX_SAFE_COUNTER
}

pub fn lowercase_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// A clone id: 32 lowercase hex digits.
pub fn valid_store_id(value: &str) -> bool {
    lowercase_hex(value, 32)
}
