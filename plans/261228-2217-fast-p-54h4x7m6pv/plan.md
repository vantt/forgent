---
contract: plan-v1
title: "A sub-verb --help lists only the required parameters, so optional flags such as --stream and --since are not listed"
lane: fast
status: running
blockedBy: []
lead: head:lead-forgent-261228-2217-fast-p-54h4
host: fg-server2-jdp2bv
source:
  - p-54h4x7m6pv
footprint:
  - plans/261228-2217-fast-p-54h4x7m6pv/**
  - apps/fgos/src/help.rs
  - changelog.d/261228-2225-sub-verb-help-lists-optional-flags.md
created: 2026-12-28
---

# A sub-verb --help lists only the required parameters, so optional flags such as --stream and --since are not listed

## Outcome

fgos events export --help shows required --out only; the two bounding flags are declared in the command manifest but appear only in the description sentence. This holds for every sub-verb.

## Acceptance criteria

1. [core] fgos events export --help lists --stream and --since as parameters, with an owning test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-54h4x7m6pv` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-54h4x7m6pv | `host-runtime` | fast lane: modifies existing code in area `host-runtime` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-54h4x7m6pv](phase-01-fast-lane.md) | - | `plans/261228-2217-fast-p-54h4x7m6pv/**`, `apps/fgos/src/help.rs`, `changelog.d/261228-2225-sub-verb-help-lists-optional-flags.md` | 1 | running |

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
