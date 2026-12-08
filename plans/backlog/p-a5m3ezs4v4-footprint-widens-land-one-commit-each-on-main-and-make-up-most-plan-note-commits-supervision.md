---
id: p-a5m3ezs4v4
title: Footprint widens land one commit each on main and make up most plan-note commits (supervision)
status: done
priority: P2
area: supervision
created: 2026-12-02
createdBy: supervisor:fgos-fd76@fg-server2
---

# Why

The watcher event main-notes-outrun-code for 2026-12-02 21:00-22:00 UTC counted 22 commits on main, 13 of them plan notes; 7 of those 13 were `fgos supervisor widen` commits of plan 261202-1059. Since 2026-12-02 main took 40 widen commits across five plans, often two or three for the same phase and criterion (261202-1059 phase 1 and phase 4, 261202-0538 phase 3 and phase 8, 261202-1740 phase 4). Each widen passes the land door and its merge slot, so it delays every other land, which is the cost the writes-to-main rule names.

# Done when

A running plan's footprint widen no longer costs one main commit per call: either the widened paths reach main with the phase's own land, or repeated widens of one phase collapse into one commit. The next main-notes-outrun-code hour shows widen commits no longer as the largest note kind. Whether planners under-trace footprints (the root of repeated widens) is answered with evidence in the closing report.

# Notes

Evidence: `git log --since=2026-12-02 --format=%s | grep 'widen phase'`. Related rows: p-rjzck3f7mg (notes off main), p-huydgzc2wv (the watcher count), p-lfsc4czpgh (the widen door), p-3w52u3aw72 (widen keeps only the last path, which may explain repeated widens of the same phase).

Plan 261205-1653 (2026-12-07): 0 widen commits among the 322 main commits since 2026-12-05 07:47Z; the plan's three widens on 2026-12-07 reached main inside its own checkpoint commit 6b17fcf119. Planners do under-trace: 7 of the plan's 11 phases needed a widen (2, 3, 5, 6, 9, 10, 11).
