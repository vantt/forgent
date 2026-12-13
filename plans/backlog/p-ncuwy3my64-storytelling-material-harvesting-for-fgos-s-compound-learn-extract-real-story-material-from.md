---
id: p-ncuwy3my64
title: "Storytelling-material harvesting for fgOS's compound-learn: extract real story material from…"
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Storytelling-material harvesting for fgOS's compound-learn: extract real story material from captures already recorded, per-item at the compound stage, and store it as a pointer catalog rather than writing prose. Split out of tsk-28x by D-tsk28x-12 (2026-08-25) -- tsk-28x keeps the identity axis / topic registry / writer skill; this item owns HARVESTING data, a different job entirely. Deliberately NOT dependent on tsk-28x: the material record lives in .fgos/, not in docs/, so it does not wait on the registry. Settled design carried over from docs/history/compound-learn-artifact-registry/DISCUSSION.md rounds 5-8, do not re-derive: (1) PER-ITEM at compound stage, not a batch scan -- the ranking signal the tsk-1hy probe found (round-count-per-item) is a property of the item itself, and pickNextRetrospectiveItem (src/state/retro-pool.mjs) already receives rawEvents; a batch sweep would be a new remember-to-run step, exactly the shape measured failing at 32% for fgos-indexing. (2) Selection is an ABSOLUTE THRESHOLD, not relative ranking -- carry the known cost: absolute thresholds do not self-calibrate (too low floods, too high yields nothing for a month, and the bar goes stale as items get denser), so it belongs in config with periodic review. (3) A material record is EXTRACTED MATERIAL, not a written article -- named material:draft / extracted_material per D-tsk28x-15; it is a POINTER CATALOG with short verbatim quotes (commit sha, files touched, a few quoted lines) so a person opens the real thing, never a copy of the diff. Content per the product owner: story idea plus real evidence -- struggle/problem to solution, real exchanges, real code, real commits. Known-unfinished work this item must do: (a) item-to-commit linking uses the commit-message convention type(id): -- measured 85 percent coverage over the last 800 commits; do NOT use branch names (fgw/<id> is deleted after merge) and do NOT use branchHeadAtTake (tsk-2zv: recomputed on every reclaim, swallowing earlier commits); must descend the child tree via the parent field because the real code often lives in child items (tsk-19j's code is in tsk-19j-2/-3/-4). (b) The ask vein carries a SECOND boilerplate layer nobody has filtered yet (beyond the four decision-rationale patterns already filtered) -- filter before applying any threshold or the measurement runs on noise. (c) round-count-per-item is a GROUNDED CANDIDATE, not a proven signal: bee could pick signals by AUC because it had a hand-labelled set, fgOS has none -- do not lock it as if measured. (d) The struggle-to-solution shape has NEVER been measured at scale: only 2 examples (tsk-19j, tsk-1ca), and this discussion has twice retracted conclusions drawn from samples that size -- measuring how many items carry BOTH halves, not just the stuck half, may warrant a second read-only probe like tsk-1hy. Evidence base: docs/history/compound-learn-artifact-registry/reports/tsk-1hy-storytelling-material-probe-report.md (tsk-1hy, delivered) -- 10119 events, 314 ask events across ~230 items, 778 singleton rationales after filtering.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-422
old status: todo
kind: feature
deps: none
refs: none
