# Measure after the change: live ticks on fg-server2

Phase 4 of plan 261128-2236 (criteria 3 and 4, D3, D4). Measured on fg-server2 by the supervisor on 2026-11-28
18:29-18:31Z against release `sha256:f51ad501409e`, built from main `a35c5c3e83` (phases 2 and 3), activated
2026-11-28T18:11:17.329Z (`act_000001a2235ab6d1`). Raw figures: `plans/reports/supervisor-261129-0130-watcher-tick-measure-after.md`.
Before figures: `reports/measure-before.md`.

**Verdict: criterion 3 is met. A full tick went from 20-32 minutes to inside its 60 s interval, with no tick skipped
as busy in 19 ticks. Criterion 4 is met as written (the fold reads through `read_checkpointed`, and its cost before and
after is shown below), but the per-fold saving is small; the large win is criterion 2, one fold per tick instead of 329.**

## Criterion 3: three consecutive full ticks

Source: `fgos metrics query --kind fgos.watcher.tick --since 2026-11-28T18:11:17Z --json` (count 19, skipped 0); the
per-tick rows were read from the raw records in `.fgos/observe/records/*.jsonl`, because the query has no per-row
output.

| Tick (UTC) | Mode | Outcome | Raised | Duplicate | Wakes | Errors | Spacing to previous tick |
|---|---|---|---|---|---|---|---|
| 18:27:25.969 | active | noop | 0 | 307 | 0 | 0 | 60.2 s |
| 18:28:30.118 | active | noop | 0 | 307 | 0 | 0 | 64.1 s |
| 18:30:09.476 | active | woke-supervisor | 0 | 306 | 1 | 0 | 99.4 s (the previous tick woke the supervisor) |

Across all 19 ticks since activation (18:11:48 to 18:30:09) spacing was 37-69 s at a 60 s interval, apart from the
tick after a supervisor wake. Raised and errors were 0 throughout; duplicate drifted from 314 to 306. No tick after
activation has a `skipped-busy` outcome.

The tick's own wall time is not recorded by any door that exists today (per-step timing in the tick span is a non-goal
of this plan). It is read the way phase 4 step 4 defines: each tick is followed by the next one about one interval
later with no `skipped-busy` tick between them, so each finished inside the 60 s interval.

| | Before (phase 1) | After |
|---|---|---|
| Full tick | 1767 s and 1913 s (latest two ticks); about 26 min apart | finishes inside the 60 s interval; ticks 37-69 s apart |
| Queue folds per tick | 329 (328 raises plus the wake's read) | 1 for the raise step (criterion 2, owned by `packages/supervision/rust/tests/watcher.rs`) |
| Rows answered per tick | 328 | 306-314, almost all duplicates |

## Criterion 4: one fold's cost

Source: `fgos supervisor queue --json`, three runs, wall time. Each run is one process that opens the queue and folds
it once, so the figure includes process start and the CLI's own work.

| | Run 1 | Run 2 | Run 3 | Median |
|---|---|---|---|---|
| Before, read from zero | 6.83 s | 6.45 s | 3.67 s | 6.45 s |
| After, checkpointed read | 3.66 s | 3.76 s | 3.64 s | 3.66 s |

The median fell from 6.45 s to 3.66 s and the spread went away, but the after figures match the fastest before run
(3.67 s). These numbers cannot separate the checkpoint's saving from process start and the read's fixed work
(listing mirrors, verifying the retained file against the live tips), and the checkpoint report (`continued`) is
not surfaced by the CLI. The checkpoint file was present and current at measurement time.

## Change after the measurement

At measurement the queue kept its own checkpoint file, `.fgos/cache/supervision-queue-history.json`, next to the
Node work-state read's `.fgos/cache/event-history.json`. The two files were byte-identical (5,286,599 bytes): both
reads ask the same query (stream `project`, project order, this store as origin; Node's read defaults
`project = true` in `src/event-store/native.mjs`). Phase 3's brief named a differing project flag that does not exist.
Phase 4 points the queue at `event-history.json`, as phase 3 step 1 prescribes for identical queries: one history,
one file. The fold's cost does not change, because the content is the same; one 5 MB write per new commit is saved.

## Gaps

- The tick's wall time is inferred from tick spacing and the absence of `skipped-busy`, not timed directly.
- The fold figures include process start; the checkpoint's own saving is not isolated.
