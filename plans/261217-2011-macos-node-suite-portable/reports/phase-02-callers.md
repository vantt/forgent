# Phase 2 Caller Impact Analysis (`fgos_process::facts::scan` and `view_of` on macOS)

This report records what changes for every caller when `Macos::scan` and `Macos::view_of` in `packages/process/rust/src/platform/macos.rs` replace `Scan::Unsupported` / `None` with live process scanning via `proc_listallpids`, `proc_pidinfo` (`PROC_PIDTBSDINFO`, `PROC_PIDT_SHORTBSDINFO`, `PROC_PIDVNODEPATHINFO`), `proc_pidpath`, and `sysctl` `KERN_PROCARGS2`.

## 1. `packages/git/rust/src/worktree.rs` (`worktree_not_live`)

- **Call:** `scan(&ScanFilter { include_self: true, ..Default::default() })` at `worktree_not_live` (line 652), invoked by worktree remove and move flows.
- **Before:** Received `Scan::Unsupported` on macOS and always returned `Err(recovery("worktree-cwd-unknown"))`, blocking `fgos worktree remove` and `worktree move` even with a ported Git WAL.
- **After:** Receives `Scan::Views(rows)`:
  - Any live process whose `cwd` starts with `path` triggers `Err(failure("worktree-live-cwd-preserved"))`, preventing removal/relocation of a worktree in active use.
  - Note: `PROC_PIDVNODEPATHINFO` reports the kernel vnode path (e.g. `/private/tmp/...` or `/private/var/...` rather than `/tmp/...` or `/var/...` symlinks).
  - Processes with `cwd == None` and `"cwd: ..."` in `unreadable` are filtered by `cwd_owner_requires_judgment(row.effective_uid, current_euid())`. Because `Macos` populates `effective_uid` even for other users via `PROC_PIDT_SHORTBSDINFO` fallback when `PROC_PIDTBSDINFO` refuses with `EPERM`, root/other-user processes (such as pid 1, `effective_uid = Some(0)`) are skipped instead of spamming `warning: worktree-cwd-unreadable`. Same-user processes whose `cwd` could not be read still emit the one-time warning (using `cmdline[0]` as `comm` fallback because `command_name_of` remains `None` on macOS).
  - Idle worktrees now pass `worktree_not_live` on macOS.

## 2. `packages/execution/engine/src/transport/worker_home.rs` (`processes_inside`)

- **Call:** `scan(&ScanFilter::default())` inside `processes_inside` (line 317), invoked by `ProcSweeper::stop_inside` -> `remove_worker_home`.
- **Before:** Received `Scan::Unsupported` on macOS, returned `Vec::new()`, and `remove_worker_home` deleted the worker home directory without stopping any background processes running inside it.
- **After:** Receives `Scan::Views(views)`, excludes self and parent, and matches processes whose `exe` (from `proc_pidpath`) or `cwd` (from `PROC_PIDVNODEPATHINFO`) lies under `fs::canonicalize(dir)`.
  - Matched processes with `Some(tuple)` are signalled by identity (`SIGTERM`, 2 s grace, `SIGKILL`, 2 s grace via `control::signal_by_identity`).
  - Matched processes without a readable identity (`tuple: None`) or still alive after `SIGKILL` cause `remove_worker_home` to refuse with `worker-home-in-use` rather than deleting files out from under a live process.

## 3. `packages/holder-lock/rust/src/route.rs` (`quiesce::scan`) and `scope.rs`

- **Call:** `quiesce::scan` (line 1105) serves `fgos internal quiesce-scan`, calling `fgos_process::facts::scan` when `--process-table` is omitted; `quiesce::maybe_same_user` (line 930) decides whether an unreadable process may belong to the current user.
- **Before:** `quiesce::scan` short-circuits at line 1112 with `if table.is_none() && !cfg!(any(target_os = "linux", windows))`, emitting `"unavailable"` (`"process scan is only implemented on Linux and Windows; a person confirms no fgOS process is left"`), and `maybe_same_user` returns `false` off Linux/Windows (line 944).
- **After (important boundary):** Because `packages/holder-lock/rust/src/route.rs` is outside Phase 2's write scope, `fgos internal quiesce-scan` on macOS **continues to return `unavailable`** until a follow-up change updates the `#[cfg]` guards in `route.rs` (`quiesce::scan` and `quiesce::maybe_same_user` using `libc::geteuid()` on macOS).
- **`scope.rs` (line 70):** Calls `view_of(holder.pid, ...)` only inside `if let Ok(HoldersList::List(tuples)) = holders(resource)`. Since `Macos::lock_holders` still returns `Holders::Unlistable`, this path is unchanged at runtime on macOS.

## 4. `scripts/lib/native-door.mjs` (`scan`, `processesInside`, `stopProcessesInside`) and JS callers

