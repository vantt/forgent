---
contract: plan-v1
title: "Each rule about how work is done has one home, and the workflow file is the entry point"
status: draft
blockedBy: []
footprint:
  - plans/261223-1413-rule-homes-and-workflow-entry-point/**
  - core/skills/**
  - core/agents/**
  - core/instructions/head-first-step-lead.md
  - core/instructions/head-first-step-planner.md
  - core/instructions/head-first-step-shaper.md
  - core/task-specs/**
  - core/config-standard/runner.yaml
  - domains/coding/**
  - docs/knowledge/how-to-write-a-task-spec/**
  - docs/platform/workflow/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/work-state/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/human-gate/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/terminal-control/spec.md
  - docs/platform/runner/spec.md
  - docs/platform/agent-start-context/spec.md
  - docs/platform/herdr-web-dashboard/spec.md
  - docs/reading-map.md
  - packages/workflow/**
  - packages/work-item/**
  - packages/questions/**
  - packages/human-gate/**
  - packages/agent-start-context/**
  - packages/supervision/rust/src/fast_lane.rs
  - packages/supervision/rust/tests/**
  - packages/host-runtime/contracts/command-manifest.json
  - packages/git/contracts/mutation-census.v1.json
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/src/wiring/workflow_start.rs
  - apps/fgos/src/wiring/item_discovery.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/human_gate.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/head_session/**
  - apps/fgos/tests/**
  - test/setup/**
  - test/skills/**
  - test/docs/**
  - test/workflow/**
  - test/cli/fgos-manifest.test.mjs
  - test/scripts/fixtures/fast-lane-plan/phase-01-fast-lane.md
  - changelog.d/261223-1413-rule-homes-and-workflow-entry-point.md
  - .agents/skills/**
  - .claude/skills/**
  - .claude/agents/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
source:
  - plans/discussions/ds-36yq5wi7h7-rule-homes/DISCUSSION.md
  - p-ujgl4hfxm4
base: 946dd3043426dd4d83f473cdd71599260a2bbd5c
created: 2026-12-23
---

# Each rule about how work is done has one home

Mode: high-risk (it renames a stored stage, changes the workflow engine and replaces the lead's procedure).
Bound discussion `ds-36yq5wi7h7`, decisions D1 to D14 (§4) and design (§6). Read §6 before any phase.

## Outcome

To learn what a stage of coding work receives, who does it, with which task-spec and skill, and what it leaves, a session
reads one workflow file, and that file says what really happens. A feature and a bug both walk the whole chain and skip no
declared milestone. Every other file about how work is done points there and repeats nothing.

## Current state (read 2026-12-23 at the base commit)

- `core/skills` and `domains/coding/skills` hold 468,904 + 125,948 = **594,852 bytes** (tracked files, `_shared` included).
  This is the number criterion 11 is measured against.
- `variants` of a decision is parsed (`normalize_decision_variants`, `packages/workflow/rust/src/definition/guide.rs`) and
  then dropped: `route_points` in `projection.rs` copies only `should`, `mayInstead`, `reason`, `listedRoutesOnly`.
  A case does not record its work type.
- `DEFAULT_GUIDE = "coding/deliver"` (`packages/workflow/rust/src/propose/mod.rs`) also gives `propose --request` its domain.
  Propose finds its judge and validate activities by shape, but names two milestones when it looks for a case to inherit.
  `coding_routes` in `apps/fgos/src/wiring/supervision.rs` already loads the route table.
- Three tests of `packages/workflow/rust/tests/definition.rs` repeat the content of the shipped coding workflows, and
  `projection.rs` in the same directory runs on the shipped route table.
- `exploring` is a root stage in `work-item-vocabulary.v2.json`, which the work-item and workflow crates both compile in.
  An unknown ceiling is **ignored** by `query/ready.rs`, `query/value.rs` and `past_ceiling` in `records.rs`, so a
  release that does not know a stage name would let an item pass its ceiling.
- The question store relaxes its shape for stage `discovery` or `exploring`, and for `shaping` on a `discussion:` ref.
  The local question cache holds 100 questions with `shaping` and none with `exploring`.
- `head-first-step-<persona>` units in `core/instructions/` are the text of a head's opening task.

Prior art: `variants` and the route table came with the bug route (`bd6038ca9a`); a shipped skill was last retired in
`6943966d04` and `56b345b905`, whose file sets show what a removal touches. D-ADR0070 stays in force: the workflow states
what is allowed and records progress, the agent chooses the order.

## Decisions of this plan

1. **Names.** The doctrine about the workflow system is the core skill `fgos-workflow`. The quality check is the core skill
   `fgos-quality-check`. The two new coding skills are `fgos-coding-investigating` and `fgos-coding-delivering`.
2. **The end-of-plan review is reused, not built.** Plan `261222-1805-approve-then-finish` already adds an independent
   reader and makes `fgos coding plan check --as ready` fail without its record. That is the plan half of D12, so phase 8
   waits for it and adds only the red-team rule and the `deliver` half. Rejected: a second enforcement of the same rule.
3. **One read at the start of `deliver`.** `judge-ambiguity` and `validate-plan` leave `deliver.yaml`; one activity
   `check-plan` answers "still needed, still true against the code". Its task-spec says that a `lane: fast` plan, which
   nobody has reviewed, gets the full `validate-plan` criteria in that same read. No code branches on the lane.
4. **An old stage name is an alias in the vocabulary contract**, read in one place. Stored events are never rewritten (L3).
5. **`shaping` as a question stage becomes `shape` too**, so one field does not carry two words for one stage. Both old
   words stay readable.
6. **`investigate` puts out only what it declares.** `refuted` and `inconclusive` become an `open` discussion with the
   evidence, where the owner closes the row or supplies what is missing. Rejected: the host closing a row as `wontfix`
   from worker text.
7. **`propose` asks the route table** for `plan:ready`. The domain is the `domain` fact of the plan's source row; without
   one, the only domain whose table has that row; more than one is refused by name and asks for `--guide`.

## Acceptance criteria

Numbered as in the discussion, where the owner approved the marks.

1. [core] Every skill, task-spec, input and output declared in the eight coding workflows is what the session really uses,
   and no coding workflow, task-spec or skill tells anyone to write `CONTEXT.md`. Check:
   `node --test test/setup/packaged-definitions.test.mjs`; `git grep -n 'CONTEXT\.md' -- domains/coding core/skills core/agents`
   finds nothing that instructs a session to write or read one.
2. [core] `shape` is the only name. Check: `git grep -nE 'fgos-coding-exploring|lock-decisions|contextApprove' -- core domains packages apps`
   finds only the one place that reads old records, its test, and recorded contract vectors.
3. [core] The engine answers the next activity from the `variants` of the case's work type; a bug that enters `shape`
   directly is sent to `investigate-cause` first; no product code names `bug`. Check: `cargo test -p fgos-workflow`, and
   `git diff <base> -- 'packages/workflow/rust/src' 'apps/fgos/src'` adds no line with the literal `"bug"`.
4. [core] A plan written from a discussion that carries a cause report takes the reproduction as an acceptance criterion,
   red before and green after. Check: read `domains/coding/task-specs/shape-plan.md` and `implement-item.md`.
5. [core] The contradictions of discussion §3 rows 5 to 10 are gone. Check: the closing report lists each row with the line
   that now holds the rule and the line that was removed.
6. [core] `investigate` is started like `discover`, and leaves a discussion as its workflow declares. Check:
   `cargo test -p fgos-workflow` and `cargo test -p fgos --test all workflow_verbs`.
7. [core] Every new discussion names its source row. Check: read the creation step of `fgos-shaping` and `fgos-secretary`.
8. [core] Stage `exploring` is renamed `shape`, and old data is still readable. Check:
   `cargo test -p fgos-work-item -p fgos-workflow -p fgos-questions`, with one test that reads an old record.
9. [core] There is exactly one doctrine about the workflow system, with its three parts: syntax, quality standard, operation
   by the engine; other skills point to it and do not repeat it. Check: `core/skills/fgos-workflow/`; the file
   `core/skills/_shared/coordination-driver.md` is gone.
10. [core] Each coding workflow names its own expert skill in its file, and one that only runs commands says it needs none; no such
    skill repeats the syntax or the commands of the engine. Check: read the eight files with the phase 6 skill.
11. [core] The total size of the core and coding skills is below 594,852 bytes. Check:
    `git ls-files core/skills domains/coding/skills | tr '\n' '\0' | xargs -0 cat | wc -c`.
12. [core] The specs of supervision, work-item and workflow state the same boundary of the three systems, and no
    orchestrator skill retells the chain of stages or how value is computed. Check: read the three spec sections and the
    `fgos-supervisor` and `fgos-secretary` skills.
13. [core] One skill checks quality against a task-spec, and it was tried on at least three kinds of product: a plan, a
    discussion and a workflow file. Check: three reports `reports/quality-check-*.md`.
14. [core] Changing the content of a coding workflow or of the route table needs no `.rs` change: tried with one real
    change, the test suite stays green. Check: `reports/workflow-edit-trial.md` with the diff and the test output.
15. [core] Every core and coding `SKILL.md` is about 10 KB or less, or the reason is written in this plan; each reference has a
    line in `SKILL.md` that says when to open it. Check: `wc -c core/skills/*/SKILL.md domains/coding/skills/*/SKILL.md`.
16. [core][live-proof: supervisor] A real bug goes from `item:init` to `plan:done` through `investigate`.
17. [core] A normal plan becomes `ready` only after the shape check and a review. At the start of `deliver` a plan that is no
    longer needed, or no longer matches the code, goes back to `plan`. A fast-lane plan is reviewed once, at `deliver`.
    Check: `cargo test -p fgos-coding --test all plan_check` and `cargo test -p fgos-workflow propose`.

## Non-goals

- `AGENTS.md` rules, except the generated block; the value of the key `kind: guide`; making agents follow a fixed order.
- Making the engine hold a session-run stage (`shape`, `plan`) to its milestones: those are read and followed.
- Moving triage out of the supervision code, or the procedures out of the keeper: row `p-ccrjnfiha7`.
- What plan `261222-1720` builds; the domains council and marketing, except the core skills they share.
- Renaming `validateApprove` (row `p-j25efa44vd`), and giving old discussions a row.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Skill `fgos-workflow`: the doctrine about workflow files and their engine | workflow | text only; survivor: fgos-workflow; retired: core/skills/_shared/coordination-driver.md |
| Skill `fgos-quality-check`: judges one product against its task-spec | coding-domain | text only; reuses the finding table of `review-item`; survivor: fgos-quality-check; retired: the judging parts of domains/coding/skills/fgos-coding-validating/SKILL.md |
| Skill `fgos-coding-delivering`: worktrees, merges, land and review of a coding plan | coding-domain | text only; survivor: fgos-coding-delivering; retired: core/skills/fgos-lead/SKILL.md |
| Skill `fgos-coding-investigating` | coding-domain | text only |
| Work-type variant of a decision decides the next activity | workflow | at: packages/workflow/rust/src/projection.rs |
| `propose` resolves its guide from the route table | workflow | at: packages/workflow/rust/src/propose/mod.rs; survivor: the route table; retired: `DEFAULT_GUIDE` |
| Stage alias of the work-item vocabulary | work-item | at: packages/work-item/rust/src/model/vocabulary.rs |
| Head opening names the workflow of its hop | agent-start-context | at: packages/agent-start-context/rust/src/head.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Where a rule lives, and one doctrine for workflows](phase-01-rule-homes-and-workflow-doctrine.md) | - | docs/knowledge/how-to-write-a-task-spec/**, core/skills/fgos-workflow/**, core/skills/_shared/coordination-driver.md, core/skills/fgos-cook/**, core/skills/fgos-advise/**, core/skills/fgos-run/** | 1 | draft |
| 2 | [The engine is proved with sample workflows](phase-02-engine-proved-with-samples.md) | - | packages/workflow/rust/src/propose/**, packages/workflow/rust/tests/**, packages/workflow/contracts/propose/**, apps/fgos/src/wiring/workflow.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/workflow_verbs.rs, docs/platform/workflow/spec.md | 1 | draft |
| 3 | [The code knows `shape`, and the context gate is gone](phase-03-stage-name-and-context-gate.md) | - | packages/work-item/**, packages/questions/**, packages/human-gate/**, packages/workflow/rust/src/definition/validate.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/cli_tests.rs, packages/host-runtime/contracts/command-manifest.json, test/cli/fgos-manifest.test.mjs, docs/platform/work-state/spec.md, docs/platform/questions/spec.md, docs/platform/human-gate/spec.md | 1 | draft |
| 4 | [One `shape`, and the discussion replaces CONTEXT.md](phase-04-one-shape.md) | 1, 2, 3 | domains/coding/**, core/skills/fgos-shaping/**, core/skills/fgos-clarifying/**, core/skills/fgos-researching/**, core/skills/fgos-routing/**, core/skills/fgos-cook/references/case-and-doors.md, core/skills/_shared/**, core/task-specs/**, core/config-standard/runner.yaml, core/agents/planner.yaml, core/agents/shaper.yaml, core/agents/fgos-placeholder.yaml, core/instructions/head-first-step-planner.md, core/instructions/head-first-step-shaper.md, packages/agent-start-context/goldens/**, docs/platform/runner/spec.md, docs/platform/herdr-web-dashboard/spec.md, docs/reading-map.md, test/setup/gitignore-docs-history-not-excluded.test.mjs, test/skills/** | 2 | draft |
| 5 | [The lead follows the workflow it finds](phase-05-lead-follows-the-workflow.md) | 4 | core/skills/fgos-lead/**, core/skills/fgos-workflow/**, domains/coding/**, core/agents/lead.yaml, core/instructions/head-first-step-lead.md, packages/agent-start-context/**, apps/fgos/src/wiring/head_session/**, apps/fgos/tests/outside_text.rs, packages/supervision/rust/src/fast_lane.rs, packages/supervision/rust/tests/**, test/scripts/fixtures/fast-lane-plan/phase-01-fast-lane.md, docs/platform/observe/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/terminal-control/spec.md, docs/platform/agent-start-context/spec.md, docs/reading-map.md | 3 | draft |
| 6 | [Quality check, investigation, review and cleanup skills](phase-06-quality-check-and-stage-skills.md) | 5 | core/skills/fgos-quality-check/**, domains/coding/**, plans/261223-1413-rule-homes-and-workflow-entry-point/reports/** | 4 | draft |
| 7 | [Three systems, smaller skills, first land](phase-07-three-systems-and-first-land.md) | 6 | core/skills/**, domains/coding/skills/**, docs/platform/supervision/spec.md, docs/platform/work-state/spec.md, docs/platform/workflow/spec.md, docs/reading-map.md, packages/git/contracts/mutation-census.v1.json, .agents/skills/**, .claude/skills/**, .claude/agents/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, test/setup/**, test/skills/**, test/docs/**, changelog.d/261223-1413-rule-homes-and-workflow-entry-point.md, plans/261223-1413-rule-homes-and-workflow-entry-point/** | 5 | draft |
| 8 | [Two plan checks, two questions](phase-08-two-plan-checks.md) | 7 | domains/coding/workflows/plan.yaml, domains/coding/workflows/deliver.yaml, domains/coding/task-specs/check-plan.md, domains/coding/task-specs/validate-plan.md, domains/coding/task-specs/judge-ambiguity.md, domains/coding/skills/fgos-coding-planning/**, domains/coding/skills/fgos-coding-delivering/**, domains/coding/skills/fgos-coding-validating/**, packages/workflow/rust/src/propose/**, packages/workflow/rust/tests/propose.rs, packages/workflow/contracts/propose/**, packages/supervision/rust/src/fast_lane.rs | 6 | parked |
| 9 | [The milestones of a bug](phase-09-bug-milestones.md) | 7 | domains/coding/workflows/shape.yaml, domains/coding/workflows/investigate.yaml, domains/coding/task-specs/investigate-cause.md, domains/coding/task-specs/shape-plan.md, domains/coding/task-specs/implement-item.md, domains/coding/skills/fgos-coding-investigating/**, packages/workflow/rust/src/projection.rs, packages/workflow/rust/src/runtime.rs, packages/workflow/rust/src/start.rs, packages/workflow/rust/src/records.rs, packages/workflow/rust/src/ledger/**, packages/workflow/rust/tests/projection.rs, packages/workflow/rust/tests/case_state.rs, apps/fgos/src/wiring/workflow_start.rs, apps/fgos/src/wiring/item_discovery.rs, apps/fgos/tests/workflow_verbs.rs, docs/platform/workflow/spec.md | 6 | parked |
| 10 | [Integrate, try a workflow edit, close](phase-10-integrate-and-close.md) | 8, 9 | domains/coding/compiled.json, packages/git/contracts/mutation-census.v1.json, .agents/skills/**, .claude/skills/**, .claude/agents/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, changelog.d/261223-1413-rule-homes-and-workflow-entry-point.md, plans/261223-1413-rule-homes-and-workflow-entry-point/** | 7 | draft |

**Two land points.** The plan branch lands after wave 5 (phase 7), because everything up to there is complete without the two
parked phases, and again after wave 7.

**Generated copies.** Phases 1 to 6, 8 and 9 do not write the rendered skill copies, the census or the rules file.
Until phase 7 or 10 regenerates them, drift of those files is the only red a phase may leave; phases 8 and 9 may also leave
`domains/coding/compiled.json` stale. Any other red blocks the phase.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate before each land point | fgos release check --worktree <path> | lead |
| land the plan branch at each land point | fgos land 261223-1413-rule-homes-and-workflow-entry-point/plan | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Two lands instead of one: each leaves the system coherent, and the first does not wait for two other plans. Inside each land
the change is whole: every caller moves and the old path is deleted in the same land, with no shim. The way back is one
`git revert` per land (see the stage name under Risks).

## Owner questions

None. The owner approved the design and every criterion mark in the discussion on 2026-12-23.

## Risks and rollback

- **A release that does not know `shape` ignores that ceiling** and could take an item past it. The machines share one
  record. So `--ceiling shape` must not be written before every machine runs a release that carries phase 3. The
  changelog says so, and the lead asks for the row through `coordination-help` at the first land.
- **Reverting the first land** leaves any `shape` value already written unreadable to the old code. Before a revert, look
  for such values and set them again under the old name.
- **The lead's own procedure is replaced while leads run.** Running leads read the activated release, so nothing changes
  for them until a release is activated. Phase 5 keeps every refusal code and fast-lane rule, and proves it with a table.
- **Overlap with running plans** `261223-0703` (lead, supervisor, secretary, `cleanup.yaml`), `261222-1805` (planning,
  shaping, validating, plan contract) and `261222-1351` (`records.rs`). Overlap is met at refresh: whoever lands second
  carries the other's new sentences into their new home. Phases 5 and 7 check that none was lost.
- **Cutting text can drop a rule.** Each phase that removes text writes a table: sentence removed, where it now lives, or why
  it is dead. The reviewer checks the table against the diff.
- **The live proof needs a real bug** and an activated release; it becomes a follow-up row and does not hold the plan.
