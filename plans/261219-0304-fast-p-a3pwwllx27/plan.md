---
contract: plan-v1
title: "Lead cannot open a workflow case: fgos workflow propose refusal is cut off (host-output-unreadable)"
lane: fast
status: withdrawn
priority: P1
blockedBy: []
base: 38159446eb05b3eab22e8f1760b969d88a0b35bc
host: fg-server2-jdp2bv
lead: head:lead-forgent-261219-0304-fast-p-779a0
source:
  - p-a3pwwllx27
footprint:
  - plans/261219-0304-fast-p-a3pwwllx27/**
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/forwarder.rs
created: 2026-12-19
---

# Lead cannot open a workflow case: fgos workflow propose refusal is cut off (host-output-unreadable)

## Outcome

A lead's writing run now needs a workflow case (lead-run-outside-case). On 2026-12-18 two verified plans (261217-2007-macos-git-wal-port, 261217-2011-macos-node-suite-portable) could not refresh onto main for their land, because `fgos workflow propose` answers ok:false and the confined socket relay truncates the JSON inside slices[0].writes, so the refusal reason is never readable. Each plan then needs the owner to refresh by hand. Evidence: plans/261217-2011-macos-node-suite-portable/reports/lead-261218-1742-phase-5-land-refresh-blocked.md; friction class workflow-propose-output-truncated; owner question q-a24aqwnbg7.

## Acceptance criteria

1. [core] A confined lead running `fgos workflow propose` on a plan's slice file gets either an opened case or a complete, readable refusal code; a land refresh of a running plan no longer needs the owner's hands.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-a3pwwllx27` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-a3pwwllx27 | `workflow` | fast lane: modifies existing code in area `workflow` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-a3pwwllx27](phase-01-fast-lane.md) | - | `plans/261219-0304-fast-p-a3pwwllx27/**`, `packages/session-host/rust/src/forwarder.rs`, `packages/session-host/rust/tests/forwarder.rs` | 1 | running |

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
