---
contract: plan-v1
title: "A linked worktree finds the host of its main checkout's active release"
lane: fast
status: done
priority: P2
blockedBy: []
source:
  - p-guggj5ur4z
  - p-kjljfqhh3h
footprint:
  - plans/261220-1334-fast-p-guggj5ur4z/**
  - scripts/lib/host-bin.mjs
  - test/util/host-bin.test.mjs
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-20
---

# A linked worktree finds the host of its main checkout's active release

## Outcome

A commit in a linked worktree finds the activated host through the main checkout, so the pre-commit hook no longer refuses with "no fgos host binary found" unless `FGOS_HOST_BIN` is set by hand.

## Acceptance criteria

1. [core] `resolveActiveHostBin` falls back to the main checkout's activation when the walk up from a linked worktree finds none, never to another repository's checkout; owning proof: `test/util/host-bin.test.mjs`.
2. [core] A commit made inside a fresh linked worktree with `FGOS_HOST_BIN` unset passes the hook using the active release (observed on the branch that landed this change); this also meets the done-when of `p-kjljfqhh3h`.

## Non-goals

- The doctor warning for a stale `~/.local/bin/fgos` shim (its own row).
- Provisioning `.fgos/config.yaml` into new worktrees.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Resolve the host from the main checkout](phase-01-resolve-host.md) | - | `scripts/lib/host-bin.mjs`, `test/util/host-bin.test.mjs`, `packages/git/contracts/mutation-census.v1.json` | 1 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the branch | fgos land fix-host-bin-linked-worktree | secretary |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase. The change was made by hand before the plan existed because the fix removes the hook refusal that stalls a lead's own commits; the row and this plan close in the same change.

## Owner questions

None.

## Risks and rollback

- The resolver reads git's own worktree files and confirms the back-link; a cloned `.git` file cannot name another checkout.
- Rollback: revert the land commit.
