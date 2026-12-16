---
contract: plan-v1
title: "A release candidate publishes its Linux assets even when the Windows or macOS legs fail"
lane: fast
status: withdrawn
priority: P1
blockedBy: []
base: c5125a3c944489695ed333987189b804a48b874d
host: fg-server2-jdp2bv
lead: head:lead-forgent-261216-1300-fast-p-93ac4
source:
  - p-wh7nw2jfbr
footprint:
  - plans/261216-1300-fast-p-wh7nw2jfbr/**
created: 2026-12-16
---

# A release candidate publishes its Linux assets even when the Windows or macOS legs fail

## Outcome

Release runs for v0.2.0-rc.22 to rc.31 were all red and skipped publish. On rc.31 the failing jobs were: assets for x86_64-pc-windows-msvc (failing step 'External consumer proof (Windows PowerShell 5.1)'), the addon reproducibility job for the same target, and cross-os on windows and macos. publish needs [assets, suite], and assets builds every target, so one Windows step keeps Linux users from getting any rc. The newest published release is still v0.2.0-rc.21. The owner ordered on 2026-12-16: release Linux first, then keep fixing Windows, then macOS.

## Acceptance criteria

1. [core] A tagged rc publishes a GitHub pre-release carrying the Linux assets when the Linux deciding jobs are green, whatever the Windows and macOS legs do; the release page names the platforms that were not published; the next rc (v0.2.0-rc.32 or later) is cut from main and appears on GitHub with Linux assets. Windows and macOS publishing is restored by the follow-up fix rows, not by this row.
2. [core] the land gate passes with the tests the lead names

## Non-goals

- Any change outside the concrete files widened for `p-wh7nw2jfbr` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-wh7nw2jfbr | `packaging-distribution` | fast lane: modifies existing code in area `packaging-distribution` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-wh7nw2jfbr](phase-01-fast-lane.md) | - | `plans/261216-1300-fast-p-wh7nw2jfbr/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch with the named tests | fgos land <branch> --test <path> | lead |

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
