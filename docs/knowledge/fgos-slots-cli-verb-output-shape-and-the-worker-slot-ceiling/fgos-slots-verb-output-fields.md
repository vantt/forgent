---
type: reference
title: fgos slots verb output fields
tags: [cli, worker-slots, occupancy, ceiling, seats, level]
source_capture_ids: [tsk-3dt]
authoritative_for: fgos slots CLI verb output shape
framework: diataxis
mode: reference
---
# `fgos slots` verb output fields

The read-only view of the machine's agent seats. Leads, planners and workers of every project on a machine draw from one
pool; how it is sized and ordered is in
[run-supervisor/spec.md](../../platform/run-supervisor/spec.md) section 5.4, and how admission uses it in
[supervision/spec.md](../../platform/supervision/spec.md) section 1.3.

## Invocation

```bash
fgos slots --json
```

It takes no seat, writes no marker and is not paginated.

## Output

| Field | Meaning |
|---|---|
| `lanes.ceiling` | `workerSlots.ceiling`, or `null` when unset. |
| `lanes.live` | Held seats of the worker pool. |
| `lanes.free` | Free worker lanes under the ceiling, or `null` without a ceiling. |
| `lanes.seats` | One `{k, held}` row per worker seat file. |
| `heads.stranded` | Live heads started on a release other than the active one, each `{head, release, active}`. |
| `pool.mode` | `measured` while the machine's parallel level bounds the seats, else `fixed`. |
| `pool.level` | The level last written; `null` when the machine has none. |
| `pool.changedAt`, `pool.measuredAt` | When the level last changed and was last measured, in epoch seconds. |
| `pool.thresholds` | The disk-pressure thresholds in use, `{low, high}` in percent: learned from the machine's standard runs, else configured. |
| `pool.held` | Held seats of the whole machine, `{workers, heads}`. |
| `pool.byProject` | The same two counts for each project that holds a seat. |
| `pool.waiting` | Projects with a fresh waiting marker. |

A fact that cannot be read is `null`, never 0.
