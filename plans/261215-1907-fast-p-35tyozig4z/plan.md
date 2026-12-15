---
contract: plan-v1
title: "Trunk red: cargo fmt --check fails on main in agent-context-engine store.rs (src line 751, tests line 783), so the CI cargo job stops before any cargo test"
lane: fast
status: done
priority: P1
blockedBy: []
base: 5d2f0174749f16a67abc62b4a5b7e54981bd8bee
host: fg-server2-jdp2bv
lead: head:lead-forgent-261215-1907-fast-p-5e2b3
source:
  - p-35tyozig4z
footprint:
  - plans/261215-1907-fast-p-35tyozig4z/**
  - packages/agent-context-engine/rust/src/store.rs
  - packages/agent-context-engine/rust/tests/store.rs
created: 2026-12-15
---

# Trunk red: cargo fmt --check fails on main in agent-context-engine store.rs (src line 751, tests line 783), so the CI cargo job stops before any cargo test

## Outcome

Trunk red: cargo fmt --check fails on main in agent-context-engine store.rs (src line 751, tests line 783), so the CI cargo job stops before any cargo test

## Acceptance criteria

1. [core] The behaviour row `p-35tyozig4z` names holds and is covered by its owning test.
2. [core] the land gate passes with the tests the lead names

## Non-goals

- Any change outside the concrete files widened for `p-35tyozig4z` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-35tyozig4z | `agent-context-engine` | fast lane: modifies existing code in area `agent-context-engine` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-35tyozig4z](phase-01-fast-lane.md) | - | `plans/261215-1907-fast-p-35tyozig4z/**`, `packages/agent-context-engine/rust/src/store.rs`, `packages/agent-context-engine/rust/tests/store.rs` | 1 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch with the named tests | fgos land <branch> --test <path> | lead |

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
