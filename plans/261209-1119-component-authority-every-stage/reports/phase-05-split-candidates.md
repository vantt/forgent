# Phase 5: split-candidate components

Rule: an `exceptions` path that holds the `path` of a contract the component provides. Run over `packages/component-authority/model/` on the phase branch (no refusal rows were found: no exception lies under a subcomponent's paths).

| component | exception path | contract it provides at that path | exception reason |
|---|---|---|---|
| work-state | src/state/store.mjs | CTR002 | Work's single mutation door: it catches up its consumer gate |
| runner | src/runner/loop.mjs | CTR003 | selects ready work and parks or halts the runner automation |

Neither is split here. Proposed backlog rows are in `phase-05-report.md`.
