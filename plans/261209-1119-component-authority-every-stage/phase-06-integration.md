# Phase 7: Integration and close

## Inputs

- `plan.md` acceptance criteria 1-10; the phase reports under `reports/`.

## Files it may write

`plans/261209-1119-component-authority-every-stage/**` (closing report, phase status rows).

## Steps

1. Merge the phase branches 1-5 in wave order onto one integration worktree.
2. Run the full gate: `fgos release check --worktree <path>` (lead). It runs `npm test`, `cargo test --workspace` and
   `fgos authority check --all --record`.
3. Compare the `authority check --all --json` counts with the base measure; a rise fails the phase.
4. Walk criteria 1-10 and record each command's result in `reports/closing-report.md`.
5. Any criterion-10 file goes under `## Named debt` with its backlog row, and that row into `keepOpen`.
6. The land closes the source rows the plan finished; rows named under Named debt stay open through `keepOpen`.

## Verify

`fgos release check --worktree <path>` exits 0 and the closing report lists every criterion with its evidence.

## Rollback

Do not land the integration branch; the phase branches stay as they are.
