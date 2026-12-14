# Phase 2: semantic-search component, crate, space file and architecture test

Decisions honored: SS-D1, SS-D3, SS-D4, SS-D5, SS-D8, SS-D9. q-ptc7phxteh is recorded as answered, so the declare may run.

## Inputs

- Discussion §4 and §6 (the design), §3 F1-F6, F14-F22.
- `packages/documentation/rust/src/pkm.rs`, `packages/agent-context-engine/rust/src/store.rs` (the glue to lift:
  SearchOptions/SessionConfig, wait-ready loops, `BUILD_WAIT`/`SEARCH_WAIT`, pkm error mapping, model path rule).
- `packages/agent-context-engine/rust/Cargo.toml` (the `store` feature pattern) and the two consumers' dev-deps
  (`test-embedder`, the `pkm-cli` licence export test).
- `packages/component-authority/model/components.yaml` row `yaml-document` (a T0-native kernel row to copy the shape).
- `test/architecture.test.mjs` (where layering checks live).

## Footprint

`packages/semantic-search/**`, `Cargo.toml` (workspace member), `test/architecture.test.mjs`,
`docs/platform/semantic-search/**`, `packages/component-authority/model/components.yaml` (written by the declare),
`plans/261210-1810-semantic-search-space/reports/semantic-search-row.json`. `Cargo.lock` changes here too (new
member); it is listed in the plan footprint and no other wave-1 phase writes it.

## Steps

1. Write the component row to `reports/semantic-search-row.json` (id `semantic-search`, stack T0-native, hexagon
   kernel, ring none, paths `packages/semantic-search/`, owns: pkm linking, index databases, space declarations,
   index lifecycle; mustNotOwn: what a consumer's door ranks or filters, process spawning). Run
   `fgos authority declare --kind component --row <file> --approved-by q-ptc7phxteh`; then declare the contract
   `semantic-search-spaces` and the door `search-space-lifecycle` (or fold them into `owns`, see plan Authority map).
2. Create `packages/semantic-search/rust/` (crate `fgos-semantic-search`), workspace member in `Cargo.toml`. Default
   features: none (types and the space file only). Feature `index` pulls `pkm-core`, `pkm-lifecycle`, `pkm-embed` at
   tag `v0.7.1` with `search`; feature `test-embedder` passes through pkm's deterministic embedder. Move the `pkm-cli`
   licence export dev-dependency test here.
3. Write `packages/semantic-search/spaces.v1.json` (embedded with `include_str!`) with three spaces whose corpus,
   include/exclude and worker settings are copied verbatim from today's code: `doc-locate` (worker `external`,
   `worker_idle` pkm default 600 s, threshold as doc locate uses today with its spec as source), `rules` (worker
   `thread`, `worker_idle` 0, threshold 0.93 with the 261130 plan as source), `rows` (worker `thread`, `worker_idle`
   0, threshold 0.93 `provisional`). `door`: `fgos doc locate`, `internal` (rules check), `internal` (row near-duplicate).
4. API: `SpaceId` (parsed from the file; unknown id refused), `Space::index_dir(project_root)` deriving
   `.fgos/runtime/search-spaces/<id>/`, `open(space, project_root, worker_port)`, `query(space_id, text|note, limit)`,
   `ensure_ready(space_id, wait)`, `status|stop|reset(space_id)`, `catalogue()`. The external worker is started
   through a port the host implements (`WorkerLauncher`); the crate never spawns a process. No function takes several
   space ids.
5. Unit tests with the test embedder: a query names exactly one space; index path derives from id; both worker kinds
   reach ready; an unknown space id is refused; thresholds come from the file.
6. Architecture test in `test/architecture.test.mjs`: every `Cargo.toml` under `packages/` and `apps/` other than
   `packages/semantic-search/rust/Cargo.toml` names no `pkm-*` dependency, and no Rust source outside that crate
   contains `search-spaces`. Prove the red once by adding a `pkm-core` line to a scratch copy and record the output
   in the phase report. Note: this test is red until phases 3 and 4 land, so land it with an allow-list of the three
   current crates that phases 3 and 4 each shrink; phase 4 leaves the list empty and deletes it.
7. Write `docs/platform/semantic-search/spec.md` (purpose, space fields, API, worker kinds, freshness, "Lịch sử quyết
   định" with SS-D1 to SS-D9 citing the discussion).

## Verify

`cargo test -p fgos-semantic-search --features index,test-embedder`, `node --test test/architecture.test.mjs`,
`fgos authority check --diff origin/main`. Pass: all green, the red proof recorded.

## Rollback

`git revert` the land commit, then `fgos authority declare` cannot un-declare: the revert of
`components.yaml` removes the row (the model is a file).
