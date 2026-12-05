---
id: p-y4jpw2klyi
title: "A test lock-holder helper survived 26 hours after its worktree was deleted (tests, priority medium; source: owner 2026-11-18, process 636582 seen while reviewing the OPC lane)"
status: done
priority: P2
area: unplaced
created: 2026-11-18
---

# Why

It was a `node` process running `acquireSync` for the `event-seal` holder lock under `/tmp/fgos-test-run-*`, started from the deleted worktree `watch-p1`, parent init (PID 1), asleep on `setInterval`.

# Done when

A test that starts a lock-holder child always kills it when the test ends, even when the run is interrupted or its worktree is removed; one owning proof; no orphan remains after a killed run.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-1134-tiers-0-8-late-rows phase 10, landed at f18c35ede6 (2026-12-05). `hold-lock-in-child.mjs` now spawns its child with a stdin pipe the parent keeps open and the child exits on stdin `end`/`error`, so a killed parent takes the lock holder with it instead of leaving it on a bare `setInterval`. Proof `a lock-holder child exits within a bound once its parent is killed`.
