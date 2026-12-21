# Phase 1: Read the committed config from the main checkout

Landed in `993bbd6752`.

## Files this phase may write

`scripts/lib/host-bin.mjs`, `test/helpers/config-fixture.mjs`, `test/config/committed-config-render.test.mjs`, `test/config/verify-regenerate-formats-rust.test.mjs`, `packages/git/contracts/mutation-census.v1.json`.

## Steps

1. Export the main-checkout resolver the host lookup already uses.
2. Add `committedProjectRoot(dir)` to the config fixture: `dir` when it holds the config, else the main checkout of a linked worktree.
3. Use it in the two tests that read the repository's own config.
4. Regenerate the mutation census.

## Verify

`npm test -- test/config/committed-config-render.test.mjs test/config/verify-regenerate-formats-rust.test.mjs test/util/host-bin.test.mjs` passes inside a linked worktree.

## Rollback

Revert the land commit.
