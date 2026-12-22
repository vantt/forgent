# Phase 4: Integration and close

Capability: code:test

## Inputs

- `plan.md`; the plan branch with phases 1 to 3.

## Files

`packages/git/contracts/mutation-census.v1.json` (generated), `plans/261222-1720-keeper-opens-the-discover-case/reports/**`.

## Steps

1. Rebase the plan branch onto the trunk and run the project's `verify.regenerate.run`; commit what it changed.
2. Run `fgos coding verify --base main`, then `fgos release check --worktree <path>`; it must report `noNewRed`.
3. Run `npm run fgos:dev -- workflow records` from the branch: every `coding/discover` record has a need and none has the
   hold `case-runner:coding/discover`. Put the counts in the closing report. This only reads; start no discovery here.
4. Read `plans/discussions/ds-qwsd77h3dx-*/DISCUSSION.md`, which mentions four items but names none in `source`. If it is
   the discussion of one of them, tell the secretary through `fgos supervisor raise --kind coordination-help`, so that its
   `source` is corrected; the lead does not edit it. This never holds the land.
5. Check `date -u`. Land the plan branch only at or after 2026-12-23T03:25Z.
6. Write `reports/closing.md`: the evidence for criteria 1 to 7, and criterion 8 as one named follow-up owned by the
   supervisor, due 24 hours after the release that carries the plan is activated. Ask the secretary to open its row.

## Verify

`fgos release check --worktree <path>` reports `noNewRed`, and the closing report answers every criterion.

## Rollback

`git revert` of the land.
