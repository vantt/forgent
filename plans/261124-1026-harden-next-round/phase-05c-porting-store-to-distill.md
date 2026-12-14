# Phase 5c: Porting store moves into the distill skill

Parked: the owner chooses where porting state lives (Q-C in plan.md, L3); lifts: owner

Layer: T7 Work (porting). Size: 0.5 agent session(s). Depends on: 0. Wave 16.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §1 porting rows, §5 Q4
- docs/platform/distillery/spec.md:160
- `reports/phase-00-recount.md` §7 Q-C

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/state/porting.mjs`
- `src/state/porting-store.mjs`
- `core/skills/distill/scripts/`
- `package.json`
- `docs/platform/distillery/spec.md`
- `packages/event-store/contracts/consumers.v1.json`
- `test/state/porting.test.mjs`
- `test/state/porting-store.test.mjs`
- `test/skills/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5c.md`
- `core/skills/distill/`
- `test/skills/distill-move.test.mjs`
- `packages/component-authority/model/components.yaml`
- `docs/platform/event-store/spec.md`
- `docs/platform/architecture-map.md`

## Steps

1. Apply the owner's Q-C answer. Under (b), the recommended one, porting events stay in their event-store stream (L3: truth in JSONL) and `distill.mjs` reads and appends them through the host's event door; rewrite its `move`/`list` (`distill.mjs:588-622`) in the same change and add a smoke test that runs `distill.mjs move` against a temporary root. Delete `src/state/porting{,-store}.mjs` and the `package.json` exports (`:59-60`); drop the exception in `components.yaml:676` and update `docs/platform/event-store/spec.md` and `docs/platform/architecture-map.md`.
2. Only the Node `rebuildModule`/`cachePath` of the porting consumer leave `consumers.v1.json`; the stream and its lock stay registered.
3. Update the distillery spec (one line for forgent-workshop) and one `changelog.d/261214-2000-harden-<phase>.md` fragment naming the removed export.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- the new distill smoke test passes (`node --test test/skills/distill-move.test.mjs`)
- `cargo test -p fgos-event-store -p fgos-holder-lock`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Under (b) no state changes format; `.fgos/cache/porting-state.json` is left untouched.
