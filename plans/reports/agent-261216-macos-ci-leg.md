# macOS CI leg and the deadline-stop test, 2026-12-16

Branch `fix/macos-ci-leg`. Evidence: tag run 49739969707, then four macOS runs of this branch (a throwaway
workflow on branch push, removed before the final commits).

## Cause of the git-spawn-failed family (p-6vo5qjaaks, p-jjusaqtge3)

Proven on a macOS runner with a matrix of lead x stdio x slot, then of raw `posix_spawn` flags: a child that leads
its own session starts through `fork` plus `POSIX_SPAWN_SETEXEC`. The kernel closes every close-on-exec
descriptor before it runs the file actions, so each `dup2` whose source was close-on-exec failed with `EBADF`.
Every contained git call (stdio files) refused `git-spawn-failed`; the gateway start failed the same way.
Fix in `packages/process/rust/src/mapped.rs`: the forked child clears close-on-exec on the action sources itself
(the caller's copies stay close-on-exec); `CLOEXEC_DEFAULT` still closes them at exec. After it, no run showed
`git-spawn-failed` again. The earlier guess in the mint tests' ignore reason (gate left before identity read) was a
second, real bug: `proc_pidinfo` answers for a zombie only with a non-zero arg; fixed in `platform/macos.rs`.
The two mint macOS ignores are removed.

## Other fixes
- `cargo test --workspace` stops at the first failing binary, so the old "44 red" hid most of the suite.
- Fixtures: short temp dir for socket paths (CI sets `TMPDIR=/private/tmp`, a first try with `/tmp` broke
  symlink-checking tests); no `setsid` binary on macOS (orphan fixture); `B`/`b` run dirs collide on a
  case-insensitive disk (fixture now `Z`/`a`/`b`); stamp clock read after the write; start time compared in any
  platform form; `true` instead of `/bin/true`; the ancestry-by-command-name head test is Linux-only (only Linux
  reads kernel command names).
- Deadline-stop test (Linux only file): the soft deadline is an absolute instant that also counts supervisor and
  gate start, and the screen was written after the brief. The fake pane now serves `screen.after-brief.txt`
  once the brief is typed, set before start; margin 6s to 12s. The flake did not reproduce locally (passes 5/5,
  also under load), so the race is reasoned from the code, not observed.

## Still red on macOS (not fixed, by design of the product, owner decision)
About 150 tests across `apps/fgos` integration tests, `packages/{git,questions,mailbox,execution/checkout,
event-store,holder-lock,distribution,run-supervisor}`:
- `git-wal-unsupported` (git journal is Linux-only): ~80 tests (safe_restore, repository_config, worktree, ...).
- `event-store-unsupported-platform` / "store identity requires a native file identity driver": ~45 (row
  p-zsy3fmbcpd).
- holders not listable on macOS, `Unsupported` native lock, `borrow-unsupported`: ~20.
- `manifest nativeAddon target or Node-API mismatch`, unit_run/transport_round engine fixtures: ~10, not read.
Options: (A) gate those suites `cfg(target_os = "linux")` with the reason named, and let the macOS leg prove the
portable part; (B) implement macOS durability (large, power-loss proof on a real Mac). Recommend A.
Also unread: `wiring::worktree::trim_land_target...` and a `scan_target_exists(".")` seat_binding test.

## Only provable on macOS CI
The mapped.rs and macos.rs changes (new test `spawn_session_stdio` runs on Linux too and passes there); the
`/private/tmp` choice; that the last two commits keep the earlier green set green (final tip not run on CI).
