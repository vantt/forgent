# Phase 5: A shaper opens on a row

Capability: `code:implement`. Decisions: D8 to D11, D14. Criterion: 3, the opening half.

## Inputs
- §6.2. `task_of_head`, `resolve_discussion` (`apps/fgos/src/wiring/head_relay.rs`), `claim_head`, `release_ended_claims` (`head_claim.rs`),
  `place_head` (`head_session/start.rs`, also called by `rotate.rs`), `SHAPER_INPUT` (`packages/supervision/rust/src/portfolio.rs`).

## Files
As the phase table.

## Steps
1. `SHAPER_INPUT` becomes a list, like `PLANNER_INPUTS`: the discussion, and a row, which needs no `Done when`. Whoever may start a session may
   open a shaper on a row, with no further condition. When that caller may write the owner's intent (phase 2), the start records
   `discuss` first; any other start records nothing.
2. Bound to a row: claim `discussion:<row id>` (what a discovery claims too), worktree `<project>-worktrees/<row id>`, branch
   `discussion/<row id>`. The opening names the row and says the discussion is the head's to make under `plans/discussions/`. For a
   discussion the opening names the directory (D10).
3. **The binding lasts as long as the claim.** A rotation, wake or restart of the role that holds the row's claim keeps the row's worktree
   and branch, also after its discussion is on main. The task is resolved again on each of these, so the claim is asked before the
   discussions are.
4. A row no head holds, which a discussion already names: bind to that discussion when it is open or paused; a settled one is refused as
   today. Two that fit: `task-ambiguous`.
5. `release_ended_claims` ends the row's claim when the discussion this role claimed is settled or paused, and not before.

## Verify
`cargo test -p fgos --test all head_session`, `cargo test -p fgos --test all head_relay`, `cargo test -p fgos-supervision`, then
`fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases: a start on a row by the secretary and by the supervisor; a discovery of
the row refused while the head lives, also from a second clone; rotation and wake with one saved, unlanded round keep worktree, branch
and text; a shaper on a discussion and a planner on a row as before.

## Rollback
Revert. A claim left on a row is released with `fgos backlog claim discussion:<row id> --release --reason <text>`.
