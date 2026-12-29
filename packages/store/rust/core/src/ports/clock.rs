//! Clock and randomness.
use crate::error::Error;

pub trait Clock {
    /// Now, as the envelope writes it: `YYYY-MM-DDTHH:MM:SS.sssZ`. The store never orders by it alone.
    fn timestamp(&self) -> String;
    /// The day of now, counted from 1970-01-01.
    fn day(&self) -> u64;
    /// Milliseconds since a fixed point, for ages and intervals.
    fn millis(&self) -> u64;
}

pub trait Randomness {
    /// Fills `bytes` with values that repeat neither here nor on another machine.
    fn fill(&self, bytes: &mut [u8]) -> Result<(), Error>;
}
