# Phase 12: Second land: the owner's View, pilot report and the second plan's question

Capability: `code:implement`. Decisions: KD-D10, D19, D20, D21. Criteria 5, 15.

## Inputs

- The plan branch with phases 9 to 11 merged, and all reports of this plan.
- `plans/270101-2327-spec-pages-rollout-and-old-registry-retirement/plan.md`.

## Files

The footprint of row 12.

## Steps

1. Write one View for the owner, `docs/views/understand-supervision.md`, in Vietnamese, with diagrams, by the skill `fgos-documenting`; stamp it. Then give it one requirement, redo it from its
   frontmatter, and show that the requirement is kept.
2. Pilot report, one page: pages per place, a fitting page size, what was hard, time per component and per old page, and the estimate for the second plan. Correct the second plan with it and write its
   phase files.
3. Documentation specs and changelog: what the pilot changed.
4. Merge main, regenerate, run the pre-land verify and the closing check on this plan itself; settle what it names; land.
5. Ask the owner to approve the second plan, with the View and the report linked. Write the question's id in the closing report. Open the row of the live proof.

## Verification

`fgos coding verify --base main --worktree <plan-branch worktree>` and the same with `--moment close`: both `passed`. `fgos doc check --all` has no new finding.

## Rollback

Before the land: drop the branch's commits since the first land. After it: see the plan's Risks and rollback.
