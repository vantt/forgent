//! The short lock within one machine. It queues the writers of one store; it gives no right over another clone, and
//! the store never holds it while it waits for a durable place or a peer.
use crate::error::Error;

/// Held until it is dropped.
pub trait LockGuard {}

pub trait Lock {
    /// Waits a bounded time; then `store-lock-timeout`. An adapter also refuses here when the store it guards is no
    /// longer the one in use, because every write passes through.
    fn acquire(&self) -> Result<Box<dyn LockGuard + '_>, Error>;
}
