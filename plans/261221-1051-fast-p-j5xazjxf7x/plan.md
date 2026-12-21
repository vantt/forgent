---
contract: plan-v1
title: "fgos coding authority declare --approved-by discussion:<ds-id>#<D> resolves the discussion by one id form, so it no longer fails for both the short and the full id"
lane: fast
status: running
blockedBy: []
base: 83336a8d002b6258f48d219acc8d19cdd24fcb80
lead: head:lead-forgent-261221-1051-fast-p-15aad
host: fg-server-sqs7es
source:
  - p-j5xazjxf7x
footprint:
  - plans/261221-1051-fast-p-j5xazjxf7x/**
  - domains/coding/rust/src/host.rs
  - domains/coding/rust/tests/authority_verb.rs
  - changelog.d/261221-1115-authority-declare-discussion-id-form.md
created: 2026-12-21
---

# fgos coding authority declare --approved-by discussion:<ds-id>#<D> resolves the discussion by one id form, so it no longer fails for both the short and the full id

## Outcome

Plan 261220-2314 phase 3: the path lookup needs the short id while the status lookup needs the full id, so the verb fails either way. The agent used the answered-question form as a workaround.

## Acceptance criteria

1. [core] One id form is accepted for both lookups; one owning test covers declaring a component approved by a discussion decision.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-j5xazjxf7x` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-j5xazjxf7x | `coding-domain` | fast lane: modifies existing code in area `coding-domain` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-j5xazjxf7x](phase-01-fast-lane.md) | - | `plans/261221-1051-fast-p-j5xazjxf7x/**`, `domains/coding/rust/src/host.rs`, `domains/coding/rust/tests/authority_verb.rs`, `changelog.d/261221-1115-authority-declare-discussion-id-form.md` | 1 | parked |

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
