# Phase 03: Measure supervisor wake time per step

Discussion §3 row 14 and hand-off "Open points": the planner measures wake time per step before changing the
supervisor skill, and changes nothing there on a guess. Feeds phase 11 only.

## Inputs

- `core/skills/fgos-supervisor/SKILL.md` (the steps a wake runs).
- The wake records of the last 30 days: `fgos metrics query` / wake-verdict records the supervisor persona can read,
  and `.fgos/assignments/head-supervisor-*/runs/*/closed.json` (start, end, how it ended).
- `fgos friction rank --limit 20` for supervisor-wake signatures.

## Files it may write

`plans/261221-1511-one-pulse-scheduler-watcher-keeper-boundary/reports/supervisor-wake-measure.md` only.

## Steps

1. For each wake in the window: duration, trigger, how it ended (`supervisor done` or `session-stop`).
2. Split each long wake (over 30 min) by step, from its verdict record and its tool-call trail where kept: release
   waits, operations chores (disk, catch-up, branch moves), on-site visits, plan inspection on an empty queue,
   question drains, checkpoints.
3. Name which steps a keeper rule of this plan takes over (tending, cleanup, takeover, question defaults) and which
   stay judgement.
4. Write the report: a table step -> total minutes -> share -> "keeper rule takes it" yes/no, and the evidence
   paths. Where the trail is gone, say so; never estimate a share without a record.

## Verify

The report exists and every number in it names its source record. No code changes.

## Rollback

Delete the report.
