# Phase 1: Definition format declares input, output, runner and a workType variant

Honors DB1 (each hop is a declared workflow with input, output and runner), DB2 (cutover in the existing
format), DB7 (new items as an output kind) and the supervisor relay `f51222431450d34f` (planning decision
varies by `workType`). Owner constraint: extend the existing format, never a side mechanism.

## Inputs
- `plans/discussions/ds-mjoeii6rtx-workflow-chaining/DISCUSSION.md` §3 rows B1, B5, B7, B8; §4 DB1, DB4, DB7.
- `src/workflow/definition.mjs` (head normalisation, `rejectInfraFields` G2 rule, `steps` requirement).
- `src/workflow/guide-schema.mjs` (`GUIDE_HEAD_KEYS`, `EXPRESSION_KEYS`, decision rows `should`/`mayInstead`/`listedRoutesOnly`).
- `domains/coding/workflows/feature.yaml` and `bugfix.yaml` (their only guide difference: `purpose` and the
  `at: decisions-locked` decision).
- `docs/platform/workflow/spec.md` §10.2.

## Footprint
`src/workflow/definition.mjs`, `src/workflow/guide-schema.mjs`, `test/workflow/definition.test.mjs`,
`test/workflow/guide-schema.test.mjs`.

## Steps
1. Add three optional head keys to the definition, normalised and frozen like the others:
   - `input: { artifact: <type>, status: <status> }`, the artifact in a status the workflow takes in;
   - `output: [ { artifact, status } | { items: discoveredFrom } ]`, what it puts out (DB7: new items are an
     output kind the seam never chains into);
   - `runner: { kind: role | case, ref }`, a head persona role (`shaper`, `planner`, `lead`) or `case` for a
     workflow whose steps run as units on the case engine (DB1). A role runner never names an executor,
     provider or model (G2 rule unchanged).
   A workflow with a `role` runner may carry a single step naming the head's skill, so the loader's
   steps requirement holds without a second schema.
2. Add a `workType`-keyed variant to a decision row: `variants: { <workType>: { should, mayInstead, reason } }`.
   It is a keyed lookup, not an expression; `EXPRESSION_KEYS` stays as is and still refuses `when`/`if`/
   `condition`. Allow `purpose` to carry the same keyed variant (`purposeFor: { bugfix: … }`) or, if a single
   field reads cleaner, a `variants` block at head level; pick one shape and use it in both places.
3. Validation: `input.artifact`/`status` non-empty strings; `runner.kind` in the two values; a variant key
   is a non-empty string; every route named in a variant must be a declared activity (same check the base
   row gets).
4. Tests: extend `test/workflow/definition.test.mjs` (owning proof of head normalisation) and
   `test/workflow/guide-schema.test.mjs` (owning proof of decision rows). One case per new rule: accepts a
   well-formed head, refuses a bad runner kind, refuses an infra field inside `runner`, refuses a variant
   naming an undeclared activity, still refuses an expression key.

## Verify
`node --test test/workflow/definition.test.mjs test/workflow/guide-schema.test.mjs` passes, then `npm test`
green. Existing workflows (`council`, `marketing`, `coding/feature`) still load unchanged.

## Rollback
Revert the phase commit; no workflow uses the new keys until phase 3.
