# Phase 8: Pilot: supervision, complete

Capability: `docs:write`. Decisions: KD-D8, D17 to D21, D24, D27, D28. Criteria 5, 6, 9, 10.

## Inputs

- `docs/platform/supervision/spec.md` as it is on main when the phase starts: merge main first.
- The templates and the skill of phase 5. The references found by `rg -l "supervision/spec.md" docs core packages`, without plans and history.

## Files

The footprint of row 8. Generated skill folders follow `npm run build:skills`.

## Steps

1. Before any edit, list every heading and every paragraph group of section 1.2 (8,019 words under one heading) as ledger rows in `reports/where-supervision-went.jsonl`, in the `gone` shape.
2. Decide the topic pages by question, not by kind of content (KD-D24). Starting point, to be corrected by reading: how a plan is admitted; what the keeper does on a pass; what the periodic review
   does; how seats and waiting heads are counted; who may use which coordination power; how a footprint is widened; what happens when something fails.
3. Move text; do not rewrite it. Sentences about the past ("removed in", "moved by plan") go to `decisions/`. Proof goes to the change that made it. Work not done goes to a backlog row. Where the
   code differs from a decision, state what the code does and name the gap.
4. `spec.md` becomes the component page at the same path. Add `decisions: docs/platform/supervision/decisions/` to the model row, in the form the five other rows use, and run
   `fgos coding authority render`.
5. Correct every reference to a moved heading, then remove the links left behind. Skills that cite a section cite its new page.
6. Write one View for the owner, `docs/explanation/understand-supervision.md`, in Vietnamese, with diagrams; stamp it. Then give it one requirement, redo it from its frontmatter, and show the requirement is kept.
7. Merge main again. If `spec.md` changed meanwhile, place those changes by the ledger.
8. A second reader, not the writer, takes 30 ledger rows at random, 10 of them from section 1.2, and compares old and new text. One lost statement means the whole ledger is read again.

## Verification

`fgos doc check --all` has no new finding, `node scripts/check-decision-citation-drift.mjs` is green, the catalog shows no finding for `supervision`, every old heading has a row, and the reader's result is
in `reports/`.

## Rollback

Revert the phase commit: the old file returns whole.
