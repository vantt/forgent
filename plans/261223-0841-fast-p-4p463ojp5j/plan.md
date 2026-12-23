---
contract: plan-v1
title: "Release check red: herdr_driver_fake descriptor test needs a descriptor limit above 2048"
lane: fast
status: running
blockedBy: []
base: ec3df9b61f157c45c1d7fc13f82f9a24153aea51
lead: head:lead-forgent-261223-0841-fast-p-3a55d
host: fg-server2-jdp2bv
source:
  - p-4p463ojp5j
footprint:
  - plans/261223-0841-fast-p-4p463ojp5j/**
  - packages/terminal-control/rust/tests/herdr_driver_fake.rs
created: 2026-12-23
---

# Release check red: herdr_driver_fake descriptor test needs a descriptor limit above 2048

## Outcome

Release run c-444205-1797549072614 (trunk daeeea08aa, 2026-12-18) failed checks: packages/terminal-control/rust/tests/herdr_driver_fake.rs:398 commands_do_not_inherit_the_callers_descriptors panicked 'descriptor limit too low for this test: [200, 201, -1]' (F_DUPFD to 2048 refused). The supervisor shell has ulimit -n 524288, so the release window runs tests under a lower soft limit. The test was added 2026-10-23 (3619a0a7a1) and had passed earlier releases. Releases stop until this is handled.

## Acceptance criteria

1. [core] A release run's rust check passes this test: either the test raises its own soft RLIMIT_NOFILE up to the hard limit (or skips with a named reason only when the hard limit is below 2049), or the release window inherits a limit above 2048; the cause of the lower limit in this run is named.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-4p463ojp5j` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-4p463ojp5j | `terminal-control` | fast lane: modifies existing code in area `terminal-control` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-4p463ojp5j](phase-01-fast-lane.md) | - | `plans/261223-0841-fast-p-4p463ojp5j/**`, `packages/terminal-control/rust/tests/herdr_driver_fake.rs` | 1 | running |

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
