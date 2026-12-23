# Wake measure: one 24-hour window, corrected

This replaces the first report of 2026-12-23 (commit 25b799dec3). That report counted every `fgos.supervisor.wake` record as a wake; more than half of them are not.

## Result

- 236 of the 536 records are wakes; 300 are not. 66 of the 236 opened a supervisor session (`started`).
- 103 wakes can be judged: 84 false and 19 true, so 82 percent of the judged wakes were false.
- 133 wakes (56 percent) stay `unjudged`, because no verdict was written after them.

## Window, machine, release

- Window: 2026-12-22T03:25:48Z to 2026-12-23T03:25:48Z.
- Machine: `fg-server`.
- Release digest: `sha256:eb6435b106e86ae3fe3fcfc96d25566fdd4afe70bfde063ddef12fdc863a3d2b`, activated 2026-12-21T14:01:57Z.

## Step 1: records per trigger and outcome

| trigger | `already-live` | `nothing-admissible` | `nothing-unhandled` | `start-failed` | `started` | `starting` | `stopped-finished` | total |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| coordination-help | 51 | 110 | 3 | 0 | 9 | 0 | 0 | 173 |
| question-answered | 31 | 35 | 2 | 0 | 5 | 1 | 1 | 75 |
| needs-judgement | 11 | 27 | 7 | 0 | 8 | 2 | 1 | 56 |
| session-no-result | 12 | 23 | 3 | 0 | 7 | 0 | 0 | 45 |
| lane-freed | 3 | 28 | 0 | 2 | 10 | 0 | 0 | 43 |
| plan-done | 6 | 15 | 3 | 0 | 3 | 0 | 0 | 27 |
| plan-ready-waiting | 3 | 15 | 3 | 0 | 2 | 0 | 0 | 23 |
| plan-drafted | 8 | 11 | 0 | 0 | 3 | 0 | 0 | 22 |
| plan-no-progress | 0 | 10 | 3 | 0 | 2 | 0 | 0 | 15 |
| manual | 3 | 6 | 0 | 0 | 4 | 1 | 0 | 14 |
| lead-turn-ended | 0 | 7 | 1 | 0 | 3 | 0 | 0 | 11 |
| main-notes-outrun-code | 1 | 6 | 2 | 0 | 2 | 0 | 0 | 11 |
| lead-ended | 1 | 3 | 1 | 0 | 1 | 0 | 0 | 6 |
| plan-became-ready | 0 | 3 | 0 | 0 | 1 | 0 | 0 | 4 |
| session-gone | 1 | 2 | 0 | 0 | 1 | 0 | 0 | 4 |
| holder-presence-unknown | 1 | 0 | 0 | 0 | 2 | 0 | 0 | 3 |
| discussion-settled | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 |
| head-socket-dead | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 2 |
| **total** | **132** | **302** | **28** | **2** | **66** | **4** | **2** | **536** |

The first report counted 535 records, one fewer; the cause of that difference was not looked for.

## Step 2: wakes and the rest

The rule of the phase file was checked on sample records of the groups it removes and keeps, and it holds.

- Not wakes: 300. 298 are `nothing-admissible` with a `plan:` subject and an error (a hold on a plan, such as `held-blocked`), and 2 are `stopped-finished`.
- Wakes: 236. 132 `already-live`, 66 `started`, 28 `nothing-unhandled`, 4 `starting`, 4 `nothing-admissible`, 2 `start-failed`.
- The 4 `nothing-admissible` records kept as wakes are `lane-freed` with subject `fg-server` and an empty error.

## Step 3: live verdicts matched again

- By the rule of the phase file (same trigger and subject, latest `wakeAt` not after the wake, no time limit), 201 wakes match a verdict: 127 false, 73 true, 1 unjudged. 72 of them had only a fill-in before.
- **Exception to that rule.** In 102 of the 201 matches the verdict was written before the wake happened, so it judged an earlier wake of the same subject and is no evidence for this one. Example: one `true` verdict on plan 261222-1138, with `wakeAt` 2026-12-22T12:29:41Z, matches wakes up to 23:17Z. Counting these would raise the true wakes from 19 to 73.
- This report therefore counts a match only when the verdict was written after the wake: 99 wakes, 80 false and 19 true. On these 99 the two rules give the same verdict.
- 391 of the 446 live verdicts judge no wake under this rule. They are judgements of events: 317 false, 66 true, 8 unjudged. One wake can cover several events.
- Some live verdicts carry no usable event instant: `wakeAt` is empty or 1970-01-01. The 2 `holder-presence-unknown` wakes judged below rest on a 1970 value; subject, trigger and writing time fit.

