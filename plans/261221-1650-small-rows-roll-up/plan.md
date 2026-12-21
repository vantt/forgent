---
contract: plan-v1
title: "Roll-up: small debt rows fixed on main on 2026-12-21 close through one done plan"
lane: fast
status: draft
blockedBy: []
base: c89241d3cd9d4826fed2cbec8741d1805c95b4c2
host: fg-server-sqs7es
source:
  - p-eo4ez32zuz
  - p-k3mcmjeobn
  - p-j6viqliokf
  - p-3vlhph6wfn
  - p-sxismrpk2q
  - p-nydii5d6hz
  - p-2t7xmjgz7s
  - p-avf5zciyua
  - p-xxyh7fzgza
  - p-j7sljsp5nb
footprint:
  - plans/261221-1650-small-rows-roll-up/**
created: 2026-12-21
---

# Roll-up: small debt rows fixed on main on 2026-12-21 close through one done plan

## Outcome

Ten small rows were fixed or settled on main on 2026-12-21 by agents, without a plan of their own. A row closes `done` only through a done plan that cites it, so this plan records each fix and its commit; it adds no code.

- `p-eo4ez32zuz` and `p-k3mcmjeobn`: `fgos supervisor fast-lane` refuses before any plan or lead for a row that needs a live proof, is not small, names only guarded files, or has an area that is not a model row (`67c99b6daa`). The 120 s runtime cause stays unmeasured and rows naming no files still reach a lead.
- `p-j6viqliokf`: the attempt-lock test waits up to 10 s for the lease to become free (`6e43338d05`, `5250051bd4`). This is the best explanation of the failure, not a proof.
- `p-3vlhph6wfn`: the holder-lock helper spawn is declared in the one-door census (`ff2d039e65`).
- `p-sxismrpk2q`: the discovered-work report no longer offers `priority` (`3f1466b31b`, `fc9553ff36`).
- `p-nydii5d6hz`: `ValueProjection::apply`, which had no host caller, is deleted (`538cf9df74`).
- `p-2t7xmjgz7s`: closed as by design; a blank tier for a row only in a file is intended (owner answer 2026-12-21).
- `p-avf5zciyua` and `p-xxyh7fzgza`: `backlog add` advises closed rows and done plans, and answers `suggestedArea` (`3bbf017fb4`, `72ebf2a3ed`).
- `p-j7sljsp5nb`: the infra components `choice-event-log` and `choice-clef` are declared and the two `choice` exceptions are gone (`cd0ebc90cd`).

## Acceptance criteria

1. [core] Each commit named above is on main and its owning tests pass: `fast_lane`, `supervision_verbs`, `backlog_add`, the cwd lease test, and `authority check --all` without a `choice` exception.
2. [debt-ok] The add's time budget on the real backlog is unmeasured (no embedding model on this machine); the fast-lane runtime cause is unmeasured. Both stay named debt.

## Non-goals

- Any code change. `p-zt47xirie7` (a full plan racing a fast plan) is not in this plan: the owner chose to leave it unguarded.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| records of work already on main | `work-item` | modifies existing rows only, adds nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record the ten fixes](phase-01-record.md) | - | `plans/261221-1650-small-rows-roll-up/**` | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| none | none | none |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One documentation phase.

## Owner questions

None.

## Risks and rollback

- A named commit may not fix its row in the live release; live proofs have their own rows.
- Rollback: revert this plan directory; rows stay open.
