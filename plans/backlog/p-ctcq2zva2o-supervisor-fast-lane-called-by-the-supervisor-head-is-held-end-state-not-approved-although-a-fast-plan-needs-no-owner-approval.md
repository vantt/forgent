---
id: p-ctcq2zva2o
title: supervisor fast-lane called by the supervisor head is held end-state-not-approved, although a fast plan needs no owner approval
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-5lgw@fg-server2
---

# Why

On fg-server2, 2026-12-24 12:48, head:supervisor-forgent ran fgos supervisor fast-lane p-tihkmihglu. The plan landed (092683e7c1) but was not admitted: hold plan-record-refused: end-state-not-approved, and the plan had no record. One minute later the same head ran fgos backlog set on the same plan with status ready and it was accepted. The approval rule (needs_owner in apps/fgos/src/wiring/backlog_host.rs) covers planners, shapers and a head call whose persona did not resolve, so the likely cause, not proven, is that the fast-lane path (set_ready in apps/fgos/src/wiring/supervision.rs) does not resolve the calling head's persona while backlog set does. A fast plan then stays without a record until someone sets it by hand.

# Done when

fgos supervisor fast-lane called from a supervisor head records the plan ready and goes on to admission; the approval rule does not apply to a lane: fast plan or the caller's persona resolves on that path; a test in the owning module covers a supervisor head's call.

# Notes

Found by the supervisor on event 2f9a63c06ad258f9. The rule came with 803a0fbe58 (2026-12-23).
