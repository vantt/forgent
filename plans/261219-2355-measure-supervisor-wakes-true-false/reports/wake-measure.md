# Wake measure: one 24-hour window (phase 2, row p-br2dm27rgg)

## Window, machine, release

- Window: 2026-12-22T03:25Z to 2026-12-23T03:25Z (the instants the reminder for this phase gave).
- Machine: `fg-server` (every watcher, wake and verdict record in the window carries `origin.host: fg-server`).
- Release digest: `sha256:eb6435b106e86ae3fe3fcfc96d25566fdd4afe70bfde063ddef12fdc863a3d2b` (`.fgos/installation/activation.json`, activated 2026-12-21T14:01:57Z). The verdict door (phase 1, `c7297d785e`, 2026-12-20) landed before that activation.
- The phase file says the window is the first 24 hours after activation (2026-12-21T14:01Z to 2026-12-22T14:01Z). This report uses the reminder's window instead. The two overlap for about 10.6 hours.

## Step 3: this machine ran the watcher

`fgos.watcher.tick` by outcome: 1337 ticks, of which 776 `noop`, 389 `skipped-busy` and 172 `error`. The rows exist, so the phase is not parked again.

## Step 4: counts

`fgos.supervisor.wake`: 535 wakes. By trigger and outcome (full table from `fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.trigger --by fgos.supervisor.outcome`):

- Outcomes overall: `nothing-admissible` and `already-live` dominate; `started` is the minority. Triggers with the most wakes: coordination-help 172, question-answered 75, needs-judgement 56, session-no-result 45, lane-freed 43.
- `session-idle` raised no wake in the window.
- `lane-freed` had 2 `start-failed` outcomes.

`fgos.coordination.wake-judged` read back for the same window (the live verdicts): 419 records, 352 `false`, 61 `true`, 6 `unjudged`. It counts verdicts for events, and several events were judged without a recorded wake in the window, so 419 is not a subset of the 535 wakes.

## Step 5: matching wakes to live verdicts

A wake matches a live verdict with the same trigger, the same subject, and a `wakeAt` within 30 minutes of the wake record. Result: 130 of 535 wakes have a live verdict (38 true, 92 false) and 405 have none.

| trigger | wakes | live true | live false | live unjudged | no verdict (filled in unjudged) |
| --- | --- | --- | --- | --- | --- |
| coordination-help | 172 | 22 | 4 | 0 | 146 |
| question-answered | 75 | 1 | 20 | 0 | 54 |
| needs-judgement | 56 | 0 | 22 | 0 | 34 |
| session-no-result | 45 | 5 | 13 | 0 | 27 |
| lane-freed | 43 | 0 | 11 | 0 | 32 |
| plan-done | 27 | 2 | 4 | 0 | 21 |
| plan-ready-waiting | 23 | 3 | 5 | 0 | 15 |
| plan-drafted | 22 | 3 | 3 | 0 | 16 |
| plan-no-progress | 15 | 0 | 0 | 0 | 15 |
| manual | 14 | 0 | 0 | 0 | 14 |
| lead-turn-ended | 11 | 2 | 2 | 0 | 7 |
| main-notes-outrun-code | 11 | 0 | 1 | 0 | 10 |
| lead-ended | 6 | 0 | 2 | 0 | 4 |
| session-gone | 4 | 0 | 2 | 0 | 2 |
| plan-became-ready | 4 | 0 | 0 | 0 | 4 |
| holder-presence-unknown | 3 | 0 | 0 | 0 | 3 |
| discussion-settled | 2 | 0 | 2 | 0 | 0 |
| head-socket-dead | 2 | 0 | 1 | 0 | 1 |
| **total** | **535** | **38** | **92** | **0** | **405** |

The 405 wakes with no verdict were each recorded once as `unjudged`, reason "not judged when handled", in one `fgos metrics record --json -` call (405 written, none refused). That includes the 27 `session-no-result` wakes: none was judged from `fgos.run.settled`, because the watcher README gives no true or false rule for that trigger beyond "see its section", and that section has none.

Unjudged share: 405 of 535 wakes, 76 percent. This is the main finding of the window: three of four wakes cannot be called true or false. The missing evidence is a verdict written at handling time; no record afterwards says what the head was doing. Of the wakes that were judged, 92 of 130 (71 percent) were false.

