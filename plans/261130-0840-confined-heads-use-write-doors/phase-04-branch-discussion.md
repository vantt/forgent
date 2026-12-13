# Phase 4 — Shaper lands a branch-only discussion

Criterion 5 (p-b4bf2p4iv7). Decision D2. Capability: `code:implement`.

## Inputs

- `plans/backlog-archive/p-b4bf2p4iv7-a-confined-shaper-cannot-land-a-discussion-that-exists-only-on-its-branch.md`
- `src/session-host/head-plan.mjs:200-225` (`discussionOfHead`, `listDiscussionDirs` reads the main checkout)
- `src/session-host/head-request.mjs` land verb (read only here; owned by phase 1 in this wave)

## Footprint

`src/session-host/head-plan.mjs`, `test/session-host/head-plan.test.mjs`.

## Steps

1. Add a branch-tip read to the resolution: when a shaper lands `--branch discussion/<ds-id-slug>`, list
   `plans/discussions/` at that branch tip (`git ls-tree` through the existing git port of the file) and match the
   full `ds-<id>-<slug>` name exactly.
2. Extend `test/session-host/head-plan.test.mjs`: a discussion present only on the branch tip resolves; an absent one
   is still `discussion-not-found`.
3. If the land verb in `head-request.mjs` must pass the branch to the resolver, that file belongs to phase 1 in this
   wave: widen it into this phase only after phase 1 lands (`fgos supervisor widen`), never edit it in parallel.

## Verify

`node --test test/session-host/head-plan.test.mjs` passes.

## Rollback

Revert the phase commit.
