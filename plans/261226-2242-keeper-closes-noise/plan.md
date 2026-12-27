---
contract: plan-v1
title: The keeper closes the supervision events that ask nobody
status: draft
blockedBy: []
footprint:
  - apps/fgos/src/wiring/supervision.rs
  - packages/supervision/rust/src/**
  - packages/supervision/rust/tests/**
  - core/skills/fgos-supervisor/**
  - .agents/skills/fgos-supervisor/**
  - plugins/fgOS/skills/fgos-supervisor/**
  - core/watcher/README.md
  - docs/platform/supervision/spec.md
  - changelog.d/261226-1600-keeper-closes-events-that-ask-nobody.md
  - plans/261226-2242-keeper-closes-noise/**
source:
  - p-47pu2chrur
keepOpen:
  - p-47pu2chrur
created: 2026-12-26
---

# The keeper closes the supervision events that ask nobody

Owner approval of the scope: 2026-12-26. It takes rows 1 and 2 of the proposed order in the event to action map of the same day. The row stays open: its `question-answered` and `needs-judgement` causes and its 24-hour re-measure are not in this plan.

## Outcome

A supervision event the machine can prove leaves nothing to do is closed by the keeper with its reason, without waking the supervisor. Every other event still reaches the supervisor.

## Acceptance criteria

1. [core] Each kind closes only under its rule and stays otherwise or when a fact cannot be read: `cargo test -p fgos-supervision` (`moot::`, `wake::`).
2. [core] A run is judged from the Unit records on disk: `cargo test -p fgos --bin fgos supervision`.
3. [core] The spec table "Events that ask nobody" and the supervisor skill say the same as the code: `docs/platform/supervision/spec.md`, `core/skills/fgos-supervisor/`.

## Non-goals

Release job, resuming the asker of an answered question, lead care, a structured code on help events, and any new component.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| keeper close rules for events that ask nobody | supervision | survivor: supervision; retired: none, extends `packages/supervision/rust/src/moot.rs` |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [close rules, docs and skill](phase-01-close-rules.md) | - | apps/fgos/src/wiring/supervision.rs, packages/supervision/rust/src/**, packages/supervision/rust/tests/**, core/skills/fgos-supervisor/**, .agents/skills/fgos-supervisor/**, plugins/fgOS/skills/fgos-supervisor/**, core/watcher/README.md, docs/platform/supervision/spec.md, changelog.d/261226-1600-keeper-closes-events-that-ask-nobody.md | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase: the rules share one file and one test set.

## Owner questions

None.

## Reality check

Reader: none yet; the plan is a draft.
Worst case: the keeper closes an event that needed action. Each rule needs a positive fact, and a closed condition that persists raises its own event (a spent planner round, a failed keeper door, a new failing run).
Not checked: live behaviour on the activated release.

None.

## Risks and rollback

A rule too wide hides a case; revert the one commit. Closed events stay in the event record with `keeper-moot:<reason>`.
