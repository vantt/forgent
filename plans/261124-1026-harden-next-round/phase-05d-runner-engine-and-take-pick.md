# Phase 5d: Runner engine and take, pick, return, unclaim deleted

Park lifted: the gate door plan landed (`df51633bb5`).

Layer: T7 Work (runner). Size: 1.5 agent session(s). Depends on: 3k, 4h, 5a, 5b. Wave 25.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `take`, `pick`, `return`, `unclaim`; `fgos-runner`.

Vectors: none to record (side branch `plan/harden-next-round-side` at abdb57f75d). This phase only deletes Work verbs (decision 78: delete Work, port none) and names no record-before-delete step or contract path; the native owners it names already hold the behaviour.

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

## Close (2026-12-15)

Status: done. The gate door plan landed (`df51633bb5` is an ancestor of the branch), so the park lifted.

- Deleted: the `take`, `pick`, `return` and `unclaim` arms of `bin/fgos.mjs` and every helper and import only they
  used; `bin/fgos-runner.mjs`; `src/runner/{loop,fanout-batch,recovery,root-affinity,write-queue,frozen-judge}.mjs`;
  `src/holder-lock/format-lock-duration.mjs` (3355 Node lines). The release no longer stages `bin/fgos-runner.mjs`
  nor names `entries.fgosRunner`; `package.json` has no `fgos-runner` bin; the workspace launchers are `fgos` and
  `fgos.cmd`, and `write_workspace_shims` removes an `fgos-runner` pair an older release left
  (`packages/distribution/rust/src/shim.rs`, `RETIRED_SHIMS`). The dev shell helper defines only `fgos`; the herdr
  cockpit's runner-loop pane is a human-door pane. `core/skills/fgos-fanout/` and its task spec are retired (parallel
  units run through `fgos workflow start --units`), with the five plugin wrapper skills.
- Adjusted against the current code (main moved since the phase was written):
  - Kept `claim-port.mjs`, `claim-liveness.mjs`, `anti-loop.mjs`: the CLI test harness (`takeOk`/`pickOk`) still claims
    through them for the remaining Work verbs' tests; they go with the last of those verbs (5h).
  - Kept `src/state/runtime-coordination.mjs`: `src/state/store.mjs` imports it; it goes with the store (5m).
  - Kept `src/runner/execution/bind.mjs` and `src/seat-binding/client.mjs` (5n), `src/runner/worker-log.mjs`
    (`core/skills/_shared/executor-dispatch-fallback.md` tells agents to call `appendWorkerLog`),
    `src/runner/operation-choice.mjs` (`src/intake/step.mjs`, 5g) and `src/runner/work-dispatch.mjs` (the doctor
    bridge's `work-dispatch-hint` route behind `dispatch decide --work`).
  - `scripts/event-store/v-spawn-bench.mjs` still names take/return; it is the event-store bench of row p-4cwsrjwf5f
    and goes with the store (5m).
  - `fgos-fanout` was retired rather than moved onto native doors: every step it ran (`pick`, `approve`) is deleted by
    5d/5f and `fgos workflow start --units` already runs parallel units.
  - Footprint widened: `scripts/{build-rust-distribution.mjs,fgos-shell-integration.sh,herdr-cockpit.sh,ci-external-consumer.ps1}`,
    `packages/distribution/rust/src/shim.rs`, `package-lock.json`, `README.md`, the runner, packaging and how-to docs,
    `docs/reading-map.md`, `core/agents/fgos-placeholder.yaml` with its golden and projection, the coding implement
    reference, the component-authority model (doors, contracts, exceptions) and its renders, the git census,
    `test/rust-host/fixtures/store-declaration-vectors.json`, `test/helpers/packaged-definitions.mjs`, and the test files
    under `test/{e2e,direct,intake,util,scripts,rust-host,verbs}/` named below.
  - `contracts.yaml` gained the rows the model check asked for that earlier commits on this branch had left out
    (`knowledge-resolver-vectors.v1`, `knowledge-verbs-vectors.v1`, `decision-question-vectors.v1`).
- Retired tests (behaviour removed unless an owner is named): `test/runner/loop/`, `test/runner/{fanout-batch-runner-commit,
  frozen-judge,lock,loop-rununit,loop,recovery,root-affinity,write-queue,dispatch-production-call-sites}.test.mjs`,
  `test/util/format-lock-duration.test.mjs`, `test/e2e/{domain-aware-stage-literals,pr-gate,runner-loop,self-improve-loop,
  synthetic-domain,compound-learn-lifecycle}.test.mjs`, `test/cli/{fgos-claim,fgos-claim-2,fgos-return,
  fgos-return-quoted-paths,take-pick-claim-eligibility}.test.mjs`; the loop `runOnce` cases of `operation-choice.test.mjs`,
  the `resolveAction` asserts of `spawn-worker.test.mjs`, the loop re-export case of `intake/discovery.test.mjs`, the
  unclaim cases of `claim-port.test.mjs` (plan and discussion claims: `apps/fgos/tests/backlog_door.rs`), the take-based
  cases of `fgos-iron-law-gate`, `direct/fgos-merge`, `fgos-read-5`, `fixture-marketing-domain`, `approve` and
  `approve-leaf-and-worktree`, the runner-shim cases of the release, fgctl and shell-integration tests (the `fgos`
  launcher cases there and `shim::tests` own what stays), and the `return` row of the store-declaration vectors.
