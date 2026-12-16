# Phase 3c: Workflow definition kernel in Rust

Layer: T6 Workflow. Size: 1.5 agent session(s). Depends on: 3a. Wave 4.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §1a, §4 W1, §5.4
- src/workflow/{definition,guide-schema,steps,checked,seats,units-source,loader}.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/workflow/rust/src/definition/`
- `packages/workflow/rust/tests/definition.rs`
- `packages/workflow/contracts/definition/`

## Steps

1. Record vectors from the Node kernel (guide, definition, steps, seats, units-source, catalog/loader) into `packages/workflow/contracts/definition/`.
2. Port the kernel to `packages/workflow/rust/src/definition/` reusing `fgos-convention` (domain dirs), `fgos-execution` (unit and seat checks) and `fgos-yaml-doc`.
3. Test over the vectors in `packages/workflow/rust/tests/definition.rs`. Node stays in use until 3j; this phase deletes nothing.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-workflow`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
