# Phase 4: Runs and discussions are query presets

Parked: criterion 4 cannot be met as written (the query engine cannot express `metrics discussions`; `compute_runs` is shared with the scorecard harness and a run-result test), owner asked A/B/C, default A (runs only) when tier 2 is done; lifts: q-bn2kcga2px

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
