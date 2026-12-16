# Phase 3f: workflow propose native

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T6 Workflow. Size: 1 agent session(s). Depends on: 3e. Wave 19.

Retires: route `workflow propose`; Node 1,336 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §4 W4
- src/workflow/propose*.mjs
- packages/write-scope

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/workflow/rust/src/propose/`
- `packages/workflow/rust/tests/propose.rs`
- `apps/fgos/src/wiring/workflow.rs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `src/workflow/propose.mjs`
- `src/workflow/propose-classify.mjs`
- `src/workflow/propose-frame.mjs`
- `src/workflow/propose-validate.mjs`
- `test/workflow/`
- `packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`

## Steps

1. Port propose (classify, frame, validate) to `packages/workflow/rust/src/propose/` over `packages/write-scope`; record vectors from the four Node propose tests.
2. Make `workflow propose` native; delete the four Node files and their tests; keep `test/cli/fgos-workflow-propose.test.mjs` as the wiring proof.
3. Remove the propose entries from `footprint-write-scope-overlap-rule.yaml`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-workflow --test propose`
- run-one `test/cli/fgos-workflow-propose.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Propose writes nothing.
