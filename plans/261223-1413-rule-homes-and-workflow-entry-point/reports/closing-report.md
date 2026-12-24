# Closing report: rule homes and the workflow entry point

Measured 2026-12-24. Phases 1 to 11 and 13 to 17 are on `origin/main`. What this phase adds after that (the removal
below and this report) is on branch `261223-1413-rule-homes/skills`, not landed.

## Owner approval

`q-boyokgublg` ("Cho bỏ bước validate-plan khỏi workflow deliver?"), answered `Approve` by the owner at
2026-12-24T01:31:28Z. It allows removing `validate-plan` from `coding/deliver` and no other loosening.
`fgos workflow compile --loosened-by q-boyokgublg` reported that one loosening only and recorded it in
`domains/coding/compiled.json`. `plan.yaml` keeps its own `validate-plan`.

## Criteria

"branch" = proven on the branch. "after land" = the branch evidence holds, the claim about the running system does not yet.

| # | state | evidence |
|---|---|---|
| 1 | branch | `node scripts/run-tests.mjs test/setup/packaged-definitions.test.mjs ...` green. `git grep -n 'CONTEXT\.md' -- domains/coding core/skills core/agents`: 3 hits (`citation-format.md:91`, `coding-worker-contract.md:3,185`), all citations of old history files; none tells anyone to write or read one. A started shaper did not reach the step skill of `coding/shape`; fixed in this session |
| 2 | branch | `git grep -nE 'fgos-coding-exploring\|lock-decisions\|contextApprove' -- core domains packages apps`: recorded contract vectors and goldens, the old-record tests of `human-gate` and `questions`, and one refusal case in `apps/fgos/tests/cli_tests.rs` |
| 3 | branch | `cargo test -p fgos-workflow`: 142 passed. `git diff c48ebb3c79 -- packages/workflow/rust/src apps/fgos/src` adds no line with `"bug"` |
| 4 | branch (text) | `shape-plan.md:15` (reproduction becomes a criterion), `implement-item.md:18` (run before and after) |
| 5 | branch | table below |
| 6 | after land | `cargo test -p fgos --test all workflow_verbs` 44 passed (`a_bug_is_investigated_and_the_verdict_says_whether_its_discussion_is_settled_or_open`); `--test supervision_verbs` 75 passed. Automatic start by a live keeper needs an activated release |
| 7 | branch | `fgos-shaping/SKILL.md:115-116`; the secretary creates one row per actionable request before it starts a shaper |
| 8 | branch | `cargo test -p fgos-work-item -p fgos-questions` 217 passed, plus `fgos-workflow`; old record read: `a_definition_that_names_a_stage_by_its_old_word_loads_and_keeps_that_word`. Stored records on other machines: only after release |
| 9 | branch | `core/skills/fgos-workflow/` (SKILL plus three references); `_shared/coordination-driver.md` is gone |
| 10 | branch | the eight-file table in `quality-check-workflow.md`; `cleanup.yaml` says it needs none |
| 11 | branch | `git ls-files core/skills domains/coding/skills \| tr '\n' '\0' \| xargs -0 cat \| wc -c` = **537111** (base 604035) |
| 12 | branch | workflow spec section 5.0; `supervision/spec.md:48-49` and `work-state/spec.md:31-32` point to it; no retelling of the chain or of value found in `fgos-supervisor` or `fgos-secretary` |
| 13 | branch | `quality-check-plan.md`, `quality-check-discussion.md`, `quality-check-workflow.md` |
| 14 | branch | `workflow-edit-trial.md` |
| 15 | branch | `wc -c`: four above 10240, all listed in `plan.md`: secretary 10816, shaping 11060, advise 10394, workflow 10431 |
| 16 | **not provable here** | live proof, follow-up below |
| 17 | branch | `cargo test -p fgos-coding --test all plan_check`, `cargo test -p fgos-workflow propose` green. `deliver` has no `validate-plan`; `propose --guide coding/deliver`, with a main checkout holding this branch, launches one read (`check-plan`), and `seatLaunchesPerDispatch` of that proposal went from 8 to 2. A blocked check sends the plan to draft; a fast-lane plan is read once, inside `check-plan`, with the `validate-plan` criteria |
| 18 | branch | `cargo test -p fgos-workflow`; `compile_puts_an_edit_in_force_and_refuses_a_loosening_that_names_no_approved_question`; `fgos workflow compile --check`: "the compiled form is in step" |
| 19 | branch | `workflow_verbs` green; `git grep -nE 'compiled\.json\|domains/[^ ]*workflows/[^ ]*yaml' -- core/skills core/agents core/instructions 'domains/*/skills'`: one hit, `quality-standard.md:40`, for someone who changes a workflow. `show` read the linked worktree's files while `start` and `propose` read the main checkout's; fixed in this session. `show coding/deliver` is 4139 bytes against 6057 of YAML. The head-session and confined-seat proofs were not repeated |

