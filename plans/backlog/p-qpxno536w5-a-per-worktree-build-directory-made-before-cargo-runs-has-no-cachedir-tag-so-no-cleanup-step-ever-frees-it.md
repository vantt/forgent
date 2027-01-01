---
id: p-qpxno536w5
title: A per-worktree build directory made before cargo runs has no CACHEDIR.TAG, so no cleanup step ever frees it
status: proposed
area: distribution
workType: task
created: 2027-01-01
createdBy: supervisor:fgos-tgmt@fg-server2
---

# Why

On 2027-01-01 the disk sweep on fg-server2 named targets/261229-2303-p10 at 81.3 GiB against a 30 GiB budget, kept because it has no CACHEDIR.TAG. Cargo writes that marker only when it creates the directory itself, and the trim leaves an unmarked directory alone, so a build directory that a person or script created first grows without limit. The sweep then repeats the same event each day while the disk is below its floor, and the supervisor, which may not delete build output, can only pass it on.

# Done when

A build directory under the worktrees targets directory that belongs to a registered worktree and holds cargo output is brought within its budget even when the marker was missing, or the event names the one command that fixes it. A directory that is not cargo output is still never touched. A test covers both cases.

# Notes

Seen from event 7e4389c60c882824. The marker checks are in packages/distribution/rust/src/targets.rs (trim_by_filesystem and the reap functions); the event is built in apps/fgos/src/wiring/supervision.rs. Not proven: who created the directory first. The cause above is read from the code and the event, not reproduced.
