# Phase 3: Trim when due, time each part, integrate

Capability: `code:implement`

Runs on the plan branch with phases 1 and 2 merged.

## Inputs

- `plan.md` of this directory: Cause 2, criteria 3 and 5, and Approach (why the trim stays above the floor).
- `apps/fgos/src/wiring/supervision.rs`: `tend_disk`, `run_sweep_steps`, `sweep_targets`, `tend_on_keep`.
- `apps/fgos/src/wiring/git_housekeeping.rs`: `read_stamp`, `write_stamp`, `run_stamped`.
- `packages/supervision/rust/src/steps.rs`.
- `docs/platform/supervision/spec.md`, "Disk sweep of the keeper run"; `docs/platform/packaging-distribution/spec.md`,
  "Closed-lane cargo targets".

## Files it may write

The phase's row in the phase table.

## Steps

1. Write the failing tests first (cases below).
2. Above the floor, run the reap and the trim only when the last one is 30 minutes old or more, judged by the age of a
   stamp file under `.fgos/runtime/keeper/`. Share one age-stamp helper with the Git journal step, the interval as an
   argument. A missing stamp or one dated in the future means due. Write the stamp after every
   attempt, whatever the trim answered, except `kept: land in progress`: then the next run tries again.
3. Below the floor, run on every run: the reap without the trim, then the existing `targets` step. Events for caches
   over budget stay below the floor only. The same stamp rule applies. Let `run_worktree_verb` use the removal without the
   closing trim, so release checkouts and delivered worktrees the keeper removes do not trim.
4. Time each part of the sweep. Keep `disk` as the total and add `disk.<part>` for each part that ran. The
   keeper's log line also states the start time (UTC) and the one-minute load average.
5. Update both spec passages through the documentation write door (`fgos doc locate --intend`, `fgos doc ticket`,
   `fgos doc check`), with one decision-history line in the supervision spec. Add the changelog fragment.
   Correct the `landTargetBudgetGb` doc line in the config standard and its schema twin: trimmed after a delivered
   worktree removal run by hand, and by the keeper at most every 30 minutes above the disk floor and on every run below it
   (no land calls the trim any more; check that first).
6. Run the closing gate and write the closing report. Open the follow-up row for criteria 6 to 8, waiting on
   `owner:supervisor`, not before 12 hours after the release that carries the plan is activated. The report names the
   baseline and the two limits.

## Cases to prove

- Two runs in a row above the floor: the second does not reap or trim.
- A land holds the merge slot: no stamp, and the next run tries again.
- Two leftover release checkouts above the floor with a fresh stamp: both go, and nothing is trimmed.
- No build cache at all: the second run does not reap.
- A stamp older than 30 minutes, a missing one, and one dated in the future: the run reaps and trims.
- Below the floor with a fresh stamp: the run reaps, and trims once.
- A failing part still raises its one event, the next part still runs, and its time is logged.

## Verify

`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos disk_floor`, then
`fgos coding verify --base main --worktree <path>`. Pass: `passed`, with no red that the branch point does not have.
The disk tests skip inside a sandbox, so their proof is the host run of that verify, not a green run in a cage.

## Rollback

Revert the plan's merge on main. The stamp file may stay; older code does not read it.
