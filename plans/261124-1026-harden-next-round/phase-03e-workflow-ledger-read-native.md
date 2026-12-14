# Phase 3e: Workflow ledger read side; status and records native

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T6 Workflow. Size: 1.5 agent session(s). Depends on: 3d, 4a. Wave 18.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `workflow status|records`.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §4 W2, §5.3
- the gate plan's landed consent shape (read it first)
- src/workflow/{case-projection,records,legacy-ledger-read,case-verbs}.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/workflow/rust/src/ledger/`
- `packages/workflow/rust/src/projection.rs`
- `packages/workflow/rust/src/records.rs`
- `packages/workflow/rust/src/digests.rs`
- `packages/workflow/rust/src/admission/consent.rs`
- `packages/workflow/rust/tests/projection.rs`
- `apps/fgos/src/wiring/workflow.rs`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/wiring/supervision.rs`
- `apps/fgos/src/wiring/questions.rs`
- `src/setup/doctor-bridge.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/rust/src/catalog.rs`
- `bin/fgos.mjs`
- `src/workflow/records.mjs`
- `src/workflow/case-verbs.mjs`
- `test/workflow/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`

## Steps

1. Re-read what the gate plan landed in the four consent files and record any change of assumption in the commit.
2. Port the ledger read side, projection (with the consent fold, in `admission/consent.rs`), bindings read, records and digests into the crate.
3. Wire `workflow status` and `workflow records` natively (`apps/fgos/src/wiring/workflow.rs`); call the projection in-process from supervision and questions, removing the `fgos workflow records` shell-out and the work-questions gates in `doctor-bridge.mjs`.
4. Delete `records.mjs` and the status/records bodies of `case-verbs.mjs`; move read cases to `packages/workflow/rust/tests/projection.rs`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-workflow -p fgos`
- run-one `test/cli/fgos-workflow.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Reads only.
