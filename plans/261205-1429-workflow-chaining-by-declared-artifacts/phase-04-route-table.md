# Phase 4: Route table in workflowFor

Honors DB3 (table rows in the guide vocabulary; judgement only among listed routes, `none` or ask the owner;
no row is judgement, never a guess) and DB4 (bugfix is route rows).

Re-planned 2026-12-16: the old readers of `workflowFor` (`resolveWorkflow` in `src/state/domain-registry.mjs`,
`work-dispatch.mjs` l.516) and `test/state/workflow-multiplicity.test.mjs` were deleted by HNR 5n (`bebe5a70f5`) and 5m
(`c59e306753`), both land point 2. Nothing reads the table today (`rg -n workflowFor --type rust` is empty), so no old
reader moves; the new reader is the workflow kernel.

## Inputs
- Phase 3's six workflows on main (their `input` / `output` declarations are the row keys).
- `domains/coding/registry.yaml` (`workflowFor: {}`, `classification.kind`; `defaultWorkflow` is `discover` after phase 3).
- `packages/workflow/rust/src/definition/catalog.rs` (walks `domains/*/workflows/`; the place that already knows a
  domain directory) and `guide.rs` (the decision-row normaliser and its route check).
- `apps/fgos/src/wiring/backlog_door.rs` `CompiledRegistry` (reads `compiled.json`; confirm it ignores `workflowFor`
  and `defaultWorkflow`).

## Footprint
`domains/coding/registry.yaml`, `domains/coding/compiled.json` (generated), `packages/workflow/rust/src/definition/catalog.rs`,
`packages/workflow/rust/tests/definition.rs`.

## Steps
1. Shape: `workflowFor: { <workType | "*">: { "<artifact>:<status>": { should, mayInstead?, reason,
   listedRoutesOnly? } } }`, routes naming workflow ids or `none`. Rows for coding:
   Harvest rows 13 and 32 (the old discovery edges and verdict) are the first three rows below, and row 39 (the old
   retro pool) is the `plan:done` row (`reports/harvest-work-layer.md`).
   - `*` / `item:init` → `should: coding/discover`;
   - `*` / `discussion:open` → `should: coding/shape`;
   - `*` / `discussion:settled` → `should: coding/plan`;
   - `*` / `plan:ready` → `should: coding/deliver`;
   - `*` / `plan:done` → `should: coding/retro`, `mayInstead: [coding/cleanup, none]` (both optional, D20);
   - `*` / learning record → `should: coding/cleanup`, `mayInstead: [none]`;
   - `bug` / `discussion:settled` → `should: coding/plan` (the bug variant applies inside `plan.yaml`).
   Artifact and status names are the work-item vocabulary's (`packages/work-item/contracts/work-item-vocabulary.v2.json`
   `artifacts`: plan, discussion and their statuses).
2. One reader in the kernel, beside the catalog: `route_table(domain_dir)` reads `registry.yaml`'s `workflowFor`
   through the YAML door and normalises each row with the guide's decision-row normaliser (`should` needs a `reason`;
   every route is a workflow id the catalog holds for that domain, or `none`). A bad row is refused by name when the
   table loads, never at run time.
3. `npm run build:domains`.
4. Tests in `tests/definition.rs`: the shipped coding table loads; a row without `reason` is refused; a route to an
   undeclared workflow is refused; a `bug` row wins over `*` for a bug item.

## Verify
`cargo test -p fgos-workflow --test definition`, `node scripts/build-domain-registry.mjs --check`; closing gate shows
no new red.

## Rollback
Revert the commit and regenerate `compiled.json`.
