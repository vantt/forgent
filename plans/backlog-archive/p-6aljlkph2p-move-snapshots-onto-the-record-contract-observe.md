---
id: p-6aljlkph2p
title: Move snapshots onto the record contract (observe, priority low; L10 rest of the ops-metrics plan)
status: done
priority: P3
area: observe
created: 2026-11-21
---

# Why

`fgos metrics snapshot` writes `observe.snapshot.v1` to `.fgos/observe/snapshots/`, outside the v2 write door and its health counters.

# Done when

Snapshots are a declared kind written through the record door; an explicit migration copies the old shards; readers use the records; the old writer and contract are deleted after the migration (L10).

# Notes

Migrated from the legacy backlog table. Original status: proposed.

## Closing note

Landed in 21e8da56f9; full release gate green at c5e16e68e8 (release check c-21916-1796300065412). Recorded by the supervisor on 2026-12-03.
