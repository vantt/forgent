# Phase 7: Space authority: authority locate by meaning

Parked: needs a positive phase 1 measure and a pkm release that reads YAML/JSON; lifts: phase 1 report + pkm release (owner)

Decisions honored: SS-D2, SS-D6. This phase is row `p-peokivdmox`; criterion 12 is `debt-ok`.

## Inputs

- `reports/measure-authority-recall.md` (must conclude keep), the pkm release notes of the version that reads YAML.
- `packages/component-authority/rust/src/locate.rs`, `apps/fgos/src/wiring/authority.rs`,
  `docs/platform/component-authority/spec.md` (line 222 intent).

## Footprint

As in the plan's phase table row 7.

## Steps

1. Raise the pkm tag in `packages/semantic-search/rust/Cargo.toml` only (the one crate that links it).
2. Declare space `authority` (corpus `packages/component-authority/model/components.yaml`, worker `thread`,
   `worker_idle` 0, threshold from phase 1's miss cosines or `provisional`).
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
