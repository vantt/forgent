---
id: p-nzpbzksazq
title: "The daily full run certifies nothing: fgos coding test run refuses with no project here in its detached worktree"
status: proposed
area: verification
workType: bug
dependsOn:
  - p-oklrfq6t22
created: 2026-12-28
createdBy: supervisor:fgos-gh5m@fg-server2
---

# Why

The nightly-full-suite job is the only run that certifies trunk between releases. On 2026-12-28 at 06:57 (+07) it ran at 6001416818 on fg-server2 and raised trunk red, but no test had run: `fgos coding test run --base HEAD` ended with `no project here: no .fgos directory above .../forgent-worktrees/nightly-full-suite-run`. `fgos worktree create --detach` leaves the tracked .fgos entries out of the worktree (skip-worktree), and the coding pack resolves its project with RootPolicy::CallerTree (domains/coding/rust/src/main.rs, project_root), which never looks past the Git top level. The run is recorded red for that tip, so it is not repeated until trunk moves, and every later tip will raise the same false alarm.

# Done when

The nightly-full-suite job, started by the scheduler on the activated release, runs the Node suite and the Rust workspace in its own worktree at the trunk tip, and its result comes from those tests. A run that ends before any test ran is reported as a run that could not start, not as trunk red. A test proves the job's worktree resolves its project.

# Notes

Reproduce without running tests: in /home/vantt/projects/forgent-worktrees/nightly-full-suite-run run `fgos coding test plan --base HEAD`; it gives the same refusal. Log: .fgos/runtime/scheduler/nightly-full-suite.log. Script: scripts/nightly-full-suite.mjs; its test drives a fake runner, so it did not see this. Whether trunk 6001416818 is green or red is unknown. Found by the supervisor from event 13e02156bb7f14ad.
