---
contract: plan-v1
title: "A land whose gate failed leaves a pending Land operation that blocks the next land"
lane: fast
status: ready
blockedBy: []
base: aefbc88d99c6937b6a83bd2ec7fd1b307493e997
host: fg-server2-jdp2bv
source:
  - p-phiba5v2o4
footprint:
  - plans/261224-0022-fast-p-phiba5v2o4/**
  - packages/git/rust/tests/pending_op_liveness.rs
  - changelog.d/261224-0030-next-land-settles-own-dead-push.md
  - packages/git/rust/src/refs.rs
  - docs/platform/git/spec.md
  - packages/git/rust/tests/land_push_catch_up.rs
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-24
---

# A land whose gate failed leaves a pending Land operation that blocks the next land

## Outcome

Seen 2026-12-09 14:13: after a failed gate the pending Land operation keeps a dead writer, and the next land is refused 'fast-forward main: resource-recovery-required' until someone runs fgos git recover by hand (recover freed land-3030192-1796800371202485387-11). Related: p-fkbm6ao62y (six pending operations with dead writers).

## Acceptance criteria

1. [core] A failed land releases its own operation, or the next land recovers a dead writer's operation itself.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-phiba5v2o4` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-phiba5v2o4 | `git` | fast lane: modifies existing code in area `git` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-phiba5v2o4](phase-01-fast-lane.md) | - | `plans/261224-0022-fast-p-phiba5v2o4/**`, `packages/git/rust/tests/pending_op_liveness.rs`, `changelog.d/261224-0030-next-land-settles-own-dead-push.md`, `packages/git/rust/src/refs.rs`, `docs/platform/git/spec.md`, `packages/git/rust/tests/land_push_catch_up.rs`, `packages/git/contracts/mutation-census.v1.json` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
