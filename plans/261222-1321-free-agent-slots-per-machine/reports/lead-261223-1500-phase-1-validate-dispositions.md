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
