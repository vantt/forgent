---
id: p-eyasteoo6w
title: A fgos.run.attempt record carries no failure reason, so execution failures and blocked attempts cannot be classed or fixed
status: done
priority: P2
area: observe
created: 2026-12-08
createdBy: supervisor:fgos-av2w@fg-server2
---

# Why

The measured report `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md` (2026-12-08) found 100 run attempts, 49 not passing: 27 `execution-failure` (12 deepseek, 6 openai, 7 claude) and 13 `blocked`. None of them records why, so the top causes of wasted seat time cannot be ranked: execution failures hold 55% of attempt wall time and 77% of the input tokens that have a count.

# Done when

An attempt record names a failure reason (a small closed set), the metrics query can group by it, and the report can rank causes of non-passing attempts from real records. Unit and attempt records also name the workflow, pattern and council seat when one applies, and the two council definitions (`council-attempts-by-outcome`, `council-retry-share`) filter to councils and answer with real counts.

# Notes

Source: `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md`, ranked causes 1 and 2. Follow-on of p-24dxhwq7zr, which stays proposed until this and the two sibling rows land. Owning component: observe / ops-metrics record shape.

Also carries the sibling draft for ranked cause 3 (refused as a near-duplicate of this row): `fgos.workflow` is absent on all 103 unit records and `fgos.persona` on all 100 attempts, and no council seat name exists in the store, so the council definitions answer for every run attempt, not for councils. Owning component for that half: observe / workflow run records.

Closed by `2fc660b6eb` (plan 261209-0854-heads-records-and-doctor, phase 1): the unit summary's attempt object and the `fgos.run.attempt` record carry the failure category and reason from the run outcome, workflow and pattern are projected, and the two council definitions filter to workflow-run attempts. Seat name is not added: the store still names no council seat.
