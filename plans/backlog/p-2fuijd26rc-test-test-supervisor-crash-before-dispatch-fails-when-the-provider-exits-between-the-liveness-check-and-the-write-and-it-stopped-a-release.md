---
id: p-2fuijd26rc
title: Test test_supervisor_crash_before_dispatch fails when the provider exits between the liveness check and the write, and it stopped a release
status: proposed
area: host-runtime
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-4sjn@fg-server2
---

# Why

Release c-2843410-1798074059094 on fg-server2 (2026-12-24, 08:01 to 08:22 +07) ended checks-failed after 21 minutes, on this test and on the known advance-lock overlap test (p-6adhm5lsgo). The panic: expected ProviderCrash before dispatch, got: failed to dispatch request to provider: io error: Broken pipe (os error 32). Read in the code, not reproduced: the fixture exits right after its handshake; when it is already gone at the liveness check the supervisor says "before dispatch", and when it goes after that check the write of the request fails and the same ProviderCrash carries the other text (bound_invocation_supervisor.rs, step 7). The test accepts only the first text, so the result depends on timing.

# Done when

A provider that exits after its handshake and before it reads the request gives one stated answer whichever moment it exits at, and test_supervisor_crash_before_dispatch passes 200 runs in a row on a loaded machine without asserting less.

# Notes

Test: packages/host-runtime/rust/tests/external_process_tests.rs, line 510. Code: packages/host-runtime/rust/src/providers/external_process/bound_invocation_supervisor.rs, line 576. Related: p-nv73qllhlz (no test fails only when the machine is busy), p-6adhm5lsgo.
