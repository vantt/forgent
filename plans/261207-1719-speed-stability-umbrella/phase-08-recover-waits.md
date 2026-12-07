# Phase 8: git recover waits for the slot

Row: p-yiowsownsw (remainder). Discussion §3 rows 8, 19. Capability: `code:implement`.

Precondition: phase 1 of `261207-1357-branch-land-gates-outside-merge-slot` is `done` on main (same
`packages/git/rust/src/land.rs` and `packages/git/rust/tests/land.rs`). Until then this phase is parked
(`Parked: 1357 phase 1 not done; lifts: 261207-1357-branch-land-gates-outside-merge-slot`).

## Inputs
- `packages/git/rust/src/land.rs` :2244-2260 (`recover_land` passes `wait_ms` 0; `recover_land_within` takes a
  ceiling).
- `apps/fgos/src/wiring/git_incidents.rs` (the `fgos git recover` verb), `packages/git/rust/tests/land.rs` :1560.
- The ceiling other slot waiters use since speed phase 17 (`backlog add`, second land), under the 60 s socket limit.

## Footprint
`packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `apps/fgos/src/wiring/git_incidents.rs`,
`changelog.d/261207-1719-umbrella-recover-wait.md`.

## Steps
1. The CLI recover verb passes the same ceiling the other slot waiters use, through `recover_land_within`; the
   node-addon caller keeps its own behaviour unless it is the same door.
2. Owning proof in `tests/land.rs`: a second writer holds the slot, recover waits, the holder releases inside the
   ceiling, recover proceeds; past the ceiling it refuses `merge-slot-busy` as today.
3. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-git --test land recover` green.

## Rollback
`git revert` the phase commit.
