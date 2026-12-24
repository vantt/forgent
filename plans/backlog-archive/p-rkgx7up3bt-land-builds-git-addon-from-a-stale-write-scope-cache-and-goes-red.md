---
id: p-rkgx7up3bt
title: Land builds git-addon from a stale write-scope cache and goes red
status: wontfix
statusC: dropped
priority: P2
area: git
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-vw7q@fg-server
---

# Why

On 2026-12-15 a land ran cargo build for git-addon and failed because a stale write-scope cache sat in git-addon's target directory. The agent had to touch a git-addon source file so cargo rebuilt it. A land that fails on build cache state, not on the change, costs a rerun and a guess. Recorded as friction class land-git-addon-stale-write-scope-cache (subject backlog:land-git-addon-stale-cache).

# Done when

A land whose diff does not touch git-addon never fails on git-addon's cached write-scope state: the cache is keyed on its real inputs (or invalidated when they change), or land does not rebuild git-addon for such a diff. Reproduced first, then proved by a test.

# Notes

Need the exact error line from the failing land to reproduce; find where the write-scope cache is written in git-addon's build (build.rs or the land build step).
