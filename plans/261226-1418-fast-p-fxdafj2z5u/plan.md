---
contract: plan-v1
title: "The planning skill names a rigor floor the ready door refuses, and the question door lets it through"
lane: fast
status: running
blockedBy: []
base: 6a97df24e3673ce23c157fd8a851b1d8d1bd1862
lead: head:lead-forgent-261226-1418-fast-p-21911
host: fg-server2-jdp2bv
source:
  - p-fxdafj2z5u
footprint:
  - plans/261226-1418-fast-p-fxdafj2z5u/**
  - domains/coding/skills/fgos-coding-planning/SKILL.md
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/tests/questions_verb.rs
  - docs/platform/questions/spec.md
  - changelog.d/261226-1440-ask-refuses-a-bad-run-frame-line.md
created: 2026-12-26
---

# The planning skill names a rigor floor the ready door refuses, and the question door lets it through

## Outcome

The planning skill names a rigor floor the ready door refuses, and the question door lets it through

## Acceptance criteria

1. [core] The behaviour row `p-fxdafj2z5u` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-fxdafj2z5u` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-fxdafj2z5u | `questions` | fast lane: modifies existing code in area `questions` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-fxdafj2z5u](phase-01-fast-lane.md) | - | `plans/261226-1418-fast-p-fxdafj2z5u/**`, `domains/coding/skills/fgos-coding-planning/SKILL.md`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/questions.rs`, `apps/fgos/tests/questions_verb.rs`, `docs/platform/questions/spec.md`, `changelog.d/261226-1440-ask-refuses-a-bad-run-frame-line.md` | 1 | parked |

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
