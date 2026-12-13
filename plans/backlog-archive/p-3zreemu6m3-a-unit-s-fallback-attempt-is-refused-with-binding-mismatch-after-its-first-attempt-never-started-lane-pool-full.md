---
id: p-3zreemu6m3
title: A unit's fallback attempt is refused with binding mismatch after its first attempt never started (lane-pool-full)
status: done
priority: P2
area: runner
created: 2026-12-03
createdBy: lead:fgos-o3ok@fg-server2
---

# Why

On 2026-12-03 two code:implement units (unit-run-1796307162368-22700aa9, unit-run-1796307163569-78d53f93; plan 261203-1922 phases 3 and 7) bound deepseek/thehive, waited about 15 minutes, and were abandoned with start-refused:lane-pool-full. The runner then created fallback assignment producer/1-fb1, and executeAssignment refused it: 'binding mismatch: recomputed { executor: gemini, pool: gemini } does not match assignment { executor: deepseek, pool: thehive }'. The ticket failed with exit 4, so the unit never ran and the lead had to relaunch it by hand.

# Done when

A unit whose first attempt is abandoned not-started either waits for a lane or falls back to an attempt whose recorded binding matches the binding executeAssignment recomputes; a test owns the fallback-after-not-started case.

# Notes

Tickets c-3888-1796307161784 and c-3918-1796307162916. Seven units were launched at once on fg-server2; the lane pool held fewer. Related: p-ldgg5up76w (deepseek output-limit).

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 92a43ab255: walk_state_of rebuilds continuity for lost-brief and rotation fallbacks and the step fallback carries failedAccounts, so legality's recompute agrees with the bind; proof tests/unit_run.rs over walk_state_of for the three shapes. This row file existed only untracked in the main checkout until this landing.
