# Phase 5d: Runner engine and take, pick, return, unclaim deleted

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (runner). Size: 1.5 agent session(s). Depends on: 3k, 4h, 5a, 5b. Wave 25.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `take`, `pick`, `return`, `unclaim`; `fgos-runner`.

Vectors: none to record (side branch `plan/harden-next-round-side` at 5b7f89e5bc). This phase only deletes Work verbs (decision 78: delete Work, port none) and names no record-before-delete step or contract path; the native owners it names already hold the behaviour.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-runner.md §4 S1, §5
- set B `261205-1429` phase 8 (what it deletes)
- src/runner/{loop,claim-port,work-dispatch,operation-choice,fanout-batch}.mjs
- bin/fgos-runner.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/runner/`
- `bin/fgos-runner.mjs`
- `src/state/runtime-coordination.mjs`
- `core/skills/fgos-fanout/`
- `src/cli/command-registry.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `bin/fgos.mjs`
- `package.json`
- `test/runner/`
- `test/cli/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5d.md`
- `core/task-specs/fgos-fanout.md`
- `packages/host-runtime/contracts/command-manifest.json`
- `plugins/fgOS/skills/deliver/`
- `plugins/fgOS/skills/pick/`
- `plugins/fgOS/skills/return/`
- `plugins/fgOS/skills/terminal/`
- `plugins/fgOS/skills/terminal-close/`

## Steps

1. Delete `take`, `pick`, `return`, `unclaim` (superseded by `backlog claim|set`, `worktree`), the runner engine and `bin/fgos-runner.mjs`, and `runtime-coordination.mjs`; move `fanout-batch` users in `core/skills/fgos-fanout/` to the native doors.
2. Drop `fgos-runner` from `package.json` `bin`.
3. Retire tests whose behaviour is removed; name the native owners (`apps/fgos/tests/backlog_door.rs`, worktree tests).
4. One `changelog.d/` fragment naming each removed verb and its native door.
5. Delete the hand-written plugin skills that only wrap the verbs this phase deletes (pick, take, return): `deliver`, `pick`, `return`, `terminal`, `terminal-close` under `plugins/fgOS/skills/` (recorded by 5a; the plugin mirror never writes or removes them).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm test`
- `cargo test --workspace`
- run-one `test/architecture.test.mjs test/rust-host/command-routes.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. `.fgos/runtime/claims/` is left on disk.
