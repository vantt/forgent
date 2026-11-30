# Live wake check on fg-server2 (phase 9, criterion 7)

Result: a lead slept with a wake time two minutes ahead was started again by the watcher with no person acting after
the sleep command. The head was live 71 seconds after its `wakeAt`, started inside the first watcher tick that read
its record after `wakeAt` had passed.

## Release

Release `sha256:5fe0bf02266066f399b5883a516fd1b590c82c1fcbf77bc4791bc7c2e6a24caa` (main `257b74847b`, carrying
phases 1-8) was active on fg-server2; the woken head's supervisor ran from that release's `bin/fgos` (journal line
below).

## Times (UTC, 2026-11-30)

| time | event | source |
|---|---|---|
| 13:37:28.980 | sleep handoff written (`261130-1337-ffc727dd.md`, `rotate: sleep`) | `.fgos/runtime/session-rotation/lead-forgent-261129-0719-stop-w-f7196/latest.json` |
| 13:37:30.193 | `fgos session stop` answered `{"stopped": true}` | `/var/tmp/r/0719-p9-sleep.txt` |
| 13:39:22 | watcher tick starts (systemd unit `fgos-watcher-e9756c48.service`) | `journalctl --user` |
| 13:39:28 | `wakeAt` of the sleep record | handoff header `wake at: 2026-11-30T13:39:28Z` |
| 13:40:38 | `fgos-run-cmd_1796046038245_2d6c8824.scope` started: `<release>/bin/fgos internal supervise --envelope .fgos/assignments/head-lead-forgent-261129-0719-stop-w-f7196-5/runs/01/envelope.json` | `journalctl --user` |
| 13:40:39.266 | new placement `startedAt`; `fgos session list --json` shows the role `live` | `placement.json`, `fgos session list --json` |
| 13:40:39 | same tick logs `watcher tick: woke-supervisor (active)` and finishes 13:40:43 | `journalctl --user` |

No person acted between 13:37:30 and 13:40:39: the supervisor, who ran the owner's commands for `q-qmblh7m64m`,
reported the role live again at 13:41:01 and typed nothing into the session.

## Argvs (run by the supervisor from an unconfined shell, `q-qmblh7m64m` A)

1. `fgos watcher status --json` — failed: `fgos: unknown watcher subcommand "status". Available: tick, tune`
   (`/var/tmp/r/0719-p9-watcher.json`). The plan's host-step table names a verb that does not exist. The timer's
   running state is instead read from the systemd journal: `fgos-watcher-e9756c48.service` ran at 13:36:14, 13:37:16,
   13:38:18, 13:39:11 and 13:40:39 finishes, one tick about every 60-65 seconds (`watcher.activeIntervalSec: 60`;
   each tick takes about 50-80 seconds of wall clock, so the next tick starts as the previous ends).
2. `fgos session stop lead --name forgent-261129-0719-stop-w-f7196 --reason sleep --wake-at <now+2m> --plan plans/261129-0719-stop-wake-never-fire --phase 09`
   — `{"stopped": true}`.
3. `journalctl -k --since '2026-11-26 16:50' --until '2026-11-26 19:45'` — saved to `/var/tmp/r/0719-p7-kernel.txt`
   (phase 7 evidence; see below).

## Placement before and after

- Before: generation 4 of `head:lead-forgent-261129-0719-stop-w-f7196`, session `ffc727dd-a044-4e8f-936c-239eae006a9c`,
  ended by the sleep.
- After (`placement.json`):
  `{"gen":5,"placement":{"host":"terminal","key":"cmd_1796046038245_2d6c8824"},"persona":"lead","startedAt":"2026-11-30T13:40:39.266Z","provider":"claude","wake":{"mode":"fresh","reason":"provider-unknown"}}`.
  The wake opened fresh with the handoff, not by resume (`provider-unknown`): criterion 9's debt-ok fallback, as
  phase 2 recorded.

## Keeper decision

The keeper writes no per-record decision line to a file (`.fgos/runtime/keeper/runs.log` last changed 2026-11-27).
Its decision is observed by its effects: the start scope at 13:40:38 inside the tick, and the keeper's mailbox notice
delivered to the woken head, `keeper: 261129-0719-stop-wake-never-fire:lead is actionable; read its source before
acting.` A `Start` is the only keeper decision that launches a placement, so the decision for this record was `Start`.

## Against the verify line

"Woken by the watcher within one interval after its `wakeAt`": the head was started 70 seconds after `wakeAt`, by
the tick that was running at `wakeAt` (it began 6 seconds before, read records later in its run). No earlier tick
could see the passed `until`, and the start did not wait for a further tick. With a 60-second interval and ticks that
take 50-80 seconds, that is the next possible tick. Criterion 7 is met.

## Phase 7 evidence (kernel log, 2026-11-26)

`/var/tmp/r/0719-p7-kernel.txt` holds 75 OOM lines between 16:50 and 19:45; the first is
`17:00:04 Out of memory: Killed process 4061670 (fgos) ... anon-rss:1398000kB`, followed by many `MainThread`
(agent CLI) kills. This confirms the OOM cause item 1 of `diagnosis-socket-loss-and-secretary-tick.md` already
named as proven; items 2 to 4 still need a live incident.

## Found during the check (for the closing report)

- `fgos watcher status` does not exist; the plan and phase 9 named it.
- The watcher unit leaves processes behind (`Unit process 230762 (fgos) remains running after unit stopped`,
  13:38:21) and logs `mailbox-sync: ... operation-recovery-required` on every run.
