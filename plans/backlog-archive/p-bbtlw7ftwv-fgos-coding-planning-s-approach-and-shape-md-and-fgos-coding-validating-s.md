---
id: p-bbtlw7ftwv
title: fgos-coding-planning's approach-and-shape.md and fgos-coding-validating's…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos-coding-planning's approach-and-shape.md and fgos-coding-validating's bootstrap-and-reality-gate.md both instruct running only `fgos tool query --capability impact-analysis --status present` to decide the impact-analysis posture (inactive/degraded/full) recorded in plan.md and checked at the reality gate -- but "present" only means the provider is registered/installed, never that its index is fresh (same root cause tsk-1lg already tracks: `fgos tool query` exposes no freshness field, so nothing signals staleness downstream). Reproduced live on tsk-3ofc: both reference docs' own instructions led to recording posture "full" purely from a present status, while a manual cross-check against `mcp__gitnexus__list_repos` showed the actual index was 1325 commits behind for the main checkout and the item's own worktree wasn't indexed at all -- a posture that should have read "degraded". Fix direction: once tsk-1lg adds a freshness signal to the impact-analysis capability query, fgos-coding-planning/fgos-coding-validating's reference docs should read and use it instead of treating any "present" result as "full".

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2bf
old status: todo
kind: bug
deps: tsk-1lg
refs: none
