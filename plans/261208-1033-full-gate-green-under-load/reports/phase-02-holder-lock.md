# Phase 2 report: holder-lock under load

Status: code and test updates complete; 20-run cargo multiprocess loop passed on lead (20/20); Node borrow 20-run loop under load could not run from the lead seat (`lock-driver-unavailable`) or in this sandbox.

## Step 1 & 2: product bug or test race (`multiprocess.rs`)

- **Product path** (`packages/holder-lock/rust/src/predecessor.rs:314-334`, `judge`; `packages/process/rust/src/lib.rs:189-209`, `DomainWatch::kill_all`; `packages/process/rust/src/facts.rs:224-257`, `judge`): `admit` reads the predecessor record, SIGKILLs the gate by identity, and polls `watch.is_empty()` until `DomainState::Empty` (pid absent, zombie, or live with a different start time) or the kill wait expires. `Admit::Proceed` is returned only after `Empty`, so a successor cannot proceed while the recorded gate is running.
- **Pid-reuse hypothesis**: implausible on this host (`/proc/sys/kernel/pid_max` is `4194304`) and unproven, because the failure was never reproduced.
- **Lead 20-run result**: the lead ran `cargo test -p fgos-holder-lock --test multiprocess` 20 times at load average 18–21 on 24 cores on 2026-12-08 12:00–12:06: **20/20 pass**.
- **Test updates** (`packages/holder-lock/rust/tests/multiprocess.rs`):
  - Kept `gone(pid, start_time)` (`:143-152`) matching the product's `facts::judge` semantics, with `gate_started` captured via `identity_of(ProcId(gate)).expect(...)` (`:168-170`).
  - Removed the duplicate `assert!(!gone(...))` right after `identity_of(ProcId(gate)).expect(...)`.
  - Updated the failure message (`:175-179`) to `"round {round}: acquired while the gate {gate} was still alive: {:?}"` printing `observe(ProcId(gate))` if it ever fails.
  - Kept the `p95 < 500.0` ms assertion (`:193-196`) guarding the "no drain wait" contract.

## Step 3: Node borrow and 2000 ms kill-wait cases

### `test/holder-lock/hold-transport-borrow.test.mjs`

- Removed vacuous `error === undefined` assertions: the fake `RESPONDER` helper (`:16-46`) never sets `error` on normal or cancelled exits (only on `borrow-busy` and `borrow-spawn-failed`).
- Replaced wall-clock bounds (`< 3000` and `< 1000`) with behavioral proof and comments naming the real proof:
  - Timeout test (`:75-86`): the child (`setInterval`) never ends on its own; if the cancel had not ended it, `borrowSync` would throw `borrow-stuck` after the kill wait (`src/holder-lock/hold-transport.mjs:318-324`), so returning `answer.result.exit === 1` proves the cancel ended the child.
  - Second cancel test (`:124-141`), titled `'kill() sends a cancel that ends a blocked child with exit 1'`: if the cancel had not ended the child, `borrowAsync` would close with `null` instead (`finish` maps a non-integer exit to `null`, `src/holder-lock/hold-transport.mjs:399`, `:463`, `:474-479`), so `close` with `code === 1` proves the cancel ended the child.
- Note: the node borrow cases could not be looped from the lead seat (`lock-driver-unavailable`).

### `test/holder-lock/facade-multiprocess.test.mjs:164` (likely npm 1513 failure)

Case: `'a predecessor domain that cannot be killed fails by name within the 2000 ms kill wait and leaves the lock free'` (`:164-188`), asserting `err.killWaitMs === 2000` (`:176`) and `elapsed < 2500` (`:183`).

Where its time goes in the product path:

