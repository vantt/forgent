---
id: p-lkji3wavxl
title: fgos edit has no field to clear a stale reason/parkReason left over from a system-error park…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos edit has no field to clear a stale reason/parkReason left over from a system-error park event, even after the item reaches status:done and is closed by a human. Confirmed live on 3 done+closed items (tsk-64h, tsk-2sr, tsk-3um), each still carrying "commit X is no longer reachable from fgw/<parent> — the merge may have been force-pushed away or history rewritten" in its reason field, even though for tsk-64h and tsk-3um the actual content is confirmed present on main (git merge-base --is-ancestor / grep checks run directly), and tsk-2sr's underlying substance appears to have been carried forward by later edits to the same file under different wording. This is the same class of stale field tsk-3ft already diagnosed for tsk-47e (D2: diagnostic-only, never auto-recover) — but tsk-3ft's fix scope only covered making checkMergeStillResolves's failure message distinguish reset-to-divergent-history from genuinely-lost; it never added a way to clear the stale reason text once a human has manually confirmed safety and closed the item. Proposed fix: extend fgos edit's patchable field set (or add a narrow new verb) to let a human-confirmed-safe closed item have its reason/parkReason field cleared or annotated as resolved, so a future reader of fgos show/fgos list doesnt mistake historical park text for a live problem. Related: tsk-3ft (diagnostic precedent), tsk-64h/tsk-2sr/tsk-3um (evidence instances). Note: tsk-2jz (status doing) is independently investigating the same underlying false-block mechanism for these same 3 items at the detection layer (checkMergeStillResolves) — this new item is about the separate, narrower after-the-fact field-clearing capability, not a dependency of tsk-2jz.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3hks
old status: blocked
kind: bug
deps: none
refs: none
