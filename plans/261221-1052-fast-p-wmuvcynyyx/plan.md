---
contract: plan-v1
title: "Live proof of head-grants criterion 6: npm smoke in a confined supervisor and secretary head, mailbox both ways, after table updated"
lane: fast
status: ready
blockedBy: []
base: 35be6299afc1c76dfd1039c871631b36d27627db
host: fg-server-sqs7es
source:
  - p-wmuvcynyyx
footprint:
  - plans/261221-1052-fast-p-wmuvcynyyx/**
created: 2026-12-21
---

# Live proof of head-grants criterion 6: npm smoke in a confined supervisor and secretary head, mailbox both ways, after table updated

## Outcome

Plan 261220-0011 criterion 6 is a live-proof criterion (owner: supervisor) and was not run when the plan closed on 2026-12-21; criterion 14 was proven. It is named debt, not dropped.

## Acceptance criteria

1. [core] The npm smoke passes in a confined supervisor and a confined secretary head on the activated release; fgos mailbox send is shown going both ways between them; the after table in plans/261124-1853-confinement-to-rust/reports/integration.md is updated; the row cites evidence.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-wmuvcynyyx` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-wmuvcynyyx | `agent-confinement` | fast lane: modifies existing code in area `agent-confinement` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-wmuvcynyyx](phase-01-fast-lane.md) | - | `plans/261221-1052-fast-p-wmuvcynyyx/**` | 1 | ready |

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
