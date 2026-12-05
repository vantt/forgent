# Phase 12: Integrate, gate, close the rows

Capability: `code:test`. Depends on phases 1-11.

## Inputs

The plan's `plan.md` (rows table, criteria), `reports/phase-06-tests.md`, `reports/phase-11-measurements.md`, the owner's
answers to the plan's three questions.

## Files

`reports/**`, `changelog.d/**`, the row files named in the plan's frontmatter under `plans/backlog/`.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`.
   Red: fix through the owning phase, never by weakening a test.
2. One `changelog.d/` fragment for the user-visible changes (capacity floors, and on the owner's answers the memory cap,
   the land cargo-test gate and the run retention).
3. Rows: the phase rows `done` with their commit; p-2jadgugfkp and p-uagjwlfowo closed with the plan's evidence; the
   phase-11 rows closed or kept open per the report; an owner-gated row whose answer was B or C, or no answer, kept open
   with that recorded.
4. Tell the supervisor that phase 1 of draft plan `261117-0831` is done by this plan (p-wwegrs5c6e).
5. Closing report in `reports/`: per row status and evidence; the additions for the owner (build once and download,
   a wait record, moving the CLI's verbs off `bin/fgos.mjs`), each with problem, evidence and benefit; named debt for
   any debt-ok criterion not met.

## Verify

The release check is green; every row in `source` shows its new status on main.

## Rollback

Revert the integration merge; row edits revert with their commit.
