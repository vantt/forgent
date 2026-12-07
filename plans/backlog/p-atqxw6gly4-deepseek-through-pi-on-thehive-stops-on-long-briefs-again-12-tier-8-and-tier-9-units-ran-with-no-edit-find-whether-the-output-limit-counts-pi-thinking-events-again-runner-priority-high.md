---
id: p-atqxw6gly4
title: "Deepseek through pi on thehive stops on long briefs again: 12 tier-8 and tier-9 units ran with no edit; find whether the output limit counts pi thinking events again (runner, priority high)"
status: proposed
priority: P1
area: unplaced
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

On 2026-12-04 four tier-9 units bound deepseek (thehive/deepseek-v4.1-flash) through pi and read the plan and code for 35 minutes (phase 1: 167 tool calls, 28 MB of thinking output, zero edits), then timed out or hit the output limit; tier 8 phases 2, 4 and 5 failed the same way. Five more tier-9 units were refused lane-pool-full twice. Earlier rows p-3jtwwzchjl (output limit counted every pi thinking event), p-n7k252st2o and p-2gucjbaqev are done, so this is either a recurrence or a new cause. Also unexplained: the lead says bind fell to deepseek while dispatch explain for code:implement walks gemini then claude. The owner confirmed agy-tetcu72 works and the gemini model names are valid.

# Done when

The cause is named with evidence from the failed unit runs (the output limit, a timeout, a bind refusal text, or a pool problem) and recorded; the fix or the decision to drop deepseek from code:* is applied through the config door; one real unit with a long brief finishes on the route, or the route is reordered so none lands on deepseek. The disagreement between the live bind and dispatch explain is resolved or opened as its own row.

# Notes

Owner order 2026-12-04: use claude first now (q-ndntnkx57f option A) and investigate at the same time. Start from p-3jtwwzchjl: its Why says to check whether this is the same cause before opening a second item.

Phase 17 fixes landed at 7c5e531e23 and f25bdca28e; one long brief passed on deepseek (unit-run-1796439921225-95b2f71d, 32 m) but three later long briefs timed out at the 35-minute deadline on deepseek/thehive (unit-run-1796442089977-890b1fe9 twice, unit-run-1796446344153-0e7469df), so claude stays first for code:implement and the row stays open.

Plan 261205-1653 (2026-12-07): the reorder clause is half met: code:implement runs claude first (ce8a0f00dc), but code:test and code:refactor still try gemini then deepseek; deepseek settled 5 ok of 63 since 2026-12-05 07:47Z.
