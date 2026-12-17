# Integrate, document, land

## Inputs

- The plan branch with phases 1 to 3; `domains/coding/AGENTS.md`, "Pre-land verification".
- `docs/platform/supervision/spec.md`, the paragraphs "Fast lane" and "Fast-lane limit" and the decision history.

## Files

As listed for phase 4 in the plan.

## Steps

1. In the component model, add "the plan contract check" to what `coding-pack` owns. Leave the script's path under
   `supervision`: it still exists.
2. Update the supervision spec: `ready` is refused `plan-contract-failed`; the fast-lane limit is judged by the pack.
   The "Fast-lane limit" paragraph still names `land.regenerate.files` and `portfolio::fast_lane_not_small`; correct
   both (`verify.regenerate.files`, the pack's rule and its proof in `domains/coding/rust/tests/plan_check.rs`).
   Add one decision-history entry citing the row and the owner decision of 2026-12-15 (Q4: the frame of a plan is the
   platform's, its contract is the coding domain's).
3. Write the changelog fragment: a broken plan can no longer be set `ready`, and any project can run
   `fgos coding plan check`.
4. Build the dev host and time `coding plan check` on a `ready` plan (warm, three runs) and `--diff` on a branch with
   no plan file. Record both. Above 10 s for the first, find and fix the slow read.
5. Rebase on `origin/main`, run `verify.regenerate.run`, commit what it changed.
6. Run `fgos coding verify --base origin/main`, then the closing gate, then land.
7. Write the closing report (`reports/lead-261217-2259-closing-report.md`, named by `fgos convention path`): the live-proof criterion as one follow-up owned by the secretary, and the
   follow-up plan `261217-2109-plan-contract-node-check-retired` as what comes next.

## Verify

Criteria 1 to 7 of `plan.md`, each with its command's output in the closing report.

## Rollback

`git revert -m 1 <land commit>`, landed as its own branch.
