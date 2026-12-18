# Phase 3: Integration of the review half, specs and decision

Capability: `code:implement`.

## Inputs

- `plan.md` here: D1 to D3 and D5, criteria 2 and 5; the merged result of phase 1 on the plan branch. This phase
  does not wait on q-qmfoj45uwe or on phase 2: it is the first land point.
- `docs/platform/workflow/spec.md:373` (RUL-WF-43) and its decision history ("Work-layer guards the Node runner
  had").
- `changelog.d/README.md` (fragment scheme); the documentation write door (`fgos doc locate`).

## Footprint

- docs/platform/workflow/spec.md
- docs/decisions/index.md
- changelog.d/261218-1502-review-findings-and-red-origin.md
- Regenerated at land, never by hand: packages/git/contracts/mutation-census.v1.json.

## Steps

1. Mint the decision id: `fgos identity mint d-adr --json`.
2. `fgos doc locate "review finding severity blocks merge"`. Grow the unit it returns; create no document.
3. Workflow spec: extend RUL-WF-43 with the finding table rule of D2 and D3, and add a decision-history entry under
   the minted id naming row p-fitrhijwu5 and this plan. Edit only outside the generated block.
4. One `changelog.d/` fragment: reviews grade findings P0 to P3, only P0/P1 block. Phase 2 appends its line.
5. Record the minted id in the phase result, so phase 2 writes its D4 entry under it.
6. `fgos decision-index`, then the verify below on the plan branch, which holds phase 1; then the lead runs the
   closing gate and lands the plan branch (first land point).

## Verify

```bash
cargo test -p fgos-execution --test all run_result::a_review_claim
cargo test -p fgos-workflow --test admission a_review_or_validate_verdict
cargo test -p fgos-workflow --test definition
fgos decision-index && git diff --exit-code docs/decisions/index.md
fgos coding test run --base <branch point>
fgos release check --worktree <plan-branch worktree>
```

Pass: every command exits 0 (the decision index leaves no diff after its own commit), and the closing gate shows no
new red against the branch point.

## Rollback

Revert the phase commit; the specs return to their earlier text and the regenerated files are rebuilt at the next
land.
