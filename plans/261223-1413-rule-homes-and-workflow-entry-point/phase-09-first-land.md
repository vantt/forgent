# Phase 9: First land

Capability: code:implement

## Inputs

- The plan branch with phases 1 to 8 merged, and their removal tables.
- `domains/coding/AGENTS.md`, pre-land verification; `verify.regenerate` in `.fgos/config.yaml`.

## Files it may write

The footprint of phase 9 in `plan.md`.

## Steps

1. Refresh the branch. For `261223-0703`, `261222-1805`, `261222-1351` and `261222-1720`, if they landed meanwhile: each
   sentence they added to a file this plan moved is found in its new home.
2. Run `verify.regenerate.run` and commit what changed.
3. Add the changelog fragment, in what a user sees: one stage name `shape`; no `fgos-lead` or `fgos-coding-exploring`; do not
   set the ceiling `shape` before every machine has this release.
4. The lead runs the pre-land verification, the closing gate and the first land, and raises `coordination-help` for a row
   about the ceiling on machines with an older release.

## Verify

`fgos coding verify --base main`, then `fgos release check --worktree <path>`: green, `noNewRed` true.

## Rollback

`git revert` of the land, after the check for stored `shape` values (plan.md, Risks).
