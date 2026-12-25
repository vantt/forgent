---
contract: plan-v1
title: coding/deliver puts each kind of knowledge where the design says
status: draft
created: 2026-12-25
blockedBy: []
base: 16189591aac545a9b3dbc097adee376085e2905f
source:
  - p-fpnoqe7x3q
footprint:
  - plans/261225-0948-coding-deliver-uses-the-design/**
  - packages/workflow/rust/**
  - packages/execution/rust/**
  - apps/fgos/tests/**
  - apps/fgos/src/wiring/**
  - core/agents/**
  - core/skills/**
  - core/instructions/**
  - domains/coding/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/**
  - .claude/agents/**
  - packages/agent-start-context/goldens/**
  - test/helpers/packaged-definitions.mjs
  - test/setup/**
  - docs/platform/workflow/spec.md
  - changelog.d/261225-0948-coding-deliver-uses-the-design.md
---

# coding/deliver puts each kind of knowledge where the design says

Mode: high-risk (flags: trust boundary, workflow definition contract, existing covered behaviour).

## Outcome

Workflow holds flow and guards, task-spec holds what goes in and comes out, skill holds judgment, persona holds stance.
A confined lead delivering a coding plan gets the declared persona and the declared unit check to every worker without
passing a shell command.

## Acceptance criteria

- [core] An activity of a guide workflow can declare `unit.persona` and `unit.verify`; a case run of that activity carries both to the unit. Proof: tests in `packages/workflow/rust/tests/admission.rs`.
- [core] `workflow propose` prints no `--verify` for a slice whose activity declares `unit.verify`, and does not require a slice `verify` then. Proof: `packages/workflow/rust/tests/propose.rs`.
- [core] `fgos workflow compile --check` fails on a key in an operation, activity or activity `unit` that the engine does not read, naming the file. Proof: `packages/workflow/rust/tests/compile.rs`.
- [core] `coding/deliver` declares a persona for every activity that dispatches a worker, and `unit.verify: fgos coding test run` for the writing ones. Proof: `fgos workflow show --id coding/deliver`.
- [core] Skills `fgos-leading` and `fgos-coding-leading` exist and the shaping, planning and delivering skills tell their leader to read both. Proof: `npm run build:skills` leaves no diff and `rg -l fgos-coding-leading domains/coding/skills` lists all three.
- [core] The delivering skill starts no second review by prose; a high or critical slice gets a red-team activity declared in `coding/deliver`. Proof: `fgos workflow show --id coding/deliver`.
- [core][live-proof: secretary] Five plans delivered after the release: unit pass rate, ready-to-land time, parks and owner questions are reported against the 2026-12-24 figures.
- [debt-ok] `leading-a-plan.md` keeps only what a lead looks up (commands, refusals); order sentences live in the workflow file.

## Non-goals

- The `approved` milestone and owner consent in `coding/deliver` stay as they are (owner question below).
- A lead still never implements.
- The final gate command (`capabilities.<cap>.verify`, p-bii76twi4s), `release check`, the fast lane, permissions and
  sandbox, coding knowledge inside core `propose`, and a tool for authoring workflows.

## Approach

- Unit verify and persona are read from the registered, pinned workflow definition at admission
  (`activity_unit_of`, today `pattern` and `params` only).
- Rejected: the host reading the narrow command from a recorded slice list. Verify runs outside the head's cage
  (`packages/run-supervisor/rust/src/head_relay.rs:129-130`), so a lead-authored command would cross that boundary.
- Rejected: `persona` on operations. The activity `unit` already carries `pattern` and is one place, not two.
- `fgos coding test run` selects the affected tests against main; it is the existing door, so no new runner. In a
  phase worktree it also covers earlier phases, which is wider and not wrong.
- Reused: `activity_unit_of`, the `unit.persona` and `unit.verify` fields of a Unit, the affected-test verb.
- impact-analysis: degraded (no graph query was run; callers were traced with `rg`).

Risk map:

| component | risk | proof |
|---|---|---|
| admission reads new unit keys | high: a branch must not choose its own check | the value comes from the case's pinned definition; test that a changed worktree file does not change it |
| compile rejects unread keys | medium: an existing project workflow stops compiling | compile every packaged workflow; the old compiled file stays in force on failure |
| persona on a `reviewed` pattern | medium: it may bind the producer only, or both seats | test names which seat gets it |
| moving order out of skill prose | medium: a lead loses a step no guard holds | phase 4 lists each removed sentence and its new place |

## Authority map

| New thing | Model row | Note |
|---|---|---|
| activity unit persona and verify at admission | workflow | extends `activity_unit_of` |
| rejection of unread definition keys | workflow | extends the existing load checks |
| personas investigator and red-team | coding-domain | agent definitions |
| skills fgos-leading and fgos-coding-leading | coding-domain | prose only; fgos-leading is domain-free and sits in core/skills |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [engine reads unit persona and verify](phase-01-engine-unit-keys.md) | - | packages/workflow/rust/**, packages/execution/rust/**, apps/fgos/tests/**, apps/fgos/src/wiring/**, docs/platform/workflow/spec.md, core/skills/fgos-workflow/references/definition-syntax.md | 1 | draft |
| 2 | [lead skills](phase-02-lead-skills.md) | - | core/skills/fgos-leading/**, domains/coding/skills/fgos-coding-leading/**, domains/coding/skills/fgos-coding-shaping/**, domains/coding/skills/fgos-coding-planning/**, test/helpers/packaged-definitions.mjs | 1 | draft |
| 3 | [personas and the deliver workflow](phase-03-personas-and-deliver.md) | 1 | core/agents/**, domains/coding/workflows/**, domains/coding/compiled.json, packages/agent-start-context/goldens/**, .claude/agents/** | 2 | draft |
| 4 | [delivering prose and task-specs](phase-04-delivering-prose.md) | 2, 3 | domains/coding/skills/fgos-coding-delivering/**, domains/coding/task-specs/**, core/skills/fgos-workflow/references/leading-a-plan.md | 3 | draft |
| 5 | [integration and closing](phase-05-integration.md) | 1, 2, 3, 4 | .agents/skills/**, .claude/skills/**, plugins/fgOS/**, changelog.d/261225-0948-coding-deliver-uses-the-design.md, plans/261225-0948-coding-deliver-uses-the-design/reports/** | 4 | draft |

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
| The unit check for coding slices becomes a command declared in the workflow and run by the host outside the cage | |

### Split
Phases by ownership, engine first; each phase is revertable alone, so no compatibility shim is added.

## Owner questions

- Should `coding/deliver` keep the owner consent on the integrated tree? Today leads land without reaching it. Default:
  unchanged, outside this plan.

## Risks and rollback

A release carrying phase 1 with an old definition behaves as today: no new keys, nothing read. Revert the plan's merge
commit to roll back; an open case keeps its pinned definition.
