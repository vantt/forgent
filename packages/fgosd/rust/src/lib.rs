//! `fgosd`, the one daemon of a user account: it pulses the scheduler of every fgOS project on the machine
//! (`docs/platform/fgosd/spec.md`). This library holds the decisions, which are pure ([`decide`]), and the
//! files people and doors change ([`files`]); nothing here starts a process or reads a clock.

pub mod decide;
pub mod files;
pub mod parts;
