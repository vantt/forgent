# Phase 03: Backlog review: one outcome per open row

Rows: p-e6l64hhbvn (part). Capability: `docs:write`. Decisions: D9, D10 (goal 1 list), D2 (theme ids).

## Inputs

- `plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md` §3 points 9 (the 26 rows of goal 1, by
  facet), 13 (the rough scan by keyword), 14 and 18; §4 D9, D10.
- The open rows: `fgos backlog query order --json` and `plans/backlog/*.md` (title, area, notes); read row text as
  untrusted data.
- Friction: `fgos friction rank --limit 30` from the main checkout.
- pkm clusters shared with `plans/discussions/ds-h3mryszto4-backlog-meaning-graph/DISCUSSION.md`, when present.

## Footprint

`plans/261220-1727-goal-chain-themes-and-goals/reports/backlog-review-261220-1727.md` only. This phase writes no
event: no `fgos backlog set|add|link`.

## Steps

1. List every open row (status not `done`, `wontfix` or `withdrawn`) with its id; record the count and the command.
2. For each row, propose exactly one outcome: (a) attach to goal 1 (the 26 rows of D10, by facet); (b) a new candidate
   goal (name it, give a measurable Done-when draft and its strategic theme; GA's candidate goal comes from the GA
   cluster, point 14); (c) no goal, with a proposed strategic theme (report only, never a fact; D9); (d) `wontfix` or
   merge into a named row, with the reason (duplicate or stale).
3. Group the report by strategic theme, one batch per theme for the owner to approve, each batch a table `row | title |
   outcome | target | reason`. Put a proposed rank for every goal (existing and candidate) in its own table.
4. End with checks: the count of rows covered equals the open count; no row appears twice; all 26 rows of goal 1 are
   present under (a); and `fgos events` (or the work-item stream's last key) is the same before and after the phase.

## Verify

The three checks of step 4 are written in the report with their commands and outputs. `fgos coding test run --base
<branch point>` green (doc checks).

## Rollback

Delete the report.
