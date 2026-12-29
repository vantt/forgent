---
id: p-tzxd6f6fde
title: backlog checkpoint takes tens of minutes because it walks the whole history to find the commit that created a plan file
status: proposed
area: work-state
workType: task
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

The checkpoint holds the main merge slot while it runs, so every land on the machine waits; a caller cut at a 60s verb timeout never finishes, and the board and plan files stay stale.

# Done when

The text a file had when it was created is found with a bounded number of git processes through the Git port, with the same meaning and refusals; a checkpoint on this repository finishes within the 60s verb timeout.

# Notes

Measured 2026-12-28: about 13 sandboxed git processes per second for 7 minutes (over 5000), not finished, stopped by hand. TipFiles::created_text (apps/fgos/src/wiring/backlog_checkpoint.rs, since c47f5bfe3c) walks all 27537 commits with walk_commits, then reads the path at each with read_paths_at_many (groups of 64), once per asked file; plain `git log --diff-filter=A -- <path>` answers in 0.6s. By design one file needs about 800 processes, so more is happening: suspected, not measured, walk_commits (packages/git/rust/src/driver.rs) replaces its commit cache on each miss and re-reads commits; several files asked would also add up. Also seen the same day: checkpoint refused unknown-source p-bxrrowpwra (a row created on another machine with no row file here, cited by plan 261106-1216-doctor-readiness-only).
