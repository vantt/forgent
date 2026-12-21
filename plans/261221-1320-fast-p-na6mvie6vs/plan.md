---
contract: plan-v1
title: "npm test inside a confined head still ends with no test run: staging the git addon fails with EROFS under .fgos/runtime/git-addon when no fresh staged addon exists for the checkout"
lane: fast
status: ready
blockedBy: []
base: aeae81e6913ba6af855f3e86d86e3eff5bb85bbc
host: fg-server-sqs7es
source:
  - p-na6mvie6vs
  - p-r43eqo5vk7
  - p-pdmohitfvw
footprint:
  - plans/261221-1320-fast-p-na6mvie6vs/**
created: 2026-12-21
---

# npm test inside a confined head still ends with no test run: staging the git addon fails with EROFS under .fgos/runtime/git-addon when no fresh staged addon exists for the checkout

## Outcome

Three fixes landed on main by agents on 2026-12-21 under this one plan, so their rows can close through it:

- `p-na6mvie6vs`: the test runner reuses a staged git addon and names a read-only stage in a confined head (`4ef41b3812`).
- `p-r43eqo5vk7`: eight families of test temp directories are removed when their test ends, pass or fail, through one `Scratch` door (`ba7f71f284`, `e637f69efd`).
- `p-pdmohitfvw`: the coding domain option of the decide component has a descriptive meaning (`eacf6549d7`; live eval 37 right, 1 wrong, 2 silent of 40).

## Acceptance criteria

1. [core] Each of the three rows' behaviour holds on main and is covered by its owning test: `native-addon.test.mjs` (stage fails with a named cause), `a_scratch_directory_is_removed_when_its_test_fails`, `the_shared_kinds_load_and_domain_options_come_from_the_domain_directories`.
2. [debt-ok] The live rerun of the addon-stage fix in a confined head is row `p-b5rkwpkq6i`; the leaks outside the eight prefixes are the row the agent opened (area `process`).

## Non-goals

- Any change outside the concrete files widened for `p-na6mvie6vs` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-na6mvie6vs | `agent-confinement` | fast lane: modifies existing code in area `agent-confinement` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-na6mvie6vs](phase-01-fast-lane.md) | - | `plans/261221-1320-fast-p-na6mvie6vs/**` | 1 | ready |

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
