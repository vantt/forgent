# Holder-lock round 13 under load (phase 1)

Row `p-7pkr6ojufv`. Verified 2026-12-09 after merging `origin/main` (including the proven fix from plan `261208-1033-full-gate-green-under-load`, phase 2).

## Disposition

Row `p-7pkr6ojufv` is **done** (criterion 1 of `plans/261208-1813-release-land-no-false-fail/plan.md` is **Met**). Both fixing commits (`71bb95bc75`, `671344a489`) are in `HEAD`, and `cargo test -p fgos-holder-lock --test multiprocess` passed 21 of 21 times (1 warm-up + 20 consecutive runs, 10 passed / 0 failed each) under parallel host load.

## 2026-12-09 verification after proven fix

Worktree: `261208-1813-release-land-no-false-fail-p05` (`HEAD` `4a892e61ac`, `chore(sync): merge origin/main`).

### Proven cause and fixing commits

Verified in `HEAD` via `git log`:

- `71bb95bc75` — `fix(process): a stat read that fails on a just-reaped pid reads as absent, not unreadable`
- `671344a489` — `test(mailbox): one cleanup door for confined-mailbox world bases` (extends the `classify_stat_error` unit test in `packages/process/rust/src/platform/linux.rs`)

From `plans/261208-1033-full-gate-green-under-load/reports/lead-261209-0620-closing-report.md` (criterion 3):

> Cause proven: while a killed gate is reaped, `/proc/<pid>/stat` fails with ESRCH, which `observe` read as Unreadable, so the test's `gone()` said alive and a moment later the pid read Absent (the round-3 reproduction on branch release-land-no-false-fail). Product admission was right. Fix in `packages/process/rust/src/platform/linux.rs` (71bb95bc75, 671344a489; widened under this criterion, c-31015).

From `plans/261208-1033-full-gate-green-under-load/reports/phase-02-holder-lock.md` ("Cause (proved) and fix"):

> Cause: `round N: acquired while the gate G was still alive: Absent` (`packages/holder-lock/rust/tests/multiprocess.rs:175`). While a SIGKILLed gate is being reaped, reading `/proc/<pid>/stat` fails with ESRCH, whose `io::ErrorKind` is not `NotFound`. `LinuxPlatform::observe` mapped every error other than `NotFound`/`PermissionDenied` to `Observed::Unreadable(DriverMissing)`, so the test's `gone()` read "alive"; a moment later `observe` said `Absent`. Product admission was correct (it saw the zombie).
>
> Fix (`packages/process/rust/src/platform/linux.rs` only): the read-error mapping is the pure `classify_stat_error(kind, exists)`. Any read error when the pid no longer exists (signal 0) is `Observed::Absent`; `NotFound`/`PermissionDenied` with an existing pid stays `Unreadable(Permission)`; other errors with an existing pid stay `Unreadable(DriverMissing)`. One unit test owns it.

### Results and host load

Command: `cargo test -p fgos-holder-lock --test multiprocess` (10 tests per run, including `predecessor_gate_is_killed_before_the_next_holder_proceeds`). Host carried parallel load from other agents.

Load (`uptime`):

- Initial (before warm-up): `11:22:27 up 2 days,  1:45,  3 users,  load average: 10.02, 40.87, 38.87`
- Loop start (after warm-up): `11:22:32 up 2 days,  1:45,  3 users,  load average: 10.18, 40.39, 38.73`
- Loop end (after run 20): `11:22:50 up 2 days,  1:45,  3 users,  load average: 9.16, 38.68, 38.20`

Warm-up (run 0): **PASS** (`exit 0`, `10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.84s`; build 3.87s).

Consecutive 20-run loop: **20 of 20 passed** (`exit 0`, `10 passed; 0 failed` on every run):

- Run 1: PASS (`10 passed; 0 failed`, `0.83s`)
- Run 2: PASS (`10 passed; 0 failed`, `0.83s`)
- Run 3: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 4: PASS (`10 passed; 0 failed`, `0.84s`)
- Run 5: PASS (`10 passed; 0 failed`, `0.83s`)
- Run 6: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 7: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 8: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 9: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 10: PASS (`10 passed; 0 failed`, `0.83s`)
- Run 11: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 12: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 13: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 14: PASS (`10 passed; 0 failed`, `0.83s`)
- Run 15: PASS (`10 passed; 0 failed`, `0.83s`)
- Run 16: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 17: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 18: PASS (`10 passed; 0 failed`, `0.83s`)
- Run 19: PASS (`10 passed; 0 failed`, `0.82s`)
- Run 20: PASS (`10 passed; 0 failed`, `0.82s`)

