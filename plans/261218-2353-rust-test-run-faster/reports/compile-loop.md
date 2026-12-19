# Compile loop: what `cargo check` saves against `cargo test --no-run` (phase 9, p-rqwepjefce)

Owner of the numbers: the lead of plan `261218-2353-rust-test-run-faster` until the plan is `done`, then the runner
area owner (the same owner as `measure-protocol.md`). The ladder in
`domains/coding/instructions/coding-verification-discipline.md` cites these numbers; a later measurement that changes
them updates both.

## 1. How it was measured

Run on 2026-12-19 from worktree `cl13` (base `f061d5da6a`), 24 cores, the same machine as `measure-protocol.md`.

- Environment: `CARGO_INCREMENTAL=0` (as the phase asks, so an edit pays a full recompile of the edited crate),
  `TMPDIR=/var/tmp/cl13`, the dev profile of the root `Cargo.toml` as it stands.
- Each arm starts in a fresh, empty `CARGO_TARGET_DIR` (one per arm and crate, deleted after the arm). The first run of
  an arm is its cold cost: every dependency compiled for that command's output kind (metadata only for `check` and
  `clippy`, full code for `test --no-run`).
- Inner loop: in the same directory, three times, append one comment line to a leaf file of the crate and run the arm
  again. The leaf files: `packages/identity/rust/src/text.rs` and
  `packages/execution/engine/src/accounts/time.rs`. The edits were reverted after each arm.
- Check then test: in the `test --no-run` directory, one unmeasured `check --all-targets` primes the check products,
  then three times: one edit, `check -p <c> --all-targets`, then `test -p <c> --no-run`.
- CPU-s is user+sys of the cargo child tree (`/usr/bin/time %U %S`), as in `measure-protocol.md` rule 6. Wall is shown
  for reading only. The load and the queue were not waited for (deviation from protocol rule 4): another agent was
  running a 23-crate `cargo test` on the machine. CPU-s is the comparable figure under contention; wall is not.
- One run per cold arm, three per inner-loop arm (deviation from rule 5's three repeats of everything: the cold arms
  are the less important number and each costs a full dependency build on an 85 % full disk). The inner-loop number is
  the median of three.

Crates: `fgos-identity` (small: 19 source files, a few workspace dependencies) and `fgos-execution-engine` (the size the
phase names: it is on the workspace critical path in `measure-protocol.md` section 2).

## 2. Numbers

### `fgos-identity` (14:33-14:35 +07, 1-minute load 2.4 at start, 13.5 at end; 1 to 9 other `rustc` processes running)

| arm | cold CPU-s | cold wall s | after a one-line edit, CPU-s (3 runs) | median CPU-s | median wall s |
|---|---|---|---|---|---|
| `cargo check -p fgos-identity` | 15.6 | 5.7 | 0.5 / 0.5 / 0.6 | **0.5** | 0.5 |
| `cargo check -p fgos-identity --all-targets` | 16.5 | 5.9 | 2.5 / 2.1 / 1.9 | **2.1** | 0.8 |
| `cargo clippy -p fgos-identity --all-targets` | 17.8 | 6.9 | 2.0 / 2.0 / 2.2 | **2.0** | 1.0 |
| `cargo test -p fgos-identity --no-run` | 39.7 | 16.4 | 13.8 / 12.3 / 12.7 | **12.7** | 4.8 |
| edit, `check --all-targets`, then `test --no-run` | | | 13.6 / 13.5 / 13.9 | **13.6** | 2.9 |

### `fgos-execution-engine` (14:35-14:39 +07, 1-minute load 11.5 at start, 6.6 at end; no other `rustc` seen at the end of a run)

| arm | cold CPU-s | cold wall s | after a one-line edit, CPU-s (3 runs) | median CPU-s | median wall s |
|---|---|---|---|---|---|
| `cargo check -p fgos-execution-engine` | 39.0 | 30.4 | 2.1 / 2.1 / 2.1 | **2.1** | 2.1 |
| `cargo check -p fgos-execution-engine --all-targets` | 47.5 | 12.7 | 5.6 / 5.5 / 5.5 | **5.5** | 3.0 |
| `cargo clippy -p fgos-execution-engine --all-targets` | 47.4 | 13.8 | 6.2 / 6.2 / 6.3 | **6.2** | 3.7 |
| `cargo test -p fgos-execution-engine --no-run` | 109.8 | 22.5 | 24.0 / 23.5 / 23.3 | **23.5** | 5.8 |
| edit, `check --all-targets`, then `test --no-run` | | | 28.7 / 29.4 / 29.7 | **29.4** | 8.8 |

The cold `check -p fgos-execution-engine` wall (30.4 s) is larger than the `--all-targets` one because it ran first,
while the load was highest; its CPU-s is in line.

## 3. What the numbers say

1. **The saving is far above the 30 % bar the phase set.** After a one-line edit, against `test --no-run` of the same
   crate:

   | crate | `check` | `check --all-targets` | `clippy --all-targets` |
   |---|---|---|---|
   | `fgos-identity` | 0.5 vs 12.7 CPU-s: **-96 %** | 2.1: **-83 %** | 2.0: -84 % |
   | `fgos-execution-engine` | 2.1 vs 23.5 CPU-s: **-91 %** | 5.5: **-77 %** | 6.2: -74 % |

   Cold (a fresh directory, every dependency built): `check` saves 61 % (identity) and 64 % (engine), and
   `check --all-targets` 58 % and 57 %. The ladder therefore claims the saving.
2. **Check and test do not share compile products.** An edit followed by both costs more than `test --no-run` alone:
   +7 % on identity (13.6 vs 12.7 CPU-s) and +25 % on engine (29.4 vs 23.5). So running both per edit is worse than
   either; the rule is "check while editing, test once when done".
3. **Clippy costs about what `check --all-targets` costs** (it is a check with lints), so once before hand-over is cheap.
4. The cost of `test --no-run` after an edit is mostly code generation and linking of the crate's test binaries, which
   are large (`measure-protocol.md` section 3: test executables average about 89 MB). That is also the disk write that
   made the workspace build disk bound, so `check` saves disk writes as well as CPU.
