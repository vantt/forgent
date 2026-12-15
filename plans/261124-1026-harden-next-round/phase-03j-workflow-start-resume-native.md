# Phase 3j: Workflow start and resume native; src/workflow deleted but the kernel trio

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T6 Workflow. Size: 2 agent session(s). Depends on: 3i. Wave 23.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: route `workflow` (all); Node ~4,300 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §4 W5c, §5.2
- src/workflow/** (what is left)
- bin/fgos.mjs workflow case and the discover/plan branches

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/workflow/rust/src/start.rs`
- `packages/workflow/rust/src/proposer.rs`
- `packages/workflow/rust/src/handoff.rs`
- `apps/fgos/src/wiring/workflow.rs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `src/workflow/`
- `src/verbs/state/read.mjs`
- `test/workflow/`
- `test/cli/fgos-workflow.test.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-3j.md`
- `packages/host-runtime/contracts/command-manifest.json`

## Steps

1. Port start and resume, the Playbook proposer and the unit hand-off; run units through `HostUnitRun::run_unit` in-process and detached advance through `fgos-process`.
2. Make `workflow` native (all sub-verbs); delete `workflow operations` (D-R15) and its use case in `src/verbs/state/read.mjs` (the gate plan has landed its `read.mjs` edits by now).
3. Delete every `src/workflow` file except the kernel trio still used by the runner (`definition.mjs`, `guide-schema.mjs`, `steps.mjs`, plus `run-timeout`, `outcome`, `legacy-seat-read`: T7 debt, deleted in 5n).
4. Keep `test/cli/fgos-workflow.test.mjs`, `fgos-case-doors.test.mjs`, `dir-differs-from-cwd.test.mjs` as wiring proofs; move the rest to Rust tests.
5. Add one `changelog.d/261214-2000-harden-<phase>.md` fragment.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test --workspace`
- run-one `test/cli/fgos-workflow.test.mjs test/cli/fgos-case-doors.test.mjs test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. The detached advance log path is unchanged.

## Progress

- Session 1 (552b275f0c, 6a4acd44f1): `start.rs`, `handoff.rs`, `proposer.rs`; `workflow_advance.rs` (the proposer's
  host); `workflow answer --foreground` advances in process.
- Session 2, steps 1-2: `apps/fgos/src/wiring/workflow_start.rs` serves `workflow start` and `resume` (one file beside
  `workflow.rs`, which was already 1,200 lines: a footprint addition like `workflow_advance.rs`); every detached advance
  (start, answer, resume) spawns the host's own `workflow resume <id> --foreground` (`spawn_advance`). `workflow` is
  `route_kind: native` (operation `workflow.read`); `workflow operations` and `workflowUseCase` are deleted (D-R15);
  `discover`/`plan` on a bound item ask the host (`workflow status|resume --json`, Q3 option a). Door rows declare the
  proposer's checkout, run-unit and ledger-create sites; the recovery branch suffix reads `fgos_process::random`.
- Session 3, steps 3-5 (done): `src/workflow` holds only the kernel trio (`definition`, `guide-schema`, `steps`).
  The admission half of the peer is gone (`PeerAdmission`, the six operations, `RunPort::Caller`, the run-unit route's
  `admission: true`, `serveAdmissionPeer`, the door row `case admission crosses the process boundary only through the
  peer protocol`). Deviation: `unit_run/peer.rs` and `contracts/admission-peer/` stay, cut down to the run-unit caller
  channel. A `run-unit` process still tells its Node caller (the T7 runner: `work-dispatch`, `fanout-batch`,
  `operation-choice`) `unitRunCreated` and `caseAdmitted`, and the channel's reader thread is what notices a caller
  that went away. Node acknowledges with `answerEventLine`. The channel goes with the last Node caller (T7).
- Retired Node tests and their owners. Rust: `packages/workflow/rust/tests/definition.rs` (live catalog, 13 tests),
  `proposer.rs` (every shipped playbook against `test/fixtures/workflow/playbook-observable-order.json`),
  `case_state.rs` (close, runtime, bindings, inherit, digests, ledger reads, lock, legacy `refused`, handoff; 34
  tests), `apps/fgos/tests/workflow_verbs.rs` (host start, resume, answer, gate, close and refusals; 25 tests),
  `workflow_start.rs` unit tests (seat evidence), and the existing vector replays. Kept and repointed at the host:
  `fgos-case-doors`, `dir-differs-from-cwd`, `fgos-workflow-propose`, `e2e-consumer-noncoding`,
  `work-path-case-admission`, `driver-rununit`, `terminal-fallback`, `guide-schema` (kernel validator), and
  `core-workflow-seats` (the dry-bind through the seat-binding client only). Behaviour removed: the admission peer
  protocol, Node loader and store internals, and the `assertPreferNamesRegisteredExecutors` fixture helper.
- Port bugs the new host tests found, both fixed: seat preflight asked `serve_on("dryBind")` instead of `dry-bind`,
  so a `--seats` start was never dry-bound; and the detached advance wrote its result envelope into `advance.log`.
- Not covered by a new proof: a persona's pinned text reaching a second panel round, resume custody with a kept
  predecessor (units-runner 471), and roles and seat counts per round in the observable-order baseline. These need
  the pattern engine, not a fake.
- The two spec lines naming `workflow operations` are fixed here, ahead of 3k.
