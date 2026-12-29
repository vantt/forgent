---
id: p-g5w3ex6sv2
title: "The daily full run tests nothing and reports trunk red: its worktree has no .fgos, so fgos coding test run finds no project"
status: proposed
area: coding
workType: bug
dependsOn:
  - p-oklrfq6t22
created: 2026-12-28
createdBy: supervisor:fgos-6bhs@fg-server
---

# Why

The scheduler job nightly-full-suite is the only run that certifies the trunk between releases. On fg-server at 2026-12-28 06:57 (+07), tip 6001416818, it ended within seconds with "error: no project here: no .fgos directory above .../forgent-worktrees/nightly-full-suite-run" and no test ran. scripts/nightly-full-suite.mjs creates its tree with `fgos worktree create --detach`, which strips .fgos from every linked worktree (packages/git/rust/src/worktree.rs, skip_worktree_call then strip_worktree_state), and then runs `fgos coding test run --base HEAD` with that tree as cwd. So the job cannot pass on any commit. It also raises "trunk red", which is false, and records the tip as red in .fgos/runtime/nightly-full-suite.json, so the same tip is never tried again.

# Done when

The daily job runs the whole suite on a trunk tip from its own worktree and its log shows test results. A run that could not start its tests is reported as "could not run" with the error line, not as trunk red, and does not mark the tip as already run. test/scripts/nightly-full-suite.test.mjs, the owning proof, covers both; its stubbed runner did not show this failure.

# Notes

Evidence: .fgos/runtime/scheduler/nightly-full-suite.log on fg-server; supervision event 2d77a8c93f59978e. Same root as the second half of p-uz6qr4c36r (coding verify has no project in a worktree without .fgos); a fix at the project-root door may close both. Not checked: whether the job behaves the same on fg-server2, and whether passing --dir with the main checkout would test the right tree.
