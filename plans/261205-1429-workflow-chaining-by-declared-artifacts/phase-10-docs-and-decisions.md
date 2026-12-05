# Phase 10: Docs and decision history

Parked: documents phases 7 and 8, which wait on set A's read port; lifts: 261125-2137-domain-agnostic-item-component

Honors L5 question 6 (settled decisions go into the area spec's decision history; settled facts into the area
spec) and the documentation write door.

## Inputs
- DISCUSSION.md §4 (DB1-DB8) and §6.
- Phases 1-8 as landed.
- `docs/platform/governance.md#decision-scope-to-holder-table` (which spec holds which decision).

## Footprint
`docs/platform/workflow/spec.md`, `docs/platform/supervision/spec.md`, `docs/platform/work-state/spec.md`,
`docs/platform/runner/**`, `docs/reading-map.md`, `docs/decisions/index.md` (generated).

## Steps
1. For each claim, `fgos doc locate` the unit that carries it and grow that unit.
2. `docs/platform/workflow/spec.md`: replace §10.2 (the long `feature.yaml` cutover) with the six short
   workflows and their in/out/runner; describe the seam in the scheduling projection and the ceiling rule;
   add DB1-DB5, DB7 to "Lịch sử quyết định" with the discussion as source.
3. `docs/platform/supervision/spec.md`: remove the `discussions` source (l.89), say planner/lead starts come
   from `workflow-cases` item records; record DB6 cut 1.
4. `docs/platform/runner/**` and `work-state/spec.md`: record DB6 cut 2 and DB8; remove `work-driver`, the
   loop, the pools.
5. `docs/reading-map.md`: drop deleted paths, add the six workflow files.
6. Regenerate `docs/decisions/index.md` with `fgos decision-index`.

## Verify
`npm test` (doc-health and drift checks) green; `rg -n "discussion_source|runner/loop\.mjs|work-driver" docs/platform docs/reading-map.md` returns nothing.

## Rollback
Revert the commit and regenerate the index.