- **Call:** `native-door.mjs` calls `nativeDoor().process.scan(filter)` (`packages/execution/node-addon/src/process.rs`), which forwards `fgos_process::facts::scan(&filter)`.
- **Before:** `scan(filter)` returned `'unsupported'` on macOS, so `processesInside` returned `[]` and `stopProcessesInside` returned `{ found: 0, stopped: 0, left: [] }`.
- **After:** `scan(filter)` returns an array of process views `{ pid, tuple, exe, cwd, cmdline, env, unreadable }`. Each downstream Node caller now acts on real process views on macOS:
  - `scripts/run-rust-dev-host.mjs` (`releaseRunDir`, `pruneRunDirs`): `releaseRunDir` no longer returns `false` unconditionally; it scans with `envKeys: ['FGOS_HOST_BIN']`, removes idle `.fgos/runtime/dev-host/run-*` directories immediately on exit, and preserves directories still referenced by a detached run supervisor or child until `pruneRunDirs` cleans stale ones.
  - `scripts/run-tests.mjs` (`stopStrays`, line 585): no longer hits `if (views === 'unsupported') return { strays: [], refusals: [] }`; it now identifies stray test processes whose `exe`, `cwd`, `TMPDIR`, or `FGOS_TEST_FIXTURE_ROOT` points inside a test run root and stops them by identity (`term` then `kill`, 500 ms grace), reporting refusals if identity is unreadable or the process survives.
  - `scripts/lib/test-file-watchdog.mjs` (`reapRunDirs`, line 110): now stops processes whose `TMPDIR` or `FGOS_TEST_FIXTURE_ROOT` is inside the reaped run directories before removing those directories and pruning gone worktree registrations.

## 5. Additional Rust callers of `view_of` / `scan`

- `packages/mailbox/rust/store/src/{ancestry.rs, nudge.rs, adapters/version.rs}` and `packages/mailbox/rust/store/tests/nudge.rs`: call `fgos_process::facts::view_of` to inspect a head process's command line and `CODEX_HOME` environment variable; previously returned `None` on macOS and now receive a `ProcView` (with `environ: no environment block` in `unreadable` if macOS hides env for a protected binary).
- `apps/fgos/tests/mailbox_routes.rs` (`detached_sync_pids`, line 2396): calls `facts::scan(&ScanFilter::default())` and panicked on `Scan::Unsupported`; now receives `Scan::Views`.

## 6. Verification on this machine

- `cargo check -p fgos-process --tests --target aarch64-apple-darwin` — green, no warnings. The target is installed (`rustup target list --installed` names `aarch64-apple-darwin`), so nothing was skipped for a missing target.
- `cargo clippy -p fgos-process --all-targets --target aarch64-apple-darwin` — two warnings, both pre-existing at the branch point (`u64::from(...)` on `pbi_start_tvsec` / `pbi_start_tvusec` in `relation_of`, lines 103-104). The new code adds none. No CI job runs clippy with `-D warnings` on macOS (`rust-workspace` clippy is Linux, `process-containment` clippy is Windows only), so they do not gate this phase; they stay noted, not fixed here.
- `cargo test -p fgos-process` (this Linux host) — 83 + 50 + 11 tests pass, 0 failed. `macos_scan.rs` is `#![cfg(target_os = "macos")]`, so it compiles to nothing here and its cases run only on macOS.
- `fgos coding test run --base macos-node-suite-portable/plan` — did not finish on this machine, for two environment reasons and no third:
  1. It first refused with `queue-unavailable: lock-driver-unavailable: open /home/vantt/.local/state/fgos/locks/full-suite.lock: Read-only file system`; the run then went ahead with `FGOS_FULL_SUITE_QUEUE=off`.
  2. With the queue off: the Node half ran (933 tests, 918 pass, 14 fail, 1 skipped) and the Rust half stopped building two test targets. Every red is an environment red: the 14 Node failures need `bwrap` (`confinement-probe-failed: bwrap: No permissions to create a new namespace`, this sandbox has no unprivileged user namespaces), a built `fgos` binary, or the instruction-projection render of the installed release; the Rust failures are `ort-sys`: `libonnxruntime` is not configured and downloading prebuilt binaries is unavailable offline, so `fgos-coding` (test "all") and `fgos-run-supervisor` (lib test) cannot link. The run also could not write its metrics (`/home/vantt/projects/forgent/.fgos/runtime/test-affected-runs.jsonl: Read-only file system`).

  None of this can come from this change: every line it adds to the crate is inside `#[cfg(target_os = "macos")]` (the driver) or a macOS-only test module, so no Linux target compiles differently and no Linux behaviour changes; `cargo test -p fgos-process` is green, and no dependency was added. The macOS proof is CI's: a push touching `packages/process/**` starts `holder-lock-cross-platform` (`crates (macos-latest)` runs `cargo test -p fgos-process ...`) and `process-containment` (`containment (macos-latest)`), and the `macos_scan` cases run there.

## 7. Work this phase leaves open (outside its scope)

- **`fgos internal quiesce-scan` still answers `unavailable` on macOS.** The route keeps two guards outside this phase's write scope: `quiesce::scan` at `packages/holder-lock/rust/src/route.rs:1112` (`!cfg!(any(target_os = "linux", windows))`) and `quiesce::maybe_same_user` at line 944 (`#[cfg(not(any(target_os = "linux", windows)))]`). Enabling it changes what the land gate claims to know about writers on macOS, so it wants its own item rather than riding on the scan port. Until then, the process spec section 6 and the holder-lock spec section 10 say so plainly.
- **Two pre-existing clippy warnings in `macos.rs`** (`relation_of`, lines 103-104) — unrelated to the scan, left untouched so the phase diff stays reviewable.
