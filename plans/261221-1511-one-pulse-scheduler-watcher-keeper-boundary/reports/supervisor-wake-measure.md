# Supervisor wake time per step (phase 03 measure)

Measured 2026-12-21 on this machine from existing records only. Read-only; nothing was changed.

## What the records are

- 20 supervisor assignments exist (`.fgos/assignments/head-supervisor-*/runs/01/`), all inside the 30-day window
  (2026-11-27 to 2026-12-21). Start = epoch in the `cmd_<ms>` attempt id; end = `receipt.json` `publishedAt`;
  ending = `receipt.json` `outcome`. 19 are wakes. `head-supervisor-live-after-rc-1` is `abandoned-not-started`
  (3516 min on paper, never ran): excluded.
- Per-request trail: `supervisor.log` of each run, one line per request the head sent (`head-request <id>-<ms> <verb> ... done|refused`).
  The log names the verb class only. All `fgos ...` calls that are not a named verb show as bare `fgos`.
- `fgos.coordination.wake-judged` (22 records, `fgos metrics query`, files `.fgos/observe/records/pid-*.jsonl`), all
  written 2026-12-21 03:14 to 06:39. Triggers: coordination-help 12, coach-due 8, needs-judgement 1, plan-ready-waiting 1.
  Verdict true 13, false 9.
- `fgos.watcher.tick`: no records in 30 days; `watcher.enabled` is false here. So no wake in this data was started by the watcher.
  They were started by hand or by heads. This limits what the numbers say about a watcher-driven rhythm: they show no
  trigger-to-wake latency, no wake frequency per event and no cost of wakes the watcher would have started.

## Wake durations (19 wakes)

- Total 375.8 min. Median about 5.8 min; 15 of 19 are under 17 min.
- Ended by `cancel` 15, `gate-lost` 2 (forgent-1, live-after-rc-2), 17 in all with a cancel/gate-lost shape; the receipt of
  the others is the same `cancelled`. No receipt shows a clean `supervisor done` outcome: every run closes as `cancelled`
  (a stop after `done` and a stop by hand look the same here). So "how it ended" cannot be split into done vs session-stop.
- Over 30 min: two, `head-supervisor-forgent-4` (136.6 min) and `-5` (129.7 min), both 2026-11-28. They are 260 of the 375.8
  min (69%).

## Where the time goes (gap between consecutive requests, charged to the earlier request's verb)

98.6 min of the 375.8 min has a request trail. The gap after a request is that call's own run time plus the head's
thinking before the next call; the log cannot separate the two.

| Step (verb class in log) | Calls | Minutes | Share of 98.6 | Keeper rule could take it |
|---|---|---|---|---|
| `request result` (release run wait, ticket reads; SKILL "Release", "Lock refusals", running-plan check) | 149 | 53.7 | 54% | Release wait: yes in part (a keeper job waits on events, phase 08); judgement of the answer stays |
| bare `fgos` (queue, plans, handled, backlog show/set, checkpoint, done: not told apart) | 308 | 36.0 | 37% | Unknown split; queue/handled/done of capacity events yes, judgement events no |
| `session rotate` (on-site / restart) | 3 | 2.6 | 3% | no |
| `can-i` (permission probes) | 113 | 1.9 | 2% | not a wake step; noise of the head |
| `supervisor` (raise, records) | 12 | 1.4 | 1% | no |
| `questions ask/answer/cancel/ack` | 22 | 1.5 | 2% | question drain and defaults: yes (phase 07) |
| `metrics` (wake-judged record) | 10 | 0.8 | 1% | no |
| `session start/stop/write`, `release run`, `release check`, `land`, `run` | 25 | 0.7 | 1% | start/stop of idle heads: yes (tending, cleanup) |

Top 3: (1) `request result` 53.7 min, 54%; (2) bare `fgos` 36.0 min, 37%; (3) `session rotate` 2.6 min, 3%.
Nothing else passes 2%. The one clear signal: more than half of a wake that has a trail is spent waiting on a ticket
(a release or a land), not judging.

Per-run first-to-last request span: 0.2 to 16.6 min (forgent-6 16.6, forgent-7 15.3, forgent-8 14.7, probe-2 12.4,
forgent-5 10.4). forgent-4 spans 2.8 min and forgent-5 10.4 min of their 130+ min.

## What the data cannot say

- **The two long wakes.** forgent-4 and -5 sent their last request 2.8 and 10.4 min after their first, then nothing until
  the cancel at 136.6 and 129.7 min. The log shows a release run and `request result` calls at the start and no
  call after; the 120+ min that follow is idle or waiting inside the head and has no record. The session transcript was
  not kept (`session-dir-undeclared`, seen on 7 runs). Not estimated, not split by step.
- **Step identity inside bare `fgos`** (queue vs plans vs checkpoint vs `backlog show`) and so the SKILL steps 1, 2, 3
  (queue drain, question drain, plan inspection on an empty queue) and the checkpoint cannot be priced separately.
  Only the sum, 36.0 min, is known.
- **Operations chores (disk, catch-up, branch moves)** and **on-site visits** (`session read`) are not in the trail as
  such: `session read` is not logged and chores run as `run`/`fgos`. No number.
- **Model thinking time** is mixed into every gap.
- **Wake-judged verdicts** cover 22 events in one afternoon (2026-12-21); they say 13 true / 9 false but carry no duration, so
  they cannot weight steps by time. Nine false wakes of 22 is the only cost signal on wake necessity.
- **Trigger and latency**: no watcher ticks, so time from event to wake is unknown.
- 19 wakes over 30 days, 13 of them on 2026-11-27, 11-28 and 2026-12-21: a small, clustered sample (several are probes and
  rc live checks, not routine wakes: names `probe-*`, `live-after-rc-*`).
- Friction rank shows no supervisor-wake class with a duration (`settle-wake-missed` and `full-suite-queue-no-hold-door` are the
  only wake/queue names; neither carries a time).

## For phase 11

Do not change the supervisor skill on shares from this table alone. What is safe to say: release/ticket waiting is the
largest traced cost, the keeper job that waits on events (phase 08) targets it; the two over-30-min wakes are unexplained
and need the session transcript kept (declare a session directory for the supervisor executor) before any step-level claim.

Evidence paths: `.fgos/assignments/head-supervisor-*/runs/01/{receipt.json,closed.json,supervisor.log}`;
`.fgos/observe/records/pid-*.jsonl` (`fgos metrics query --kind fgos.coordination.wake-judged --since 2026-11-21`);
`fgos metrics query --kind fgos.watcher.tick --since 2026-11-21` (0 rows).
