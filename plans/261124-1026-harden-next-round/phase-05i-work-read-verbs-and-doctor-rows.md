# Phase 5i: Work read verbs, views and Work doctor rows deleted; worker-slot row native

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (reads and doctor). Size: 1.5 agent session(s). Depends on: 5h. Wave 30.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: 10 routes; bridged doctor rows −4; Node ~2,860 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §4 T7A-6
- reports/phase-00-inventory-t7-runner.md §4 S5
- set C `261205-2218` phase 7 (frontier, priority-formula, impact, graph-harness)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/verbs/state/read.mjs`
- `src/state/`
- `src/setup/registrations.mjs`
- `packages/distribution/contracts/doctor-registry.v1.json`
- `apps/fgos/src/wiring/doctor/supervision.rs`
- `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`
- `scripts/verify-fanout-overlap.mjs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml`
- `test/direct/`
- `test/cli/`
- `test/state/`
- `test/setup/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5i.md`
- `packages/host-runtime/contracts/command-manifest.json`
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`
- `plugins/fgOS/skills/list/`
- `plugins/fgOS/skills/show/`
- `plugins/fgOS/skills/ready/`
- `plugins/fgOS/skills/graph/`
- `plugins/fgOS/skills/stale/`
- `plugins/fgOS/skills/triage/`
- `plugins/fgOS/skills/rollup/`
- `plugins/fgOS/skills/conflicts/`
- `plugins/fgOS/skills/goal/`

## Steps

1. Delete `list`, `show`, `ready`, `graph`, `stale`, `conflicts`, `recheck-blocked`, `schedule`, `triage`, `rollup`, `read.mjs` and the view computations; `backlog query` owns order, ready, what-if, stale-blocked, top-unblock.
2. Delete the Work doctor rows `work-classification-vocabulary`, `work-step-vocabulary`, `work-recorded-conflicts`; port `worker-slots-ceiling-usable` to `apps/fgos/src/wiring/doctor/supervision.rs` (`rust:supervision`, reuses `required_capacity`).
3. Update `footprint-write-scope-overlap-rule.yaml` (overlap owned by `packages/write-scope`) and the doctor how-to.
4. Delete the hand-written plugin skills that only wrap the verbs this phase deletes (list, show, ready, graph, stale, triage, rollup, conflicts; `fgos goal` is already gone): `list`, `show`, `ready`, `graph`, `stale`, `triage`, `rollup`, `conflicts`, `goal` under `plugins/fgOS/skills/` (recorded by 5a; the plugin mirror never writes or removes them).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm test`
- `cargo test -p fgos -p fgos-distribution`
- `fgos authority check --all`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
