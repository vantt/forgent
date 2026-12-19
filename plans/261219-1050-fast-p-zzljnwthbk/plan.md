---
contract: plan-v1
title: "pre-commit rule-unit gate refuses every commit staging core/instructions/*.md on main (rule-search-unavailable, rule-unit-invalid)"
lane: fast
status: running
priority: P1
blockedBy: []
base: 7ef868b6aa41e247b375723037a1f6375577055c
host: fg-server-sqs7es
lead: head:lead-forgent-261219-1050-fast-p-d1e92
source:
  - p-zzljnwthbk
footprint:
  - plans/261219-1050-fast-p-zzljnwthbk/**
created: 2026-12-19
---

# pre-commit rule-unit gate refuses every commit staging core/instructions/*.md on main (rule-search-unavailable, rule-unit-invalid)

## Outcome

Help event 39fa84bf8daca641: on main the gate answers rule-search-unavailable and rule-unit-invalid (pkm 36 of 37). The linked-worktree half (rule-owner-unknown) is row p-yncm5wec4t. The gate blocks the commit of plan 261213-0816-fast-lane-and-unblocking p01, whose edits sit uncommitted in its worktree.

## Acceptance criteria

1. [core] A commit staging core/instructions/*.md passes the gate on main and in a linked worktree; the gate has a named owner component.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-zzljnwthbk` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-zzljnwthbk | `component-authority` | fast lane: modifies existing code in area `component-authority` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-zzljnwthbk](phase-01-fast-lane.md) | - | `plans/261219-1050-fast-p-zzljnwthbk/**` | 1 | ready |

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
