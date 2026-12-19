# Phase 1: List lock holders on macOS and measure the kernel's lock flag

> Parked 2026-12-19 (second time): with the gate command set, `fgos workflow propose` still answers `host-output-unreadable` (the refusal is cut at about 1000 characters, row p-a3pwwllx27). One-path probes show that only a slice writing `packages/process/rust/src/platform/macos.rs` is refused; the other three paths pass alone. The likely code is `test-scan-too-wide` (fgos-process is the bottom layer and one file cannot be split). Lifts: supervisor, once the refusal is readable and the file can be proposed, or the case is opened for the lead. Slice list: `slices.json`.

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md`: Facts (the last row), Choices, criteria 1, 2 and 7.
- `packages/process/rust/src/platform/macos.rs` (`Macos`, `bsd_info`) and `packages/process/rust/src/platform/linux.rs`
  (`lock_holders`, `lock_holders_among`, `holds_lock_on`): the shape to follow.
- `packages/process/rust/src/platform/mod.rs`: the `ProcessPlatform` trait.
- `packages/process/rust/tests/holders_multiprocess.rs`: its Linux test, which panics "Linux must list holders".
- `.github/workflows/holder-lock-cross-platform.yml`: the `crates` job's setup steps.
- `docs/platform/process/spec.md`: the lines that say macOS holders are `Unlistable` (sections near "ProcessPlatform").

## Files it may write

`packages/process/rust/src/platform/macos.rs`, `packages/process/rust/tests/holders_multiprocess.rs`,
`.github/workflows/holder-lock-cross-platform.yml`, `docs/platform/process/spec.md`.

## Steps

1. Add to `holders_multiprocess.rs` the test `a_flock_holder_is_listed_by_pid_and_a_refused_contender_is_not`, gated for
   macOS and Linux. It uses real child processes: (a) a child holds `LOCK_EX`; (b) a second child tries `LOCK_NB`, is
   refused and stays alive with its descriptor open; (c) a third is a `fork`ed copy of the holder's description; (d) after
   the holder's `LOCK_UN` the file is listed empty. It prints what libproc returned for each case (`--nocapture`), then
   asserts the rule the plan states in the spec. Write the assertions for the rule you expect, run it on macOS, and fix
   the rule to what is measured. No mocks; the asserted rule is the measured one.
2. In `macos.rs` implement `lock_holders` and `lock_holders_among`: `proc_listallpids`, then per pid
   `proc_pidinfo(PROC_PIDLISTFDS)`, then per vnode fd `proc_pidfdinfo(PROC_PIDFDVNODEPATHINFO)` for the device and inode
   (`vi.vi_stat.vst_dev`, `vst_ino`) and the open flags (`pfi.fi_openflags`, test `FHASLOCK`). A process that cannot be read
   (another user, or it exited mid-read) reads as "does not hold", as on Linux. Reuse `identity_of` for the tuple, and the
   zombie filter `bsd_info` already applies. Keep the unsafe calls small and each with a `SAFETY` comment.
3. If step 1 shows a refused contender (or a forked copy, or a released lock) is listed wrongly, add the narrowing the
   measurement supports and nothing more, and name it in the spec. If nothing provable narrows it, stop: leave
   `Holders::Unlistable`, keep the test as `#[ignore]` with its measured output in the reason, and raise coordination-help
   as the plan's Risks say.
4. Add to `holder-lock-cross-platform.yml` a job `lock-driver (macos-latest)`, copied from the setup of job `crates`
   (toolchain, cache, `pkm-build-env`, git identity, `TMPDIR: /private/tmp`, `continue-on-error: true`, time limit). Its first
   step, `Lock flag measurement`, runs `cargo test --locked -p fgos-process --test holders_multiprocess -- --nocapture`.
   Add the workflow file and `packages/git/rust/src/native_lock.rs`, `packages/workflow/rust/src/lock.rs` and
   `packages/durable-file/**` to its `paths`. Later phases add steps to this job.
5. Update `docs/platform/process/spec.md`: macOS lists holders through libproc, with the measured rule, the limit for
   other users' processes, and the run id. Replace the three sentences that say macOS is `Unlistable`.

## Verify

```bash
cargo test -p fgos-process
cargo check --locked -p fgos-process --all-targets --target aarch64-apple-darwin
cargo check --locked -p fgos-process --all-targets --target x86_64-pc-windows-msvc
fgos coding test run --base <branch point>
```

Pass condition: the four succeed on Linux, then push the plan branch and read the macOS run of step `Lock flag
measurement` (`gh run list --workflow holder-lock-cross-platform.yml --branch macos-holder-lock-driver/plan`, then
`gh run view <id> --log`; read the steps, not the colour). The measured rule is in the spec before the phase closes.

## Rollback

Revert the phase's commit on the plan branch. Nothing outside the branch changed.
