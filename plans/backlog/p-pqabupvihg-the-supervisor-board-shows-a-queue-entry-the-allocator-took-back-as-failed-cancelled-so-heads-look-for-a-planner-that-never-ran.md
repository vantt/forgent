---
id: p-pqabupvihg
title: The supervisor board shows a queue entry the allocator took back as failed/cancelled, so heads look for a planner that never ran
status: proposed
area: supervision
workType: task
created: 2027-01-02
createdBy: supervisor:fgos-o4sf@fg-server2
---

# Why

When a listed item no longer has room, the allocator ends its never-started entry with status failed and reason cancelled (packages/supervision/rust/src/allocator/assign.rs, the None arm over run.next). The board then shows the item as failed and gives no held reason, although it is only waiting. On 2027-01-02 p-e3arjew7jh, first in the value order, read as a failed planner; the supervisor and the secretary exchanged three mails and a help event to find a cause. Nothing had failed: the entry was listed and taken back five times in eleven hours, and the item was held because planner room was 0 (person-waiting).

# Done when

An item whose last entry was taken back before it started is shown on `fgos supervisor board` as open, with the reason that holds it now (for example person-waiting); failed is shown only for work that started or was lost; an owning board test proves both.

# Notes

Evidence: .fgos/runtime/allocator/snapshots decisions of 2027-01-01 22:10 to 2027-01-02 07:55 (steps 15, 20, 22, 27, 36). Also worth checking in the same change: whether listing and taking back the same item repeatedly is intended.
