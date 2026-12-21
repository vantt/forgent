---
id: p-f2bllhvhxm
title: "macOS: Event Store tests that seal or sync intermittently refuse with publication-borrow-unavailable"
status: proposed
priority: P2
area: process
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-54vz@fg-server2
---

# Why

On macOS, event-store-macos runs of the branch that turns the Event Store on failed 2 of 5 times in the same step: 4 tests in run 50536084535 and 2 in run 50537897786 (sync_review x2, three_clones, walk_certified c4) end with `publication-borrow-unavailable`, the answer of the lock scope validation in packages/git/rust/src/refs.rs (the holder-lock validate that reads the libproc listing). The same tests passed in the three earlier runs (50530726624, 50532075892, 50533639200). The code of those packages did not change between the runs, so the lock validation or its libproc listing is intermittent under the parallel test run. Not reproduced off CI.

# Done when

The failing tests pass in ten consecutive event-store-macos runs, or the cause is shown to be in the test fixture and fixed there; the cause is written on the row.

# Notes

Found by plan 261219-0244-macos-event-store-writes. Candidate owners: holder-lock validate / borrowed_check on macOS (plan 261219-0124-macos-holder-lock-driver landed it), row p-ciwn2xwl4i. The tests are not gated.
