# Phase 3: Six short coding workflows; feature and bugfix retired

Honors DB2 (split at the artifact joints, §10.2's guide part shared out), DB4 (six workflows, four artifacts),
DB1 (runner per hop), DB6 (the lifecycle parts go with the cutover) and the supervisor relay `f51222431450d34f`
(bugfix's planning decision and purpose as a `workType` variant of `plan.yaml`, never a separate bugfix file).

Re-planned 2026-12-16: nothing walks `feature.yaml`'s lifecycle part any more (the Work step machine went with HNR 5m
`c59e306753` and the Node domain registry with 5n `bebe5a70f5`; `packages/workflow/rust/src/definition/steps.rs`
says so), so the old "keep `feature.yaml` until cut 2" constraint is gone: this phase writes the six files and deletes
the two old ones in one commit. The one live reader of `coding/feature` is `fgos workflow propose` (and the
`fgos-cook` skill that starts a conductor case on it); it moves to `coding/deliver` here (L10).

## Inputs
- Phase 1's format on main; `reports/harvest-work-layer.md` (done).
- DISCUSSION.md §3 row B8 (the six workflows, their in/out, runner, milestones and activities).
- `domains/coding/workflows/feature.yaml` and `bugfix.yaml` (steps, activities, milestones, decisions, `must`,
  `unenforced`, `frameDefaults`, `closure`).
- Readers of the ids: `packages/workflow/rust/src/propose/mod.rs` (`DEFAULT_GUIDE`), `apps/fgos/src/wiring/workflow.rs`
  (l.588-614), `packages/host-runtime/contracts/command-manifest.json` (`--guide` description, l.5460),
  `packages/workflow/rust/tests/definition.rs` (`GUIDE_FORM`, the catalog count, the coding guide tests l.981-1045),
  `packages/workflow/rust/tests/proposer.rs`, `apps/fgos/tests/workflow_verbs.rs`, the skill citations
  (`rg -n "coding/(feature|bugfix)" domains/coding/skills core/skills`).
- `apps/fgos/src/wiring/context_engine/values.rs` (reads workflow ids and step ids from `domains/*/workflows/`; read
  only, to confirm the vocabulary change is data).
- `scripts/build-domain-registry.mjs` (regenerates `domains/coding/compiled.json`).

## Footprint
`domains/coding/workflows/**`, `domains/coding/registry.yaml` (`defaultWorkflow` only), `domains/coding/compiled.json`
(generated), `packages/workflow/rust/tests/definition.rs`, `packages/workflow/rust/tests/proposer.rs`, `packages/workflow/rust/src/propose/mod.rs`, `apps/fgos/src/wiring/workflow.rs`,
`apps/fgos/tests/workflow_verbs.rs`, `packages/host-runtime/contracts/command-manifest.json`, `domains/coding/skills/**`,
`core/skills/fgos-cook/**` and their rendered copies (`plugins/fgOS/skills/**`, `.agents/skills/**`,
`.claude/skills/**`), `changelog.d/261216-coding-short-workflows.md`.

## Steps
1. Write the six files from B8, sharing out `feature.yaml`'s guide part:
   - `discover.yaml`: runner `case`; input item leaving Init (`workType` pinned); output discussion `settled` or
     `open`; activity `judge-ambiguity` (+ `resolve-question`), milestone `request-received` → `decisions-locked`.
   - `shape.yaml`: runner role `shaper`; input discussion `open`; output discussion `settled`.
   - `plan.yaml`: runner role `planner`; input discussion `settled`; output plan `ready`; milestone `plan-validated`;
     activities `shape-plan`, `validate-plan`, `scout-blast-radius`, `resolve-question`; decision at
     `decisions-locked` `should: [shape-plan, validate-plan]` with a `bug` variant `should: validate-plan`,
     `mayInstead: [scout-blast-radius, shape-plan]` and bugfix's reason; purpose with a `bug` variant adding "cause
     shown before the edit" (text copied from `bugfix.yaml`). The variant key is the existing `classification.kind`
     value `bug` in `registry.yaml`.
   - `deliver.yaml`: runner role `lead`; input plan `ready`; output plan `done`; activities `implement-item`,
     `review-item`, `fix-verify-red`, `scoped-subtask`, `integrate`; milestones `child-verified`, `integrated`,
     `approved`, `merged`; all five `must` rows; `frameDefaults`; `closure: [approved]`.
   - `retro.yaml`: optional (D20); input plan `done`; output a learning record; runner `case` running the
     `fgos-coding-knowledge` compound-learn.
   - `cleanup.yaml`: optional (D20); input plan `done`; output a cleanup record; runner `case`; worktrees and
     branches removed through `fgos worktree remove --delivered-to`.
   Carry these harvest rows as data (`reports/harvest-work-layer.md`, "Carry-as-data rows, by phase"):
   - row 12: `output` of `discover.yaml` and `deliver.yaml` includes `{ items: discoveredFrom }` (DB7);
   - row 13: `discover.yaml` puts out a discussion, `settled` for a clear verdict and `open` when the owner is needed;
   - row 14: `runner.maxRounds: 1` on `plan.yaml` and `shape.yaml`, and none on `deliver.yaml` (admission and the
     `plans` source keep one lead per plan);
   - row 17: the `decisions` carry `feature.yaml`'s `should`/`mayInstead` rows at the matching milestones;
   - row 21: `plan.yaml` `unenforced` row `{ id: validate-report-shape, becomes: the receipt verdict of
     validate-plan, note: reality gate and a feasibility matrix for every medium+ risk, per
     task-specs/validate-plan.md }`;
   - row 22: `deliver.yaml` `unenforced` row `{ id: review-cites-diff-and-verify, becomes: the receipt verdict of
     review-item, note: evidenceRefs name a candidate diff and a verify result, per task-specs/review-item.md }`;
   - row 26: each role workflow's single step names its head skill, and each case step names its task spec;
   - row 33: `discover.yaml` runner `case`, `plan.yaml` runner role `planner` (the old `fgos discover`/`plan` use
     cases);
   - row 39: `retro.yaml` runs `fgos-coding-knowledge` compound-learn (the old retro pool).
2. Delete `feature.yaml` and `bugfix.yaml`; set `defaultWorkflow` in `registry.yaml` from `feature` to `discover`
   (the entry workflow; nothing reads the key today, but it must not name a deleted file).
3. Move the readers: `DEFAULT_GUIDE = "coding/deliver"`, the manifest description, the `propose` refusal text, the
   skill citations (only the id; other text of those skills is not this plan's), `npm run build:skills`.
4. `npm run build:domains` to regenerate `compiled.json`; never hand-edit it.
5. Tests: in `tests/definition.rs` update `GUIDE_FORM` and the catalog count to the six coding ids and move the two
   coding guide tests to `coding/deliver` (same behaviours: lifecycle-free guide naming only offered operations; review
   waits for `plan-validated`, integration for a verified child), plus one case: each coding workflow declares
   `input`, `output`, `runner`, plus one case for the carried rows: the `unenforced` rows of rows 21 and 22 load, and
   `plan.yaml` has `runner.maxRounds: 1`. `proposer.rs` and `workflow_verbs.rs`: the default guide is `coding/deliver`.
6. `changelog.d/261216-coding-short-workflows.md` per `changelog.d/README.md` (the guide id users pass changes).

## Verify
`cargo test -p fgos-workflow --test definition --test proposer --test propose`, `cargo test -p fgos --test workflow_verbs`,
`node scripts/build-domain-registry.mjs --check`, `node --test test/scripts/build-domain-registry.test.mjs`,
`rg -n "coding/(feature|bugfix)" domains core packages/workflow/rust apps/fgos/src packages/host-runtime/contracts`
returns nothing; closing gate shows no new red.

## Rollback
Revert the commit and regenerate `compiled.json`.
