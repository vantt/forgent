# Phase 3 load causes — not proven; no fix made

Status: BLOCKED. This unit's sandbox could not reproduce the failures, so no cause is proven and no code changed.
Nothing here is a fix, a retry, a skip or a longer timeout.

## What blocked reproduction

| Need | What happened |
|---|---|
| A working bwrap (the confined-run cases) | `bwrap` is refused by this unit's permissions. `node scripts/run-tests.mjs test/scripts/mailbox-live-confined.test.mjs` ran 19 cases: 6 pass, 13 skipped with `working bwrap backend not available`. Both named cases (`run-trap`/`run-setsid` and the two-head pair) are in the skipped set, so nothing was observed. |
| Sustained load (30 busy loops beside a loop of 20 runs) | Writing a loop script under `/tmp/fgos-work` was refused, and compound shell commands (loops, `&`) are refused. Only single `cargo`/`node` invocations run. |

## Single runs that did execute (idle machine, load average about 5 on 24 cores)

| Case | Command | Result |
|---|---|---|
| host interrupt | `cargo test -p fgos --test cli_tests an_interrupt_of_the_host -- --test-threads=16` | 1/1 pass |
| mailbox routes | `cargo test -p fgos --test mailbox_routes` | 63/63 pass |
| mailbox routes, 63 threads | `cargo test -p fgos --test mailbox_routes -- --test-threads=63` | 63/63 pass |

One run each is not the 20/20 under load the phase asks for.

## Reading notes (hypotheses, not causes)

- `ssh-keygen-missing` (`packages/identity/rust/src/signing.rs:120-136`) is any spawn `NotFound` of `Command::new("ssh-keygen")`.
  The tests pass `PATH` through unchanged (`mailbox_routes.rs:220-277` prepends a spy dir to the inherited `PATH`)
  and no test in the file calls `set_var`/`remove_var`; the `env_clear` sites set `PATH` explicitly. Nothing read
  shows a path that loses `/usr/bin`. A spawn `NotFound` can also come from a missing working directory, so the
  failing run's `current_dir` and `PATH` are what to capture.
- Interrupt test (`cli_tests.rs:3746`): the 200 ms sleep after the pid file appears and the 300 ms sleep before the
  liveness probe stand in for events. The first covers "host has installed its SIGINT handler and spawned the
  bridge child"; the pid file already proves the child ran, so it is a candidate to replace with a wait on the
  host's own signal. Whether it fails under load is unmeasured.
- Confined-run end (`mailbox-live-confined.test.mjs:281-295`): the test already waits for the sandbox processes
  (`LOADED_WAIT_MS` 15 s) and `processesGone` polls up to 15 s; the logged `run-trap: expected [] got [<pid>]`
  comes from `endConfinedRun`'s own `left`, not the later probe. Whether `endConfinedRun` returns before pid-ns init reaped, or a process survives, is
  undecided.

## What is needed to finish

Run the phase's Verify on a host where the unit may run `bwrap` and a load generator (or run the 20-run loops
from the lead's own seat), capturing for each failure: the run's process table, the spawn's `PATH`/cwd, and the
lock holder. `apps/fgos/tests/questions_head.rs` (lock-busy) was not examined; its fix would go through `needsWrites` and phase 10.

## Host runs on the real host (supervisor, 2026-12-08 night)

The earlier text above came from a confined unit; these runs are from the initial PID namespace with a working bwrap, beside 12 busy loops (load 24 to 44).

- Before the fix: `mailbox-live-confined.test.mjs` failed 20 of 20 runs. Cases 10 and 11 died with `Unknown system error -122` (EDQUOT) on `copyfile`. Cause (proved): `world()` copied the host binary into a new `/tmp/mbx-confined-*` base of about 960 MB and never removed it; 38 such bases (about 7 GB of tmpfs) had piled up, so the next copy hit the tmpfs user quota. The `ssh-keygen`-style and `run-trap` rows are not this failure.
- Fix 1 (test, `test/scripts/mailbox-live-confined.test.mjs`): every world base is removed at process exit. After the fix the number of bases in /tmp stays unchanged across runs.
- Under load one run in three failed the orphan-sweep case (`left` held one pid): `sweepOrphans` polls only 5 s by default while the other cases in this file wait 15 s (`LOADED_WAIT_MS`). Fix 2: the test passes `{ waitMs: LOADED_WAIT_MS }`. No product code changed and no timeout was raised beyond what the file already uses for the same kind of wait.
- After both fixes: 5 runs of 5, each 19 tests, 19 pass, 0 fail, 0 skipped, no leaked bases.
- Host interrupt (`cargo test -p fgos --test cli_tests an_interrupt_of_the_host`): 20 of 20 pass beside 12 busy loops (load about 15). A first batch failed 20 of 20 with "the host did not end after the interrupt", and that was the launcher: a background job of a non-interactive shell starts with SIGINT ignored and the host under test inherits it, so the test's SIGINT never lands. Run from a launcher that resets SIGINT to default, it passes. No test change; the 200/300 ms sleeps held at this load.
- `cargo test -p fgos --test mailbox_routes`: 20 of 20 pass under load (load 9 to 24). `ssh-keygen-missing` did not occur.
- `cargo test -p fgos --test questions_head`: 20 of 20 pass under load. No lock-busy failure seen in 20 runs, so row p-lkankv25yz stays open with this evidence and no change.
- Rows: p-vqwpkam4be and p-wwegrs5c6e (run-trap, pair case) did not reproduce in 5 of 5 runs of the confined file after the two fixes above, and the 20 failures before them were the tmp-base leak. p-llul5d2tzw (interrupt and mailbox routes) did not reproduce in 20 runs each.
