# Phase 5: The quiesce scan reads a process table the test can fill

Parked: criterion 5 needs a test-filled process table in two tests that run the real fgctl binary, which only a production env or flag switch could carry (law L5 forbids it); owner question q-utf5q4rzfn, default A at 2026-12-07 18:00 +07; lifts: q-utf5q4rzfn


Capability: `code:implement`. Rows: `p-k4tf5aerpc`, `p-lkankv25yz` (its activation-gate case).

## Facts

- p-k4tf5aerpc: the holder-lock gc case of `test/rust-host/fgctl-upgrade.test.mjs` (about :724) fails when any process
  on the machine hides its argv, because the git gate's quiesce scan (`packages/distribution/rust/src/git_gate.rs`
  about :104, `packages/holder-lock/rust/src/route.rs` `--workspace-only` about :62/:557) reads the real `/proc`. The
  owner's answer q-hpop5mji6y (A) made the gc clause debt; `b1f2a1e4ee`, `3aaff76bf9`, `d4496534c8` narrowed the refusal
  but kept it. An attempt that loosened `route.rs` was reverted.
- p-lkankv25yz: `apps/fgctl/tests/git_wal_activation_gate.rs` (about :347-349) runs its own `quiesce-scan`, then the
  gate scans again; a hidden process that exits in between makes the gate pass while the test expects a refusal.

## Files

`packages/distribution/rust/src/git_gate.rs`, `packages/holder-lock/rust/src/route.rs`,
`packages/holder-lock/contracts/internal-route.quiesce-scan.v1.json`, `test/rust-host/fgctl-upgrade.test.mjs`,
`apps/fgctl/tests/git_wal_activation_gate.rs`.

## Steps

1. The scan reads processes through a port; production fills it from `/proc` exactly as today. The internal route takes
   an optional process-table file the caller names (recorded in the contract); nothing else changes, and a missing or
   unreadable table fails closed as `/proc` does.
2. The gc test and the activation-gate test hand their own table; the activation test asserts against the processes the
   gate reports, not a separate earlier scan.
3. The existing fail-closed refusal test stays the owning proof and is not changed.

## Verify

`cargo test -p fgos-holder-lock -p fgos-distribution -p fgctl` and `node --test test/rust-host/fgctl-upgrade.test.mjs`
pass, also with a hidden-argv process alive on the machine.

## Rollback

Revert the phase commit.
