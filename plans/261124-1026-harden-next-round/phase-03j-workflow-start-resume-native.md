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
- Left for the next session: steps 3-5 below (Node `src/workflow` deletion, admission peer, test moves). The two spec
  lines naming `workflow operations` (`docs/platform/workflow/spec.md:446`, `docs/platform/work-state/spec.md:358`) are
  3k's doc edit.
