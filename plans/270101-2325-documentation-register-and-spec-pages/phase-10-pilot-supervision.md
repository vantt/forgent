# Phase 10: Pilot: supervision moved into pages

Capability: `docs:write`. Decisions: KD-D8, D17 to D21, D24, D27, D28. Criteria 6, 9, 10.

**Parked until** the plans `261226-1826-allocator-ledger-and-board` and `261231-1228-backlog-view-off-main` are done: both run and may edit the file this phase moves. The lead records it with
`fgos backlog set plan:270101-2325-documentation-register-and-spec-pages#phase-10 --status parked --reason <text> --lifts "261226-1826-allocator-ledger-and-board and 261231-1228-backlog-view-off-main"`.

## Inputs

- `docs/platform/supervision/spec.md` as it is on main when the phase starts: merge main first.
- The templates and the skill of phase 5. The references found by `rg -l "supervision spec|supervision/spec" docs core packages apps`, without plans and history: 28 files on
  2027-01-01. List them first; the wide footprint is for these links only.

## Files

The footprint of row 10. Generated skill folders follow `npm run build:skills`.

## Steps

1. Before any edit, list every heading and every paragraph group of section 1.2 (8,019 words under one heading) as ledger rows in `reports/where-supervision-went.jsonl`, in the `gone` shape.
2. Decide the topic pages by question, not by kind of content (KD-D24). Starting point, to be corrected by reading: how a plan is admitted; what the keeper does on a pass; what the periodic review
   does; how seats and waiting heads are counted; who may use which coordination power; how a footprint is widened; what happens when something fails.
3. Move text; do not rewrite it. Sentences about the past ("removed in", "moved by plan") go to `decisions/`. Proof goes to the change that made it. Work not done goes to a backlog row. Where the
   code differs from a decision, state what the code does and name the gap.
4. `spec.md` becomes the component page at the same path. Add `decisions: docs/platform/supervision/decisions/` to the model row, in the form the five other rows use, and run
   `fgos coding authority render`.
5. Correct every reference to a moved heading, then remove the links left behind. Skills that cite a section cite its new page.
6. Merge main again. If `spec.md` changed meanwhile, place those changes by the ledger.
7. Compare by machine: split the old file into sentences; each stands in a new page or has its own ledger row with a reason. The script lives in the run's scratch folder, its list in `reports/`.
8. A second reader, not the writer, reads every sentence that has a reason row, and 30 moved passages in their new place. One lost statement means the ledger is read again.

## Verification

`fgos doc check --all` has no new finding, `node scripts/check-decision-citation-drift.mjs` is green, the catalog shows no finding for `supervision`, every old heading has a row, no sentence is unaccounted for, and the reader's result is
in `reports/`.

## Rollback

Revert the phase commit: the old file returns whole.
