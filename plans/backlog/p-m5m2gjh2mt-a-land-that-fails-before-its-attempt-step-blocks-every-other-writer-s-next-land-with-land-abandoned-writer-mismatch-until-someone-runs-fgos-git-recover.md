---
id: p-m5m2gjh2mt
title: A land that fails before its attempt step blocks every other writer's next land with land-abandoned-writer-mismatch until someone runs fgos git recover
status: done
priority: P1
area: git
created: 2026-12-03
createdBy: supervisor:fgos-z7fl@fg-server2
---

# Why

On 2026-12-03, two leads (plans 261203-1159 tier-4 and 261203-1922 tiers-0-3) were each refused land-abandoned-writer-mismatch within ten minutes (tickets c-45146-1796308735500, c-54682-1796309242141). Both raised coordination-help and waited for the supervisor to run fgos git recover. In packages/git/rust/src/land.rs (the prior-chain loop after the slot is taken), a land that holds the destination slot closes its own writer's pre-attempt chains as AbandonedBeforeAttempt, but refuses when the chain belongs to a different writer, even though the live slot already proves that writer can no longer publish. A land that fails at a gate (cargo fmt, main-checkout-dirty-overlap) leaves such a chain behind, so with two or more leads landing, every gate failure stalls the other lead.

# Done when

A land that holds the destination slot settles, or safely ignores, a different writer's pre-attempt Land chain whose writer is provably gone, without a refusal and without a separate recover call. Its owning test in packages/git/rust/tests shows a gate-failed land by writer A followed by a successful land by writer B. The refusal remains only when that writer cannot be proved gone.

# Notes

Seen by the supervisor wake of 2026-12-03 21:40 (+07). Related done row: p-q2dn2cnzlq (land-target-ahead after dead land chains).

Done by plan 261204-1134-tiers-0-8-late-rows phase 2, landed at 30b190398b (2026-12-05). A land holding the destination slot now closes another writer's pre-attempt chain as `AbandonedBeforeAttempt` when the process judge proves that writer dead, through the same door recover and catch-up use, and still refuses `land-abandoned-writer-mismatch` when the writer is alive or unjudged (no record, no pid). Proof `a_land_whose_prior_pre_attempt_chain_belongs_to_a_dead_writer_closes_it_and_goes_on`.
