---
id: p-grtna5d2iz
title: Orphaned runtime claim + deterministic generateId collision has no recovery command -- discovered…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Orphaned runtime claim + deterministic generateId collision has no recovery command -- discovered while recovering from tsk-46v's events.jsonl truncation

Description:
While redoing the tsk-67t2 spike after its events were lost to the events.jsonl truncation (tsk-46v), resubmitting the identical task text reproduced the identical item id -- generateId (src/intake/classify.mjs:124) hashes only the title, and the durable work record for tsk-67t2 no longer existed post-truncation so the collision check (existingIds) didn't block it. But .fgos/runtime/claims/tsk-67t2.json (the orphaned claim from the original, now-vanished, submit+pick) still existed and IS keyed by that same id -- fgos pick tsk-67t2 refused with 'already claimed by claimId clm-...', even though fgos list --id tsk-67t2 showed a fresh work.status:todo record with no matching active claim from the durable event log's own point of view.

This is a durable-state vs ephemeral-claim-state divergence with no documented or mechanical recovery path:
- docs/how-to/recover-a-stuck-doing-claim-after-worktree-creation-failure.md does not cover it -- that runbook is for status:doing with a missing worktree; this case is status:todo (or any non-doing durable status) with a claim file that still thinks it's held.
- src/state/runtime-coordination.mjs's acquireClaim (via src/runner/claim-port.mjs, isReclaimEligible/claim-liveness.mjs) only reclaims a stale claim by WORKTREE ACTIVITY LIVENESS threshold -- it has no path that checks 'does this claim's own id even still have a matching durable status that would justify the claim' before refusing.

Workaround used (not a fix): reworded the resubmit's title text so generateId produced a different, non-colliding id (tsk-3rn), sidestepping the collision entirely rather than clearing the orphaned claim.

Scope: decide whether acquireClaim/isReclaimEligible should also reclaim when the durable work.status no longer supports the existing claim record (e.g. status is todo/nonexistent while a claim file says otherwise), or whether a dedicated recovery verb/doc is the right shape instead -- similar in spirit to /fgOS:unlock but for a per-item claim record rather than the main-checkout lock.

Verify:
A reproducing test or manual repro (submit -> pick -> simulate durable-state loss e.g. via a direct events.jsonl edit in a throwaway fixture -> resubmit identical title -> pick) demonstrates the fix either auto-reclaims or gives a clear, documented recovery command -- not a silent 'already claimed' refusal with no path forward.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-uio
old status: blocked
kind: bug
deps: tsk-46v
refs: none
