# Phase 3h: Workflow ledger write side, close, prune and answer

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T6 Workflow. Size: 1.5 agent session(s). Depends on: 3g. Wave 21.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `workflow answer|close|prune`.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §4 W5a, §5.4
- src/workflow/{store,case-lock,case-runtime,case-close,case-bindings}.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/workflow/rust/src/ledger/`
- `packages/workflow/rust/src/lock.rs`
- `packages/workflow/rust/src/runtime.rs`
- `packages/workflow/rust/src/bindings.rs`
- `packages/workflow/rust/src/close.rs`
- `packages/workflow/rust/tests/ledger_write.rs`
- `apps/fgos/src/wiring/workflow.rs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/workflow/`

## Steps

1. Port the ledger write side (append + fsync through `durable-file`, tail recovery, settle-pending fold), the advance lock (holder-lock `advance` row), the runtime inbox, bindings write, close, prune and answer.
2. Make `workflow answer|close|prune` native. The Node writers stay until 3j deletes them (start still imports them); 3h–3j land as one drop so the ledger never has two writers on main.
3. Byte-compat vectors for append lines, gate rounds and tail recovery in `tests/ledger_write.rs`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-workflow`
- run-one `test/cli/fgos-case-doors.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Case dirs under `.fgos/workflow-runs/` keep their format.
