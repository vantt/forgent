# Phase 2: The tested digest travels from verify to the receipt

Capability: `code:implement`. Wave 1. The lead lifts it, with a land that sets the row to `ready`, once tier-5 phase 2
has landed. Row: `p-xtwobjzl2i`.

## Inputs

- `plan.md` Outcome 2, criterion 2; the row (Done when).
- Workflow side: `testedPathsDigest` (`src/workflow/case-admission-port.mjs:60-65`) recomputes `digestSubject` at
  settle and copies it onto receipts (`:81-84`); the receipt read in `case-projection.mjs:294`.
- Engine side: the verify answer carries only pass, findings or infrastructure
  (`packages/execution/engine/src/unit_run/verify.rs:152-167`); `evaluations_of`
  (`packages/execution/rust/src/outcome/mod.rs:154`) has no tree digest; the checkpoint in `unit_run/run.rs` (near
  1025 and 2574 at `a058f66e78`; re-find after tier 5).
- Tests: `packages/execution/engine/tests/unit_run.rs`, `test/workflow/case-admission-port.test.mjs`.

## Files it may write

`packages/execution/engine/src/unit_run/verify.rs`, `packages/execution/engine/src/unit_run/run.rs`,
`packages/execution/rust/src/outcome/mod.rs`, `packages/execution/engine/tests/unit_run.rs`,
`src/workflow/case-admission-port.mjs`, `src/workflow/case-projection.mjs`,
`test/workflow/case-admission-port.test.mjs`, and its report.

## Steps

1. At the verify checkpoint, compute the digest of the tree verify ran on (the same subject rule `digestSubject`
   uses, one implementation) and carry it on the durable verify result and through `evaluations_of`.
2. The workflow adapter copies that digest onto the receipt and computes none; an old result without it leaves the
   digest unknown.
3. Tests: the engine records the tested digest; a tree edited between verify and settle leaves the receipt with the
   tested digest and the milestone stale.

## Verify

`cargo test -p fgos-execution-engine -p fgos-execution`; `node --test test/workflow/`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit.
