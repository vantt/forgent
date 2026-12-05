# Phase 5: Route table in workflowFor

Honors DB3 (table rows in the guide vocabulary; judgement only among listed routes, `none` or ask the owner;
no row is judgement, never a guess), DB4 (bugfix is route rows) and L10 (the old reader moves in the same
change).

## Inputs
- Phase 3's six workflows on main (their `input` / `output` declarations are the row keys).
- `domains/coding/registry.yaml` l.98 (`workflowFor: {}`), `src/state/domain-registry.mjs` l.80, 203-209
  (`resolveWorkflow` reads `workflowFor[kind]` as a workflow name).
- `src/runner/work-dispatch.mjs` l.516 (the only other reader).
- `test/state/workflow-multiplicity.test.mjs` (asserts the table is empty and every kind folds to the default).

## Footprint
`domains/coding/registry.yaml`, `domains/coding/compiled.json` (generated), `src/state/domain-registry.mjs`,
`test/state/domain-registry.test.mjs`, `test/state/workflow-multiplicity.test.mjs`, `src/runner/work-dispatch.mjs`.

## Steps
1. New shape: `workflowFor: { <workType | "*">: { "<artifact>:<status>": { should, mayInstead?, reason,
   listedRoutesOnly? } } }`, routes naming workflow ids. Rows for coding:
   - `*` / item `init` → `should: coding/discover`;
   - `*` / discussion `open` → `should: coding/shape`;
   - `*` / discussion `settled` → `should: coding/plan`;
   - `*` / plan `ready` → `should: coding/deliver`;
   - `*` / plan `done` → `should: coding/retro`, `mayInstead: [coding/cleanup, none]` (both optional, D20);
   - `*` / learning record → `should: coding/cleanup`, `mayInstead: [none]`;
   - `bug` / discussion `settled` → `should: coding/plan` (bugfix's planning variant applies inside `plan.yaml`).
   Use the exact `workType` vocabulary already in `registry.yaml`; add a `bug` row only if that value exists
   there, otherwise the variant key in phase 3 uses the existing value.
2. Validate rows at load in `domain-registry.mjs` through the guide-schema route check (`should` needs a
   `reason`; routes are declared workflow ids or `none`), so a bad row fails at compile, not at run time.
3. Move the old readers: `resolveWorkflow` and `work-dispatch.mjs` l.516 return `defaultWorkflow` only.
   Behaviour is unchanged (the table was empty, every kind already folded to the default). The old kind →
   name lookup is deleted, not kept beside the new shape.
4. Regenerate `compiled.json` with `node scripts/build-domain-registry.mjs`.
5. Tests: `test/state/domain-registry.test.mjs` owns row validation (one accepted table, one refused row
   without `reason`, one refused route to an undeclared workflow); rewrite the two empty-table assertions in
   `workflow-multiplicity.test.mjs` to "every kind resolves to the default workflow", which is the behaviour
   that still exists.

## Verify
`node --test test/state/domain-registry.test.mjs test/state/workflow-multiplicity.test.mjs
test/state/domain-registry-compiled.test.mjs` passes; `npm test` green.

## Rollback
Revert the commit and regenerate `compiled.json`.
