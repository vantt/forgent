# Phase 3: confined runs, host interrupt and mailbox routes under load

Parked: the 20x confined/mailbox/interrupt load loops need an unconfined seat (owner answer q-5gejrw2neo A); lifts: q-7ecqswecdn (an unconfined lead:SUPERVISOR seat on fg-server2).

Rows: p-vqwpkam4be, p-wwegrs5c6e, p-llul5d2tzw (cargo interrupt test, mailbox_* `ssh-keygen-missing`),
p-lkankv25yz (`questions_head.rs` lock-busy case).

## Inputs

- `test/scripts/mailbox-live-confined.test.mjs:281-295` ("ending a confined run leaves no process, whether it
  ignores SIGTERM or forked a setsid child"; failed with `run-trap: expected [] got [<pid>]` in supervisor
  c-3840904 and lead 1853 c-1180) and the two-head pair case (p-wwegrs5c6e).
- `packages/execution/engine/src/confinement/**` (end of a confined run).
- `apps/fgos/tests/cli_tests.rs:3746` (`an_interrupt_of_the_host_ends_the_bridge_child_and_everything_it_started`).
- `apps/fgos/tests/mailbox_routes.rs` (spy `node` on PATH at lines 220-277) and
  `packages/identity/rust/src/signing.rs:120-136` (`ssh-keygen-missing` is a spawn NotFound).
- `apps/fgos/tests/questions_head.rs:960-990` (lock-busy case; EventStoreLockTimeout in tier-2 runs 3 and 4,
  `plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md`).

## Footprint

`test/scripts/mailbox-live-confined.test.mjs`, `apps/fgos/tests/mailbox_routes.rs`, `apps/fgos/tests/cli_tests.rs`,
`packages/execution/engine/src/confinement/**`. `apps/fgos/tests/questions_head.rs` is not in the footprint: if
its fix is a test change, add it through `needsWrites` and phase 10 (no other phase writes it).

## Steps

1. For each named case, reproduce under load (`--test-concurrency=6` or `cargo test -- --test-threads=16` beside a
   parallel build) and capture the failing state (process table of the run's pid namespace, the PATH the spawn
   saw, the lock holder). Write cause per case in `reports/phase-03-load-causes.md`.
2. `run-trap` left a pid: decide whether `endConfinedRun` returns before the pid namespace's init has reaped
   (a test probe race) or a process truly survives (a product leak). Fix in the confinement end path when real,
   in the probe when not.
3. `ssh-keygen-missing` under load while `/usr/bin/ssh-keygen` exists: check whether the test's PATH (spy dir +
   inherited PATH) loses `/usr/bin` or the spy dir is removed by a concurrent test's cleanup; fix the fixture so
   its PATH is its own and complete.
4. Interrupt test: check the 30 s waits and the 200/300 ms sleeps against what the host does on SIGINT; replace a
   sleep that stands in for an event with a wait on that event.
5. Run each case 20 times under load; record counts. No timeout is raised without a measured reason in the report.

## Verify

`node scripts/run-tests.mjs test/scripts/mailbox-live-confined.test.mjs`, `cargo test -p fgos --test cli_tests an_interrupt`,
`cargo test -p fgos --test mailbox_routes` exit 0; the report shows 20/20 under load for each named case.

## Rollback

Revert the phase's commits.