## Step 4: verdicts over wakes

| trigger | wakes | started | true | false | unjudged |
| --- | --- | --- | --- | --- | --- |
| coordination-help | 63 | 9 | 9 | 4 | 50 |
| question-answered | 39 | 5 | 1 | 31 | 7 |
| needs-judgement | 28 | 8 | 0 | 15 | 13 |
| session-no-result | 22 | 7 | 3 | 12 | 7 |
| lane-freed | 19 | 10 | 0 | 1 | 18 |
| plan-done | 12 | 3 | 0 | 2 | 10 |
| plan-drafted | 11 | 3 | 3 | 1 | 7 |
| plan-ready-waiting | 8 | 2 | 2 | 3 | 3 |
| manual | 8 | 4 | 0 | 0 | 8 |
| plan-no-progress | 5 | 2 | 0 | 4 | 1 |
| main-notes-outrun-code | 5 | 2 | 0 | 5 | 0 |
| lead-turn-ended | 4 | 3 | 1 | 2 | 1 |
| holder-presence-unknown | 3 | 2 | 0 | 3 | 0 |
| lead-ended | 3 | 1 | 0 | 1 | 2 |
| session-gone | 2 | 1 | 0 | 2 | 0 |
| discussion-settled | 2 | 2 | 0 | 2 | 0 |
| plan-became-ready | 1 | 1 | 0 | 0 | 1 |
| head-socket-dead | 1 | 1 | 0 | 0 | 1 |
| **total** | **236** | **66** | **19** | **84** | **133** |

`session-idle` raised no wake in the window.

False wakes, reasons grouped (a reason that names one id stands for all wakes of its group):

- `session-gone`, 2: planner finished: its plan 261222-1321 is on main and running
- `plan-ready-waiting`, 1: fg-server2 claimed the plan and set it running at 01:42:03Z, 14 s after the event; nothing to do here
- `plan-ready-waiting`, 1: admissible; the keeper admits it in code
- `plan-ready-waiting`, 1: plan was claimed and running on fg-server2 15 seconds after the event
- `discussion-settled`, 1: report only: its planner was already live and busy
- `discussion-settled`, 1: report only: the discussion's plans and source row were already done
- `needs-judgement`, 7: optional step of a case a live lead drives; the case went on and its unit is running
- `needs-judgement`, 3: needs-missing: the step had already settled pass at 22:58 and the plan's live lead owns it
- `needs-judgement`, 1: phase 8 case of plan 261222-1138, driven by its live busy lead; its validate-plan run was still running
- `needs-judgement`, 1: live lead 261222-2218 drives this case and was already handling the refused plan-validated milestone
- `needs-judgement`, 1: optional step of a case its live busy lead drives (p-xqje7x5kg3)
- `needs-judgement`, 1: the lead's only phase is parked on open owner question q-cp2srjipdm; nothing to do
- `needs-judgement`, 1: a live lead drives this case; its judge step had passed (row p-xqje7x5kg3)
- `session-no-result`, 4: `unit-run-1797925638129-83ef60ab` timed out at 08:22:24Z and was replaced by `unit-run-1797928028349-92c7e7c3` at 08:28:46Z, before each of the four wakes (judged from the run records)
- `session-no-result`, 2: live lead of the plan was already handling the blocked round
- `session-no-result`, 2: the run settled with a result; its live lead read it and queued the narrow fix itself
- `session-no-result`, 1: one settle of the run; its lead dispositioned the findings and merged phase 5
- `session-no-result`, 1: the unit settled and its live lead had already read the ticket
- `session-no-result`, 1: unit settled as findings at 09:12; live lead 261222-1138 owns it and phase 3 is done
- `session-no-result`, 1: red-team settled verdict-blocked with a report; the live plan lead is already reading it
- `question-answered`, 21: asker had already acknowledged the answer at 09:39Z
- `question-answered`, 3: merge approval asked and answered in the same second by a one-off shell; the land went through as f7e5bc8731
- `question-answered`, 2: merge gate already approved and the land is on main; asker was a shell with no head role to resume
- `question-answered`, 1: the live lead had already read the grant and was running phase 1
- `question-answered`, 1: the live planner already had the answer and was retrying the land that records it
- `question-answered`, 1: the asker and its plan claim belong to fg-server2; no session could be resumed on fg-server
- `question-answered`, 1: asker is a plain shell with no head role; the granted merge already landed
- `question-answered`, 1: the owner's own gate grant asked and answered in one call from a shell; no head asked, nothing to resume
- `lane-freed`, 1: capacity only, handled in code; lead cap was full
- `plan-no-progress`, 1: plan is claimed by fg-server2 and its footprint widen landed at the event's minute; nothing to do on fg-server
- `plan-no-progress`, 1: plan is led on fg-server2 and waits on open owner question q-4jjph6cn4p; known row p-glx6qi7n7v
- `plan-drafted`, 1: the planner had already set the plan ready six seconds later; nothing to do
- `main-notes-outrun-code`, 2: 13 commits against a limit of 12, only 3 of them notes; nothing for the supervisor to do
- `main-notes-outrun-code`, 2: a count of commit kinds; nothing to act on
- `coordination-help`, 2: c638fd29ff2a355a: refused read; the shaper was mid-work and went on by itself
- `coordination-help`, 1: lead reported a correct park on an owner question; nothing for the supervisor to do
- `coordination-help`, 1: lead had already asked the owner (q-r2q6omyomd) and its phase 1 measurement was running; no supervisor action needed
- `plan-done`, 1: plan, row and board line were already closed on main by the supervisor on fg-server2; nothing left to do here
- `plan-done`, 1: plan ran and was closed on fg-server2: board line 85bd2c9517 and row p-orrtgr5733 were already done
- `holder-presence-unknown`, 2: this machine publishes presence on origin now; nothing to do
- `lead-turn-ended`, 1: lead was waiting on its own background tests: fgos_git pid 2779142 in its target directory was still running
- `lead-turn-ended`, 1: lead was parked on q-ldv7r454ff, answered that same second; it acked at 15:53:11 and went on by itself
- `lead-ended`, 1: the lead's plan and row were already done and its board line already on main; nothing to act on

