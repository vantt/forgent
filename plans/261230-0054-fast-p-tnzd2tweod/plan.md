---
contract: plan-v1
title: "fgos coding plan check cannot read a question state from inside a confined head, so no plan with an owner question can pass --as ready there"
lane: fast
status: running
blockedBy: []
base: cd88885a8d71e0172b74194ef81d9b3ad60c6aae
lead: head:lead-forgent-261230-0054-fast-p-808f3
host: fg-server2-jdp2bv
source:
  - p-tnzd2tweod
footprint:
  - plans/261230-0054-fast-p-tnzd2tweod/**
  - domains/coding/rust/src/host.rs
  - domains/coding/rust/src/plan/port.rs
  - domains/coding/rust/tests/authority_verb.rs
  - changelog.d/261230-1034-plan-check-reads-answers-inside-a-head.md
created: 2026-12-30
---

# fgos coding plan check cannot read a question state from inside a confined head, so no plan with an owner question can pass --as ready there

## Outcome

domains/coding/rust/src/host.rs reads data.question from fgos questions show --json, but inside a confined head the forwarded answer is the bare object {"question":...} with no envelope. On 2026-12-20 plan check --as ready of plans/261220-0011-head-grants-and-confinement-gaps reported "questions show q-...: unknown state null" for five open questions; an answered question would read the same, so the plan could never go ready from a planner head.

## Acceptance criteria

1. [core] plan check reads a question state through the same reader inside and outside a head (one shape, or the reader accepts the forwarded shape by contract), with an owning test in domains/coding/rust for the forwarded shape; plan check --as ready from a confined planner names an open question as open and passes an answered one.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-tnzd2tweod` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-tnzd2tweod | `agent-confinement` | fast lane: modifies existing code in area `agent-confinement` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-tnzd2tweod](phase-01-fast-lane.md) | - | `plans/261230-0054-fast-p-tnzd2tweod/**`, `domains/coding/rust/src/host.rs`, `domains/coding/rust/src/plan/port.rs`, `domains/coding/rust/tests/authority_verb.rs`, `changelog.d/261230-1034-plan-check-reads-answers-inside-a-head.md` | 1 | running |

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
