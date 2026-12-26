---
contract: plan-v1
title: "The AskUserQuestion answer hook records a matching session and says why when it cannot"
lane: fast
status: draft
blockedBy: []
base: da849518baf0ce26c4d4676537d7337f4e51c05e
host: fg-server2-jdp2bv
source:
  - p-cyozl74xji
footprint:
  - plans/261226-1505-fast-p-cyozl74xji/**
  - apps/fgos/src/wiring/questions_hook.rs
  - apps/fgos/tests/questions_hook.rs
  - docs/platform/questions/spec.md
  - changelog.d/261226-1505-answer-hook-says-why.md
created: 2026-12-26
---

# The AskUserQuestion answer hook records a matching session and says why when it cannot

## Outcome

The AskUserQuestion answer hook records a matching session and says why when it cannot

## Acceptance criteria

1. [core] A marked `AskUserQuestion` answer of the asking session, its id bare or machine-prefixed, is recorded; one that cannot be recorded prints the question id, the refusal code and what to do. Owning tests: `apps/fgos/tests/questions_hook.rs`.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-cyozl74xji` (none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-cyozl74xji | `questions` | modifies existing code in area `questions` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-cyozl74xji](phase-01-fast-lane.md) | - | `apps/fgos/src/wiring/questions_hook.rs`, `apps/fgos/tests/questions_hook.rs`, `docs/platform/questions/spec.md`, `changelog.d/261226-1505-answer-hook-says-why.md` | 1 | draft |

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
Single one-phase fast-lane plan that closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
