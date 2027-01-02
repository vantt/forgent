---
id: p-7mquufufe4
title: A discussion's short and directory addresses are read and claimed as two items
status: done
statusC: done
priority: P2
area: unplaced
workType: task
created: 2026-12-20
createdBy: supervisor:fgos-grb4@fg-server2
---

# Why

The wake view (supervision.rs discussion_status) reads only discussion:<ds-id>, so a discussion settled only under its directory address is not seen; planner claims are per given address, so both addresses can be claimed separately; and 'settled under any address wins' ignores a later status under the other address. Reported by the lead of plan 261220-1821-fast-p-by4qglvlfb at close (help event 8c7a0b3c33206b84, main 29909d5389).

# Done when

Both address forms of a discussion resolve to one item for status reads, the wake view and planner claims, and the latest status wins regardless of address.

# Notes

Three follow-ups (1-3) from the same close folded into one row: same cause.