- **Spawn of the domain**: none. The test writes `<lock>.predecessor.json` directly for PID 1 (`writePredecessor(fgosDir, processTuple(1))`, `test/holder-lock/facade-multiprocess.test.mjs:141-162`, `:167`) before `started = Date.now()` (`:168`). On Linux, `lockTransport()` (`src/holder-lock/driver.mjs:32-34`) returns `'fd'`, so `acquireSync` (`src/holder-lock/index.mjs:275-281`) calls `attemptFd` (`:242-262`) -> `doorLockFd` (`src/holder-lock/driver.mjs:199`) -> `holder_lock::lock_fd` (`packages/execution/node-addon/src/holder_lock.rs:76-104`) -> `fgos_holder_lock::lock_fd` (`packages/holder-lock/rust/src/port.rs:1798-1876`) in-process, spawning no helper or domain process.
- **The 2000 ms kill wait**: `prepareAcquire` (`src/holder-lock/index.mjs:185-195`) reads `doorKillWaitMs()` (`src/holder-lock/driver.mjs:201` -> `DEFAULT_KILL_WAIT_MS = 2000` at `packages/holder-lock/rust/src/port.rs:34`). Inside `lock_fd` (`port.rs:1864`), `predecessor::admit` -> `admit_traced` (`packages/holder-lock/rust/src/predecessor.rs:267-296`) -> `judge` (`:314-334`) observes PID 1 alive (`watch.is_empty()` at `:315`), sets `deadline = Instant::now() + kill_wait` (`:320`), and calls `watch.kill_all(kill_wait)` (`:321`). `DomainWatch::kill_all` (`packages/process/rust/src/lib.rs:189-209`) calls `control::signal_by_identity` (`packages/process/rust/src/platform/linux.rs:316-368`), where `pidfd_send_signal` (`:346-358`) or the `kill` fallback (`:331-333`, `packages/process/rust/src/control.rs:359-363`) fails with `EPERM` (`SignalOutcome::Denied`). Because `signal_settled` (`packages/process/rust/src/lib.rs:150-157`) is `false`, `kill_all` returns `KillOutcome::Refused`, and `judge` (`predecessor.rs:321-323`) returns `Admit::NotEmpty` immediately without entering the 2000 ms poll loop (`:324-333`). `lock_fd` (`port.rs:1871-1874`) drops the cloned fd, `attemptFd` (`src/holder-lock/index.mjs:258`) closes Node's fd, and `settleNotAcquired` (`:218-224`) throws `HolderLockError('lock-predecessor-domain-not-empty', ..., { ..., killWaitMs: 2000 })`.
- **The scan**: none. No `/proc` directory walk (`proc_pids()` or `lock_holders()`) runs on this path. `creation_mark()` (`port.rs:1823`) reads `/proc/sys/kernel/ns_last_pid` (`linux.rs:231-237`); `DomainWatch::is_empty` (`lib.rs:171-177`) -> `facts::judge_here` (`facts.rs:260-263`, `:224-257`) reads `/proc/1/stat` (`linux.rs:128-136`) plus `OnceLock`-cached `/proc/sys/kernel/random/boot_id` and `/proc/self/ns/pid` (`linux.rs:86-115`) and `gethostname` (`linux.rs:81-83`); `signal_by_identity` (`linux.rs:316-368`) uses `pidfd_open(1, 0)`, `/proc/1/stat`, and `pidfd_send_signal`. `settle_release` does not run because no `LockHandle` is minted.
- **Load sensitivity and bound decision**: `elapsed` (`facade-multiprocess.test.mjs:168-180`) measures wall-clock time across `acquireSync`. Under heavy load (`--test-concurrency=6` beside `cargo test --workspace`), OS scheduling preemption or filesystem/syscall contention around `ensureLockFile`, `statfs`, `/proc/1/stat`, or JS/addon execution can push wall time past 2500 ms even though `judge()` returns on `KillOutcome::Refused` without sleeping the 2000 ms wait. Because load measurement was not run in this sandbox (single run only, no looping), `elapsed < 2500` at `:183` was left unchanged (`:176` already checks `err.killWaitMs === 2000`).

## Verify

- `cargo test -p fgos-holder-lock --test multiprocess`: 10 passed, 0 failed (`finished in 0.85s`).
- `node scripts/run-tests.mjs test/holder-lock/facade-multiprocess.test.mjs`: exited 0 (single run, 54s including cargo dev build; 6 declared cases).
- `node scripts/run-tests.mjs test/holder-lock/hold-transport-borrow.test.mjs`: exited 0 (single run after final edit, 37s including cargo dev build; 7 declared cases).
- Restored `assert.equal(answer.result.error, undefined);` in `'sync borrow returns exit, stdout and stderr like the POSIX shape and removes its files'` (`test/holder-lock/hold-transport-borrow.test.mjs:67`).

## Cause (proved) and fix

Cause: `round N: acquired while the gate G was still alive: Absent` (`packages/holder-lock/rust/tests/multiprocess.rs:175`). While a SIGKILLed gate is being reaped, reading `/proc/<pid>/stat` fails with ESRCH, whose `io::ErrorKind` is not `NotFound`. `LinuxPlatform::observe` mapped every error other than `NotFound`/`PermissionDenied` to `Observed::Unreadable(DriverMissing)`, so the test's `gone()` read "alive"; a moment later `observe` said `Absent`. Product admission was correct (it saw the zombie).

Reproduction evidence: `plans/261208-1813-release-land-no-false-fail/reports/holder-lock-round-13.md` on branch `release-land-no-false-fail`: round 3 failed with `Absent` in the message.

Fix (`packages/process/rust/src/platform/linux.rs` only): the read-error mapping is the pure `classify_stat_error(kind, exists)`. Any read error when the pid no longer exists (signal 0) is `Observed::Absent`; `NotFound`/`PermissionDenied` with an existing pid stays `Unreadable(Permission)`; other errors with an existing pid stay `Unreadable(DriverMissing)`. One unit test owns it.
