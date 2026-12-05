# Phase 10: A release run outlives its head's wake and a red check names its tests

Capability: `code:implement`. Rows: `p-sh2geqn5zz`, `p-zqhl44dv3e`, `p-yzt2tjdtfi`. Depends on phase 9.

## Facts

- p-sh2geqn5zz: `release_run` (`packages/run-supervisor/rust/src/head_request.rs`, about :3398) runs in the head's own
  run supervisor, so `fgos supervisor done` ending the wake ends the run `runner-gone` (four times on 2026-12-05).
- p-zqhl44dv3e: a red check reports "npm test exit 1" with no test names and no log path (`CheckResult`,
  `CheckReport::to_value` in `packages/session-host/rust/src/release.rs`). Plan `261205-0611` phase 8 gives leads a
  read of a ticket's log tail; test names are not covered.
- p-yzt2tjdtfi: running the checks regenerates `packages/git/contracts/mutation-census.v1.json` inside the check
  checkout (`scripts/build-rust-distribution.mjs`, about :509), so `remove_check_checkout` refuses the dirty checkout
  and it stays.

## Files

`head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`, `packages/session-host/rust/src/release.rs`,
`packages/session-host/rust/tests/release.rs`, `apps/fgos/src/wiring/supervision.rs`.

## Steps

1. `fgos supervisor done` refuses, naming the ticket, while the calling head's own release ticket is `running`.
2. Each red check in the result carries its log path and the failing test names parsed from `not ok` and `... FAILED`
   lines (capped list).
3. Before removing a check checkout, restore the files `land.regenerate` declares (read from config) to their
   checked-out bytes, then remove; a checkout dirty elsewhere is still kept and named. The Node script is not changed.

## Verify

`cargo test -p fgos-run-supervisor --test head_request`, `cargo test -p fgos-session-host` and
`cargo test -p fgos supervision` pass.

## Rollback

Revert the phase commit.
