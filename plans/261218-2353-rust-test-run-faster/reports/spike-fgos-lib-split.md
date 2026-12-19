# Spike: split apps/fgos into lib plus bin (phase 6, p-rqwepjefce)

Verdict: **do not split.** The split saves no CPU-s. On the workspace compile it cost +6 and +39 CPU-s in two
alternating pairs, and it adds about 1 GB of fgos-crate output per build. The criterion 8 threshold (more than 400 CPU-s
saved) cannot be reached by any change: the whole `ws` compile costs about 300 real CPU-s (measure-protocol.md §3).
Criterion 8 (debt-ok) is met by this report. No follow-up row is opened for the move.

## 1. What was built

A throw-away split, never committed. It was applied in the worktree only while measuring and then reverted.

- `apps/fgos/src/lib.rs`: the former `main.rs`, unchanged apart from three edits: `pub mod wiring`, `pub fn main`, and
  the doc line. The crate root moves, so every `crate::active_payload_root` and `crate::exit_codes` path still
  resolves without an edit.
- `apps/fgos/src/main.rs`: `fn main() { fgos::main() }`. In `Cargo.toml`, `[[bin]] name = "fgos"` with `test = false`,
  because the lib test now holds the unit tests.
- The 7 test files that `#[path]`-include wiring sources now name them with `use fgos::wiring::<module>;` (`all.rs`,
  `portfolio.rs`, `backlog_door.rs`, `backlog_add.rs`, `backlog_checkpoint.rs`, `session_write_publish.rs`,
  `migrate_portfolio.rs`).
- One visibility change: `wiring::portfolio::backlog_index` goes from `pub(super)` to `pub`, because
  `tests/backlog_checkpoint.rs` calls it. Otherwise the split compiled at once. Some imports became unused warnings
  (modules that were only needed as `super::` siblings).
- The split was compiled (`cargo test --workspace --no-run`, exit 0), but its tests were not run. The spike measures
  only the compile.

## 2. Protocol and its deviations

The protocol is `reports/measure-protocol.md`: the `ws` arm and `touch packages/process/rust/src/lib.rs` before each
repeat. CPU-s means user+sys of the cargo child tree. Also recorded: machine CPU-s, bytes written (sectors-written
delta, read as approximate) and `--timings`. Tree: base 3ad320c43c. That is before phases 2 and 3 landed, and both
arms use the same tree. `CARGO_INCREMENTAL` was unset, as in the protocol.

Deviations, all forced by the machine. Two other agents built the whole time, the disk was 81 % full and swap was full:

