# Phase 5: Discovery and shaping claim on origin

Capability: `code:implement`. Decisions: D3, D5, D7. Criteria 1, 2, 3, 5, 6.

## Inputs
- `claim_planner` (`apps/fgos/src/wiring/supervision.rs`), `claim_planner_on_record` (`portfolio.rs`), `place_head` and
  `origin_hold` (`head_session/start.rs`), `conduct` (`item_discovery.rs`), `ends_claim` (`backlog_door.rs`).
- How a start is given back without costing a round today: the `lane-pool-full` path of `packages/supervision/rust/src/keeper.rs`.

## Files
`apps/fgos/src/main.rs`, `apps/fgos/Cargo.toml`, `apps/fgos/src/wiring/{mod,head_claim,item_discovery,backlog_door,supervision}.rs`,
`apps/fgos/src/wiring/head_session/**`, `packages/supervision/rust/src/portfolio.rs`,
`packages/session-host/contracts/head-session-refusals.v1.json`,
`apps/fgos/tests/{allocator_two_machines,supervision_verbs,head_session}.rs`.

## Steps
1. Move `claim_planner` into `head_claim.rs` and let its table of inputs carry the shaper too: an open discussion. The rotation
   successor of a shaper answers `ours`.
2. Claim before `ensure_worktree` for a shaper. Release when the discussion goes `settled` or `paused`; keep it while an owner
   question is open.
3. In `conduct`, after the local lock: claim `discussion:<row id>` on origin. A holder elsewhere is refused by name, before a
   case or worker exists.
4. After the claim is won, read the discussions at origin's trunk tip through the Git door, not the checkout: an open, paused or
   settled one naming the row ends the start and releases the claim.
5. Release on every end of `conduct`, a failed one included, after the discussion landed. A release that fails is left for the sweep.
6. A start refused by a claim or an unreachable origin is given back in the keeper's history, so it uses no round.
7. Let the sweep take over a stale discovery claim (the phase starts again from nothing) and a stale shaper claim; a pinned one is raised.
8. Write `allocator_two_machines.rs`: two clones, two state roots, one bare origin, a stub worker that records being started.

## Verify
`cargo test -p fgos --test allocator_two_machines`, `cargo test -p fgos --test supervision_verbs`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: in the race no second worker, session or worktree appears;
the second start after the first landed, with the local trunk behind, also starts nothing; the round count is unchanged.

## Rollback
Revert. A discovery claim left on origin is released with `fgos backlog claim discussion:<id> --release --reason "<why>"`.
