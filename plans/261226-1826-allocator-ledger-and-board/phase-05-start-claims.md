# Phase 5: Discovery and shaping claim on origin

Capability: `code:implement`. Decisions: D3, D5, D7. Criteria 1, 2, 3, 5, 6.

## Inputs
- `claim_planner` (`apps/fgos/src/wiring/supervision.rs`), `claim_planner_on_record` (`portfolio.rs`), `place_head` and
  `origin_hold` (`head_session/start.rs`), `conduct` (`item_discovery.rs`), `ends_claim` (`backlog_door.rs`).
- How a start is given back without costing a round today: the `lane-pool-full` path of `packages/supervision/rust/src/keeper.rs`.

## Files
`apps/fgos/src/main.rs`, `apps/fgos/Cargo.toml`, `apps/fgos/src/wiring/{mod,head_claim,item_discovery,backlog_door,backlog_host,supervision}.rs`,
`apps/fgos/src/wiring/head_session/**`, `packages/supervision/rust/src/{portfolio,keeper,wake,watcher}.rs` and `tests/{keeper,wake,watcher,portfolio}.rs`,
`packages/session-host/contracts/head-session-refusals.v1.json`,
`apps/fgos/tests/{allocator_two_machines,supervision_verbs,head_session}.rs`.

## Steps
1. Move `claim_planner` into `head_claim.rs` and let its table of inputs carry the shaper too: an open discussion. The rotation
   successor of a shaper answers `ours`.
2. Claim before `ensure_worktree` for a shaper. Release its claim when the discussion goes `settled` or `paused`, also when
   another machine writes that status: the holder's machine releases it on its next keeper run. Keep it while an owner question
   is open. Only a shaper's claim ends so: a planner's claim on the same address stays. `may_end_claim` (`backlog_host.rs`) must open
   the refs for these statuses, or the release does nothing.
3. A planner's claim ends when its plan leaves its hands (`ready`, or the plan ended). Release once the claims already standing
   whose plan is `ready`, `running`, `done` or `withdrawn` (58 of 77 on 2026-12-26).
4. For discovery the keeper takes the claim before it records the start, in the same call, so a refusal is known at once: it is
   recorded as a hold, uses no round and no discovery place. The child it starts finds the claim held by this machine and role and
   adopts it. A start by hand claims inside `conduct`, after the local lock, before a case or worker exists.
5. After the claim is won, read the discussions at origin's trunk tip through the Git door, not the checkout: an open, paused or
   settled one naming the row ends the start and releases the claim.
6. Release on every end of `conduct`, a failed one included, after the discussion landed.
7. Nothing sweeps a machine's own claims today, so clean up after a dead process: a start that holds the item's local lock and finds a
   claim of its own machine adopts it, also when origin has it and the record does not; each keeper run releases its
   own discovery claims whose start lock is free and whose case does not run; the sweep also lists the claim refs at origin.
8. One function answers the pin in force of an address: its own, else that of the row it names or its source names. The claim door,
   take-over and the sweep use it, so an inherited pin is refused and raised like a direct one.
9. Let the sweep take over a stale discovery claim (the phase starts again from nothing) and a stale shaper claim.
10. Write `allocator_two_machines.rs`: two clones, two state roots, one bare origin, a stub worker that records being started. Kill the
   start after the push of the ref, after the record, and after the land.

## Verify
`cargo test -p fgos --test allocator_two_machines`, `cargo test -p fgos --test supervision_verbs`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: in the race no second worker, session or worktree appears;
the second start after the first landed, with the local trunk behind, also starts nothing; the round count is unchanged.

## Rollback
Revert. A discovery claim left on origin is released with `fgos backlog claim discussion:<id> --release --reason "<why>"`.
