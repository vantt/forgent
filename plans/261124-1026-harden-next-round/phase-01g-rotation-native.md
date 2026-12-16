# Phase 1g: Rotation native; the payload bridge of the run supervisor goes

Layer: T2–T3 session. Size: 1.5 agent session(s). Depends on: 1f. Wave 8.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: route `session rotate`; the Rust→Node bridge of run-supervisor; Node ~3,000 lines (with the files 1f left).

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §4 E3
- src/session-host/head-start.mjs (rotation half), src/session-host/head-request.mjs (rest)
- src/session-rotation/{rotate,handoff-store}.mjs
- packages/session-host/rust/src/rotation/handoff.rs (reader)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/session-host/rust/src/rotation/`
- `packages/session-host/rust/tests/rotation.rs`
- `packages/session-host/contracts/rotation-files.v1.json`
- `apps/fgos/src/wiring/head_session/rotate.rs`
- `packages/run-supervisor/rust/src/head_request.rs`
- `packages/run-supervisor/rust/src/attempt_step.rs`
- `packages/holder-lock/contracts/lock-registry.v1.json`
- `src/session-rotation/`
- `test/session-rotation/`
- `test/session-host/head-rotation.test.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-1g.md`
- `src/session-host/`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `test/architecture.test.mjs`
- `test/session-host/`

## Steps

1. Add the rotation request checks and the executor to `packages/session-host/rust/src/rotation/` (the handoff writer is already there: 1f added `rotation/handoff_writer.rs` for the sleep path of `session stop`; reuse it); wire `session rotate|answered|restore` in `apps/fgos/src/wiring/head_session/rotate.rs`.
2. Answer natively in `head_request.rs` the relay frames `session rotate|answered|restore` and `session start|stop` (the secretary and supervisor `policy: node` rows, `head-permissions.v1.json:93-94`), with `stopVerb`'s rules as vectors: a coordinator stops only head personas (`stop-target-not-head`); anyone else only its own role, a plan head, or the asker of an answered question (`head-request.mjs:893-917`); `startTicket`/`claimsItem` (`:299-323`).
3. A test walks `head-permissions.v1.json` and fails on any `policy: node` row without a native arm; only then delete `ENTRY` and the `exec_payload` call (and in `attempt_step.rs` if it has no other user; `attempt_step.rs:151` reads `components.legacyNode.root` and stays until 5q).
4. Keep every lineage file byte-compatible (`placement.json`, `latest.json`, handoff `.md`, `rotation.json`, `request-*.json`, `answered.json`, `stop-trace.jsonl`, `rotation.log`); name the writer in `rotation-files.v1.json` and the lock owner in `lock-registry.v1.json`.
5. Delete `head-request.mjs`, the seven files 1f made unused (`head-start`, `head-stop`, `head-list`, `head-plan`, `head-grants`, `client`, `head-request-client`) and all of `src/session-rotation/`, keeping only `start-context.mjs` (4e); remove the `head-start.mjs` and `head-stop.mjs` entries from `packages/component-authority/model/doors/execution-s-node-seam.yaml` (1f step 6, deferred until the files go); update `ARM_STATIC_IMPORTS`; move tests to `packages/session-host/rust/tests/rotation.rs`.
6. Add one `changelog.d/261214-2000-harden-<phase>.md` fragment (session verbs run natively).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-session-host -p fgos-run-supervisor`
- `cargo test -p fgos --test head_session`
- run-one `test/architecture.test.mjs test/rust-host/command-routes.test.mjs`
- `rg -n "exec_payload|head-request.mjs" packages apps` prints nothing

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. A rotation in flight across activation is the risk: fg-server2 lands in a quiet window.
