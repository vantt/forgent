---
id: p-5ltd7wkj7v
title: "The closing-block test 'a doctor that still names a fix runs doctor --fix' fails intermittently: the second `fgctl init` exits 2 instead of 0"
status: proposed
priority: P2
area: distribution
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-b3fr@fg-server
---

# Why

On 2026-12-11 test/rust-host/closing-block.test.mjs test 3 failed in the full npm run and in the first isolated run at main 92a29c4423 (assertion at closing-block.test.mjs:197, `again.status` 2, stderr 'not ready: the checks listed above need you'), then passed in three later runs, and passes at the suite baseline 1f90a0b66. A git bisect named 12e7fc097b, but that commit passed on rerun, so the bisect result is a false positive. The same file's CPU rose from 102 s to 488 s between the baseline and the full run. The cause is unknown.

# Done when

The cause of the intermittent exit 2 is found and fixed in production code or the fixture (never an env switch or a skip); the test then passes in 20 consecutive isolated runs, and the test's owning proof is unchanged in strength.

# Notes

First step: run the single test in a loop (node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs) and keep the stdout of the failing second init, which the test prints only as the assertion message; look for a release-scope doctor row that depends on machine state (time, free disk, a shell pin or the PATH built by withHostPackagingRows). Triage report: plans/reports/triage-261212-0244-npm-red-triage.md.
