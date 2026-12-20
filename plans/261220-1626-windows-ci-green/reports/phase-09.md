# Phase 9 report (interim): the binding is ready, held back by two reds outside this phase

Status of the phase: NOT done. Nothing was pushed to main. The binding commit is on branch `windows-ci-green/p09`
(b8a011590c, pushed to origin under that name, not to main), ready to land once the two reds below are fixed.

## Whole-leg scratch run (final job shape, empty exclude list): run 50678577510 on `scratch/win-p09-1`, main b0904bafcb

Scratch workflow = the two new `ci.yml` jobs minus `needs`/`if`. Job wall times include a cold cache (the release build of the
workspace took 10 min cold in a shard).

| job | result | wall | note |
|---|---|---|---|
| cargo test (whole workspace, nothing excluded, host built first) | success | 27.8 min (step 25.5 min) | 0 failed in every target |
| npm test 1/6 | success | 24 min | 74 pass, 12 skipped (named gaps); the shard holds only `run-tests.test.mjs` (Linux weights) |
| npm test 2/6 | FAILURE | 39.6 min (suite 1614 s) | 1 red: census, below |
| npm test 3/6 | success | 23 min | 164 pass |
| npm test 4/6 | FAILURE | 29 min (suite 818 s) | 5 red: invocation-fault-log, below |
| npm test 5/6 | success | 31 min | 233 pass |
| npm test 6/6 | success | 26 min | 240 pass |

Sharding is proven: the slowest job (shard 2, with `fgctl-upgrade`) is 40 min against a 100 min job limit; the step limits
(`cargo test` 100, release build 50, `npm test` 60) are well above the measured 25, 10 and 27 min. The per-file limits of phase
4/6 held (no file killed by the watchdog).

## Reds, by owner directory (all other cases green)

1. **`apps/fgos` (phase 7 footprint), 5 cases of `test/observe/invocation-fault-log.test.mjs`** (shard 4): "an unknown verb is
   recorded with its argv, cwd and writer identity", "a malformed worktree call exits 4 ... and is not recorded", "recording
   never writes to events.jsonl", "a fault from a linked worktree records into the main checkout, never into the worktree",
   "concurrent faults append whole lines, never a torn one". Cause: every `init` on Windows records an extra fault
   `event-store-end-trigger: event-store-sync-child: no detached spawn on this platform`, so a test that expects exactly one
   record sees two. It comes from `apps/fgos/src/invocation_doors.rs`: `spawn_sync_child` is `#[cfg(unix)]`, and the
   `#[cfg(not(unix))]` stub still says "the Event Store does not run there", which has been false since the Event Store runs on
   Windows. Proposed fix: compile the real `spawn_sync_child` (and `sync_child_args`) on Windows too, if
   `fgos_process::mapped::spawn_detached` supports Windows (it is not cfg-gated by platform in `mapped.rs` apart from macOS
   items; the owner should check the Windows detach flags), and delete the stub. Not fixed here: production code in phase 7's
   footprint.
2. **Trunk red on Linux too, `packages/holder-lock` (phase 3 footprint) and the git one-door declarations**:
   `test/setup/git-mutation-census.test.mjs` ("mutation census was not built from this payload: scripts/lib/git-addon-stage.mjs,
   scripts/lib/native-door.mjs, scripts/run-tests.mjs") fails on main b0904bafcb on this Linux machine as well (shard 2 on
   Windows reads the same). The census file is stale, and it cannot simply be regenerated:
   `node scripts/git-one-door-scan.mjs --write-census` reports 1 undeclared site
   `unresolved-binary packages/holder-lock/rust/src/port.rs:75 Command::new <- packages/holder-lock/rust/src/semantics.rs:127`
   (the Windows `probe_at` helper spawn added with the lock driver). Fix: an owner declaration for that spawn in
   `scripts/lib/git-one-door-declarations.v1.json`, then regenerate `packages/git/contracts/mutation-census.v1.json`. Phase 3 /
   phase 5 owner; I did not guess a declaration. This also means Linux shard 2 on main is red today for the same reason.

Neither red is a flake: both are deterministic, present in every case of their test.

## What the binding commit (b8a011590c) contains

- `ci.yml`: `cross-os-windows` is replaced by `cross-os-windows-cargo` (host build, then `cargo test --locked --workspace
  --no-fail-fast`, empty exclude list, job 120 min, step 100) and `cross-os-windows-npm` (matrix 1..6, `npm test --
  --shard=k/6`, debug host and release workspace built first, job 100, build step 50, test step 60, `FGOS_FULL_SUITE_QUEUE=off`).
  No `continue-on-error`; both need `test` and `rust-workspace` with `if: ${{ !cancelled() }}`.
- `release.yml`: every job except `publish` decides (Windows legs and Windows asset jobs included), a release candidate and a
  release alike; the Windows asset job is required next to the Linux one; `windows=drop`, the "published although its test leg
  is not green" note, `WINDOWS_STATE` and the Windows part removal are deleted; the assemble loop always checks both targets.
- `test/repo/ci-workflow-advisory-legs.test.mjs` (no leg advisory, each needs `test` and `rust-workspace`, none gates another
  job) and `test/scripts/release-packaging.test.mjs` (a red, cancelled, skipped or unknown Windows job refuses a release
  candidate; a tag without a suffix and the all-green case still behave). On Linux: `npm test --` of both files, 20 pass, 0 fail.
- `docs/platform/packaging-distribution/spec.md` (Proof and the legs paragraph), `changelog.d/261221-0400-windows-ci-green.md`
  (includes the two hand-overs: LF checkouts, sh launcher with a Windows state root; and Config, Event Store and lock driver on
  Windows).

## Still to do after the two reds are fixed (resume phase 9)

1. Re-run the scratch workflow (recreate: copy the two jobs of `ci.yml`, drop `needs`/`if`, trigger on `scratch/win-**`) and
   require 7 of 7 green.
2. Rebase `windows-ci-green/p09` on main, run on Linux `cargo clippy`/`fmt` (no Rust touched), the two Node tests, then push to main.
3. Read the Windows jobs of two successive main runs; bind only if both are green. Restore the advisory state with one revert of
   b8a011590c (the commit has no other content).

## Notes for the closing report

- Rust cache: the cargo job saved its cache; shard jobs that fail skip the cache save (the post step reads "skipped"), so a red
  shard keeps the next run cold (10 min release build).
- Shard 1 holds a single file (`run-tests.test.mjs`, the largest Linux weight) and finished first; shards are balanced on Linux
  weights, so Windows balance is uneven (23 to 40 min) but inside limits. A shard count of 6 stays; weights would only matter if
  `fgctl-upgrade` shares a shard with another `fgctl` file.
