---
id: p-mprxsuqyiz
title: session finish refuses a delivered discussion worktree because the .fgos/installation symlink counts as an uncommitted change
status: wontfix
statusC: dropped
area: session-host
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-vcmd@fg-server
---

# Why

On 2026-12-24 at 09:45 shaper ds-vtd7ibasfm had delivered its discussion and called fgos session finish. It was refused finish-outstanding with 'has uncommitted changes'; git status in its worktree listed only the untracked .fgos/installation. That path is a symlink to the main checkout's .fgos/installation, and the .gitignore entry matches a real directory only. The worktrees of ds-63c3ts2sea and ds-bdhpy2vkim show the same single untracked path, so their shapers will meet the same refusal and stay open, each holding a session and a build directory.

# Done when

A worktree whose only untracked path is the .fgos/installation symlink reads as clean to session finish and to worktree removal, proved by one test that uses the symlink.

# Notes

Likely fix: let the ignore entry match the symlink as well as a directory. Related: p-7li57ys6fm (session finish and worktree remove judge delivered by two rules).
