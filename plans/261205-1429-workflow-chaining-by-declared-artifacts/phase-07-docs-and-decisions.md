# Phase 7: Docs, decision history and the runner row

Honors L5 question 6 (settled decisions go into the area spec's decision history; settled facts into the area spec),
the documentation write door, and L10 for the authority model (the deleted engine's claims leave the `runner` row).

## Inputs
- DISCUSSION.md §4 (DB1-DB8) and §6; phases 1-6 as landed; `reports/harvest-work-layer.md`.
- `docs/platform/governance.md#decision-scope-to-holder-table` (which spec holds which decision).
- `docs/platform/work-state/spec.md` D-ADR0093 (the absorbed deletions; cite, do not restate).
- `packages/component-authority/model/components.yaml` row `runner` (alias `work-driver`, `owns` lines naming
  ready-work selection, Stage Operation choice, automation loop policy, anti-loop around Work execution).

## Footprint
`docs/platform/workflow/spec.md`, `docs/platform/supervision/spec.md`, `docs/platform/work-state/spec.md`,
`docs/platform/runner/spec.md`, `docs/reading-map.md`, `docs/decisions/index.md` (generated),
`packages/component-authority/model/components.yaml` (row `runner` only).

## Steps
1. For each claim, `fgos doc locate` the unit that carries it and grow that unit.
2. `docs/platform/workflow/spec.md`: replace §10.2 (the long `feature.yaml` cutover) with the six short workflows and
   their in/out/runner; describe the seam, the route table and the ceiling rule; add DB1-DB5, DB7 to "Lịch sử quyết
   định" with the discussion as source.
3. `docs/platform/supervision/spec.md`: remove the `discussions` source; planner and lead starts come from
   `workflow-cases` item records; record DB6 cut 1.
4. `docs/platform/work-state/spec.md` and `docs/platform/runner/spec.md`: record DB8 (the harvest, with its report) and
   that DB6 cuts 2 and 3 were absorbed by D-ADR0093.
5. `components.yaml` row `runner`: drop alias `work-driver` and the `owns` lines of the deleted engine; keep the row.
   `fgos authority check --all` stays green.
6. `docs/reading-map.md`: drop `feature.yaml`/`bugfix.yaml`, add the six workflow files.
7. `fgos decision-index` regenerates `docs/decisions/index.md`.

## Verify
`npm test` doc-health and drift checks (`node --test test/scripts/doc-health.test.mjs`,
`node scripts/check-decision-citation-drift.mjs`), `fgos authority check --all`;
`rg -n "work-driver" packages/component-authority/model` returns nothing;
`rg -n "coding/feature|feature\.yaml" docs/platform/workflow/spec.md docs/reading-map.md` returns only decision-history
lines; closing gate shows no new red.

## Rollback
Revert the commit and regenerate the index.
