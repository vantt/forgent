---
id: p-s37ty4xnwy
title: backlog set creates a work item for a discussion address that backlog show calls unknown-item
status: proposed
priority: P2
area: work-item
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-rcoz@fg-server2
---

# Why

On 2026-12-21 a shaper ran `fgos backlog set discussion:ds-czb3fvckeo-host-aware-claims --status ...` (the directory name, not the id). The door accepted it and created a stray item, which went settled at 03:32:10 and then paused, while `fgos backlog show` on the same kind of full-slug address answered unknown-item. The real discussion is discussion:ds-czb3fvckeo. Write and read disagree on which addresses exist, so a head can write facts nobody can read back, and a stray settled discussion can make the keeper start a planner for nothing. Coordination events 9100b882b0a94a14 and 931c4bdaa4f480fb.

# Done when

`backlog set|link` resolves a discussion address by the same rule as `backlog show`: an address that show calls unknown-item is refused by set with that code, and the stray item discussion:ds-czb3fvckeo-host-aware-claims is retired.

# Notes

Seen by the supervisor on fg-server2. The shaper also hit `supervisor raise: argv-not-allowed: --kind takes one of coordination-help` (event 4cde64e41ed2be1c) while reporting it.
