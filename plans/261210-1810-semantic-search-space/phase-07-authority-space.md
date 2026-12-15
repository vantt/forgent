# Phase 7: Space authority: authority locate finds components by meaning

Decisions honored: SS-D2, SS-D6. This phase is row `p-peokivdmox`; criterion 12 is `debt-ok`.

Unparked 2026-12-15 (owner): pkm `v0.9.0` ships per-entry units and search at granularity `unit`, and phase 2 pins
it. One condition is left: phase 1's report must conclude "keep"; on "drop" the lead sets this phase `withdrawn`. It
runs in wave 2 beside phases 3, 4 and 5 and is the only wave-2 phase that writes under `packages/semantic-search/`.
It may add to the crate's API; it never changes a signature phases 3 and 4 compile against.

## Inputs

- `reports/measure-authority-recall.md` and `reports/authority-gold.json` (must conclude keep; the profile, pack,
  threshold input, the short-entry and whole-note findings are reused here).
- Phase 2's crate: `open` with a `tree` corpus and include rules, `ensure_ready` with a bound, the digest rebuild.
- pkm `v0.9.0` `docs/DECISIONS.md`, "Phần tử list của file dữ liệu là span và đơn vị" and "Độ mịn của kết quả tìm":
  an entry under 50 characters gets no chunk of its own; a hit outside every unit is a whole-note hit with no unit
  id; a changed `id`/`at` declaration needs the search index deleted. `crates/pkm-core/src/search/engine.rs` lines
  351-362: closing a search stops and joins a thread worker.
- `packages/component-authority/rust/src/locate.rs` lines 40, 166-214 (three row kinds in one list; integer score,
  then kind, then id), `apps/fgos/src/wiring/authority.rs` lines 434-452 (locate is one synchronous answer),
  `apps/fgos/src/wiring/authority_model_dir.rs` lines 35-49 (the model directory rule: `.fgos/authority/model` by
  default; absolute and `..` refused, `.` accepted; resolved to the main checkout from a linked worktree).
- `plans/261215-1236-coding-pack-and-authority/plan.md` (a draft that renames `fgos authority` and moves
  `packages/component-authority/rust/`): it runs after this plan (owner, 2026-12-15). If it has landed anyway when
  this phase starts, stop and raise `coordination-help`.

## Footprint

`packages/semantic-search/spaces.v1.json`, `packages/semantic-search/packs/**`, `packages/semantic-search/rust/**`
(additions only), `packages/component-authority/rust/**`, `apps/fgos/src/wiring/authority.rs`,
`docs/platform/component-authority/spec.md`, `docs/platform/semantic-search/spec.md` (the `authority` space entry),
`changelog.d/261210-authority-locate-by-meaning.md`,
`plans/261210-1810-semantic-search-space/reports/authority-space.md`. No `Cargo.toml`, not `Cargo.lock`, not
`package.json`.

## Steps

1. Crate, additions only: a space may declare `granularity: unit`; a query on such a space returns each hit's unit
   id, and a whole-note hit is marked as such. Test on a fixture YAML list: one hit per entry with its id. The pack
   `packages/semantic-search/packs/authority.yaml` (type `component`, `units: [{in: entry, id: id}]`) is embedded
   with `include_str!`, so no shipped-file entry is needed.
2. Declare space `authority`: granularity `unit`, worker `thread`, `worker_idle` 0, threshold from phase 1's miss
   scores or `provisional`, corpus kind `tree` with an include rule for the one file `components.yaml`. The caller
   resolves the directory through `authority_model_dir::model_dir` and passes it in; a directory equal to the
   project root is refused by name. Contracts and doors are not indexed.
3. component-authority stays free of pkm and of semantic-search: `locate` gains a pure merge that is handed a list
   of `(component id, rank)`. It reorders component rows only; a contract or door row keeps the place its text
   score gives it relative to every other row. One test owns the rule: a component found only by meaning appears; a
   component found by both ranks above one found by text alone; contract and door rows keep their order; an empty
   list gives today's order exactly.
4. Host: `apps/fgos/src/wiring/authority.rs` opens space `authority`, waits for ready with a bound (the model file
   is one file of about 75 KB; the `rules` space builds in about 5 s by the same wait), queries, drops whole-note
   hits, and passes the list to the merge. When the model is missing or the wait runs out, locate answers with the
   text rank alone and says so in its output; it never fails. Test: a second call after a cold first call is ranked
   by meaning.
5. Run `reports/authority-gold.json` through `npm run fgos:dev -- authority locate`, each sentence as one argv
   element, and record top-3 / top-10 for both sentence groups in `reports/authority-space.md`.
6. Changelog fragment `changelog.d/261210-authority-locate-by-meaning.md`; spec updates (component-authority: locate
   ranks components by meaning through semantic-search, contracts and doors by text; semantic-search: the
   `authority` space and the `unit` granularity field).

## Verify

`cargo test -p fgos-semantic-search --features index,test-embedder`, `cargo test -p fgos-component-authority`,
`cargo test -p fgos`, `node scripts/test-affected.mjs run --base <branch point>`. Pass: green; component top-3 at or
above phase 1's hybrid number; contract and door top-3 not below phase 1's text number;
`rg -n 'pkm_|fgos_semantic_search' packages/component-authority/rust` empty.

## Rollback

Before the plan lands: drop this branch from the integration branch; phase 6 records criterion 12 as named debt.
After: the plan's single land is reverted as one commit.
