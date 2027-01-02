# Advice on step 3: readers without fgOS

2026-12-31. Adviser: a Fable agent, one round, read-only, asked by the owner. Summary by the shaper, who rechecked the points marked "rechecked".

## Adviser's position

Amend step 3: a view branch holds the live copy, and main keeps a dated, write-only snapshot of `plans/backlog.md` and the status lines, published by the keeper a few times a day.

- Since 2026-12-17, 561 commits on main touched the backlog files, all by one git author (rechecked). The adviser found no foreign writer in history.
- The promise that an agent without fgOS still works through markdown is real: D24 and D27 of ds-3in4yb5thk.
- The GitHub page shows main and branches, not the event refs that hold the record.
- Publishing to main without writing into the main checkout first needs a new operation of the git door that lands a ready tree. Its parts exist (`packages/git/rust/src/land.rs`: candidate push, journaled catch-up). Inferred, not built.
- Row text in the store or in files does not depend on this choice.

## Shaper's disposition

| Point | Disposition |
|---|---|
| Keep a dated, write-only snapshot on main | accepted |
| "No trace of AgentKit in the repo" | rejected: `.agentkit/config.yaml` is tracked, and its installed skills read and write `status:` of `plan.md` (`ak-cook/references/plan-state-files-first.md`, `ak-project-management/references/progress-tracking.md`). No `plan.md` here carries its status words, so no sign that it wrote one |
| Also keep a view branch as the live copy | not taken in the recommendation: a second mechanism for a reader nobody has named; it can be added later |
| Leave row files out of the snapshot | rejected: a reader without fgOS would see titles and no text. They cost nothing extra in the same commit |
| Above about 5 s of hold, choose the branch alone | rejected: measured below; a few holds a day stay far under today's total |

## Measured by the shaper

Merge-slot hold of landed lands since 2026-12-28, from `fgos.land.slot_held` in the main checkout's observe records on fg-server:

| Kind | n | p50 | p90 | max |
|---|---|---|---|---|
| Files only (sync, commit, push; no rendering) | 21 | 5.9 s | 11.4 s | 15.2 s |
| Branch | 25 | 9.9 s | 25.5 s | 38.8 s |

Six snapshots a day at the files-only median is about 36 s a day on one machine, against about 600 s of checkpoint holds on 2026-12-30.
