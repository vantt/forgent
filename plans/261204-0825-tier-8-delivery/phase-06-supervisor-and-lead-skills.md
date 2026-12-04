# Phase 6: A freed lane opens the next planner; the lead skill is current

Parked: lane-pool-full, every code:implement unit refused start on 2026-12-04 (event e70b360f6a22eccc); lifts: supervisor

Capability: `code:implement`. Wave 1. Rows: `p-x27xexadzk` (option A sends it to this tier), `p-xdgjxoqluw` (F1 and
G7).

## Inputs

- `plan.md` Outcome 6, criteria 7-8; the rows (Done when).
- `plans/standing-orders.md` (newest order first; item 6 of the 2026-11-30 evening order and the 12-01 "at most two
  plans in total" tightening).
- The keeper already wakes the supervisor on `plan-done` and `lane-freed` (no new keeper mechanism here).
- `core/skills/fgos-supervisor/SKILL.md` (wake handling); the planner start verb the supervisor already holds (its row
  of `GRANTS` in `src/session-host/head-grants.mjs`; read only).
- `core/skills/fgos-lead/SKILL.md` near 93 ("rebase onto the trunk tip").
- G7 of `plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md`: enabling the watcher must not wake the
  supervisor (`doctor --fix` path).

## Files it may write

`core/skills/fgos-supervisor/SKILL.md`, `core/skills/fgos-lead/SKILL.md`, and its report.

## Steps

1. In the supervisor skill, on a `plan-done` or `lane-freed` wake: read the newest standing order, find the next
   unplanned step, and start its planner with the existing verb when fewer than two plans run; say what it does when
   no step is unplanned. Name the exact argv.
2. Replace the lead skill's rebase line with the current land behaviour.
3. Check G7 by reading the `doctor --fix` watcher path; record its state. A code fix there is host-surface (T9): open a
   row through the secretary rather than editing it here.
4. Generated projections are rewritten by the land door; do not edit them.

## Verify

`npm test` render checks for skills (`node --test test/skills/`). Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
