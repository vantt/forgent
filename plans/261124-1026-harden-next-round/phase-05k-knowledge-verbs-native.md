# Phase 5k: Knowledge verbs native; report verbs settled

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (knowledge). Size: 1.5 agent session(s). Depends on: 5i, 5j. Wave 31.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `knowledge`, `topic`, `doc` (rest), `decision-index`, `docs-index`, `context-render`.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §8 Q1
- reports/phase-00-inventory-t7-work-state.md §2 topic row
- the 5j crate module

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos/src/wiring/knowledge.rs`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/main.rs`
- `packages/documentation/rust/src/knowledge/`
- `src/state/knowledge-registry.mjs`
- `src/report/`
- `scripts/knowledge-bootstrap.mjs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/report/`
- `test/state/`
- `test/cli/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5k.md`
- `packages/host-runtime/contracts/command-manifest.json`

## Steps

1. Wire `knowledge`, `topic`, `doc reserve|register`, `docs-index` natively over the 5j module; `decision-index` reads committed decision-history rows only (D-R16); `context-render` follows Q-B; `report` and `rollup` were deleted in 5h/5i.
2. Delete `knowledge-registry.mjs`, `src/report/**` that is left and `scripts/knowledge-bootstrap.mjs` (`topic rename` has no other caller; confirm with `rg`).
3. Move tests to Rust; one `changelog.d/261214-2000-harden-<phase>.md` fragment.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-documentation -p fgos`
- `npm test`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
