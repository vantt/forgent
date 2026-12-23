---
contract: plan-v1
title: "Trunk red: stop.rs is not rustfmt-clean, so the release format check fails"
lane: fast
status: running
blockedBy: []
base: 78c0ed982a439ca16f51ec1b2011a49b26e08431
lead: head:lead-forgent-261223-0936-fast-p-cd5ca
host: fg-server-sqs7es
source:
  - p-k3wbwxevmc
footprint:
  - plans/261223-0936-fast-p-k3wbwxevmc/**
  - apps/fgos/src/wiring/head_session/stop.rs
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-23
---

# Trunk red: stop.rs is not rustfmt-clean, so the release format check fails

## Outcome

Trunk red: stop.rs is not rustfmt-clean, so the release format check fails

## Acceptance criteria

1. [core] The behaviour row `p-k3wbwxevmc` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-k3wbwxevmc` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-k3wbwxevmc | `session-host` | fast lane: modifies existing code in area `session-host` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-k3wbwxevmc](phase-01-fast-lane.md) | - | `plans/261223-0936-fast-p-k3wbwxevmc/**`, `apps/fgos/src/wiring/head_session/stop.rs`, `packages/git/contracts/mutation-census.v1.json` | 1 | ready |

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