Total: **21 of 21 passed** (warm-up + 20 consecutive runs).

### Row-close sentence

`p-7pkr6ojufv` is **done**: `71bb95bc75` and `671344a489` fixed the `/proc/<pid>/stat` ESRCH classification in `packages/process/rust/src/platform/linux.rs` (`classify_stat_error`), and `cargo test -p fgos-holder-lock --test multiprocess` passed 21 of 21 runs (warm-up + 20 consecutive runs) under host load (1m 9.16–10.18, 5m 38.68–40.87, 15m 38.20–38.87).

---

## History: 2026-12-08 run (before `71bb95bc75` / `671344a489`)

Run 2026-12-08 in worktree `261208-1813-release-land-no-false-fail`, shared cargo target `~/.cache/forgent-cargo-target`, other agents compiling Rust on the same host.

### Historical disposition (2026-12-08)

Row `p-7pkr6ojufv` stayed OPEN on 2026-12-08. Criterion 1 ("cause proven, then 20 of 20") was not met then: the earlier 1033 phase 2 report (`762cb29ba1`) proved no cause, and the warm-up run below FAILED once with the original symptom. That round 3 failure supplied the `Absent` reproduction that led to `71bb95bc75`.

### Cause as written by 1033 phase 2 (commit 762cb29ba1, `reports/phase-02-holder-lock.md`)

It named neither hypothesis as proven:

- Product path: "`Admit::Proceed` is returned only after `Empty`, so a successor cannot proceed while the recorded gate is running" (read from `predecessor.rs` `judge` and `DomainWatch::kill_all`; code reading, no reproduction).
- "Pid-reuse hypothesis: implausible on this host (`pid_max` is `4194304`) and unproven, because the failure was never reproduced."
- Its only empirical evidence: "the lead ran `cargo test -p fgos-holder-lock --test multiprocess` 20 times at load average 18-21 ... 20/20 pass".
- Test change: kept `gone()` as it was, dropped a duplicate assert, changed the failure message to also print `observe(ProcId(gate))`.

### Historical results (2026-12-08)

Command: `cargo test -p fgos-holder-lock --test multiprocess predecessor_gate_is_killed_before_the_next_holder_proceeds`

Warm-up (run 0, first run after the build, same command): **FAILED**.

    thread 'predecessor_gate_is_killed_before_the_next_holder_proceeds' panicked at
    packages/holder-lock/rust/tests/multiprocess.rs:175:9:
    round 3: acquired while the gate 1864474 was still alive: Absent
    test result: FAILED. 0 passed; 1 failed; ... finished in 0.03s

The symptom reproduced: the assertion's `gone()` saw the gate as not gone, but by the time the message evaluated `observe(ProcId(gate))` the pid was already `Absent`. That is the shape of a read of a dying process (the `gone()` judge, hypothesis 2), not of acquire returning early; it was one sample and not a proof. Load at that moment: about 12.7 one-minute average (uptime 18:33:06, just after).

Counted loop, 20 consecutive runs after the warm-up: **20 of 20 passed** (`1 passed; 0 failed`, 0.35 s each at the end of the loop). No run contained `acquired while the gate ... was still alive`.

Load (`uptime`):

- Loop start 18:33:06: load average 12.74, 7.31, 14.63
- Loop end 18:38:45: load average 55.26, 42.69, 27.68 (other agents' builds climbed during the loop)

Whole crate, `cargo test -p fgos-holder-lock`, load 51.63 / 42.15 / 27.58 at start, 20.45 / 33.08 / 26.00 at end: every unit and integration target passed (77 unit, borrow_git 8, borrow_io 27, handle_file 4, multiprocess 10, predecessor_record_shape 4, scope_rank 7, state_root_vectors 1, stress 2, windows targets 0). The command exited 1 only because the Doc-tests step failed to build: `error[E0463]: can't find crate for fgos_host_runtime` (`packages/holder-lock/rust/src/route.rs:13`). That is a build-environment error (shared target directory being rebuilt by other agents), not a test failure; not investigated further.
