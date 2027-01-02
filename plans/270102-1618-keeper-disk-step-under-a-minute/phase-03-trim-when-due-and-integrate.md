# Phase 3: Trim when due, time each part, integrate

Capability: `code:implement`

Runs on the plan branch with phases 1 and 2 merged.

## Inputs

- `plan.md` of this directory: Cause 2, criteria 3 and 5, and Approach (why the trim stays above the floor).
- `apps/fgos/src/wiring/supervision.rs`: `tend_disk`, `run_sweep_steps`, `sweep_targets`, `tend_on_keep`.
- `apps/fgos/src/wiring/git_housekeeping.rs`: `read_stamp` (the age-stamp model, read only).
- `packages/supervision/rust/src/steps.rs`.
- `docs/platform/supervision/spec.md`, "Disk sweep of the keeper run"; `docs/platform/packaging-distribution/spec.md`,
  "Closed-lane cargo targets".

## Files it may write

The phase's row in the phase table.

## Steps

1. Write the failing tests first (cases below).
2. Above the floor, run the reap and the trim only when the last one is 30 minutes old or more, judged by the age of a
   stamp file under `.fgos/runtime/keeper/`. A missing stamp or one dated in the future means due. Write the stamp after
   the attempt, failed or not, so a failure is not repeated on every run.
3. Below the floor, run on every run: the reap without the trim, then the existing `targets` step. Events for caches
   over budget stay below the floor only.
4. Time each part of the sweep. Keep `disk` as the total and add `disk.<part>` for each part that ran.
5. Update both spec passages through the documentation write door (`fgos doc locate --intend`, `fgos doc ticket`,
   `fgos doc check`), with one decision-history line in the supervision spec. Add the changelog fragment.
6. Run the closing gate and write the closing report. It opens the follow-up row for criteria 6 and 7, waiting on
   `owner:supervisor`, not before 2027-01-03T12:00:00Z.

## Cases to prove

- Two runs in a row above the floor: the second does not reap or trim.
- A stamp older than 30 minutes, a missing one, and one dated in the future: the run reaps and trims.
- Below the floor with a fresh stamp: the run reaps, and trims once.
- A failing part still raises its one event, the next part still runs, and its time is logged.

## Verify

`cargo test -p fgos-supervision`, `cargo test -p fgos --test all supervision_verbs`, `cargo test -p fgos disk_floor`, then
`fgos coding verify --base main --worktree <path>`. Pass: `passed`, with no red that the branch point does not have.

## Rollback

Revert the plan's merge on main. The stamp file may stay; older code does not read it.
