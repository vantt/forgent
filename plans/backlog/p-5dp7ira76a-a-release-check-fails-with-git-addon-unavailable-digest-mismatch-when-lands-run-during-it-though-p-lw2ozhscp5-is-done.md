---
id: p-5dp7ira76a
title: "A release check fails with git-addon-unavailable: digest mismatch when lands run during it, though p-lw2ozhscp5 is done"
status: proposed
priority: P1
area: git
created: 2026-12-05
createdBy: supervisor:fgos-nj7j@fg-server2
---

# Why

Release ticket c-3835424-1796481043404 (main 6ce87865d7, 2026-12-05 21:30-21:48) failed checks-failed with 4 of 6695 tests red. Three of them (test/scripts/run-tests.test.mjs x2, test/scripts/test-proof-inventory.test.mjs) failed with git-addon-unavailable: digest mismatch, loading the addon from the release-check worktree, while lands 1719b498fa, 88b51e1622 and 9016ef72be landed during the run. The fourth, test/rust-host/closing-block.test.mjs, saw extra 'doctor fix' and 'doctor check' calls, which may come from the same cause. p-lw2ozhscp5 (the addon rebuilt in place under a running suite) is marked done, so either its fix does not cover the release-check worktree or the addon is shared with landing builds. Every such release fails, and the supervisor stops releasing until it is handled.

# Done when

A release check that runs while other lands rebuild the addon passes, or fails only on real test failures; one proof shows an addon rebuild during a running suite leaves the suite's addon loadable.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-3835424-1796481043404.log lines 21373, 26136, 26171, 26814. Related: p-lw2ozhscp5, p-sh2geqn5zz.
