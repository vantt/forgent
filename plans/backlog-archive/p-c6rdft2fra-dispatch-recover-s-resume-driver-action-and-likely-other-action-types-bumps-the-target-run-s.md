---
id: p-c6rdft2fra
title: dispatch recover's resume-driver action (and likely other action types) bumps the target Run's…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

dispatch recover's resume-driver action (and likely other action types) bumps the target Run's controlEpoch and writes a recovery-commands.jsonl entry, but does NOT clear the separate per-assignment dispatch.claim lockfile (.fgos/assignments/<id>/dispatch.claim) that createAndExecuteSessionTask checks before permitting a new dispatch attempt for that assignment. Confirmed live 2026-09-16: a coordination-session-owned Run whose wrapping process was killed (system memory pressure) left status:running with a stale dispatch.claim; calling dispatch recover with a fresh recommendation and applying it (outcome:applied, controlEpoch bumped) did NOT unblock a retry -- 'a dispatch is already in progress ... refusing to spawn a second concurrent executor run' still fired until the dispatch.claim file was deleted by hand. Fix direction: the recovery door's own liveness-verified apply path should also remove/invalidate the stale dispatch.claim for the same assignment+run when the action confirms the prior attempt is dead, so recover is a genuinely complete unblock rather than a partial one requiring undocumented manual filesystem cleanup.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3lk
old status: todo
kind: bug
deps: none
refs: none
