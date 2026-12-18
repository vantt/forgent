---
contract: plan-v1
title: "fgos-run-supervisor does not compile on macOS: Command::pre_exec used without the unix CommandExt import"
lane: fast
status: running
priority: P2
blockedBy: []
base: ce6c9a67e635ab00a15ccd524fc961db2126236c
host: fg-server2-jdp2bv
lead: head:lead-forgent-261219-0010-fast-p-b6a71
source:
  - p-j3hk6ybfvs
footprint:
  - plans/261219-0010-fast-p-j3hk6ybfvs/**
created: 2026-12-19
---

# fgos-run-supervisor does not compile on macOS: Command::pre_exec used without the unix CommandExt import

## Outcome

First CI runs after the pkm-core fetch fix reach cargo on macOS and fail to compile: error[E0599] no method named pre_exec found for struct Command in fgos-run-supervisor (lib and lib test). Runs 47191507438 (process-containment, containment macos-latest) and 47245279507 (holder-lock-cross-platform, crates macos-latest), main 23d0475f22 and 94000bec41, 2026-12-04.

## Acceptance criteria

1. [core] cargo test -p fgos-run-supervisor compiles and runs on macos-latest in both workflows.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-j3hk6ybfvs` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-j3hk6ybfvs | `run-supervisor` | fast lane: modifies existing code in area `run-supervisor` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-j3hk6ybfvs](phase-01-fast-lane.md) | - | `plans/261219-0010-fast-p-j3hk6ybfvs/**` | 1 | ready |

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
