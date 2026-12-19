---
id: p-v3lldourz3
title: Native git addon digest changes during a full Node verify run
status: done
statusC: done
priority: P2
area: git
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Seen in plan 261218-1003 verify (named follow-up 3 in plans/261218-1003-coach-transcript-read-grant/reports/lead-261218-1132-closing-report.md): 43 tests in test/git/{land,scoped-commit,worktree,land-recovery} and test/runner/worktree-ports went red with git-addon-unavailable: digest mismatch during fgos coding verify; all 79 pass alone. Friction class verify-addon-digest-race.

# Done when

A full fgos coding verify run never sees the addon digest change mid-run (the addon is built or pinned once before the suite), proven by two consecutive full runs without the error.

# Notes

Opened at the close of plan 261218-1003-coach-transcript-read-grant.
