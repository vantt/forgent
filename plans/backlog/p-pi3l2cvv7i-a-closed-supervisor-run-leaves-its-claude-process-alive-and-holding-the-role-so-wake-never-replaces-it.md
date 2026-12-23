---
id: p-pi3l2cvv7i
title: A closed supervisor run leaves its claude process alive and holding the role, so wake never replaces it
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: agent:claude-6he6@fg-server
---

# Why

2026-12-22: supervisor gen 28 finished at 14:45 but its `supervisor done` was refused repeatedly with role-pending-rotation (generation 27 still holds the role). The run was then cancelled and closed (closed.json), yet the claude process stayed alive and kept the Identity role for 28 minutes. `fgos session stop` answered stopped:true and wrote retiredAt without killing it, and `supervisor wake` answered already-live or started (session start only fronts the role holder), so no supervisor looked after the heads and leads sat idle. Fixed by hand: kill the orphan pid, then wake.

# Done when

1. A run whose closed.json exists never leaves its agent process holding a role: stop/close ends the pane process, or Identity stops counting it live. 2. `supervisor done` is not refused by an older generation that already ended. 3. `supervisor wake` over a role holder whose run is closed starts a fresh head, never reports started after only fronting. One owning proof per behaviour.

# Notes

Open question: why rotation generation 27 never completed. Code: apps/fgos/src/wiring/head_session/stop.rs (end_head, retire), start.rs (front on live holder), packages/supervision/rust/src/wake.rs (decide).

Evidence 2 (2026-12-22): a second orphan (gen 30's claude) held the role the same way and was killed by hand. Related closed row p-7ug5z2ekpr (a head that stays live after its wake) is the earlier face of the same gap: it fixed the logged-out and idle cases but not a holder whose run already closed.
Fix landed d08530e804: `session stop` now ends the agent process Identity recorded for the stopped head, by pid and start time, after the pane is retired. This covers done-when 1 and, through it, 3. Done-when 2 (an ended older generation refusing `supervisor done`) is not addressed and stays open, as is the root cause of why the run closed without ending its agent.
