---
id: p-a3pwwllx27
title: "Lead cannot open a workflow case: fgos workflow propose refusal is cut off (host-output-unreadable)"
status: done
statusC: done
priority: P1
area: workflow
workType: task
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-e7gv@fg-server2
---

# Why

A lead's writing run now needs a workflow case (lead-run-outside-case). On 2026-12-18 two verified plans (261217-2007-macos-git-wal-port, 261217-2011-macos-node-suite-portable) could not refresh onto main for their land, because `fgos workflow propose` answers ok:false and the confined socket relay truncates the JSON inside slices[0].writes, so the refusal reason is never readable. Each plan then needs the owner to refresh by hand. Evidence: plans/261217-2011-macos-node-suite-portable/reports/lead-261218-1742-phase-5-land-refresh-blocked.md; friction class workflow-propose-output-truncated; owner question q-a24aqwnbg7.

# Done when

A confined lead running `fgos workflow propose` on a plan's slice file gets either an opened case or a complete, readable refusal code; a land refresh of a running plan no longer needs the owner's hands.

# Notes

Two causes may both be real: the relay's output cap, and whatever propose refuses for these plans. Fix the relay first so the second is visible.
