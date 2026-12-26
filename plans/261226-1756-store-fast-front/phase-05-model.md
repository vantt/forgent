# Phase 5: Model of sync, clone-id closing and floors

Capability: `code:implement`. Decisions: §6.3, §6.6, `{#task-floor}`; findings F1-F3, G1-G6, N1-N5.

## Inputs
- Discussion §3 `{#red-team}` (all four rounds), §3 `{#catch-up}`, §6.3, §6.4, §6.6. The fixes for G1-G6 were never read again
  by a reviewer: treat them as claims to break.
- The ports of phase 3; the pure decision style of `packages/message-bus/rust/service/src/decide.rs`.

## Files
`packages/store/rust/model/**`, `packages/store/rust/core/src/sync/**`, `packages/store/rust/core/src/floor.rs`.

## Steps
1. Write the rules as pure functions in `core`: which numbers and hashes to send, what to ask for, what to accept, set aside
   or give back; closing a clone id (where two copies part, the highest number known, the hashes withdrawn); re-written
   events that count once by their first hash; placing, lowering and merging floors; the step counter that orders "latest"
   and its tie rule, kept apart from `ts`.
2. Confirm that Stateright 0.31 can lose, repeat and reorder messages. If it cannot, model the network as explicit state and
   say so in the report.
3. Model three clones that call those functions: append, send, lose, repeat, reorder, cut and restore a link, stop, disk
   restored from an older copy (once and twice), and each clone placing its floor at a different point.
4. Check in every reachable state: no acknowledged event that some disk still holds is lost; clones with the same events
   have the same state; a floor never changes the state; a finished entry never reopens; every deferral names what is
   missing; without new writes all linked clones converge.
5. Add one named scenario for each of N1-N5, F1-F3 and G1-G6. For each, break the rule that fixes it and see the model go red.
6. Bound the run so the suite ends in about a minute, state the bound, and run one larger bound once for the report.

## Verify
`cargo test --release -p fgos-store-model`. Pass: all properties hold, and `reports/model.md` lists the bounds, the states
visited and, per finding, the scenario that goes red without its fix. A property that cannot be made to hold with the
discussion's rules stops phases 14 to 16 and goes back to the discussion through the gap procedure.

## Rollback
Delete the crate's content; nothing depends on it at run time.