1. **Queue gate.** The protocol waits for a 1-minute load of 4 or less. That never happened in 45 minutes (06:58 to
   07:30) with two other agents building. The gate became cooperative: start only when no other agent's `cargo
   test|build|clippy` is running and the 1-minute load is 6 or less. For the third pair it was relaxed to 20 or less,
   and that pair still never started in 60 minutes (load went up to 430).
2. **Alternating pairs instead of three repeats per arm.** Base and split ran in turns (base r1, split r1, base r2,
   split r2), so drift and contention fall on both arms. **Only 2 pairs exist for `ws`.** Other agents still started
   builds while a repeat was running (the load rose to 55-115 during each repeat), so wall time is noisy. The
   own-CPU-s figure does not include other agents' processes.
3. A narrow arm `app` (3 pairs) was added: touch only the crate root (`main.rs` for base, `lib.rs` for split), so
   only fgos units rebuild. This is the developer's edit-and-compile loop.

## 3. Numbers (2026-12-19, +07; 24 cores; load is the 1-minute average at the start and end of each run)

### `ws`: `cargo test --workspace --no-run`, fgos-process touched

| run | start | wall s | CPU-s (user+sys) | machine CPU-s (all agents) | written GB | load start / end |
|---|---|---|---|---|---|---|
| base r1 | 08:21:00 | 640.6 | 306.2 | 568 | 21.7 | 4.8 / 25.4 |
| split r1 | 08:36:50 | 795.2 | 345.0 | 570 | 25.4 | 5.6 / 81.8 |
| base r2 | 08:53:47 | 609.7 | 303.7 | 519 | 19.7 | 4.6 / 54.8 |
| split r2 | 09:07:25 | 582.9 | 310.0 | 474 | 19.7 | 5.1 / 77.6 |
| **delta split - base** | | r1 +154.6, r2 -26.8 | **r1 +38.8, r2 +6.3** | | r1 +3.7, r2 0.0 | |

Base CPU-s (306, 304) matches the phase 1 baseline (median 303.2), so the arm is the same build shape.

Size of the fgos crate's outputs per build (test executables and bins, from the target directory after r1):
**base 3.68 GB, split 4.52 GB plus a 0.20 GB `libfgos.rlib`, so +1.04 GB per build.** Every test binary that used to
compile only the wiring modules it named now links the lib and grows: `all` 346 to 433 MB, `portfolio` 160 to 369,
`backlog_door` 251 to 409, `backlog_checkpoint` 278 to 419, `session_write_publish` 273 to 415, `backlog_add` 368 to
472. The bin and its test unit are unchanged (562 and 527 MB). On a disk-bound build this goes the wrong way.

Timing shape (seconds from build start, `--timings`):

| run | fgos lib | integration tests and bin start | last unit | build end |
|---|---|---|---|---|
| base r1 | (none) | 385 (when every dep's rlib is ready, after the engine lib) | `fgos` bin 386+198 | 584 |
| base r2 | (none) | 386 | `fgos` bin test 386+221 | 607 |
| split r1 | 316 to 607 | 607 (they wait for the whole lib) | `fgos` lib test 518+273 | 791 |
| split r2 | 25 to 437 | 437 | `fgos` lib test 363+218 | 580 |

The split changes the shape and not the length. The lib starts early, on its dependencies' metadata (pipelining).
Every integration test binary and the bin must then wait for the whole lib before they link, which adds a serial
step. The lib test unit, the old bin test unit under a new name, stays the last unit. Here, as in phase 1, the unit
durations are mostly time spent waiting for the disk.

### `app`: only the fgos crate root touched (the edit-and-compile loop)

| run | start | wall s | CPU-s | written GB | load start / end |
|---|---|---|---|---|---|
| base r1 / split r1 | 07:42:39 / 07:48:46 | 146.0 / 55.2 | 46.6 / 53.4 | 5.9 / 1.8 | 4.4 / 150 ; 5.8 / 25.5 |
| base r2 / split r2 | 07:56:06 / 08:11:36 | 12.7 / 26.1 | 44.4 / 51.8 | 1.2 / 0.8 | 5.1 / 5.3 ; 5.9 / 10.2 |
| base r3 / split r3 | 08:15:06 / 08:16:14 | 21.5 / 81.9 | 44.2 / 55.4 | 1.2 / 3.0 | 5.3 / 7.5 ; 5.2 / 38.0 |
| **median** | | **21.5 / 55.2** | **44.4 / 53.4** | **1.2 / 1.8** | |

In the base, an edit outside the `#[path]`-included modules rebuilds only the bin and its test unit. The integration
tests take 0-2 s each because their sources did not change. In the split, every edit rebuilds the lib, the lib test,
the bin and all 12 integration test binaries (plus 4 Windows-only stubs), because all of them link the lib. Base r1 is high because it was the
first run after switching variants under load.

## 4. Why the estimate was wrong in the plan's favour

The plan's estimate of "250-350 CPU-s saved, about 3 %" was computed in `--timings` unit-seconds. Phase 1 showed those
are mostly time spent waiting for the disk, not CPU (measure-protocol.md §3.2). The `#[path]` duplication the split
removes is real but small. Seven of the 12 integration test binaries recompile 1-6 wiring modules: portfolio (2425 lines),
backlog_checkpoint (3318), backlog_door (1452), migrate (1346), and smaller ones. That is about 9k of the crate's 100k
lines, a few real CPU-s. Linking the whole lib into every test binary costs more than that in bytes and serial wait.

