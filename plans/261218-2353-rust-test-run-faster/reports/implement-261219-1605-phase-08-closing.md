# Phase 8 closing note: cap concurrent cargo builds on the machine (p-rqwepjefce)

Worktree `cb13`, branch `plan/cb13`, base origin/main ddf03a9763. Status of the plan and its phases is unchanged
(draft); nothing was pushed or landed.

## Step 1: every fgOS cargo spawn site

| # | caller | how it reaches cargo | compiles | before this phase | after this phase |
|---|---|---|---|---|---|
| 1 | `fgos coding test run` (any session) | `domains/coding/rust/src/test/run.rs` `run_body`: `cargo test --no-fail-fast <scope>` through the spawn port | yes | a suite-sized job (whole workspace, at least 6 crates, or at least 100 Node files) held the `full-suite` lock; a smaller run took nothing; cargo's default job count (all 24 cores) | a suite-sized job holds the `full-suite` lock (seat 0, unchanged); a smaller run's cargo child takes one of 2 build seats beside it (`full-suite-1.lock`, `full-suite-2.lock`), waiting at most 10 minutes, then building without one; every cargo child gets `CARGO_BUILD_JOBS` = cores / 3 (8 here) |
| 2 | land gate: the `tests` check of `fgos coding verify` (`verify.checks`). The land door itself runs no gate since plan 261215-1220 (`packages/git/rust/src/land.rs` `land_gate` only checks dirty paths) | `domains/coding/rust/src/verify.rs` spawns `fgos coding test run --base {base}`, which is row 1 | yes | as row 1 | as row 1 |
| 3 | release check and release run: `release.checks` `fgos coding test run --only rust` (and `--only node`) | `packages/session-host/rust/src/release.rs` `run_checks_in`, which is row 1; the whole check also holds a seat of the run-supervisor gate pool (`release.gate.ceiling`, 1) | yes | gate seat plus row 1 | gate seat plus row 1 |
| 4 | release run stage `cargo build --release --workspace` | the project's `release.stage` recipe, inside the gate seat | yes | gate seat (one per machine), default jobs | unchanged: not a test run, outside the footprint; named below |
| 5 | `scripts/run-tests.mjs` `cargo build --locked --release -p fgos -p fgctl -p fgos-coding -p fgos-node-addon` | the Node runner a row 1 run starts | yes | inside seat 0 when the run is suite-sized, else nothing | unchanged (Node side, being retired) |
| 6 | `cargo fmt --all --check` (verify `fmt`, release check), `cargo fmt --all` (`land.regenerate`) | recipe and config | no | - | - |
| 7 | `fgos worktree targets --reap`: `cargo clean` | `apps/fgos/src/wiring/worktree.rs` | no | - | - |
| 8 | gateway build `cargo build --release` | `apps/fgos/src/wiring/gateway_control.rs` | yes, rare | nothing | unchanged |
| 9 | dev tools: `npm run fgos:dev` (`scripts/run-rust-dev-host.mjs`), `scripts/lib/git-addon-stage.mjs`, `scripts/regenerate-observe-fixtures.mjs` | Node scripts | yes | nothing | unchanged |
| 10 | an agent's own `cargo` in its shell | not an fgOS door | yes | nothing | nothing (criterion 3, row below) |

The three callers the phase names (test run, release check, land gate) all reach cargo through the one spawn in
`run.rs`, so the land gate's spawn site is `run.rs` itself: no file outside the footprint was changed for it.

## What changed (one commit)

- Reused, not added: the `full-suite` queue of `run.rs` (the kernel lock the Node door shares) grows build seats
  beside its lock file. `full_suite_queue(Seat)` answers seat 0 for `Seat::Suite` (unchanged: waits however long,
  says who holds it, refuses when the lock driver is missing) and the first free build seat for `Seat::Build { wait }`.
  The seats are holder-lock kernel locks, so a holder that dies frees its seat at once (the queue's existing liveness
  rule); the same `FGOS_FULL_SUITE_QUEUE=off` and `FGOS_FULL_SUITE_QUEUE_HELD=1` switches skip both. The pool shape
  copies `packages/run-supervisor/rust/src/lanes.rs` (seat files swept with a try lock); that crate is above the
  coding pack's reach, so its code was not imported.
- A smaller run's cargo child takes a build seat for exactly its own build. A build that finds none prints
  `coding test: waiting for a build slot, 2 running (pid ...)`; after `BUILD_SEAT_WAIT` (600 s), or with no lock
  driver, it prints that it builds without one and goes on (fail open). An interrupt while waiting ends the run
  `128+n` without starting cargo.
