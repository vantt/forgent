# Phase 1: Definition format declares input, output, runner and a workType variant

Honors DB1 (each hop is a declared workflow with input, output and runner), DB2 (cutover in the existing
format), DB7 (new items as an output kind) and the supervisor relay `f51222431450d34f` (planning decision
varies by `workType`). Owner constraint: extend the existing format, never a side mechanism.

Re-planned 2026-12-16: the Node kernel (`src/workflow/definition.mjs`, `guide-schema.mjs`) was deleted by HNR 5n
(`bebe5a70f5`, land point 2); its job is the Rust kernel `packages/workflow/rust/src/definition/` (HNR 3c, closed in
`plans/261124-1026-harden-next-round/reports/phase-03k-close.md`). This phase now edits that crate.

## Inputs
- `plans/discussions/ds-mjoeii6rtx-workflow-chaining/DISCUSSION.md` §3 rows B1, B5, B7, B8; §4 DB1, DB4, DB7.
- `packages/workflow/rust/src/definition/validate.rs` (`validate_workflow`, head normalisation in Node's key
  order, `reject_infra_fields` G2 rule, the steps requirement).
- `packages/workflow/rust/src/definition/guide.rs` (`GUIDE_HEAD_KEYS`, `EXPRESSION_KEYS`, decision rows
  `should`/`mayInstead`/`listedRoutesOnly`, the route check against declared activities).
- `packages/workflow/contracts/definition/validate.v1.json` (byte-compatible vectors recorded from Node; they must
  replay unchanged).
- `domains/coding/workflows/feature.yaml` and `bugfix.yaml` (their only guide difference: `purpose` and the
  `at: decisions-locked` decision).
- `docs/platform/workflow/spec.md` §10.2.

## Footprint
`packages/workflow/rust/src/definition/validate.rs`, `packages/workflow/rust/src/definition/guide.rs`,
`packages/workflow/rust/tests/definition.rs`.

## Steps
1. Add three optional head keys, normalised like the others and emitted only when present (so a definition
   without them normalises to the same JSON and the same `guideSha256`):
   - `input: { artifact: <type>, status: <status> }`, the artifact in a status the workflow takes in;
   - `output: [ { artifact, status } | { items: discoveredFrom } ]` (DB7: new items are an output kind the seam
     never chains into);
   - `runner: { kind: role | case, ref }`: a head persona role (`shaper`, `planner`, `lead`) or `case` for a
     workflow whose steps run as units on the case engine (DB1). A role runner never names an executor, provider or
     model: `reject_infra_fields` applies inside `runner`.
   `runner` also takes an optional `maxRounds` (non-negative integer): how many times the keeper may start this
   runner for one item before it needs judgement. This is harvest row 14 (the old visit cap of
   `src/runner/anti-loop.mjs`), carried as data (`reports/harvest-work-layer.md`).
   A workflow with a `role` runner carries a single step naming the head's skill, so the steps requirement holds
   without a second schema.
2. Add a `workType`-keyed variant to a decision row: `variants: { <workType>: { should, mayInstead, reason } }`, a
   keyed lookup, not an expression; `EXPRESSION_KEYS` stays and still refuses `when`/`if`/`condition`. Use the same
   `variants` shape for `purpose` at head level.
3. Validation, each a named refusal in the kernel's sentence style: `input.artifact`/`status` non-empty; `runner.kind`
   in the two values; a variant key is a non-empty `workType`; every route named in a variant is a declared activity
   (the check the base row already gets).
4. Tests in `packages/workflow/rust/tests/definition.rs` (owning proof of normalisation and of decision rows): accepts
   a well-formed head; refuses a bad runner kind; refuses a negative or non-integer `runner.maxRounds`; refuses an infra field inside `runner`; refuses a variant naming an
   undeclared activity; still refuses an expression key; a definition without the keys normalises byte-equal to
   before (the recorded vectors replay).

## Verify
`cargo test -p fgos-workflow --test definition` passes; the closing gate shows no new red. Existing workflows
(`council`, `marketing`, `coding/feature`) still load unchanged.

## Rollback
Revert the phase commit; no workflow uses the new keys until phase 3.