A side finding, not acted on: the `#[path]` includes also compile and run an included module's own `#[cfg(test)]`
tests in every binary that includes it. For example, `session_write_publish.rs:611` runs in the bin test, in
`backlog_checkpoint` and in `session_write_publish`. Those are duplicate runs of the same tests, costing seconds and
not a correctness problem.

## 5. Go / no-go

| question | answer |
|---|---|
| More than 400 CPU-s saved on the protocol? | **No.** Measured +6.3 and +38.8 CPU-s, that is, a cost. Unreachable in any case: the whole `ws` build is about 300 CPU-s. |
| Wall or bytes saved instead (the real bound)? | **No.** +1.04 GB of output per build. Wall is mixed (+155 s and -27 s) and within the contention noise. The structure adds a serial lib step before every fgos test binary. |
| Edit loop inside apps/fgos? | **Worse.** Median 21.5 s becomes 55.2 s, and 44.4 CPU-s becomes 53.4, because every edit rebuilds all 12 integration test binaries. |
| Follow-up row for the move? | **None.** The split would be reconsidered only for a reason other than compile speed (for example, `apps/fgos-gateway/src/remote_invocation.rs` mirrors the composition root and could call it as a lib), with the compile cost above accepted. |

Touch list a real move would carry (checked in the tree at 3ad320c43c, so it does not have to be rediscovered):
`scripts/git/p-release-checks.sh:51` (`--bin fgos doctor::` becomes `--lib`); `domains/coding/rust/src/test/cargo.rs:327`
(the selector fixture path `apps/fgos/src/main.rs`); `test/cli/first-run-guide.test.mjs:21` and
`test/cli/exit-code-table.test.mjs:25` (they read `main.rs`, where `GET_STARTED` and the exit table would no longer
be); the main checkout's `.fgos/config.yaml:547` (a rule path list); `packages/component-authority/model/doors/no-node-from-native-packaging.yaml:11`
(and its authority count); also, beyond the phase's list: `packages/git/contracts/mutation-census.v1.json:30` (a
content hash of `main.rs`), `packages/human-gate/rust/tests/risk.rs:145`, `test/distribution/native-addon.test.mjs:107,111,277`
(fixtures write `main.rs`), and the comment in `apps/fgos-gateway/src/remote_invocation.rs:29`. Not needed:
`crate::active_payload_root` and `crate::exit_codes` resolve unchanged once the root moves.

## 6. For phase 4 (gate env)

- The fgos crate alone writes about 3.7 GB of executables per `ws` build: 14 of 33-560 MB (bin, bin test, 12 integration tests), mostly debug
  info. `debug = "line-tables-only"` attacks exactly these bytes. Record the target-dir size of the fgos executables per
  arm next to written GB; the sectors-written delta misses writeback after the window (split r2 showed the same 19.7 GB
  as base r2 although its files are 1 GB larger).
- The protocol's load gate of 4 or less is not reachable while other agents build. Alternate the arms (A B A B), record
  own CPU-s against machine CPU-s to see contention, and gate on "no other cargo running" instead of the load. Even
  that gate waited more than 60 minutes for a free slot on 2026-12-19 from 09:20.
- In base, the `fgos` bin and its test unit start only when every dependency's full rlib is ready (about 386 s, after
  the engine lib). They are on the critical path because of the engine lib (phase 5), not because of their own size.
- With `CARGO_INCREMENTAL` unset, an fgos-only rebuild costs about 44 real CPU-s. Turning incremental off in the gate
  will not change the edit loop measured here, but it will change what a dev run and a gate run share in one target
  dir (the plan's alternation risk).
