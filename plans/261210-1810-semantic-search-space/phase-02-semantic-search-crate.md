# Phase 2: semantic-search crate, the pkm pin at v0.9.0, and every shared manifest

Decisions honored: SS-D1, SS-D3, SS-D4, SS-D5, SS-D8, SS-D9.

Changed 2026-12-15 (owner): the pin is pkm `v0.9.0`, commit `8a4cefd18a6cdcdf75db0d297ed5aff53d2786ac`, raised once
for every crate here. This phase writes every file later phases would otherwise share, so phases 3, 4, 5 and 7 run in
one wave. The model rows are phase 8 and the spec is phase 9; both run beside this phase.

## Inputs

- Discussion §4 and §6 (the design), §3 F1-F6, F14-F22.
- The two glue files in full: `packages/documentation/rust/src/pkm.rs` (507 lines),
  `packages/agent-context-engine/rust/src/store.rs` (802 lines), and their callers
  `apps/fgos/src/wiring/doc_locate.rs` (lines 241-249, 284-296, 320, 353, 611),
  `apps/fgos/src/wiring/context_engine.rs` (lines 71-72, 306), `apps/fgos/src/wiring/portfolio.rs` (lines 1374,
  1511-1517, 1779-1816), `apps/fgos/src/main.rs` (lines 590-600).
- The three manifests carrying `tag = "v0.7.1"`: `packages/documentation/rust/Cargo.toml`,
  `packages/agent-context-engine/rust/Cargo.toml`, `apps/fgos/Cargo.toml` (line 66).
- Licence copies and everything that names their directory: `packages/documentation/third-party/pkm/`,
  `packages/documentation/rust/tests/third_party.rs`, `package.json` (lines 44-45, the shipped file list),
  `test/rust-host/release-tree.test.mjs` (line 65), `packages/component-authority/model/layers.yaml` (line 148).
  pkm's `LICENSE` requires the notice to ship with every binary release.
- `test/architecture.test.mjs` lines 1513-1551 (`parseCargoPathDependencies` follows optional path dependencies and
  knows no features), `packages/agent-start-context/rust/Cargo.toml` line 10 (`default-features = false`),
  `.github/cargo-deny.toml`.
- `docs/platform/agent-confinement/spec.md` lines 748-785: a confined unit builds offline and cannot fetch.
- pkm `v0.9.0` `docs/DECISIONS.md` and `docs/MCP-CHANGELOG.md` entries after `v0.7.1`. Known break:
  `pkm_lifecycle::install::model::ensure` takes five parameters at `v0.9.0`; `pkm.rs` lines 196-201 pass six.

## What the crate must carry

Built 2026-12-15 from the `use` lines and calls of both glue files, their tests and the host wiring. Phases 3 and 4
cannot edit the crate, so each row has a test before this phase is done.

| what a consumer does today | where | needed by |
|---|---|---|
| open a session on a corpus with a profile, optional packs, a model directory, an embedder choice and a worker kind | `pkm.rs` 42-48, 221-223; `store.rs` 250-275 | 3, 4 |
| write the profile and packs it generated beside the index, only when changed | `doc_locate.rs` 320, 353 (`profile::write_if_changed`); `store.rs` 657-676 | 3, 4 |
| mirror a list of files into a tree it owns and delete what is no longer listed | `store.rs` 694-737, 750 (`mirror_rows`) | 4, 5 |
| run the index worker in this process; stop it; clear its crash history; probe whether one runs | `pkm.rs` 54, 64, 70-80, 144-151; `tests/locate.rs` 66, 197 | 3 |
| start the external worker through a host port, with a log file beside the index | `doc_locate.rs` 284-296 | 3 |
| wait for ready with a bound; read the state (`starting`, `indexing`, `ready`, `broken`, not-ready refusal) | `pkm.rs` 106-113, 231, 272-273, 316; `store.rs` 271, 362-383 | 3, 4 |
| ask by text and ask by note path, with a limit | `store.rs` 329-392 | 4, 5 |
| doc locate's request and its recall eval over a gold file | `pkm.rs` 239-242, 272 (`structure::locate::Request`, `eval::{parse_gold, Case}`, `Session::locate_eval`) | 3 |
| graph-only open (no search), the in-force select and the validation rules over rule units | `store.rs` 255-286, 419 (`refresh_every`, `Session::query("in_force")`, `validate`) | 4 |
| profile placement used by one test module | `documentation/src/profile.rs` 231-266 (`placement::{place_one, Facts}`, `Profile::find`) | this phase: the test module moves into the crate |
| check and fetch the model, with progress | `pkm.rs` 173-208 (`model::probe`, `model::ensure`, `Progress`, `ModelSource::parse`, `E5_SMALL`, `fetch::curl`) | 3 |
| the licence list | `tests/third_party.rs` 22 (`pkm_cli::third_party_json`) | this phase |

## Footprint

`packages/semantic-search/rust/**`, `packages/semantic-search/spaces.v1.json`, `packages/semantic-search/third-party/**`,
`Cargo.toml`, `Cargo.lock`, `apps/fgos/Cargo.toml`, `packages/documentation/rust/Cargo.toml`,
`packages/agent-context-engine/rust/Cargo.toml`, `packages/documentation/third-party/**`,
`packages/documentation/rust/tests/third_party.rs`, `package.json`,
`packages/component-authority/model/layers.yaml`, `test/architecture.test.mjs`,
`test/rust-host/release-tree.test.mjs`, `.github/cargo-deny.toml`,
`plans/261210-1810-semantic-search-space/reports/pin-v0.9.0.md`. In `packages/documentation/rust/src/pkm.rs`,
`packages/documentation/rust/src/profile.rs`, `packages/agent-context-engine/rust/src/store.rs`,
`apps/fgos/src/main.rs` and `apps/fgos/tests/backlog_add.rs`: only what steps 1 and 6 name.

