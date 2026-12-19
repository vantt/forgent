# Phase 2: Measure one 24-hour window, report, open follow-ups

## Inputs

- `plan.md` of this plan (Outcome items 3-4, criteria 4-5) and the "Measuring wakes" section of
  `core/watcher/README.md`, which phase 1 wrote. It is the door; follow it and do not redesign it.
- Rows p-kaukxf2xwf and p-ib5ar6pqxj (`fgos backlog show <id>`): their Done when.
- `.fgos/installation/activation.json` on the measuring machine: `artifactDigest` and `releaseVersion`.

## Files it may write

`plans/261219-2355-measure-supervisor-wakes-true-false/reports/` only. The records go to the local Observe store
through `fgos metrics record`, and the follow-up rows go through `fgos backlog add`. Neither is a file this phase
writes.

## Steps

Steps 1-6 run in the supervisor's session, because only the supervisor may `metrics record` (plan.md, Host
steps) and the read grant of q-2uhe2ybncd (answered A) is that persona's alone; the lead asks for them once and runs steps 7 and 8. Each verdict record carries the same subject as its
wake record and that record's `ts` as `fgos.coordination.wakeAt`.

1. **Right machine.** Run `fgos metrics query --kind fgos.watcher.tick --by fgos.watcher.outcome --agg count --since -48h`.
   No rows means this machine runs no watcher. In that case, park the phase
   (`Parked: the watcher's wakes are recorded on another machine; lifts: supervisor`, under the H1) and raise
   `fgos supervisor raise --kind coordination-help --ref plan:261219-2355-measure-supervisor-wakes-true-false --reason "wake measure needs the machine whose watcher runs"`.
2. **Right release.** The activated release must carry phase 1. Send one dry wake-judged record with verdict
   `unjudged`, subject `event:measure-probe` and reason `probe`. If the door reports it refused as undeclared, park
   the phase with `lifts: supervisor` (activate a release carrying phase 1). Otherwise go on. The probe record is
   excluded from every count by its subject.
3. **Window.** Pick the newest 24-hour window that lies wholly after the activation instant of the current release.
   Read that instant from the activation record or `fgos release` history. If 24 hours have not yet passed since
   activation, park the phase with `lifts: supervisor` until they have. Write the window, the machine
   (`fgos identity machine`) and the release digest into `reports/wake-measure.md`.
4. **Count.** Run the door's count query for the window and copy the table into the report.
5. **Judge.** For every `fgos.supervisor.wake` record of the window, list each record's subject with
   `fgos metrics query --kind fgos.supervisor.wake --since <start> --until <end>`. Judge each one true, false or
   unjudged by the door's definition, from recorded evidence only. Write one reason line per false or unjudged wake.
6. **Record.** Write every verdict in one `fgos metrics record --json -` call, as the door shows. Then run the
   read-back query and check that its numbers equal the report's. If they differ, find out why and fix the report
   or the records before going on.
7. **Follow-ups.** For p-kaukxf2xwf (all triggers), and separately for `lead-turn-ended` and `session-idle`
   (p-ib5ar6pqxj), at least one false wake opens a row with `fgos backlog add --input -`. Its title names the trigger
   and the count, `why` holds the reasons, and `doneWhen` asks for the cause fixed and a re-measure through the
   door. Link it with `fgos backlog link <new id> --discovered-from <child row>`. With no false wake, write "no row
   needed" in the report.
8. **Report.** Finish `reports/wake-measure.md` with the counts, the verdict table per trigger, the unjudged count
   and what evidence was missing, and the follow-up row ids. The lead carries it into the closing report.

## Verify

- The read-back query equals the report's verdict table (step 6).
- `fgos backlog show <new id>` shows each follow-up row with its `discovered-from` link, or the report says none is
  needed.
- `fgos coding plan check plans/261219-2355-measure-supervisor-wakes-true-false` passes.

## Rollback

The phase writes only its report and append-only records. A wrong verdict is corrected by recording the same subject
again with a reason that names the correction, and the report then cites the later record. Records are never
deleted by hand. A wrongly opened row is closed `wontfix` through the work-item door, with the reason.
