---
contract: plan-v1
title: "Retire three Node tests whose behaviour a Rust test already owns"
lane: fast
status: running
priority: P3
blockedBy: []
base: e644d4350a35f4e85840829328c22226350e9528
host: fg-server2-jdp2bv
lead: head:lead-forgent-261218-2326-fast-p-7caf8
source:
  - p-zbv4rdykvd
footprint:
  - plans/261218-2326-fast-p-zbv4rdykvd/**
  - test/cli/dispatch-operability.test.mjs
  - test/event-store/canonical-vectors.test.mjs
  - test/rust-host/verb-parity.test.mjs
  - test/suite-baseline.json
  - test/event-store/index.js
created: 2026-12-18
---

# Retire three Node tests whose behaviour a Rust test already owns

## Outcome

Retire three Node tests whose behaviour a Rust test already owns

## Acceptance criteria

1. [core] The behaviour row `p-zbv4rdykvd` names holds and is covered by its owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-zbv4rdykvd` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-zbv4rdykvd | `packaging-distribution` | fast lane: modifies existing code in area `packaging-distribution` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-zbv4rdykvd](phase-01-fast-lane.md) | - | `plans/261218-2326-fast-p-zbv4rdykvd/**`, `test/cli/dispatch-operability.test.mjs`, `test/event-store/canonical-vectors.test.mjs`, `test/rust-host/verb-parity.test.mjs`, `test/suite-baseline.json`, `test/event-store/index.js` | 1 | running |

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
