# Phase 04: Definition, docs and changelog

Discussion `ds-43hlqp2ymv` ST-D4 and ST-D5. Criteria 3 and 5.

## Inputs

- `plan.md` § Acceptance criteria 3 and 4.
- `core/coach/observe/definitions/token-waste.v1.query.json` (shape of a versioned view) and
  `packages/observe/rust/src/query/model.rs` (`Query`, `Agg`).
- `packages/observe/rust/tests/coach_views.rs` (each view held by name, columns and answer on one fixture store; a
  file with no entry fails).
- `core/skills/fgos-coach/references/views.md` (the view list, row U7 Waste).
- `changelog.d/README.md`.

## Files it may write

The phase row's footprint in `plan.md`. The two rendered `views.md` copies are regenerated, never hand-edited.

## Steps

1. Write `startup-tokens.v1.query.json`:
   - `name: startup-tokens.v1` and `requires: ["fgos.session.first_turn"]`;
   - query kind `fgos.session.first_turn`, by `fgos.session.persona`, `fgos.session.agent_cli` and
     `fgos.session.first_turn.composed_match`;
   - aggs: `count`; `avg`, `p50` and `p90` of `fgos.session.first_turn.total_tokens`; `avg` of each of the three
     `gen_ai.usage.*` input measures; and `avg` of `fgos.session.first_turn.composed_bytes`.

   No join (plan § design: a join would sum duplicate start records).
2. Add its entry to `coach_views.rs`: fixture first-turn records for two personas and two match kinds, with exact
   columns and answer.
3. Add one line to `views.md` beside U7: what the view answers, and how the estimated fgOS part (composed bytes ÷ 4)
   and the remainder are read per match group. Then run `npm run build:skills` to regenerate the rendered copies.
4. Write the changelog fragment `changelog.d/261221-1732-startup-tokens-first-turn.md`: `fgos metrics query` can now
   report each Claude Code session's first-turn tokens per persona (definition `startup-tokens.v1`).

## Verify

`cargo test -p fgos-observe --test coach_views`, then `fgos coding test run --base <branch point>`. The phase passes
when both are green and a second `npm run build:skills` leaves no diff.

## Rollback

Revert the phase commit. The definition is a file read only on request.
