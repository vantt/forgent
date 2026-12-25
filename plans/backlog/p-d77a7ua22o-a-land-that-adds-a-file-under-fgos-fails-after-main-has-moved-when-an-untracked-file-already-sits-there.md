---
id: p-d77a7ua22o
title: A land that adds a file under .fgos/ fails after main has moved when an untracked file already sits there
status: proposed
area: git
workType: task
created: 2026-12-25
createdBy: planner:fgos-at6b@fg-server2
---

# Why

scan_main_checkout_overlap (packages/git/rust/src/land.rs) skips every untracked path under .fgos/, and the ignored-file check lists only ignored ones. So an untracked, not ignored file under .fgos/ that the incoming commit adds passes the check. git read-tree -m -u then refuses (exit 128) after the ref has moved, and recovery repeats the same command, so the main checkout stays behind until a person repairs it. Found on 2026-12-25 by the reality check of plan 261225-1142-land-check-judges-content-and-branch-changes, with a Git experiment in a scratch repository. No real case is recorded.

# Done when

A land or catch-up whose incoming commit adds a path that exists as an untracked, not ignored file under .fgos/ is refused by name before the ref moves, or completes without losing that file. Untracked files under .fgos/ that the move does not write still never refuse. One owning test in packages/git/rust/tests/land_push_catch_up.rs proves both.

# Notes

Older gap, kept out of plan 261225-1142 on purpose.
