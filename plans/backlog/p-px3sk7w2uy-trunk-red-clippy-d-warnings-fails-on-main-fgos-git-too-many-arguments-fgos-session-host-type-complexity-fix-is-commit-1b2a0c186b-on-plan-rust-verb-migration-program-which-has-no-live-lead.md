---
id: p-px3sk7w2uy
title: "Trunk red: clippy -D warnings fails on main (fgos-git too_many_arguments, fgos-session-host type_complexity); fix is commit 1b2a0c186b on plan/rust-verb-migration-program, which has no live lead"
status: proposed
priority: P1
area: component-authority
created: 2026-12-13
createdBy: secretary:fgos-jlf5@fg-server2
---

# Why

Main is red on clippy -D warnings and no plan owns it, so every branch gate shows red it did not cause. The fix already exists as commit 1b2a0c186b on branch plan/rust-verb-migration-program, but that plan has no live lead and the plan board cannot read it (phase-table-missing).

# Done when

The clippy fix is on main and cargo clippy -D warnings is green on main; a named lead owns the land.

# Notes

Source: supervisor help request 4faaee9ef83880d. The authority-model failures from event 480bfadddb773b5f are not trunk red: they only fail in fgos-provisioned worktrees with skip-worktree .fgos. Owner proposed by secretary: the supervisor assigns a fix lead to cherry-pick 1b2a0c186b onto main.
