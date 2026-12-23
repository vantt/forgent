# Phase 1: The record asks for the discovery

Parked: waits for plan 261222-1138-value-facts-intake-discover to be done, because phase 2 reads what it delivers; lifts: 261222-1138-value-facts-intake-discover

Capability: code:implement

## Inputs

- `plan.md`, decisions 1, 3 and 8.
- `packages/workflow/rust/src/records.rs`: `records_of_item` and its doc comment.
- `packages/workflow/rust/tests/projection.rs`: `a_case_run_workflow_holds_and_several_routes_...`.
- `packages/workflow/rust/src/definition/validate.rs`: `normalize_runner` already accepts `maxRounds` for a case runner.
- `domains/coding/workflows/discover.yaml`; `docs/platform/workflow/spec.md` section 10.2.

## Files

`domains/coding/workflows/discover.yaml`, `domains/coding/compiled.json` (generated), `packages/workflow/rust/src/records.rs`,
`packages/workflow/rust/tests/projection.rs`, `packages/workflow/rust/tests/definition.rs`, `docs/platform/workflow/spec.md`.

## Steps

1. In `discover.yaml` set `runner: { kind: case, ref: "coding:discover", maxRounds: 3 }`. Replace the two
   `set-at-approval` values of `frameDefaults`: `dispatches: 12` (three starts of one judge and up to three research consults) and
   `rigorFloor: low`. Nobody approves this frame, so the guide must state it. `mutatingDispatches` stays 0.
2. In `records_of_item`, a `case` runner that states `maxRounds` yields
   `needs: { kind: "capability", ref: <runner ref>, maxRounds }`. A `case` runner without it keeps the present hold. Use the
   code that already builds `needs` for a role; do not copy it.
3. Update the doc comments that say no door opens a case for an item.
4. Extend the named projection test: `item:init` yields the need; a catalog copy whose runner has no `maxRounds` holds.
   Update the runner expectation in `definition.rs`.
5. Update the Seam paragraph and the table of section 10.2, and add one decision-history entry.
6. Regenerate `compiled.json` with the project's `verify.regenerate.run`; never edit it by hand.

## Verify

`cargo test -p fgos-workflow --test all projection` and `cargo test -p fgos-workflow --test all definition` pass, then
`fgos coding test run --base <the commit before this phase>` shows no new red.

## Rollback

`git revert` of the phase commit.
