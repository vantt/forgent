# Phase 5i: Work read verbs, views and Work doctor rows deleted; worker-slot row native

Status: done.

Close note: the ten read verbs, `src/verbs/state/read.mjs`, the view computations only they used (the graph metrics, what-if, stale advisories, schedule, cursor, awaiting context, the merge re-check, priority formula, item trace), the three Work doctor rows and the nine plugin skills are deleted. `worker-slots-ceiling-usable` was already native and has no Node twin. What stays for the phases that own it: `approve`, `sync-root`, `merge`, `rebuild` and the Work store core, with `frontier.mjs`, `graph-harness.mjs`, `impact.mjs` and what is left of `graph-metrics.mjs`, which the merge verbs still read. Legacy tests that read state back through `list` or `show` now read the store module or run `rebuild` or `merge list`.

Layer: T7 Work (reads and doctor). Size: 1.5 agent session(s). Depends on: 5h. Wave 30.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: 10 routes; bridged doctor rows −3 (the fourth, `worker-slots-ceiling-usable`, went native on the side branch); Node ~2,860 lines.

Vectors recorded on side branch `plan/harden-next-round-side` at abdb57f75d, for the one port of this phase (step 2,
`worker-slots-ceiling-usable`). The phase names no contract path, so they stay here; the Rust row and its test
reproduce them. Node row `checkWorkerSlotsCeiling` (`src/setup/registrations.mjs`), run through the test runner with
`workerSlots.ceiling` set in a throwaway machine (global) file:

| `workerSlots.ceiling` in the machine file | passed | message |
|---|---|---|
| unset (standard) | true | `workerSlots.ceiling = 4 worker seat(s) per machine` |
| `6` | true | `workerSlots.ceiling = 6 worker seat(s) per machine` |
| `0` | false | `config-schema global:config.yaml:5:5 workerSlots.ceiling (minimum)` |
| `-1` | false | `config-schema global:config.yaml:5:5 workerSlots.ceiling (minimum)` |
| `null` | false | `config-schema global:config.yaml:5:5 workerSlots.ceiling (type)` |
| `2.5` | false | `config-schema global:config.yaml:5:5 workerSlots.ceiling (type)` |
| `"3"` | false | `config-schema global:config.yaml:5:5 workerSlots.ceiling (type)` |

The config door refuses every bad value before the row's own positive-integer branch runs (schema `minimum: 1`,
`type: integer`), so that branch's message (`... is not a usable seat count -- expected a positive integer ...`) is
unreachable through the snapshot; the Rust row needs only the pass message and the config refusal.

Done ahead of 5h on the side branch: `worker-slots-ceiling-usable` is judged in
`apps/fgos/src/wiring/doctor/supervision.rs` (`rust:supervision`), its test replays the seven rows above, and the
Node body, its registration and its three Node tests are gone (owner now
`doctor::supervision::tests::the_seat_ceiling_row_gives_the_answers_the_node_row_gave_for_each_machine_value`).
It reads the config door's snapshot, not `required_capacity`, because that helper drops the refusal text the rows
carry. What remains of step 2 for 5i is the three Work rows.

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
