# Phase 8: Integration

Depends on phases 1 to 7. Decisions: L5 (definition of done), design principle 7 (generated text is regenerated from
its source).

## Inputs

- `plan.md` (acceptance criteria, Authority map, Decided here) and every phase file of this plan.
- `docs/platform/supervision/spec.md`, `docs/platform/session-host/spec.md`, `docs/platform/run-supervisor/spec.md`,
  `docs/platform/questions/spec.md`, `docs/platform/runner/contracts/routing-handoff.md`.
- `changelog.d/README.md` (fragment scheme).

## Footprint

`docs/platform/supervision/spec.md`, `docs/platform/session-host/spec.md`, `docs/platform/run-supervisor/spec.md`,
`docs/platform/questions/spec.md`, `docs/platform/runner/contracts/routing-handoff.md`,
`changelog.d/261129-0719-stop-wake-never-fire.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`,
`plans/261129-0719-stop-wake-never-fire/plan.md`.

## Steps

1. Merge the phase branches in wave order on one integration tree.
2. Specs: supervision (keeper sleep and wake, passed-`until` start, the `questions` source, the standing discussion
   record, `parked`, the yield); session host (stop's three causes, wake resume or fresh, D1 and D3 of
   `ds-6psli4i4xl` in its decision history); run supervisor (the `end-dead-attempt` causes, section 8 kept); questions
   (a new question wakes the secretary); routing-handoff (a handoff closes one record and opens the next; reasons
   `sleep` and `yield`). Record D1-D7 of `ds-aozqmqwk5h` in the owning specs' decision history.
3. `npm run build:skills` to regenerate the skill surfaces from the lead, supervisor and shared plan-contract sources.
4. One changelog fragment (`- Fixed:` stop of a head with a lost socket; `- Added:` wake of slept heads, parked
   phases, urgent yield).
5. For each Authority map row that `fgos authority locate` does not already return, record it with
   `fgos authority declare`; none needs a new component or decision kind.
6. Full gate: `fgos release check --worktree <path>`; then land.

## Verify

`npm test` and `cargo test --workspace` green on the integrated tree (criterion 8), through
`fgos release check --worktree <path>`.

## Rollback

Revert the land; phase commits revert in reverse wave order. No data migration is involved.
