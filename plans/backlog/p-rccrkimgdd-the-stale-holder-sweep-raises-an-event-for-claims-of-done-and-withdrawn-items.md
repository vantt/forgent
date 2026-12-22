---
id: p-rccrkimgdd
title: The stale-holder sweep raises an event for claims of done and withdrawn items
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-6ptl@fg-server2
---

# Why

On 2026-12-22 the presence of fg-server2 stopped for 40 minutes (16:24Z to 17:05Z) around a reboot. The claim sweep then raised 45 claim-holder-stale events at once on the supervision queue. 24 named items that were done and 4 named items that were withdrawn: nobody will ever take those claims over, so every one was noise. The number grows with every plan and discussion that ends, because the claim record of an ended item keeps its holder.

# Done when

A machine whose presence is stale raises claim-holder-stale only for items that still have work: a claim on a done or withdrawn plan or discussion raises nothing and is never taken over. A test in the owning supervision or work-item proof shows both cases.

# Notes

Seen in supervisor wake 2026-12-23 00:15 (+07) on fg-server2. Code read: claim_moves and claim_sweep in packages/supervision/rust/src/watcher.rs, take_claim_over in packages/supervision/rust/src/keep.rs. Not checked: whether ending an item should release its claim instead, which would remove the cause at the source.
