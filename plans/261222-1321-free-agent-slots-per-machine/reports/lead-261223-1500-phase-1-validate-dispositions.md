# Phase 1: dispositions of the plan validation

Case `wf-run-1797955385395-50e0565e`, ticket `c-213201-1797955738121`, outcome `findings`. The producer and both red-team
passes say READY WITH CONSTRAINTS; both reviewer passes say NOT READY, over the first two rows. The reviewers found no
lock-order cycle and no lost wakeup.

| Finding | Disposition |
|---|---|
| A waking head refused for a full pool falls back to a second, fresh session and marks its resume refused | accepted: the pool refusal is checked before the fall-back (step 6, with a vector) |
| After the handover nobody gives the account lease back | accepted: refused before the handover in the normal case; released after `adopt` in the remaining race (step 6, with two tests) |
| Each refused head leaves a kept pane, and `terminal_slot.rs` is outside the footprint | accepted without widening the footprint: the pool is asked before a pane is allocated (step 6). A pane can remain only when the seat is lost between the question and the take |
| `lane-door` has no wait of its own while a head's `waitMs` is 0 | accepted: 5 seconds, bounded (step 2, with a test) |
| A read-only probe can make a free seat look taken | accepted: a bounded second sweep (step 2, with a test) |
| An old release beside the new one can exceed L, not only change the order | accepted: the plan's risk row states it as a transitional exception, for the release note |
| Nothing proves that a stale sidecar counts for nothing | accepted: a test |
| Marker ids collide across projects and hold a `:` | accepted: a digest over project and role, in `seat-waiting/` (step 1, with a test) |
| An adopted agent's seat is held only during the adopt call | recorded: existing behaviour, stated in step 5 |
| The impact posture is degraded | accepted as a fact of the report: callers were cross-checked with `rg` |

## Findings on the written code

Runs `unit-run-1798012022582-3af8e7e5` (commit `7ca2be645d`) and `unit-run-1798018443835-a6fedfe4` (commit `a4366c5edc`).

| Finding | Disposition |
|---|---|
| A later project could take the last head seat because free worker seats were counted for heads | fixed in `a4366c5edc`, with a test |
| `free_for` ignored the project's own fresh markers of the other kind | fixed in `a4366c5edc`, with a test |
| `machine_capacity.rs` and the changelog fragment are outside phase 1's list | accepted: both are in the plan's footprint |
| `free_for` starts the wait at now for a worker whose own marker expired, while `ask_seat` keeps its first `since` (`lanes.rs:849`) | accepted, not changed: `free_for` answers for a new asker and cannot know which expired worker marker still has a live owner, so counting one would let a dead worker's age stand in for a new one. A live worker retries every second and its marker lasts 10 seconds. The error is on the safe side: the view can report one seat too few, the take itself stays right |
| The renamed heading of run-supervisor spec 5.4 breaks two links in the session-host spec | to fix before main is merged: the old heading comes back in phase 4's first writing run |
