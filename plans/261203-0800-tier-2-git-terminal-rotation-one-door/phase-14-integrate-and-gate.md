# Phase 14: Integrate, gate, close the rows

Parked: cargo test --workspace is red on main at apps/fgos/tests/cli_tests.rs:3208 (fault-record throttle from tier-3 commit 290f267ae3); rows are set on branch tier-2-git-terminal-rotation-one-door/p14 (57e260ff70), closing report written; lifts: 261203-0930-tier-3-event-store-observe-session-host-protocol

Capability: `code:test`. Wave 5, after phases 1-13.

## Inputs

- The phase branches and their reports; `plan.md` criteria 1-15; the 31 source rows under `plans/backlog/`.

## Files it may write

`plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/**` and the row files in this phase's footprint
(status and closing commit; for `p-d2dc4f2e` also the area and a note).

## Steps

1. Merge the phase branches into one integration worktree in wave order.
2. The lead runs `fgos release check --worktree <integration worktree>`, the plan's host step.
3. Walk criteria 1-15 and record the command run and its result for each. Criterion 12 is proven only on CI after push;
   a red run is named debt with its log link.
4. Set each source row to `done` with its commit, or leave it open with a named reason. For `p-d2dc4f2e`, mark the
   tier-2 part done (`packages/terminal-control/rust/src/core.rs:641,697-725`, tests `core_failures.rs:569-675`) and
   set its area to `execution-core` for the rest.
5. Write the closing report:
   - what each row became;
   - the cause of the 12-01 bare checkout (phase 6) and the containment cause (phase 10);
   - the items handed on: p-lkbkcthzmi (the owner's threshold), p-kkkgpg6dzc (plan 2 of `ds-wham5txfkv`), the
     `q-o3phawkaug` split row if it was opened, and the step-0 cleanup entries for plans `261018-0914` and
     `261106-1216`;
   - the tier checked against the discussion's §6 "stable and done" list.

## Verify

`fgos release check --worktree <integration worktree>` is green (`npm test`, `cargo test --workspace`). Pass condition:
criterion 15.

## Rollback

Revert the integration merges in reverse wave order; the row status edits revert with them.
