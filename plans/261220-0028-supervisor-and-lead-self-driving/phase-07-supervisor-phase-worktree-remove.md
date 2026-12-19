# Phase 07: The supervisor frees merged phase worktrees

Parked: the `<slug>/plan` value match comes from plan 261220-0011 phase 07; lifts: 261220-0011-head-grants-and-confinement-gaps

Row: p-xj5x3zyncm. Capability: `code:implement`.

## Inputs

- `packages/session-host/contracts/head-permissions.v1.json`: supervisor row
  `{ "prefix": "worktree remove --delivered-to", "args": { "--delivered-to": ["main"] } }`; the secretary inherits it.
- `packages/session-host/rust/src/forwarder.rs` `value_allowed` (exact or trailing-`*` prefix). Plan
  `261220-0011-head-grants-and-confinement-gaps` phase 07 adds the match a `*/plan` value needs (parked on
  q-u4vrdmzgfv). Answer A here runs only after that matcher is on main.
- `packages/git/rust/src/worktree.rs`: the verb proves delivery to any branch (ancestry or tree content; reachable from a
  non-`refs/fgos/` ref).
- Tests `packages/session-host/rust/tests/permissions.rs` (`an_argv_no_row_matches_is_ask`) and `forwarder.rs`
  (`a_worktree_is_removed_only_once_delivered_to_main`, which asserts a non-main ref is refused).
- The owner's answer to q-dx3msof2gg: A (allow `main` and any `<slug>/plan` branch), 2026-12-20.

## Footprint

`packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/tests/permissions.rs`,
`packages/session-host/rust/tests/forwarder.rs`.

## Steps

1. Set the supervisor's `--delivered-to` values to `main` and the plan-branch form the matcher of plan
   261220-0011 accepts; update `forwarder.rs` so a `<slug>/plan` value is allowed and `feature` and `HEAD~1` are still
   refused; add the supervisor case to `permissions.rs`.

## Verify

`cargo test -p fgos-session-host --test permissions --test forwarder` pass;
`fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403` green.

## Rollback

Revert the phase commit; the table is compiled in, so the grant leaves with the next release.
