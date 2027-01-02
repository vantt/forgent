---
id: p-em5ihsb2mq
title: land --paths commits untracked files under a named plan directory beyond the exact paths it was given
status: done
priority: P2
area: git
created: 2026-12-08
createdBy: supervisor:fgos-5xp6@fg-server2
---

# Why

On 2026-12-08 the confinement-to-rust lead ran land --paths with three named files; commit 068a7c1b80 also carried the untracked plans/261124-1853-confinement-to-rust/reports/lead-261208-0212-confinement-land-blocked.md and reports/merge-resolutions/**. The verb's help says it commits exactly the named paths, so any head can land stray scratch files on main without knowing.

# Done when

land --paths commits only the paths named on its argv (a named directory only when the directory itself is named), and a test proves an untracked sibling file under the same plan directory stays untracked after the land.

# Notes

Reported by head:lead-forgent-261124-1853-confinemen in supervisor event ef7c4a7556dfa168. Related: p-xeq6vfva6j (leads leave untracked files under plans/reports).

## Closed by

Plan 261208-1813-release-land-no-false-fail, fix commit 67ea5177e6 on branch release-land-no-false-fail (hash may change at land). `leftover_reports` retired; `land --paths` commits only named paths plus the door's own files; the owning test leaves untracked report siblings untracked.
