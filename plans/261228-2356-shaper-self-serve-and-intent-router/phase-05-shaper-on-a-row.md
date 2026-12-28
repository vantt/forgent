# Phase 5: A shaper opens on a row, makes and splits discussions

Capability: `code:implement`. Decisions: D1 to D6, D8 to D11, D18. Criteria: 1, 3; 8 at land.

## Inputs
- §6.1 and §6.2. `task_of_head`, `resolve_discussion`, `plans_of_planner` (`apps/fgos/src/wiring/head_relay.rs`), `claim_head`,
  `release_ended_claims` (`head_claim.rs`), `SHAPER_INPUT` (`packages/supervision/rust/src/portfolio.rs`), `preparation` (`pull_order.rs`).

## Files
As the phase table.

## Steps
1. `SHAPER_INPUT` becomes a list, like `PLANNER_INPUTS`: the discussion, and a row that needs no `Done when` but needs the owner's `discuss`.
   A start by a caller allowed to write the intent writes it first (phase 2); any other start on a row without it is refused
   `row-needs-owner-intent`. The keeper starts it when the intent is there.
2. A row that a discussion already names: the start binds to that discussion when it is open or paused; a settled one is refused as today.
   Two that fit: `task-ambiguous`.
3. Bound to a row: claim `discussion:<row id>`, worktree `<project>-worktrees/<row id>`, branch `discussion/<row id>`. The opening names the row and
   says the discussion is the head's to make, under `plans/discussions/`. For a discussion the opening names the directory (D10).
4. "Own" for such a head: the discussion directories its branch made that name the row under `source`. Its land needs at least one.
5. After its first land, the row's discussion is on main and `open`. The keeper must not start a second shaper: the start on that
   discussion resolves to the live head that holds the row's claim. When that head is gone, a new shaper may start on the discussion and
   the row's claim is given back. `release_ended_claims` ends the row's claim when its discussion is settled or paused.
6. The approval and `session finish` of a head bound to a row work on the discussion it made; `questions answer` for its own discussion too.
7. Split: nothing new in code beyond phase 3's scope. Prove that a landed child discussion with no recorded status is read as `open`, that a
   child row without a `ceiling` stays still, and that setting it makes the keeper open the child's shaper.
8. `land --branch` of a head with its own worktree runs phase 4's refresh first. A conflict refuses `land-branch-conflicted`, naming the files, and
   leaves the merge open for the shaper.

## Verify
`cargo test -p fgos --test all head_relay` and `head_session`, `cargo test -p fgos-supervision`, `cargo test -p fgos-run-supervisor --test all head_relay`, then
`fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases: criterion 1 end to end on a real repository, asserting that no
question was filed; main holds the full content before and after the land, never part of it; criterion 3 with a keeper pass while the
head lives, before and after its land; a shaper on a named discussion as before; a planner on a row as before.

## Rollback
Revert. A claim on a row left by such a head is released with `fgos backlog claim discussion:<row id> --release --reason <text>`.
