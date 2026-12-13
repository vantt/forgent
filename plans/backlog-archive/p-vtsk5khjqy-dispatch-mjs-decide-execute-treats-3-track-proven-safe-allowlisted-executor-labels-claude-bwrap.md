---
id: p-vtsk5khjqy
title: dispatch.mjs decide/execute treats 3 track-proven-safe, allowlisted executor labels (claude-bwrap,…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

dispatch.mjs decide/execute treats 3 track-proven-safe, allowlisted executor labels (claude-bwrap, agy-bwrap, codex-readonly) as unregistered, forcing every advisory dispatch of them to bypass the dispatch door's own safety/audit trail entirely. Not a legality failure by itself (the manual bwrap/codex invocation this track uses is independently proven safe in P00.1), but it means the door's audit trail is silently skipped for exactly the executors this track trusts most. Fix location: .fgos/config.json executor registry (config, not code), or src/runner/dispatch/resolve.mjs's fallback logic if more than config is needed. Registering the 3 pairs must not silently widen what ANY other caller of dispatch.mjs decide can reach -- must be additive registration of already-proven-safe pairs, not a policy relaxation. Found and documented in docs/architect/agent-coordination/verification/architecture-advisory-panel/P02.1.md Table 4 BL2.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1o4
old status: todo
kind: bug
deps: none
refs: none
