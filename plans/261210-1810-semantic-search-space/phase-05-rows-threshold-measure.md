# Phase 5: Measure the rows threshold on the real backlog

Decision honored: SS-D9. Criterion 11 is `debt-ok`: if the measure cannot be finished in frame, the provisional
value stays and the lead names it as debt.

## Inputs

- `packages/semantic-search/spaces.v1.json` (space `rows`), `plans/backlog/*.md` (the corpus),
  `packages/agent-context-engine/rust/src/store.rs` `nearest_rows`.
- The 261130 plan section "Threshold carried over (D5)" (`plans/261130-0940-any-agent-row-and-planner-claim/plan.md`).

## Footprint

`packages/semantic-search/spaces.v1.json`, `plans/261210-1810-semantic-search-space/reports/measure-rows-threshold.md`.

## Steps

1. Build a labelled set from the backlog: at least 30 pairs of rows that are true near-duplicates (rows closed as
   duplicates, rows merged, rows citing each other as the same work) and at least 30 pairs that are related but
   distinct.
2. Score every pair through space `rows` (a scratch test binary or `npm run fgos:dev` in the worktree) and record the
   cosine.
3. Pick the threshold that refuses every true duplicate pair while letting at most one distinct pair through; if no
   value separates them, keep 0.93 provisional and say so.
4. Write the value and the report path as its source into the `rows` space; drop `provisional`.

## Verify

`cargo test -p fgos-agent-context-engine --features store` stays green; the report holds both distributions and the
chosen value. Pass: report written and the space either carries the measured value or the report explains why it
stays provisional.

## Rollback

Revert the one-line threshold change; the report stays as evidence.
