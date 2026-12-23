---
contract: plan-v1
title: "Release checks on fg-server stay red: the dev-door help test and the three-candidate fallback test run past their 60 s limits"
lane: fast
status: done
blockedBy: []
source:
  - p-clt7rgpmur
footprint:
  - plans/261223-1159-fast-p-clt7rgpmur/**
  - test/rust-host/help-routes.test.mjs
  - test/run-supervisor/terminal-fallback.test.mjs
created: 2026-12-23
---

# Release checks on fg-server stay red: the dev-door help test and the three-candidate fallback test run past their 60 s limits

## Outcome

Release checks on fg-server stay red: the dev-door help test and the three-candidate fallback test run past their 60 s limits

## Acceptance criteria

1. [core] The behaviour row `p-clt7rgpmur` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-clt7rgpmur` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-clt7rgpmur | `host-surface` | fast lane: modifies existing code in area `host-surface` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-clt7rgpmur](phase-01-fast-lane.md) | - | `plans/261223-1159-fast-p-clt7rgpmur/**`, `test/rust-host/help-routes.test.mjs`, `test/run-supervisor/terminal-fallback.test.mjs` | 1 | done |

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
