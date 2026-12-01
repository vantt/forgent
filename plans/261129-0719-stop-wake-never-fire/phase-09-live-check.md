# Phase 9: Live check on fg-server2

Depends on phase 8 landed, released and activated on fg-server2. Acceptance criterion 7, and the R8 check that the
watcher timer runs there.

## Inputs

- The released tree on fg-server2 (`fgos release run`, supervisor).
- The owner's answer to the question listed in plan.md, Beyond the rule: no confined head can pass `--wake-at`
  (`apps/fgos/src/routing.rs` forwards only persona, name and reason for a confined `session stop`; row
  p-i3wtdpfeyk, a non-goal here), so the sleep that starts the check is run from an unconfined shell.
  Answered 2026-11-30 (`q-s3a3jmspt4`, option A): the owner runs that one command from their own shell on fg-server2.
  The lead asks for it with a new owner question carrying the exact argv once phase 8 is released and a head is
  picked, and records the time the owner ran it.

## Footprint

`plans/261129-0719-stop-wake-never-fire/reports/live-wake-check.md` (new).

## Steps

1. Confirm the watcher timer runs on fg-server2 (`fgos watcher status --json`; it answers `ask` for the supervisor,
   so the table files the owner question with the argv) and record its interval.
2. Pick a live lead of a running plan on fg-server2 that is idle (or this plan's own lead once its work is landed).
   The owner, from an unconfined shell (`q-s3a3jmspt4` A), runs `fgos session stop lead --name <head> --reason sleep --wake-at <now + 2 minutes> --plan
   <its plan dir> --phase <NN>`.
3. With no person acting, read the outcome after the wake time plus one watcher interval: `fgos session list --json`
   shows the head live again (a new placement whose `wake` field names `resume` or `fresh`), and the keeper decision
   for its record is `Start`.
4. Write the report: times, argvs, the placement before and after, the keeper decision line.

## Verify

The report shows the head woken by the watcher within one interval after its `wakeAt`, with no person acting after
the sleep command.

## Rollback

Nothing to revert; a failed check reopens phase 3 with the report as evidence.

## Result

Done 2026-11-30: slept 13:37:30Z, `wakeAt` 13:39:28Z, live again 13:40:39Z by the watcher with nobody acting
(`reports/live-wake-check.md`). Step 1's `fgos watcher status` does not exist; the timer was read from the journal.
