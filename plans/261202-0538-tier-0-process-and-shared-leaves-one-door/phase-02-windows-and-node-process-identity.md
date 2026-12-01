# Phase 2: Windows process identity and Node stat readers

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-mw7tpl7rky`, `p-de33q7h2ds`, `p-pjc36yau3r`,
`p-vhjsoaicy5`, and the Windows site of `p-yahseaukly`.

## Inputs

- `plan.md` Outcome 2, criteria 2, 3 and 4.
- The rows under `plans/backlog/`.
- Toolhelp snapshot walks: `packages/process/rust/src/platform/windows.rs` (about 242, the survivor),
  `platform/windows_job.rs` (about 703), `packages/holder-lock/rust/src/route/hold.rs` (about 485),
  `apps/fgos/tests/windows_support/mod.rs` (about 126), `tools/platform-probe/src/windows.rs` (about 139).
  `tools/platform-probe` is not a workspace member and has no `fgos-process` dependency today.
- `platform/windows_job.rs` `creation_time` (403) and `open_for_wait` (419), and the crate's `ProcessHandle` /
  `WaitHandle` in `platform/windows.rs`.
- The raw Windows start-time site in `platform/windows.rs` (about 661). `StartTime` is in `facts.rs:519`, which this
  phase reads but does not write.
- `.github/workflows/process-containment.yml` (matrix windows, macos, ubuntu; test step at about 54).
- `scripts/lib/mailbox-live-confined.mjs` (375-395) and `scripts/record-mailbox-hook-fixtures.mjs` (390-392), the
  process door `src/native/process-identity.mjs` (`observe`), and `packages/component-authority/model/doors/process-identity.yaml`.

## Files it may write

`packages/process/rust/src/platform/windows.rs`, `packages/process/rust/src/platform/windows_job.rs`,
`packages/process/rust/tests/windows_scan.rs`, `packages/process/rust/tests/windows_job_domain.rs`,
`packages/holder-lock/rust/src/route/hold.rs`, `apps/fgos/tests/windows_support/mod.rs`, `tools/platform-probe/**`,
`.github/workflows/process-containment.yml`, `packages/component-authority/model/doors/process-identity.yaml`,
`scripts/lib/mailbox-live-confined.mjs`, `scripts/record-mailbox-hook-fixtures.mjs`, and its report under `reports/`.

## Steps

1. Expose one `pub` snapshot function from `platform/windows.rs` (re-exported where the crate exposes Windows
   facts). Move `windows_job.rs`, `hold.rs` and `windows_support/mod.rs` onto it, and delete their loops.
2. `tools/platform-probe`: depend on `fgos-process` by path and use the function, or, if the probe must stay free of
   workspace crates (read its README and the workflow `platform-probe.yml`), keep its loop and record the reason in
   the report. Criterion 2 accepts either, as long as the report gives the reason.
3. `windows_job.rs`: replace `creation_time` and `open_for_wait` with `ProcessHandle`/`WaitHandle`, and delete them.
4. Format the Windows start time through `StartTime`.
5. CI: add `cargo clippy -p fgos-process -p fgos-holder-lock --all-targets -- -D warnings` to the Windows leg of
   `process-containment.yml`. Fix what it finds in this phase's files. A warning in a file another phase owns goes in
   the report for phase 9.
6. Node scripts: read start time and state through `observe` from `src/native/process-identity.mjs`. Add a Linux
   pattern for `/proc/<pid>/stat` reads to `process-identity.yaml`, allowed only in the process crate, with its
   count.

## Verify

`cargo check -p fgos-process -p fgos-holder-lock -p fgos --all-targets --target x86_64-pc-windows-msvc` passes;
`cargo test -p fgos-process` and `node --test test/architecture.test.mjs` pass on Linux;
`rg -l CreateToolhelp32Snapshot --glob '*.rs'` matches criterion 2. Pass condition: criteria 2 and 4. Criterion 3 is
proven in phase 9 on CI.

## Rollback

Revert the phase's merge commit.
