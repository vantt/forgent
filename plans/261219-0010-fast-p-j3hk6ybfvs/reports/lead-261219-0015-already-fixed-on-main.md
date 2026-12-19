# Lead report: p-j3hk6ybfvs is already fixed on main

**Outcome.** No code change was needed. Main already carries the fix this row asks for, so the plan closes without a
widen, a unit or a branch land. This report is the evidence, landed with the plan directory.

## What the row described

CI runs 47191507438 (process-containment) and 47245279507 (holder-lock-cross-platform), on main 23d0475f22 and
94000bec41, failed on macOS with `error[E0599]: no method named pre_exec found for struct Command` at
`packages/run-supervisor/rust/src/head_request.rs:2249`. At 94000bec41 the import was gated to Linux only:

```
#[cfg(target_os = "linux")]
use std::os::unix::process::CommandExt;
```

The `pre_exec` call at that line is not gated, so macOS had no `CommandExt` in scope.

## Which change fixed it

Commit 4459998073 (2026-12-08, "fix(ci): make the Windows and macOS crate builds and Windows clippy compile again")
changed the gate to `#[cfg(unix)]`. `git log -L17,20:packages/run-supervisor/rust/src/head_request.rs` shows this.
The only other `pre_exec` call in the file (line 5124 today) stays inside a `#[cfg(target_os = "linux")]` block, and the
test support file `tests/support/terminal.rs` imports `CommandExt` without a gate.

## Evidence for criterion 1 (fgos-run-supervisor compiles and runs on macos-latest in both workflows)

- process-containment run 50249000735 (main d7045e7a13, 2026-12-18), job `containment (macos-latest)`:
  `Compiling fgos-run-supervisor` succeeds. The lib unit tests run (`fgos_run_supervisor` unittests), and the
  `--test all` binary runs 50 tests: 49 pass and 1 fails (below).
- holder-lock-cross-platform run 50291937257 (main bf94bbff0a, 2026-12-18), job `crates (macos-latest)`:
  `Compiling fgos-run-supervisor` succeeds. The job fails afterwards on tests in another crate (doctor, mailbox and
  main-checkout-reset wiring tests). Those failures are not part of this row.
- No E0599 appears in any macOS job after 4459998073.

The later runs 50335760973 and 50308863815 cancelled their macOS jobs after Windows failed with
`cannot find migrate in the crate root` in `fgos-config`. That failure is a Windows trunk red, not part of this row.

## The remaining macOS failure belongs to an existing row

`controller_cwd_lock::a_second_dispatch_is_refused_with_the_holder_named_and_released_on_drop`
(`packages/run-supervisor/rust/tests/controller_cwd_lock.rs:63`) fails on macOS. The test expects the refusal to name
the holder as `(held by process 7806)`, but macOS gives only `(held)`. On Linux, lock holders are listed only through
`/proc`. Row p-ciwn2xwl4i ("macOS: lock driver, lock-holder listing and atomic exchange on macOS") already tracks that
missing holder listing, so I opened no new row.

## Criterion 2 (pre-land verification)

The plan has no code branch, so there was nothing for the pre-land verification to check. The only land is this plan
directory, made with `fgos land --paths`.
