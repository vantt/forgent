---
id: p-v4lkhgpujm
title: aggregateBounds declared on a resumed fgos coordination run request is silently discarded in both…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

aggregateBounds declared on a resumed fgos coordination run request is silently discarded in both directions -- neither tightening nor loosening the session's originally-declared bounds has any effect, exit 0, no warning, no error. Verified live by Red-Team (docs/architect/agent-coordination/verification/architecture-advisory-panel/proofs/P05.1/, finding F6). Consequence: a session opened with an under-budgeted aggregateBounds.maxRounds (or any other bound) that turns out to need more rounds -- e.g. the exact class of bug this same track's P04.2 cell found and fixed in its own documentation, and P05.1's own live proof needed maxRounds:12 minimum for one reopen -- becomes PERMANENTLY WEDGED once opened: there is no CLI door to raise the bound after the fact, and a resumed request that tries to is silently ignored rather than refused or honored. Fix: either allow a resumed request to legitimately raise (never lower, to avoid retroactively shrinking an already-in-progress session's headroom) aggregateBounds via an explicit, audited mechanism, or at minimum REFUSE (rather than silently ignore) a resumed request that attempts to change aggregateBounds from its original declared value, so the caller knows the change had no effect instead of believing it worked.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1zk
old status: todo
kind: bug
deps: none
refs: none
