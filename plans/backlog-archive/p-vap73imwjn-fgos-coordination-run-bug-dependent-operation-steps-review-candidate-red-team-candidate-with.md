---
id: p-vap73imwjn
title: "fgos coordination run bug: dependent operation steps (review-candidate/red-team-candidate with…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos coordination run bug: dependent operation steps (review-candidate/red-team-candidate with contextRefs: [$ref:produce]) dispatch and complete even when the produce step's own assignment tracking reports 'failed' with 'agent prompt produced no observed state change within 5000 ms' — but the underlying herdr pane keeps running and the Doer's real work lands LATER (after the dependent steps already settled). Confirmed live 2026-09-10 on rust-host-r1-kernel--p04: doer assignment op_009 failed at 11:29:05 (9s duration, dispatch-briefing timeout, not a real content failure), reviewer op_010 settled 11:32:35 ('agent-result.json failed schema validation'), red-team op_012 settled 11:36:28 (falsely claimed 'all attacks passed, no defect' against effectively empty state), but the doer's real commit (37321ec5, Cargo workspace skeleton, later independently verified clean by the Lead) did not land until 11:37:06 -- AFTER both dependent steps had already run and reported against stale/absent state. Consequence: a review-only recheck session had to be opened from scratch since the original reviewer/red-team results were meaningless (reviewed nothing). Fix direction: dependent operation steps whose contextRefs reference a failed produce assignment should refuse to dispatch (fail closed) rather than proceeding against stale state; separately, the doer's own briefing-timeout detection (5000ms 'no observed state change') may be too aggressive relative to how long a herdr pane can legitimately take to start visibly acting, causing a false-failed status on work that is in fact proceeding.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ty
old status: todo
kind: bug
deps: none
refs: none
