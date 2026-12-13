---
id: p-5pnjvjyux3
title: "Sharper root cause for tsk-12j: the account-concentration is caused by…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Sharper root cause for tsk-12j: the account-concentration is caused by src/runner/dispatch/assignment-runner.mjs:1104-1109's deliberate read-only-assignment executor redirect (resolvedExecutorId = isReadOnlyAssignment(...) && defaultExecutorId==='claude' && cfg.executors['claude-reviewer'] ? 'claude-reviewer' : defaultExecutorId). This is intentional safety (prevent a review/red-team role from getting git-write Bash grants), added per a prior red-team finding (Cell 6.3 Fix Round 1/2) -- but it forces EVERY read-only assignment (review-candidate AND red-team-candidate both declare result.kind:advisory, both classify read-only) onto the SAME 'claude-reviewer' executor regardless of what actors[].executor the request declares, and claude-reviewer itself has zero account isolation (same gap as tsk-12j's original claude/codex finding). Confirmed empirically: 19/19 claude-family dispatches in the code-panel-multicell-facade track resolved to claude-reviewer, including ones explicitly requesting a plain 'claude' executor for the red-team role specifically to diversify load. Fix direction: keep the safety redirect (it is correct and should not be removed) but make it redirect to one of SEVERAL claude-reviewer-family entries (account-isolated variants, mirroring whatever fix tsk-12j lands for the base pool) instead of a single hardcoded 'claude-reviewer' target.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2b7
old status: todo
kind: bug
deps: none
refs: none
