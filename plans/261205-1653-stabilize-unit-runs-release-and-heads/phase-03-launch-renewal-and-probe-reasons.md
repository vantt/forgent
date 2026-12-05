# Phase 3: A launch waits for a login renewal only when it must; probe legs say why

Capability: `code:implement`. Rows: `p-i2nsdjgwuz`, `p-d3vxsgz6to`. Depends on phase 2 (`tests/accounts.rs`).

## Facts

- p-i2nsdjgwuz: `renew_leased_login` in `packages/execution/engine/src/assignment_runner/lease.rs` (about :366)
  renews before every launch that needs it and holds the account lock meanwhile, so a launch can wait about 90 s and
  other seats on the account wait behind it. The Node function the row names is gone.
- p-d3vxsgz6to: `direct_row` in `packages/execution/engine/src/accounts/account_probe.rs` (about :473) writes
  `"reason": result.get("reason")...unwrap_or(Null)`, so a failing direct leg can report no reason. The harness legs
  already fall back (`1125ee50a7`, report
  `plans/261204-0915-tier-9-surface/reports/lead-261204-1418-phase-07-probe-remainder.md`).

## Files

`assignment_runner/lease.rs`, `accounts/account_probe.rs`, `packages/execution/engine/tests/assignment_runner.rs`,
`tests/credentials.rs`, `tests/accounts.rs`.

## Steps

1. A launch waits for renewal only when the current token's expiry falls inside the launch window (one named constant
   beside the renewal code); otherwise it launches with the current token and renews in the background without
   holding the account lock for the launch. Tests: a token valid past the window launches at once; one near expiry
   waits.
2. `direct_row` gives a non-`ok` leg a reason by the harness legs' rule: `providerSignal`, then the exit code, then
   `no-failure-reported`. Test in `tests/accounts.rs`.

## Verify

`cargo test -p fgos-execution-engine --test credentials --test accounts --test assignment_runner` passes.

## Rollback

Revert the phase commit.
