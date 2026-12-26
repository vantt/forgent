# Phase 3: Measure again and record the reasons

Capability: code:implement. Decisions: D1, D2, D3, D4. Criteria: 1, 7, 8.

## Inputs

- The plan branch with phases 1 and 2 merged.
- `reports/planner-261226-1516-baseline.md` and `measure/`.
- `docs/platform/git/spec.md`: section 9 (steps 2 and 3, and the paragraph on the honest verification contract),
  section 10 ("Directory durability is Git's own job") and section 20.

## Files

The footprint of phase 3 in `plan.md`.

## Steps

1. Run `measure/measure-lands.sh <plan-branch worktree> <new empty directory on a real disk>` twice: on the plan-branch
   worktree, and on a checkout of the plan's branch point, right after each other, so that both see a similar load. It
   needs `strace` and takes about a minute and a half per run.
2. Write `reports/after.md`: both outputs, the counts against criterion 1, the median times with their loads, and one
   line for each remaining place that says which guarantee its fsyncs carry. If a count misses its limit, name the
   calls that are over; do not raise the limit.
3. Update the spec: which object directories a fetch syncs and when it syncs all of them; which ref directories are
   synced; that a land candidate holds only the files the merge changes and the `.gitattributes` files, how its
   edits are noticed, and that a consumer that wants a full tree makes its own checkout of the candidate commit.
   Add one entry to section 20 with cause, decision and proof.
4. Add the changelog fragment.
5. Run the pre-land verify of the coding domain on the combined tree.

## Verify

`fgos coding verify --base main --worktree <plan-branch worktree>`. Pass: `passed` is true, and `reports/after.md` meets
criterion 1.

## Rollback

Revert the commits of this phase; they change text only.
