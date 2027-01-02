//! The machine's clock and random source, for the ports of the core.

use fgos_store_core::{
    error::{Error, ErrorCode},
    ports::clock::{Clock, Randomness},
};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) struct SystemClock;

impl Clock for SystemClock {
    fn timestamp(&self) -> String {
        fgos_identity::text::iso_utc_now()
    }
    fn day(&self) -> u64 {
        self.millis() / 86_400_000
    }
    fn millis(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64)
    }
}

pub(crate) struct SystemRandom;

impl Randomness for SystemRandom {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Error> {
        fgos_process::random::fill(bytes)
            .map_err(|e| Error::new(ErrorCode::StoreIo, format!("random source: {e}")))
    }
}

/// A new clone id.
pub(crate) fn new_clone_id() -> Result<String, Error> {
    fgos_identity::text::random_hex128()
        .map_err(|e| Error::new(ErrorCode::StoreIo, format!("random source: {e}")))
}
