# Phase 7: Space authority: authority locate by meaning

Parked: needs a positive phase 1 measure and a pkm release with per-entry units in data files and search at granularity `unit` (request: `reports/pkm-request-record-units.md`); lifts: phase 1 report + that pkm release (owner)

Decisions honored: SS-D2, SS-D6. This phase is row `p-peokivdmox`; criterion 12 is `debt-ok`.

## Inputs

- `reports/measure-authority-recall.md` (must conclude keep), the pkm release notes of the version that ships
  `reports/pkm-request-record-units.md` (owner direction A, 2026-12-14; why: `reports/advice-pkm-record-units.md`).
- `packages/component-authority/rust/src/locate.rs`, `apps/fgos/src/wiring/authority.rs`,
  `docs/platform/component-authority/spec.md` (line 222 intent).

## Footprint

As in the plan's phase table row 7.

## Steps

1. Raise the pkm tag in `packages/semantic-search/rust/Cargo.toml` only (the one crate that links it).
2. Declare space `authority` (corpus `packages/component-authority/model/components.yaml`, worker `thread`,
   `worker_idle` 0, threshold from phase 1's miss cosines or `provisional`). Its profile turns on `vault.formats`
   yaml and maps the file to type `component` with the existing `vault.types`; the space's pack declares
   `component` with units per list entry keyed by `id`. No file is split or generated; the space queries at
   granularity `unit` and maps each hit's unit id to a row id.
3. `fgos authority locate` merges its text rank with the `authority` space's rank inside component-authority (one
   space, the door's own merge); component-authority enables `fgos-semantic-search/index` behind a feature the host
   turns on.
4. Re-run the doc locate recall gate (pin change, F11) and phase 1's gold set; record both in `reports/authority-space.md`.
5. Changelog fragment `changelog.d/261210-authority-locate-by-meaning.md`; spec updates.

## Verify

`cargo test --workspace`, `npm test`, doc locate eval at or above the pinned numbers, gold-set top-3 at or above
phase 1's hybrid number.

## Rollback

`git revert` the land commit; the pin returns to `v0.7.1` and the `authority` index is unused.
