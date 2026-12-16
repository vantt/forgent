# Phase 5j: Knowledge registry fold in the documentation crate

Layer: T7 Work (knowledge registry). Size: 1.5 agent session(s). Depends on: 0. Wave 4.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §1 knowledge-registry row
- src/state/knowledge-registry.mjs (reducer)
- src/state/store.mjs:1970-2034 (writers)
- packages/documentation/rust (locate/index today)
- backlog row p-ldv3buicjb

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/documentation/rust/src/knowledge/`
- `packages/documentation/rust/tests/knowledge.rs`
- `packages/documentation/contracts/knowledge-vectors.v1.json`

## Steps

1. Record vectors from the Node reducer over topic/doc/capture events.
2. Port the fold and the writers (append to the same stream through the event-store crate) to `packages/documentation/rust/src/knowledge/`; no new stream, no format change.
3. Test over the vectors. Node stays the caller until 5k.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-documentation knowledge`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
