# Closing report: the mutation census matches main again

Row `p-fbk5t3w4it` is met without a change from this plan. Plan `261222-1329-fast-p-szbeke5db4` regenerated the census
as part of its own land, `f7e5bc8731`, and the census proof passes on main.

## Criteria

1. The census is regenerated and passes its proof: met.
   - `f7e5bc8731` is on main and changes `packages/git/contracts/mutation-census.v1.json`.
   - `node --test test/setup/git-mutation-census.test.mjs`: 1 pass, 0 fail, run on 2026-12-22 in the main checkout at
     `a7da8a4978`, with no tracked change under the product folders. That test owns this behaviour (`verifyCensus` in
     `scripts/git-one-door-scan.mjs`).
2. Pre-land verification: this plan landed no branch, so it had none to verify. The branch that carried the census was
   verified by its own plan: `plans/261222-1329-fast-p-szbeke5db4/reports/lead-261222-1905-git-timeout-closing.md`. That
   report lists no new red against its branch point, not an all-green run.

## Not proven here

- `fgos release check` was not run (a fast plan runs none). Only its census part is shown green, not the whole check.
- `test/git/one-door.test.mjs` could not run in the main checkout: `git-addon-not-shipped`. It says nothing about the
  census either way.
- `git fetch` is refused in this session (read-only `.git`), so "main" is the local `origin/main`, `a7da8a4978`.

## Left over

No worktree or run of this plan exists. The local branch `fast-p-fbk5t3w4it/plan` holds no commit that main lacks; the
supervisor can remove it.
