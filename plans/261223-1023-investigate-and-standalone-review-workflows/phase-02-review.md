# Standalone review workflow

## Inputs
`domains/coding/workflows/deliver.yaml`, `domains/coding/task-specs/review-item.md`,
`packages/workflow/rust/tests/definition.rs`.

## Footprint
`domains/coding/**`, `packages/workflow/rust/tests/definition.rs`.

## Steps
1. Extend the definition tests: `coding/review` exists, writes nothing and names the `review-item` task spec.
2. Add `workflows/review.yaml`: started by hand on an existing branch, no route row, output a review report. Reuse `review-item`; widen its Input wording to an existing branch without changing its Output contract.
3. Regenerate `compiled.json`.
4. Start one case on a real branch with `fgos workflow start`. If the door cannot open it without kernel changes, stop and report.

## Verify
`cargo test -p fgos-workflow --test definition` is green and step 4 shows the case.

## Rollback
Revert the phase commit.
