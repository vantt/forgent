# Plan time split: where the wall time of the last five done plans went

Row p-mqxnwwhnf4, phase 5 (read only). Same five plans as
`plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/phase-11-measurements.md`. Records read on the
main checkout on host `fg-server` on 2026-12-07; nothing there was modified.

## Result

| Plan | Span (h) | Unit runs (h) | Land + release ticket time (h) | Owner wait (h) | Rest (h) | Rest as share of span |
|---|---|---|---|---|---|---|
| 261205-2203-planner-binds-to-backlog-row | 10.2 | 0.4 | not recorded here | 9.04 | 0.76 | 7% |
| 261205-0611-stabilize-land-door-gate-and-reads | 22.3 | 2.1 | not recorded here | 3.84 | 16.36 | 73% |
| 261204-1306-agent-shell-pinned-bash | 32.4 | 3.3 | not recorded here | 5.81 | 23.29 | 72% |
| 261204-2320-stabilize-land-heads-units | 19.7 | 2.8 | not recorded here | 0.00 | 16.90 | 86% |
| 261204-1134-tiers-0-8-late-rows | 26.1 | 6.8 | not recorded here | 0.05 | 19.25 | 74% |
| Total | 110.7 | 15.4 | not recorded here | 18.74 | 76.56 | 69% |

Rest = span - unit runs - owner wait. Because land and release ticket time could not be read, it is not a separate
sum: it sits inside "Rest" and is zero-or-more of it. Only the third column's gap is why Rest is so large.

## Where each number comes from

- **Span**: first to last commit of the plan's `plan.md` (`git log`), same definition as phase 11.
- **Unit runs**: copied from the phase-11 table (the lead's count). I could not re-derive them: the main checkout on
  this host (`fg-server`) holds 213 `unit-run-*` directories, none dated 2026-11-29 to 2026-12-06 (newest before
  today is 2026-11-28 03:09 UTC; two from 2026-12-07 belong to other work). The five plans ran elsewhere, most likely
  `fg-server2` (memory note: lands go through fg-server2); phase 11 took them from that machine's store.
- **Owner wait**: event-store export (`fgos events export`, written to scratch) of `questions.asked` and
  `questions.answered`; wait = answeredAt - askedAt, clipped to the plan's span, a question counted for a plan only
  when its text names the plan id (or its `YYMMDD-HHMM` prefix, which the asker role also carries). Details:
  - 2203: q-e646y2kpcx (planner bind-to-row), 12-05 15:07Z to 12-06 00:12Z, 9.04 h. The same question also names
    0611; counted once, for 2203.
  - 0611: q-4u4ew5k73z and q-vzneisaq66 (same hours, 12-04 23:17Z to 12-05 02:52Z, 3.58 h as one interval),
    q-t7z2kp3z5b 0.01 h, q-zcv6rdywvm 0.25 h. Three more questions (q-xmspvxvbb4, q-k4boheiwww, q-u7artrh6px)
    were never answered in the store: their wait is unknown, not zero.
  - 1306: q-ruodv4vq3q (5.81 h) overlapping q-t63b4m43wy (2.52 h): 5.81 h union. q-3xdbtt3qv4 (release and rollback
    failed) names 1306, 2320 and 1134, is open, and is not counted.
  - 2320: q-65dh26obul answered 0.82 h but after the span ended (clipped to 0).
  - 1134: q-bazhsottln 0.02 h, q-jtbidjexpx 0.03 h; q-kvn3wc5dbv and q-hmffpruio3 never answered.
  - Total 18.74 h = 17% of 110.7 h. This is a floor: a question that does not name its plan is not attributed
    (all questions asked inside the spans, any plan, add up to 3 to 81 raw hours per plan but overlap each other
    across parallel plans and cannot be assigned).
- **Land and release ticket time**: not available. `.fgos/runtime/head-tickets/` on this host holds 135 tickets for
  six heads, all dated 2026-11-27 15:03Z to 2026-11-28 17:43Z, none from 2026-12-04 to 2026-12-06. Phase 11's note of
  the 2026-12-06 02:19 land refusals names ticket files on the other host. `.fgos/runtime/land/*.log` here ends
  2026-11-27, and `.fgos/runtime/release/` keeps only a lock. The event store has no land or release event; its
  supervision events for 2026-12-04 to 2026-12-06 (e.g. 579 `session-no-result`, 353 `lane-freed`, 169
  `coordination-help`) are not tied to a plan and carry no duration.

## Largest non-unit cause

- Per plan, the only non-unit cause the records can put a number on is owner wait. It is the largest measured
  non-unit part for 2203 (9.04 of 10.2 h, 89% of the span), and for 0611 (3.84 h) and 1306 (5.81 h). For 2320 and
  1134 it is near zero, so no measured non-unit cause is named there.
- Overall: owner wait, 18.74 h, is 20% of the 95.3 h outside unit runs.
- It is not the largest block of time. "Rest" is 76.56 h (80% of non-unit time) and the records on this host cannot
  split it into lead turns, supervisor turns, land and release waits or idle time. So the honest statement: the
  largest measured cause is owner wait; the largest unmeasured block is land, release and lead and supervisor turns
  together.

## Unexplained share

69% of the span (76.56 of 110.7 h), per plan 7% (2203, whose own span the owner wait nearly fills), 73%, 72%, 86%,
74%. That is over the 30% line for four of five plans and for the total, so a record is named (D1: asked for only
now):

1. Primary: the land and release tickets of 2026-12-04 to 2026-12-06 under `.fgos/runtime/head-tickets/` on the host
   that ran these plans (`startedAt`, `endedAt`, `verb`, `exit`, plus refusal codes). They give the "Land + release
   ticket time" column directly. The plan-named unit summaries on that host are the same record phase 11 used.
2. If those tickets leave more than 30% unexplained: per-turn start and end stamps of lead and supervisor sessions.
   Phase 11 already found no store keeps them; one stamped pair per lead turn and per land wait would split the
   rest. Only this item is a new record, and it goes through the secretary if the owner wants it.

## Gaps stated plainly

- Unit hours and span are phase 11's numbers, not re-measured here.
- Land and release time: zero records readable on this host for these plans; no number is given or estimated.
- Owner wait is a floor (plan-named questions only; never-answered questions have no end time).
- Overlap: a question's wait can run in parallel with unit runs or land waits, so Rest is an upper bound on what
  non-unit, non-owner work took.

Status: DONE_WITH_CONCERNS
Summary: Of 110.7 h across the five plans, units are 15.4 h (14%), attributable owner wait is at least 18.7 h (17%),
and 76.6 h (69%) stays unexplained because no land or release ticket from 2026-12-04 to 2026-12-06 exists on this
host. Owner wait is the largest measured non-unit cause (89% of plan 2203's span, 17% to 18% of 0611 and 1306).
Concerns: the five plans' tickets and unit records are on another host (likely fg-server2); the report needs its
`.fgos/runtime/head-tickets/` to fill the land and release column. Unit hours are copied from phase 11.
