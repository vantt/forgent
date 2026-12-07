# Phase 12: Orphan and ENOSPC-lost tickets settle

Row: p-3rqqbow2zp part 1. Discussion §3 row 21. Capability: `code:implement`.

## Inputs
- `packages/run-supervisor/rust/src/head_request.rs` :2929 (`settle_dead_runner`), :3143 (`settle_dead_tickets`),
  :3788; `afdae23439` (a dead runner's ticket settles on read).
- Incident: release-check ticket c-3966-1796621538824 stayed `running` after ENOSPC (row notes, coordination-help
  2e11bcada5e457c0).
- `packages/run-supervisor/rust/tests/head_request.rs`.

## Footprint
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`changelog.d/261207-1719-umbrella-orphan-tickets.md`.

## Steps
1. A ticket whose runner is alive-unknown but whose unit is gone settles to a terminal state on read, with a reason.
2. A ticket whose final write was lost (ENOSPC) settles on the next read from the runner's exit evidence instead of
   staying `running`.
3. One owning proof each, extending the existing dead-runner tests.
4. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-run-supervisor --test head_request settle` green.

## Rollback
`git revert` the phase commit.
