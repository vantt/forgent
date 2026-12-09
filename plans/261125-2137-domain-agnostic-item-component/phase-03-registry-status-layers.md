# Phase 3: Layer b/c in the domain registry; statusLabels retired
Parked: same as phase 2: the branch is 107 commits behind main and the land refuses it with wal-record-too-large until trunk is merged and `land.regenerate` runs (fixed by plans/261209-0854-land-and-disk-reliability phases 1-2); supervisor holds every land of this plan until that fix is activated in an rc (event 24df42cfc7dc0ef0); lifts: lead:SUPERVISOR

Status: ready. Capability: code:implement. Decisions: D9, D13, D19, §6 3.2, 3.5, 3.8 (mapping in `domain-registry-loader`, row 43; `statusLabels` retired with every caller in one change).

## Inputs
- `plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md` §6 "Thiết kế status" 3.1-3.8 and plan.md "Layer b of coding".
- `domains/coding/registry.yaml` (`statusLabels`), `domains/coding/compiled.json`, `src/state/domain-registry.mjs` (`VALID_STEP_PHASES`, `statusLabels`).
- Callers of `statusLabels`: `src/state/store.mjs`, `src/state/frontier.mjs`, `src/state/work.mjs`, `packages/herdr-fgos-common/rust/src/fgos.rs` (about line 702), the three tests in the footprint.

## Footprint
- `domains/coding/registry.yaml`, `domains/coding/compiled.json`, `domains/marketing/**`
- `src/state/domain-registry.mjs`, `src/state/store.mjs`, `src/state/frontier.mjs`, `src/state/work.mjs`
- `packages/herdr-fgos-common/rust/src/fgos.rs`
- `test/state/domain-registry.test.mjs`, `test/state/status-category.test.mjs`, `test/e2e/fixture-marketing-domain.test.mjs`

## Steps
1. Run GitNexus `impact` upstream on `statusLabels` readers and `VALID_STEP_PHASES`; record the blast radius in the phase report.
2. Add to the registry schema: `statusLayerB` (names, each pointing at one layer-a status), `statusLayerC` per `workType` (stable ids, each pointing at one layer-b name, with tombstones), and a default c per position; a domain without b uses layer-a names, a `workType` without c uses b (3.2).
3. Write coding's layer b from today's row statuses (`proposed`, `parked` → `backlog`; `in-flight` → `todo`; `done`; `dropped` → `wontfix`) plus the layer-a names it lacks; no layer c yet beyond defaults.
4. Replace `VALID_STEP_PHASES` with the root stage list (Init, Discover, Exploring, Plan, Execute, Retrospective, Cleanup; Clarify not stored, §6 3.8, D20) and fix the `exploring` mapping.
5. Remove `statusLabels`; every caller reads category from the fixed layer-a table (one category per status, §6 3.1), the Rust reader in `herdr-fgos-common` included.
6. Add the load-time checks of §6 3.8: every mapping key names a known status, every position has a default c.
7. Regenerate `compiled.json` with the existing build step and run the focused tests.

## Verify
`node --test test/state/domain-registry.test.mjs test/state/status-category.test.mjs test/e2e/fixture-marketing-domain.test.mjs` and `cargo test -p herdr-fgos-common` pass; `rg -n statusLabels src domains packages apps` finds nothing.

## Rollback
`git revert` the phase commit.
