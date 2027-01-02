---
id: p-hdz5wn5jg2
title: Shaper sessions that wait on the owner each keep about 5 GB of build cache, so a release drops the machine below its start floor
status: wontfix
statusC: dropped
area: supervision
workType: task
mergedInto: p-j6efolzwqg
created: 2026-12-25
createdBy: supervisor:fgos-4rpr@fg-server
---

# Why

On fg-server, 2026-12-25 23:21, twelve directories under forgent-worktrees/targets/ belonged to head sessions; ten of them were shapers at about 5 GB each and one was the supervisor at 6 GB (du, whole GB). A shaper never edits code and those with a live session were idle, waiting on an owner answer. During the release run started at 23:02, free disk fell from 29 GB to 11.6 GB by 23:19, below supervisor.diskFreeFloorGb (20), so no lead or worker could start until the keeper recovered space at about 23:22.

# Done when

A head session that builds nothing holds no build directory of its own, or an idle one gives it back without its session being stopped, and a release run on fg-server with ten idle shapers does not take free disk below the start floor.

# Notes

Not proven: what fills a shaper's directory (a seed at session start or a build it ran). Look at that first. session stop already frees a head's build directory at once; an idle waiting head is never stopped, so nothing frees it. fgos worktree targets --reap frees unused head directories only after cleanup.ttlDays. Report: plans/reports/supervisor-261225-2303-forgent-wake-checkout-clean-test-fix-opened.md on fg-server.
