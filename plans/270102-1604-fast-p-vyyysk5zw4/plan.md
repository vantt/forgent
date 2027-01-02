---
contract: plan-v1
title: "Discovery throws away a clear verdict when the worker's value-facts line disagrees with its size and rigor, then repeats until round-cap"
lane: fast
status: ready
blockedBy: []
base: 8489032198ef7d96a9719b166b1bd9828e28db61
host: fg-server2-jdp2bv
source:
  - p-vyyysk5zw4
footprint:
  - plans/270102-1604-fast-p-vyyysk5zw4/**
created: 2027-01-02
---

# Discovery throws away a clear verdict when the worker's value-facts line disagrees with its size and rigor, then repeats until round-cap

## Outcome

On fg-server2, 2026-12-23 19:23 to 2026-12-24 00:13, six coding/discover runs on two rows passed with verdict clear and none was recorded. Each ended `discovery-unfinished: the value-facts line (effort=S risk=medium) does not match size light and rigor high` (.fgos/runtime/keeper/runs.log; cases wf-run-1798053831530-0c1d7f8b and wf-run-1798064787427-4f3b44d7). The check is value_facts_of in apps/fgos/src/wiring/item_discovery.rs. The size-to-effort and rigor-to-risk mapping is in core/skills/_shared/value-facts.md; one worker reported that it could not read its task spec and skill (permission denied). The worker states the same judgement twice, a mismatch leaves the case open, and the next start repeats the run without telling the worker what was wrong. The row then stops at round-cap although its judgement is finished.

## Acceptance criteria

1. [core] A clear verdict whose size and rigor are valid is recorded on its first run, or its worker is told the mismatch and corrects it inside the same run; a test in the owning discovery module covers a line that disagrees with size and rigor. A discovery worker can read the task spec and skill its assignment names.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-vyyysk5zw4` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-vyyysk5zw4 | `supervision` | fast lane: modifies existing code in area `supervision` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-vyyysk5zw4](phase-01-fast-lane.md) | - | `plans/270102-1604-fast-p-vyyysk5zw4/**` | 1 | ready |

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
