# Phase 1: Where a rule lives, and one doctrine for workflows

Capability: code:implement

## Inputs

- Discussion §6 (`plans/discussions/ds-36yq5wi7h7-rule-homes/DISCUSSION.md`): "Chỗ đặt luật", "Hai loại doctrine", "Kích thước".
- `docs/knowledge/how-to-write-a-task-spec/write-a-task-spec.md`: the present three-way litmus test.
- `core/skills/_shared/coordination-driver.md` and what repeats it: `core/skills/fgos-cook/`, `fgos-advise/`, `fgos-run/`.
- `packages/workflow/rust/src/definition/{validate,guide,steps,units,seats}.rs`: the syntax as the code reads it.
- `docs/platform/workflow/spec.md` for the vocabulary; D-ADR0070 (what the workflow states, what the agent chooses).

## Files it may write

`docs/knowledge/how-to-write-a-task-spec/**`, `core/skills/fgos-workflow/**` (new), `core/skills/_shared/coordination-driver.md`
(delete), `core/skills/fgos-cook/**`, `core/skills/fgos-advise/**`, `core/skills/fgos-run/**`,
`packages/execution/rust/src/run_result/evidence.rs` (one comment that names the deleted fragment).

## Steps

1. Extend the litmus test in `write-a-task-spec.md` to the six questions, asked top down, stop at the first yes: code (what
   must never be wrong), general rule, workflow, task-spec, skill, persona. Add: a sentence in the wrong place is deleted and
   replaced by a pointer; there is no ranking between files; of two sentences in the same place the later decision wins.
   Do not start a second document. Correct the lines that name the retired `workflow-stage-graphs.mjs`.
2. Create `core/skills/fgos-workflow/SKILL.md` from `coordination-driver.md`: how to find the workflow of a piece of work
   (the domain's route table, then the workflow file, then the task-spec and skill it names), choose the next activity,
   dispatch, verify evidence, read refusals, close. Include: read the `variants` of the work type when a stage is run by a
   session and has no case. It names no workflow as a rule.
3. `references/definition-syntax.md`: the keys of a workflow file and of the route table, taken from the code in Inputs.
   `references/quality-standard.md`: what makes a workflow file good, the six-question table applied to it, and that a
   workflow which only runs commands leaves out `skill` and says so in a comment. `SKILL.md` says when to open each.
4. Move the facade hook table to the skill or drop it if only `fgos-cook` and `fgos-advise` fill it; decide from their text.
5. Point `fgos-cook`, `fgos-advise` and `fgos-run` to the new skill and delete what they repeat, including the list of
   `deliver` activities and milestones in `fgos-cook/references/case-and-doors.md`: the workflow file says it. Delete the
   fragment and correct the comment in `evidence.rs`. Phase 2 corrects the pointers in the workflow spec.
6. Write the removal table (sentence, new home or why it is dead) into the commit body.

## Verify

`node --test test/docs/run-doors-doctrine.test.mjs test/setup/packaged-definitions.test.mjs`, then
`fgos coding test run --base <branch point>`. Pass: green except drift of rendered copies; `git grep -n '_shared/coordination-driver' -- core domains packages/execution/rust`
finds nothing; `SKILL.md` is at most about 10 KB; the total of `core/skills` is not above the base commit's 468,904 bytes
by more than the new references.

## Rollback

Revert the phase commit.
