---
id: p-j6viqliokf
title: "Trunk red in a full run: the assignment-runner attempt-lock test fails (Held, expected Free) and the architecture test flags an fsync in beneath_windows"
status: done
statusC: done
priority: P2
area: execution
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Two full affected-test runs on main on 2026-12-20 (one over the self-driving close range, one in goal-chain verify) both failed assignment_runner::end_to_end::an_assignment_that_writes_lends_the_supervisor_its_attempt_lock_and_cwd_lease_as_descriptors_3_and_4 at packages/execution/engine/tests/assignment_runner.rs:1714 with left Held, right Free. The same test passes twice when run alone on a clean main, so it depends on what else runs in the same binary or on machine load. Separately, test/architecture.test.mjs flags an fsync at packages/durable-file/rust/src/beneath_windows.rs:170 after another session landed it.

# Done when

The lock test passes in a full cargo test of fgos-execution-engine (3 runs in a row) because the fixture no longer shares descriptor or lock state with other tests in the binary; the architecture door test passes or the fsync goes through the durable-file door.

# Notes

Trunk red found while closing plans 261220-1727 and 261220-1731. Not caused by either plan. Owner for the lock test: the execution engine; for the fsync: the session that landed beneath_windows.rs.
