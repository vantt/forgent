---
contract: plan-v1
title: "Release checks fail when the git gate process scan catches a process before its argv exists"
lane: fast
status: ready
blockedBy: []
base: 2d4cd7589315715124cd492f4a7626c9745117b8
host: fg-server2-jdp2bv
source:
  - p-tihkmihglu
footprint:
  - plans/261224-1247-fast-p-tihkmihglu/**
created: 2026-12-24
---

# Release checks fail when the git gate process scan catches a process before its argv exists

## Outcome

Release c-3760545-1796832368089 (2026-12-09, main 20fa4697af) failed checks on test/rust-host/fgctl-upgrade.test.mjs:337 with git-predecessor-writer-live: process scan incomplete: pid 799714 argv empty (still starting?). Row p-k4tf5aerpc (done) narrowed the same refusal for processes whose argv was readable; a process caught between fork and exec still has an empty argv and still refuses, so any test that drives upgrade or repair through the git gate can fail the full gate at random while other tests start processes (--test-concurrency=6). It blocks releases, and every plan phase waiting on a release.

## Acceptance criteria

1. [core] A release check does not fail because of a process the gate scan sees before its argv is readable: the scan re-reads an empty-argv process after a bounded wait before counting it unreadable, or the tests that drive the gate scope its scan to processes they own, and the owning test proves it.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-tihkmihglu` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-tihkmihglu | `holder-lock` | fast lane: modifies existing code in area `holder-lock` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-tihkmihglu](phase-01-fast-lane.md) | - | `plans/261224-1247-fast-p-tihkmihglu/**` | 1 | ready |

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
