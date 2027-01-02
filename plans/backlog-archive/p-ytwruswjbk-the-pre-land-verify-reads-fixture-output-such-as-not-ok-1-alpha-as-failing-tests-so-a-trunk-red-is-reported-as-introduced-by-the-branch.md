---
id: p-ytwruswjbk
title: The pre-land verify reads fixture output such as `not ok 1 - alpha` as failing tests, so a trunk red is reported as introduced by the branch
status: done
statusC: done
area: session-host
workType: task
ceiling: execute
created: 2026-12-26
createdBy: supervisor:fgos-w537@fg-server2
---

# Why

On 2026-12-26 `fgos coding verify` of plan 261226-1418-fast-p-fxdafj2z5u (ticket c-58185-1798273409543) answered origin introduced with five failing names. Three are the known trunk red of p-z2tm25dzm5. The other two, alpha and beta, are not tests: the lead traced them to lines echoed by fixtures of domains/coding/rust/tests/verify.rs, whose target passed. The rerun at the branch point does not show those names, so the whole red counts against the branch and its lead cannot land.

# Done when

A verify whose only real failures also fail at the branch point answers trunk red even when a passing test prints a `not ok N - name` line in its output. A failing node test is still named. The owning test of failing_tests covers both cases.

# Notes

Read in the source: failing_tests() in packages/session-host/rust/src/release.rs takes every line that starts with `not ok ` as a failing test, whatever command printed it. The origin of alpha and beta is the lead's finding (verify.rs lines 532 and 557), not re-run by the supervisor. Same report: test/plugins/terminal-skill-attach.test.mjs hung to its 600 s limit twice in the branch point rerun and passed on the branch. Related: p-z2tm25dzm5.

Fast lane escalated on 2026-12-29: plan 261229-1325-fast-p-ytwruswjbk is withdrawn and this row takes the full path. Planner input: plans/261229-1325-fast-p-ytwruswjbk/reports/lead-261229-1359-fast-lane-escalated.md (cause, survey of kept logs, findings F1 to F3, two untried directions). Start from the kept work, branch fast-p-ytwruswjbk/plan at 8a56366827, worktree /home/vantt/projects/forgent-worktrees/261229-1325-fast-p-ytwruswjbk-plan on fg-server2; do not remove that worktree. Open finding F3: a node test that fails while a cargo binary it started still runs loses its name, so a new red can be reported as trunk red. The plan must choose whether a false red from a nested node child (F2) is acceptable, because that decides criterion 1.

For the lead of plan 261229-1405-verify-ignores-echoed-tap-lines (added 2026-12-29): that plan drops a `not ok` line with no `---` block after it, and calls the loss of a real failure a case never seen in the logs. A review has since reproduced it, with 3 of 11 real failures lost when another process writes between the two. Read plans/261229-1325-fast-p-ytwruswjbk/reports/lead-261229-1755-closing.md and finding F4 in lead-261229-1359-fast-lane-escalated.md beside it before writing the fix.
