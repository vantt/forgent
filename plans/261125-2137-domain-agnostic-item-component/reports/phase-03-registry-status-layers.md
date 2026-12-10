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

## Review fixes (step 4 now done)

**Changed**
- One stage list: `ROOT_STAGES` (init, discover, exploring, plan, execute, retrospective, cleanup; no stored clarify) is read in `src/workflow/definition.mjs` from `packages/work-item/contracts/work-item-vocabulary.v2.json` (`rootStages`, with a note that clarify belongs to intake; phase 4 extends this file with statuses, levels and transitions) and is the set the loader checks a step `phase` against. `src/state/domain-registry.mjs` re-exports it; `PHASE_TO_ROOT_STAGE` and `rootStageForPhase` are deleted (no caller). The source holds no stage literal, so the A4 step-literal guard passes on its own merits, with no value hidden from it. The new contract file is not yet registered in `packages/component-authority/model/contracts.yaml` (siblings such as `supervision/plan-vocabulary.v1` are); that file is outside this scope and is listed in needsWrites.
- Coding `exploring` steps are `phase: exploring` in `feature.yaml` and `bugfix.yaml`; `compiled.json` regenerated, `--check` clean. Fixture domains `triage` and `fixture-marketing` moved from `clarify` to `exploring`, since `clarify` is now refused.
- `discoverableSteps` now means exploring-phase plus discover-phase steps (was clarify plus discover), so `fgos discover`, the discover pool and `fgos step` still reach the coding exploring step.
- Layer helpers: a layer-a status that no layer-b name points at keeps its layer-a name as its layer-b name, in `layerAStatusForB` and `layerBNames`; `defaultCForPosition` and `layerBForC` now agree (fixture-marketing `done`).
- `src/state/work.mjs` comment corrected: `delivered` and `done` map to `completed`; only `retrospective` and `cleanup` carry no `statusCategory`.
- The e2e wontfix case names its owning proof, the declined+canceled case in `test/state/frontier.test.mjs`.
- Tests: `test/workflow/definition.test.mjs` (init, exploring accepted; clarify, unknown refused), `test/state/domain-registry.test.mjs` (layer fallback, stage list, triage).

**Readers of a step's phase checked** (src, bin, apps, packages): consumers of `stepForPhase` / `stepsForPhases` / `discoverableSteps` in `src/state/{store,replay,frontier,discover-pool,plan-pool}.mjs`, `src/runner/{loop,claim-port,work-compat}.mjs`, `src/intake/{discovery,plan}.mjs`, `src/verbs/state/step.mjs`, `bin/fgos.mjs`. The `'discover'` lookups (store.mjs:1366, replay.mjs:581, loop.mjs:1355) take the first discover-phase step, still `discovery`, so unaffected. The one reader that grouped by discover was `discoverableSteps`, fixed above. `stepForPhase(..., 'clarify')` (loop.mjs:791, bin/fgos.mjs:544, discovery.mjs:160) already returned undefined for coding and falls back to the first step; fixtures' first step is the old clarify step, so unchanged. No reader outside this unit's write scope needs a change. Rust crates do not read step phase.

**Verify**: the five listed test files run 155 tests, 126 pass; the 29 failures are all door-check cases in `test/architecture.test.mjs`, the same 29 as before this change, none touching these files. A4 cases passing: `A4 boundary guard: ... ZERO imports from state/ or workflow/`, `A4 boundary guard: ... name no domain or Workflow step literal`, `A4 dynamic-load guard: no computed import()/require()...`, `A4 dynamic-load guard catches a computed specifier...`, `A4 guarded folders hold only plain .mjs sources`; `cargo test -p herdr-fgos-common` 26 pass. In `test/architecture.test.mjs` the A4 guard passes; 29 other door-check cases fail and none touches these files (not investigated, not run on a clean baseline).

**Deferred notes**
1. Once `paused` gets FSM edges, coding paused items appear in the herdr DOING box unless `paused` gets a `parkReason`.
2. The load check keys defaults by layer-a status only; the full position key (workType, stage, step, status) is the core crate's (phase 5).

**Third review fix: ship the vocabulary contract**
- `package.json` `files` now lists `packages/work-item/contracts/work-item-vocabulary.v2.json` (one entry, next to `packages/work-state/contracts/event-streams.v1.json`), because `src/workflow/definition.mjs` reads it at load and a released payload would otherwise fail to load any workflow.
- No test owns "every runtime-read contract is shipped in `package.json` files"; `test/install-packaging.test.mjs` only checks the allowlist takes effect and has no generated hook files. None added.
- Registering the new contract in `packages/component-authority/model/contracts.yaml` is left to phase 4, which edits that file.
- Verify: `node scripts/run-tests.mjs test/workflow/definition.test.mjs` 21 pass; `test/install-packaging.test.mjs` 5 pass.

## Close step

Ran the land.regenerate steps in order at the branch tip:
- `node scripts/export-command-selectors.mjs`: ran, changed no file.
- `node scripts/git-one-door-scan.mjs --root . --write-census`: ran, 0 undeclared sites; rewrote `packages/git/contracts/mutation-census.v1.json` (7 lines changed). Kept.
- `cargo fmt --all`: ran, changed no file.
- `npm run build:skills` and `fgos authority render`: not run (outside this sandbox's scope; not attempted). They may still need running before land.

Only file changed outside the report: `packages/git/contracts/mutation-census.v1.json`.
