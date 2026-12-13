---
id: p-im6tonkunn
title: "CoordinationSession openSession: validate partialPolicy shape against the bound FlowDefinition…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

CoordinationSession openSession: validate partialPolicy shape against the bound FlowDefinition before open, as the engine-side implementation of tsk-40j's second fix direction (review-only cell must pair actors[] with explicit partialPolicy.allowedOmissions up front). Refuse with a stable reason code (a) a review-only request whose steps target only a subset of actors[] and declares no allowedOmissions covering the rest (tsk-40j), and (b) allowedOmissions that would let the session close partially while a driver-authorized follow-up operation (fixer) is still pending after first quorum -- (b) only if tsk-5qj keeps auto-close semantics; if tsk-5qj fixes auto-close, (b) becomes unnecessary, hence the dependency. Validation only; does not change the R1 'declared up front' invariant. Origin: docs/architect/agent-coordination/architecture/coordination-continuation-recovery.md §2 C-a/C-b (design review 2026-09-11).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-296
old status: todo
kind: docs
deps: tsk-5qj
refs: tsk-40j
