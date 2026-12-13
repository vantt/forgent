---
id: p-pw5ran2iy6
title: revise-synthesis (and by the same mechanism, revise-explanation) in the coordination engine's…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

revise-synthesis (and by the same mechanism, revise-explanation) in the coordination engine's declared-protocol graph is documented/intended as spendable only once a real human turn has been recorded and a real synthesis exists to revise -- but this precondition is prose-only, not kernel-enforced. Verified live by Red-Team (docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P05.1/, finding F5): the operation was successfully authorized AND dispatched with ZERO human turns recorded and ZERO prior synthesis in the session, skipping the entire intended graph sequencing. Only the activation.maxInvocations CAP is kernel-enforced (confirmed real and working in the same round); the PRECONDITION that gates when the cap-limited operation may be invoked at all is not. Fix: the driver-authorization door for a bounded-reopen-class operation (revise-synthesis, revise-explanation, and any future operation of the same shape) should refuse authorization when its own documented precondition (e.g. 'requires at least one recorded human-turn ref' or 'requires a prior instance of the operation it revises') is not met, rather than relying on the authorizing driver to know and respect that rule.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3ru
old status: todo
kind: bug
deps: none
refs: none
