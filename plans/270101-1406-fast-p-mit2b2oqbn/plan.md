---
contract: plan-v1
title: "A closing gate ends check-checkout-failed when creating its checkout times out under load, so no check runs"
lane: fast
status: ready
blockedBy: []
base: 58e9ed583fe186d386feeda39beafcf58a26935a
host: fg-server-sqs7es
source:
  - p-mit2b2oqbn
footprint:
  - plans/270101-1406-fast-p-mit2b2oqbn/**
created: 2027-01-01
---

# A closing gate ends check-checkout-failed when creating its checkout times out under load, so no check runs

## Outcome

On 2026-12-25 on fg-server, fgos release check for plan 261224-0737 failed twice before any check ran: tickets c-8979-1798184612629 (after about 37 minutes of waiting and preparation) and c-10643-1798186893453 (after 85 s). Both answered check-checkout-failed: fgos worktree create: the host timed out. Finished code waits for a retry by hand and the lead has to ask for help.

## Acceptance criteria

1. [core] On a loaded machine a gate whose checkout is slow to create still gets to its checks, or answers a cause and a time to retry that the lead can act on without help.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-mit2b2oqbn` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-mit2b2oqbn | `packaging-distribution` | fast lane: modifies existing code in area `packaging-distribution` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-mit2b2oqbn](phase-01-fast-lane.md) | - | `plans/270101-1406-fast-p-mit2b2oqbn/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the plan branch after the review and the pre-land verification | fgos land <branch> | lead |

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
