---
contract: plan-v1
title: "The instruction projection tests fail in every worktree a head session started in, because they refuse its .fgos/installation link"
lane: fast
status: running
blockedBy: []
lead: head:lead-forgent-261229-0005-fast-p-dhkx
host: fg-server2-jdp2bv
source:
  - p-dhkx4z27le
footprint:
  - plans/261229-0005-fast-p-dhkx4z27le/**
  - scripts/lib/instruction-projections.mjs
  - test/setup/instruction-projections.test.mjs
created: 2026-12-29
---

# The instruction projection tests fail in every worktree a head session started in, because they refuse its .fgos/installation link

## Outcome

A head start makes <worktree>/.fgos/installation a link to the project's own (link_installation, apps/fgos/src/wiring/head_session/start.rs). inspectInstructionProjection in scripts/lib/instruction-projections.mjs refuses a projection ledger path that crosses a symlink (UNSAFE_PROJECTION_PATH). So in such a worktree two tests of test/setup/instruction-projections.test.mjs always fail: 'this repository's tracked instruction projections are current' and 'in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy'. The branch point checkout has no link, so fgos coding verify reports the red as introduced by the branch. On 2026-12-28 this cost the lead of plan 261226-1826-allocator-ledger-and-board one full verify of 79 minutes (ticket c-4592-1798461506088).

## Acceptance criteria

1. [core] The two repository tests judge the tracked projections in a worktree whose .fgos/installation is the link a head start makes, and a projection path that crosses any other symlink is still refused. The owning test file covers both.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-dhkx4z27le` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-dhkx4z27le | `coding-pack` | fast lane: modifies existing code in area `coding-pack` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-dhkx4z27le](phase-01-fast-lane.md) | - | `plans/261229-0005-fast-p-dhkx4z27le/**`, `scripts/lib/instruction-projections.mjs`, `test/setup/instruction-projections.test.mjs` | 1 | running |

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
