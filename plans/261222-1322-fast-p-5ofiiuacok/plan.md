---
contract: plan-v1
title: "Extract the Work verb use cases out of bin/fgos.mjs into Rust"
lane: fast
status: running
blockedBy: []
base: 370efc98a5ce9104a10ed0294e9a97c75c937a8f
lead: head:lead-forgent-261222-1322-fast-p-da9d3
host: fg-server-sqs7es
source:
  - p-5ofiiuacok
footprint:
  - plans/261222-1322-fast-p-5ofiiuacok/**
created: 2026-12-22
---

# Extract the Work verb use cases out of bin/fgos.mjs into Rust

## Outcome

The Work verbs add (bin/fgos.mjs:829), submit (:948), cleanup (:1167), take (:2564) and return (:2734) run inline with no use-case function, so their CLI-spawn test cases cannot move down to direct use-case tests; test/cli/fgos-return costs 92 s and fgos-claim 41 s CPU. Design principle 4 sends new foundation code to Rust.

## Acceptance criteria

1. [core] Each of the five verbs calls a use-case function (in Rust), and the business cases of test/cli/fgos-return and fgos-claim move to direct use-case tests, leaving one CLI parity test per verb.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-5ofiiuacok` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-5ofiiuacok | `work-item` | fast lane: modifies existing code in area `work-item` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-5ofiiuacok](phase-01-fast-lane.md) | - | `plans/261222-1322-fast-p-5ofiiuacok/**` | 1 | ready |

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
