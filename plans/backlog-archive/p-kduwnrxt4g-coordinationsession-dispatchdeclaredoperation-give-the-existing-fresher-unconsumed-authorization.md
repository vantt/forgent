---
id: p-kduwnrxt4g
title: "CoordinationSession dispatchDeclaredOperation: give the existing 'fresher unconsumed authorization…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

CoordinationSession dispatchDeclaredOperation: give the existing 'fresher unconsumed authorization for the same (node, operation, actor) binding' refusal a stable machine-readable code (e.g. authorization-duplicate-unconsumed) carrying nodeId/operationId/actorId and the remedy (distinct taskKey), instead of message text only, so the Continuation Planner and CLI can translate it into a typed next action. No semantic change to authorization or taskKey matching. Origin: docs/architect/agent-coordination/architecture/coordination-continuation-recovery.md §2 C-c (design review 2026-09-11).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1zu
old status: todo
kind: docs
deps: none
refs: none
