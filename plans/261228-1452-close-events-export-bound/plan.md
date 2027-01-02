---
contract: plan-v1
title: "Close the row: events export needs a bound"
lane: fast
status: done
blockedBy: []
source:
  - p-v7kgptar2o
footprint:
  - plans/261228-1452-close-events-export-bound/**
created: 2026-12-28
---

# Close the row: events export needs a bound

## Outcome

The row's work is on main; this plan records the evidence and closes it. It changes no code.

## Acceptance criteria

1. [core] `fgos events export` with neither `--stream` nor `--since` is refused, names both flags and creates no
   directory (`p-v7kgptar2o`). Evidence: `e801d8343c`; test
   `wiring::events::tests::an_export_without_a_bound_is_refused_with_the_bounded_forms`, run and passing on
   2026-12-28.
2. [core] Help names the two bounding flags. `fgos events export --help` names `--stream` and `--since` in its
   description and example; it lists only `--out` as a parameter line. The owner accepted this on 2026-12-28 and asked
   for the parameter list as its own row, `p-54h4x7m6pv`.

## Non-goals

The help printer is not changed here.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record the evidence and close the row](plan.md) | - | `plans/261228-1452-close-events-export-bound/**` | 1 | done |

## Owner questions

None.

## Risks and rollback

No code changes. Rollback: revert the commit that records the plan.
