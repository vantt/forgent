---
id: p-ubaqlng5w3
title: "Live proof after the release: each worktree builds in its own directory"
status: proposed
area: execution
workType: task
notBefore: 2027-01-03T05:00:00Z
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

Checked 2027-01-01 12:10 on fg-server: the active release (source eac984da93) has `--repoint`, and it has not run here. Worktrees made since the change name their own directory; about 45 older ones still name `.fgos/runtime/seat/cargo-target`. The verb is `ask` for the supervisor, so the owner was asked. Two worktrees building at once were not observed, and fg-server2 was not checked.
