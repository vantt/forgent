---
id: p-ruv3qjcgpj
title: The rows near-duplicate threshold separates real duplicates from related rows
status: done
statusC: done
priority: P2
area: semantic-search
workType: task
discoveredFrom: p-peokivdmox
created: 2026-12-16
createdBy: lead:fgos-u4ra@fg-server2
---

# Why

Named debt of plan 261210-1810-semantic-search-space, criterion 11. The space rows still declares 0.93 as provisional. Measured on 72 labelled pairs over 110 real rows: at 0.93, 12 of 20 duplicates are refused and so are 10 of 42 distinct pairs; at 0.956, 8 of 20 and 0 of 42. No single threshold separates them.

# Done when

spaces.v1.json carries a measured value and its source for the space rows instead of provisional, chosen between refusing at about 0.956 with advice below it and scoring a narrower text (title and Done when), with the measure recorded on the same labelled pairs.

# Notes

Evidence: plans/261210-1810-semantic-search-space/reports/measure-rows-threshold.md and rows-pairs.json.

Decided 2026-12-16 (owner approved the row; the secretary chose): refuse at about 0.956 and give advice below it (0 of 42 distinct pairs refused). Record the measure on the same 72 labelled pairs. Scoring a narrower text is not chosen.

Planner input, 2026-12-16: the fast lane refused this row because the advice below the threshold changes the guarded contract `packages/work-item/contracts/backlog-door.v1.json` and the change is ten files, so it needs a full plan. Scoping, file list and what is already measured: plans/261216-1435-fast-p-ruv3qjcgpj/reports/lead-261216-1441-fast-lane-escalated-rows-threshold.md. No worktree and no code exist. The plan must choose the advice floor knowingly: at 0.84 about 68% of unrelated pairs would also get advice.
