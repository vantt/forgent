# Phase 4: Fan-out through the workflow door

Row B3 leaves where `fanout-batch.mjs`'s `workUnitFor` use moves to the planner. Choice: the `fgos-fanout`
skill calls `fgos workflow start --units <file>` (one step per Unit, parallel waves) and `fanout-batch.mjs` is
deleted in the same change. Rejected: moving `workUnitFor` into the case engine's unit builder, which would
port a Work-item-shaped builder (`listWork` reads the frozen store) into the engine, a second door for the same
job (L10, design principle 1). Honors DB6 (no shims) and the owner constraint (no new door).

## Inputs
- Phase 2's report rows for `fanout-batch.mjs` (behaviours present in the workflow door or moved; its
  "Fault Tolerance Invariant" and runner-commit behaviour).
- `src/runner/fanout-batch.mjs`, `test/runner/fanout-batch-runner-commit.test.mjs`.
- `core/skills/fgos-fanout/SKILL.md`, `core/skills/fgos-fanout/references/wave-dispatch-mechanics.md`.
- Run door contract (`fgos run`, `fgos workflow start --units`) in AGENTS.md.

## Footprint
`core/skills/fgos-fanout/**`, `src/runner/fanout-batch.mjs`, `test/runner/fanout-batch-runner-commit.test.mjs`,
rendered copies under `plugins/fgOS/skills/fgos-fanout/**`, `.agents/skills/fgos-fanout/**`,
`.claude/skills/fgos-fanout/**`, `test/node-files-baseline.txt`, `changelog.d/261205-fanout-through-workflow-door.md`.

## Steps
1. Confirm from phase 2's report that every `fanout-batch` behaviour is present in `fgos workflow start
   --units` (runner commits only declared writes, per-Unit failure isolation) or marked dropped. If one is
   missing, stop and widen the report, not this phase.
2. Rewrite the skill's dispatch step to build a units file and call `fgos workflow start --units <file>`,
   polling `fgos workflow status <id>` per the run door contract.
3. Delete `src/runner/fanout-batch.mjs`; retire `test/runner/fanout-batch-runner-commit.test.mjs`, naming in
   the commit the test that owns runner-only-commits-declared-writes for the workflow door.
4. Update `test/node-files-baseline.txt` if it lists the file; `npm run build:skills`.
5. Add `changelog.d/261205-fanout-through-workflow-door.md` per `changelog.d/README.md`.

## Verify
`rg -n "fanout-batch" src core test bin` returns nothing; `npm test` green.

## Rollback
Revert the commit and rebuild skills.
