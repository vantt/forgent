# Phase 7: Every entry asks the router

Capability: `code:implement`. Decisions: D12, D14, D16. Criteria: 4 (keeper), 5.

## Before starting
`261226-1826-allocator-ledger-and-board` must be on main: `git merge-base --is-ancestor allocator-ledger-and-board/plan main`. If it is not, park this phase
with `--lifts 261226-1826-allocator-ledger-and-board` and go on with the others. When it is, merge main into the plan branch and read the
present start path first: line references in this plan predate it.

## Inputs
- `seam_items`, `seam_item`, `keeper_form`, `discovery_form` (`apps/fgos/src/wiring/supervision.rs`), `allocator/phases.rs`, `workflow_of`
  (`head_session/start.rs`), `standing_order_source.rs`, the fast-lane door.

## Files
As the phase table.

## Steps
1. Write the table of today's behaviour first, as tests that pass before any change: each entry (keeper, direct start of each persona, fast
   lane, standing order) against each artifact state.
2. `seam_item` hands the item's intent to the router. The allocator's reader does the same, so the board and the keeper name one phase.
3. `workflow_of` stops reading the route table itself. It asks the router for the route, among those the row lists, whose runner is the
   persona being started. It names a workflow only when the item's own state or the
   owner's recorded intent leads there. Otherwise the start goes on and names none, as today; a planner on a row without intent stays so.
4. The fast lane keeps its row (`fast`) and the standing order what main then gives it; where one of them still picks a workflow or a role
   by itself, it asks the router. If main's standing order starts nothing by itself, its
   items reach the router through the pull, and a test shows it.
5. Records carry the router's reason, and `fgos workflow records` prints it. `Record` in `packages/supervision/rust/src/keeper.rs` gets the field in the
   same commit: it refuses unknown ones.
6. `missing_input` and the intent are filled wherever `ItemFacts` is built, the allocator's reader included.
7. Spec: the preparation pull and the entries.

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos --test all head_session`, then
`fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Pass: the tests of step 1 are green and unchanged; an item with the owner's
`discuss` and a ceiling at `plan` makes the keeper start a shaper and no discovery; `git grep -n route_for -- apps` finds no caller.

## Rollback
Revert the phase; the router without callers for intent answers as before.
