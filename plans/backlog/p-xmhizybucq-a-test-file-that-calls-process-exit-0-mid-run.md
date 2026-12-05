---
id: p-xmhizybucq
title: A test file that calls `process.exit(0)` mid-run reports one passing case, and its remaining tests vanish without a failure (tests, priority medium)
status: done
priority: P2
area: unplaced
created: 2026-11-15
---

# Why

The exact-set check of the CI test shards (2026-11-15) proves that every file reported, not that all of its tests ran. This predates sharding; MAIL found it while building the shard aggregate.

# Done when

`scripts/run-tests.mjs` fails a file whose reported case count is below its static count of top-level `test(` calls (or an equivalent proof that a file ran every declared test), with an owning test; no file in the suite trips it.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-1134-tiers-0-8-late-rows phase 8, landed at 0883aade84 (2026-12-05). `scripts/run-tests.mjs` now compares each file's declared top-level `test(` calls (`declaredTestCases`, over the lexer's shape view, skipping files whose count is dynamic) with the cases its reporter saw, and fails the run naming the file and both counts when fewer ran. Proof `a test file that exits after its first case fails the run, naming the file and both counts`.
