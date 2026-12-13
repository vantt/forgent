---
id: p-4cwsrjwf5f
title: "Event store: measure CLI end to end at 1, 10 and 20 sessions (spec §23.2 item 8 part b)"
status: done
priority: P3
area: event-store
created: 2026-12-03
createdBy: lead:fgos-xao4@fg-server2
---

# Why

Item 8 part (a), the in-process append, is measured (v-spawn-bench.mjs on the host: p95 43.5 ms at 20 sessions, with no spawns). Part (b), the CLI end to end at 1, 10 and 20 concurrent sessions, has no measurement. Found by tier-3 plan 261203-0930 phase 10 while rechecking event-store spec §23.2 on main (docs/platform/event-store/spec.md §23.2 status table).

# Done when

A bench run of the CLI path at 1, 10 and 20 sessions is recorded in a report and cited in the §23.2 table, either meeting the budget or opening a row for the gap.

# Notes

Reuse scripts/event-store/v-spawn-bench.mjs where possible; do not add a second bench harness.

2026-12-04, plan 261203-1922: measured 2026-12-04 (17a347fef9, the table's p95s), cited in spec section 23.2; remaining work is the budget gap: move misses at 1/10/20, settle at 10/20; done when a host run fits every row or the owner sets a CLI-process budget in the spec's decision history.

Owner decision 2026-12-04 12:2x (chat with the secretary): no council. Direction is option A done in Rust: cut the per-call cost of the CLI path by moving it to Rust, for speed, lower RAM and stability. The lead first reports where the time goes (Node start, lock, fsync) and whether move and settle fall in the Work store frozen as history (D-ADR0082 (the portfolio data model: backlog items, discussions and plans are files under plans/ written through one door) section 6); if the time is mostly Node start and the verbs stay, the Rust move is planned, otherwise the secretary asks the owner again.

Done by plan 261204-1134-tiers-0-8-late-rows phase 15, landed at 549ce66135 (2026-12-04). The lead measured the CLI end to end at 1, 10 and 20 sessions (recorded in reports/phase-15-cli-time.md, cited in spec section 23.2) and reported where the time goes: measured static startup/load is about 14-20% of the traced caller interval while the opaque host and remaining interval dominates, and both verbs append to the Work store D-ADR0082 (the portfolio data model: backlog items, discussions and plans are files under plans/ written through one door) section 6 freezes as history, which is a step neither the lead nor the supervisor protocol has. Verdict: stop, so no Rust move is planned and the owner decision of 2026-12-04 is reported back through the secretary. No test: a read-only measurement report.
