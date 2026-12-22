---
contract: plan-v1
title: "A session-rotation hook test fails in every linked worktree with: the project has no name"
lane: fast
status: done
blockedBy: []
source:
  - p-hajxjxbhzu
footprint:
  - plans/261222-1633-fast-p-hajxjxbhzu/**
  - apps/fgos/src/wiring/session_rotation_hook.rs
created: 2026-12-22
---

# A session-rotation hook test fails in every linked worktree with: the project has no name

## Outcome

The test wiring::session_rotation_hook::tests::a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context passes in the main checkout but fails in any linked worktree, including a clean worktree of origin/main, with the error 'the project has no name'. Seen on 2026-12-16 while landing fix/land-status-deadline: it made the affected-test run exit red although the branch does not touch that file. A red that depends on where the test runs hides real failures and costs each lead a baseline probe.

## Acceptance criteria

1. [core] The test gives the same result in the main checkout and in a linked worktree, either because the project name is found from the worktree's own context or because the test builds the name it needs itself, and the affected-test run is green for a branch that does not touch the hook.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-hajxjxbhzu` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-hajxjxbhzu | `session-host` | fast lane: modifies existing code in area `session-host` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-hajxjxbhzu](phase-01-fast-lane.md) | - | `plans/261222-1633-fast-p-hajxjxbhzu/**`, `apps/fgos/src/wiring/session_rotation_hook.rs` | 1 | done |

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
