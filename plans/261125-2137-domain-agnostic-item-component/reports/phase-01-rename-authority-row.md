# Phase 1 report: rename work-state row to work-item

Changed:
- `packages/component-authority/model/components.yaml`: row id and canonical are `work-item`; `work-state` and `work item record` are aliases; `decision-kind:work-state` kept; `meaning` and `summary` narrowed to the record; `packages/work-item/` added to `paths`; comment on `src/state/` naming p-ldv3buicjb and the frozen Work store.
- `docs/platform/README.md`, `component-boundary.md`, `architecture-map.md`: component rows and the three summary bullets now say `work-item`, with `packages/work-item/` in paths.

Verification:
- `node --test test/architecture.test.mjs`: 85 pass, 1 fail (A4 boundary guard, `git-addon-unavailable: addon not shipped`), raised by the YAML parser addon missing in this environment, not by the model.
- `fgos authority model|locate` and `npm run fgos:dev` were refused by the sandbox permission gate, so the two `locate` checks were NOT run.

Concerns:
- `packages/component-authority/model/contracts.yaml` still has `provider: work-state` (and `docs/platform/work-state/` paths) in about 10 rows; it is outside this phase's write scope. It resolves through the alias but should be repointed by an owner of that file.
- The `owns` list and the `mustNotOwn` of the row were left unchanged (step 2 names only meaning and summary).

## Follow-up: packages/work-item/ removed from paths

Lead decision: `packages/work-item/` does not exist yet, so it is no longer in the work-item row's `paths` in `components.yaml`, nor in the rendered rows of `docs/platform/README.md` and `docs/platform/component-boundary.md` (removed by hand). Phase 4 adds it when it creates the directory. `grep -rn packages/work-item docs packages/component-authority` is now empty.

Not done: `fgos authority model` (regeneration) was refused by the sandbox permission gate (approval required), so the doc rows were edited by hand to match the model; re-run it where allowed to confirm no diff. `fgos authority locate` Verify steps and `scripts/doc-health.mjs` were likewise not run. `node --test test/architecture.test.mjs`: 85 pass, 1 fail (A4 boundary guard) from `git-addon-unavailable: addon not shipped` in this worktree, an environment limit, not from this change.
