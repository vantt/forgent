---
id: p-ytwruswjbk
title: The pre-land verify reads fixture output such as `not ok 1 - alpha` as failing tests, so a trunk red is reported as introduced by the branch
status: proposed
area: verification
workType: task
created: 2026-12-26
createdBy: supervisor:fgos-w537@fg-server2
---

# Why

On 2026-12-26 `fgos coding verify` of plan 261226-1418-fast-p-fxdafj2z5u (ticket c-58185-1798273409543) answered origin introduced with five failing names. Three are the known trunk red of p-z2tm25dzm5. The other two, alpha and beta, are not tests: the lead traced them to lines echoed by fixtures of domains/coding/rust/tests/verify.rs, whose target passed. The rerun at the branch point does not show those names, so the whole red counts against the branch and its lead cannot land.

# Done when

A verify whose only real failures also fail at the branch point answers trunk red even when a passing test prints a `not ok N - name` line in its output. A failing node test is still named. The owning test of failing_tests covers both cases.

# Notes

Read in the source: failing_tests() in packages/session-host/rust/src/release.rs takes every line that starts with `not ok ` as a failing test, whatever command printed it. The origin of alpha and beta is the lead's finding (verify.rs lines 532 and 557), not re-run by the supervisor. Same report: test/plugins/terminal-skill-attach.test.mjs hung to its 600 s limit twice in the branch point rerun and passed on the branch. Related: p-z2tm25dzm5.
