# Phase 8: Integrate and gate

Capability: `code:test`. Wave 6, after phases 1-7. Acceptance criterion 11.

## Inputs

- The seven phase branches and their reports under `plans/261201-2353-verification-eval-engine/reports/`.
- `plan.md` acceptance criteria 1-11.

## Files it may write

`plans/261201-2353-verification-eval-engine/reports/**`.

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>` (full gate: `npm test` and `cargo test --workspace`).
3. Run `node .gitnexus/run.cjs detect-changes --scope compare --base-ref main --repo .` and record the affected processes; `partial` or `truncated` is rerun, never read as clean.
4. Walk criteria 1-11 and record the command run and its result for each. For every retired test, name the test that now owns its behaviour. A `debt-ok` criterion not met becomes named debt in the closing report, and the lead asks the secretary to open its backlog row.

## Verify

The gate passes on the integrated tree and the report lists every criterion with its evidence.

## Rollback

Nothing to undo: this phase writes only its report.
