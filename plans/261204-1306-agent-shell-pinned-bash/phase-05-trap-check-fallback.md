# Phase 5: Trap-check fallback for a CLI that cannot pin

Capability: `code:implement`. Wave 3, after phases 1 and 3. Criterion 6 (and 7 for pi). Decision D1 (fallback only).

If phase 1 marks every one of codex, agy and omp pinnable through a project file, and pi is left as debt, the lead
sets this phase `withdrawn` with that finding as the reason.

## Inputs

- Phase 1's per-CLI table (which CLIs are `cannot pin`); phase 3's report (how their hook rows look now).
- `src/git/main-checkout-delete-guard.mjs` (the tokenizer: and-lists, heredocs, `-c` operands, substitutions) and
  `test/git/main-checkout-delete-guard.test.mjs`; the prefilter contract
  `packages/distribution/contracts/delete-guard-prefilter.v1.json` (the hook only calls the guard when the command
  matches a keyword).
- Rule RUL104: the guard grows by one small table, no second parser.

## Files it may write

The guard, its test, the prefilter contract, `reports/phase-05-fallback.md`.

## Steps

1. Add a trap table to the guard, active only when the hook says the calling CLI is one of the `cannot pin` CLIs and
   that CLI's shell is zsh: refuse an unquoted `$VAR` used as a `for ... in` list, and an unquoted glob argument, each
   with a one-line fix hint (array, `while read`, quote it).
2. If the prefilter keyword list would skip such commands, extend it in the contract (the Rust table reads it).
3. Tests: the word-split case refused for that CLI, passed for every pinned CLI, and the quoted form passed.

## Verify

`node scripts/run-tests.mjs test/git/main-checkout-delete-guard.test.mjs` and `cargo test -p fgos-distribution`
pass.

## Rollback

Revert the phase's commit.
