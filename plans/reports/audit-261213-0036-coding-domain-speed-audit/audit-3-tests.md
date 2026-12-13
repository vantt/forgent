# Audit 3: why tests make fgOS work slow (2026-12-13)

Scope: `npm test`, `cargo test --workspace`, the affected-test selector, sharding and parallelism, build cost, and what a phase or worker runs. Read-only. Machine load was 36 on 24 cores at audit time (another run was active), so I did not run new suite timings. The numbers below come from records already on disk (`.fgos/runtime/*`, `~/.cache/clean-verify-261211/`, CI) plus selector simulations, which are cheap and read-only.

## 1. Current size and wall time

| Measure | Value | Source |
|---|---|---|
| Node test files | 505 | `find test -name '*.test.mjs'` |
| Node `test()`/`it()` calls (static) | 6035; the runner reported 6533 cases on 12-11 | `git grep`; `~/.cache/clean-verify-261211/npm.log` |
| Rust `#[test]` (static) | 6272; 5792 passed in the 12-11 clean run | `git grep`; `clean-verify-261211/cargo.log` |
| Cargo workspace | 40 crates, **360 integration-test targets** (fgos-config 34, event-store 32, fgos 32, run-supervisor 31, git 24) | `cargo metadata` |
| `npm test`, quiet machine (12-10, `e9340eeb`) | **461 s wall, 5469 s CPU** | `.fgos/runtime/test-suite-last-run.json` |
| `npm test`, under load (12-11 clean verify) | **1011 s wall, 5833 s CPU**, 62 failed | `clean-verify-261211/npm.log` suite line |
| Baseline (`1f90a0b66`, 11-26) | 603 s wall, 4756 s CPU; CPU per `test()` is up 22% since then (781 to 952 ms) | `test/suite-baseline.json`, npm.log warning |
| `cargo test --workspace` (12-11, clean target) | test-profile build **7 min 53 s**, then 473 test binaries run **one after another**: their times add up to **1563 s (26 min)**. One binary, `packages/supervision/rust/tests/land.rs` (164 tests, real bare remote + clone), takes **651 s** alone | `clean-verify-261211/cargo.log` |
| Full local proof (L5 q5: npm + cargo) | about **17-35 min npm + about 34 min cargo**, roughly 50-70 min per full verify | above |
| CI `ci.yml` | 5 duration-balanced shards of 15-21 min each, about 30 min per run. **54 of the last 60 runs failed and 6 were cancelled: no green run.** The `cargo (workspace)` job dies at clippy after 0.7 min (`fgos-session-host` test "release": complex type; `fgos-git`: too many arguments), so `cargo test --workspace` never runs in CI | `gh run list/view` |

Fixed overhead before any test runs (`scripts/run-tests.mjs`):
- Every run does three cargo builds: a debug addon (`ensureGitAddon`, `scripts/lib/git-addon-stage.mjs:120`), a debug host (`ensureHostBin`, `:285`), and for the full run a **release** build of `fgos`, `fgctl` and the addon (`ensureReleaseArtifacts`, `run-tests.mjs:45`, called from `queueAfterStaging:1095`).
- A full run takes a **machine-wide one-at-a-time queue** (`scripts/lib/full-suite-queue.mjs`, poll every 2 s). Two leads or workers that both run `npm test` wait in line.
- Friction `shared-cargo-target-rebuild-per-worktree` (p4d-test-gov, 12-12): the shared cargo target gets rebuilt for each parallel worktree. One single-file run took **3 min 41 s for a 39 s test file**, and once waited 3 min on the build lock.
- Land candidates get their own cargo target, one per checkout name (`packages/supervision/rust/src/land.rs:934` `candidate_cargo_target`). A new worktree therefore starts from a cold build. Friction `disk-full-from-worktree-builds`: 46 GB in one worktree, the disk reached 100% on 11-26, and the owner deleted 22 GB by hand on 12-12.

## 2. Slowest files and why

CPU by folder in the last full run: cli 1222 s, rust-host 871 s, runner 843 s, workflow 331 s, e2e 321 s. The top 10 files hold 19% of CPU, the top 50 hold 53%, and 325 files take under 5 s each.

| File | CPU s | Why |
|---|---|---|
| `test/rust-host/closing-block.test.mjs` | 253.5 | 8 tests, each a full `fgctl init` from a staged release tree (29 fgctl/exec calls). Intermittent (row `p-5ltd7wkj7v`). Was 102 s at baseline |
| `test/cli/fgos-return.test.mjs` | 145.8 | 57 tests, each spawning the CLI against a git repo and store. No use-case seam exists: the Work verbs live inline in `bin/fgos.mjs` (plan 261020-1757, row S-2) |
| `test/e2e/runner-loop.test.mjs` | 107.6 | real runner loop with processes |
| `test/rust-host/fgctl-init-download-sources.test.mjs` | 92.3 | fgctl init runs |
| `test/architecture.test.mjs` | 74.4 | static scans. It runs at **every return and every merge** (`invariantChecks`, `.fgos/config.yaml:289`) and in every land gate |
| `test/direct/fgos-merge.test.mjs` | 72.7 | real merges |
| runner/loop*, fanout, spawn-worker, operation-choice | 52-66 each | spawned workers and real git |
| Rust `tests/land.rs` | 651 wall | 164 tests against a real bare remote, 208 git calls in the source |

