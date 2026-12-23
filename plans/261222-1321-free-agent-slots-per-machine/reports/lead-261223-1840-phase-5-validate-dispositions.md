# Phase 5: dispositions of the plan validation

Case `wf-run-1798024583606-0989748a`, ticket `c-281232-1798024911236`, outcome `findings`. Both producers and both red-team
passes say READY WITH CONSTRAINTS; both reviewer passes say NOT READY, over the marker lock, its freshness and the
admission-only entry. Nothing reopens an owner decision, and every change stays inside row 5 of the footprint.

| Finding | Disposition |
|---|---|
| A plan admitted in this wake is subtracted twice | accepted: one set of roles (step 1, with a test) |
| "Due but no seat" is undefined; sleeping or parked leads would block new plans for hours | accepted: defined by what the keeper would start now (step 1, with a test) |
| The subtraction would hold plans in fixed mode that start today | accepted: fixed mode changes nothing (criterion 5) |
| The held roles cannot be read from the keeper's decisions or from admission's answer | accepted: read the holds, return admission's (step 2) |
| `refusedBy` is not specified | accepted: `ask_seat` decides, a reservation is `order`, a floor is `floor` (step 2) |
| "Delete all others" drops turns after a broken pass or of a lead started by hand | accepted: only after a complete pass; a launch's own fresh marker stays (step 2, with tests) |
| Marker writes are not under the seat door; what a busy door means | accepted (step 2, with a test) |
| Three keeper intervals against the fixed 3 minutes | accepted: three intervals, at least `HEAD_FRESH_MS`. A launch may shorten it for one run; the next keeper run restores it |
| `lane-pool-full` ends the pass, is matched with its message, and two places count rounds | accepted (step 4, with a test) |
| A worker's refusal never reaches the keeper | recorded: as today, the question before the start covers it |
| `start_hold` serves read-only callers; one start budget for two pools; the `heads` key of `slots`; thresholds are in no file | accepted (steps 4 and 5) |
| The entry without `decide` needs a named port | accepted (step 3) |
| A planner waiting for approval keeps its seat | recorded in the supervision spec; it follows from the settled decisions |
