# Handover to fg-server2, 2026-12-30

The owner moved this plan from fg-server to fg-server2 before anything of it reached main. Everything is on the branch
`faster-verify-by-better-test-selection/plan`. Full history and reasons: `lead-notebook.md` beside this file.

## State

| Phase | State |
|---|---|
| 1 | Done: reviewed, proven on the host at 100e3537ad (669 tests), merged |
| 2 | Code complete, every review finding closed (last tip of code: 0b205f17fa). `cargo test -p fgos-coding` 114 + 200 green. NOT proven: no `fgos coding verify` has ended on this branch. Config tests, the authority check and the execution-engine tests were never shown green on a host |
| 3 | Scripts reviewed (`tracing/`), the owner's start script `units/measure-tracing.sh` is not. Measuring NOT done: about a quarter, on an overloaded machine; do it again from zero |
| 4 to 12 | Not started. 5 and 6 need only 2; 4 needs 2 and 3; 11 needs 1, and should not run beside the measuring |

## First steps

1. Merge `origin/main`, then `fgos coding verify --base main` on the plan branch. It runs the whole workspace, because
   Cargo.lock changed. A red that main has too is not ours; name it and give it an owner.
2. When it passes, consider landing phases 1 to 3 at once. Why: every later unit's verify compares with main, so until the
   Cargo.lock change is on main each one chooses the whole workspace and hits the 35-minute limit (it did three times). Against
   it: the plan says one land for all code. Phases 1 and 2 are meant to change no selection and still speak the old forms.
3. Measure phase 3 on an idle machine, outside any sandbox:
   `W=<worktree of this branch> bash plans/261229-2303-faster-verify-by-better-test-selection/reports/units/measure-tracing.sh`.
   W has a default path of fg-server, so always set it. Log: `$W/.fgos/runtime/tracing-measure/run.log`. It waits for 45 GiB
   free, builds into its own directory there (about 20 GB; delete it afterwards) and can be started again at any time.
   Then `node .../reports/tracing/summarize.mjs --data-dir $W/.fgos/runtime/tracing-measure`, and commit result.md.

## Partial measurements (fg-server, load 8 to 55; hints, not decisions)

- Red only when traced: `fgos-coding::test::all` (two queue tests of test_run), `fgos-git::test::all` (land_crash_matrix,
  recovery_matrix: they trace by themselves; also 90 s plain against 360 s traced and 5 GB of logs). Once each, perhaps chance:
  `fgos-fgosd::test::parts`, `fgos-execution-engine::test::unit_run`, `fgos-git::lib` (many tests at once in one run).
- Slower than the 20% and 5 s rule in most rounds: `fgos-checkout::test::all`, `fgos-execution-engine::test::unit_run`.
- `fgos-distribution::test::daemon_install` was green on the shared build directory (110 to 170 s) and red in all four rounds,
  plain too, in a directory of its own (6 s). Look into this before trusting its row: `cargo test --no-run` probably does not
  build a program it starts (not checked).

## Traps already paid for

- Worktrees share one cargo target directory and built files of two worktrees have the same names there: one build replaces the
  other's. Anything that keeps a built binary between two steps needs its own CARGO_TARGET_DIR. Phase 4: read `.d` files only
  from this run's build. Phase 11: same for the census.
- A `code:implement` seat (Claude) cannot move or delete files. Send moves and deletions as `code:refactor`. Phases 7, 8 and 10
  delete files.
- The runner commits before it runs a unit's verify: what a verify writes in the worktree is never committed.
- A lead inside the sandbox cannot use `fgos run --unit` or `--verify`; phase 11's census as written needs someone outside.
- `fgos coding test run` in a worker's terminal pane exits 2 on the Node side; workers put it down to run-tests.mjs line 170
  calling the spec reporter when stdout is a terminal. Not reproduced by the lead. Phase 5 owns the file.
- `fgos can-i` allows some argv that the door then refuses, or that do not exist (`ticket cancel`).
- The disk of fg-server filled up during this work. Each phase worktree takes 5 to 14 GB; remove it once merged.

## Owed

- Phase 7 creates store.rs: add its path to packages/component-authority/model/doors/sql-on-store-data.yaml then (the model
  refuses a path that does not exist) and regenerate docs/platform/component-boundary.md, which is outside the plan's footprint:
  widen first.
- docs/platform/component-authority/spec.md:357 names the old adapter paths (phase 12).
- `missingJudged` on the report line is new beside the plan's text: decision in units/brief-phase-02-fix-2.txt.
- Asked by head:supervisor-forgent on fg-server2: for a `land --paths` on fg-server, its step times. No such land happened here.

## Left on fg-server

Worktrees p02, p03 and plan of this plan, and four open cases; nothing in them is needed. Worktree p02 cannot be removed by the
door (`worktree-worker-state-preserved`).
