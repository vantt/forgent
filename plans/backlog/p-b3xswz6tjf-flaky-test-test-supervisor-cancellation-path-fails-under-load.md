---
id: p-b3xswz6tjf
title: "Flaky test: test_supervisor_cancellation_path fails under load"
status: proposed
area: host-runtime
workType: bug
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Seen on 2026-12-24: it fails on unchanged code and can stop a release. Suspected, not proven: its 30 ms cancel fires before the handshake finishes.

# Done when

The cause is proven and 500 loaded runs of the module pass without weakening what the test asserts.

# Notes

Found while delivering the batch of 2026-12-24.
Update 2027-01-01: it stopped release check keeper-release-1798772147159 on fg-server (commit 5ad6fb5a8a). It failed in the full run and again in the rerun of only the 5 failed tests, the one test of that run that did not pass on the rerun. Both times the assertion was external_process_tests.rs:686, "fixture MUST have received the cooperative cancel notification and written marker", after 0.08 s and 0.17 s. The caller did get CallerCancelled, so the cancel was answered but the fixture never wrote its marker; this fits the suspected 30 ms cancel, which is still not proven. Log: .fgos/runtime/head-tickets/keeper/keeper-release-1798772147159.log on fg-server. Red once and green on the rerun in the same check: the ten-terms scan (34.2 s, row p-mg74o2g2lf) and run_loop::a_batch_throws_the_failure_that_came_first_in_time_not_first_in_order (row p-qp6ivithge).
