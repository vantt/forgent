# Phase 8: Integration and closing gate

Serves acceptance criterion 17 and records criteria 13, 15 and 16 as follow-ups.

## Inputs

- `plan.md` (all criteria); every phase report in `reports/`; `core/instructions/ready-plan-runs-unattended.md`.
- `domains/coding/AGENTS.md` (land-ready close step).

## Files this phase may write

`plans/261213-0816-fast-lane-and-unblocking/reports/**` (and, through `fgos land --paths`, the phase table and status
of `plan.md`).

## Steps

1. Create the integration worktree from the trunk tip (`fgos worktree create <path> --branch fast-lane-and-unblocking/p08`);
   every phase is already on the trunk, so the tree is the combined change.
2. Run the land-ready close step of `domains/coding/AGENTS.md` (expect no diff; a diff is a missed regeneration and
   goes back to its phase).
3. Closing gate: `fgos release check --worktree <path>` against the branch point; compare red with the trunk at the
   branch point; red that also fails there goes to a trunk-red owner (`fgos supervisor raise --kind coordination-help
   --ref plan:261213-0816-fast-lane-and-unblocking --reason "trunk red: <check>"`).
4. Check each `[core]` criterion against its proof and write the closing report (`fgos convention path --kind report`)
   with a table criterion, proof, result.
5. Name the follow-ups in the closing report under `## Named debt` and ask the secretary for one backlog row each:
   criterion 13 (live seat run of the chain), criterion 15 (live fast-lane trial: time, sessions, commits, wakes) and
   criterion 16 (24-hour wake measure). Add the rows to `keepOpen` before `done`.
6. Set the plan `done` with `fgos land --paths` once every merge-provable `[core]` criterion has evidence on main.

## Verify

`fgos release check --worktree <path>` shows no new red against the branch point; `node scripts/plan-contract-check.mjs
--plan plans/261213-0816-fast-lane-and-unblocking` passes.

## Rollback

Nothing to undo in this phase; a phase found broken is reverted by its own land commit.