## Criterion 5: where each rule now lives

| discussion row | rule now held by | removed |
|---|---|---|
| 5: lead `on_wake` against the lead procedure | `core/agents/lead.yaml:20-21`: the turn ends on a closed case, a raised park or a running ticket | "a phase set `done` in the plan file landed by `fgos land --paths`", "the fgos-lead procedure" |
| 6: `shape-plan` against the planning skill on `CONTEXT.md` | `task-specs/shape-plan.md:6-7`: the settled discussion, or the bound row or report | the `CONTEXT.md` input, the `docs/history/<feature>/plan.md` output, the `lock-decisions` outstanding-questions contract |
| 7: `shape.yaml` against the real shaper | `workflows/shape.yaml:18,22` (`fgos-coding-shaping`, `shape-discussion`, a discussion in and out); `head-first-step-shaper.md` now loads that skill | stage `exploring`, skill `fgos-coding-exploring`, task-spec `lock-decisions` |
| 8: when a D-ID is minted | `fgos-shaping/SKILL.md:39,128`: only once a point is stable | `fgos-coding-exploring`, which locked right after one answer |
| 9: validating forbade a second reader | the workflow says how many reads; `fgos-coding-validating/SKILL.md:35,57` asks for a fresh reader | "do not dispatch a second reader or a review pass", and its red flag |
| 10: `fix-verify-red` named `land --test` | `task-specs/fix-verify-red.md:6-7`: the item's verify or the pre-land verification | "a land gate's `--test`" |

## Quality read of the four delivery workflows

`deliver.yaml`, `plan.yaml`, `shape.yaml` and `investigate.yaml`, read with `fgos-quality-check` by this session, which
wrote none of them. No P0 or P1. The earlier findings on `shape.yaml` (paused output, milestone evidence) are fixed, and
the shaper-head finding is fixed now. Open:

| id | sev | finding |
|---|---|---|
| Q1 | P2 | `plan.yaml` `must validate-report-shape` asks for a validate verdict with the reality gate and a feasibility matrix, while the milestone's evidence is the Reality check section plus `Approve`, and a one-phase plan gets the four checks only. A planner session has no case, so nothing enforces either. Changing a `must` row is a loosening and needs the owner |
| Q3 | P2 | `resolve-question` uses `fgos-researching`, which appends to `docs/history/<feature>/RESEARCH.md`; the activity declares `effects: none` and a shaper never writes outside `plans/discussions` |
| Q4 | P3 | `investigate-cause.md` has a `consult` row, `investigate.yaml` declares no researcher operation |
| Q5 | P3 | `propose`'s note for a continued case still says it drops the decision-locking read (`propose/mod.rs`); `judge-ambiguity.md` carries `fgos workflow` syntax |

## Fixed while integrating

- A started shaper is told to load the skill its domain's `discussion:open` workflow names.
- `fgos workflow show` reads the main checkout's form from a linked worktree (its test extended).
- Workflow spec: a continued delivery case takes over `plan-validated`, not `decisions-locked`.

## Debts and follow-ups that need a backlog row

1. **Live proof of criterion 16**: a real bug from `item:init` to `plan:done` through `investigate`. Owner: supervisor.
   Due: 24 hours after the release carrying this plan is activated. The secretary opens the row.
2. **Ceiling `shape`**: not to be set until every machine runs a release that knows the name. Raise
   `coordination-help` for the row at the land.
3. Q1 and Q3, one row each. Q4 and Q5 can share one.

`implement-item` stays without `primary: true`: the primary operation of a step must list the step's skill, which is
now `fgos-coding-delivering`, so this did not depend on `validate-plan`.

## What remains before close

- Verification of the tip that carries this report: `fgos coding verify --base origin/main`; its evidence is in the
  main checkout under `.fgos/runtime/coding/verify/`.
- Closing gate `fgos release check --worktree <path>` and the land of this branch.
- An activated release that carries the change, on every machine, before the ceiling `shape` is set.
- Acknowledge `q-boyokgublg`, write it beside the Beyond-the-rule item of `plan.md` (still `pending`), then the plan and
  phase statuses.
