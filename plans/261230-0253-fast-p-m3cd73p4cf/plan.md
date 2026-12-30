---
contract: plan-v1
title: "Trunk red at release: test_run_without_a_diff_selects_by_the_named_paths_of_the_compared_change gets --workspace instead of -p one"
lane: fast
status: done
blockedBy: []
source:
  - p-m3cd73p4cf
footprint:
  - plans/261230-0253-fast-p-m3cd73p4cf/**
  - domains/coding/rust/tests/test_verbs.rs
created: 2026-12-30
---

# Trunk red at release: test_run_without_a_diff_selects_by_the_named_paths_of_the_compared_change gets --workspace instead of -p one

## Outcome

Release run keeper-release-1798568371417 (commit a670147603, fg-server2) ended checks-failed on this one Rust test, so no release activates while it is red. It failed in the full run and again when its target was rerun alone.

## Acceptance criteria

1. [core] The cause is named with evidence, the test passes in the release's own check command, and a requested release gets past its Rust check. The assertion is not weakened.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-m3cd73p4cf` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-m3cd73p4cf | `coding-pack` | fast lane: modifies existing code in area `coding-pack` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-m3cd73p4cf](phase-01-fast-lane.md) | - | `plans/261230-0253-fast-p-m3cd73p4cf/**`, `domains/coding/rust/tests/test_verbs.rs` | 1 | done |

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