Unjudged wakes, reasons grouped:

- 31: no live verdict exists for the trigger and subject.
- 52: the only verdict was written up to 30 minutes before the wake (34 false, 18 true about the earlier event).
- 50: the only verdict was written more than 30 minutes before the wake (36 true, 13 false, 1 unjudged about the earlier event).

7 of the unjudged wakes are `session-no-result`. Their runs did settle (2 blocked, 4 inconclusive, 1 infrastructure failure), and a verdict on each event exists from before the wake (5 false, 2 true). The run records do not say whether the supervisor still had to act at the later wake, so they are not guessed.

26 corrections were recorded, all from `unjudged` to `false`: 15 `question-answered`, 4 `session-no-result`, 3 `main-notes-outrun-code`, 2 `plan-no-progress`, 2 `holder-presence-unknown`.

## Step 5: reconciliation

`fgos metrics query --kind fgos.coordination.wake-judged ... --since 2026-12-22T03:25:48Z`, read right after the corrections, gives 877 records: 385 false, 79 true, 413 unjudged.

| part | records | false | true | unjudged |
| --- | --- | --- | --- | --- |
| live verdicts written in the window | 419 | 352 | 61 | 6 |
| fill-ins of the first report | 405 | 0 | 0 | 405 |
| corrections of this report | 26 | 26 | 0 | 0 |
| written after the window, not fill-ins | 27 | 7 | 18 | 2 |
| **total** | **877** | **385** | **79** | **413** |

Of the last part, 11 records judge events after the window and 16 judge events inside it. 299 of the 405 fill-ins belong to records that are not wakes; they stay in the store and are left out of the table of step 4.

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

## For steps 6 and 7 (the lead)

- p-kaukxf2xwf: 84 false wakes of 103 judged. `question-answered` (31) and `needs-judgement` (15) are the largest groups. The missing evidence for the 133 unjudged wakes is a verdict written after the wake.
- p-ib5ar6pqxj: `lead-turn-ended` has 4 wakes: 1 true, 2 false, 1 unjudged. `session-idle` has none.
