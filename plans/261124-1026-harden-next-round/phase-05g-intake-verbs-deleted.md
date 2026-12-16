# Phase 5g: Intake verbs deleted: add, submit, discover, plan

Status: done.

Close note (2026-12-16). Deleted: the arms `add`, `submit`, `discover` and `plan` of `bin/fgos.mjs` with the helpers only they used, all of `src/intake/` (`classify`, `discovery`, `plan`, `plan-verdict-from-plan-md`, `verify-pattern-check`), `src/verbs/state/step.mjs`, and `src/runner/operation-choice.mjs`, which phase 5d left here because the step use case was its last caller. Their routes, manifest entries and component model rows went with them, and so did the eight plugin skills. The gateway's `POST /v1/work` and the MCP function `submit_work` called `fgos submit` and are deleted (phase 5b left them for this phase). Retired tests are all for removed behaviour; items are owned by `apps/fgos/tests/backlog_door.rs` and `backlog_add.rs`. Tests of surviving behaviour that used `add` or `submit` as a fixture step now seed through the store door (`addOk`) or run on `rebuild`, the mutating store verb that stays.

Left open, outside this phase's footprint:

- Closed by commit `0edcd7f75c`: `fgos knowledge handoff --request <id>` accepted only an item added by a `work.add` event, which no verb writes any more. The host now resolves the request against the rows of the work-item record as well (`apps/fgos/src/wiring/knowledge.rs`, through `backlog_host::row_ids`), and step 8 of `core/skills/_shared/write-door.md` names `fgos backlog add`. Still open from it: the Work store's cleanup gate (`src/state/cleanup-harness.mjs`) sees only that store's items, so it does not accept a handoff whose request is a backlog row; it goes with the gate when the Work store's lifecycle verbs are deleted.
- `test/report/context-render.test.mjs` keeps its CLI cases of the already deleted `context-render` verb; they seed with `fgos add` and go with the knowledge report files.
- Documents under `docs/platform/` still name `src/intake/` and `src/runner/operation-choice.mjs`.

Layer: T7 Work (intake). Size: 1 agent session(s). Depends on: 5f. Wave 28.

Retires: routes `add`, `submit`, `discover`, `plan`; Node ~1,980 lines.

Vectors: none to record (side branch `plan/harden-next-round-side` at abdb57f75d). This phase only deletes Work verbs (decision 78: delete Work, port none) and names no record-before-delete step or contract path; the native owners it names already hold the behaviour.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §2, §4 T7A-4
- src/intake/** (minus files the gate plan deleted or owns)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/intake/`
- `src/verbs/state/step.mjs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/intake/`
- `test/cli/`
- `test/direct/`
- `test/parity/`
- `test/state/`
- `test/rust-host/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5g.md`
- `packages/host-runtime/contracts/command-manifest.json`
- `plugins/fgOS/skills/submit/`
- `plugins/fgOS/skills/discover/`
- `plugins/fgOS/skills/discover-loop/`
- `plugins/fgOS/skills/discover-next/`
- `plugins/fgOS/skills/plan/`
- `plugins/fgOS/skills/plan-loop/`
- `plugins/fgOS/skills/plan-next/`
- `plugins/fgOS/skills/coding-shape-distill/`

## Steps

1. Delete `add`, `submit`, `discover`, `plan` with `src/intake/{discovery,plan,plan-verdict-from-plan-md,verify-pattern-check}.mjs` and `src/verbs/state/step.mjs`; `classify.mjs` and `risk-keywords.mjs` go here only if the gate plan left them caller-less.
2. Drop their rows in `test/rust-host/fixtures/store-declaration-vectors.json`; regenerate `test/rust-host/vectors/envelope/version.json`.
3. Retire tests (items are owned by `apps/fgos/tests/backlog_door.rs`, `backlog_add.rs`); `changelog.d/` per Q-A default (a).
4. Delete the hand-written plugin skills that only wrap the verbs this phase deletes (submit, discover, plan): `submit`, `discover`, `discover-loop`, `discover-next`, `plan`, `plan-loop`, `plan-next`, `coding-shape-distill` under `plugins/fgOS/skills/` (recorded by 5a; the plugin mirror never writes or removes them).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm test`
- run-one `test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Work events stay readable.
