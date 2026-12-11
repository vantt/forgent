# Phase 3: doc locate on space doc-locate, lifecycle door, doctor rows, model key

Decisions honored: SS-D4, SS-D5, SS-D7, SS-D8; L10 (move every caller, delete the old path in the same change).

## Inputs

- Phase 2's crate and `docs/platform/semantic-search/spec.md`.
- `packages/documentation/rust/src/pkm.rs`, `packages/documentation/rust/src/locate.rs`,
  `apps/fgos/src/wiring/doc_locate.rs` (lines 256-295, 360, 630: `ensure_worker`, `spawn_detached`, `doc index`),
  `apps/fgos/src/wiring/doctor/documentation.rs`.
- `src/cli/command-registry.mjs` (entry near line 2718), `packages/host-runtime/contracts/command-manifest.json`,
  `bin/fgos.mjs` (any `doc index` mention).
- `packages/distribution/contracts/doctor-registry.v1.json` (rows `doc-locate-model`, `doc-locate-index`, fix
  `doc-locate-model-fetch`, and the group lists near lines 132 and 167).
- `core/config-standard/docLocate.yaml`, `core/config-schema/docLocate.schema.yaml`; how the config door treats a
  renamed key (`rg -n 'renamed|retired' packages/config/rust/src`).
- Callers of the old names: `rg -l "doc index|doc-locate-index|doc-locate-model|docLocate" core domains docs src apps packages bin test scripts`.

## Footprint

As in the plan's phase table row 3 (documentation crate, doc locate wiring, new `search_space.rs`, doctor wiring and
registry, command registry and manifest, config standard/schema, the doc and how-to pages naming the old verb,
`changelog.d/261210-semantic-search-space.md`, `apps/fgos/Cargo.toml`, `Cargo.lock`).

## Steps

1. Replace the documentation pkm adapter with calls to `semantic-search` space `doc-locate`; remove its `pkm-*`
   dependencies (and dev-deps) and enable `fgos-semantic-search/index` instead. Keep the `Locator` port; the door's own
   work (`--area`, mentions, canonical names) stays in documentation.
2. Host: implement `WorkerLauncher` once in `apps/fgos/src/wiring/search_space.rs` with the existing detached-spawn
   code moved from `doc_locate.rs`; the worker entry becomes `fgos search-space run --space <id> --dir <root>`.
3. Add verb `fgos search-space status|stop|reset|run [--space <id>]`; with no `--space`, `status` prints the
   catalogue (id, question, door, index state) for every space. Delete `fgos doc index` from the wiring, the command
   registry and the manifest.
4. Doctor: rename rows to `semantic-search-model` and fix `semantic-search-model-fetch` (owned by semantic-search),
   replace `doc-locate-index` by one read-only pointer row `semantic-search-index` covering every space ("N spaces
   not built, run `fgos search-space status`"). Update the group lists.
5. Config: move `docLocate.modelSource` to `semanticSearch.modelSource` (standard and schema files); delete the old
   files. If the config door has a retired-key mechanism, register the rename there; otherwise the changelog states it.
   Update `packages/config` fixtures that list the key.
6. Update every caller found in Inputs (write-door fragment, specs, how-to, layout contract, doctor contract) to the
   new verb, rows and key. Update the document-identity spec: its search door is `semantic-search`, index path
   `.fgos/runtime/search-spaces/doc-locate/`.
7. Write `changelog.d/261210-semantic-search-space.md`: new verb, removed `fgos doc index`, renamed doctor rows and
   config key, one rebuild of each index on first use, which old `.fgos/runtime` directories may be deleted.
8. Remove `packages/documentation/rust/Cargo.toml` from the architecture test's allow-list.

## Verify

`cargo test -p fgos-documentation -p fgos`, `npm test`, `node --test test/architecture.test.mjs`, then in this
worktree `npm run fgos:dev -- doc locate --eval` after the index is built (ask the supervisor for a quiet window).
Pass: green, eval numbers at or above the pinned ones (record them), `npm run fgos:dev -- doc index status` answers
unknown verb, `rg` from Inputs returns only history and changelog files.

## Rollback

`git revert` the land commit; the old `doc-locate` index rebuilds on next use.
