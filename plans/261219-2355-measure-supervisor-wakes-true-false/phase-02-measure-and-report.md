# Phase 2: Correct the measure of the 24-hour window, open follow-ups

The supervisor already measured the window and landed `reports/wake-measure.md`. This phase corrects that report and
opens the follow-up rows. It does not measure a new window.

## Inputs

- `plan.md` of this plan ("State on 2026-12-23", criteria 5-7) and `reports/wake-measure.md`.
- `core/watcher/README.md`: "`session-no-result`" (its true and false wake) and "Measuring wakes" (the door). Follow
  the door and do not redesign it.
- `packages/supervision/rust/src/wake.rs`: `wake`, `admit_ready`, `close_finished`, `stop_stuck`, the writers of
  `fgos.supervisor.wake`.
- Rows p-kaukxf2xwf and p-ib5ar6pqxj (`fgos backlog show <id>`): their Done when.

## Files it may write

`plans/261219-2355-measure-supervisor-wakes-true-false/reports/` only. Verdicts go to the local Observe store through
`fgos metrics record`, and follow-up rows go through `fgos backlog add`.

## Steps

Steps 1-5 run in the supervisor's session on fg-server, because only the supervisor may `metrics record` and
`metrics query` (plan.md, Host steps). The lead asks for them once with the `coordination-help` raise named in plan.md,
and runs steps 6 and 7. `<window>` is `--since 2026-12-22T03:25:48Z --until 2026-12-23T03:25:48Z`.

1. **Count per trigger and outcome.** Run `fgos metrics query --kind fgos.supervisor.wake
   --by fgos.supervisor.trigger --by fgos.supervisor.outcome --agg count <window>` (retry an answer of `busy`) and put
   the whole table in the report.
2. **Separate wakes from the rest.** List the records (`fgos metrics query --kind fgos.supervisor.wake <window>`). These
   are not wakes: outcome `admitted`, `stopped-finished`, `stop-failed` or `stopped-stuck`; and outcome
   `nothing-admissible` with a subject that starts `plan:` and a non-empty `fgos.supervisor.error` (a hold or a refused
   admission). Every other record is a wake. Check the rule on a few records of each group before using it, and
   write any exception in the report. Report both counts, and among the wakes how many have the outcome `started` (a
   supervisor session was opened) and how many `already-live`.
3. **Match live verdicts again.** Match each wake to the live verdict with the same trigger and subject whose `wakeAt` is
   the latest one not after the wake, with no 30-minute limit. Report how many wakes gained a verdict, and how many live
   verdicts still match no wake: one wake can cover several queued events, and those verdicts are event judgements.
   Give their true and false counts too, on their own line.
4. **Judge and correct.** Judge the `session-no-result` wakes that still have no verdict by the README definition, from
   `fgos.run.settled` and plan and phase facts. A wake that no record can settle stays `unjudged`, never guessed. For
   each wake whose verdict changes from the fill-in `unjudged`, write a new record with the same subject, trigger and
   `wakeAt`, and a reason that starts "corrects the fill-in verdict". Send them in one `fgos metrics record --json -`
   call. The records that are not wakes keep their fill-in record and are left out of the verdict table.
5. **Rewrite the report.** `reports/wake-measure.md` holds the machine, the window, the release digest, the table of
   step 1, the split of step 2, and per trigger the true, false and unjudged counts over wakes, with one reason line per
   false or unjudged wake (group equal reasons with their count). Replace the claims the correction disproves; do not
   keep them beside the new ones. Reconcile the totals with
   `fgos metrics query --kind fgos.coordination.wake-judged --by fgos.supervisor.trigger --by fgos.coordination.verdict
   --agg count --since 2026-12-22T03:25:48Z`: name how many records are live verdicts, fill-ins, corrections and
   verdicts written after the window for later wakes.
6. **Follow-ups.** For p-kaukxf2xwf (all triggers), and separately for `lead-turn-ended` and `session-idle`
   (p-ib5ar6pqxj), at least one false wake opens a row with `fgos backlog add --input -`: the title names the trigger
   and the count, `why` holds the reasons, and `doneWhen` asks for the cause fixed and a re-measure through the door.
   Link it with `fgos backlog link <new id> --discovered-from <child row>`. The first report has 2 false
   `lead-turn-ended` wakes and no `session-idle` wake, so expect one row and one "no row needed". Two causes already
   have a row, so cite them in `why` and do not ask for them again: p-7ow6cecyge (wrong `needs-judgement` raises) and
   p-r3th6yhciw (watcher ticks that fail on the claim lock). If wakes are still unjudged after step 4, name the
   missing evidence in the p-kaukxf2xwf row.
7. **Close.** Write the row ids, or "no row needed", in the report, and carry the numbers into the closing report.

## Verify

- The reconciliation of step 5 adds up, with no unexplained difference.
- `fgos backlog show <new id>` shows each follow-up row with its `discoveredFrom` link.
- `fgos coding plan check plans/261219-2355-measure-supervisor-wakes-true-false` passes.

## Rollback

Restore the first report from commit 25b799dec3. Records are append-only and never deleted by hand: a wrong verdict is
corrected by a later record that says so. A wrongly opened row is closed `wontfix` through the work-item door, with the
reason.
