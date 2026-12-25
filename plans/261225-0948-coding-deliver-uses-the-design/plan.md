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
  - packages/execution/engine/**
  - packages/session-host/**
  - core/task-specs/**
  - core/config-schema/**
  - core/config-standard/**
  - .fgos/config.yaml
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

- [core] A project may declare `capabilities.<cap>.unitVerify`; a unit with no verify of its own runs it, and falls back to `verify` when it is absent. The final gate keeps `verify`. A head session cannot patch `unitVerify`. Proof: `packages/execution/rust/tests/core_loops.rs` and the session-host permission tests.
- [core] This repository declares `unitVerify: fgos coding test run` for `code:implement`. Proof: `.fgos/config.yaml`.
- [core] For a guide run by a head role, `workflow propose` prints no `--verify` and requires no slice `verify`. Proof: `packages/workflow/rust/tests/propose.rs`.
- [core] An activity may declare `unit.persona`; a case run binds it to the producer seat, and a checker seat takes the persona of the guide's review activity. It survives `--resume`. Proof: tests in `packages/execution/engine/tests/unit_run.rs`.
- [core] `fgos workflow compile --check` fails on an unread key in an operation, activity or activity `unit`, and every packaged workflow passes. Loading an existing compiled file is not made stricter. Proof: `packages/workflow/rust/tests/compile.rs`.
- [core] `coding/deliver` and `coding/investigate` declare a persona for every activity that dispatches a worker. Proof: `fgos workflow show`.
- [core] Skills `fgos-leading` and `fgos-coding-leading` exist and the shaping, planning and delivering skills tell their leader to read both. Proof: `npm run build:skills` leaves no diff.
- [core] The delivering skill asks one review for a normal slice; a high or critical slice gets one more reader with the `red-team` agent. Proof: `domains/coding/skills/fgos-coding-delivering/SKILL.md`.
- [core][live-proof: secretary] Five plans delivered after the release: unit pass rate, ready-to-land time, parks and owner questions, against the 2026-12-24 measures (units passed 19 of 122, unit verify passed 5 of 51, median ready-to-done 10.7 hours).
- [debt-ok] `leading-a-plan.md` keeps only what a lead looks up; order sentences live in the workflow file.

## Non-goals

- The `approved` milestone and owner consent in `coding/deliver` stay as they are (owner question below).
- A lead still never implements.
- The final gate command (`capabilities.<cap>.verify`, p-bii76twi4s), `release check`, the fast lane, permissions and
  sandbox, coding knowledge inside core `propose`, and a tool for authoring workflows.

## Approach

- The unit check is project configuration, not a workflow string: a workflow ships to every project, and a fixed
  test command would pass empty or fail in a project it does not fit. The key is read from the main checkout.
- Rejected: the host reading the narrow command from a recorded slice list, because a lead-authored command would run
  outside its cage (`packages/run-supervisor/rust/src/head_relay.rs:129-130`).
- The command still runs branch code (tests, build scripts) outside the cage, as `cargo test --workspace` does today.
- Persona is read from the case's pinned definition where the unit is loaded and is kept in the unit record.
- Rejected: a red-team activity in the guide. `propose` refuses two review activities
  (`guide-activity-ambiguous`) and nothing would route it; the second reader stays a step of the delivering skill.
- impact-analysis: full by `fgos dispatch decide`; callers were traced with `rg`.

Risk map:

| component | risk | proof |
|---|---|---|
| unit check narrows from the whole workspace to affected tests | high: a miss reaches the integration step | the gate still runs `verify` on the whole tree |
| persona on a `reviewed` pattern | high: the checker could take the producer's persona | a test names both seats |
| compile rejects unread keys | medium: `deliver.yaml` carries `unit.kind` | allow `pattern, params, persona, capability, kind, step, units, seats, roleTasks`; compile every packaged workflow |
| moving order out of skill prose | medium: a lead loses a step no guard holds | phase 4 lists each removed sentence and its new place |
| release order | medium: prose changes at land, engine only at release | the delivering skill change ships with the same release |

## Authority map

| New thing | Model row | Note |
|---|---|---|
| activity unit persona at admission | workflow | extends `activity_unit_of` |
| unitVerify config key | workflow | a fallback before `verify`, same resolver |
| rejection of unread definition keys | workflow | extends the existing load checks |
| personas investigator and red-team | coding-domain | agent definitions |
| skills fgos-leading and fgos-coding-leading | coding-domain | prose only; fgos-leading is domain-free and sits in core/skills |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [engine: unit check key and persona](phase-01-engine-unit-keys.md) | - | packages/workflow/rust/**, packages/execution/rust/**, packages/execution/engine/**, packages/session-host/**, apps/fgos/tests/**, apps/fgos/src/wiring/**, core/config-schema/**, core/config-standard/**, .fgos/config.yaml, docs/platform/workflow/spec.md, core/skills/fgos-workflow/references/definition-syntax.md | 1 | draft |
| 2 | [lead skills](phase-02-lead-skills.md) | - | core/skills/fgos-leading/**, domains/coding/skills/fgos-coding-leading/**, domains/coding/skills/fgos-coding-shaping/**, domains/coding/skills/fgos-coding-planning/**, test/helpers/packaged-definitions.mjs, core/task-specs/** | 1 | draft |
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
| A new config key names a command the host runs outside the cage for each unit; heads cannot patch it | |

### Split
Phases by ownership, engine first; each phase is revertable alone, so no compatibility shim is added.

## Owner questions

- Should `coding/deliver` keep the owner consent on the integrated tree? Today leads land without reaching it. Default:
  unchanged, outside this plan.

## Risks and rollback

Undo order: activate the previous release, then revert the plan's merge commit, then re-open affected cases (an open
case keeps its pinned definition). A project without `unitVerify` behaves as before.

## Reality check

Reader: two fresh agents, a validator and a red team, neither of which wrote the plan.
Worst case: a project's unit check passes without running anything, or `propose` refuses every coding plan; both came from the first draft and are designed out.
Not checked: no test or build was run by the readers; the packaged workflows were not scanned for unread keys.

| finding | disposition |
|---|---|
| A second review activity makes `propose` refuse every plan and nothing routes it | accepted: no new activity, the delivering skill keeps the second reader for high risk |
| A fixed test command in the workflow passes empty or fails in other projects | accepted: replaced by the project key `unitVerify` |
| Unit persona also seats the checker | accepted: producer only, checker takes the review persona |
| Refusing unread keys rejects `deliver.yaml` and could drop old compiled files | accepted: compile only, with the allowed list |
| Engine crate, task-specs and config files were outside the footprint | accepted: footprint widened |
| `investigator` had no consumer | accepted: declared in investigate and shape |
| Changing persona or verify is not judged a loosening | rejected: the workflow no longer carries a command, and a persona grants no permission |
| Rollback ignored activation | accepted: undo order written |
| Branch code runs outside the cage during a unit check | deferred: already true of `cargo test`, stated in Approach and in the owner question |
