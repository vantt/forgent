# Phase 07: Wide corpus space, if measured worth it

Row: p-ma642qgxb6. Capability: `code:implement`. Decision: D1; discussion open point 4.

## Inputs

- Phase 03's decision on the wide space in `reports/measure-candidates.md`.
- `packages/semantic-search/spaces.v1.json`, `packages/semantic-search/rust/src/space.rs`,
  `docs/platform/semantic-search/spec.md` (one corpus per index; no mixing).

## Footprint

`packages/semantic-search/spaces.v1.json`, `packages/semantic-search/rust/**`, `docs/platform/semantic-search/spec.md`,
`plans/261220-1731-backlog-meaning-graph/reports/measure-wide-space.md`.

## Steps

1. If phase 03 says no: write `measure-wide-space.md` with the numbers and "not built", record criterion 10 as named
   debt in the phase result, and stop.
2. If yes: declare space `rows-closed` (closed rows and plan files; one question: "was this already done, or caused by
   the same thing"), with its own index, owner work-item, and the door that reads it (an advisory in the `backlog add`
   answer, never a refusal).
3. Measure its threshold the same way as `measure-advice-floor.md`; write `measure-wide-space.md`.
4. Document the space in `docs/platform/semantic-search/spec.md`.
5. Tests beside the existing space tests in `packages/semantic-search/rust/`.

## Verify

`cargo test -p fgos-semantic-search`, then `fgos coding test run --base <branch point>`; the measure report exists.
Pass: green and the threshold is the measured one (or the "not built" report exists).

## Rollback

Revert the phase commit; the new space's index is disposable.
