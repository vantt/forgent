# Phase 7: Quality check, investigation, review and cleanup skills

Capability: code:implement

## Inputs

- Discussion §6 "Kiểm chất lượng một mảnh việc" and D8, D14.
- `domains/coding/skills/fgos-coding-validating/**`, task-specs `review-item`, `validate-plan`, `investigate-cause`.
- `investigate.yaml`, `review.yaml`, `cleanup.yaml`, `deliver.yaml`. Plan `261223-0703` edits `cleanup.yaml`: keep its text.

## Files it may write

`core/skills/fgos-quality-check/**` (new), `domains/coding/**`, `core/agents/code-reviewer.yaml`,
`packages/agent-start-context/goldens/**`, `plans/261223-1413-rule-homes-and-workflow-entry-point/reports/**`.

## Steps

1. Write `core/skills/fgos-quality-check/SKILL.md`: input a product and its task-spec; let the machine check what can be
   counted; judge each criterion with evidence; answer with the finding table defined by `review-item` (only an open P0 or P1
   blocks). The checker did not make the product. For a workflow, task-spec, skill or persona file the criteria are the
   six-question table and `fgos-workflow/references/quality-standard.md`, including the 10 KB guide.
2. Take the general judging method out of `fgos-coding-validating` and leave what is about plans: the reality gate, the
   feasibility matrix and the four checks of a draft plan. It points to the new skill for the method.
3. Write `fgos-coding-investigating`, short: reproduce the failure, follow it to the point where a fix prevents it, tell a
   cause from a symptom, know when to stop. `investigate.yaml` and `investigate-cause.md` name it instead of
   `fgos-researching`, which stays available through `consult`.
4. `review.yaml` and the `review-item` operation of `deliver.yaml` name `fgos-quality-check`; so do `review-item.md` and the
   persona `code-reviewer.yaml`, whose goldens, if any, change with it.
   `cleanup.yaml` names no skill and says why: it records what was removed and what stays, by running commands. Run `npm run fgos:dev -- workflow compile`.
5. Take the operation of the engine out of every skill a coding workflow names (`fgos-coding-validating`, `-knowledge`,
   `-discovering`, `-planning`, `-implement`, `-delivering`): the commands and the syntax are in `fgos-workflow`, the skill
   keeps the judgement of its trade and a pointer. Test for a sentence: is it still true in another workflow? Then it moves.
6. Try the skill on three products, each by a session that did not write it: this plan, the bound discussion, and
   `domains/coding/workflows/shape.yaml`. Write `reports/quality-check-plan.md`, `-discussion.md`, `-workflow.md`. Fix a
   blocking finding on a file of this phase; list the others for the lead.
7. Read all eight coding workflows with the skill once: each names its expert skill or says that it needs none.

## Verify

`node --test test/setup/packaged-definitions.test.mjs test/scripts/build-domain-registry.test.mjs`, `cargo test -p fgos-workflow`,
then `fgos coding test run --base <commit before this phase>`. Green except rendered copies. The three reports exist and each names
its evidence.

## Rollback

Revert the phase commit.
