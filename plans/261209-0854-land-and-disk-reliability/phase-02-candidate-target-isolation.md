# Phase 2: A land candidate compiles against its own target

Capability: `code:implement`. Row: `p-pxkuwxapom`. Acceptance criteria 2 and 3. Wave 2, depends on phase 1 (same land
file and test; one writer per wave).

## Inputs

- `packages/supervision/rust/src/land.rs`: `fn run_logged` (about line 1782): every gate and regenerate command runs
  as `[ -n "$CARGO_TARGET_DIR" ] || export CARGO_TARGET_DIR=<main>/.fgos/runtime/land/cargo-target; <command>`. A caller
  that names its own target keeps it.
- `packages/supervision/rust/tests/land.rs`:
  `a_land_command_builds_into_the_shared_cargo_target_unless_the_caller_names_one` (about line 733): the owning proof
  of today's sharing; this phase rewrites it to the new rule and says so in the commit.
- Why it is a defect: cargo fingerprint directory names do not depend on the checkout path and freshness is by
  source mtime against the build record, so a candidate whose sources are older than another candidate's build output
  reuses that build (false E0425, E0463). Gates run outside the merge slot (done plan 261207-1357), so candidates
  overlap in time.
- `packages/distribution/rust/src/targets.rs` and `apps/fgos/src/wiring/worktree.rs` (`trim_land_target`, list):
  today they know the land target at `LAND_CARGO_TARGET` (root), the release and seat targets, and head targets.
  A candidate target must be reachable by the same trim, or be removed with its candidate.
- `free_retained_candidates` (same land file): where a finished or dead candidate's checkout is freed.
- Paused design, not decided here: row `p-vyzy7isj3z` (compile once, reuse everywhere). Related symptom in the release
  check target: `p-q3vwjxfg6o`.
- Prior art: `git log -S'LAND_CARGO_TARGET'` and the git spec's land target budget paragraph.

## Footprint

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`,
`plans/261209-0854-land-and-disk-reliability/reports/target-isolation-measure.md`,
`changelog.d/261209-0854-land-and-disk-reliability-isolation.md`. If the chosen option below needs the trim or listing
to know a new directory, the phase may also write `packages/distribution/rust/src/targets.rs` and
`apps/fgos/src/wiring/worktree.rs`; phase 3 owns those files in wave 1, so this phase (wave 2) edits them only after
phase 3 is on main, and keeps the edit to one directory name.

## Steps

1. Run `fgos dispatch decide --for impact-analysis --json`; `impact` upstream on `run_logged`, `rg` callers.
2. Measure first, on the land machine, in this lead's worktree, writing `reports/target-isolation-measure.md`:
   - A. one candidate compiling `cargo test` for one changed crate against a fresh private target: wall time and
     target size (cold).
   - B. the same against the shared target: wall time (warm), with `fgos worktree targets --json` before and after.
   - C. the cheaper alternative: the shared target, but every workspace member's sources get a fresh mtime under an
     exclusive lock on the target, taken for the whole cargo gate command, so no earlier build output looks newer
     than the candidate's sources and third-party dependency artifacts stay warm. Wall time and whether two
     concurrent candidates still serialise on cargo's own build lock.
3. Decide by this written rule and record it in the report: choose A (a private target per candidate) when its cold cost
   over B is at most 5 minutes on the measure and one candidate target fits `cleanup.landTargetBudgetGb` divided by
   the land concurrency cap; otherwise choose C. Whichever is chosen, the target is selected by one function
   called from `run_logged`, so a later compile-once door replaces that function and nothing else.
4. Write the failing test first, replacing the sharing test. A: titled
   `two_land_candidates_gating_at_once_compile_against_different_cargo_targets`: land two branches in one fixture
   with a gate that prints `$CARGO_TARGET_DIR`; assert the two values differ, neither is the shared root alone, and a
   caller-named `CARGO_TARGET_DIR` is still kept. C: titled
   `a_land_gate_refreshes_the_workspace_sources_under_the_target_lock_before_cargo_runs`: assert, with a gate that
   records the source mtimes and whether the lock is held, that the sources are newer than any file in the target and
   the lock is held while the command runs. Why no existing test proves it: the only existing one asserts the shared
   directory.
5. Implement the chosen option in `run_logged` (or the single function it calls). For A: free the candidate's target
   when its candidate is freed (`free_retained_candidates`), and make the trim see it or remove it with the candidate,
   so the disk sweep does not strand it (check `trim_land_target` and `targets::list` with `rg LAND_CARGO_TARGET`).
6. Changelog fragment `changelog.d/261209-0854-land-and-disk-reliability-isolation.md`, `- Fixed:` bullet.

## Verify

`cargo test -p fgos-supervision --test land` (package name from its `Cargo.toml`) and, if the trim or listing changed,
`cargo test -p fgos-distribution --test targets`. Pass condition: the new test and every existing land test pass; the
measure report exists with the three timings, the sizes, the rule and the choice. A real concurrent proof is the
lead's: two lands overlapped on the land machine finish without a false E0425 or E0463 (recorded in the report; if it
cannot run inside the frame, the remainder is named debt).

## Rollback

`git revert` the commit; a stranded private target is removed by the next trim or by
`fgos worktree targets --reap` through its door. No outside state is touched before the land.
