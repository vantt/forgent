# Phase 5p: bin/fgos.mjs, the doctor bridge and the rest of src deleted

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (bin; T9 hand-over F2). Size: 1 agent session(s). Depends on: 5o. Wave 36.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §4 F2
- apps/fgos/src/wiring/doctor/bridge.rs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `bin/fgos.mjs`
- `src/`
- `apps/fgos/src/wiring/doctor/bridge.rs`
- `apps/fgos/src/wiring/doctor/mod.rs`
- `apps/fgos/src/wiring/dispatch_decide.rs`
- `apps/fgos/src/wiring/questions.rs`
- `apps/fgos/src/wiring/init.rs`
- `src/setup/bin-discovery.mjs`
- `packages/distribution/contracts/doctor-registry.v1.json`
- `packages/component-authority/model/doors/node-rows-bridge.yaml`
- `packages/component-authority/model/doors/doctor-readiness-registry.yaml`
- `packages/component-authority/model/components.yaml`
- `test/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5p.md`
- `scripts/build-skill-wrappers.mjs`

## Steps

1. Delete `src/git/**`, `src/convention/**`, `src/setup/**` (with `bin-discovery.mjs`), what is left of `src/**`, and `bin/fgos.mjs`.
2. Delete `bridge.rs` and its uses in `dispatch_decide.rs`, `questions.rs`, `init.rs` (their Work phases are gone).
3. Delete door rows `node-rows-bridge` and `join-fgos-onto-project-root`; clear the debt on `doctor-readiness-registry`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `git ls-files "src/*.mjs" "bin/*.mjs"` prints nothing
- `grep -cE "bridge:S(6b|7)" packages/distribution/contracts/doctor-registry.v1.json` prints 0
- `cargo test --workspace`
- `npm test`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
