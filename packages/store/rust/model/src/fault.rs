//! One rule broken at a time, to show that the check which guards it goes red. A fault is injected around the calls
//! into the core, or into the stand-in component; the core itself has no switch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// N1: nothing written after a withdrawn number is let go.
    NoWaivers,
    /// N2: another clone's floor is taken over instead of merged.
    TakeTheirFloor,
    /// N3: the floor is a point in the order: what was written before it and arrives later is refused.
    FloorIsBarrier,
    /// N4: a clone takes only what the writer itself hands over.
    RefuseRelayed,
    /// N5: a ledger turned durable again starts from the floor's states alone.
    HandoverFromFloorOnly,
    /// F1: a closing drops numbers, not hashes.
    WithdrawByNumber,
    /// F2: a floor keeps no states.
    FloorDropsStates,
    /// F3: the latest value is chosen by the clock.
    LatestByClock,
    /// G1: a floor records numbers only, and everything below it is refused.
    FloorWithoutHashes,
    /// G2: a closed id takes no further closing.
    OneClosing,
    /// G3: the keeper's rounds are a number, not a set of starts.
    CountStarts,
    /// G4: a given-back start is forgotten instead of remembered as given back.
    ForgetGiveBacks,
    /// G5: two writes on one step have no tie rule.
    NoTieRule,
    /// G6: the step counter is written into the event's time.
    StepAsTime,
    /// Only unbroken runs travel: an event held above a gap stays where it is.
    GapsStayHome,
    /// Clones compare only the last event of each writer.
    LastHashOnly,
}
