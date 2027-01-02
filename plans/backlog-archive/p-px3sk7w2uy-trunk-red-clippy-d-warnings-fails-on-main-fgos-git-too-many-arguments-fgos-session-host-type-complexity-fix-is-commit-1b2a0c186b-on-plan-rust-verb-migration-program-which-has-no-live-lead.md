---
id: p-px3sk7w2uy
title: "Trunk red: clippy -D warnings fails on main (fgos-git too_many_arguments, fgos-session-host type_complexity); commit 1b2a0c186b on plan/rust-verb-migration-program fixes only part, and no lead owns it"
status: wontfix
statusC: dropped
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

Re-checked 2026-12-14 on main 01b11ee0af with `cargo clippy -p fgos-git -p fgos-session-host --all-targets -- -D warnings`: still red, and with more than the two lints this row first named. fgos-git: too_many_arguments (8/7), plus manual `.is_multiple_of()` at packages/git/rust/src/driver/config_memo.rs:19 (new since 66524523b5) and a needless borrow at packages/git/rust/src/land.rs:1107. fgos-session-host test `release`: type_complexity. Commit 1b2a0c186b touches remote.rs and tests/release.rs only, so a cherry-pick alone does not make main green; the fix lead must re-run clippy on the whole workspace.

Source: supervisor help request 4faaee9ef83880d. The authority-model failures from event 480bfadddb773b5f are not trunk red: they only fail in fgos-provisioned worktrees with skip-worktree .fgos. Owner proposed by secretary: the supervisor assigns a fix lead to cherry-pick 1b2a0c186b onto main.
