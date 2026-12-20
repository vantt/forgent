# Phase 01: Item facts and their set flags

Capability: `code:implement`. Criterion 6. Decisions: VO-D9 (facts written once with evidence, corrected through
`backlog set`, never a hand-filled field at add), VO-D12 (the writer is the decide component later; this phase only
gives the facts a home and the correction door), VO-D13 (Done-when facet, written with the goal).

## Inputs

- `plans/discussions/ds-sknrxghtdg-next-work-value-order/DISCUSSION.md` §3 points 6, 10, 22, 23; §4 VO-D9, VO-D12, VO-D13.
- `plan.md` of this plan: "Pinned assumptions" (the value sets) and the threshold note.
- The item model: `packages/work-item/rust/src/model/{event.rs,item.rs,view.rs,refusal.rs,stage.rs}`; how `goal` was
  added to `GoalListSet` and folded (plan `261220-1727-goal-chain-themes-and-goals`, phase 02, on main).
- The `backlog set` flag wiring set: `git show --stat abf4c8e76e` (routes, manifest, `portfolio.rs` parse,
  `backlog_host.rs`, `backlog_door.rs`, `apps/fgos/tests/backlog_door.rs`); the schema drift check
  `apps/fgos/tests/backlog_door_schema.rs`.
- `docs/platform/work-state/spec.md` (item fields table, decision history).

## Footprint

`packages/work-item/rust/src/model/**`, `packages/work-item/rust/tests/model/**`, `packages/work-item/contracts/**`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`,
`apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/portfolio.rs`,
`apps/fgos/tests/backlog_door.rs`, `docs/platform/work-state/spec.md`, `changelog.d/261220-2126-value-facts-on-rows.md`.

## Steps

1. Add to the item an optional `value` record: `mission`, `tier`, `effort`, `risk`, each `{ value, evidence, source }`
   (`source` is the writer kind: `decide` or `set`), and `doneWhenFacet: Option<String>`. Carry them on one existing or
   one new set event with `#[serde(default)]`, so every event already in the store still folds.
2. Validate in the work-item crate (pure, beside `check_ceiling`): each value is in its set from the plan's pinned
   assumptions; an unknown value is refused `value-fact-unknown:<field>`; a fact without `--evidence` is refused
   `value-fact-evidence-required`; `doneWhenFacet` on an item with no `goal` is refused `facet-needs-goal`; none of
   them is accepted on a `workType: goal` item (`value-fact-on-goal`). Register the codes in
   `packages/work-item/contracts/work-item-refusals.v1.json`.
3. Wire `fgos backlog set <id> --mission|--tier|--effort|--risk <v> --evidence <text> [--fact-source decide]` and
   `--done-when-facet <label>` (empty clears) through the abf4c8e76e file set; the door stamps `source: set` unless the
   caller names `decide`. No flag on `backlog add` (VO-D9).
4. `fgos backlog show <id>` prints the facts with evidence and source.
5. Tests: fold and refusal cases in `packages/work-item/rust/tests/model/` (one per refusal code, one correction that
   replaces an earlier fact, one replay of an old event without the fields); one wiring proof in
   `apps/fgos/tests/backlog_door.rs` (set, show, correct).
6. Spec: add the fields to the work-state item table and one entry in its "Lịch sử quyết định" citing VO-D9, VO-D12,
   VO-D13; changelog fragment `changelog.d/261220-2126-value-facts-on-rows.md` (`- Added:`).

## Verify

`cargo test -p fgos-work-item model::`, `cargo test -p fgos --test backlog_door` and
`cargo test -p fgos --test all backlog_door_schema` (the schema test is a module of the aggregate target), then
`fgos coding test run --base <branch point>`. Pass: all green, the schema drift test lists the new flags.

## Rollback

Revert the phase commit on the plan branch. Facts written meanwhile are inert events with defaulted fields.
