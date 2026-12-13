# Phase 4: Confined worker regenerate chain and plan-footprint writes

Waits on owner question 3 (`reports/question-3.json`). Serves acceptance criteria 11 and 12 (13 is its live
follow-up). Closes row `p-yncm5wec4t`.

## Inputs

- `plan.md` (Outcome, criteria 11-13); `docs/platform/agent-confinement/spec.md` sections 7-9 (one door, policy,
  seat target 9.5); `docs/platform/runner/spec.md` section on the execution core and dispatch.
- `land.regenerate` in `.fgos/config.yaml` (read with `fgos config get land.regenerate --json`; never copy the
  command into code: read it through the config door at run time).
- The run door: `apps/fgos/src/wiring/run.rs`, `apps/fgos/src/wiring/unit_run_host/`,
  `packages/execution/engine/src/unit_run/` (start, record, verify, partial writes), the seat policy
  `packages/execution/engine/src/confinement/policy/`, and how `--writes` and `--plan` reach the seat
  (`rg -n "writes" packages/execution/engine/src/unit_run packages/execution/engine/src/confinement/policy`).
- The plan's effective footprint reader: `fgos_supervision::portfolio::effective_footprint` (spec 4.2).
- Reports that name the refusals: `plans/261125-2137-domain-agnostic-item-component/reports/phase-01-rename-authority-row.md`,
  `.../phase-02-phase-size-warning.md`; row `p-yncm5wec4t`.
- `runner.confinement` in `core/config-schema/runner.schema.yaml` (`seatTarget` is the precedent).

## Files this phase may write

`packages/execution/engine/src/unit_run/**`, `packages/execution/engine/src/confinement/policy/**`,
`packages/execution/engine/tests/unit_run.rs`, `packages/execution/engine/tests/confinement_policy.rs`,
`apps/fgos/src/wiring/run.rs`, `apps/fgos/src/wiring/unit_run_host/**`, `packages/agent-context-engine/rust/src/**`,
`packages/agent-context-engine/rust/tests/**`, `core/config-schema/runner.schema.yaml`,
`core/config-standard/runner.yaml`, `docs/platform/agent-confinement/spec.md`, `domains/coding/AGENTS.md`,
`domains/coding/task-specs/implement-item.md`.

## Steps

1. Reproduce, before any change, each refusal of the chain inside a real confined seat on a fresh linked worktree of
   main (one read-only `fgos run` unit whose prompt runs each command of `land.regenerate.run` in turn and reports the
   exact error): `cargo fmt --all`, `npm run build:skills` (agent permission and `rule-owner-unknown`),
   `node scripts/export-command-selectors.mjs`, `node scripts/git-one-door-scan.mjs --root . --write-census`,
   `fgos authority render`. Also reproduce `npm run build:skills` in a fresh linked worktree outside any seat
   (`p-yncm5wec4t`). Write `reports/` with the convention name (`fgos convention path --kind report`): command, refusal
   code and line, owning door.
2. Fix `rule-owner-unknown` in a linked worktree at its cause (the owner registry reads a file a fresh worktree lacks;
   read it from the tracked model instead); add the owning test in `packages/agent-context-engine/rust/tests/`.
   If the cause is outside this footprint, record it in the report and ask the lead to widen.
3. Config: `runner.confinement.regenerateChain` and `runner.confinement.planFootprintWrites` (booleans, standard
   `false`, `@fgos:doc` and `@fgos:why` naming owner question 3). Both sit under the protected `runner.confinement`.
4. `regenerateChain`: the seat policy, when true, lets the worker run exactly the `land.regenerate.run` string of the
   effective config (the agent CLI allow entry and any host read the commands need, such as the tracked authority
   model); nothing else is added. Fix each refusal step 1 found at its owning door; add no wrapper script.
5. `planFootprintWrites`: when true and the run carries `--plan <dir>`, the run door binds the plan's effective
   footprint writable instead of only `--writes` (still never outside it); at settle, the changed paths outside
   `--writes` are written into the run result as `selfWidened` (sorted, repo-relative) and shown in the ticket the lead
   reads. A run without `--plan`, or with the switch false, is unchanged.
6. Tests: `packages/execution/engine/tests/confinement_policy.rs` (with `regenerateChain` the policy allows the
   configured command and nothing more; without it, as today), `packages/execution/engine/tests/unit_run.rs`
   (criterion 11: B inside the footprint written and recorded; outside refused; switch off refused).
7. Docs: `agent-confinement/spec.md` gains the two switches; `domains/coding/AGENTS.md` land-ready close step says the
   worker runs `land.regenerate.run` itself when `runner.confinement.regenerateChain` is on;
   `domains/coding/task-specs/implement-item.md`: never hand-edit a file in `land.regenerate.files`, run the chain
   (only the generated-files paragraph; the verify paragraph belongs to sibling `narrow-test-evidence`).
8. Run the land-ready close step; commit.

## Verify

`cargo test -p fgos-execution-engine --test unit_run --test confinement_policy`, the agent-context-engine test named in
step 2, `cargo test -p fgos-config`; then in a fresh linked worktree of the phase branch `npm run build:skills` exits 0
and `git status --porcelain` is empty. Land with `fgos land <branch>`.

## Rollback

Revert the land commit. Without the revert, both switches false (the standard) restore today's seat.
