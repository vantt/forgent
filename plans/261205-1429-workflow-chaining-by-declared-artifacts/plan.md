---
contract: plan-v1
title: "Chain an item's short workflows by declared artifacts through the workflowFor seam in the engine, and retire Work's second engine"
status: ready
priority: P1
blockedBy: []
base: ae5e7dea6e4645469586ce9694adeb28b9aa1015
footprint:
  - plans/261205-1429-workflow-chaining-by-declared-artifacts/**
  - src/workflow/**
  - test/workflow/**
  - domains/coding/**
  - src/state/domain-registry.mjs
  - src/state/work.mjs
  - src/state/step-fsm.mjs
  - src/state/store.mjs
  - src/state/handoff.mjs
  - src/evolve/iron-law.mjs
  - test/node-files-baseline.txt
  - src/state/*-pool.mjs
  - src/runner/**
  - src/intake/**
  - src/verbs/state/**
  - src/cli/command-registry.mjs
  - src/session-host/head-start.mjs
  - src/setup/blind-steps-proven-pools.mjs
  - bin/fgos.mjs
  - bin/fgos-runner.mjs
  - package.json
  - package-lock.json
  - test/state/**
  - test/runner/**
  - test/setup/**
  - test/e2e/**
  - test/session-host/**
  - packages/supervision/**
  - packages/component-authority/model/**
  - packages/host-runtime/contracts/command-manifest.json
  - packages/git/contracts/mutation-census.v1.json
  - apps/fgos/**
  - core/skills/fgos-supervisor/**
  - core/skills/fgos-fanout/**
  - plugins/fgOS/skills/**
  - .agents/skills/**
  - .claude/skills/**
  - docs/platform/workflow/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/runner/**
  - docs/platform/work-state/spec.md
  - docs/reading-map.md
  - docs/reference/dispatch-module-boundaries.md
  - docs/decisions/index.md
  - changelog.d/*
source:
  - plans/discussions/ds-mjoeii6rtx-workflow-chaining/DISCUSSION.md
  - p-xz3rns7o52
created: 2026-12-05
---

# Chain an item's short workflows by declared artifacts

Answers `ds-mjoeii6rtx` (set B of the split of `ds-3in4yb5thk`), settled 2026-12-05 with DB1-DB8. Every
choice below cites the D-ID it honors; none reopens one.

## Outcome

An item's short workflows chain by declared artifacts. Each workflow definition (existing format,
`src/workflow/definition.mjs`) declares its input (an artifact type in a status), its output and its runner
(DB1). Coding runs as six short workflows, `discover`, `shape`, `plan`, `deliver`, `retro`, `cleanup` (DB4);
bugfix is route rows plus a `workType`-keyed variant of the planning decision (DB4, refined by the supervisor
relay below). `workflowFor` in `domains/coding/registry.yaml` is the route table (DB3). The engine's scheduling
projection (`src/workflow/records.mjs`) names the next workflow's runner for one item from set A's record and
that table, and never enters a stage past the item's `ceiling` (DB3, DB5). The supervisor only triggers the
runner, through the existing `workflow-cases` keeper source. The two hard-coded hand-offs (keeper
`discussions` source, `admit_ready`'s lead start) and Work's second engine (`loop.mjs`, `operation-choice.mjs`,
`work-dispatch.mjs`, the four pools, the Work-driven branches of `fgos step` and `fgos discover`,
`work-driver`) are deleted (DB6), after every behaviour they hold is marked present, moved or dropped (DB8).

**Supervisor relay, help event `f51222431450d34f` (owner OK'd passing it on, 2026-12-05).** `feature.yaml` and
`bugfix.yaml` differ in more than route rows: the planning-step decision is `should: [shape-plan,
validate-plan]` for feature and `should: validate-plan`, `mayInstead: [scout-blast-radius, shape-plan]` for
bugfix, and bugfix's purpose adds "cause shown before the edit" (verified by diff on the base commit). The
split `plan` workflow carries this as a `workType`-keyed variant inside the existing definition format; a
separate bugfix file never comes back. This sharpens DB4's "only routes differ" without reopening it: still
one set of six workflows.

## Acceptance criteria

1. [core] Coding runs as six short workflows in `domains/coding/workflows/` (`discover.yaml`, `shape.yaml`,
   `plan.yaml`, `deliver.yaml`, `retro.yaml`, `cleanup.yaml`), each declaring `input`, `output` and `runner`;
   `feature.yaml` and `bugfix.yaml` are gone; bugfix differs only by route rows and the `workType` variant of
   `plan`'s planning decision. Check: `node --test test/workflow/definition.test.mjs
   test/state/domain-registry-compiled.test.mjs` and `ls domains/coding/workflows/` (DB2, DB4).
2. [core] `workflowFor` in `domains/coding/registry.yaml` is filled, keyed by `workType` and input "artifact in
   status", in the guide vocabulary (`should`, `mayInstead`, `listedRoutesOnly`); a one-route row yields a
   record that needs the runner's role, several routes or no row yields a record with no `needs` (judgement
   limited to listed routes, `none` or ask the owner). Check: `node --test test/workflow/records.test.mjs
   test/state/domain-registry.test.mjs` (DB3).
3. [core] The settled discussion → planner and ready plan → lead hand-offs run through the seam; the keeper's
   `discussions` source (`packages/supervision/rust/src/discussion_source.rs`) and `admit_ready`'s
   `start("lead", …)` call are deleted in the same change; admission stays in `admit_ready`. Check:
   `cargo test -p fgos-supervision` and `rg -n "discussion_source|start\(\"lead\"" packages/supervision apps/fgos`
   returns nothing (DB3, DB6; carried `[core]` from `ds-3in4yb5thk`).
4. [core] A stage past the item's `ceiling` is never entered: the projection makes no start record and the
   item shows "stopped at ceiling", with no error and no question. Check: the ceiling case in
   `test/workflow/records.test.mjs` (DB5; carried `[core]` from `ds-3in4yb5thk`).
5. [core] `src/runner/loop.mjs` + `bin/fgos-runner.mjs`, `src/runner/operation-choice.mjs`,
   `src/runner/work-dispatch.mjs`, `src/runner/fanout-batch.mjs`, `src/state/{discover,plan,retro,cleanup}-pool.mjs`,
   the Work-driven branches of `fgos step` and `fgos discover`, and the `work-driver` row in
   `packages/component-authority/model/components.yaml` are deleted, after the harvest report
   `reports/harvest-work-layer.md` marks every behaviour present, moved or dropped. Check: the files are absent,
   `rg -n "work-driver" packages/component-authority/model` returns nothing, and every harvest row has a
   disposition (DB6, DB8).
6. [core] `npm test` and `cargo test --workspace` are green on the integrated tree, via
   `fgos release check --worktree <path>`.
7. [core] `step-fsm.mjs` is retired with the frozen store, in this plan only if it is the last of sets A, B
   and C to finish; otherwise the phase moves to the last one (DB6, cut 3). Check: phase 9's row is `done` or
   `withdrawn` with the receiving plan named in the closing report.

## Non-goals

- The item record, its store and status design (set A, `ds-3in4yb5thk`, plan
  `261125-2137-domain-agnostic-item-component`). This plan reads it through its read port only.
- Which items are pulled, how many, and who writes `ceiling` (set C, `ds-ipvis4jkpc` / work-pull); pool
  ordering (`rankImpact`, deps and lineage readiness) goes there, not here (B9).
- Admission (footprint, budgets, capacity), which stays in `admit_ready`.
- The gateway MCP surface. Any new engine, component or door (owner constraint, round 3).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Workflow definition head keys `input`, `output`, `runner`, and a `workType`-keyed decision variant | `workflow` | Extends the existing definition format (`src/workflow/definition.mjs`, `guide-schema.mjs`); no side mechanism (DB1, DB2). Loading stays under `domain-registry/definition-load`. |
| Six short coding workflow definitions | `workflow` | survivor: `domains/coding/workflows/{discover,shape,plan,deliver,retro,cleanup}.yaml`; retired: `domains/coding/workflows/feature.yaml`, `domains/coding/workflows/bugfix.yaml` (DB4, DB6 cut 2). |
| `workflowFor` route rows keyed by `workType` and input artifact in status | `domain-registry/definition-load` | Fills the existing empty table; old reader `workflowFor[kind]` → name is moved in the same change (L10). |
| Next-workflow selector with the ceiling check, in the scheduling projection | `workflow` | Extends `src/workflow/records.mjs`; record shape unchanged, carried by `supervision/scheduling-record.v1` (`needs.kind: role` for one route, no `needs` for judgement) (DB3, DB5). |
| Planner and lead starts driven by projection records | `supervision` | survivor: `workflow-cases` source; retired: `packages/supervision/rust/src/discussion_source.rs`, the lead start inside `wake.rs` `admit_ready` (DB6 cut 1). |
| Fan-out of parallel units | `workflow` | survivor: `fgos workflow start --units`; retired: `src/runner/fanout-batch.mjs` (B3, planner's call). |
| Work's second engine | `runner` | survivor: the case engine `src/workflow/`; retired: `src/runner/loop.mjs`, `bin/fgos-runner.mjs`, `src/runner/operation-choice.mjs`, `src/runner/work-dispatch.mjs`, the four pools, row `work-driver` (DB6 cut 2). |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Definition format declares input, output, runner and a workType variant](phase-01-definition-in-out-runner.md) | - | src/workflow/definition.mjs, src/workflow/guide-schema.mjs, test/workflow/definition.test.mjs, test/workflow/guide-schema.test.mjs | 1 | ready |
| 2 | [Harvest the Work layer](phase-02-harvest-work-layer.md) | - | plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/harvest-work-layer.md | 1 | ready |
| 3 | [Six short coding workflows](phase-03-six-short-coding-workflows.md) | 1 | domains/coding/workflows/discover.yaml, domains/coding/workflows/shape.yaml, domains/coding/workflows/plan.yaml, domains/coding/workflows/deliver.yaml, domains/coding/workflows/retro.yaml, domains/coding/workflows/cleanup.yaml, domains/coding/compiled.json, test/state/domain-registry-compiled.test.mjs | 2 | ready |
| 4 | [Fan-out through the workflow door](phase-04-fanout-through-workflow-door.md) | 2 | core/skills/fgos-fanout/**, src/runner/fanout-batch.mjs, test/runner/fanout-batch-runner-commit.test.mjs, plugins/fgOS/skills/fgos-fanout/**, .agents/skills/fgos-fanout/**, .claude/skills/fgos-fanout/**, test/node-files-baseline.txt, changelog.d/261205-fanout-through-workflow-door.md | 2 | ready |
| 5 | [Route table in workflowFor](phase-05-route-table.md) | 3 | domains/coding/registry.yaml, domains/coding/compiled.json, src/state/domain-registry.mjs, test/state/domain-registry.test.mjs, test/state/workflow-multiplicity.test.mjs, src/runner/work-dispatch.mjs | 3 | ready |
| 6 | [Seam in the scheduling projection](phase-06-seam-in-projection.md) | 5 | src/workflow/records.mjs, src/workflow/case-verbs.mjs, test/workflow/records.test.mjs | 4 | parked |
| 7 | [Cut 1: hand-offs through the seam](phase-07-cut-1-handoffs.md) | 6 | packages/supervision/**, apps/fgos/**, src/session-host/head-start.mjs, test/session-host/**, packages/git/contracts/mutation-census.v1.json, core/skills/fgos-supervisor/**, plugins/fgOS/skills/fgos-supervisor/**, .agents/skills/fgos-supervisor/**, .claude/skills/fgos-supervisor/**, changelog.d/261205-handoffs-through-workflow-seam.md | 5 | parked |
| 8 | [Cut 2: retire Work's second engine](phase-08-cut-2-retire-work-engine.md) | 3, 4, 7 | src/runner/**, src/workflow/**, test/workflow/**, domains/coding/workflows/**, src/state/*-pool.mjs, src/state/work.mjs, src/intake/**, src/verbs/state/**, src/cli/command-registry.mjs, src/setup/blind-steps-proven-pools.mjs, bin/fgos.mjs, bin/fgos-runner.mjs, package.json, package-lock.json, domains/coding/compiled.json, test/runner/**, test/state/*-pool.test.mjs, test/setup/**, test/e2e/**, packages/component-authority/model/**, packages/host-runtime/contracts/command-manifest.json, docs/reference/dispatch-module-boundaries.md, test/node-files-baseline.txt, changelog.d/261205-retire-work-second-engine.md | 6 | parked |
| 9 | [Cut 3: step-fsm with the frozen store](phase-09-cut-3-step-fsm.md) | 8 | src/state/step-fsm.mjs, src/state/store.mjs, src/state/handoff.mjs, src/evolve/iron-law.mjs, test/state/fsm.test.mjs, test/state/step.test.mjs, test/node-files-baseline.txt, changelog.d/261205-retire-step-fsm.md | 7 | parked |
| 10 | [Docs and decision history](phase-10-docs-and-decisions.md) | 7, 8 | docs/platform/workflow/spec.md, docs/platform/supervision/spec.md, docs/platform/work-state/spec.md, docs/platform/runner/**, docs/reading-map.md, docs/decisions/index.md | 7 | parked |
| 11 | [Integration](phase-11-integration.md) | 10 | plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/integration.md | 8 | parked |

Phases 6-11 are parked on set A's item record read port (`261125-2137-domain-agnostic-item-component`, being
rewritten by `head:planner-ds-3in4yb5thk`): phase 6 reads `workType`, latest artifact and status, and
`ceiling` through it, and everything after depends on phase 6 (hand-off block, "Open points"). Phases 1-5 do
not touch the record and run now. Phase 9 is parked on sets A and C finishing (DB6). Integration (11) does not
wait on 9: cut 3 belongs to whichever of A, B, C finishes last (DB6), so if this plan's phase 10 lands first,
phase 9 is set `withdrawn` here and named in the closing report for that plan.

Overlap checked with `fgos resource-check --plan` on 2026-12-05: `accept (11 units, 0 findings)`; every shared path (1×8, 3×5, 3×8, 4×8, 4×9, 5×8, 6×8, 8×9) is between phases in different waves. Waves are strictly later
than dependencies. `domains/coding/compiled.json` is a hot generated file written by phases 3, 5 and 8 in
waves 2, 3 and 6, each regenerating it with `node scripts/build-domain-registry.mjs`, never by hand.
Rendered skill copies (`.agents/skills`, `plugins/fgOS/skills`, `.claude/skills`) are rebuilt with
`npm run build:skills` by the phase that edits the source skill.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| reality check of each phase branch before land | fgos release check --worktree <phase-worktree> | lead |
| full gate on the integrated tree | fgos release check --worktree <integration-worktree> | lead |
| land each phase branch | fgos land --worktree <phase-worktree> | lead |
| lift a parked phase when set A's read port lands | fgos land --paths plans/261205-1429-workflow-chaining-by-declared-artifacts/plan.md | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. No new component, door, grant or trust boundary; no locked law changes; every cut reverts as one
commit (owner constraint round 3, DB6). The workType variant of the planning decision is an owner-OK'd relay
(help event `f51222431450d34f`), inside DB4's frame.

### Split
Smallest parallel pieces (phases 1/2, then 3/4) plus three one-step cuts with no shims, as DB6 settled: every
module in cut 2 calls only modules inside the cut, so one revert is the reverse path, and staged releases
would add throw-away shims ("cost of waiting vs cost of being wrong").

## Owner questions

None. Every design point is settled (DB1-DB8); the remaining waits are on set A's plan, not the owner.

## Risks and rollback

| Risk | Proof point / mitigation |
|---|---|
| Adding six workflow files to `compiled.json` breaks the Work layer's `domainSteps`/`resolveWorkflow` before cut 2 | Phase 3 keeps `defaultWorkflow: feature` and `feature.yaml` until cut 2; `test/state/domain-registry-compiled.test.mjs` and `npm test` green on phase 3's branch. |
| Changing `workflowFor`'s shape breaks the old kind → name reader | Phase 5 moves `resolveWorkflow` and `work-dispatch.mjs` l.516 to `defaultWorkflow` in the same change; behaviour is unchanged because the table was empty (`test/state/workflow-multiplicity.test.mjs`). |
| Set A's read port lands in a different shape than phase 6 assumes | Phase 6 stays parked until the port's shape is on main and reads it only through that port. |
| Cut 1 drops a planner or lead start the old code made | Phase 7's test drives a settled discussion and a ready plan through the projection and the keeper and asserts exactly one start each (replacing `packages/supervision/rust/tests/discussion_source.rs`'s owning proof). |
| Cut 2 deletes a behaviour nobody moved | Phase 8 refuses to start unless every row of `reports/harvest-work-layer.md` has a disposition (DB8). |

Rollback: each phase lands as one commit on main; `git revert <commit>` of that phase undoes it, newest
first. Cuts touch no state outside the worktree before land (no event-store migration), so a revert is
complete.

## Outstanding questions

None
