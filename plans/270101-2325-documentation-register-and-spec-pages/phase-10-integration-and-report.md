# Phase 10: Integration, pilot report and the second plan's question

Capability: `code:implement`. Decisions: KD-D4, D5, D11, D21. Criteria 11, 12, 15.

## Inputs

- The plan branch with phases 1 to 9 merged. All reports of this plan.
- `plans/270101-2327-spec-pages-rollout-and-old-registry-retirement/plan.md`.

## Files

The footprint of row 10.

## Steps

1. One test walks a whole change in a scratch project with the built host: two Areas, one page with two sections, two views. The change is approved (the catalog names it on the page), edits one
   section, the close check first names what is missing and then passes, and only the View on that section is marked. The same project with no component list still gets its catalog.
2. Update the documentation specs: the map (`spec.md`) with the catalog and the build order, the write door, doc checks, document identity, and admission for who approves an Area. State what is true now; put the
   history in `decisions/`. Retire the sentence on `areas` in `documentation-system-design.md`.
3. Changelog entries: the verbs, and the new rules a writer meets.
4. Run `npm run fgos:dev -- doc impact --change 270101-2325-documentation-register-and-spec-pages --diff <base>` on this plan itself and settle what it names.
5. Pilot report, one page: pages per place, a fitting page size, what was hard, time per component and per old page, and the estimate for the second plan. Correct the second plan with it.
6. Merge main, regenerate, run the pre-land verify, land.
7. Ask the owner to approve the second plan, with the View and the report linked. Write the question's id in the closing report. Open the row of the live proof.

## Verification

`cargo test -p fgos --test all doc_change_walk`, then `fgos coding verify --base main --worktree <plan-branch worktree>`: `passed`.

## Rollback

Before the land: drop the plan branch. After it: revert the land commit.
