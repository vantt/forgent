# Phase 9: Cut 3, step-fsm with the frozen store

Parked: cut 3 belongs to whichever of sets A, B, C finishes last (DB6); lifts: 261125-2137-domain-agnostic-item-component

Honors DB6 cut 3. If phase 10 of this plan lands while set A or set C is still running, the lead sets this row
`withdrawn` and names the receiving plan in the closing report; the owning plan then runs these steps.

## Inputs
- Set A's record on main with Work's Node store frozen; set C's pull on main.
- `src/state/step-fsm.mjs` and importers: `src/state/store.mjs` l.15, `src/state/work.mjs`,
  `src/state/handoff.mjs`, `src/evolve/iron-law.mjs` (`src/runner/anti-loop.mjs` is gone after phase 8).
- Tests: `test/state/fsm.test.mjs`, `test/state/step.test.mjs`, `test/event-store/staging-returns.test.mjs`.

## Footprint
As in the phase table.

## Steps
1. Re-run `rg -l "step-fsm" src test bin` and widen for anything new.
2. Delete `step-fsm.mjs` with the frozen store pieces set A left for it; move or delete each importer.
3. Retire its tests, naming the owner or "behaviour removed"; update `test/node-files-baseline.txt`.
4. `changelog.d/261205-retire-step-fsm.md`.

## Verify
`rg -n "step-fsm" src test bin` returns nothing; `npm test` green.

## Rollback
Revert the commit.