- Every cargo child gets `CARGO_BUILD_JOBS` = available cores / `CARGO_SLOTS` (3), at least 1, through the spawn
  port's `env`.
- The run line gains `cargoSlotWaitSeconds` (the wait for the seat that covers the cargo child: the suite seat of a
  suite-sized run, else the build seat) and `cargoLoad1m` (`{start, end}`, the machine's 1-minute load around the
  cargo child, `fgos_process::facts::load_average_1m`).
- Proofs: `a_heavy_run_holds_the_full_suite_lock_across_node_and_cargo_and_marks_the_node_child` (the run.rs test
  over the spawn spec) now asserts the job bound in the cargo child's env, that a smaller run takes a build seat and
  a suite-sized run does not, and the two new run line fields. The queue's own test for the new caller is
  `build_seats_admit_cargo_slots_minus_one_builds_beside_a_suite_run_and_a_further_one_fails_open` (real locks in
  child processes: two builds beside a held suite seat, a third waits, says why and fails open after its wait, a
  killed holder's seat is taken at once). `a_red_cargo_run_...` now accepts only a build seat for a smaller run.
- Docs: `docs/how-to/use-fast-test-feedback-commands.md`, the coding pack's `test` description in
  `domains/coding/pack.yaml` and the coding pack paragraph of `docs/platform/component-authority/spec.md` say what the
  queue now caps; changelog fragment `changelog.d/261219-1400-cargo-builds-wait-for-a-slot.md`. The mutation census
  is regenerated for the two changed Rust files.

## Step 2 numbers (`measure-protocol.md` section 7)

| measure | before (24 jobs) | after (8 jobs) |
|---|---|---|
| `ws` alone, median of 3, wall s | 209.5 | 200.8 (-4 %, inside the spread) |
| `ws` alone, CPU-s | 155.0 | 145.0 |
| `ws` alone, 1-minute load at the end | 46-63 | 24-34 |
| `ws` beside a narrow build, wall s (2 pairs) | 252.3, 261.0 | 224.7, 233.5 (about -11 %) |
| narrow build beside `ws`, wall s (2 pairs; about 15 s quiet) | 93.2, 233.8 | 16.4, 18.7 |
| slot wait | 0 (plain cargo, not the queue) | 0 |

Criterion 2: wall improves under contention and is no worse alone, so the phase stays. The numbers 3 slots and 8
jobs were checked, not tuned: other splits were not measured.

## Acceptance criteria

1. [core] Met. Rows 1-3 of the table take a seat of the one `full-suite` queue (seat 0 or a build seat) and run with
   `CARGO_BUILD_JOBS` bounded; proofs named above.
2. [core] Met. Run line fields added; before and after recorded in `measure-protocol.md` section 7. Load at start and
   end is recorded per repeat. Phase 9's per-crate builds did not overlap a start (`pgrep -c rustc` = 0 at every
   start); the repeats mostly waited for the previous repeat's own load to decay.
3. [debt-ok] Not done here by design: agents' raw `cargo` stays outside the cap. Proposed backlog row in the final
   report of this phase (not opened).

## Gates (worktree `cb13`)

- `cargo fmt --all --check`: green.
- `cargo clippy -p fgos-coding --all-targets -- -D warnings`: green.
- `cargo test -p fgos-coding --no-fail-fast`: green (lib 100, `all` 154).
- `node scripts/git-one-door-scan.mjs --root .`: 0 undeclared sites; census regenerated for `run.rs` and
  `test_run.rs`. `node --test test/setup/git-mutation-census.test.mjs test/git/e3-census.test.mjs
  test/githooks/census-drift.test.mjs`: 15 of 15 pass.
- `fgos coding plan check --dir /home/vantt/projects/forgent <worktree plan dir>`: ok.

## Follow-ups (not done, need a choice or another footprint)

- `packages/holder-lock/contracts/lock-registry.v1.json`: the `full-suite` row's note still names only the queue lock;
  it should name the build seats `full-suite-<k>.lock` beside it (outside this phase's footprint).
- Row 4 (`release.stage` `cargo build --release --workspace`) builds with all cores inside the gate seat; giving it
  the same job bound is a recipe change in `.fgos/config.yaml` (`CARGO_BUILD_JOBS` through an `env` word), a shared
  configuration change left to the owner of the recipe.
- The seat count and job count are constants in `run.rs`; a project setting would need a config key in
  `core/config-standard` and `core/config-schema`. Not added: no evidence yet that another machine needs other values.
