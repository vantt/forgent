---
contract: plan-v1
title: "A plan is checked once, not once per workflow case"
status: draft
blockedBy: []
source:
  - p-ayyx5yr4lw
  - plans/reports/analysis-261225-0824-lead-workflow-design-review.md
footprint:
  - plans/261226-1853-plan-check-once/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/item_discovery.rs
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/src/wiring/workflow_start.rs
  - apps/fgos/tests/start_context.rs
  - apps/fgos/tests/workflow_verbs.rs
  - changelog.d/261226-1900-plan-checked-once.md
  - docs/platform/workflow/spec.md
  - domains/coding/compiled.json
  - domains/coding/skills/fgos-coding-delivering/SKILL.md
  - domains/coding/workflows/deliver.yaml
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/work-item/rust/src/render/artifact.rs
  - packages/work-item/rust/tests/render/artifact.rs
  - packages/workflow/rust/src/admission/port.rs
  - packages/workflow/rust/src/admission/rules.rs
  - packages/workflow/rust/src/definition/compile.rs
  - packages/workflow/rust/src/definition/guide.rs
  - packages/workflow/rust/src/digests.rs
  - packages/workflow/rust/src/inherit.rs
  - packages/workflow/rust/src/ledger/state.rs
  - packages/workflow/rust/src/projection.rs
  - packages/workflow/rust/src/propose/mod.rs
  - packages/workflow/rust/src/proposer.rs
  - packages/workflow/rust/src/runtime.rs
  - packages/workflow/rust/src/start.rs
  - packages/workflow/rust/tests/admission.rs
  - packages/workflow/rust/tests/case_state.rs
  - packages/workflow/rust/tests/definition.rs
  - packages/workflow/rust/tests/projection.rs
  - packages/workflow/rust/tests/proposer.rs
created: 2026-12-26
base: 5a63981c05c3937523ffbac8f7ba95944392a3b4
---

# A plan is checked once, not once per workflow case

## Outcome

The plan check runs when the lead receives a plan. Later cases of that plan take it over; a new check is asked for only
when the plan's authored content changes or main changes a file the plan names (owner, 2026-12-25/26).

## Non-goals

No change to what the plan check judges, and no fix of the existing pin path named under Left open.

## What was reused

`inherits` on `case.opened` (RUL-WF-31) and its projection, the pinned subject of a milestone (RUL-WF-44), the
work-item door's phase table and frontmatter keys. New: activity key `scope: plan`, `plan` on `case.opened`, and the
plan-content digest (RUL-WF-46).

## Acceptance criteria

1. [core] A second case of an unchanged plan, opened with `--plan`, starts with `plan-validated` achieved.
2. [core] A change of the plan's content, or of a named file on main, leaves it unreached; the door's status writes do
   not count as a change.
3. [core] A confined lead's `workflow start` is always given its own plan.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| activity key `scope: plan`, `plan` on `case.opened` | `workflow` | extends the existing case inheritance |

## Phases

One phase, done on branch `project/plan-check-once`: the engine key and digest, the relay flag, the skill and spec text,
with their tests.

## Owner questions

None. The owner asked for this change on 2026-12-26.

## Unattended run

### Host steps

None: the branch lands with the owner's consent and takes effect at the next release on this machine.

### Cleanup

Nothing beyond the rule.

### Beyond the rule

Nothing.

### Split

One step; the reverse path is reverting the merge commit.

## Risks and rollback

A plan file named only by its bare file name is not compared with main, so a change there is missed. Rollback: revert
the merge commit; cases opened meanwhile keep their recorded facts.

## Left open

RUL-WF-44's `plan.md` pin of a `gate-verdict` or `plan-check` without `scope: plan` builds `plans/plans/<name>/plan.md`
from a Unit record that names `plans/<name>`, so it never pins, and the medium-risk rows of RUL-WF-43 are never asked
for. Fixing it newly refuses validations, so it is its own item.
