---
id: p-aukrnkllja
title: The main-checkout borrow-hook test leaves its lock-holder process running when the test run is stopped midway, and that blocks removing the worktree
status: proposed
area: process
workType: task
created: 2026-12-31
createdBy: supervisor:fgos-yhgh@fg-server
---

# Why

On fg-server on 2027-01-01, PID 3607949 had been running since 02:12:37 with the user systemd as its parent. Its command line is the owner helper that test/e2e/main-checkout-borrow-hook.test.mjs starts (the git commit named orphaned), importing test/helpers/hold-lock-in-child.mjs from the worktree 261231-1228-backlog-view-off-main-p05. Its temp repository was already deleted. The helper ends only by the test's own owner.kill('SIGKILL'); it sits in setInterval forever, so a run stopped, or an assertion that fails, before that line leaves it alive. fgos worktree remove then refused worktree-live-cwd-preserved twice, which held about 48 GB of build output while a plan's verify needed 45 GB.

# Done when

Stopping the test run with SIGKILL while the owner helper is alive leaves no such helper process, and a failed assertion before owner.kill leaves none either. The behaviour of the existing test is unchanged.

# Notes

The helper's cwd was not readable from the confined supervisor, so that it is the process behind the refusal is likely, not proven. holdLockUntilKilled in the same helper file already uses stdin as a leash that ends the child with its parent; the same leash may fit here. Related: p-mffh57yxtd (bwrap git processes left by test runs), p-j33x7jk4zq (orphaned Rust test processes).
