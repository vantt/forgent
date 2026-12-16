# Phase 4c: plan-lint native

Layer: T9 report. Size: 1 agent session(s). Depends on: 0. Wave 12.

Retires: route `plan-lint`; Node 910 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §4 T9-3
- src/report/capability-plan-lint.mjs
- packages/execution/node-addon/src/execution.rs:396,1077 (what it reaches today)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/execution/rust/src/plan_lint.rs`
- `packages/execution/rust/src/lib.rs`
- `packages/execution/rust/tests/plan_lint.rs`
- `apps/fgos/src/wiring/plan_lint.rs`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/main.rs`
- `apps/fgos/tests/plan_lint.rs`
- `src/report/capability-plan-lint.mjs`
- `test/report/capability-plan-lint.test.mjs`
- `test/cli/plan-lint.test.mjs`
- `src/cli/command-registry.mjs`
- `bin/fgos.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-4c.md`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `test/architecture.test.mjs`
- `packages/component-authority/model/doors/execution-s-node-seam.yaml`

## Steps

1. Port the use case (unit blocks, capability annotations, product gates) to `packages/execution/rust/src/plan_lint.rs`, reusing `validate_unit`, the shipped catalog and vocabulary, `fgos-yaml-doc`.
2. Wire the verb and its text renderer in `apps/fgos/src/wiring/plan_lint.rs`; exit 1 on a hard finding.
3. Delete the Node module, the bin arm and `renderPlanLintReport` (`node scripts/export-command-selectors.mjs`; `ARM_STATIC_IMPORTS`; its entry in `execution-s-node-seam.yaml:113`); move tests to `packages/execution/rust/tests/plan_lint.rs` and one wiring proof `apps/fgos/tests/plan_lint.rs`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-execution plan_lint`
- `cargo test -p fgos --test plan_lint`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
