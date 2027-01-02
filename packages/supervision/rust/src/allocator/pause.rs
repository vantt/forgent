//! What this machine does with a head whose entry is told to pause or to resume. A pure table: the host answers how
//! the head stands, and does each step in the order given.

use crate::ledger::{Action, Status};

/// How the head of an entry stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Head {
    /// Proven gone: asleep or ended.
    Gone,
    /// Idle with no running ticket, on proof.
    Idle,
    /// Working, or not proven either way.
    Busy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Mail it once to reach a safe point, save and stop.
    AskToStop,
    Sleep,
    SayPaused,
    /// Mail it once to go on.
    GoOn,
    /// Start it with the wake that exists, ahead of any start not yet taken.
    Wake,
    SayRunning,
}

/// The steps for an entry `status` under the direction `action`. `asked` says this machine already mailed it to
/// stop. A head that does not stop stays `running`.
pub fn next(status: Status, action: Action, head: Head, asked: bool) -> &'static [Step] {
    use Step::*;
    match (status, action) {
        (Status::Running, Action::Pause) => match head {
            Head::Gone => &[SayPaused],
            _ if !asked => &[AskToStop],
            Head::Idle => &[Sleep, SayPaused],
            Head::Busy => &[],
        },
        // The wait ended before the head stopped.
        (Status::Running, Action::Resume) if asked => match head {
            Head::Gone => &[Wake],
            _ => &[GoOn],
        },
        (Status::Paused, Action::Resume) => match head {
            Head::Gone => &[Wake, SayRunning],
            _ => &[SayRunning],
        },
        _ => &[],
    }
}
