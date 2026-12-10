# Phase 4 report: Record contracts v2

## What was written

- Extended [`packages/work-item/contracts/work-item-vocabulary.v2.json`](../../../packages/work-item/contracts/work-item-vocabulary.v2.json) while keeping `rootStages` intact for `src/workflow/definition.mjs`:
  - `itemLevels` (`initiative`, `phase`), `priorities` (`P0`–`P3`), `bodySections` (`Why`, `Done when`, `Notes`), `linkRelations` (`source`, `dependsOn`, `discoveredFrom`, `parent`, `mergedInto`).
  - `statusCategories` and `layerAStatuses` (all 10 layer-a statuses mapped to their single category, with `doing` marked `derived: true`).
  - `transitions` encoding all 22 edges of §6 3.9 with `condition` (`holder-only`, `reason-required`, `person-only`, `after-last-stage`).
  - `artifacts` (`plan`, `phase`, `discussion`) with address formats (`plan:<dir>`, `plan:<dir>#phase-<id>`, `discussion:<ds-id>`), statuses (including `parked` with `reason` and `lifts` on phases), and transitions (including `claim-required` for `plan` `ready -> running` and `park-reason-and-lifter-required` for `phase` `-> parked`).
- Created [`packages/work-item/contracts/backlog-item.schema.v2.json`](../../../packages/work-item/contracts/backlog-item.schema.v2.json) (Draft 2020-12):
  - Separates authored fields (`title`, body sections `Why`/`Done when`/`Notes`) from store-owned rendered fields (`id`, `status`, `statusC`, `statusCategory`, `stage`, `step`, `domain`, `workType`, `workflow`, `workflowDigest`, `source`, `dependsOn`, `discoveredFrom`, `parent`, `mergedInto`, `goal`, `goalRank`, `reviewed`, `active`, `ceiling`, `priority`, `area`, `parkReason`, `notBefore`, `waitingOn`, `created`, `createdBy`) via `x-fgos-field-ownership` and per-property `x-fgos-owner` / `x-fgos-reverse-load` / `x-fgos-derived`.
  - Adds `$defs.planRenderedFrontmatter` (`status`, `lead`, `host`, `base`, `phaseStatuses`) and `$defs.discussionRenderedFrontmatter` (`status`, `planner`, `host`) as store-owned rendered artifact fields (D2).
- Created [`packages/work-item/contracts/work-item-events.v1.json`](../../../packages/work-item/contracts/work-item-events.v1.json) (Draft 2020-12):
  - Covers all item and artifact event payloads (`work-item.created`, `work-item.status-set`, `work-item.stage-set`, `work-item.layer-c-set`, `work-item.link-added`, `work-item.link-removed`, `work-item.goal-list-set`, `work-item.ceiling-set`, `work-item.facts-set`, `work-item.imported`, `work-item.artifact-status-set`, `work-item.artifact-claim-set`, `work-item.artifact-claim-released`), each carrying `writer`, `baseVersion`, `idempotencyKey`, and `at`.
- Created [`packages/work-item/contracts/work-item-refusals.v1.json`](../../../packages/work-item/contracts/work-item-refusals.v1.json):
  - Declares all required reason codes (`stale-base-version`, `replayed-key`, `transition-not-allowed`, `unknown-item`, `unknown-layer-c`, `stage-not-derivable`, `cycle`, `hand-written-stage`, `both-sides-changed`, `held-other-machine`, `held-claimed`, `claim-not-held`) plus `writer-unresolved`, `unknown-domain`, `unknown-work-type`, `invalid-ceiling`, and Event Store pass-through refusals.
- Moved `discussion.schema.v1.json` byte-for-byte unchanged to [`packages/work-item/contracts/discussion.schema.v1.json`](../../../packages/work-item/contracts/discussion.schema.v1.json) and removed `packages/portfolio/`.
- Updated [`packages/component-authority/model/contracts.yaml`](../../../packages/component-authority/model/contracts.yaml) to replace the three `portfolio/*` rows with the five `work-item/*` contract rows (`provider: work-item`, preserving old `portfolio/*` ids as aliases where applicable).
- Updated [`packages/component-authority/model/components.yaml`](../../../packages/component-authority/model/components.yaml) to remove the deleted `packages/portfolio/` entry from `supervision.paths` (keeping `packages/work-item/` already present on `work-item`).
- Ran `fgos authority render --dir /home/vantt/projects/forgent` (and verified `authority render --check` reports `"drift": []`), updating:
  - [`docs/platform/README.md`](../../../docs/platform/README.md)
  - [`docs/platform/component-boundary.md`](../../../docs/platform/component-boundary.md)
  - [`docs/platform/architecture-map.md`](../../../docs/platform/architecture-map.md)

## Verify output

- `rg -n "packages/portfolio" --glob '!plans/**'`: 0 matches.
- JSON parse & Draft 2020-12 validation:
  - `node -e` `JSON.parse` passed for all 5 files under `packages/work-item/contracts/`.
  - Python `jsonschema.Draft202012Validator.check_schema` passed for `backlog-item.schema.v2.json` and `work-item-events.v1.json`; `Draft7Validator.check_schema` passed for moved-unchanged `discussion.schema.v1.json`. Validated 13 positive event samples, 3 negative event samples, and sample item/plan/discussion frontmatter objects.
- `cargo test -p fgos-component-authority`: all suites passed (57 unit + 21 check_edges + 3 check_score + 28 model_checks + check_rules), including `every_top_level_package_contract_file_and_every_prose_contract_has_exactly_one_row` and `every_component_paths_entry_exists_on_disk`.
- `fgos authority check --diff main --json --dir /home/vantt/projects/forgent`: `ok: true`, `new: 0`, `unowned: 0`, `ambiguous: 0`.
- `node scripts/run-tests.mjs --test-reporter=spec test/workflow/definition.test.mjs test/state/domain-registry.test.mjs`: 53/53 passed.
- `node scripts/git-one-door-scan.mjs --root . --check`: exit 0 (`0 undeclared site(s)`).
- `node scripts/run-tests.mjs --test-reporter=spec test/architecture.test.mjs`: 57 pass, 29 fail. All 29 failures are pre-existing door-check cases because `run-tests.mjs` creates `.fgos/runtime/` inside the linked worktree, which causes `apps/fgos/src/wiring/authority_model_dir.rs` (`if root.join(".fgos").exists()`) to resolve `authority.modelDir` from the worktree's nonexistent `.fgos/config.yaml` (defaulting to `.fgos/authority/model`) rather than `main`'s `.fgos/config.yaml`, returning `doors: []` (`authority: inactive`). The same 29 failures were recorded on Phase 3's baseline. Running `node --test test/architecture.test.mjs` with `.fgos/` absent from the worktree and `FGOS_HOST_BIN` pointed at the built binary passed 85/86 (all 29 door tests passed; only the A4 `git-addon-unavailable` probe failed when the addon manifest sat outside the worktree).

## Anything left

- None for Phase 4. Downstream Phase 5 (`fgos-work-item` crate) consumes the new contracts under `packages/work-item/contracts/`.
