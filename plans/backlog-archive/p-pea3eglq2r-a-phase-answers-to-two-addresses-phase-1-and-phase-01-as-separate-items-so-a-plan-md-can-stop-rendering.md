---
id: p-pea3eglq2r
title: "A phase answers to two addresses, #phase-1 and #phase-01, as separate items, so a plan.md can stop rendering"
status: wontfix
statusC: dropped
area: work-item
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-jl2s@fg-server
---

# Why

On 2026-12-25 on fg-server plan 261224-0737-doctor-scope-change-meets-its-proof held both `#phase-1` (running, written by its lead) and `#phase-01` (parked, written by a supervisor), each with its own version. plan.md on main showed the phase parked. Every checkpoint then skipped the file with land-reverse-load-refused: phase:1 transition-not-allowed, reason-required, from running to parked. A reader of one address sees a different status from a reader of the other; the lead of 261224-0746 writes both to stay safe.

# Done when

Both spellings of a phase number read and write one item, or the spelling the plan does not use is refused with the right one named; plans that already hold both are settled to one status; the checkpoint renders plan.md of 261224-0737.

# Notes

The link between the double address and the refused render is inferred from the two records and the refusal text; the code was not read. The supervisor skill writes `#phase-<id>` without saying which spelling.
