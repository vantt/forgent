# Phase 8: Tier-5 model rows and specs

Capability: `code:implement`. Wave 3, after phases 1-7 (the specs describe the final code; `executor-model.md` after
phase 4). Scan defects DF2, G1-G8; row `p-51f4eb7e`.

## Inputs

- `plan.md` Outcome 8, criterion 8; phases 1-7 reports.
- DF2: `docs/platform/runner/contracts/executor-model.md:8,32,33` call the Node under `src/runner/dispatch` and
  `src/runner/execution` retired, yet `execution/bind.mjs`, `outcome.mjs`, `dispatch/provider-adapter.mjs`,
  `provider-capacity.mjs` and `confinement/*` are live (7107 lines); `docs/platform/runner/spec.md:60-62`.
- `packages/component-authority/model/components.yaml` (find rows by id): G1 agent-confinement paths only `docs/`
  (code in `packages/execution/engine/src/confinement/` and `src/runner/dispatch/confinement/`); G2 runner owns
  `src/runner/` while execution-core owns `src/runner/execution/` and dispatch-transport `src/runner/dispatch/`; G6
  run-result paths only `packages/run-result/` while claim parsing is in `packages/execution/rust/src/run_result/`; G7
  `packages/execution/rust/src/seat_resolver/` under execution-core whose `mustNotOwn` includes seat ranking.
- `layers.yaml:52-53` T5 meaning names three of six components. `contracts.yaml`: six tier-5 "path prefix did not
  cover" notes (709, 741, 773, 805, 1522, 1531 at `1f6b803301`).
- G3/G4: `docs/platform/agent-coordination/spec.md:24,94`; live `CoordinationSession` in
  `packages/execution/engine/src/planning/reconciliation.rs:239` and `apps/fgos/src/wiring/dispatch_subs/recover.rs:341`.
- G5: `docs/platform/seat-binding/spec.md:9` vs plan `261020-2132` still `draft` (landed per the program board).
- G8: `docs/platform/runner/spec.md:16` "Carriage only"; it is also the declared spec of dispatch-transport and
  run-result.
- p-51f4eb7e: `docs/platform/runner/contracts/routing-handoff.md` has no version token;
  `docs/platform/architecture-map.md:678` says CTR006 `designed`; `assignment_runner/legality.rs:10` implements its
  trust boundary.
- Tier 4's stale pointers: `src/runner/dispatch/assignment-layout.mjs:3` (comment names
  `fgos-execution::assignment_layout`, now in run-supervisor), `docs/platform/runner/spec.md:227`.

## Files it may write

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/contracts.yaml`,
`packages/component-authority/model/layers.yaml`, `docs/platform/runner/spec.md`,
`docs/platform/runner/contracts/executor-model.md`, `docs/platform/seat-binding/spec.md`,
`docs/platform/agent-coordination/spec.md`, `docs/platform/runner/contracts/routing-handoff.md`,
`docs/platform/architecture-map.md`, `src/runner/dispatch/assignment-layout.mjs` (the comment only), and its report.

## Steps

1. Model: agent-confinement's paths add its two code directories (nested under their owners the way launch-gate
   nests under run-supervisor); runner's paths stop claiming `src/runner/execution/` and `src/runner/dispatch/`;
   run-result's paths add `packages/execution/rust/src/run_result/`; `T5-execution` names its six components; drop
   the six stale notes. Use `fgos authority declare update` where it serves. Read `seat_resolver` and record whether
   it ranks; if it does, open a row with `fgos backlog add` (non-goal here).
2. Specs: the executor-model and runner specs name the live Node files as live and the Rust that replaced the rest;
   the runner spec's Implementation line says what is built; the seat-binding spec matches main; the
   agent-coordination spec names where `CoordinationSession` lives now.
3. Give `routing-handoff.md` a version token and set CTR006 in the architecture map to built, citing
   `legality.rs`. Fix the two stale layout pointers.

## Verify

`node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`; the checks of criterion 8. Pass
condition: criterion 8.

## Rollback

Revert the phase's merge commit.
