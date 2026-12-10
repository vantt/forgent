# Phase 1 report: rename the work-state row to work-item

## Model changes

- `packages/component-authority/model/components.yaml`: row id and canonical are `work-item`; `work-state` and `work item record` are aliases; `decision-kind:work-state` is kept; `meaning` and `summary` are narrowed to the record; a comment on `src/state/` names backlog row p-ldv3buicjb and the frozen Work store.
- `packages/work-item/` is deliberately NOT in the row's `paths`: the directory does not exist yet, and phase 4 adds it when it creates it. `grep -rn packages/work-item docs packages/component-authority` finds no path entry.
- `packages/component-authority/model/contracts.yaml`: every contract that named `work-state` as a component now names `work-item`, because the model resolves components by id only (`resolve_component` in `packages/component-authority/rust/src/model.rs`). That is 9 providers (`cli-io-contract` envelope row, the CTR002 row, `docs.work-state/cli-io-contract`, `knowledge-registry`, `non-transitioning-records`, and the four `work-state/*` machine contracts) and 3 consumers (`docs.runner/unit-run-result`, `run-result/run-result.read.v1`, `run-result/unit-summary.read.v3`). The "Provider work-state via package" phrase in the four machine-contract meanings now reads work-item. Contract ids, canonicals and paths (`docs/platform/work-state/`, `packages/work-state/`) are unchanged: they are file locations, not component references. No other file under `packages/component-authority/model/` references the component `work-state` (only the `decision-kind:work-state` alias and path strings remain).

## Rendered views

`fgos authority render` was refused by the sandbox permission gate, so the blocks were edited by hand to what `render.rs` produces (rows sorted by id; `work-item` sorts before `workflow`, so row positions did not move). Re-run `fgos authority render` / `check` where allowed to confirm no diff.

- `docs/platform/README.md`, `docs/platform/component-boundary.md`, `docs/platform/architecture-map.md` component rows: earlier commits.
- `docs/platform/governance.md` holder table: scope cell is now `work-item<br>work-state<br>work item record<br>decision-kind:work-state<br>Work Lifecycle Engine` (id first, then ASCII aliases); read-first and narrative-home paths unchanged.
- `docs/platform/system-overview/spec.md`: area map row `work-state` lists components `learning-docs-registry`, `work-item` with the new `meaning`; the seven shared-entity rows (lines 258-264) have owner `work-item`.
- `docs/platform/architecture-map.md` contract registry: Provider column `work-item` on 9 rows (CTR rows at 674/676, three prose docs.work-state rows, four `work-state/*` rows) and Consumers `work-item` on 3 run-result rows; the four machine-contract Contract cells say "Provider work-item via package".
- `observe-shared-entities` and `workflow-shared-entities` blocks do not mention the component and need no change.

## Prose

- `docs/platform/workflow/spec.md:202` now names the `work-item` row of component-boundary.md.

## Verify

- `node --test test/architecture.test.mjs`: 85 pass, 1 fail (A4 boundary guard, `git-addon-unavailable: addon not shipped`), an environment limit (addon missing in this worktree), not caused by the model. Run in the earlier round; not re-run after the contract repoint.
- `fgos authority render`, `fgos authority model|locate`, `npm run fgos:dev` and `scripts/doc-health.mjs`: refused by the sandbox gate or not run, so the two `locate` checks and the render diff check have NOT been run here.
- Land-ready close step (regenerate chain): `node scripts/export-command-selectors.mjs`, `node scripts/git-one-door-scan.mjs --root . --write-census` and `cargo fmt --all` ran clean and changed no file (`git status --short` empty afterwards, so `mutation-census.v1.json` and the command selectors were already current). `fgos authority render` was refused (needs approval) and the host binary path (`FGOS_HOST_BIN`) could not be read, so the authority render did NOT run; the rendered docs are unverified against the model. `npm run build:skills` was not attempted (not allowed here).

## Deferred

The row's `owns` list (and `mustNotOwn`) and the aliases `vòng đời công việc` and `Work Lifecycle Engine` still describe the claim/gate lifecycle. Phase 10 must narrow them when Work's item authority retires. They were not changed now.
