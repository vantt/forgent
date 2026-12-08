# Phase 9: backlog reconciliation green

Row: p-xwlnza4fsz.

## Inputs

- `scripts/check-backlog-reconciliation.mjs` (the rule; read only) and its output at `base`: 226 problems, 211
  `proposed under plans/backlog but has no section in RECONCILIATION.md`, 15 `reconciled in RECONCILIATION.md but
  item <id> has status "done" (expected "proposed")`.
- `docs/history/backlog-execution-reconciliation/RECONCILIATION.md` and the rows under `plans/backlog/` (read only).
- Owner answer q-tvhmli3fns: keep the rule "every proposed item is reconciled"; do not weaken it.

## Footprint

`docs/history/backlog-execution-reconciliation/RECONCILIATION.md`.

## Steps

1. Read the check script to learn exactly what a reconciled section must hold.
2. For the 15 rows no longer proposed: update or remove their section per what the rule expects for a closed row.
3. For each proposed row with no section: add the section the rule asks for, from the row's own file (title,
   why, done-when, related plan). Do this by reading each row, not by generating placeholder text; a row whose
   reconciliation needs a judgment the row cannot give gets a section that says so plainly.
4. Rows change while this runs: re-run the check right before the phase's last commit and reconcile new rows too.

## Verify

`node scripts/check-backlog-reconciliation.mjs` exits 0.

## Rollback

Revert the phase's commits.
