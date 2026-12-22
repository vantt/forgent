---
contract: plan-v1
title: "The coach persona may add a backlog row and link it"
status: done
blockedBy: []
base: 294bbe75825e4b9c6fb2f40bbda42259169945ea
source:
  - p-z2gabtgqub
footprint:
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - core/agents/coach.yaml
  - core/skills/fgos-coach/SKILL.md
  - docs/platform/session-host/spec.md
  - changelog.d/261222-1520-coach-adds-and-links-a-row.md
created: 2026-12-22
---

# The coach persona may add a backlog row and link it

## Outcome

The coach opens a row (`backlog add`) and links it (`backlog link`) itself, so a lesson it finds becomes a row without a relay through the supervisor. It still never changes, imports or claims a row. Landed as `d5ec5e8682`, done before this plan existed (urgent), so this plan records it.

## Acceptance criteria

1. [core] The permission table answers allow for `backlog add` and `backlog link` and deny for `set`, `import`, `claim` for the coach; owning proof `the_coach_settles_frictions_lands_only_by_paths_and_adds_and_links_a_row_but_never_changes_one` (27 tests in `permissions.rs` pass).
2. [core] The coach agent card, skill (and its generated copies) and the session-host spec say the same.
3. [debt-ok] The closing gate `fgos release check --worktree` was not run; the fast lane closes at branch land.

## Non-goals

Heads doing the work for others, and carrying the signature-to-row pair into the value vector: separate work.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| grant change | `session-host` | modifies an existing contract row |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Open the coach's add and link](phase-01-grant.md) | - | see footprint | 1 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the branch after pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single phase, already landed.

## Owner questions

`q-vye774aeau` (contract path consent): approved by the owner, acked.

## Risks and rollback

Rollback: revert `d5ec5e8682`.
