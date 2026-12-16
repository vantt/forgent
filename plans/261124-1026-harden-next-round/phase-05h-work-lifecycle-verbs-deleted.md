# Phase 5h: Work lifecycle verbs deleted

Status: done.

Close note: the eleven verbs, their plugin skills and the gateway routes and MCP function that called them are deleted. `src/state/step-fsm.mjs`, `handoff.mjs`, `awaiting-context.mjs`, `plan-pool.mjs` and `discover-pool.mjs` stay because the Work store, the `list` verb and the intake skills still call them; `cleanup-harness.mjs` keeps only the merge-resolves checks `recheck-blocked` reads. They go with the phases that delete those callers.

Layer: T7 Work (lifecycle). Size: 1.5 agent session(s). Depends on: 5g. Wave 29.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: 11 routes; Node ~2,400 lines.

Vectors: none to record (side branch `plan/harden-next-round-side` at abdb57f75d). This phase only deletes Work verbs (decision 78: delete Work, port none) and names no record-before-delete step or contract path; the native owners it names already hold the behaviour.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §4 T7A-5

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/verbs/state/edit.mjs`
- `src/verbs/state/move.mjs`
- `src/state/`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/direct/`
- `test/cli/`
- `test/state/`
- `test/rust-host/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5h.md`
- `packages/host-runtime/contracts/command-manifest.json`
- `plugins/fgOS/skills/ask/`
- `plugins/fgOS/skills/answer/`
- `plugins/fgOS/skills/move/`
- `plugins/fgOS/skills/cleanup-loop/`
- `plugins/fgOS/skills/cleanup-next/`
- `plugins/fgOS/skills/retro-loop/`
- `plugins/fgOS/skills/retro-next/`

## Steps

1. Delete `move`, `edit`, `resolve-park-reason`, `ask`, `answer`, `handoff`, `handoff-return`, `decision`, `report`, `retrospective`, `cleanup` and the files of T7A-5 (`step-fsm`, `handoff`, pools, `retrospective-doors`, `awaiting-context`).
2. Status edits are owned by `fgos-work-item` transitions tests; ask/answer by `packages/questions/rust/tests/store_usecases.rs`; name them in the commit.
3. Delete the hand-written plugin skills that only wrap the verbs this phase deletes (ask, answer, move, cleanup, retrospective): `ask`, `answer`, `move`, `cleanup-loop`, `cleanup-next`, `retro-loop`, `retro-next` under `plugins/fgOS/skills/` (recorded by 5a; the plugin mirror never writes or removes them).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm test`
- run-one `test/rust-host/command-routes.test.mjs test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
