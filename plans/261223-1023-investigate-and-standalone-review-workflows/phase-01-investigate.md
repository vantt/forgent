# Investigate before planning a bug

## Inputs
`domains/coding/workflows/discover.yaml` (the model: same input and outputs), `domains/coding/registry.yaml`,
`domains/coding/workflows/plan.yaml`, `packages/workflow/rust/tests/definition.rs`.

## Footprint
`domains/coding/**`, `packages/workflow/rust/tests/definition.rs`.

## Steps
1. Extend the definition tests with the bug route and the new workflow id; see them fail.
2. Add `task-specs/investigate-cause.md`: read and reproduce only; report the cause with evidence; verdict rooted, refuted or inconclusive.
3. Add `workflows/investigate.yaml`: input item:init, outputs discussion settled or open. Rooted with one obvious fix settles; rooted with a trade-off stays open for shaping; refuted closes the row; inconclusive asks the owner.
4. In `registry.yaml` add the `bug` row for `item:init` and drop the `bug` row for `discussion:settled`; remove the `bug` variants from `plan.yaml`.
5. Regenerate `compiled.json` with the project's `verify.regenerate` command.

## Verify
`cargo test -p fgos-workflow --test definition` and `fgos coding test run --base <branch point>` are green.

## Rollback
Revert the phase commit.
