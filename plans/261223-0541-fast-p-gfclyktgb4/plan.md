---
contract: plan-v1
title: "A land refuses a dirty main-checkout path whose working bytes already equal the incoming blob"
lane: fast
status: running
blockedBy: []
base: c28f9881d140a5a68e07b9dfde609de2d7295a37
lead: head:lead-forgent-261223-0541-fast-p-d279e
host: fg-server2-jdp2bv
source:
  - p-gfclyktgb4
footprint:
  - plans/261223-0541-fast-p-gfclyktgb4/**
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/land/rust/src/land.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/git/spec.md
  - docs/platform/land/spec.md
  - changelog.d/261223-0541-land-accepts-a-path-already-at-the-incoming-bytes.md
created: 2026-12-23
---

# A land refuses a dirty main-checkout path whose working bytes already equal the incoming blob

## Outcome

main-checkout-dirty-overlap: 16 friction records (2026-12-13 to 2026-12-21), 14 at step prepare. scan_main_checkout_overlap (packages/git/rust/src/land.rs) tests path overlap only, never content, so a path byte-identical to origin/main (ds-5o4n4rmclt DISCUSSION.md on fg-server2) blocks every land and catch-up on that machine and produced owner question q-a7igjvxse2. Distinct from p-6gir6iutxi (late detection). Source: coach report plans/reports/coach-261221-1835-dirty-overlap-approved-answer-read-gap.md, Problem 1.

## Acceptance criteria

1. [core] Before refusing an overlapping dirty path, the land door compares its working bytes with the incoming ref's blob; when equal it restores that one path under the main-checkout lock and continues. One owning test proves a content-equal path no longer refuses and a path that would lose bytes still refuses.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-gfclyktgb4` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-gfclyktgb4 | `git` | fast lane: modifies existing code in area `git` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-gfclyktgb4](phase-01-fast-lane.md) | - | `plans/261223-0541-fast-p-gfclyktgb4/**`, `packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `packages/land/rust/src/land.rs`, `packages/git/contracts/mutation-census.v1.json`, `docs/platform/git/spec.md`, `docs/platform/land/spec.md`, `changelog.d/261223-0541-land-accepts-a-path-already-at-the-incoming-bytes.md` | 1 | running |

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
