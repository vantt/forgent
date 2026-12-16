# Phase 3b: Delete the dead dispatch facades

Layer: T6 Workflow. Size: 0.5 agent session(s). Depends on: 3a. Wave 9.

Retires: Node ~963 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §4 S1
- src/runner/dispatch/{assignment-layout,confinement/*,runner-config-error}.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/runner/dispatch/assignment-layout.mjs`
- `src/runner/dispatch/confinement/`
- `src/runner/dispatch/runner-config-error.mjs`
- `domains/coding/harness/enrich-and-validate-contract.mjs`
- `test/runner/dispatch-confinement-credential-hygiene.test.mjs`
- `test/runner/dispatch-confinement-reaper-fence.test.mjs`
- `test/runner/dispatch-r9-performance-cache.test.mjs`
- `test/runner/provider-credential-renewal.test.mjs`
- `test/golden-recorders/confinement-cleanup.recorder.mjs`
- `test/golden-recorders/confinement-driver.recorder.mjs`
- `packages/component-authority/model/doors/execution-s-node-seam.yaml`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`

## Steps

1. Confirm with `rg` that the five files have no production caller (one line in `domains/coding/harness/enrich-and-validate-contract.mjs:46`: repoint or drop).
2. Delete them, their tests and golden recorders; the Rust twins in `packages/execution/engine` own the behaviour (name the owning tests in the commit).
3. Drop their entries from `execution-s-node-seam.yaml` and the baseline.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-execution-engine`
- run-one `test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
