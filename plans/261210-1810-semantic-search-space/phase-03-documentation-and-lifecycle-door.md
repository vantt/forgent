# Phase 3: doc locate on space doc-locate, lifecycle door, doctor rows, model key

Decisions honored: SS-D4, SS-D5, SS-D7, SS-D8; L10: every caller moves here and the old code path is deleted here.
The then-unused `pkm-*` manifest lines are deleted by phase 6, in the same single land.

Runs in wave 2 beside phases 4, 5 and 7. It edits no `Cargo.toml`, not `Cargo.lock`, not `test/architecture.test.mjs`
and nothing under `packages/semantic-search/`. A gap in the crate's API is raised to the lead, never patched here.

## Inputs

- Phase 2's crate (rustdoc and tests) and `docs/platform/semantic-search/spec.md`.
- `packages/documentation/rust/src/pkm.rs`, `locate.rs`, `packages/documentation/rust/tests/locate.rs` (lines 66, 197
  run and stop a worker), `apps/fgos/src/wiring/doc_locate.rs` (lines 241-249 paths, 284-296 `spawn_detached` and
  `worker.log`, 320 and 353 profile writes, 364 the `status --wait 900` hint, 611 `run_worker`, 677-684 reset),
  `apps/fgos/src/wiring/doctor/documentation.rs` (lines 16, 106-117: `MODEL_SOURCE_KEY`, the default source and the
  fetch into the machine model folder).
- Verb dispatch and declarations: `apps/fgos/src/routing.rs` (line 22 embeds `command-routes.json`),
  `apps/fgos/src/main.rs` (lines 212-213, 576-579: `doc_locate::INDEX_DESCRIPTOR`), `apps/fgos/src/cli_projector.rs`,
  `src/cli/command-registry.mjs` (lines 2843-2878; line 2874 `eventStoreChild: ['index']`),
  `packages/host-runtime/contracts/command-routes.json` (lines 565-567, 600-602),
  `packages/host-runtime/contracts/command-manifest.json`, `apps/fgos/src/invocation_doors.rs` (line 322),
  `test/rust-host/fixtures/store-declaration-vectors.json` (line 12), `test/rust-host/command-routes.test.mjs`.
- `packages/distribution/contracts/doctor-registry.v1.json` (rows at lines 911 and 917, fix at 1039, group lists near
  147 and 182).
- `core/config-standard/docLocate.yaml`, `core/config-schema/docLocate.schema.yaml`,
  `packages/config/contracts/migration.v1.json` and `packages/config/rust/src/migrate.rs` lines 192-226: the retired
  list drops a key, it does not move its value. `test/rust-host/fgctl-init-fixture.mjs` lines 98-104, 153 (a global
  config naming a local model folder is a supported setup).

## Footprint

`packages/documentation/rust/src/**`, `packages/documentation/rust/tests/**`, `apps/fgos/src/wiring/doc_locate.rs`,
`apps/fgos/src/wiring/search_space.rs`, `apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/wiring/doctor/**`,
`apps/fgos/src/routing.rs`, `apps/fgos/src/main.rs`, `apps/fgos/src/cli_projector.rs`,
`apps/fgos/src/invocation_doors.rs`, `apps/fgos/tests/doc_locate.rs`,
`packages/distribution/contracts/doctor-registry.v1.json`, `packages/host-runtime/contracts/command-manifest.json`,
`packages/host-runtime/contracts/command-routes.json`, `src/cli/command-registry.mjs`, `bin/fgos.mjs`,
`test/rust-host/fixtures/store-declaration-vectors.json`, `test/rust-host/command-routes.test.mjs`,
`core/config-standard/docLocate.yaml`, `core/config-schema/docLocate.schema.yaml`,
`core/config-standard/semanticSearch.yaml`, `core/config-schema/semanticSearch.schema.yaml`,
`packages/config/rust/src/bundle.rs`, `packages/config/contracts/fixtures/repo-differences.v1.json`,
`test/rust-host/fgctl-init-fixture.mjs`, `core/skills/_shared/write-door.md`, `docs/platform/documentation/**`,
`docs/platform/packaging-distribution/**`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`,
`changelog.d/261210-semantic-search-space.md`.

## Steps

1. Replace the documentation pkm adapter with calls to `semantic-search` space `doc-locate`: no source or test file
   of the crate names `pkm_`, and the host passes no index, profile or log path. Keep the `Locator` port; the door's
   own work (`--area`, mentions, canonical names, rendering the profile text) stays in documentation. Add one test
   that the options handed to the space equal today's values (the recall gate itself runs once, in phase 6).
2. Host: implement `WorkerLauncher` once in `apps/fgos/src/wiring/search_space.rs` with the existing detached-spawn
   code moved from `doc_locate.rs`; the worker entry becomes `fgos search-space run --space <id> --dir <root>`.
3. Add verb `fgos search-space status|stop|reset|run [--space <id>]`. With no `--space`, `status` prints the
   catalogue (id, question, door, index state). `run` on a `thread` space is refused by name. `reset` clears crash
   history and deletes nothing. Declare the verb as `doc index` is declared today: same `store` class, `run` an
   event-store child. Delete `fgos doc index` from the wiring, the dispatch files, the command registry, the routes,
   the manifest and the store-declaration vector.
4. Doctor: rename rows to `semantic-search-model` and fix `semantic-search-model-fetch`, replace `doc-locate-index`
   by one read-only pointer row `semantic-search-index` covering every space ("N spaces not built, run
   `fgos search-space status`"). Update the group lists. Phase 4 renames the same fix id where ACE names it.
5. Config: the key becomes `semanticSearch.modelSource` (standard and schema files; the old two files are deleted;
   `packages/config` fixtures updated). The old key is not added to the retired list. When `docLocate.modelSource`
   is set and the new key is not, the model fix refuses by name and says which key to set; it never falls back to
   the default source. One test owns that refusal.
6. Update the callers inside this footprint (write-door fragment, the documentation and packaging-distribution specs
   and contracts, the how-to) to the new verb, rows, key and licence path. The document-identity spec says: search
   door `semantic-search`, index at `.fgos/runtime/search-spaces/doc-locate/`, pin `v0.9.0` held by semantic-search.
7. Write `changelog.d/261210-semantic-search-space.md`: new verb, removed `fgos doc index`, renamed doctor rows and
   config key (set the new key; the old one is refused, not read), pkm `v0.9.0`, one rebuild of each index on first
   use, which old `.fgos/runtime` directories may be deleted, and that a worker started by the old release exits by
   itself after its idle time.

## Verify

`cargo test -p fgos-documentation`, `cargo test -p fgos`, `node --test test/rust-host/command-routes.test.mjs`,
`node scripts/test-affected.mjs run --base <branch point>`. Pass: green; `npm run fgos:dev -- doc index status`
answers unknown verb; `npm run fgos:dev -- search-space status` lists three spaces;
`rg -n 'pkm_' packages/documentation/rust apps/fgos/src/wiring/doc_locate.rs apps/fgos/tests/doc_locate.rs` empty;
`rg -n 'doc index|doc-locate-index|doc-locate-model|docLocate'` over this phase's footprint paths returns only the
changelog fragment and the refusal of step 5.

## Rollback

Before the plan lands: drop this branch from the integration branch (phases 4 and 7 do not build on it). After: the
plan's single land is reverted as one commit.
