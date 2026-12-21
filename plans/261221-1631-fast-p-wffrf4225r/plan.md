---
contract: plan-v1
title: "Tests read the committed project config from the main checkout inside a linked worktree"
lane: fast
status: done
blockedBy: []
source:
  - p-wffrf4225r
footprint:
  - plans/261221-1631-fast-p-wffrf4225r/**
  - scripts/lib/host-bin.mjs
  - test/helpers/config-fixture.mjs
  - test/config/committed-config-render.test.mjs
  - test/config/verify-regenerate-formats-rust.test.mjs
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-21
---

# Tests read the committed project config from the main checkout inside a linked worktree

## Outcome

The two tests that read the repository's committed `.fgos/config.yaml` no longer fail in a linked worktree, where the tracked `.fgos` files are left out of the working tree on purpose.

## Acceptance criteria

1. [core] `test/config/verify-regenerate-formats-rust.test.mjs` and `test/config/committed-config-render.test.mjs` pass inside a fresh linked worktree and on main; the owning proof is those two tests, which fail without the helper.
2. [core] One helper, `committedProjectRoot` in `test/helpers/config-fixture.mjs`, names the root a test reads the committed config from; no test re-derives it.

## Non-goals

- The five tests that need `.fgos/instructions/effective/rules.json` (start-context and projection checks); they have their own row.
- Changing which `.fgos` files a worktree carries.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Read the committed config from the main checkout](phase-01-committed-config-root.md) | - | `scripts/lib/host-bin.mjs`, `test/helpers/config-fixture.mjs`, two config tests, the mutation census | 1 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the branch | fgos land fix-worktree-config | secretary |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase, made by hand before the plan existed; the row and this plan close in the same change.

## Owner questions

None.

## Risks and rollback

- The committed config is read from the main checkout, so it may be newer than the branch's own copy; both tests judge the committed config, not the branch's edits to it.
- Rollback: revert the land commit.
