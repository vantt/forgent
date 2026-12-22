# Live check of the one-pulse unit on the activated release

Date: 2026-12-22. Machine: fg-server. Release `eb6435b106e8` (origin/main `be501de4bf`). Row p-st7nyijuwp.
`fgos doctor --fix` was run by the owner's order at about 10:02 (+07); the first pulse after it ran at 10:02:44.

| Done-when | Evidence |
|---|---|
| `fgos doctor` shows `scheduler-timer` green | `ok`: "systemd timer fgos-scheduler-e9756c48 pulses the scheduler every 60 s" |
| no mailbox-sync, account-probe or watcher unit of the project remains | `systemctl --user list-unit-files` lists only `fgos-scheduler-e9756c48.{service,timer}` and the unrelated `fgos-disk-sweep.{service,timer}` |
| the unit keeps a head a job started alive after the pulse ends | the service has `Type=oneshot`, `KillMode=process`; the journal logs "Unit process ... (fgos) remains running after unit stopped" and the same for two `bwrap` processes after a pulse, and the job's detached head survives |
| runs recorded at about 60 s | `fgos scheduler jobs` lists presence, mailbox-sync, detect, keep at the same `started` second, `nextDue` = started + 60. Pulse spacing from the journal over 40 minutes: 39 intervals, min 60 s, median 61 s, max 61 s, mean 60.9 s |
| measured detection-to-action lag written next to the scratch figures | **not measured here.** The live run has no per-event detection and action pair to subtract yet; the scratch figure of plan 1511 phase 12 stands (median 45 s, p90 102 s over 23 samples) |

## Observations (not diagnosed)

- Every job record in `.fgos/runtime/scheduler/<job>.json` has `ended: null` and `exit: null`, including jobs that finished (their logs show output). Either the pulse records only the start and the end is written elsewhere, or the end is never recorded. Not checked in the code.
- One pulse consumed about 49 s of CPU in 17 s of wall clock and a 1.6 GB peak (journal line of 11:41:25). Not compared with the old three timers.
- Of the first 34 watcher ticks since the watcher was enabled at 10:25, 16 were `noop`, 11 `skipped-busy` and 7 `error`; the `error` ticks carry no cause text (row p-mxd3twqmkt, being fixed).
