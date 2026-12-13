---
id: p-ryq72sgajt
title: src/verbs/coordination/schema.mjs's assertSafeRefOrId refuses ANY…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

src/verbs/coordination/schema.mjs's assertSafeRefOrId refuses ANY contribution:/human-turn:-prefixed disposition ref at the charset check, for every declared protocol -- so a disposition can never legally cite a real human turn or a deliberation contribution through fgos coordination run (the request-file door), even though the store-layer door (recordDriverDisposition, assertDispositionRefOwnedBySession) fully supports both ref namespaces. Found while building P03.2's architecture-advisory-panel-v1 protocol conformance suite: forced the bounded dialogue-reopen design onto free-text reason citation instead of a real grantedContextRefs/disposition ref, and split the human-authority-impersonation conformance test into a pack-gate part (proves the request-boundary charset refusal) plus a direct-engine part (proves the real kernel guarantee). Fix: assertSafeRefOrId (or wherever the charset check lives) needs to allow the already-safe contribution: and human-turn: prefixes through to the ref-ownership check, matching what the store layer already accepts. Documented in docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P03.2/doer-report.md.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-44p
old status: todo
kind: bug
deps: none
refs: none
