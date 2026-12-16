# Phase 1: Measured threshold and advice through the row door

## Inputs

- `plans/261216-1503-rows-duplicate-threshold-measured-with-advice/plan.md` (decisions, criteria) and its
  `reports/measure-advice-floor.md` (the numbers the specs quote).
- `packages/agent-context-engine/rust/src/store.rs`: `RowMatches`, `nearest_rows`.
- `packages/agent-context-engine/rust/src/check.rs`: `ADVISORY_MIN`, `ADVISORY_TOP`, `check_nearest` (the pattern; do not
  edit).
- `apps/fgos/src/wiring/portfolio.rs`: `NearRows`, `model_search`, `near_duplicate`, `add_backlog_row`. `rg` finds no
  other user of `NearRows` or `nearest_rows` outside the two test files below.

## Files this phase may write

The phase's footprint in `plan.md`, and nothing else.

## Steps

1. **Declare the value.** In `packages/semantic-search/spaces.v1.json`, entry `rows` only: `value` 0.956 and `source`
   `plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md`. Update the
   assertions that hold the old value: `declarations.rs` (`source(ROWS)` value, and source as
   `ThresholdSource::Measured(..)`) and `thread_spaces.rs` (the `threshold == 0.93` assertion in
   `a_thread_space_reaches_ready_..`, and the `min: 0.93` profile ending in
   `the_profile_carries_the_declared_threshold_..`). Leave the assertions about `rules` and `authority`.
2. **Offer advice from the row search.** In `store.rs` add a public constant `ROW_ADVISE_MIN: f32 = 0.91`, whose comment
   names the measure report and says it belongs to the space `rows`, and a method `RowMatches::advice` that returns the
   hits with `ROW_ADVISE_MIN <= score < refuse_min`, best first, at most `check::ADVISORY_TOP`. Correct the comment of
   `duplicate()`, which names `ADVISORY_MIN` as the floor.
3. **Prove it in `packages/agent-context-engine/rust/tests/store.rs`.**
   - `a_near_open_row_is_returned_first_..`: expect 0.956. Its near copy scores only 0.950 with the deterministic
     embedder, because the id and title are a large part of so short a text; give the two copies a longer shared body
     so they score above the threshold. Keep every assertion.
   - Uses of `ADVISORY_MIN` on rows become `ROW_ADVISE_MIN` where they mean the row floor.
   - The comment "Both declarations carry 0.93 today" on `rows_apply_their_own_threshold_..` is no longer true; rewrite
     it, and keep the proof.
   - One new test for the band, on a hand-built `RowMatches`: more than three hits inside it, one at the threshold, one
     exactly at the floor, one below it. No existing test covers advice for rows.
4. **Carry it through the door.** In `portfolio.rs` make the search answer a small struct in place of
   `Option<(String, String)>`: the duplicate, if any, and the advice as id, path and score. `near_duplicate` fills both
   from one `nearest_rows` call; rename it if its name no longer fits. `add_backlog_row` refuses on a duplicate exactly
   as now. Otherwise it pushes one warning per advised row:
   `near-row: <id> (<path>) scores <score, three decimals>: if it is the same work, extend that row and close this one`.
5. **Prove it in `apps/fgos/tests/backlog_add.rs`.** Adapt the `with_near` closures to the new type. Add one test: a
   search answering two advised rows creates the row, records one event and one pending file, and answers the two
   warnings in order, each with id, path and score. The refusal tests and the empty-warnings test keep their assertions.
6. **Contract.** In `backlog-door.v1.json`, verb `add`, field `answer.warnings`: list `dup-check-skipped: <detail>` and
   `near-row: <id> (<path>) scores <score>: ...` (up to three, best first), otherwise empty. Do not change the verb's
   `description`: a test ties it to the command manifest.
7. **Specs and changelog.** Follow `core/skills/_shared/write-door.md`. Edit:
   - `docs/platform/semantic-search/spec.md`: the `rows` line of the section 3 table; the section 11 limit that says the
     `rows` threshold stays `provisional` (say instead that no number separates the two classes, so the check refuses
     near copies only); the `rows` line of section 12; one dated entry under section 13's later directions. Leave
     decision 9 as it was recorded.
   - `docs/platform/agent-context-engine/spec.md` section 6.1, the paragraph on the space `rows`: the value, the advice
     band and its source.
   - `docs/platform/supervision/spec.md` section 4.3: "Near duplicate" still says the rule writer's threshold is used;
     state the `rows` threshold and the advice. "Answer" still lists `commit`; the door answers
     `{id, path, version, pending, warnings}`.
   - `changelog.d/261216-1503-rows-duplicate-threshold.md`: one `- Changed:` bullet saying what a caller of
     `fgos backlog add` now sees.
8. **Close.** Run the land-ready close step of `domains/coding/AGENTS.md`, then the verify commands.

## Verify

```bash
cargo test -p fgos-semantic-search --features index,test-embedder
cargo test -p fgos-agent-context-engine
cargo test -p fgos --test backlog_add --test backlog_door_schema
node scripts/doc-health.mjs
node scripts/test-affected.mjs run --base <branch point>
```

On Linux x64 set `ORT_LIB_LOCATION` to the folder that `npm run ort:static` reports. Pass: all green, or red only where
the branch point is red too. `backlog_add` can fail once with `directory-busy` on a heavily loaded machine; rerun it,
and report it if it repeats.

## Rollback

Revert the phase's commit. Nothing outside the tree changes.