## Steps

1. **Pin** (after the host step "pin and cache" has committed `Cargo.lock`; this phase never fetches). Fix what no
   longer compiles in the two glue files (`model::ensure` and anything the build names). Copy pkm's `LICENSE` and
   third-party list again from the new tag. Record every behaviour change read from pkm's decisions in
   `reports/pin-v0.9.0.md`. The recall gate on the pin alone is the host step "recall gate" (plan); a drop below
   91.7% / 95.8% and 67.0% / 92.0% is a deviation on a `core` criterion and goes to the run-time ask rule.
2. **Crate.** Create `packages/semantic-search/rust/` (crate `fgos-semantic-search`), a workspace member. Default
   features: none (types and the space file only). Feature `index` pulls `pkm-core`, `pkm-lifecycle`, `pkm-embed` at
   `v0.9.0` with `search`; feature `test-embedder` passes pkm's deterministic embedder through.
3. **Licence.** Move the copies to `packages/semantic-search/third-party/pkm/` and their test into this crate. Change
   the shipped file list in `package.json`, the path in `release-tree.test.mjs` and the ignore line in `layers.yaml`
   in the same change, so the release still carries the licence.
4. **Space file.** `packages/semantic-search/spaces.v1.json` (embedded with `include_str!`) declares `doc-locate`
   (worker `external`, `worker_idle` 600 s), `rules` (worker `thread`, `worker_idle` 0, threshold 0.93, source the
   261130 plan) and `rows` (worker `thread`, `worker_idle` 0, threshold 0.93 `provisional`) with `id`, `owner`,
   `question`, `door`, `corpus`, `threshold`, `worker`, `worker_idle`. `corpus` is one of two kinds: `tree` (a
   directory the caller names, read-only, with include and exclude rules) or `mirror` (a list of files the caller
   hands in; the crate copies them into a tree under the space directory and is the only code that deletes there).
   The space file is the one source of a threshold: the crate writes the number into the profile it hands to pkm.
5. **API**, one function per row of the table, under fgOS names; no consumer-visible type is a pkm type.
   `open(space_id, inputs)` where `inputs` carries the project root, the corpus (`tree` root or `mirror` files), the
   profile text, pack texts, the model directory, the embedder choice and, for an external space, the
   `WorkerLauncher` port. The crate derives `.fgos/runtime/search-spaces/<id>/` and writes profile, packs, mirror,
   databases and the worker log there; no caller ever holds an index path. It keeps a digest of profile and packs in
   the space directory and, when it differs, removes its own database files (fixed names inside that directory) and
   rebuilds. `run_worker(space_id, inputs)`, `stop(space_id)`, `reset(space_id)` (clears crash history, deletes
   nothing), `status(space_id)`, `ensure_ready(space_id, wait)`, `query(space_id, text|note, limit)`, `catalogue()`,
   the locate request and eval, the graph-only rule calls, the model check and fetch. A space id is parsed from the
   file and an unknown one is refused before any path is built. No function takes several space ids. The crate never
   spawns a process.
6. **Freeze the host shapes.** Define `EmbedderChoice` in the crate and point the two re-exports (`pkm.rs` line 18,
   `store.rs` line 35) at it, so `apps/fgos/src/main.rs` line 599 and `apps/fgos/tests/backlog_add.rs` compile
   unchanged through wave 2. Move the placement test module of `profile.rs` into the crate.
7. **Tests** with the test embedder, one per table row, plus: a query names exactly one space; the index path derives
   from the id; both worker kinds reach ready; an unknown space id is refused; thresholds come from the file; a
   changed pack rebuilds the index; the mirror deletes only inside its own tree.
8. **Pre-wire and guard.** Add `fgos-semantic-search` (feature `index`) to the documentation crate, to ACE's `store`
   feature and to `apps/fgos/Cargo.toml`; add it with `index, test-embedder` as a dev-dependency of all three (this
   is what keeps the fake embedder working once phase 6 removes the `pkm-core` dev-dependencies). Architecture test:
   every `Cargo.toml` under `packages/` and `apps/` other than the crate's names no `pkm-*` dependency (allow-list:
   the two consumer manifests, deleted by phase 6); no Rust source outside the crate contains `search-spaces`; every
   manifest on the path from the Node addon and from fgctl to ACE sets `default-features = false` on it and names no
   `store` feature (the walker cannot see features, so the proof is on those manifest lines). Prove the red once on
   a scratch copy and record it in the report. Run `cargo deny check advisories bans sources` and update
   `.github/cargo-deny.toml` only for what the new closure needs.

## Verify

Each alone: `cargo test -p fgos-semantic-search --features index,test-embedder`, `cargo test -p fgos-documentation`,
`cargo test -p fgos-agent-context-engine --features store`, `cargo build -p fgos`; then
`node --test test/architecture.test.mjs test/rust-host/release-tree.test.mjs` and
`node scripts/test-affected.mjs run --base <branch point>`. Pass: all green;
`rg -n 'tag = "v0.7.1"' --glob 'Cargo.toml' packages apps` empty; every `pkm-*` source line of `Cargo.lock` ends in
`#8a4cefd18a6cdcdf75db0d297ed5aff53d2786ac`; the red proof and the recall numbers are recorded.

## Rollback

Before the plan lands: drop this branch from the integration branch. After: the plan's single land is reverted as
one commit; the pin returns to `v0.7.1` and each index rebuilds on next use.
