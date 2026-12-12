# Phase 4e: integration, re-measure and close

## Inputs
- The reports of 4a to 4d and their branches.

## Footprint
- `test/suite-baseline.json`, `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/plan.md`, `plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/reports/p4e-closing.md`

## Steps
1. Merge the 4b, 4c and 4d branches into one worktree and run the closing gate: `fgos release check --worktree <path>`. Red that also fails on the branch point is trunk red: join or ask for its row, never inherit it silently.
2. Run the full suite once on a quiet machine and quote the `suite:` line; rewrite the baseline with `node scripts/test-proof-inventory.mjs --write-baseline` (`wallSeconds` set).
3. If the wall is above about 300 s, ask DQ1 (b), the pairwise-generator question, with `fgos questions ask` in the five-part form, and write its `q-` id in plan.md "Owner questions".
4. Write the closing report with a `## Named debt` section (criterion 6 if missed, the Work verb row from 4d) and set the plan `done`.

## Verify
The gate passes with no new red; the baseline names the closing commit; the closing report exists.

## Rollback
`git revert` the merge commit; the area commits revert one by one.
