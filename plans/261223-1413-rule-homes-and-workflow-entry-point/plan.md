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
  - domains/council/compiled.json
  - domains/council/AGENTS.md
  - domains/marketing/compiled.json
  - package.json
  - scripts/build-domain-registry.mjs
  - scripts/lib/domain-dirs.mjs
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - domains/coding/**
  - docs/knowledge/how-to-write-a-task-spec/**
  - docs/platform/workflow/spec.md
  - docs/platform/packaging-distribution/**
  - docs/platform/domainization/architecture/domainization.md
  - docs/platform/README.md
  - docs/platform/component-boundary.md
  - docs/platform/supervision/spec.md
  - docs/platform/work-state/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/human-gate/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/terminal-control/spec.md
  - docs/platform/runner/spec.md
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
  - docs/platform/agent-start-context/spec.md
  - docs/platform/herdr-web-dashboard/spec.md
  - docs/reading-map.md
  - packages/workflow/**
  - packages/execution/rust/src/declared_stamp.rs
  - packages/execution/rust/src/lib.rs
  - packages/execution/rust/src/run_unit_contract.rs
  - packages/execution/rust/src/run_result/evidence.rs
  - packages/execution/rust/tests/**
  - packages/execution/contracts/**
  - packages/execution/engine/src/assignment/**
  - packages/execution/engine/src/assignment_runner/**
  - packages/execution/engine/src/unit_run/**
  - packages/execution/engine/tests/**
  - packages/execution/node-addon/src/execution.rs
  - packages/work-item/**
  - packages/questions/**
  - packages/human-gate/**
  - packages/agent-start-context/**
  - packages/supervision/rust/src/fast_lane.rs
  - packages/supervision/rust/tests/**
  - packages/host-runtime/contracts/**
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/component-authority/model/**
  - packages/git/contracts/mutation-census.v1.json
  - apps/fgos/src/wiring/unit_run_host/**
  - apps/fgos/src/wiring/execution_routes.rs
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/src/wiring/workflow_start.rs
  - apps/fgos/src/wiring/doctor/**
  - apps/fgos/src/help.rs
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
  - test/architecture.test.mjs
  - test/cli/fgos-manifest.test.mjs
  - test/scripts/**
  - test/cli/fgos-workflow.test.mjs
  - test/cli/fgos-case-doors.test.mjs
  - test/git/e2e-consumer-noncoding.test.mjs
  - test/helpers/**
  - test/node-files-baseline.txt
  - test/suite-baseline.json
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
  - p-gjqhiupqk3
  - p-qlbwhu5zwd
base: c48ebb3c7965e6914b3a9e91fba022aa3a3f4d8f
created: 2026-12-23
---

# Each rule about how work is done has one home

Mode: high-risk (it renames a stored stage, changes the workflow engine and replaces the lead's procedure).
Bound discussion `ds-36yq5wi7h7`, decisions D1 to D14 (§4) and design (§6). Read §6 before any phase.

## Outcome

To learn what a stage of coding work receives, who does it, with which task-spec and skill, and what it leaves, a session
reads one workflow with one command, and what it reads is what the engine runs. A feature and a bug both walk the whole chain and skip no
declared milestone. Every other file about how work is done points there and repeats nothing.

## Current state (read 2026-12-23; sizes and the approval step at the base commit)

- `core/skills` and `domains/coding/skills` hold **604,035 bytes** (tracked files, `_shared` included), 9,183 more than before plan
  `261222-1805` landed. This is the number criterion 11 is measured against.
- Since `261222-1805`, a discussion becomes `settled` and a plan `ready` only on the owner's `Approve` to a question at stage
  `approve-end-state`; the door refuses a planner, a shaper and any other head without it. A plan also needs its `Reality check` section, written by a fresh reader.
- `variants` of a decision is parsed (`normalize_decision_variants`, `packages/workflow/rust/src/definition/guide.rs`) and
  then dropped: `route_points` in `projection.rs` copies only `should`, `mayInstead`, `reason`, `listedRoutesOnly`.
  A case does not record its work type.
- `DEFAULT_GUIDE = "coding/deliver"` (`packages/workflow/rust/src/propose/mod.rs`) also gives `propose --request` its domain.
  Propose finds its judge and validate activities by shape, but names two milestones when it looks for a case to inherit.
  `coding_routes` in `apps/fgos/src/wiring/supervision.rs` already loads the route table.
- Three tests of `packages/workflow/rust/tests/definition.rs` repeat the content of the shipped coding workflows, and
  `projection.rs` in the same directory runs on the shipped route table.
- `exploring` is a root stage in `work-item-vocabulary.v2.json`, which the work-item and workflow crates both compile in.
  A release that does not know a ceiling's name treats it two ways: `query/ready.rs` and `past_ceiling` in `records.rs` let the
  item pass, while `reaches` in `query/value.rs` never pulls it.
- The question store relaxes its shape for stage `discovery` or `exploring`, and for `shaping` on a `discussion:` ref.
  The local question cache holds 100 questions with `shaping` and none with `exploring`.
- `head-first-step-<persona>` units in `core/instructions/` are the text of a head's opening task.

- The engine parses all workflow YAML of the main checkout, then of the release, on each load. An edit on main is in force at once, and one refused
  file stops all of them. `domains/coding/compiled.json` holds the workflows too, but only the backlog door reads it, for the registry.
- Whether an activity may write is read from `effects` in the workflow file (`guard_entry`, `admission/rules.rs`), but which
  proof it owes is read from its operation **name**, through a list in `packages/execution/rust/src/declared_stamp.rs`.

Prior art: `variants` and the route table came with the bug route (`bd6038ca9a`); a shipped skill was last retired in
`6943966d04` and `56b345b905`, whose file sets show what a removal touches. D-ADR0070 stays in force: the workflow states
what is allowed and records progress, the agent chooses the order.

## Decisions of this plan

1. **Names.** The doctrine about the workflow system is the core skill `fgos-workflow`. The quality check is the core skill
   `fgos-quality-check`. The two new coding skills are `fgos-coding-investigating` and `fgos-coding-delivering`.
2. **The end-of-plan review is reused, not built.** Plan `261222-1805-approve-then-finish` (done) added an independent
   reader and makes `fgos coding plan check --as ready` fail without its record. That is the plan half of D12, so phase 10
   adds only the red-team rule and the `deliver` half. Rejected: a second enforcement of the same rule.
3. **One read at the start of `deliver`.** `judge-ambiguity` and `validate-plan` leave `deliver.yaml`; one activity
   `check-plan` answers "still needed, still true against the code". Its task-spec says that a `lane: fast` plan, which
   nobody has reviewed, gets the full `validate-plan` criteria in that same read. No code branches on the lane.
   The new operation has a receipt shape of its own (two cited answers) and keeps the pin on `plan.md`, and "back to `plan`" is a
   `blocked` claim, the only one that leaves the milestone unreached.
4. **An old stage name is an alias in the vocabulary contract**, read in one place. Stored events are never rewritten (L3).
5. **`shaping` as a question stage becomes `shape` too**, so one field does not carry two words for one stage. Both old
   words stay readable.
6. **`investigate` puts out only what it declares.** `refuted` and `inconclusive` become an `open` discussion with the
   evidence, where the owner closes the row or supplies what is missing. Rejected: the host closing a row as `wontfix`
   from worker text.
7. **`propose` asks the route table** for `plan:ready`. The domain is the `domain` fact of the plan's source row; without
   one, the only domain whose table has that row; more than one is refused by name and asks for `--guide`.
8. **D9 in full: the workflow file says which proof an operation owes** (owner's answer to `q-cnuynahl7t`). One key, `proof`, beside
   the existing `effects`. Rust keeps what data may not loosen: how each kind is checked, and that a read-only role never
   writes. A forgotten `proof` is refused at load, not defaulted. A proof kind never seen before still needs code, because it is a new
   check. Rejected: the key in the task-spec, a markdown file the engine does not read.
9. **The YAML is the source, the compiled form is what runs and what agents read** (owner, chat, 2026-12-23). `fgos workflow compile` checks everything
   and writes a data file; the engine reads only that; an agent gets one workflow with `fgos workflow show <id>`, and skills name the command, never the
   file. The form stays in the repository beside its source, so putting an edit in force is a compile and a land, and every machine gets it by git. Rejected: a
   form kept per machine under `.fgos`, which lets two machines run different workflows. A change that loosens needs the owner's `Approve`.
   From phase 4 on, "read the workflow" in any text this plan writes means that command.

## Acceptance criteria

Criteria 1 to 17 are numbered as in the discussion, where the owner approved the marks; 18 and 19 come from the owner's
later choice of the compiled form (row `p-gjqhiupqk3`).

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
6. [core] `investigate` is started automatically, like `discover`, and leaves a discussion as its workflow declares. Check:
   `cargo test -p fgos-workflow` and `cargo test -p fgos --test all workflow_verbs`.
7. [core] Every new discussion names its source row. Check: read the creation step of `fgos-shaping` and `fgos-secretary`.
8. [core] Stage `exploring` is renamed `shape`, and old data is still readable. Check:
   `cargo test -p fgos-work-item -p fgos-workflow -p fgos-questions`, with one test that reads an old record.
9. [core] There is exactly one doctrine about the workflow system, with its three parts: syntax, quality standard, operation
   by the engine; other skills point to it and do not repeat it. Check: `core/skills/fgos-workflow/`; the file
   `core/skills/_shared/coordination-driver.md` is gone.
10. [core] Each coding workflow names its own expert skill in its file, and one that only runs commands says it needs none; no such
    skill repeats the syntax or the commands of the engine. Check: read the eight files with the phase 7 skill.
11. [core] The total size of the core and coding skills is below 604,035 bytes, its size at the base commit. Check:
    `git ls-files core/skills domains/coding/skills | tr '\n' '\0' | xargs -0 cat | wc -c`.
12. [core] The specs of supervision, work-item and workflow state the same boundary of the three systems, and no
    orchestrator skill retells the chain of stages or how value is computed. Check: read the three spec sections and the
    `fgos-supervisor` and `fgos-secretary` skills.
13. [core] One skill checks quality against a task-spec, and it was tried on at least three kinds of product: a plan, a
    discussion and a workflow file. Check: three reports `reports/quality-check-*.md`.
14. [core] Changing the content of a coding workflow or of the route table, or adding an operation that owes an existing kind of
    proof, needs no `.rs` change: tried with one real change of each, the test suite stays green. Check:
    `reports/workflow-edit-trial.md` with the diffs and the test output.
15. [core] Every core and coding `SKILL.md` is about 10 KB or less, or the reason is written in this plan; each reference has a
    line in `SKILL.md` that says when to open it. Check: `wc -c core/skills/*/SKILL.md domains/coding/skills/*/SKILL.md`.
16. [core][live-proof: supervisor] A real bug goes from `item:init` to `plan:done` through `investigate`.
17. [core] A normal plan becomes `ready` only after the shape check and a review. At the start of `deliver` a plan that is no
    longer needed, or no longer matches the code, goes back to `plan`. A fast-lane plan is reviewed once, at `deliver`.
    Check: `cargo test -p fgos-coding --test all plan_check` and `cargo test -p fgos-workflow propose`.
18. [core] An edited workflow file changes nothing until `fgos workflow compile` passes; a failed compile leaves the form in force as it was; a
    change that loosens (phase 16 step 4 lists how) is refused without the owner's `Approve`. Check: `cargo test -p fgos-workflow`.
19. [core] An agent reads exactly one workflow, the one in force, with `fgos workflow show <id>`, and no skill, persona or opening sends a
    follower to a YAML path or to `compiled.json`. Check: `cargo test -p fgos --test all workflow_verbs`, and the grep of phase 17.

## Non-goals

- `AGENTS.md` rules, except the generated block; the value of the key `kind: guide`; making agents follow a fixed order.
- Making the engine hold a session-run stage (`shape`, `plan`) to its milestones: those are read and followed.
- Moving triage out of the supervision code, or the procedures out of the keeper: row `p-ccrjnfiha7`.
- What plan `261222-1720` builds; the domains council and marketing, except the core skills they share and
  their compiled files.
- Renaming `validateApprove` (row `p-j25efa44vd`), and giving old discussions a row.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Skill `fgos-workflow`: the doctrine about workflow files and their engine | workflow | text only; survivor: fgos-workflow; retired: core/skills/_shared/coordination-driver.md |
| Skill `fgos-quality-check`: judges one product against its task-spec | coding-domain | text only; reuses the finding table of `review-item`; survivor: fgos-quality-check; retired: the judging parts of domains/coding/skills/fgos-coding-validating/SKILL.md |
| Skill `fgos-coding-delivering`: worktrees, merges, land and review of a coding plan | coding-domain | text only; survivor: fgos-coding-delivering; retired: core/skills/fgos-lead/SKILL.md |
| Skill `fgos-coding-investigating` | coding-domain | text only |
| Key `proof` of an activity: which evidence shape it owes | workflow | at: packages/workflow/rust/src/definition/guide.rs; survivor: the workflow file; retired: the operation-name lists of `declared_stamp.rs` |
| `fgos workflow compile`: checks and writes the compiled form | workflow | at: packages/workflow/rust/src/definition/catalog.rs; survivor: the Rust compile; retired: `scripts/build-domain-registry.mjs` and the engine's own YAML walk |
| `fgos workflow show`: prints one workflow in force | workflow | at: apps/fgos/src/wiring/workflow.rs |
| Work-type variant of a decision decides the next activity | workflow | at: packages/workflow/rust/src/projection.rs |
| `propose` resolves its guide from the route table | workflow | at: packages/workflow/rust/src/propose/mod.rs; survivor: the route table; retired: `DEFAULT_GUIDE` |
| Stage alias of the work-item vocabulary | work-item | at: packages/work-item/rust/src/model/vocabulary.rs |
| Head opening names the workflow of its hop | agent-start-context | at: packages/agent-start-context/rust/src/head.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Where a rule lives, and one doctrine for workflows](phase-01-rule-homes-and-workflow-doctrine.md) | - | docs/knowledge/how-to-write-a-task-spec/**, core/skills/fgos-workflow/**, core/skills/_shared/coordination-driver.md, core/skills/fgos-cook/**, core/skills/fgos-advise/**, core/skills/fgos-run/**, packages/execution/rust/src/run_result/evidence.rs | 1 | done |
| 2 | [The engine is proved with sample workflows](phase-02-engine-proved-with-samples.md) | - | packages/workflow/rust/src/propose/**, packages/workflow/rust/tests/**, packages/workflow/contracts/propose/**, apps/fgos/src/wiring/workflow.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/workflow_verbs.rs, docs/platform/workflow/spec.md | 1 | done |
| 3 | [The code knows `shape`, and the context gate is gone](phase-03-stage-name-and-context-gate.md) | 2 | packages/work-item/**, packages/questions/**, packages/human-gate/**, packages/workflow/rust/src/definition/validate.rs, packages/workflow/rust/src/records.rs, packages/workflow/rust/tests/**, packages/workflow/contracts/definition/**, apps/fgos/src/wiring/human_gate.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/cli_tests.rs, packages/host-runtime/contracts/command-manifest.json, test/cli/fgos-manifest.test.mjs, docs/platform/work-state/spec.md, docs/platform/questions/spec.md, docs/platform/human-gate/spec.md | 2 | draft |
| 13 | [The workflow file declares what an operation writes and proves](phase-13-operations-declared-in-the-workflow-file.md) | 3 | packages/workflow/rust/src/definition/guide.rs, packages/workflow/rust/src/admission/port.rs, packages/workflow/rust/src/propose/**, packages/workflow/rust/tests/**, packages/workflow/contracts/**, packages/execution/rust/src/declared_stamp.rs, packages/execution/rust/src/lib.rs, packages/execution/rust/src/run_unit_contract.rs, packages/execution/rust/src/run_result/evidence.rs, packages/execution/rust/tests/**, packages/execution/contracts/**, packages/execution/engine/src/assignment/**, packages/execution/engine/src/assignment_runner/**, packages/execution/engine/src/unit_run/**, packages/execution/engine/tests/**, packages/execution/node-addon/src/execution.rs, apps/fgos/src/wiring/unit_run_host/**, apps/fgos/tests/workflow_verbs.rs, domains/coding/workflows/**, domains/coding/compiled.json, core/skills/fgos-workflow/references/definition-syntax.md, docs/platform/workflow/spec.md, docs/platform/runner/spec.md, docs/platform/runner/subcomponents/h-6979005beaf7/spec.md, apps/fgos/src/wiring/execution_routes.rs, test/architecture.test.mjs | 3 | done |
| 16 | [The engine reads a compiled form](phase-16-engine-reads-the-compiled-form.md) | 13 | packages/workflow/rust/src/definition/**, packages/workflow/rust/tests/**, packages/workflow/contracts/**, packages/workflow/rust/src/propose/**, apps/fgos/src/wiring/workflow.rs, apps/fgos/src/wiring/workflow_start.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/doctor/**, apps/fgos/src/help.rs, apps/fgos/tests/**, packages/host-runtime/contracts/**, packages/distribution/contracts/doctor-registry.v1.json, packages/component-authority/model/**, domains/coding/compiled.json, domains/council/compiled.json, domains/marketing/compiled.json, package.json, scripts/build-domain-registry.mjs, scripts/lib/domain-dirs.mjs, test/scripts/**, test/helpers/**, test/setup/**, test/workflow/**, test/cli/fgos-workflow.test.mjs, test/cli/fgos-case-doors.test.mjs, test/git/e2e-consumer-noncoding.test.mjs, packages/workflow/rust/src/records.rs, domains/council/AGENTS.md, test/cli/fgos-manifest.test.mjs, test/node-files-baseline.txt, test/suite-baseline.json, core/skills/fgos-workflow/references/quality-standard.md, docs/platform/workflow/spec.md, docs/platform/packaging-distribution/**, docs/platform/domainization/architecture/domainization.md | 4 | draft |
| 17 | [An agent reads one workflow with one command](phase-17-show-one-workflow.md) | 1, 16 | packages/workflow/rust/src/definition/**, packages/workflow/rust/tests/**, apps/fgos/src/wiring/workflow.rs, apps/fgos/src/help.rs, apps/fgos/tests/workflow_verbs.rs, packages/host-runtime/contracts/**, core/skills/fgos-workflow/**, core/skills/fgos-advise/**, core/skills/fgos-group-thinking/**, core/skills/fgos-routing/**, domains/coding/workflows/**, domains/coding/compiled.json, test/cli/fgos-manifest.test.mjs, test/skills/**, docs/platform/workflow/spec.md | 5 | draft |
| 14 | [The engine is ready for the short plan check](phase-14-engine-ready-for-the-short-check.md) | 17 | packages/execution/rust/src/run_result/evidence.rs, packages/execution/rust/tests/**, packages/workflow/rust/src/admission/port.rs, packages/workflow/rust/src/propose/**, packages/workflow/rust/tests/**, packages/workflow/contracts/**, apps/fgos/tests/workflow_verbs.rs, docs/platform/workflow/spec.md | 6 | draft |
| 15 | [Land the engine first](phase-15-engine-land.md) | 1, 14 | domains/coding/compiled.json, packages/git/contracts/mutation-census.v1.json, .agents/skills/**, .claude/skills/**, .claude/agents/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, changelog.d/261223-1413-rule-homes-and-workflow-entry-point.md, plans/261223-1413-rule-homes-and-workflow-entry-point/**, docs/platform/component-boundary.md, docs/platform/README.md | 7 | draft |
| 4 | [One `shape`](phase-04-one-shape.md) | 1, 15 | domains/coding/**, core/skills/fgos-shaping/**, core/skills/fgos-clarifying/**, core/skills/fgos-researching/**, core/skills/fgos-routing/**, core/skills/fgos-cook/**, core/skills/_shared/**, core/task-specs/**, core/agents/planner.yaml, core/agents/shaper.yaml, core/agents/fgos-placeholder.yaml, core/instructions/head-first-step-planner.md, core/instructions/head-first-step-shaper.md, packages/agent-start-context/goldens/**, docs/platform/runner/spec.md, docs/platform/workflow/spec.md, docs/platform/herdr-web-dashboard/spec.md, docs/reading-map.md, test/setup/gitignore-docs-history-not-excluded.test.mjs, test/skills/** | 8 | draft |
| 5 | [The discussion replaces CONTEXT.md](phase-05-discussion-replaces-context-file.md) | 4 | domains/coding/**, core/skills/_shared/**, core/skills/fgos-clarifying/**, core/skills/fgos-routing/**, core/config-standard/runner.yaml, core/agents/planner.yaml, packages/agent-start-context/goldens/**, test/skills/** | 9 | draft |
| 6 | [The lead follows the workflow it finds](phase-06-lead-follows-the-workflow.md) | 5 | core/skills/fgos-lead/**, core/skills/fgos-workflow/**, domains/coding/**, core/agents/lead.yaml, core/instructions/head-first-step-lead.md, packages/agent-start-context/**, apps/fgos/src/wiring/head_session/**, apps/fgos/tests/outside_text.rs, packages/supervision/rust/src/fast_lane.rs, packages/supervision/rust/tests/**, test/scripts/fixtures/fast-lane-plan/phase-01-fast-lane.md, docs/platform/observe/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/terminal-control/spec.md, docs/platform/agent-start-context/spec.md, docs/reading-map.md | 10 | draft |
| 7 | [Quality check, investigation, review and cleanup skills](phase-07-quality-check-and-stage-skills.md) | 6 | core/skills/fgos-quality-check/**, domains/coding/**, core/agents/code-reviewer.yaml, packages/agent-start-context/goldens/**, plans/261223-1413-rule-homes-and-workflow-entry-point/reports/** | 11 | draft |
| 8 | [Three systems, and smaller skills](phase-08-three-systems-and-smaller-skills.md) | 7 | core/skills/**, domains/coding/skills/**, docs/platform/supervision/spec.md, docs/platform/work-state/spec.md, docs/platform/workflow/spec.md, docs/reading-map.md, test/setup/**, test/skills/**, test/docs/**, plans/261223-1413-rule-homes-and-workflow-entry-point/plan.md | 12 | draft |
| 9 | [Land one `shape` and the new skills](phase-09-first-land.md) | 8 | packages/git/contracts/mutation-census.v1.json, .agents/skills/**, .claude/skills/**, .claude/agents/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, changelog.d/261223-1413-rule-homes-and-workflow-entry-point.md, plans/261223-1413-rule-homes-and-workflow-entry-point/** | 13 | draft |
| 10 | [Two plan checks, two questions](phase-10-two-plan-checks.md) | 9 | domains/coding/workflows/plan.yaml, domains/coding/workflows/deliver.yaml, domains/coding/task-specs/check-plan.md, domains/coding/task-specs/validate-plan.md, domains/coding/task-specs/judge-ambiguity.md, domains/coding/skills/fgos-coding-planning/**, domains/coding/skills/fgos-coding-delivering/**, domains/coding/skills/fgos-coding-validating/**, packages/supervision/rust/src/fast_lane.rs, core/skills/fgos-cook/**, core/skills/fgos-workflow/**, core/skills/_shared/plan-contract.md, domains/coding/compiled.json | 14 | draft |
| 11 | [The milestones of a bug](phase-11-bug-milestones.md) | 10 | domains/coding/workflows/shape.yaml, domains/coding/workflows/investigate.yaml, domains/coding/task-specs/investigate-cause.md, domains/coding/task-specs/shape-plan.md, domains/coding/task-specs/implement-item.md, domains/coding/skills/fgos-coding-investigating/**, packages/workflow/rust/src/projection.rs, packages/workflow/rust/src/runtime.rs, packages/workflow/rust/src/start.rs, packages/workflow/rust/src/records.rs, packages/workflow/rust/src/ledger/**, packages/workflow/rust/tests/projection.rs, packages/workflow/rust/tests/case_state.rs, apps/fgos/src/wiring/workflow_start.rs, apps/fgos/src/wiring/item_discovery.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/workflow_verbs.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/workflow/spec.md, docs/platform/supervision/spec.md, core/config-schema/supervisor.schema.yaml, core/config-standard/supervisor.yaml, packages/host-runtime/contracts/command-manifest.json, test/cli/fgos-manifest.test.mjs, domains/coding/compiled.json | 15 | parked |
| 12 | [Integrate, try a workflow edit, close](phase-12-integrate-and-close.md) | 10, 11 | domains/coding/compiled.json, docs/platform/workflow/spec.md, packages/git/contracts/mutation-census.v1.json, .agents/skills/**, .claude/skills/**, .claude/agents/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, changelog.d/261223-1413-rule-homes-and-workflow-entry-point.md, plans/261223-1413-rule-homes-and-workflow-entry-point/** | 16 | draft |

**Three land points.** The engine lands first (phase 15): it understands the new names while no file on main uses them. After a release
with it is active, the renamed stage and the new skills land (phase 9), complete without phases 10 and 11 (`deliver` keeps today's
two checks and `investigate` stays held, as now). The last land follows phase 12. Work on the branch does not wait for the release;
only the land of phase 9 does. Only phase 11 is parked, on `261222-1720`.

**Generated copies.** Phases 1 to 8, 10, 11, 13, 14, 16 and 17 do not write the rendered skill copies, the census or the rules file.
Until phase 15, 9 or 12 regenerates them, drift of those files is the only red a phase may leave. Every phase that edits a workflow compiles it. Any other red blocks the phase.

## Skills above the size guide

The guide is about 10 KB for a `SKILL.md`. Four stay above 10,240 bytes, each after its situational parts moved to
`references/`:

| Skill | Bytes | Why it stays |
|---|---|---|
| `fgos-secretary` | 10816 | every owner request runs the start ritual, the row step and the route table |
| `fgos-shaping` | 11060 | the hard rules of the conversation and the file shape hold on every round |
| `fgos-advise` | 10394 | the request kinds and routes are already a reference; what stays is read on every request |
| `fgos-workflow` | 10431 | the loop, the refusals and the proof rules hold for every workflow; syntax, quality standard and leading a plan are already references |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate before each land point | fgos release check --worktree <path> | lead |
| land the plan branch at each land point | fgos land 261223-1413-rule-homes-and-workflow-entry-point/plan | lead |
| release that carries the land of phase 15, needed before the land of phase 9 | fgos release run | supervisor |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New guard: a workflow change that loosens (drops a proof, adds a write right, frees a role from read-only) needs an owner question answered `Approve`. The approval of this plan was to be that answer for `validate-plan` leaving `deliver`; the plan stayed draft, so it was asked on its own | `q-boyokgublg`: Approve |

### Split

Three lands instead of one. The engine goes first, because a workflow file on main that the running binary does not understand
stops every workflow in this repository. The second does not wait for plan `261222-1720`. Inside each land
the change is whole: every caller moves and the old path is deleted in the same land; what stays is the reading of old records. The way back is one
`git revert` per land (see the stage name under Risks).

## Owner questions

- `q-cnuynahl7t`, answered 2026-12-23: keep D9 in full, change the plan, ask again.
- `q-avun7mnkd4`, cancelled 2026-12-23: the owner chose in chat to have the compiled form and `fgos workflow show` in this plan (row `p-gjqhiupqk3`).
- The approval of this plan as it now stands carries the item under Beyond the rule and criteria 18 and 19.

The owner approved the design and every criterion mark in the discussion on 2026-12-23.

## Reality check

Reader: a fresh agent that did not write the plan, 2026-12-23, by reading the code at the base commit and the branch of
`261222-1720`. The planner confirmed findings 1 to 5, 7, 9 to 11, 13 and 15 in the code.

Worst case: before the findings were applied, the check at the start of `deliver` would have landed green and stopped
nothing. After them, the worst case is a rule of `fgos-lead` lost in the split: a running lead then meets a refusal its
procedure does not explain. The removal table and its review are the guard, and a revert of the land of phase 9 the way back.

Second reader: another fresh agent, 2026-12-23, after `261222-1805` landed, on main `d4e036fe7e`. The planner confirmed findings 16 to
18, 20 and 23 in the code. Worst case it adds: a revert of the last land undoes that land alone; the engine land is harder to reverse
once a `shape` value is stored.

Third reader: another fresh agent, 2026-12-23, on `dc303e0b31`, after the owner kept D9 in full; it read phase 13 and what it touches. It
confirmed that nothing in product code starts a unit run with `declared`, and that the write right already comes from `effects`. The planner
confirmed finding 27 in the code. Worst case it found: a new proof kind lands before the running binary knows it, and no workflow loads
in this repository until a release. The engine land is the answer; that split was written after this reading.

Fourth reader: another fresh agent, 2026-12-23, on `70029e6446`; it read decision 9, phases 16 and 17 and the three lands. The planner confirmed findings
35 and 37 in the code. Worst case it found: a workflow the binary cannot read shows its items as stopped at their ceiling, and nothing starts and nothing
says why. The fixes made after it were not read again.

Not checked: whether a confined unit seat can run `show` or `compile` (phase 17 checks it); no test or build was run; no trial merge with the two running plans; whether the citation baseline needs an edit
when quoted skill text goes; whether the removal tables catch every rule; how many stored records hold `exploring`; whether the
skills end below the size limit.

| finding | disposition |
|---|---|
| 1. A `done` claim with findings also reaches `plan-validated`, so a stale plan would be built | accepted: "back to plan" is a `blocked` claim, with settle tests (phase 10) |
| 2. A new operation name loses the receipt shape and the pin on `plan.md` | accepted: `check-plan` joins the stamp tables; files added to phase 10 |
| 3. `propose` would ask the new check the wrong question | accepted: objective and capability come from the operation (phase 10) |
| 4. Phase 3 lacked `records.rs`, the recorded refusals and the tests it turns red | accepted: added, and phase 3 now follows phase 2 |
| 5. `lock-decisions` is also named in the stamp tables | accepted: added to phase 4 |
| 6. A refuted or inconclusive report could count as a proven cause | accepted: only `rooted` counts (phase 11) |
| 7. `discover` and `investigate` would each get the full limit | accepted: one shared limit, with a keeper test (phase 11) |
| 8. No step took engine operation out of the stage skills | accepted: phase 7 step 5 |
| 9. The reviewer persona kept the old skill | accepted: added to phase 7 |
| 10. Texts about `deliver` would go stale | accepted: phase 1 removes the list, phase 12 updates the spec |
| 11. The overlap with running plans was understated | accepted: Risks and phase 2 |
| 12. Two phases were too large | accepted: split, twelve phases now |
| 13. One claim about unknown ceilings was wrong | accepted: corrected |
| 14. The workflow edit trial ran too few tests | accepted: phase 12 uses the affected-test run and names the rest |
| 15. Pointers to the deleted fragment were left | accepted: phases 1 and 2 |
| 16. Criterion 14 is narrower than decision D9, and the plan did not say so | accepted: the owner chose D9 in full; phase 13 and criterion 14 |
| 17. `check-plan` as `gate-verdict` would demand the full review again | accepted: a result kind of its own with two cited answers (phase 10) |
| 18. Texts about the two old checks were outside phase 10 | accepted: step 6 and the files added to phase 10 |
| 19. Phases 5, 7 and 10 disagreed about `validateApprove` | accepted: phase 5 removes its text, the door's code stays |
| 20. Phase 1 is already built on `261223-1413-rule-homes/p01` by a session started by hand, before approval | accepted: told to the owner. It landed on main the same day (`b6c2a43f35`, `6d7e30c5df`) and was recorded done; no review record was found, so the lead has the landed text reviewed against phase 1 before the land of phase 15 |
| 21. The shared limit changed a setting whose text no phase could edit | accepted: files added to phase 11 |
| 22. `investigate` had no dispatch limit | accepted: the numbers of `discover` (phase 11) |
| 23. The lead may not call `fgos coding verify` without asking the owner | accepted: the regenerating unit runs it (phases 9 and 12) |
| 24. Phase 4 named one file it does not own and missed the spec row of `shape` | accepted: both corrected |
| 25. The reason given in `cleanup.yaml` would be wrong after `261223-0703` | accepted: phases 7 and 9 |
| 26. Two statements were inexact | accepted: the approval step and criterion 6 |
| 27. A workflow file with a name the running binary does not know stops every workflow | accepted: the engine lands and is released first (phases 14 and 15, host step, phase 9 step 1) |
| 28. `operation: none` read literally would be refused | accepted: phase 13 step 2 |
| 29. A mistyped operation would skip the role rule | accepted: refused at load (phase 13 step 3) |
| 30. One project file without `proof` also blocks the shipped workflows there | accepted: Risks and changelog corrected |
| 31. Phase 11 adds an activity without `proof` | accepted: phase 11 step 3 |
| 32. RUL94, `pinInputs` and recorded vectors were not named | accepted: phase 13 steps 6 and 7 |
| 33. "Never from the worktree" was too strong | accepted: `--dir` named |
| 34. A file can say `proof: none` and drop a check | accepted: named under Risks, and compile now refuses it without the owner |
| 35. An unreadable workflow would hide its items or refuse the route table | accepted: named hold (phase 16 step 3) |
| 36. The guard on loosening would block phases 11 and 12, and had no place for its record | accepted: a kept list (phase 16 step 4) |
| 37. A permission row would give heads JSON only | accepted: no row, and no new grant (phase 17) |
| 38. Test files and one deleted test were missed | accepted: phases 4 and 16 |
| 39. A new release on an old checkout, and a first compile that overrides a shipped workflow | accepted: phase 9 step 1, phase 16 steps 3 and 4 |
| 40. Any answered question would pass, and `must` rows were not covered | accepted: phase 16 step 4. `entry` and `closure` are left to the review |
| 41. Small text and path errors | accepted |

## Risks and rollback

- **A release that does not know `shape`** either lets an item pass that ceiling or never pulls it. The machines share one
  record. So `--ceiling shape` must not be written before every machine runs a release that carries phase 3. The
  changelog says so, and the lead asks for the row through `coordination-help` at the land of phase 9.
- **Reverting the engine land** leaves any `shape` value already written unreadable to the old code. Before a revert, look
  for such values and set them again under the old name.
- **The lead's own procedure is replaced while leads run.** Running leads read skills from the activated release, but
  workflow files from the main checkout first. So the engine lands and is released before a file uses a new name (phase 15). Phase 6 keeps every refusal code and fast-lane rule, and proves it with a table.
- **Overlap with running plans** `261223-0703` (lead, supervisor, secretary, `cleanup.yaml`) and `261222-1720`
  (most files of phase 2). `261223-0703` also edits `workflow.rs`, `supervision.rs` and the command manifest. Overlap is met at refresh: whoever lands second
  carries the other's new sentences into their new home. Phase 9 checks that none was lost.
- **A project with its own workflow files** must compile them after the upgrade (`fgos doctor --fix` does it once) and add `proof` to each activity that
  names an operation. Until then its own workflows are refused by name; the shipped ones still load.
- **An edit that is not compiled is not in force.** A person who changes the YAML and forgets the command sees no effect. `show`, doctor and, in this repository, a
  red test say so.
- **The guard on loosening is not a wall.** It stops a mistake and leaves a trace. Someone who may land files can still edit the compiled file by hand to match
  a loosened source; only the review of the diff sees that.
- **Cutting text can drop a rule.** Each phase that removes text writes a table: sentence removed, where it now lives, or why
  it is dead. The reviewer checks the table against the diff.
- **The live proof needs a real bug** and an activated release; it becomes a follow-up row and does not hold the plan.
