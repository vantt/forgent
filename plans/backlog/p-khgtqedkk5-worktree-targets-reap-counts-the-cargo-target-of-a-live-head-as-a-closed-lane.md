---
id: p-khgtqedkk5
title: worktree targets --reap counts the cargo target of a live head as a closed lane
status: proposed
area: worktree-admin
workType: task
created: 2026-12-23
createdBy: agent:claude-6he6@fg-server
---

# Why

2026-12-22: `fgos worktree targets --reap` listed the targets of heads whose pane was still live as closed lanes, so reaping would have cleaned a build in use. The disk cleanup avoided --reap and ran cargo clean --target-dir by hand on retired heads' lanes only.

# Done when

A lane counts as closed only when no live head or registered worktree carries it; the proof starts a live head's lane and shows it kept by --reap.

# Notes

Verb: fgos worktree targets [--reap].
