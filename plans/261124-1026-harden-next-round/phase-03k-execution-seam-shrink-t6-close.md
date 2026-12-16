# Phase 3k: Execution seam shrink and T6 layer close

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T6 Workflow (close). Size: 1 agent session(s). Depends on: 3j, 3b. Wave 24.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §0 (export script), §4 W6
- src/native/execution-door.mjs
- packages/execution/node-addon/src/execution.rs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/native/execution-door.mjs`
- `packages/execution/node-addon/src/execution.rs`
- `packages/component-authority/model/doors/list-run-directories.yaml`
- `packages/component-authority/model/doors/execution-s-node-seam.yaml`
- `test/architecture.test.mjs`
- `test/native/execution-door.test.mjs`
- `docs/platform/workflow/spec.md`
- `test/node-files-baseline.txt`
- `plans/261124-1026-harden-next-round/reports/phase-03k-close.md`

## Steps

1. Recompute the exports of `execution-door.mjs` used only by T6 and delete them with their addon functions.
2. Update `list-run-directories.yaml`, `execution-s-node-seam.yaml`, the Workflow spec size table and F-rows.
3. Write `reports/phase-03k-close.md`: before/after, H1 closed, net Δ (Node −8.4k, Rust +10.5k gross expected; name what pays), owner ideas, live-proof items.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test --workspace`
- `npm test`
- `fgos authority check --all`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
