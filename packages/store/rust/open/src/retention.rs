//! The bounded work of retention on the store's normal path.

use crate::door::OpenStore;
use fgos_store_core::error::Error;

impl OpenStore {
    /// Called at the end of a command that used the store. Nothing is pruned or deleted yet.
    pub fn retain(&self) -> Result<(), Error> {
        Ok(())
    }
}
