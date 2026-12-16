# Phase 3i: Native admission; the admission peer goes

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T6 Workflow. Size: 1.5 agent session(s). Depends on: 3h. Wave 22.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: route `workflow gate`; the run.rs bridge; Node ~1,117 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §4 W5b
- src/workflow/{case-admission,case-admission-port,case-frame,case-inherit,case-gate,admission-peer}.mjs
- apps/fgos/src/wiring/run.rs (PEER_MODULE)
- packages/execution/engine/src/unit_run/peer.rs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/workflow/rust/src/admission/`
- `packages/workflow/rust/src/inherit.rs`
- `packages/workflow/rust/src/gate.rs`
- `packages/workflow/rust/tests/admission.rs`
- `apps/fgos/src/wiring/run.rs`
- `apps/fgos/src/wiring/execution_routes.rs`
- `packages/execution/engine/src/unit_run/peer.rs`
- `packages/execution/engine/src/unit_run/mod.rs`
- `packages/execution/engine/tests/unit_run.rs`
- `packages/execution/contracts/admission-peer/`
- `src/native/execution-door.mjs`
- `src/runner/work-dispatch.mjs`
- `src/runner/fanout-batch.mjs`
- `src/runner/operation-choice.mjs`
- `packages/component-authority/model/doors/case-admission-crosses-the-process-boundary-only-through-the-peer-protocol.yaml`
- `test/workflow/`

## Steps

1. Port admission (rules, port, frame), inherit and the gate into the crate, consent through `admission/consent.rs` as the gate plan left it.
2. Call admission in-process from `run.rs`; delete `peer.rs`, the admission-peer contract, `serveAdmissionPeer` and the port plumbing in `execution-door.mjs`, and the peer import in three runner files.
3. Delete the door row `case-admission-crosses-the-process-boundary-only-through-the-peer-protocol`; move tests to `tests/admission.rs` and an in-process port fake in `engine/tests/unit_run.rs`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-workflow -p fgos-execution-engine -p fgos`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Lands with 3h and 3j.

## Moved to 3j

The admission peer itself (`engine/src/unit_run/peer.rs`, the admission-peer contract, `serveAdmissionPeer`, the
`run-unit` route's `admission: true` channel and the door row) stays until 3j: its last caller is the Node Playbook
proposer (`src/workflow/runner.mjs`), which holds the case's advance and serves its own port, and goes with the start
and resume port. 3i removed every other caller: `fgos run`, the probes, `workflow gate` and the Work runner's
`run-unit` calls (`admission: { root }`) ask `packages/workflow/rust/src/admission/port.rs` in process;
`src/workflow/admission-peer.mjs`, `case-gate.mjs` and the `custody` route op are deleted. `case-frame.mjs`,
`case-admission.mjs` and `case-admission-port.mjs` go in 3j with their last callers (case-start, case-verbs, runner).
