# Phase 6: Quality check, investigation, review and cleanup skills

Capability: code:implement

## Inputs

- Discussion §6 "Kiểm chất lượng một mảnh việc" and D8, D14.
- `domains/coding/skills/fgos-coding-validating/**`, task-specs `review-item`, `validate-plan`, `investigate-cause`.
- `investigate.yaml`, `review.yaml`, `cleanup.yaml`, `deliver.yaml`. Plan `261223-0703` edits `cleanup.yaml`: keep its text.

## Files it may write

`core/skills/fgos-quality-check/**` (new), `domains/coding/**`, `plans/261223-1413-rule-homes-and-workflow-entry-point/reports/**`.

## Steps

1. Write `core/skills/fgos-quality-check/SKILL.md`: input a product and its task-spec; let the machine check what can be
   counted; judge each criterion with evidence; answer with the finding table defined by `review-item` (only an open P0 or P1
   blocks). The checker did not make the product. For a workflow, task-spec, skill or persona file the criteria are the
   six-question table and `fgos-workflow/references/quality-standard.md`, including the 10 KB guide.
2. Take the general judging method out of `fgos-coding-validating` and leave what is about plans: the reality gate, the
   feasibility matrix and the `validateApprove` gate. It points to the new skill for the method.
3. Write `fgos-coding-investigating`, short: reproduce the failure, follow it to the point where a fix prevents it, tell a
   cause from a symptom, know when to stop. `investigate.yaml` and `investigate-cause.md` name it instead of
   `fgos-researching`, which stays available through `consult`.
4. `review.yaml` and the `review-item` operation of `deliver.yaml` name `fgos-quality-check`; so does `review-item.md`.
   `cleanup.yaml` names no skill and says that it only runs commands. Run `npm run build:domains`.
5. Try the skill on three products, each by a session that did not write it: this plan, the bound discussion, and
   `domains/coding/workflows/shape.yaml`. Write `reports/quality-check-plan.md`, `-discussion.md`, `-workflow.md`. Fix a
   blocking finding on a file of this phase; list the others for the lead.
6. Read all eight coding workflows with the skill once: each names its expert skill or says that it needs none.

## Verify

`node --test test/setup/packaged-definitions.test.mjs test/scripts/build-domain-registry.test.mjs`, `cargo test -p fgos-workflow`,
then `fgos coding test run --base <commit before this phase>`. Green except rendered copies. The three reports exist and each names
its evidence.

## Rollback

Revert the phase commit.
