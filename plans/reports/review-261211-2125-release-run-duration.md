# Why a release run takes over 60 minutes (code scan, 2026-12-11)

## Summary

The release run is one long chain where each step waits for the one before it, and any red step starts the whole run
again. The "only affected tests" door added on 2026-12-10 saves little: one day after rc.21 (89 commits) it still
picks 426 of 505 Node test files and the whole Rust workspace, because of one bug and one import-graph hotspot.

This machine (fg-server) holds no release run newer than 2026-12-08, so the minute figures below come from the code
and from the last whole-suite record (`.fgos/runtime/test-suite-last-run.json`: 461 s wall, 5469 s CPU). They are
not measured release runs.

## What one run does, in order (`packages/session-host/rust/src/release.rs` `run_checks`, recipe `.fgos/config.yaml` `release:`)

| # | Step | What it compiles or runs | Cost |
|---|------|--------------------------|------|
| 0 | Release lock, then the machine-wide `full-suite` queue (`scripts/lib/full-suite-queue.mjs`) | Waits with no upper bound behind every lead's land gate and release check | 0 to 30+ min (p-oltzcvhioi, p-pe3zvyr3sk) |
| 1 | Node check: `test-affected run --only node -- --test-concurrency=6` | Builds the git addon (dev), then `cargo build --release -p fgos -p fgctl -p fgos-node-addon`, then the tests | 5469 CPU-s over 6 slots is at least 15 min before the slow files and load |
| 2 | Rust check: `test-affected run --only rust` | `cargo test --workspace` (another dev build of every crate) | not measured, minutes |
| 3 | `npm run fgos:dev -- authority check --all --record` | Another dev host build | small to minutes |
| 4 | Stage: `cargo build --release --workspace`, then `build-rust-distribution.mjs` | Release build of every crate | minutes, and the whole build again if the target was trimmed (p-zxccxoyqpj, p-2iiybjxz35) |
| 5 | `fgctl upgrade` (ends with `doctor --fix`, about 50 s), then the probe | | about 1 to 2 min |

Each step may run for up to 90 minutes (`RELEASE_STEP_TIMEOUT`, `head_request.rs:2353`). The commands run one after
another, and the first red one ends the run.

## Findings, largest gain first

1. **Serial chain on a 24-core machine.** The Rust test, the authority check and the release build never need the
   Node queue, but they wait for the Node tests to finish. The Node tests use 6 slots out of 24 cores.
2. **One flaky test restarts the whole run.** Nothing reruns only the failed files. Open rows about tests that are
   flaky or time out under load: p-pe3zvyr3sk, p-tihkmihglu, p-uwbky7tyr4, and the 2026-12-11 batch (the fake-herdr
   hang, cargo serialize). The real time is one run multiplied by the number of tries.
3. **Bug: a change in `apps/fgos-gateway` widens the run to the whole workspace.** `Cargo.toml` excludes the gateway
   from the workspace, but `changedCrateDirs` reads `apps/fgos-gateway/Cargo.toml` or `Cargo.lock` as "an unowned
   Rust path" and returns `null`. The run then tests the whole workspace and picks every one of the 108 Node tests
   that use `rust:fgos`. Reproduced in this scan: `changedCrateDirs(['apps/fgos-gateway/Cargo.toml'], dirs)` returns `null`.
4. **Import hotspot: a small lint edit reaches 196 tests.** The chain is `scripts/git-one-door-scan.mjs`, imported by
   `scripts/build-rust-distribution.mjs` (for `writeMutationCensus`), imported by `scripts/lib/git-addon-stage.mjs`
   and the dev-host manifest, which almost every test reaches. Commit 64c585b18c (a 9-line change to the scan)
   alone selects 196 test files. Changes to `src/state/{work,replay,store,status-fsm}.mjs` reach 148 to 170 tests
   each; for a core module that is a real reach. The label "the test file itself changed" is misleading: the
   importer closure adds the test files themselves as changes (`selectFor`, `scripts/test-affected.mjs:83`).
5. **The base drifts.** The base is the last commit a release recorded, so every failed or skipped release makes the
   next diff larger. A run after a few failures is close to a full run.
6. **Many builds of the same code in one run:** a dev addon, release `fgos`/`fgctl`/addon, a dev `cargo test`
   build, a dev host for `fgos:dev`, the release workspace build, and Rust builds inside test fixtures. The old log
   `c-2443364` shows `cargo build` builds of the whole workspace inside a test's `verify-*` worktree (1 min 25 s plus
   22 s). p-vyzy7isj3z (build once) covers this; its discussion ds-e6j4mqobei is paused.

Done 2026-12-11 (owner answer A): step 3 now runs `fgos authority check --all --record` on the activated host,
with no dev build (commit 92a29c4423). The installed host judged a detached check-shaped checkout in 0.49 s.

## Recommendation (needs an owner choice: items 1 and 2 add behaviour)

- **A (recommended, the default).** Do every item that makes the existing code better now: fix finding 3, break the
  import chain in finding 4 (move `writeMutationCensus` and the scan out of the addon stager's import path), and
  label importer-reached tests by their true cause. Then ask the owner for two changes in behaviour: (a) the release
  run runs a Rust lane (cargo test, then the release build) next to the Node lane; (b) a red Node file reruns once,
  alone, before it ends the run, and every rerun is recorded as friction so a flaky test still shows. Expected result:
  the critical path becomes max(Node, Rust plus build) instead of their sum, and one flake no longer costs a whole
  run. Estimate: about 25 to 40 minutes; to be confirmed by measuring on the release machine.
- **B.** Only the fixes inside the existing code (3 and 4). It is cheap, but it does not remove the serial chain or
  the restarts, so it is unlikely to get under 60 minutes when the diff is wide.
- **C.** Raise `--test-concurrency` from 6. It is quick, but it goes against the reason the queue exists (flakes
  under load). It is not recommended until finding 2 is handled.

## Unresolved

- No step-by-step timing of a recent release run exists on this machine. The release machine's ticket logs under
  `.fgos/runtime/head-tickets/*/c-*.log` are needed to confirm where the minutes go before the change is planned.
