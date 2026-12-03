# Phase 4: Runs and discussions are query presets

Decided 2026-12-03 (owner, q-bn2kcga2px, option A): `metrics runs` becomes a definition under `core/observe/` with only a thin
bucket pivot left in the verb, and the scorecard harness reads the same definition; `metrics discussions` keeps its
own code, because the query engine cannot express its per-unit stance, quorum and median output. Row `p-aq4i5usrzn`
stays open for the discussions part with that reason. Criterion 4 is met for runs only.

Capability: `code:implement`. Wave 2, after phase 3 (both rewrite the case-journal readers). Row: `p-aq4i5usrzn`.

## Inputs

- `plan.md` Outcome 4, criterion 4; the row (Done when).
- `packages/observe/rust/src/metrics_cli/runs.rs` (89 lines, through `scorecard::compute_runs`, no tests of its own)
  and `discussions.rs` (460 lines, 4 tests); `scorecard.rs`.
- The query engine and definitions: `fgos metrics query`, `packages/observe/rust/tests/definition_test.rs`,
  `query_engine_test.rs`; the definition precedent `domains/coding/observe/definitions/*.query.json`. Check where
  discovery reads platform definitions from and put the new ones under `core/observe/`.

## Files it may write

`packages/observe/rust/src/metrics_cli/runs.rs`, `packages/observe/rust/src/metrics_cli/discussions.rs`,
`packages/observe/rust/src/metrics_cli/scorecard.rs`, `core/observe/**`, `packages/observe/rust/tests/**`, and its
report.

## Steps

1. Write one named definition for `metrics runs` and one for `metrics discussions` that produce today's output.
2. Make each verb run its definition through the query engine and keep its output contract; one test per preset at
   the definition layer, moving the four `discussions.rs` tests' cases there.
3. Delete the verbs' own aggregation code, including what in `scorecard.rs` only they used.

## Verify

`cargo test -p fgos-observe`; compare `fgos metrics runs --json` and `fgos metrics discussions --json` on a fixture
store before and after (same output). Pass condition: criterion 4.

## Rollback

Revert the phase's merge commit.
