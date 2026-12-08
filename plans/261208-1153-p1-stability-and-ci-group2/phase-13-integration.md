# Phase 13: Integration: merged tree and full gate

Capability: `code:validate`. Owning proof: the full gate (`fgos release check`) on the combined tree.

## Inputs
- The branches of phases 1 to 12; current main.
- `plans/261208-1153-p1-stability-and-ci-group2/reports/` (all reports).

## Footprint
`plans/261208-1153-p1-stability-and-ci-group2/reports/integration.md` only.

## Steps
1. In one integration worktree merge current main, then every phase branch. Resolve conflicts only in files a phase owns; report any conflict outside a footprint as a plan defect.
2. Run `node scripts/check-backlog-reconciliation.mjs` again on the merged tree (rows were added while the plan ran); reconcile stragglers inline by the batch rules and commit them to the document and row files.
3. Run the host step `fgos release check --worktree <integration worktree path>` (lead only). Do not run `fgos land`, `fgos release run` or a manual gate.
4. Write `reports/integration.md`: merge order, check output, gate result, rows closed or narrowed, rows opened for the secretary (council causes, codex timeout or stop verb if found, owner-side `models.json` and pool lines), and the two ideas for the owner with their evidence.

## Verify
The reconciliation check exits 0; the gate answers pass with the run id in the report; `node scripts/plan-contract-check.mjs --plan plans/261208-1153-p1-stability-and-ci-group2` passes.

## Rollback
Remove the integration worktree and branch with `fgos worktree remove --delivered-to <ref>` only after delivery; before delivery nothing has landed, so deleting the unlanded branch is the revert.
