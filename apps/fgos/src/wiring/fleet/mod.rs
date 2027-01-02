//! The door for the owner's other machines: `fgos fleet ask` sends a listed question, and `deliver` of the
//! `fleet-query` channel ([`receive`]) answers one. The rules are `fgos_fleet_coordination`; the effects are here.

pub mod ask;
mod builds;
mod queries;
mod receive;

pub use receive::deliver;

use std::path::{Path, PathBuf};

/// Where the replies to this checkout's calls are kept, one directory per call.
fn replies(main: &Path) -> PathBuf {
    main.join(".fgos/runtime/fleet/replies")
}
