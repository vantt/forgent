---
id: p-5zpg2d67jq
title: "Windows tests still red on GitHub: fgos-git wal and driver tests, fgos-distribution, windows_job::spawn_plumbing"
status: done
statusC: done
priority: P1
area: unplaced
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-10
createdBy: agent:claude-jpko@fg-server2
---

# Why

After the compile fixes main builds for Windows, but Release assets check and process-containment still fail on Windows tests (5 wal/driver tests in fgos-git, a distribution test, and spawn_plumbing comparing a short RUNNER~1 temp path with the canonical path). The local gate never runs Windows.

# Done when

CI and Release assets check are green on Windows, and the local gate or a pre-land step catches a Windows-only failure.

# Notes

found during the rc.21 release, 2026-12-11

2026-12-17, run 50014301080 on main 5be7a630e3: the CI workflow is green, Release assets check is not. What is still red on Windows there:

- windows git custody: `a_borrowed_commit_ends_what_its_hook_left_behind_and_leaves_nothing` (apps/fgos/tests/windows_borrow.rs:86) panics with "job-keeper did not acknowledge that it opened the job"; the other 12 tests of that file pass. The later steps of the job did not run.
- focused tests (windows-latest): stopped by the 45-minute job limit in the step "Node tests for installers and release packaging", after about 22 minutes in that step. Four tests had already failed: the two `fgctl init` launcher tests (sh and cmd launchers; the cmd launcher from a plain Windows shell) and the two P7 "local tail failure" tests (upgrade, repair; test/rust-host/fgctl-upgrade.test.mjs). So raising the limit alone would not make it green.

Causes were not investigated. Windows jobs marked non-blocking are so by the owner's decision of 2026-12-08.
