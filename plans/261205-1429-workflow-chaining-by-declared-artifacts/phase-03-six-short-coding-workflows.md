# Phase 3: Six short coding workflows

Honors DB2 (split at the artifact joints, §10.2's guide part shared out), DB4 (six workflows, four artifacts),
DB1 (runner per hop) and the supervisor relay `f51222431450d34f` (bugfix's planning decision and purpose as a
`workType` variant of `plan.yaml`, never a separate bugfix file).

## Inputs
- Phase 1's format (input, output, runner, `workType` variants) on main.
- DISCUSSION.md §3 row B8 (the six workflows, their in/out, runner, milestones and activities).
- `domains/coding/workflows/feature.yaml` and `bugfix.yaml` (source of steps, operations, milestones,
  activities, decisions, `must`, `unenforced`, `frameDefaults`, `closure`).
- `scripts/build-domain-registry.mjs` (regenerates `domains/coding/compiled.json`).

## Footprint
`domains/coding/workflows/{discover,shape,plan,deliver,retro,cleanup}.yaml`, `domains/coding/compiled.json`
(generated), `test/state/domain-registry-compiled.test.mjs`.

## Steps
1. Write the six files from B8, sharing out `feature.yaml`'s guide part:
   - `discover.yaml`: runner `case`; input item leaving Init (`workType` pinned); output discussion `settled` or
     `open`; activity `judge-ambiguity` (+ `resolve-question`), milestone `request-received` → `decisions-locked`.
   - `shape.yaml`: runner role `shaper`; input discussion `open`; output discussion `settled`.
   - `plan.yaml`: runner role `planner`; input discussion `settled`; output plan `ready`; milestone
     `plan-validated`; activities `shape-plan`, `validate-plan`, `scout-blast-radius`, `resolve-question`;
     decision at `decisions-locked` `should: [shape-plan, validate-plan]` with a `bugfix` variant `should:
     validate-plan`, `mayInstead: [scout-blast-radius, shape-plan]`, reason "the cause is shown first …"; purpose
     with a `bugfix` variant adding "cause shown before the edit" (text copied from `bugfix.yaml`).
   - `deliver.yaml`: runner role `lead`; input plan `ready`; output plan `done`; activities `implement-item`,
     `review-item`, `fix-verify-red`, `scoped-subtask`, `integrate`; milestones `child-verified`, `integrated`,
     `approved`, `merged`; all five `must` rows; `closure: [approved]`; merge stays at the approve door.
   - `retro.yaml`: optional (D20); input plan `done`; output a learning record; runner `case` running the
     `fgos-coding-knowledge` compound-learn (today's `statusSkills.retrospective`).
   - `cleanup.yaml`: optional (D20); input plan `done`; output a cleanup record; runner `case`; worktrees and
     branches removed through `fgos worktree remove --delivered-to`.
2. Keep `feature.yaml`, `bugfix.yaml` and `defaultWorkflow: feature` untouched: the Work layer still walks
   them until cut 2 (phase 8). Nothing reads the six files' lifecycle yet.
3. Run `node scripts/build-domain-registry.mjs` to regenerate `compiled.json`; never hand-edit it.
4. Extend `test/state/domain-registry-compiled.test.mjs` (owning proof that compiled.json matches the YAML)
   with one case: the six workflows compile and each carries `input`, `output`, `runner`.

## Verify
`node --test test/state/domain-registry-compiled.test.mjs test/workflow/definition.test.mjs` passes; `npm test`
green (Work layer unaffected).

## Rollback
Revert the commit and regenerate `compiled.json`.
