---
id: p-kocmvdgak7
title: A land that holds the merge slot is refused land-abandoned-writer-mismatch when another live writer is still waiting for the slot
status: proposed
priority: P1
area: git
created: 2026-12-06
createdBy: secretary:fgos-rcm2@fg-server2
---

# Why

2026-12-06: when two leads land at the same time, the land that holds the merge slot is refused with land-abandoned-writer-mismatch because the other writer's pre-attempt Intent chain is still alive (that writer is waiting for the slot, not dead). The earlier row p-m5m2gjh2mt (done) only handles the case where the other writer has died. Evidence: tickets of lead 1653 c-117156, c-115425, c-115624 and c-119892 (p01 refused 3 times) while the land of plan A2 went through. Code: packages/git/rust/src/land.rs lines 556-577. Reported by the supervisor. Same blockage family: fgos backlog add gives up after waiting 5 seconds for the merge slot (merge-slot-busy), which is also a bottleneck. This morning A1 phase 1 was refused 3 times, about 40 minutes lost. Owner said at 10:11: if it really hurts speed and stability, fix it early.

# Done when

When two writers land at once, the land holding the merge slot is never refused because of a live writer's pre-attempt Intent chain: the land either queues behind it or ignores a chain whose writer is alive and does not hold the slot. A test covers two concurrent lands, one waiting for the slot, and shows both land without land-abandoned-writer-mismatch. Also: fgos backlog add waits for the merge slot long enough (or queues) instead of giving up after 5 seconds with merge-slot-busy.

# Notes

Related: p-m5m2gjh2mt (dead-writer case, done). Unblocks parallel lead lands. Owner standing order (2026-12-06 10:11): handle this early; goes into plan A2 as a phase alongside phase 9 (phase 9 also edits land.rs).
