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

Owner answer 2027-01-01 13:48 to q-rljngj7djh: run `fgos worktree targets --repoint` once on fg-server (not fg-server2, no deletion). It has not run: the head door answers `ask` for the supervisor and files another question instead of using the answer. 46 worktrees still name the old shared directory (13:55), 24 GB free. The owner is asked to type it: q-hlfrssmxve, default not run, until 2027-01-03 12:00 (+07).

Done on fg-server: the owner ran `fgos worktree targets --repoint` on 2027-01-01 14:04 (+07), the answer to q-hlfrssmxve: 46 worktrees repointed, none busy, none kept. Checked afterwards by the supervisor: no `.cargo/config.toml` of a worktree names `.fgos/runtime/seat/cargo-target` any more, and 59 name a directory under `forgent-worktrees/targets/`. Still open: the repoint on fg-server2, which that answer does not cover, and two worktrees seen building at once.
