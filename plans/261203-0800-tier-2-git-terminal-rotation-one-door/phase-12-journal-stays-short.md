# Phase 12: The journal stays short

Capability: `code:implement`. Wave 3, after phases 1 and 9 (`incidents.rs`), 4 (`worktree.rs`) and 10 (`wal.rs`,
`refs.rs`). Rows: `p-yx3a7mmhz6`, `p-djrgdijd2c`, `p-psi2tkvfxm`.

## Inputs

- `plan.md` Outcome 12, criterion 13; the three rows (Done when). The 30-day period is the owner's decision recorded
  in p-yx3a7mmhz6's Notes (2026-11-26).
- `packages/git/rust/src/wal.rs`: `WAL_SCAN_BOUND` (17), the 100k warning (20), the `compacted` ledger directory
  (1987-2006), `compact` (about 3192). `compact` is called from `land.rs:2708`, `publication.rs` and
  `scoped_commit.rs`, never for Worktree or Refs chains.
- `packages/git/rust/src/incidents.rs:56-69` `JournalFacts` (counts and the oldest chain only).
- `apps/fgos/src/wiring/doctor/git.rs:434-442`, which says only "at capacity" and "Worktree and Refs chains are not
  compacted yet".
- The `git` verb's wiring, copied from `5c65b4c41a` (status and recover) and `70138a9733` (a flag on recover):
  `apps/fgos/src/wiring/git_incidents.rs`, `apps/fgos/src/routing.rs`, `apps/fgos/src/cli_projector.rs`,
  `packages/host-runtime/rust/src/catalog.rs`, `packages/host-runtime/contracts/command-route-annotations.json`,
  `test/rust-host/parity-cases/git.cases.mjs`, `test/cli/subcommand-flag-drift.test.mjs`. The land regenerates
  `command-routes.json`.

## Files it may write

`packages/git/rust/src/wal.rs`, `packages/git/rust/src/worktree.rs`, `packages/git/rust/src/refs.rs`,
`packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/worktree.rs`, `packages/git/rust/tests/incidents.rs`,
`packages/git/rust/tests/recovery_matrix.rs`, `apps/fgos/src/wiring/git_incidents.rs`,
`apps/fgos/src/wiring/doctor/git.rs`, `apps/fgos/src/routing.rs`, `apps/fgos/src/cli_projector.rs`,
`packages/host-runtime/rust/src/catalog.rs`, `packages/host-runtime/contracts/command-route-annotations.json`,
`test/rust-host/parity-cases/git.cases.mjs`, `test/cli/subcommand-flag-drift.test.mjs`,
`changelog.d/261203-0800-git-compact.md`, `packages/component-authority/model/doors/compose-git-status-and-recovery.yaml`,
and its report. Widen through `fgos supervisor widen` for any further file a drift check names.

## Steps

1. Add one housekeeping door in the Git crate, over `wal.rs` `compact`, that drains finished Worktree and Refs
   chains. Prune, same-id replay and recovery keep their proofs. Prove that a 1 000-chain backlog drains with no change
   to worktree-add latency.
2. In the same door, move ledger entries older than 30 days into an archive directory outside the scanned path. Record
   the move, keep every entry readable, and allow the move to be reversed. One lowest-layer test proves the move keeps
   every entry readable and changes nothing a scan reports for retained chains.
3. Serve it as `fgos git compact`, a subcommand of the existing `git` verb wired like `recover`, not a new verb.
4. Make doctor show the ledger size and the days left before the bound, not only "at capacity", and drop the "not
   compacted yet" line.
5. Make `fgos git status` list each retained chain with its journal cause (`JournalFacts` widened).
6. Write the changelog fragment and update the door row.

## Verify

`cargo test -p fgos-git -p fgos`; `node --test test/rust-host/ test/cli/subcommand-flag-drift.test.mjs`. Pass
condition: criterion 13.

## Rollback

On any machine that ran `fgos git compact`, run the archive's reverse move first (the report names the command), then
revert the phase's merge commit.
