# Phase 3: Unit and phase worktrees build into the one land target

Capability: `code:implement`. Wave 1. Row: `p-np7smclwwk` (owner-approved direction, ds-e6j4mqobei option C and
ds-sk6z2kthec D5; fix site T5, execution checkout).

## Inputs

- `plan.md` Outcome 3, criteria 3 and 4.
- `fgos_git::LAND_CARGO_TARGET` (`packages/git/rust/src/lib.rs`); where the land door and the release gate set
  `CARGO_TARGET_DIR` from it (`packages/supervision/rust/src/land.rs` near 1282,
  `packages/run-supervisor/rust/src/head_request.rs` near 2220; read only).
- `packages/execution/checkout/src/create.rs` (worktree provisioning; sets no target today);
  `packages/execution/checkout/tests/checkout.rs`.

## Files it may write

`packages/execution/checkout/src/create.rs`, `packages/execution/checkout/tests/checkout.rs`, its report.

## Steps

1. When the checkout door creates a unit or phase worktree, point its cargo builds at the land target, resolved from the
   same constant and the main checkout the land door uses, with no second path. Choose the carrier that needs no edit
   outside this footprint and leaves the worktree clean (for example a git-excluded worktree-local cargo config, or the
   environment the door already hands to the unit); say which in the report.
2. Test: two worktrees made through the door resolve the same target directory, equal to the land door's.

## Verify

`cargo test -p fgos-checkout`. Pass condition: criterion 3.

## Rollback

Revert the phase's merge commit; worktrees made after the revert build their own target again.