Structural causes (from the prior report `plans/reports/research-261026-0010-test-suite-growth-and-slowdown-causes.md`, still valid):
- Each store operation is many contained git processes. One trivial test spawns 37 git and 32 bwrap processes. Each bwrap call costs about 14 ms of wall and 4.5 ms of CPU under 24-way load. Estimated at 150k-250k contained calls per suite run.
- Static counts in Node tests: 655 git init/initRepo calls, 1700 spawn/exec sites, 346 CLI/host spawn helpers, 137 setTimeout/sleep calls. In Rust: 339 `thread::sleep`/tokio sleeps and 136 `Command::new("git")` in tests.
- Rust: 360 separate integration binaries. Each `fgos` test binary links the whole host, which inflates both link time and disk. `cargo test` runs these binaries one by one.

## 3. How much of the suite does a change need? The selector

`scripts/test-affected.mjs` exists, added about 12-10 (`77019c291b` retired the hand-written selector). It works from a measured dependency map, `.fgos/runtime/test-deps.json` (5.3 MB, built 12-11 08:37).

Who uses it:
- **The release check uses it.** `.fgos/config.yaml` `release.checks` runs `test-affected run --only node -- --test-concurrency=6` and then `--only rust`. A lead's closing gate `fgos release check --worktree` therefore runs it.
- **The land gate does not use it.** `land.gates` runs 7 fixed files (about 98 s CPU, mostly architecture), plus the tests the lead names with `--test`, plus `cargo test {crates}` (the changed crates only, with no reverse dependents).
- **Workers and phases do not use it.** Of the 385 phase files in the December plans, **72 name `npm test`, 36 name `cargo test --workspace`, and 0 name `test-affected`**. `domains/coding/task-specs/implement-item.md:22` sets the default verify to `npm test`. `fgos return` re-runs the verify each time: 224-386 s per return (`return-mechanics.md:6`).

Recorded runs (only 2, both 12-11, both red) are in `.fgos/runtime/test-affected-runs.jsonl`:
- 392 of 505 selected, 331 run, 61 deferred. **Node took 2322 s (38.7 min)**, slower than a whole `npm test` (461-1011 s), because the release recipe forces `--test-concurrency=6` where the default is about 23. The cap is a memory guard (a gate peaked at 12 GB and was OOM-killed, see `.fgos/config.yaml` supervisorScope).
- Cargo took 1009 s, exit 101.

Precision. I simulated `plan()` on the last 40 code commits, one commit at a time, against the live map:
- Median **377 selected, 308 run out of 505 (75% / 61%)**. 34 of the 40 commits selected 376 files or more.
- Any Rust change selects about 377 files, **even a change to a Rust test-only file** (`apps/fgos/tests/backlog_door_schema.rs` selects 377 Node files; `packages/git/rust/tests/land.rs` selects 377 files and 19 crates).
- Reasons behind those selections:
  - 212-230 files: "uses rust:fgos, which a Rust change rebuilds". Every Node test that spawns the host is selected, and almost every crate is linked into `fgos`.
  - 141 files: "reads apps/fgos/" or "reads packages/<crate>/rust/". This is an artifact of the measurement, not a real dependency. The harness's `gitAddonSourceDigest` (`scripts/lib/git-addon-stage.mjs:16`) walks every workspace member directory to fingerprint the addon, so every test process that stages the addon records a read of every crate directory.
  - A Rust change under `tests/` is treated as a change to the crate artifact (`changedCrateDirs`/`affectedCrates`, `scripts/test-affected.mjs:47`).
- JS-only changes still select 163-220 files. For example, `src/cli/command-registry.mjs` selects 203, because the importer closure reaches `bin/fgos.mjs` (a 5000-line monolith) and 178 tests read that file.
- Docs-only changes select 8. Changes to test files only select 8.

Recall: one audit so far (`test-affected-audit.jsonl`, 12-11) found 0 misses among 41 failing files, with 424 selected. Recall looks fine, but the evidence is thin (n=1). Precision is the problem: the selector saves only about 25-40% of files, and with concurrency 6 it is slower than the full suite.

## 4. Flakiness and known red

