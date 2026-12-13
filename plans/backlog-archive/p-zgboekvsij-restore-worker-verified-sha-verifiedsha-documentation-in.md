---
id: p-zgboekvsij
title: Restore --worker-verified-sha/verifiedSha documentation in…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Restore --worker-verified-sha/verifiedSha documentation in .claude/skills/fgos-coding-implement/references/{implement-and-collaboration.md,return-mechanics.md} on main, regressed by an incidental npm run build:skills side-effect during commit 180f58cf (merged via fgw/tsk-3gr, tsk-ri8's own out-of-process dispatch landed on the wrong branch). A prior revert-based restore attempt (fgw/tsk-ri8 commit 7657f290) did not survive the 3-way merge because it reverted-to-match-base instead of forward-applying the content -- this item forward-applies the correct verifiedSha content as a fresh diff against current main.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-os6
old status: blocked
kind: feature
deps: none
refs: none