Two triggers the follow-up rows name:

- `lead-turn-ended`: 4 judged (2 true, 2 false), 7 unjudged. It cannot yet show a false-wake rate.
- `session-idle`: no wakes, so nothing to measure.

## Step 6: read-back

The 405 fill-in records carry the instant they were written, 2026-12-23 about 03:44Z, which is after the window closes, so the window query does not return them. Read back separately:

- Window query (`--since 2026-12-22T03:25Z --until 2026-12-23T03:25Z`): 419, unchanged from before the fill-in. These are the live verdicts.
- Fill-in query (`--where fgos.coordination.verdict=unjudged --since 2026-12-23T03:25Z --until 2026-12-23T04:30Z`): 405. This equals the table's last column.

The report's verdict table and the read-back agree. A reader who queries the window alone sees no fill-in; the 405 are counted from the written instant. If the phase wants them inside the window, they must be re-recorded with the wake instant as `ts`; that was not done because a record is not rewritten by hand.

## The 7 `error` and 11 `skipped-busy` watcher ticks in the first 34 ticks

The first 34 ticks of the window run from 03:25:48Z to 04:01:59Z: 16 `noop`, 11 `skipped-busy`, 7 `error`. Both counts match the figures reported.

`skipped-busy` (11): the previous tick of the same watcher was still running, so this one did nothing (no `problem` text). Instants: 03:35:14, 03:39:18, 03:40:19, 03:43:22, 03:47:24, 03:50:22, 03:54:27, 03:55:28, 03:57:29, 03:59:30, 04:01:33.

`error` (7), each paired with a `skipped-busy` tick within about a minute:

| instant (Z) | problem |
| --- | --- |
| 03:35:39 | claims: presence-unavailable: lock-busy, Timeout waited 10000 ms |
| 03:40:20 | claims: presence-unavailable: lock-busy, Timeout waited 10000 ms |
| 03:43:56 | claims: presence-unavailable: lock-busy, Timeout waited 10000 ms |
| 03:45:30 | claims: presence-unavailable: claim-git-unavailable, resource-busy |
| 03:50:31 | claims: presence-unavailable: claim-git-unavailable, resource-busy |
| 03:57:51 | claims: presence-unavailable: claim-git-unavailable, resource-busy |
| 04:01:59 | claims: presence-unavailable: lock-busy, Timeout waited 10000 ms |

Reading: all seven errors come from the same step, the claim presence read, which waited 10 seconds for a lock or found git busy. Heavy parallel `rustc` builds drove this 24-core machine's load above 100 on some occasions, and these are the failures such load causes (lock waits, busy git). That link is an inference: I did not check that load was high during 03:25 to 04:02Z, and no record in the window measures load.

Over the whole window the same pattern holds: of 172 errors, 118 are `lock-busy` with the 10-second timeout, 32 `claim-git-unavailable` resource-busy, 13 `fetch: resource-busy`, 5 `fetch` plus `lock-busy`, 2 `git-wal-unreadable`, 1 `fetch: remote-advertisement-failed` and 1 `fetch` plus `claim-git-unavailable`. Errors and skipped ticks together are 561 of 1337 ticks (42 percent): the watcher spent two ticks in five not doing its job.

## Step 7: follow-up rows

Not opened. The measure supports these rows, which need an owner or the supervisor to create (the phase says a false wake opens a row; I did not add rows beyond what the reminder asked for):

1. p-kaukxf2xwf (all triggers): 92 false of 130 judged wakes. Done when the cause of the false wakes is fixed and the window is re-measured through the door.
2. p-ib5ar6pqxj, `lead-turn-ended`: 2 false of 4 judged. Too few judged to size it.
3. A finding row for the 76 percent unjudged share: name the missing evidence (a verdict written when the event is handled) and ask that `session-no-result` get a documented rule, so it can be judged afterwards.
4. A row for the watcher: 42 percent of ticks are `error` or `skipped-busy` on claim presence lock waits.

## Unresolved

- Which window counts: the reminder's or the first 24 hours after activation, as the phase file says.
- Whether the 405 fill-in records should be rewritten with a `ts` inside the window.
- Whether to open rows 1 to 4 above.
