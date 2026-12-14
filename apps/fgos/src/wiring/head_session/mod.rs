//! The head verbs the host answers itself: `session list` here, start and stop next (session-host spec, D-ADR0090
//! (target shape of the session layer once its Node goes)). The rules live in the crates (the placement record and the
//! lineage folder in `fgos_session_host`, the cage in its permission table); this module is the wiring over them.

pub mod list;
