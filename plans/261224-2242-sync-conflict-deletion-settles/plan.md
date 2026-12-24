---
contract: plan-v1
title: "A sync run may resolve a modify/delete conflict by deleting the file"
status: draft
blockedBy: []
source:
  - p-u6zqkzhrtu
footprint:
  - packages/execution/rust/src/run_result/attribution.rs
  - packages/execution/rust/tests/run_result.rs
  - packages/execution/engine/src/settlement/evidence.rs
  - packages/execution/engine/src/settlement/pipeline.rs
  - packages/execution/engine/tests/settlement.rs
  - packages/execution/engine/tests/unit_run.rs
  - docs/platform/runner/contracts/unit-run-result.md
  - changelog.d/261224-2242-sync-conflict-deletion-settles.md
  - plans/261224-2242-sync-conflict-deletion-settles/**
base: b4380216bb07c5b6cc06ced5b9f5d8ea5426de86
created: 2026-12-24
---

# A sync run may resolve a modify/delete conflict by deleting the file

## Outcome

A `--sync` run whose worker deletes a conflicted file of its own merge passes settlement and the runner commits
the merge with the deletion. Any other file that was dirty before launch and is gone at settle is still refused.

## Acceptance criteria

1. [core] `cargo test -p fgos-execution --test run_result`: a recorded merge conflict that is gone is `commit`; a
   path that is not on the list, matched exactly, is refused `pre-existing-dirt-vanished`.
2. [core] `cargo test -p fgos-execution-engine --test settlement`: the deleted conflict settles as a pass.
3. [core] `cargo test -p fgos-execution-engine --test unit_run`: the merge is committed with the deletion and the
   round's pinned commit then has nothing left to add.

## Non-goals

No change to the merge itself, to the refusal codes, or to which paths a sync adds to the write scope.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| merge-conflict exception to the vanished refusal, passed from the assignment's `syncConflicts` | run-result | no new decision owner, door, contract or file: it extends `classify_pre_existing_dirt` and `declared_scope_of` |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [admit the conflict deletion](phase-01-admit-conflict-deletion.md) | - | packages/execution, docs/platform/runner/contracts/unit-run-result.md, changelog.d/261224-2242-sync-conflict-deletion-settles.md | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Run settlement is a trust boundary and this narrows one of its refusals, to the run's own recorded conflicts | not asked yet; must be answered before this plan is `ready` |

### Split
One phase: the rule, its caller and their proofs are one small change.

## Owner questions

None asked. See Beyond the rule.

## Reality check

Reader: none yet; due before `ready`.
Worst case: a worker deletes a file it was asked to merge and the deletion is committed; only files git itself
reported as conflicted in this run's merge qualify, and the merge commit is on the run's branch, so it reverts.
Not checked: everything, until a reader who did not write the plan has read it.

None.

## Risks and rollback

A conflict of any kind (not only modify/delete) resolved by deletion is admitted: each is on the run's own list.
Rollback is reverting the one commit.
