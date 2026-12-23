---
contract: plan-v1
title: "A bug is investigated before it is planned, review is also its own workflow, and `backlog add` takes the work type intake judges"
status: draft
blockedBy: []
footprint:
  - plans/261223-1023-investigate-and-standalone-review-workflows/**
  - domains/coding/workflows/investigate.yaml
  - domains/coding/workflows/review.yaml
  - domains/coding/workflows/plan.yaml
  - domains/coding/task-specs/investigate-cause.md
  - domains/coding/registry.yaml
  - domains/coding/compiled.json
  - packages/workflow/rust/tests/definition.rs
  - core/skills/fgos-clarifying/**
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/tests/backlog_add.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - packages/git/contracts/mutation-census.v1.json
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/workflow/spec.md
  - changelog.d/261223-1023-investigate-and-standalone-review.md
base: e7574543b4b7628818905cb50a6c92c108ac3f88
source:
  - p-2rfsw7dvrc
created: 2026-12-23
---

# Investigate, standalone review, and work type at intake

## Outcome

A row recorded as `bug` goes to `coding/investigate` before anything is planned. That step reproduces the failure,
proves the cause and changes no code. `coding/review` reviews an existing branch with the same review contract that
delivery uses. `fgos backlog add` takes an optional `workType`, and intake sends `bug` in that one call, so the route is reached
without a person setting it by hand.

## Acceptance criteria

1. [core] The shipped route table sends `bug` at `item:init` to `coding/investigate` and every other type to `coding/discover` (`cargo test -p fgos-workflow --test definition`).
2. [core] `coding/investigate` has no activity that writes, and puts out a settled or an open discussion (same test).
3. [core] `domains/coding/task-specs/investigate-cause.md` requires a reproduction, a cause with evidence and one verdict: rooted, refuted or inconclusive.
4. [core] `coding/review` uses the `review-item` task spec that `coding/deliver` uses; no second review contract exists (same test).
5. [core] `coding/plan` carries no `bug` variant (`grep -n 'bug' domains/coding/workflows/plan.yaml` prints nothing).
6. [core] `core/skills/fgos-clarifying/SKILL.md` judges bug or feature and sends `workType` in its `backlog add` input.
7. [core] `backlog add` with `workType: bug` opens a bug row; an unknown work type refuses the whole call with no row (`cargo test -p fgos --test backlog_add`).

## Non-goals

No `bugfix.yaml`. No audit workflow and no rename of `plan.yaml` (not asked). No new verb, persona or kernel feature.
`coding/deliver` keeps its own review step: a workflow cannot call another one here.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| investigate and review workflow definitions, investigate-cause task spec | workflow | data of the coding domain |
| `workType` on `backlog add` | workflow | a field of the existing door, checked by the existing classification check |
| intake judges the work type | workflow | a step of the existing intake skill |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Investigate before planning a bug](phase-01-investigate.md) | - | domains/coding/**, packages/workflow/rust/tests/definition.rs | 1 | draft |
| 2 | [Standalone review workflow](phase-02-review.md) | 1 | domains/coding/**, packages/workflow/rust/tests/definition.rs | 2 | draft |
| 3 | [Work type on backlog add](phase-03-add-work-type.md) | 2 | apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/backlog_add.rs, packages/work-item/contracts/backlog-door.v1.json | 3 | draft |
| 4 | [Work type at intake, docs](phase-04-intake-and-docs.md) | 3 | core/skills/fgos-clarifying/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, docs/platform/workflow/spec.md, changelog.d/261223-1023-investigate-and-standalone-review.md | 4 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Serial, because the first two phases share the registry, the compiled file and one test file.

## Owner questions

None. The owner settled the shape in chat on 2026-12-23.

## Risks and rollback

- A bug row that intake records as `feature` skips investigation: it behaves as today, and `fgos backlog set <id> --work-type bug` corrects it.
- A refuted report has no route of its own: the investigator closes the row as `wontfix` with the evidence.
- A case started by hand for `coding/review` is not yet proven to work; phase 2 proves it or stops and reports.
- Rollback: revert the plan branch's merge.
