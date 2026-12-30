---
contract: plan-v1
title: "a replaced rule file in core/instructions breaks the shipped-set tests on the first rebuild after its valid_to day"
lane: fast
status: ready
blockedBy: []
base: cd88885a8d71e0172b74194ef81d9b3ad60c6aae
lead: lead:CLOSE
host: fg-server2-jdp2bv
source:
  - p-5bxagyhnws
footprint:
  - plans/261230-0736-fast-p-5bxagyhnws/**
  - AGENTS.md
  - apps/fgos/src/wiring/start_context/worker.rs
  - packages/agent-context-engine/rust/tests/repository_units.rs
  - packages/agent-context-engine/shipped/core-rules.json
  - .fgos/instructions/effective/rules.json
created: 2026-12-30
---

# a replaced rule file in core/instructions breaks the shipped-set tests on the first rebuild after its valid_to day

## Outcome

Phase 14 of plan 261127-1003-h2-step2-core-write-door renamed the rule documentation-door to doc-writer-door and kept the old file as lifecycle: replaced with valid_to 2026-12-29, the day the new rule starts. valid_to is inclusive, so the compiled set holds both rules on 2026-12-29 and only the new one from 2026-12-30. The tests the_shipped_set_is_the_core_rule_units_of_this_tree (apps/fgos/src/wiring/start_context/worker.rs) and the repository_units test (packages/agent-context-engine/rust/tests/repository_units.rs) compare every file of core/instructions with core-rules.json, so the first `npm run build:skills` on or after 2026-12-30 makes both fail on the replaced file. Nothing in the repository has had a replaced rule file before.

## Acceptance criteria

1. [core] Both tests accept a core/instructions file whose lifecycle is replaced and whose valid_to is past as absent from the shipped set, while still failing on a live rule that is missing or stale; a rebuild on a date after valid_to passes; one test owns the rule.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-5bxagyhnws` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-5bxagyhnws | `agent-context-engine` | fast lane: modifies existing code in area `agent-context-engine` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-5bxagyhnws](phase-01-fast-lane.md) | - | `plans/261230-0736-fast-p-5bxagyhnws/**`, `AGENTS.md`, `apps/fgos/src/wiring/start_context/worker.rs`, `packages/agent-context-engine/rust/tests/repository_units.rs`, `packages/agent-context-engine/shipped/core-rules.json`, `.fgos/instructions/effective/rules.json` | 1 | ready |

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
