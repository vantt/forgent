---
id: p-ubaqlng5w3
title: "Live proof after the release: each worktree builds in its own directory"
status: proposed
area: execution
workType: task
notBefore: 2026-12-31T04:55:00Z
waitingOn: owner:supervisor
created: 2026-12-29
createdBy: agent:claude-i7q6@fg-server2
---

# Why

Plan 261229-1159 (own Cargo build directory per worktree) landed as ffca8e650784fae10d564b879b9b2531e931e84c. Its criterion 8 can only be seen on an activated release.

# Done when

On the activated release, 'fgos worktree targets --repoint' has run once on fg-server2 and fg-server, and two worktrees built at once each use their own build directory, with no result from the other's code.

# Notes

Due 24 hours after the release that carries ffca8e6507 is activated.
