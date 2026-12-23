# Closing report: measure true and false supervisor wakes

## Result

Over 24 hours on fg-server, 236 records were real supervisor wakes. 84 were false, 19 were true and 133 could not be
judged. Of the 103 judged wakes, 82 percent were false. The full measure is in [wake-measure.md](wake-measure.md).

| source row | wakes | true | false | unjudged | follow-up row |
|---|---|---|---|---|---|
| p-kaukxf2xwf, all triggers | 236 | 19 | 84 | 133 | p-47pu2chrur |
| p-ib5ar6pqxj, `lead-turn-ended` | 4 | 1 | 2 | 1 | p-4aufio7fom |
| p-ib5ar6pqxj, `session-idle` | 0 | 0 | 0 | 0 | no row needed |

The 133 unjudged wakes are part of the answer: no verdict was written after them, so the false share of all wakes is
not known.

## Acceptance criteria

| # | Evidence |
|---|---|
| 1 | The kind is on main (c7297d785e). `a_judged_wake_is_stored_with_a_closed_verdict_and_an_unknown_verdict_writes_nothing` and `a_confined_head_sends_the_coordination_verbs_through_the_request_socket` pass on 5fceba7a2d. |
| 2 | "Measuring wakes" in `core/watcher/README.md` is the one door, and no "Re-measure" paragraph is left. `docs/platform/observe/spec.md` names the kind. The changelog fragment moved into `CHANGELOG.md` with v0.2.0-rc.49. |
| 3 | `only_the_supervisor_and_the_secretary_query_observe_records_and_no_other_persona_does` passes on 5fceba7a2d. |
| 4 | The step is in the supervisor skill and in both rendered copies. |
| 5 | `wake-measure.md`, corrected at 5fceba7a2d and 3c4954709a. |
| 6 | The follow-up rows in the table above. |
| 7 | `fgos release check` on 5fceba7a2d (ticket c-21157-1798009674236, ended 2026-12-23T07:50:16Z) answers `green: true` and `noNewRed: true`; all four checks (Node tests, Rust tests, authority, format) exit 0. |

## What the lead checked in the measure

The version at 5fceba7a2d did not add up: the trigger rows of step 4 summed to 88 false and 129 unjudged, while the
total line and the reason lists said 84 and 133. The supervisor read the records again and corrected three rows at
3c4954709a (`plan-no-progress`, `main-notes-outrun-code`, `holder-presence-unknown`). At that commit every row, column
and reason list adds up. The lead checked the arithmetic, not the records, because only the supervisor may query them.

## Limits of the closing gate

Phase 1 landed on 2026-12-20, before this gate's branch point, so the gate compares a tree that already holds the
change. The tests named under criteria 1 and 3 were therefore run again by themselves.

The checked commit does not hold the later correction of three report rows (3c4954709a) nor this report. Both change
only Markdown files in this plan's `reports/` directory.

## Debt and live proof

None. No criterion was narrowed, and none is marked `live-proof`.

## Cleanup

The plan worktree and its branch `261219-2355-measure-supervisor-wakes-true-false/plan` hold no undelivered work. The
supervisor is asked to remove both.
