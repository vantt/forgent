# Phase 3: The two laws are read from the workflow

Capability: `code:implement`. Decisions: D12, D13. Criteria: 2, 6, 7.

## Inputs
- Phases 1 and 2. `needs_owner` and `check_ready` (`apps/fgos/src/wiring/backlog_host.rs`), `refuse_owner_bound` (`item_discovery.rs`), `land`
  (`packages/run-supervisor/rust/src/head_relay.rs`), `discussion_of_caller` (`apps/fgos/src/wiring/head_relay.rs`).

## Files
As the phase table. One new file, `wiring/workflow_laws.rs`: loads the catalog, checks the unit, calls the pure functions of phase 1.
The test crates `backlog_add`, `backlog_checkpoint`, `backlog_door`, `session_write_publish` include wiring files by path: add the new module there.

## Steps
1. `needs_owner(caller)` asks `workflow_laws`. All domains of the catalog count, so a discussion of a domain without a shape workflow is
   still guarded. The strict answer (the owner is needed) for every head whose persona did not resolve, and for every head when the
   catalog cannot be read or the unit is not verified, the secretary and supervisor included: no persona is exempt by name. A caller that is
   no head, the keeper among them, passes as today. The answers of owner questions a loosening names are read here and handed in.
   `refuse_owner_bound` uses the same function.
2. The pull of a strict answer on doubt must not stop the keeper: it is not a head. Prove it.
3. `RelayPorts::land_scope(branch)` replaces `discussion_of_caller` and the `lead`/`shaper` comparisons in `land`. A head may land a branch
   when its permission row declares a worktree; a planner's does not, so it is still refused. Bound to a plan: the plan's footprint, as
   today. Bound to a discussion: its own directory, plus `new:` entries.
   What "own" means for a head on a row comes in phase 6.
4. For `new:<directory>`: take the paths the branch changes against its merge base with the target. A directory directly under it counts as
   new when neither the merge base nor the target's present tip has any path in it. Every other directory is refused
   `land-branch-not-own`, naming it. Pass exactly the resolved directories to the land as its footprint.
5. An entry outside the persona's `writes` refuses the land `land-scope-over-ceiling`, also when the branch does not use it. An unverified unit
   gives `own` only.
6. Read both laws from the main checkout, never from the branch being landed.

## Verify
`cargo test -p fgos-run-supervisor --test all head_relay`, `cargo test -p fgos --test backlog_door`,
`cargo test -p fgos --test all head_relay`, then
`fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases: planner and shaper refused `end-state-not-approved`, for a normal,
a hand-edited, a stale, a missing compiled file and an unreadable catalog; keeper settles a clear discovery; changing `acceptedBy` or
`land` in a fixture project changes the answer with the same binary; a branch with two new directories lands; one that also edits an
existing discussion is refused; a directory made on the target after the branch was cut is refused; a lead lands as before.
Review: a red team tries to settle without the owner; `git grep -nE '"(shaper|planner|lead)"'` finds none in the functions of the two laws; nor does it for `secretary`.
A project form with `acceptedBy: reviewer`, or a changed `runner`, and no record: the shaper is still refused.

## Rollback
Revert the phase; the persona lists come back with it.
