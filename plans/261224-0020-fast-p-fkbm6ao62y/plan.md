---
contract: plan-v1
title: "fgos doctor reports six pending Git operations, five with undecided writers, and the Git WAL id ledger near capacity"
lane: fast
status: ready
blockedBy: []
base: aa73b04de37750c0ba4b778799cde0f42378755b
host: fg-server2-jdp2bv
source:
  - p-fkbm6ao62y
footprint:
  - plans/261224-0020-fast-p-fkbm6ao62y/**
  - packages/git/rust/src/wal.rs
  - packages/git/rust/tests/incidents.rs
  - docs/platform/git/spec.md
  - changelog.d/261224-0020-claim-transfer-chains-leave-the-git-journal.md
  - packages/git/rust/src/publication.rs
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-24
---

# fgos doctor reports six pending Git operations, five with undecided writers, and the Git WAL id ledger near capacity

## Outcome

A periodic review on 2026-12-09 read fgos doctor --json (git-operation-journal, git-incidents): 6 pending Git operations, 5 with undecided writers, and the WAL id ledger at 116,989 entries (37,534 KiB, about 233 days left). Pending operations with undecided writers mean some Git writes were never settled; the ledger only grows despite p-yx3a7mmhz6.

## Acceptance criteria

1. [core] The git component's own verb reports and settles the pending operations (none undecided), and the ledger has a bound or archive path that keeps it under capacity. Also, as `docs/platform/git/spec.md` states that `fgos git compact` compacts finished remote-transfer chains: finished transfer chains do not accumulate in the journal, proven by the owning git test.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-fkbm6ao62y` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-fkbm6ao62y | `git` | fast lane: modifies existing code in area `git` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-fkbm6ao62y](phase-01-fast-lane.md) | - | `plans/261224-0020-fast-p-fkbm6ao62y/**`, `packages/git/rust/src/wal.rs`, `packages/git/rust/tests/incidents.rs`, `docs/platform/git/spec.md`, `changelog.d/261224-0020-claim-transfer-chains-leave-the-git-journal.md`, `packages/git/rust/src/publication.rs`, `packages/git/contracts/mutation-census.v1.json` | 1 | ready |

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
