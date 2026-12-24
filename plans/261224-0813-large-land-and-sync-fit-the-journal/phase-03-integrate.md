# Phase 3: Integrate and close

Capability: code:test. Criterion: 7, on the combined tree.

## Inputs

- `plan.md` of this directory, and the plan branch with phases 1 and 2 merged.
- `domains/coding/AGENTS.md`, "Pre-land verification". `changelog.d/README.md`.

## Files

- `packages/git/contracts/mutation-census.v1.json` (generated)
- the two copies of `land-refusals.md` under `.agents/` and `plugins/` (generated)
- `changelog.d/261224-0813-large-land-and-sync-fit-the-journal.md` (new)

## Steps

1. Write the changelog fragment: one `- Fixed:` bullet on large lands and syncs, one `- Changed:` bullet on the delivered
   answer with a warning.
2. Rebase onto the target, then run `verify.regenerate.run` from `.fgos/config.yaml`. Never edit the census by hand.
3. Run the verification below, then the closing gate, then land.

## Verify

- `cargo test -p fgos-git -p fgos-land` passes on the combined tree.
- `fgos coding verify --base <target>` passes. If the lead has no grant for it, the lead runs each entry of
  `verify.checks` and names in its report what it could not run.
- `fgos release check --worktree <path>` answers `noNewRed`.

## Rollback

`git revert` of the land, as in `plan.md`.
