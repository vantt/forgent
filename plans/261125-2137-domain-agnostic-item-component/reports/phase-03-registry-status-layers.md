# Phase 3 report: layer b/c in the domain registry, statusLabels retired

## Result
`statusLabels` is gone from `src`, `domains`, `packages`, `apps` (`rg -n statusLabels` finds nothing there). One fixed layer-a table (`STATUS_LAYER_A`, 10 statuses, one category each) now serves every domain.

## Changes
- `src/state/domain-registry.mjs`: `STATUS_LAYER_A`, `ROOT_STAGES` (init, discover, exploring, plan, execute, retrospective, cleanup; clarify never stored), `PHASE_TO_ROOT_STAGE` (clarify -> exploring), `layerBNames`, `layerAStatusForB`, `layerBForC`, `defaultCForPosition`, and `validateStatusLayers` run at load (every b key names a layer-a status; every c names a known b; a workType with layer c has a non-retired default c per position, `doing` excepted, and each default maps to its position). `statusCategoryFor(status)` now reads the fixed table (signature lost its `domain` argument; all three callers in `store.mjs` moved in the same change).
- `domains/coding/registry.yaml`: `statusLabels` replaced by `statusLayerB` (proposed/parked -> backlog, in-flight -> todo, dropped -> wontfix, plus the layer-a names it lacked). No `statusLayerC` yet, so coding reads layer b. `compiled.json` regenerated with `node scripts/build-domain-registry.mjs`; `--check` clean.
- `fixture-marketing` keeps a layer b of its own (`rejected`, `cancelled` -> wontfix); its old "blocked means canceled" regrouping is retired.
- `store.mjs`, `frontier.mjs`, `work.mjs`, `fgos.rs`: callers and comments moved off `statusLabels`. The Rust reader never read the table, only the stamped `statusCategory`; only its comment changed.
- Behavior change to note: `delivered` and `done` moves now stamp category `completed`, `paused` is `in-progress`, and `synthetic`/`triage` items now get categories. `retrospective`/`cleanup` (retired by D20) stamp none.

## Impact blast radius
GitNexus MCP tools were not available in this session, so this is a grep cross-check (impact-analysis posture: degraded). Readers of `statusLabels`: only `statusCategoryFor` (3 call sites, all in `src/state/store.mjs`: `addWork`, `moveWork`, the take path) plus comments in `frontier.mjs`/`work.mjs`/`fgos.rs`. Downstream consumers read the stamped `statusCategory` field (frontier `isResolvedStatus`, herdr dashboard via the Rust reader), whose values for the previously stamped statuses are unchanged. `VALID_STEP_PHASES` has one owner, `src/workflow/definition.mjs:23` (reads at l.321-322). Risk: low-medium (new stamps on tail statuses; replay folds only what an event carries, so old logs replay unchanged).

## Verify
- `node scripts/run-tests.mjs test/state/domain-registry.test.mjs test/state/status-category.test.mjs test/e2e/fixture-marketing-domain.test.mjs`: 52 pass, 0 fail. (Plain `node --test` fails the e2e files with `git-addon-unavailable`; the runner stages the addon.)
- `cargo test -p herdr-fgos-common`: 26 pass.
- Wider: `test/state/{frontier,replay,store}.test.mjs` plus `test/e2e/synthetic-domain.test.mjs`: 223 of 224 pass. The one failure is the synthetic-domain `--once` runner dispatch (exit 4, empty stderr); not run on a clean baseline, so I cannot prove it is pre-existing, but nothing in this change touches dispatch. Treat as unconfirmed.

## Not done (outside write scope)
Step 4 asks to replace `VALID_STEP_PHASES`. It lives in `src/workflow/definition.mjs` (not in this phase's footprint). The root stage list and the phase-to-root mapping are in `domain-registry.mjs` and ready to be imported; the swap in `definition.mjs` and the `exploring` step's `phase: discover` in `domains/coding/workflows/feature.yaml` / `bugfix.yaml` need a write there.
