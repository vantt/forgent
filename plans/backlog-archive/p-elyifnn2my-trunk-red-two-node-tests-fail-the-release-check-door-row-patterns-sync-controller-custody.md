---
id: p-elyifnn2my
title: "Trunk red: two Node tests fail the release check (door-row patterns, sync controller custody)"
status: done
statusC: done
priority: P1
area: release
workType: task
created: 2026-12-20
createdBy: supervisor:fgos-p6kf@fg-server2
---

# Why

Release ticket c-1574041-1797771907495 (2026-12-20 13:12Z, fg-server2) answered checks-failed on `fgos coding test run --only node`, so no release can ship until trunk is green. Failing: 'every door row holds: patterns appear only in allowed or debt files, and no entry is stale' and 'sync: controller death retains custody and recovers unknown rejection without replay'. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1574041-1797771907495.log (local to fg-server2).

# Done when

Both tests pass on main, or each is shown to be retired with its owning proof named, and `fgos release run` no longer answers checks-failed for them.

# Notes

Found by the supervisor wake report plans/reports/supervisor-261220-2007-wake-fg-server-disk-and-fast-lane-escalation.md. The first test is the door-pattern guard, so a recent land likely added a pattern outside its allowed files; the second may be flaky.
