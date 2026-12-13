---
id: p-oh4qsp3mzi
title: No specialist-authorize request-step type exists for fgos coordination run (the…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

No specialist-authorize request-step type exists for fgos coordination run (the request-file/pack-gate door) -- same class of gap as the pre-existing contribution/human-turn request-step limitation. The kernel's own recordSpecialistAuthorization door works correctly (verified directly), but there is no way to reach it through a declared-protocol request file, so any protocol wanting to authorize a specialist slot through the normal CLI/headless door cannot -- callers must use a direct engine call instead. Found while building P03.2's architecture-advisory-panel-v1 protocol conformance suite: the 'unauthorized specialist' conformance test had to use a direct engine call rather than the pack gate. Fix: add a specialist-authorize step type to src/verbs/coordination/schema.mjs and dispatch it in src/runner/coordination or wherever run.mjs's other step types dispatch, following the same pattern the authorize/disposition/contribution/human-turn step types already use. Documented in docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P03.2/doer-report.md.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3xk
old status: todo
kind: bug
deps: none
refs: none
