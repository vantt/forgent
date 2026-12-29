# Phase 8: tests that hold side by side, and the measurements

Capability: `code:test`. Implements D9, P18 and row p-4kherrsc7g. Criteria 15 and 16 (numbers).

## Inputs

- The plan branch with phases 1 to 7. `.config/nextest.toml`. Known case: `eight_writers`, red under load.

## Files

`.config/nextest.toml`, test files under `apps`, `packages`, `test`, and this plan's `reports/`.

## Steps

1. Install `cargo-nextest` and `sccache` (0.21.0 or later) into a directory of this worktree
   (`cargo install --locked --root <worktree>/.fgos/runtime/tools`) and put it on PATH for these runs only.
2. Find tests with hard deadlines or shared state: run the whole Rust set with nextest three times at the default
   parallelism and once at twice that. List every test that is not green every time in `reports/parallel-census.md`.
3. Fix each cause in the test: wait for the condition instead of a time, own its directory, port or lock. A test that must
   be alone goes in a nextest group that runs one at a time, with the reason beside it. No test is skipped or loosened.
4. Measure the same set three times with `cargo test` and three times with nextest: wall and CPU time, peak memory,
   failing tests, machine load. Write `reports/measure-nextest.md`.
5. Decide by the rule: at least 30% less test time and no new red turns nextest on in phase 9. Otherwise it stays off and
   the report says why.
6. Measure compiling in a new directory with sccache off, empty and filled. Write `reports/measure-sccache.md`. If filled
   is not faster than off, the checks do not ask for it.

## Verification

The last nextest run is green, and `fgos coding test run --base <plan branch>` is green. Both reports hold every number
above. The whole-set runs are this phase's declared gate, so they go through `fgos coding test run --scope all`.

## Rollback

Revert the phase merge; the tool directory goes with the worktree.
