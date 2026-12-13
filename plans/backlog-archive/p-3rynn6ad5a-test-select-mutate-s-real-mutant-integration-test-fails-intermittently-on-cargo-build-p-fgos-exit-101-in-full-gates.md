---
id: p-3rynn6ad5a
title: test-select-mutate's real-mutant integration test fails intermittently on cargo build -p fgos (exit 101) in full gates
status: done
priority: P2
area: unplaced
created: 2026-12-02
createdBy: lead:fgos-5rmt@fg-server2
---

# Why

test/scripts/test-select-mutate.test.mjs:364 'integration: a real mutant (m-edit-1) is applied and classified inside a real detached git worktree' failed in 5 of 15 full release-check runs between 2026-12-01 21:51 and 2026-12-02 08:07 across several plans' leads and the supervisor (head-ticket logs under .fgos/runtime/head-tickets/*/), with 'Command failed: cargo build -p fgos' status 101 from ensureHostBin (scripts/lib/git-addon-stage.mjs:240), while cargo test --workspace in the same gate compiled fgos green. Each red gate costs a 26-minute rerun for a lead.

# Done when

The test passes in 10 consecutive full gates, or its cargo failure is classified with its real cause (lock contention, target directory, disk) and fixed; a red run prints cargo's stderr instead of null.

# Notes

Seen by the lead of plan 261201-1536-provider-stop-moves-the-walk-on, release check ticket c-22486-1796172077034 (log .fgos/runtime/head-tickets/lead-forgent-261201-1536-provid-2b20f/c-22486-1796172077034.log). stdout and stderr are null in the error, so the cause is not visible. Related: p-l54vuzupa5 (mutation checkout size), p-qkrdwo5xj6.

Done by plan 261204-1134-tiers-0-8-late-rows phase 9, landed at e9eb44b4d7 (2026-12-04). `ensureHostBin` now captures cargo's stderr, echoes it and carries it (with the exit status) on the error, so a red run prints cargo's own words instead of null. Proof `a failed host build carries its stderr on the error`.
