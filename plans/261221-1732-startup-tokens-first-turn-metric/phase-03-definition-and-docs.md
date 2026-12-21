# Phase 03: Definition, docs and changelog

Discussion `ds-43hlqp2ymv` ST-D4 and ST-D5. Criteria 3 and 5.

## Inputs

- `plan.md` § Acceptance criteria 3 and 4.
- `core/coach/observe/definitions/token-waste.v1.query.json` (shape of a versioned view with a join) and
  `packages/observe/rust/src/query/model.rs` (`Query`, `Join`, `Agg`).
- `packages/observe/rust/tests/coach_views.rs` (each view held by name, columns and answer on one fixture store).
- `core/skills/fgos-coach/references/views.md` (the view list, row U7 Waste).
- `changelog.d/README.md`.

## Files it may write

The phase row's footprint in `plan.md`. The two rendered `views.md` copies are regenerated, never hand-edited.

## Steps

1. Write `startup-tokens.v1.query.json`: `name: startup-tokens.v1`, `requires: ["fgos.session.first_turn",
   "fgos.start.context"]`, query kind `fgos.session.first_turn`, by `fgos.session.persona` and
   `fgos.session.agent_cli`, with aggs `count`, `avg`/`p50`/`p90` of `fgos.session.first_turn.total_tokens`, `avg` of
   each of the three `gen_ai.usage.*` input measures, and join `fgos.start.context` on `start` (alias `composed`)
   with `avg:composed.fgos.start.context.bytes` and `sum:composed.count`. If phase 02 added
   `fgos.session.start.mode`, filter `fresh`.
2. Add its entry to `coach_views.rs`: fixture records for two personas (one with a joined start record and one
   without), with exact columns and answer.
3. Add one line to `views.md` beside U7: what the view answers, and how the estimated fgOS part (composed bytes ÷ 4)
   and the remainder are read from its columns. Then run `npm run build:skills` to regenerate the rendered copies.
4. Write the changelog fragment `changelog.d/261221-1732-startup-tokens-first-turn.md`: `fgos metrics query` can now
   report each Claude Code session's first-turn tokens per persona.

## Verify

`cargo test -p fgos-observe --test coach_views`, then `fgos coding test run --base <branch point>`. The phase passes
when both are green and `npm run build:skills` leaves no diff after a second run.

## Rollback

Revert the phase commit. The definition is a file read only on request.
