# Phase 1: Resolve the host from the main checkout

Landed in `61825c7cf0`.

## Files this phase may write

`scripts/lib/host-bin.mjs`, `test/util/host-bin.test.mjs`, `packages/git/contracts/mutation-census.v1.json`.

## Steps

1. When the walk up from `cwd` finds no activation, read the worktree's `.git` file, the `gitdir` back-link and `commondir`, and take the main checkout of the same repository.
2. Read its activation through the same reader the direct case uses.
3. Prove it in `test/util/host-bin.test.mjs`: a linked worktree beside a main checkout, from below it, with no activation, and an unrelated repository.
4. Regenerate the mutation census.

## Verify

`npm test -- test/util/host-bin.test.mjs test/setup/git-mutation-census.test.mjs` passes.

## Rollback

Revert the land commit.
