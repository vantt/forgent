# Phase 2: Measure one 24-hour window, report, open follow-ups

## Inputs

- `plan.md` of this plan (Outcome items 3-5, criteria 5-6) and the "Measuring wakes" section of
  `core/watcher/README.md`, which phase 1 wrote. It is the door; follow it and do not redesign it.
- Rows p-kaukxf2xwf and p-ib5ar6pqxj (`fgos backlog show <id>`): their Done when.
- The window, machine and release digest in step 2. `.fgos/installation/activation.json` names the release active now,
  which may be newer than the one measured.

## Files it may write

`plans/261219-2355-measure-supervisor-wakes-true-false/reports/` only. The records go to the local Observe store
through `fgos metrics record`, and the follow-up rows go through `fgos backlog add`. Neither is a file this phase
writes.

## Steps

The verdicts of `lead-turn-ended` and `session-idle` are written live by the supervisor as it handles each event
(phase 1, step 7). This phase counts them over the closed window, fills in what records can still judge, and
reports. Steps 3-6 run in the supervisor's session, because only the supervisor may `metrics record` and
`metrics query` (plan.md, Host steps; q-2uhe2ybncd answered A). The lead asks for them once with the
`coordination-help` raise named in plan.md and runs steps 1, 2, 7 and 8.

1. **The window has closed.** The park is over: the supervisor set this phase `ready` on 2026-12-23 (row
   p-br2dm27rgg), after it counted 1337 watcher ticks in the window on fg-server. Do not park again for the release.
2. **Window.** Use `--since 2026-12-22T03:25:48Z --until 2026-12-23T03:25:48Z` on fg-server (`fg-server-sqs7es`). It
   starts at the first watcher tick recorded there, not at the activation: the release was activated on
   2026-12-21T14:01:57Z, and no tick exists before that first one. The release is digest
   `sha256:eb6435b106e86ae3fe3fcfc96d25566fdd4afe70bfde063ddef12fdc863a3d2b`, which carries phase 1. Confirm with the
   supervisor's release reports that no other release was activated before the window closed; a release run was started
   at about 03:25Z on 2026-12-23. If one was, name both digests. Write the window, the machine
   (`fgos identity machine`) and the digest at the top of `reports/wake-measure.md`.
3. **Right machine.** Run `fgos metrics query --kind fgos.watcher.tick --by fgos.watcher.outcome --agg count
   --since <start> --until <end>`. No rows means this machine ran no watcher in the window. In that case, park the
   phase again (`lifts: supervisor`, naming the machine that holds the ticks), and stop.
4. **Count.** Run the door's count query on `fgos.supervisor.wake` for the window (retry an answer of `busy`) and copy the table into the
   report. Then run the read-back query on `fgos.coordination.wake-judged` for the same window: these are the live
   verdicts.
5. **Fill in.** List the window's wake records (`fgos metrics query --kind fgos.supervisor.wake --since <start>
   --until <end>`) and match each to a live verdict by trigger, subject and instant (`wakeAt`). For a wake with no
   live verdict, judge it from recorded evidence only, which in practice means `session-no-result` from
   `fgos.run.settled` and plan and phase facts. Otherwise mark it `unjudged`, with the reason "not judged when
   handled". Write these verdicts in one `fgos metrics record --json -` call.
6. **Read back.** Run the read-back query again and check that its numbers equal the report's verdict table. If they
   differ, find out why and fix the report or the records before going on.
7. **Follow-ups.** For p-kaukxf2xwf (all triggers), and separately for `lead-turn-ended` and `session-idle`
   (p-ib5ar6pqxj), at least one false wake opens a row with `fgos backlog add --input -`. Its title names the trigger
   and the count, `why` holds the reasons, and `doneWhen` asks for the cause fixed and a re-measure through the
   door. Link it with `fgos backlog link <new id> --discovered-from <child row>`. With no false wake, write "no row
   needed" in the report. A high unjudged share is a finding too: name the missing evidence in a row the same way.
8. **Report.** Finish `reports/wake-measure.md` with the counts, the verdict table per trigger (live and filled-in
   apart), the unjudged count and its reasons, and the follow-up row ids. The lead carries it into the closing report.

## Verify

- The read-back query equals the report's verdict table (step 6).
- `fgos backlog show <new id>` shows each follow-up row with its `discovered-from` link, or the report says none is
  needed.
- `fgos coding plan check plans/261219-2355-measure-supervisor-wakes-true-false` passes.

## Rollback

The phase writes only its report and append-only records. A wrong verdict is corrected by recording the same subject
again with a reason that names the correction, and the report then cites the later record. Records are never
deleted by hand. A wrongly opened row is closed `wontfix` through the work-item door, with the reason.
