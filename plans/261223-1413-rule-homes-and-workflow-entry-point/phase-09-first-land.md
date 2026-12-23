# Phase 9: Land one `shape` and the new skills

Capability: code:implement

## Inputs

- The plan branch with phases 1 to 8 merged, and their removal tables.
- `domains/coding/AGENTS.md`, pre-land verification; `verify.regenerate` in `.fgos/config.yaml`.

## Files it may write

The footprint of phase 9 in `plan.md`.

## Steps

1. Check first that the active release on every machine that works on this repository contains the land of phase 15. If one
   does not, this land waits: its binary would refuse `stage: shape` and load no workflow at all. A machine that activates that release pulls main first, or its older
   `compiled.json` counts as not compiled. Refresh the branch. For `261223-0703` and `261222-1720`, if they landed meanwhile: each
   sentence they added to a file this plan moved is found in its new home. In `cleanup.yaml`, `261223-0703` may bring back the
   skill `fgos-lead`, which no longer exists.
2. A unit runs `verify.regenerate.run`, commits what changed and then runs `fgos coding verify --base main` in its own seat. The lead
   does not call that verb: the permission table has no row for it, so its call would go to the owner. If the seat cannot run
   it, the closing report says so, and the closing gate is the proof.
3. Add the changelog fragment, in what a user sees: one stage name `shape`; no `fgos-lead` or `fgos-coding-exploring`; do not
   set the ceiling `shape` before every machine has this release.
4. The lead runs the pre-land verification, the closing gate and this land, and raises `coordination-help` for a row
   about the ceiling on machines with an older release.

## Verify

The verify of step 2, then `fgos release check --worktree <path>`: green, `noNewRed` true.

## Rollback

`git revert` of the land, after the check for stored `shape` values (plan.md, Risks).
