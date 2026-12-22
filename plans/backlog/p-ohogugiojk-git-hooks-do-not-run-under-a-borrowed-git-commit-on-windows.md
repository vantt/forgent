---
id: p-ohogugiojk
title: Git hooks do not run under a borrowed git commit on Windows
status: proposed
priority: P1
area: git
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

A commit made through the ScopedCommit or Sync port on Windows succeeds without running the repository's pre-commit or post-commit hook, so a rejecting hook is never enforced there. Measured on windows-latest: plain git (same git.exe, same core.hooksPath, with and without the full environment) runs and honours the hook; the same repository committed through the port (borrowed child in the kill-on-close job, CREATE_SUSPENDED and CREATE_NO_WINDOW, scrubbed environment) leaves no trace of the hook, for a relative, an absolute and the default hooks path alike.

# Done when

The hook-dependent ScopedCommit and Sync tests pass on windows-latest without the borrowed-hooks gap, and a rejecting hook refuses the commit through the port.

# Notes

Probe evidence: scratch runs 50628603958, 50629990071, 50631189207, 50632661435, 50633899114 (scratch/win-p03-4, deleted). Suspects not yet separated: breakaway from the job when Git starts the hook, the no-window console of the child, or the child environment. Next step: trace the child with GIT_TRACE set through a test-only passthrough of the borrowed spec, or a cargo test in apps/fgos/tests/windows_git_custody.rs.