- In the 12-11 full run, 62 tests failed in 27 files. **61 passed when each file ran alone** (triage `plans/reports/triage-261212-0244-npm-red-triage.md`). The full run had `/` at 100%, load 8-13, and no host binary. The causes are environment and load, not code.
- `closing-block`: intermittent. It failed 2 times out of 5 runs, the cause is unknown, and a bisect gave a false positive.
- Rust: `gateway_control.rs` "Text file busy" under `cargo test --workspace` (friction `flaky-test`). `head_request.rs` depends on a live `head:secretary-miu` session and `mailbox frame.rs` had a stale count (friction `red-on-main-test`). A separate integration log (`~/.cache/integration-cargo-test2-261211.log`) shows **677 of 4554 Rust tests failing** in a confined or loaded environment.
- Cost of a red gate: about 35 min per red gate and up to six red gates a night (`plans/261208-1033-full-gate-green-under-load/plan.md:226`). A land was refused 35 min into its gates for `cargo fmt` (later moved to the front of the gates). Triaging one red full run took many hours (bisect, isolated reruns, deleting 22 GB of disk by hand).
- The selector already reruns failures once (it reruns 10 files or fewer and records them as `rerun.flaky`). `npm test` and the land gate do not.
- CI has been red on every recent run, so it gives no "main is green" signal. Every agent re-proves the suite locally instead.

## 5. Top 5 fixes (better, not bigger: all inside existing doors)

1. **Make the selector precise** (`scripts/lib/test-dep-recorder.mjs`, `test-affected.mjs`):
   - (a) Do not record the harness's addon-digest walk and staging reads as test dependencies.
   - (b) Do not count a crate's `tests/`, `benches/` and `examples/` files as an artifact change.
   - (c) Record the modules a test actually loaded, rather than the importer closure through `bin/fgos.mjs`.
   - Expected gain: test-only Rust changes go from 377 files to about 0-20 (the crate's own `cargo test -p`). Rust source changes drop by the 141 artifact files, to about 230. JS changes go from about 200 to tens.
2. **Put the selector into the phase and worker verify, and fix the release check's concurrency.**
   - Change the `implement-item` default verify and the plan-contract template from `npm test`/`cargo test --workspace` to `test-affected run`. Keep the full suite only at the release run on the trunk tip (it is already the check of record).
   - Set the release check's `--test-concurrency` from the measured memory, or fix the memory hogs, instead of a fixed 6.
   - Expected gain: per phase, from about 50-70 min (full npm plus cargo) to about 5-15 min. The release-check node step goes from 39 min to about 8-10 min at default concurrency.
3. **Rust test layout and runner.**
   - Merge each crate's integration tests into one binary (`tests/it/main.rs` with modules): 360 binaries become about 40, which cuts link time and disk a lot (each fgos binary links the host).
   - Run the binaries in parallel: cargo-nextest, or the runner launching `cargo test -p` per crate concurrently.
   - Split or shrink `land.rs` (651 s).
   - Expected gain: `cargo test --workspace` from about 34 min to about 12-15 min. This is an estimate, bounded by the largest binary.
4. **One build, a warm target, no cold land candidates.**
   - Build the release artifacts only when a release-tree test is selected. The chosen-file path already does this; the full run does not.
   - Seed a land candidate's target from the main land target, by reflink or copy, instead of starting cold.
   - Give each worktree its own target directory under one cache so worktrees stop thrashing each other.
   - Expected gain: removes 10-30 s to 3 min of rebuild from each single-file run, about 8 min of cold build from each new candidate or worktree, and the disk-full incidents.
5. **Fix load-flaky tests and make CI green, then trust it.**
   - Fix the 2 clippy errors so `cargo (workspace)` runs again.
   - Fix or bound `closing-block`, gateway_control "Text file busy" and the live-session `head_request` test.
   - Add the existing rerun-once policy to `npm test`'s failed-file list.
   - Expected gain: removes the 35-min red-gate reruns (up to 6 a night) and the multi-hour triage. A green CI also lets leads rely on "main is green" instead of re-running the full suite locally.

Further work, not in the top 5: the per-call product cost of contained git (OPC Phase B / call-count cut; about 10-16% of suite CPU), and plan 261020-1757 phase 4 (the slow-file extraction, of which `fgos-return` needs the Work-verb use-case seam).

Mission note: most of this test cost falls on fgOS's own development (mission #3). Fixes 1, 2 and 4 also change mechanisms that other projects get (`release.checks`, `land.gates`, the land candidate target), so they serve mission #1 as well.

## Unresolved

- Land gate wall-time records: I found no per-gate duration store. The land candidate cold-build cost is inferred from code and friction, not measured.
- Whether `tests/land.rs` serializes internally (a lock) or is simply heavy. Its 651 s against 164 tests suggests serialization; this was not checked.
