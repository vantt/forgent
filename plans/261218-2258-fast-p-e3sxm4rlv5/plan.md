---
contract: plan-v1
title: "Measure which of the 180 Node black-box CLI tests duplicate an existing Rust proof, before any move to Rust"
lane: fast
status: running
priority: P3
blockedBy: []
base: 4eef3679c5f97d5ad03ca5e12d958c3aa124798c
host: fg-server2-jdp2bv
lead: head:lead-forgent-261218-2258-fast-p-f4ad9
source:
  - p-e3sxm4rlv5
footprint:
  - plans/261218-2258-fast-p-e3sxm4rlv5/**
created: 2026-12-18
---

# Measure which of the 180 Node black-box CLI tests duplicate an existing Rust proof, before any move to Rust

## Outcome

Measure which of the 180 Node black-box CLI tests duplicate an existing Rust proof, before any move to Rust

## Acceptance criteria

1. [core] The behaviour row `p-e3sxm4rlv5` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-e3sxm4rlv5` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-e3sxm4rlv5 | `packaging-distribution` | fast lane: modifies existing code in area `packaging-distribution` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-e3sxm4rlv5](phase-01-fast-lane.md) | - | `plans/261218-2258-fast-p-e3sxm4rlv5/**` | 1 | running |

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
