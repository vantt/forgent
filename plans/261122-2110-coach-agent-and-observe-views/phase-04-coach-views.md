# Phase 4: Coach views

Capability: `code:implement`. Wave 2. Depends on phase 1 (the kind `fgos.friction.unsettled`). Serves the settled
decision that Observe prepares ready views so the coach never works out how to fetch data, in the existing named-query
door, versioned and held by contract tests.

## Inputs

- `plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md`, section 6, table "Coach use cases and
  the view each needs" (U1-U11).
- `packages/observe/rust/src/query/model.rs` (grammar: `by`, `agg`, `having`, `latest_per`, `join`, `without`,
  `bucket`) and `packages/observe/rust/src/definition/mod.rs` (`Definition` refuses unknown fields: the version goes
  in the name; `requires`, `params`, `unmeasured`).
- Kinds read: `fgos.friction.unsettled` (phase 1), `fgos.friction.recorded`, `fgos.friction.resolved`
  (`packages/observe/rust/friction-kinds.json`), `fgos.question.asked` and `fgos.question.answered`
  (`packages/questions/rust/observe-kinds.json`, attr `fgos.question.asker.persona`), `fgos.observe.health`, and the
  run and token kinds the reused definitions read.
- Reused definitions: `domains/coding/observe/definitions/{failure-rate-by-*,plan-failure-rate,m7-first-pass,plan-tokens,run-tokens,phase-time,plan-lead-time,m2-owner-wait,m3-interventions,plan-owner-wait}.query.json`,
  `core/attention/definitions/plan-no-progress.query.json`.
- `packages/observe/rust/tests/definition_test.rs` (how a definition test builds a store and environment) and
  `packages/observe/rust/tests/all.rs` (one test binary; `test/scripts/rust-test-targets.test.mjs`).

## Files it may write (footprint)

`core/coach/observe/definitions/{friction-hot,friction-cases,friction-by-ref,fix-effect,friction-returned,token-waste,producer-silence,coach-outcomes}.v1.query.json`
(all new), `core/coach/README.md` (new), `core/skills/fgos-coach/references/views.md` (new),
`packages/observe/rust/tests/all.rs`, `packages/observe/rust/tests/coach_views.rs` (new: a new boundary),
`packages/observe/rust/tests/fixtures/coach-views/**` (new).

## Steps

1. **Naming.** Each file is `<view>.v1.query.json` with `"name": "<view>.v1"`. A new version is a new file; the old
   one stays until no reader names it. Say so in `core/coach/README.md`.
2. **The eight views.** Friction views read `fgos.friction.unsettled`, so settled records never count.
   - U1 `friction-hot`: by `fgos.friction.class` and `fgos.friction.layer`; `count`, `min:ts`, `max:ts`; a weekly
     trend with `bucket: week`. Distinct subjects are not an aggregate of the grammar: say so in `views.md` and point
     to `fgos friction rank` (`distinctRefs`).
   - U2 `friction-cases`: one row per record of one signature (`params.signature`): producer, subject, refs, `ts`,
     and `fgos.friction.detail_ref` when present (phase 3).
   - U3 `friction-by-ref`: unsettled frictions grouped by `ref:plan`, `ref:phase`, `ref:run` and `ref:session`.
   - U4 `fix-effect`: per signature with a `filed:` resolve, the count before and after it (two windows anchored on
     the resolve, or `join`).
   - U5 `friction-returned`: signatures recorded again after their last resolve.
   - U7 `token-waste`: tokens on failed or retried runs per plan and run, on the attributes `run-tokens` and
     `plan-failure-rate` already use.
   - U10 `producer-silence`: newest record per friction layer and per record kind, plus the `fgos.observe.health`
     rejects.
   - U11 `coach-outcomes`: questions asked by the coach (`fgos.question.asked`, `fgos.question.asker.persona` =
     `coach`) with their answers, and `fgos.friction.resolved` with producer `coach` and a `filed:` reason.
3. **When the grammar cannot express a view.** Write the closest honest form, name the gap in `views.md`, and record
   one friction of class `coach-query-gap` (layer `observe`). Add no query feature here.
4. **Reuse list.** `core/skills/fgos-coach/references/views.md`: each use case with its view path; U6, U8 and U9 by the
   reused definitions' paths; the goal each view measures (Ship Faster, Release con người, DoD), matching
   `references/goal-compass.md`.
5. **Contract test.** `packages/observe/rust/tests/coach_views.rs`, registered in `tests/all.rs`: it lists
   `core/coach/observe/definitions/`, and for each file asserts the name (with its version) and the exact output
   columns, runs it on `fixtures/coach-views/` and asserts its expected row. A file with no test entry fails the test.
   It also runs each reused definition on the same fixture and asserts it answers or returns a named `unmeasured`.

## Verify

```bash
cargo test -p fgos-observe --test all coach_views
node --test test/scripts/rust-test-targets.test.mjs
```

Pass: both exit 0.

## Rollback

`git revert` of this phase's commit. The coach falls back to `fgos friction rank` and the reused definitions, which is
how phase 2's skill starts.
