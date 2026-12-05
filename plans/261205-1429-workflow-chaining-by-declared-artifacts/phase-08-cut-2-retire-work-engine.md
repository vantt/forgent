# Phase 8: Cut 2, retire Work's second engine

Parked: waits on phase 7 (cut 1) and so on set A's read port; lifts: 261125-2137-domain-agnostic-item-component

Honors DB6 cut 2 (one step, no shims: the modules only call each other), DB8 (nothing deleted until every
behaviour is present, moved or dropped), DB2 (feature/bugfix lifecycle parts go with the cutover), L10 and
design principle 8 (each retired test names its new owner or the removed behaviour).

## Inputs
- `reports/harvest-work-layer.md` (phase 2): dispositions and the "importers outside the cut" table.
- Phases 3, 4, 7 on main.
- Modules to delete: `src/runner/loop.mjs`, `bin/fgos-runner.mjs` (and the `fgos-runner` bin in
  `package.json`), `src/runner/operation-choice.mjs`, `src/runner/work-dispatch.mjs`,
  `src/state/{discover,plan,retro,cleanup}-pool.mjs`, the Work-driven branches of `src/verbs/state/step.mjs`
  (`fgos step`) and of `fgos discover` (`src/intake/discovery.mjs`), `domains/coding/workflows/feature.yaml`
  and `bugfix.yaml`, row `work-driver` in `packages/component-authority/model/components.yaml` (l.990).

## Footprint
As in the phase table, plus any importer from the harvest's table added through `fgos supervisor widen`
(for example `plugins/fgOS/skills/*-next`, `*-loop`, `herdr-dashboard/`, `scripts/fgos-shell-integration.sh`,
docs under `docs/explanation/` that cite the modules).

## Steps
1. Refuse to start if any harvest row lacks a disposition.
2. Implement each **moved** row in its target (short workflow step, `src/workflow/` module) with its test as the
   owning proof, before deleting the source.
3. Delete the modules, the bin, the two lifecycle files, the `work-driver` row; set `defaultWorkflow` (or its
   successor) to the entry workflow `coding/discover`; regenerate `compiled.json`
   (`node scripts/build-domain-registry.mjs`) and the command manifest if `fgos step`/`fgos discover` verbs
   change.
4. Fix every importer from the harvest table (move or delete), update `docs/reference/dispatch-module-boundaries.md`
   and `test/node-files-baseline.txt`.
5. Retire the tests of deleted modules; the commit lists, per retired test file, the owning test now or
   "behaviour removed".
6. `changelog.d/261205-retire-work-second-engine.md` naming the removed `fgos-runner` bin and verb branches.

## Verify
`ls src/runner/loop.mjs src/runner/operation-choice.mjs src/runner/work-dispatch.mjs bin/fgos-runner.mjs
domains/coding/workflows/feature.yaml` all fail; `rg -n "work-driver" packages/component-authority/model`
returns nothing; `node --test test/architecture.test.mjs`; `npm test` and `cargo test --workspace` green.

## Rollback
Revert the one commit and regenerate `compiled.json`.
